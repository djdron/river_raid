//! What the game and the river viewer share on the desktop (the Rust counterpart of
//! port/sdl/host_sdl3.cpp): the part of the screen shown, finding the ROM, the window's size,
//! scaling the picture into it, the display's rate, errors, the console on Windows.

pub mod sprite_render;

use rr_core::status_bar::{picture_height, PICTURE_LEFT, PICTURE_TOP, PICTURE_WIDTH, SCREEN_HEIGHT};
use sdl3::pixels::{PixelFormat, PixelFormatEnum};
use sdl3::render::{FRect, ScaleMode, Texture, TextureCreator, WindowCanvas};
use sdl3::video::WindowContext;

/// The part of the 384 x 240 screen shown with the border: everything that is ever drawn.
pub const VIEW_LEFT: usize = 10;
pub const VIEW_WIDTH: usize = 364;
pub const VIEW_HEIGHT: usize = SCREEN_HEIGHT;
pub const SCALE: u32 = 6;
pub const SAMPLE_RATE: i32 = 48000;
/// A pass this late: a stall (the system holding the window: switching windows, moving it),
/// not caught up.
pub const STALL: std::time::Duration = std::time::Duration::from_millis(100);

/// The sound queue topped up to `samples` with the last sample played (after a stall, when the
/// output has played everything: a pause instead of catching up, without a click).
pub fn pad_sound(stream: &sdl3::audio::AudioStream, last: i16, samples: usize) {
	let queued = stream.queued_bytes().unwrap_or(0).max(0) as usize / 2;
	if queued < samples {
		let _ = stream.put_data_i16(&vec![last; samples - queued]);
	}
}

pub fn find_rom(args: &[String]) -> String {
	let mut i = 1;
	while i < args.len() {
		let a = &args[i];
		if a.starts_with('-') {
			if ["-os", "-seed", "-bridge", "-random", "-colours", "-palette", "-filter", "-shot", "-renderer", "-render", "-check_render"]
				.contains(&a.as_str())
			{
				i += 1;
			}
			i += 1;
			continue;
		}
		return a.clone();
	}
	// SDL's base path (on macOS in an app bundle its Resources folder, where bundle.sh puts the
	// ROM), the program's folder, then the current folder and up to 3 above it
	let mut places: Vec<String> = Vec::new();
	if let Ok(base) = sdl3::filesystem::get_base_path() {
		places.push(format!("{}/", base.display().to_string().trim_end_matches(['/', '\\'])));
	}
	if let Ok(exe) = std::env::current_exe() {
		if let Some(dir) = exe.parent() {
			places.push(format!("{}/", dir.display()));
		}
	}
	let mut up = String::new();
	for _ in 0..4 {
		places.push(up.clone());
		up += "../";
	}
	for p in places {
		let path = format!("{p}rom/River_Raid.rom");
		if std::path::Path::new(&path).is_file() {
			return path;
		}
	}
	"rom/River_Raid.rom".into()
}

#[derive(Clone, Copy, PartialEq)]
pub enum Filter {
	Sharp,
	Nearest,
	Linear,
}
pub fn filter_name(f: Filter) -> &'static str {
	match f {
		Filter::Sharp => "sharp",
		Filter::Nearest => "nearest",
		Filter::Linear => "linear",
	}
}

/// SDL's render driver (direct3d11, direct3d12, vulkan, opengl, metal, gpu...). Vulkan on macOS
/// is MoltenVK, which SDL looks for by its name only, and dyld's fallback for a name is /usr/lib
/// alone: the places it is installed in are tried (unless SDL_VULKAN_LIBRARY is set): the Vulkan
/// SDK's global installation and Homebrew on Intel (/usr/local/lib), Homebrew on Apple silicon,
/// the Vulkan SDK in the home folder (the newest).
pub fn prefer_renderer(name: &str) {
	sdl3::hint::set("SDL_RENDER_DRIVER", name);
	#[cfg(target_os = "macos")]
	if name == "vulkan" && sdl3::hint::get("SDL_VULKAN_LIBRARY").is_none() {
		let mut paths = vec![
			std::path::PathBuf::from("/usr/local/lib/libMoltenVK.dylib"),
			std::path::PathBuf::from("/opt/homebrew/lib/libMoltenVK.dylib"),
		];
		if let Some(home) = std::env::var_os("HOME") {
			let sdk = std::path::Path::new(&home).join("VulkanSDK");
			let mut versions: Vec<_> = std::fs::read_dir(&sdk).into_iter().flatten().flatten().map(|e| e.file_name()).collect();
			versions.sort();
			paths.extend(versions.iter().rev().map(|v| sdk.join(v).join("macOS/lib/libMoltenVK.dylib")));
		}
		if let Some(p) = paths.iter().find(|p| p.is_file()) {
			sdl3::hint::set("SDL_VULKAN_LIBRARY", &p.to_string_lossy());
		}
	}
}

pub fn fail(title: &str, msg: &str) -> ! {
	eprintln!("{title}: {msg}");
	let _ = sdl3::messagebox::show_simple_message_box(sdl3::messagebox::MessageBoxFlag::ERROR, title, msg, None);
	std::process::exit(1);
}

/// In a window: keeps its width (or takes `width`) and sets its height to the proportions of
/// the part shown.
pub fn fit_height(window: &mut sdl3::video::Window, v: (usize, usize, usize, usize), aspect: f64) {
	let w = window.size().0;
	fit_height_to(window, w, v, aspect);
}
fn fit_height_to(window: &mut sdl3::video::Window, w: u32, v: (usize, usize, usize, usize), aspect: f64) {
	if window.fullscreen_state() != sdl3::video::FullscreenType::Off || w == 0 {
		return;
	}
	// (no sync(): on macOS it waited out its whole second for the resize; the picture is fitted
	// to the output size at each drawing anyway)
	let _ = window.set_size(w, (w as f64 * v.3 as f64 / (v.2 as f64 * aspect) + 0.5) as u32);
}

/// Windows: the console of the program that started this one, for -stats' lines and -help (a
/// program with windows has none of its own). True if there is one (elsewhere always).
#[cfg(windows)]
pub fn attach_console() -> bool {
	extern "system" {
		fn AttachConsole(process: u32) -> i32;
	}
	const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
	static ATTACHED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
	*ATTACHED.get_or_init(|| unsafe { AttachConsole(ATTACH_PARENT_PROCESS) != 0 })
}
#[cfg(not(windows))]
pub fn attach_console() -> bool {
	true
}

/// The command line with the short and the long forms of the options made the usual ones:
/// --bridge (any --NAME) is -bridge, -b is -bridge (port/help/*.txt lists them). Anything else
/// as it is (port/sdl/host.h's options()).
pub fn options(args: Vec<String>) -> Vec<String> {
	const SHORT: [(&str, &str); 16] = [
		("-p", "-pal"),
		("-c", "-colours"),
		("-v", "-palette"),
		("-o", "-border"),
		("-l", "-filter"),
		("-g", "-render"),
		("-d", "-renderer"),
		("-f", "-fullscreen"),
		("-fe", "-fullscreen_exclusive"),
		("-st", "-stats"),
		("-ns", "-nosound"),
		("-m", "-sound"),
		("-b", "-bridge"),
		("-s", "-seed"),
		("-r", "-random"),
		("-h", "-help"),
	];
	args.into_iter()
		.enumerate()
		.map(|(i, a)| {
			if i == 0 {
				a
			} else if a.len() > 2 && a.starts_with("--") {
				a[1..].to_string()
			} else {
				SHORT.iter().find(|s| s.0 == a).map_or(a, |s| s.1.to_string())
			}
		})
		.collect()
}

/// How long starting takes, for -stats (port/sdl/host.h's openTimes): the steps up to the
/// first picture, then the first picture itself.
pub struct Startup {
	start: std::time::Instant,
	last: std::time::Instant,
	steps: String,
	opened: Option<std::time::Instant>,
	reported: bool,
}

impl Default for Startup {
	fn default() -> Self {
		Self::new()
	}
}

impl Startup {
	pub fn new() -> Self {
		let now = std::time::Instant::now();
		Startup { start: now, last: now, steps: String::new(), opened: None, reported: false }
	}
	/// A step done: its time since the last one.
	pub fn step(&mut self, what: &str) {
		let now = std::time::Instant::now();
		let sep = if self.steps.is_empty() { "" } else { ", " };
		self.steps += &format!("{sep}{what} {:.0} ms", (now - self.last).as_secs_f64() * 1e3);
		self.last = now;
	}
	/// Everything opened: the first picture's time is counted from here.
	pub fn opened(&mut self) {
		self.opened = Some(std::time::Instant::now());
	}
	/// The first picture shown (present: its present()'s time): the line, once.
	pub fn shown(&mut self, present: std::time::Duration) -> Option<String> {
		if self.reported {
			return None;
		}
		self.reported = true;
		let opened = self.opened.unwrap_or(self.last);
		Some(format!(
			"startup: {:.0} ms to open ({}); then the first picture {:.0} ms, its present() {:.0} ms",
			(opened - self.start).as_secs_f64() * 1e3,
			self.steps,
			opened.elapsed().as_secs_f64() * 1e3,
			present.as_secs_f64() * 1e3
		))
	}
}

/// Whether the command line asks for -help.
pub fn wants_help(args: &[String]) -> bool {
	args.iter().skip(1).any(|a| matches!(a.as_str(), "-help" | "--help" | "-h" | "-?" | "/?"))
}

/// Text for the command line (-help): to standard output (Windows: the console the program was
/// started from), or in a message box when there is no console.
pub fn show_text(title: &str, text: &str) {
	if attach_console() {
		use std::io::Write;
		let mut out = std::io::stdout();
		let _ = out.write_all(text.as_bytes());
		let _ = out.flush();
	} else {
		let _ = sdl3::messagebox::show_simple_message_box(sdl3::messagebox::MessageBoxFlag::INFORMATION, title, text, None);
	}
}

/// The part of the screen buffer shown: x, y, width, height.
pub fn view(border: bool, pal: bool) -> (usize, usize, usize, usize) {
	if border {
		(0, 0, VIEW_WIDTH, VIEW_HEIGHT)
	} else {
		(PICTURE_LEFT - VIEW_LEFT, PICTURE_TOP, PICTURE_WIDTH, picture_height(pal))
	}
}

/// The picture into the window: as large as fits with the TV's pixel aspect; Sharp: first by
/// whole numbers into a texture of its own, then smoothly to fit.
#[allow(clippy::too_many_arguments)]
pub fn draw<'t>(
	canvas: &mut WindowCanvas,
	creator: &'t TextureCreator<WindowContext>,
	texture: &mut Texture<'t>,
	sharp: &mut Option<(Texture<'t>, u32, u32)>,
	filter: Filter,
	v: (usize, usize, usize, usize),
	aspect: f64,
) {
	let (out_w, out_h) = canvas.output_size().unwrap_or((1, 1));
	let image_w = v.2 as f64 * aspect;
	let scale = (out_w as f64 / image_w).min(out_h as f64 / v.3 as f64);
	let dst_w = (image_w * scale) as f32;
	let dst_h = (v.3 as f64 * scale) as f32;
	let dst = FRect::new((out_w as f32 - dst_w) / 2.0, (out_h as f32 - dst_h) / 2.0, dst_w, dst_h);
	let src = FRect::new(v.0 as f32, v.1 as f32, v.2 as f32, v.3 as f32);
	texture.set_scale_mode(if filter == Filter::Linear { ScaleMode::Linear } else { ScaleMode::Nearest });
	canvas.set_draw_color((0, 0, 0));
	canvas.clear();
	if filter == Filter::Sharp {
		let w = v.2 as u32 * ((dst_w / v.2 as f32) as u32).max(1);
		let h = v.3 as u32 * ((dst_h / v.3 as f32) as u32).max(1);
		if sharp.as_ref().is_none_or(|s| s.1 != w || s.2 != h) {
			*sharp = creator.create_texture_target(PixelFormat::from(PixelFormatEnum::ARGB8888), w, h).ok().map(|mut t| {
				t.set_scale_mode(ScaleMode::Linear);
				(t, w, h)
			});
		}
		if let Some((t, _, _)) = sharp.as_mut() {
			let ok = canvas.with_texture_canvas(t, |c| {
				let _ = c.copy(texture, src, None);
			});
			if ok.is_ok() {
				let _ = canvas.copy(t, None, dst);
				return;
			}
		}
	}
	let _ = canvas.copy(texture, src, dst);
}

/// Frames of the game per second, and how many display refreshes show one frame (0: not
/// locked to the display).
#[derive(Clone, Copy)]
pub struct Pace {
	pub rate: f64,
	pub refreshes_per_frame: i32,
}

pub fn pace_for(refresh_rate: f64, frame_rate: f64) -> Pace {
	let mut p = Pace { rate: frame_rate, refreshes_per_frame: 0 };
	if refresh_rate <= 0.0 {
		return p;
	}
	let n = (refresh_rate / frame_rate + 0.5) as i32;
	if n >= 1 && (refresh_rate / n as f64 - frame_rate).abs() < frame_rate * 0.01 {
		p.rate = refresh_rate / n as f64;
		p.refreshes_per_frame = n;
	}
	p
}

/// Whether the display's refreshes pace the loop (port/sdl/host.h's VsyncPacing). Where the rate
/// is locked to the display (Pace::refreshes_per_frame), the loop tries vsync: it does not wait
/// by the clock, so drawing a picture waits for a refresh wherever the system makes it wait: in
/// present() (Direct3D, full screen) or when the next buffer to draw into is taken (Metal, whose
/// present() returns at once). drawn() is told how long drawing and presenting a picture took:
/// if 8 pictures in a row took less than a quarter of a refresh, nothing waits, and the loop is
/// paced by the clock again, trying vsync anew every 2 seconds (after going full screen, say).
/// While the refreshes pace it, the loop does not take one pass for one refresh: Metal in a
/// window hands out its buffers about twice a refresh on a 60 Hz Mac, one pass waiting, the next
/// not. refreshes() counts the whole refreshes the time since the last pass makes, so the frames
/// follow the refreshes and not the passes.
pub struct VsyncPacing {
	works: bool,
	trying: bool,
	quick: u32,
	retry_at: std::time::Instant,
	part: f64,
}

impl Default for VsyncPacing {
	fn default() -> Self {
		VsyncPacing { works: true, trying: false, quick: 0, retry_at: std::time::Instant::now(), part: 0.0 }
	}
}

impl VsyncPacing {
	pub fn paced(&mut self, pace: &Pace) -> bool {
		if !self.works && std::time::Instant::now() >= self.retry_at {
			self.works = true;
			self.quick = 0;
		}
		self.trying = pace.refreshes_per_frame > 0 && self.works;
		if !self.trying {
			self.part = 0.0;
		}
		self.trying
	}
	/// The whole refreshes that `seconds` since the last pass make, the rest kept for the next
	/// pass (a quarter of a refresh's timing jitter either way still counts as a whole one).
	pub fn refreshes(&mut self, seconds: f64, refresh_rate: f64) -> i32 {
		self.part += seconds * refresh_rate;
		let whole = (self.part + 0.25).floor();
		self.part -= whole;
		whole as i32
	}
	pub fn drawn(&mut self, took: std::time::Duration, refresh_rate: f64) {
		if !self.trying {
			return;
		}
		if refresh_rate > 0.0 && took.as_secs_f64() > 0.25 / refresh_rate {
			self.quick = 0;
		} else {
			self.quick += 1;
			if self.quick >= 8 {
				self.works = false;
				self.retry_at = std::time::Instant::now() + std::time::Duration::from_secs(2);
			}
		}
	}
}

/// The rate of the display the window is on, now (the full screen mode's in full screen).
pub fn refresh_rate(window: &sdl3::video::Window) -> f64 {
	// (the crate has the desktop's mode and the window's full screen mode, not the current one)
	unsafe {
		let mode = sdl3::sys::video::SDL_GetCurrentDisplayMode(sdl3::sys::video::SDL_GetDisplayForWindow(window.raw()));
		if mode.is_null() {
			return 0.0;
		}
		let m = &*mode;
		if m.refresh_rate_numerator > 0 && m.refresh_rate_denominator > 0 {
			m.refresh_rate_numerator as f64 / m.refresh_rate_denominator as f64
		} else {
			m.refresh_rate as f64
		}
	}
}

/// The full screen mode: the desktop's resolution at about `hz` or a multiple of it, the rate
/// nearest the desktop's; hz 0 (or no such mode): the desktop as it is. True if found.
pub fn set_refresh_rate(window: &mut sdl3::video::Window, hz: f64) -> bool {
	let mut found = None;
	if hz > 0.0 {
		if let Ok(display) = window.get_display() {
			if let (Ok(desktop), Ok(modes)) = (display.get_mode(), display.get_fullscreen_modes()) {
				for m in modes {
					let rate = m.refresh_rate as f64;
					let k = (rate / hz + 0.5) as i32;
					let same_size = m.w == desktop.w && m.h == desktop.h && m.pixel_density == desktop.pixel_density;
					let fits = same_size && k >= 1 && (rate / k as f64 - hz).abs() < 0.5;
					let nearer = |f: &sdl3::video::DisplayMode| {
						(rate - desktop.refresh_rate as f64).abs() < (f.refresh_rate as f64 - desktop.refresh_rate as f64).abs()
					};
					if fits && found.as_ref().is_none_or(nearer) {
						found = Some(m);
					}
				}
			}
		}
	}
	let ok = found.is_some();
	window.set_display_mode(found).is_ok() && ok
}

/// The Atari's screen (384 x 240 colour codes) into the texture, in the palette's colours.
pub fn show_screen(screen: &rr_core::status_bar::Screen, palette: &[u32; 256], pixels: &mut [u32], texture: &mut Texture) {
	for (y, row) in screen.iter().enumerate().take(VIEW_HEIGHT) {
		for (x, &c) in row[VIEW_LEFT..VIEW_LEFT + VIEW_WIDTH].iter().enumerate() {
			pixels[y * VIEW_WIDTH + x] = palette[c as usize];
		}
	}
	let bytes: Vec<u8> = pixels.iter().flat_map(|p| p.to_ne_bytes()).collect();
	let _ = texture.update(sdl3::rect::Rect::new(0, 0, VIEW_WIDTH as u32, VIEW_HEIGHT as u32), &bytes, VIEW_WIDTH * 4);
}

/// The 256 colours of the Atari as ARGB.
pub fn make_palette(pal_colours: bool, model: rr_core::palette::PaletteModel) -> [u32; 256] {
	std::array::from_fn(|c| {
		let rgb = rr_core::palette::atari_rgb(c as u8, pal_colours, model);
		0xFF00_0000 | (rgb[0] as u32) << 16 | (rgb[1] as u32) << 8 | rgb[2] as u32
	})
}

/// The window, as the C++ host opens it: the part shown at SCALE, but no larger than 90% of
/// the screen's usable area (for the whole picture, so showing it later still fits). High pixel
/// density: on macOS (and Wayland) the window gets the display's native pixels, not its size in
/// points scaled up by the system; on Windows (and X11) the window's size is in pixels already,
/// SDL making the program DPI aware. draw() scales to the output in pixels.
pub fn open_window(
	video: &sdl3::VideoSubsystem,
	title: &str,
	v: (usize, usize, usize, usize),
	aspect: f64,
) -> Result<sdl3::video::Window, String> {
	let mut s = SCALE as f64;
	if let Ok(area) = video.get_primary_display().and_then(|d| d.get_usable_bounds()) {
		if area.w > 0 && area.h > 0 {
			s = s.min(0.9 * area.w as f64 / (VIEW_WIDTH as f64 * aspect)).min(0.9 * area.h as f64 / VIEW_HEIGHT as f64);
		}
	}
	let w = (v.2 as f64 * s * aspect + 0.5) as u32;
	let h = (v.3 as f64 * s + 0.5) as u32;
	video.window(title, w, h).resizable().high_pixel_density().build().map_err(|e| e.to_string())
}

/// Vsync on: present() waits for the display's refresh where it can. True if set.
pub fn set_vsync(canvas: &WindowCanvas) -> bool {
	unsafe { sdl3::sys::render::SDL_SetRenderVSync(canvas.raw(), 1) }
}

/// The picture in the window into a BMP file.
pub fn save_picture(canvas: &WindowCanvas, path: &str) -> Result<(), String> {
	let (w, h) = canvas.output_size().map_err(|e| e.to_string())?;
	let surface = canvas.read_pixels(sdl3::rect::Rect::new(0, 0, w, h)).map_err(|e| e.to_string())?;
	// (SDL_SaveBMP itself: the crate's save_bmp turns its result round)
	let c_path = std::ffi::CString::new(path).map_err(|e| e.to_string())?;
	if unsafe { sdl3::sys::surface::SDL_SaveBMP(surface.raw(), c_path.as_ptr()) } {
		Ok(())
	} else {
		Err(sdl3::get_error().to_string())
	}
}

/// The mouse pointer and the window going in and out of full screen, as the C++ host has them
/// (port/sdl/host_sdl3.cpp): a click or going full screen hides the pointer; only moving the
/// mouse on the screen, more than a shake, shows it again (going full screen moves the pointer
/// within the window, which SDL reports as motion). Leaving full screen, also when the system
/// takes the window out of it, gives the window its width from before and the height of the
/// part shown. (The sdl3 crate has no full screen events: watch() sees the change each pass.)
#[derive(Default)]
pub struct Pointer {
	hidden_at: (f32, f32),
	fullscreen: bool,
	windowed_width: u32,
}

/// Pixels on the screen that show the hidden pointer again.
const POINTER_MOVE_DISTANCE: f32 = 20.0;

fn global_mouse() -> (f32, f32) {
	let (mut x, mut y) = (0.0, 0.0);
	unsafe {
		sdl3::sys::mouse::SDL_GetGlobalMouseState(&mut x, &mut y);
	}
	(x, y)
}

impl Pointer {
	pub fn hide(&mut self, mouse: &sdl3::mouse::MouseUtil) {
		mouse.show_cursor(false);
		self.hidden_at = global_mouse();
	}
	/// On mouse motion.
	pub fn moved(&mut self, mouse: &sdl3::mouse::MouseUtil) {
		if mouse.is_cursor_showing() {
			return;
		}
		let (x, y) = global_mouse();
		let (dx, dy) = (x - self.hidden_at.0, y - self.hidden_at.1);
		if dx * dx + dy * dy >= POINTER_MOVE_DISTANCE * POINTER_MOVE_DISTANCE {
			mouse.show_cursor(true);
		}
	}
	/// Each pass: going full screen hides the pointer, leaving it fits the window.
	pub fn watch(
		&mut self,
		mouse: &sdl3::mouse::MouseUtil,
		window: &mut sdl3::video::Window,
		v: (usize, usize, usize, usize),
		aspect: f64,
	) {
		let fullscreen = window.fullscreen_state() != sdl3::video::FullscreenType::Off;
		if fullscreen && !self.fullscreen {
			self.hide(mouse);
		} else if !fullscreen && self.fullscreen {
			fit_height_to(window, self.windowed_width, v, aspect);
		}
		if !fullscreen {
			self.windowed_width = window.size().0;
		}
		self.fullscreen = fullscreen;
	}
}

/// Whether a key is held now (SDL's keyboard state, without the event pump: also from
/// on_live_resize's pass).
pub fn key_held(s: sdl3::keyboard::Scancode) -> bool {
	let mut n = 0;
	unsafe {
		let keys = sdl3::sys::keyboard::SDL_GetKeyboardState(&mut n);
		let i = s.to_i32();
		!keys.is_null() && i >= 0 && i < n && *keys.add(i as usize)
	}
}

/// Called while the system holds the window in its own loop (Windows: moving or resizing it;
/// macOS: resizing), where polling the events does not return: a pass of the program's, so the
/// picture follows the window (port/sdl/host.h's onLiveResize). SDL sends expose events then
/// (data1 1, SDL_OnWindowLiveResizeUpdate); an event watch catches them. Kept while the value
/// lives.
pub struct LiveResize<'a> {
	f: Box<Box<dyn FnMut() + 'a>>,
}

unsafe extern "C" fn live_resize_watch(data: *mut std::ffi::c_void, e: *mut sdl3::sys::events::SDL_Event) -> bool {
	let e = &*e;
	if e.r#type == sdl3::sys::events::SDL_EVENT_WINDOW_EXPOSED.into() && e.window.data1 == 1 {
		(*(data as *mut Box<dyn FnMut()>))();
	}
	true
}

pub fn on_live_resize<'a>(f: impl FnMut() + 'a) -> LiveResize<'a> {
	let mut l = LiveResize { f: Box::new(Box::new(f)) };
	unsafe {
		sdl3::sys::events::SDL_AddEventWatch(Some(live_resize_watch), &mut *l.f as *mut Box<dyn FnMut() + 'a> as *mut std::ffi::c_void);
	}
	l
}

impl Drop for LiveResize<'_> {
	fn drop(&mut self) {
		unsafe {
			sdl3::sys::events::SDL_RemoveEventWatch(
				Some(live_resize_watch),
				&mut *self.f as *mut Box<dyn FnMut() + '_> as *mut std::ffi::c_void,
			);
		}
	}
}
