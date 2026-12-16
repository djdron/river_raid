// A program with windows on Windows, no console (as the C++ game's WIN32): -stats prints to the
// console it was started from (attach_console).
#![cfg_attr(windows, windows_subsystem = "windows")]
//! River Raid on the desktop: window, picture, sound, keyboard and gamepads through SDL3 (the
//! Rust port of port/game/river_raid.cpp and port/sdl/host_sdl3.cpp).
//!
//! usage: river_raid [rom] [-os file] [-pal] [-colours ntsc|pal] [-palette altirra|atari800] [-border] [-filter sharp|nearest|linear] [-fullscreen] [-nosound] [-seed N] [-bridge N] [-random N]
//!   rom: the cartridge image; by default rom/River_Raid.rom is looked for next to the program,
//!   in the current folder and up to three folders above it. The options are those of the C++
//!   game (port/game/river_raid.cpp), as are the controls:
//!   arrows or W A S D: joystick; Ctrl, Z, X: fire; F4 or Enter: START; F3: SELECT; F2: OPTION;
//!   Space: a key of the Atari keyboard (pause); F, F11 or Alt+Enter: full screen; Esc: leave it;
//!   C / V: NTSC / PAL colours, Altirra / atari800 colour model; O: picture only / whole frame;
//!   P: the other machine (NTSC / PAL); L: scaling; F7 / F8: save the state / go back to it.
//!   Gamepads: D-pad or left stick: joystick; A, B, Y or the right trigger: fire; X: pause;
//!   Start: START; Back: SELECT; RB / LB: save / load; LT: the next scaling; Back and Start
//!   together: the other machine.
//!   -fullscreen_exclusive: full screen switches the display to 60 Hz (PAL: 50) or a multiple
//!   of it, the one nearest the desktop's rate, where it has such a mode.
//!   -stats: renderer, display rate, frame rate and timings once a second.
//!   -shot file.bmp:N[:start@F]: (testing) runs N frames, START pressed at frame F, then fire and
//!   up held, saves the picture and quits.
//! On a display whose rate is a multiple of the Atari's (60, 120 Hz... for NTSC; 50, 100 Hz...
//! for PAL) the game runs at exactly that rate divided by the multiple, every frame on screen
//! the same number of refreshes; otherwise at the Atari's own rate.

use rr_core::game::{Game, Input, SavedState};
use rr_core::os_font::{builtin_os_font, load_os_font, OS_FONT_BYTES};
use rr_core::palette::{atari_rgb, palette_name, PaletteModel};
use rr_core::pokey_random::PokeyRandom;
use rr_core::pokey_sound::PokeySound;
use rr_core::rom::Rom;
use rr_core::status_bar::{
	build_charsets, draw_status_bar, initial_panel, picture_height, Charsets, Screen, Scroller, PANEL_BYTES, PICTURE_LEFT, PICTURE_TOP,
	PICTURE_WIDTH, RIVER_ROWS, RIVER_TOP, SCREEN_HEIGHT, SCREEN_WIDTH,
};
use rr_core::tv::{tv_system, TvSystem};
use sdl3::audio::{AudioFormat, AudioSpec, AudioStreamOwner};
use sdl3::event::Event;
use sdl3::gamepad::{Axis, Button, Gamepad};
use sdl3::keyboard::{Keycode, Mod, Scancode};
use sdl3::pixels::{PixelFormat, PixelFormatEnum};
use sdl3::rect::Rect;
use sdl3::render::{FRect, ScaleMode, Texture, TextureCreator, WindowCanvas};
use sdl3::video::WindowContext;
use std::time::{Duration, Instant};

/// The part of the 384 x 240 screen shown with the border: everything that is ever drawn.
const VIEW_LEFT: usize = 10;
const VIEW_WIDTH: usize = 364;
const VIEW_HEIGHT: usize = SCREEN_HEIGHT;
const SCALE: u32 = 6;
const SAMPLE_RATE: i32 = 48000;

/// The Atari with the River Raid cartridge: the game, its random counter and sound chip, and
/// the picture it produces.
struct Atari<'r> {
	rom: &'r Rom,
	game: Game<'r>,
	pal: bool,
	tv: TvSystem,
	random: PokeyRandom,
	pokey: PokeySound,
	charsets: Charsets,
	power_on_panel: [u8; PANEL_BYTES],
	power_on_scroller: Scroller,
	power_on_logo: u8,
	frame: i64,
	screen: Box<Screen>,
	audio: Vec<i16>,
	saved: Option<Saved>,
}

/// A saved state (F7 / F8): the game's own, POKEY's random counter and sound, the power-on
/// screen's scrolling line. The picture is drawn again by the next frame.
struct Saved {
	game: SavedState,
	random: PokeyRandom,
	pokey: PokeySound,
	power_on_scroller: Scroller,
	power_on_logo: u8,
	frame: i64,
}

impl<'r> Atari<'r> {
	fn new(rom: &'r Rom, os_font: &[u8; OS_FONT_BYTES], pal: bool, seed: u32) -> Self {
		let tv = tv_system(pal);
		let mut game = Game::new(rom);
		game.keep_line_states(true);
		let mut power_on_panel = [0u8; PANEL_BYTES];
		initial_panel(rom, &mut power_on_panel);
		Atari {
			rom,
			game,
			pal,
			tv,
			random: PokeyRandom::new(seed, &tv),
			pokey: PokeySound::new(SAMPLE_RATE, tv.clock),
			charsets: build_charsets(rom, os_font),
			power_on_panel,
			power_on_scroller: Scroller::default(),
			power_on_logo: 0,
			frame: 0,
			screen: Box::new([[0; SCREEN_WIDTH]; SCREEN_HEIGHT]),
			audio: Vec::new(),
			saved: None,
		}
	}

	/// One frame (1/60 s, 1/50 s on PAL) of the machine.
	fn frame(&mut self, input: &Input) {
		self.frame += 1;
		let game_start = Game::attract_start_frame(self.pal) as i64;
		if self.frame < game_start {
			// power-on: only the scrolling line moves
			self.power_on_logo = self.power_on_scroller.logo_x;
			if self.frame >= Game::scroller_start_frame(self.pal) as i64 {
				self.power_on_scroller.step(true);
			}
			draw_status_bar(
				self.rom,
				&self.charsets,
				&self.power_on_panel,
				0xFF,
				&self.power_on_scroller,
				self.power_on_logo,
				&mut self.screen,
				self.pal,
			);
		} else {
			if self.frame == game_start {
				self.game.start_attract(self.pal);
			} else {
				// RANDOM is read in the main loop around scanline 192 (191 on PAL) and in the VBI (249)
				let random = &mut self.random;
				let pal = self.pal;
				let mut reads = 0;
				let mut rnd = || {
					reads += 1;
					if reads > 1 {
						random.read(249, 13)
					} else if pal {
						random.read(191, 24)
					} else {
						random.read(192, 13)
					}
				};
				let screen = &mut self.screen;
				self.game.frame(input, &mut rnd, &mut |g: &mut Game| {
					for row in screen.iter_mut().take(RIVER_TOP + RIVER_ROWS) {
						row.fill(0);
					}
					g.draw_river(screen);
				});
			}
			let out = self.game.output();
			if out.screen_off {
				for row in self.screen.iter_mut() {
					row.fill(0);
				}
			} else {
				draw_status_bar(self.rom, &self.charsets, &out.panel.chars, out.fuel, out.scroller, out.logo_x, &mut self.screen, self.pal);
			}
		}
		self.random.next_frame();
		// sound: the registers the VBI set at the end of the previous frame play for one frame
		self.pokey.run(self.tv.cycles_per_frame(), &mut self.audio);
		let regs = *self.game.pokey();
		for c in 0..4 {
			self.pokey.write(2 * c as i32, regs.audf[c]);
			self.pokey.write(2 * c as i32 + 1, regs.audc[c]);
		}
	}

	fn save_state(&mut self) {
		self.saved = Some(Saved {
			game: self.game.save(),
			random: self.random.clone(),
			pokey: self.pokey.clone(),
			power_on_scroller: self.power_on_scroller,
			power_on_logo: self.power_on_logo,
			frame: self.frame,
		});
	}
	fn load_state(&mut self) -> bool {
		let Some(s) = &self.saved else { return false };
		self.game.load(&s.game);
		self.random = s.random.clone();
		self.pokey = s.pokey.clone();
		self.power_on_scroller = s.power_on_scroller;
		self.power_on_logo = s.power_on_logo;
		self.frame = s.frame;
		true
	}
}

/// A gamepad's left stick as the Atari's digital joystick, by its angle (port/game/river_raid.cpp's
/// AnalogStick): up, left and right 60 degrees each, down 42, the diagonals the rest; up and
/// down count past ON, left and right past ON_SIDE, each until back inside OFF / OFF_SIDE.
#[derive(Clone, Copy)]
struct AnalogStick {
	last: u8,
}

impl AnalogStick {
	const ON: f32 = 0.30;
	const OFF: f32 = 0.22;
	const ON_SIDE: f32 = 0.55;
	const OFF_SIDE: f32 = 0.45;

	fn read(&mut self, x: f32, y: f32) -> u8 {
		let r = (x * x + y * y).sqrt();
		let vert = if self.last & 0x03 != 0x03 { Self::OFF } else { Self::ON };
		let side = if self.last & 0x0C != 0x0C { Self::OFF_SIDE } else { Self::ON_SIDE };
		let mut bits = 0x0F;
		if r >= vert || r >= side {
			let mut a = (-y).atan2(x) * 57.29578;
			if a < 0.0 {
				a += 360.0;
			}
			const EDGE: [f32; 8] = [30.0, 60.0, 120.0, 150.0, 210.0, 249.0, 291.0, 330.0];
			const DIRS: [u8; 8] = [0x07, 0x06, 0x0E, 0x0A, 0x0B, 0x09, 0x0D, 0x05];
			let from = if a >= EDGE[7] { a - 360.0 } else { a };
			if let Some(k) = EDGE.iter().position(|&e| from < e) {
				bits = DIRS[k];
			}
			if r < vert {
				bits |= 0x03;
			}
			if r < side {
				bits |= 0x0C;
			}
		}
		self.last = bits;
		bits
	}
}

/// What the game reads of a gamepad.
#[derive(Default, Clone, Copy)]
struct Pad {
	stick: u8,
	stick_x: f32,
	stick_y: f32,
	fire: bool,
	x: bool,
	start: bool,
	select: bool,
	left_shoulder: bool,
	right_shoulder: bool,
	left_trigger: bool,
}

fn read_pad(p: &Gamepad) -> Pad {
	let axis = |a: Axis| p.axis(a) as f32 / 32767.0;
	let mut stick = 0x0F;
	if p.button(Button::DPadUp) {
		stick &= !1;
	}
	if p.button(Button::DPadDown) {
		stick &= !2;
	}
	if p.button(Button::DPadLeft) {
		stick &= !4;
	}
	if p.button(Button::DPadRight) {
		stick &= !8;
	}
	Pad {
		stick,
		stick_x: axis(Axis::LeftX),
		stick_y: axis(Axis::LeftY),
		fire: p.button(Button::South) || p.button(Button::East) || p.button(Button::North) || axis(Axis::TriggerRight) > 0.5,
		x: p.button(Button::West),
		start: p.button(Button::Start),
		select: p.button(Button::Back),
		left_shoulder: p.button(Button::LeftShoulder),
		right_shoulder: p.button(Button::RightShoulder),
		left_trigger: axis(Axis::TriggerLeft) > 0.5,
	}
}

/// Joystick and console keys from the keyboard and up to two gamepads.
fn read_controls(keys: &sdl3::keyboard::KeyboardState, pads: &[Pad], sticks: &mut [AnalogStick; 2], pad_console: bool) -> Input {
	let held = |s: Scancode| keys.is_scancode_pressed(s);
	let mut k = 0x0F;
	if held(Scancode::Up) || held(Scancode::W) {
		k &= !1;
	}
	if held(Scancode::Down) || held(Scancode::S) {
		k &= !2;
	}
	if held(Scancode::Left) || held(Scancode::A) {
		k &= !4;
	}
	if held(Scancode::Right) || held(Scancode::D) {
		k &= !8;
	}
	let fire = held(Scancode::LCtrl) || held(Scancode::RCtrl) || held(Scancode::Z) || held(Scancode::X);
	let alt = held(Scancode::LAlt) || held(Scancode::RAlt);
	let mut inp = Input { stick: [k, k], trigger: [fire, fire], ..Default::default() };
	inp.start = held(Scancode::F4) || (held(Scancode::Return) && !alt);
	inp.select = held(Scancode::F3);
	inp.option = held(Scancode::F2);
	inp.key = held(Scancode::Space);
	let n = pads.len().min(2);
	for (i, pad) in pads.iter().take(n).enumerate() {
		let last = if n == 1 { 1 } else { i };
		let stick = pad.stick & sticks[i].read(pad.stick_x, pad.stick_y);
		for j in i..=last {
			inp.stick[j] &= stick;
			inp.trigger[j] |= pad.fire;
		}
		inp.key |= pad.x;
		inp.start |= pad_console && pad.start;
		inp.select |= pad_console && pad.select;
	}
	inp
}

fn find_rom(args: &[String]) -> String {
	let mut i = 1;
	while i < args.len() {
		let a = &args[i];
		if a.starts_with('-') {
			if ["-os", "-seed", "-bridge", "-random", "-colours", "-palette", "-filter", "-shot"].contains(&a.as_str()) {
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
enum Filter {
	Sharp,
	Nearest,
	Linear,
}
fn filter_name(f: Filter) -> &'static str {
	match f {
		Filter::Sharp => "sharp",
		Filter::Nearest => "nearest",
		Filter::Linear => "linear",
	}
}

fn fail(msg: &str) -> ! {
	eprintln!("River Raid: {msg}");
	let _ = sdl3::messagebox::show_simple_message_box(sdl3::messagebox::MessageBoxFlag::ERROR, "River Raid", msg, None);
	std::process::exit(1);
}

/// Timings for -stats, over a second.
#[derive(Default)]
struct Stats {
	frames: u64,
	pictures: u64,
	emulation: Duration,
	present: Duration,
}

/// The Atari's screen into the texture, in the palette's colours.
fn show(atari: &Atari, palette: &[u32; 256], pixels: &mut [u32], texture: &mut Texture) {
	for (y, row) in atari.screen.iter().enumerate().take(VIEW_HEIGHT) {
		for (x, &c) in row[VIEW_LEFT..VIEW_LEFT + VIEW_WIDTH].iter().enumerate() {
			pixels[y * VIEW_WIDTH + x] = palette[c as usize];
		}
	}
	let bytes: Vec<u8> = pixels.iter().flat_map(|p| p.to_ne_bytes()).collect();
	let _ = texture.update(Rect::new(0, 0, VIEW_WIDTH as u32, VIEW_HEIGHT as u32), &bytes, VIEW_WIDTH * 4);
}

/// In a window: keeps its width and sets its height to the proportions of the part shown.
fn fit_height(window: &mut sdl3::video::Window, v: (usize, usize, usize, usize), aspect: f64) {
	if window.fullscreen_state() != sdl3::video::FullscreenType::Off {
		return;
	}
	let (w, _) = window.size();
	let _ = window.set_size(w, (w as f64 * v.3 as f64 / (v.2 as f64 * aspect) + 0.5) as u32);
	window.sync();
}

/// Windows: the console of the program that started this one, for -stats' lines (a program with
/// windows has none of its own).
#[cfg(windows)]
fn attach_console() {
	extern "system" {
		fn AttachConsole(process: u32) -> i32;
	}
	const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
	unsafe {
		AttachConsole(ATTACH_PARENT_PROCESS);
	}
}
#[cfg(not(windows))]
fn attach_console() {}

/// The part of the screen buffer shown: x, y, width, height.
fn view(border: bool, pal: bool) -> (usize, usize, usize, usize) {
	if border {
		(0, 0, VIEW_WIDTH, VIEW_HEIGHT)
	} else {
		(PICTURE_LEFT - VIEW_LEFT, PICTURE_TOP, PICTURE_WIDTH, picture_height(pal))
	}
}

/// The picture into the window: as large as fits with the TV's pixel aspect; Sharp: first by
/// whole numbers into a texture of its own, then smoothly to fit.
#[allow(clippy::too_many_arguments)]
fn draw<'t>(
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
struct Pace {
	rate: f64,
	refreshes_per_frame: i32,
}

fn pace_for(refresh_rate: f64, frame_rate: f64) -> Pace {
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

/// The rate of the display the window is on, now (the full screen mode's in full screen).
fn refresh_rate(window: &sdl3::video::Window) -> f64 {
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
fn set_refresh_rate(window: &mut sdl3::video::Window, hz: f64) -> bool {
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

fn main() {
	let args: Vec<String> = std::env::args().collect();
	let mut pal = false;
	let mut filter = Filter::Sharp;
	let mut border = false;
	let mut pal_colours = true;
	let mut fullscreen = false;
	let mut model = PaletteModel::Altirra;
	let mut os_path: Option<String> = None;
	let mut sound = true;
	let mut stats_on = false;
	let mut fullscreen_exclusive = false;
	let mut shot_path: Option<String> = None;
	let mut shot_frame: i64 = 0;
	let mut shot_start: i64 = -1;
	let mut seed =
		(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1) & 0xFFFF_FFFF) as u32;
	let mut river_seed = 0u32;
	let mut start_bridge = 0i32;
	let mut i = 1;
	let num = |s: Option<&String>| -> i64 {
		let s = s.map(|s| s.as_str()).unwrap_or("0");
		if let Some(h) = s.strip_prefix("0x") {
			i64::from_str_radix(h, 16).unwrap_or(0)
		} else {
			s.parse().unwrap_or(0)
		}
	};
	while i < args.len() {
		match args[i].as_str() {
			"-pal" => {
				pal = true;
				pal_colours = true;
			}
			"-border" => border = true,
			"-fullscreen" => fullscreen = true,
			"-nosound" => sound = false,
			"-stats" => stats_on = true,
			"-fullscreen_exclusive" => fullscreen_exclusive = true,
			"-shot" => {
				i += 1;
				let spec = args.get(i).cloned().unwrap_or_default();
				let mut parts = spec.splitn(3, ':');
				shot_path = parts.next().map(String::from);
				shot_frame = parts.next().and_then(|n| n.parse().ok()).unwrap_or(0);
				shot_start = parts.next().and_then(|s| s.strip_prefix("start@")).and_then(|n| n.parse().ok()).unwrap_or(-1);
			}
			"-filter" => {
				i += 1;
				filter = match args.get(i).map(|s| s.as_str()) {
					Some("nearest") => Filter::Nearest,
					Some("linear") => Filter::Linear,
					_ => Filter::Sharp,
				}
			}
			"-colours" => {
				i += 1;
				pal_colours = args.get(i).map(|s| s.as_str()) == Some("pal");
			}
			"-palette" => {
				i += 1;
				model = if args.get(i).map(|s| s.as_str()) == Some("atari800") { PaletteModel::Atari800 } else { PaletteModel::Altirra };
			}
			"-os" => {
				i += 1;
				os_path = args.get(i).cloned();
			}
			"-random" => {
				i += 1;
				seed = num(args.get(i)) as u32;
			}
			"-seed" => {
				i += 1;
				river_seed = num(args.get(i)) as u32 & 0xFF_FFFF;
			}
			"-bridge" => {
				i += 1;
				start_bridge = num(args.get(i)) as i32;
			}
			_ => {}
		}
		i += 1;
	}

	if stats_on {
		attach_console();
	}
	let rom_path = find_rom(&args);
	let rom = Rom::load(&rom_path).unwrap_or_else(|| {
		fail(&format!("Cannot read the ROM: {rom_path}\nPass the path to the River Raid cartridge image as the first argument."))
	});
	let os_font = match &os_path {
		Some(p) => load_os_font(p)
			.unwrap_or_else(|| fail(&format!("Cannot read the OS font from {p} (expected a 10 KB or 16 KB OS ROM or a 1 KB font)"))),
		None => builtin_os_font(),
	};

	let sdl = sdl3::init().unwrap_or_else(|e| fail(&e.to_string()));
	let video = sdl.video().unwrap_or_else(|e| fail(&e.to_string()));
	let gamepad_sys = sdl.gamepad().ok();
	let mut tv = tv_system(pal);
	let v = view(border, pal);
	// the part shown at SCALE, but no larger than 90% of the screen's usable area (for the whole
	// picture, so showing it later still fits), as the C++ game's
	let mut s = SCALE as f64;
	if let Ok(area) = video.get_primary_display().and_then(|d| d.get_usable_bounds()) {
		if area.w > 0 && area.h > 0 {
			s = s.min(0.9 * area.w as f64 / (VIEW_WIDTH as f64 * tv.pixel_aspect())).min(0.9 * area.h as f64 / VIEW_HEIGHT as f64);
		}
	}
	let win_w = (v.2 as f64 * s * tv.pixel_aspect() + 0.5) as u32;
	let win_h = (v.3 as f64 * s + 0.5) as u32;
	// High pixel density: on macOS (and Wayland) the window gets the display's native pixels, not
	// its size in points scaled up by the system; on Windows (and X11) the window's size is in
	// pixels already, SDL making the program DPI aware. draw() scales to the output in pixels.
	let window = video.window("River Raid", win_w, win_h).resizable().high_pixel_density().build().unwrap_or_else(|e| fail(&e.to_string()));
	let mut canvas = window.into_canvas();
	// present() waits for the display's refresh where it can (in full screen, mostly)
	let vsync = unsafe { sdl3::sys::render::SDL_SetRenderVSync(canvas.raw(), 1) };
	// the full screen's rate: with -fullscreen_exclusive 60 Hz (PAL: 50) or a multiple
	let fullscreen_rate = |pal: bool| {
		if fullscreen_exclusive {
			if pal {
				50.0
			} else {
				60.0
			}
		} else {
			0.0
		}
	};
	let rate_set = set_refresh_rate(canvas.window_mut(), fullscreen_rate(pal));
	if fullscreen && shot_path.is_none() {
		let _ = canvas.window_mut().set_fullscreen(true);
	}
	let creator = canvas.texture_creator();
	let mut texture = creator
		.create_texture_streaming(PixelFormat::from(PixelFormatEnum::ARGB8888), VIEW_WIDTH as u32, VIEW_HEIGHT as u32)
		.unwrap_or_else(|e| fail(&e.to_string()));
	let mut sharp: Option<(Texture, u32, u32)> = None;

	let audio: Option<AudioStreamOwner> = if sound && shot_path.is_none() {
		sdl.audio().ok().and_then(|a| {
			let spec = AudioSpec { freq: Some(SAMPLE_RATE), channels: Some(1), format: Some(AudioFormat::s16_sys()) };
			let s = a.default_playback_device().open_device_stream(Some(&spec)).ok()?;
			s.resume().ok()?;
			Some(s)
		})
	} else {
		None
	};

	let make_palette = |pal_colours: bool, model: PaletteModel| -> [u32; 256] {
		std::array::from_fn(|c| {
			let rgb = atari_rgb(c as u8, pal_colours, model);
			0xFF00_0000 | (rgb[0] as u32) << 16 | (rgb[1] as u32) << 8 | rgb[2] as u32
		})
	};
	let mut palette = make_palette(pal_colours, model);
	let mut state_note = String::new();
	let title = |pal: bool, pal_colours: bool, model: PaletteModel, filter: Filter, note: &str| {
		format!(
			"River Raid - {}, {} colours, {}, {} scaling{}",
			if pal { "PAL machine (50 Hz)" } else { "NTSC machine (60 Hz)" },
			if pal_colours { "PAL" } else { "NTSC" },
			palette_name(model),
			filter_name(filter),
			note
		)
	};
	let _ = canvas.window_mut().set_title(&title(pal, pal_colours, model, filter, &state_note));

	let mut atari = Atari::new(&rom, &os_font, pal, seed);
	atari.game.set_river(river_seed, start_bridge);
	let mut pending = 0.0f64;
	let mut last = Instant::now();
	let mut pads: Vec<Gamepad> = Vec::new();
	let mut sticks = [AnalogStick { last: 0x0F }; 2];
	let mut pad_held = [false; 4];
	let mut pad_console = true;
	let mut events = sdl.event_pump().unwrap_or_else(|e| fail(&e.to_string()));
	let mut pixels = vec![0u32; VIEW_WIDTH * VIEW_HEIGHT];
	if stats_on {
		let w = canvas.window();
		let (ww, wh) = w.size();
		let (pw, ph) = w.size_in_pixels();
		eprintln!(
			"SDL {}, renderer {}, vsync {}, window {ww}x{wh} ({pw}x{ph} pixels)",
			sdl3::version::version(),
			canvas.renderer_name,
			if vsync { "on" } else { "off" }
		);
		if fullscreen_rate(pal) > 0.0 {
			eprintln!(
				"full screen at {:.0} Hz: {}",
				fullscreen_rate(pal),
				if rate_set {
					"an exclusive mode at about that rate or a multiple"
				} else {
					"no mode at about that rate or a multiple, the desktop as it is"
				}
			);
		}
		let pace = pace_for(refresh_rate(canvas.window()), tv.frame_rate());
		eprintln!(
			"display {:.2} Hz, game {:.3} frames/s{}",
			refresh_rate(canvas.window()),
			pace.rate,
			if pace.refreshes_per_frame > 0 { " (locked to the display)" } else { "" }
		);
	}
	let mut present_waited = false;
	let mut stats = Stats::default();
	let mut stats_since = Instant::now();
	if let Some(path) = &shot_path {
		// testing: N frames with a fixed input, then the picture
		for f in 1..=shot_frame {
			let mut inp = Input::default();
			if shot_start >= 0 && f >= shot_start && f < shot_start + 10 {
				inp.start = true;
			}
			if shot_start >= 0 && f > shot_start + 200 {
				inp.stick[0] = 0x0E;
				inp.trigger[0] = (f / 8) & 1 != 0;
			}
			atari.frame(&inp);
		}
		show(&atari, &palette, &mut pixels, &mut texture);
		draw(&mut canvas, &creator, &mut texture, &mut sharp, filter, view(border, pal), tv.pixel_aspect());
		let (w, h) = canvas.output_size().unwrap_or((1, 1));
		let surface = canvas.read_pixels(Rect::new(0, 0, w, h)).unwrap_or_else(|e| fail(&format!("Cannot read the picture: {e}")));
		// (SDL_SaveBMP itself: the crate's save_bmp turns its result round)
		let c_path = std::ffi::CString::new(path.as_str()).unwrap_or_default();
		if !unsafe { sdl3::sys::surface::SDL_SaveBMP(surface.raw(), c_path.as_ptr()) } {
			fail(&format!("Cannot save {path}: {}", sdl3::get_error()));
		}
		return;
	}

	'running: loop {
		// gamepads: the ones connected, in order
		if let Some(gs) = &gamepad_sys {
			if let Ok(ids) = gs.gamepads() {
				if ids.len() != pads.len() {
					pads = ids.into_iter().filter_map(|id| gs.open(id).ok()).collect();
				}
			}
		}
		let pad_state: Vec<Pad> = pads.iter().map(read_pad).collect();
		// RB saves, LB loads, LT the next scaling, Back and Start the other machine (on pressing)
		let mut held = [false; 4];
		let mut console = false;
		for p in &pad_state {
			held[0] |= p.right_shoulder;
			held[1] |= p.left_shoulder;
			held[2] |= p.left_trigger;
			held[3] |= p.select && p.start;
			console |= p.select || p.start;
		}
		let mut actions: Vec<Keycode> = Vec::new();
		if held[0] && !pad_held[0] {
			actions.push(Keycode::F7);
		}
		if held[1] && !pad_held[1] {
			actions.push(Keycode::F8);
		}
		if held[2] && !pad_held[2] {
			actions.push(Keycode::L);
		}
		if held[3] && !pad_held[3] {
			actions.push(Keycode::P);
			pad_console = false;
		}
		if !console {
			pad_console = true;
		}
		pad_held = held;

		for e in events.poll_iter() {
			match e {
				Event::Quit { .. } => break 'running,
				Event::KeyDown { keycode: Some(k), keymod, repeat: false, .. } => {
					let alt = keymod.intersects(Mod::LALTMOD | Mod::RALTMOD);
					if k == Keycode::F || k == Keycode::F11 || (alt && k == Keycode::Return) {
						let fs = canvas.window().fullscreen_state() != sdl3::video::FullscreenType::Off;
						let _ = canvas.window_mut().set_fullscreen(!fs);
					} else if k == Keycode::Escape {
						let _ = canvas.window_mut().set_fullscreen(false);
					} else {
						actions.push(k);
					}
				}
				_ => {}
			}
		}
		for k in actions {
			match k {
				Keycode::C => {
					pal_colours = !pal_colours;
					palette = make_palette(pal_colours, model);
				}
				Keycode::V => {
					model = if model == PaletteModel::Altirra { PaletteModel::Atari800 } else { PaletteModel::Altirra };
					palette = make_palette(pal_colours, model);
				}
				Keycode::L => {
					filter = match filter {
						Filter::Sharp => Filter::Nearest,
						Filter::Nearest => Filter::Linear,
						Filter::Linear => Filter::Sharp,
					}
				}
				Keycode::O => {
					border = !border;
					fit_height(canvas.window_mut(), view(border, pal), tv.pixel_aspect());
				}
				Keycode::P => {
					pal = !pal;
					if pal && !pal_colours {
						pal_colours = true;
						palette = make_palette(pal_colours, model);
					}
					tv = tv_system(pal);
					fit_height(canvas.window_mut(), view(border, pal), tv.pixel_aspect());
					set_refresh_rate(canvas.window_mut(), fullscreen_rate(pal));
					atari = Atari::new(&rom, &os_font, pal, seed);
					atari.game.set_river(river_seed, start_bridge);
					pending = 0.0;
					state_note.clear();
				}
				Keycode::F7 => {
					atari.save_state();
					state_note = " - state saved".into();
				}
				Keycode::F8 => {
					state_note = if atari.load_state() { " - state loaded".into() } else { " - no state saved (F7)".into() };
				}
				_ => continue,
			}
			let _ = canvas.window_mut().set_title(&title(pal, pal_colours, model, filter, &state_note));
		}

		// the game: at the display's rate divided by a whole number where that is close to the
		// Atari's, otherwise at the Atari's own
		let now = Instant::now();
		let dt = (now - last).as_secs_f64().min(0.1);
		last = now;
		let display = refresh_rate(canvas.window());
		let pace = pace_for(display, tv.frame_rate());
		pending += dt * pace.rate;
		let vsync_paced = pace.refreshes_per_frame > 0 && present_waited;
		if vsync_paced {
			// the last picture waited for the refresh: the refreshes pace the loop, a pass each;
			// small timing jitter is rounded to whole refreshes
			let step = 1.0 / pace.refreshes_per_frame as f64;
			let steps = (pending / step).round();
			if (pending - steps * step).abs() < step / 4.0 {
				pending = steps * step;
			}
		}
		if pending < 1.0 && !vsync_paced {
			// no new frame yet: wait for it instead of drawing the same picture again
			std::thread::sleep(Duration::from_secs_f64((1.0 - pending) / pace.rate));
			continue;
		}
		if pending >= 1.0 {
			let t0 = Instant::now();
			let input = read_controls(&events.keyboard_state(), &pad_state, &mut sticks, pad_console);
			while pending >= 1.0 {
				atari.frame(&input);
				pending -= 1.0;
				stats.frames += 1;
			}
			stats.emulation += t0.elapsed();
		}
		// the sound: each frame's resampled to its real length when the game runs at the
		// display's rate (the pitch follows the speed), and the queue kept near 50 ms, the rate
		// nudged by up to 0.5% either way
		let mut queued_ms = 0.0;
		if let Some(stream) = &audio {
			if stream.queued_bytes().unwrap_or(0) > 2 * SAMPLE_RATE / 5 {
				let _ = stream.clear();
			}
			let _ = stream.put_data_i16(&atari.audio);
			let queued = stream.queued_bytes().unwrap_or(0) as f64 / 2.0;
			queued_ms = 1000.0 * queued / SAMPLE_RATE as f64;
			let target = SAMPLE_RATE as f64 * 0.05;
			let correction = 1.0 + 0.005 * ((target - queued) / target).clamp(-1.0, 1.0);
			atari.pokey.set_sample_rate(SAMPLE_RATE as f64 * tv.frame_rate() / pace.rate * correction);
		}
		atari.audio.clear();

		show(&atari, &palette, &mut pixels, &mut texture);
		draw(&mut canvas, &creator, &mut texture, &mut sharp, filter, view(border, pal), tv.pixel_aspect());
		let t1 = Instant::now();
		canvas.present();
		let present = t1.elapsed();
		present_waited = display > 0.0 && present.as_secs_f64() > 0.25 / display;
		stats.present += present;
		stats.pictures += 1;
		if stats_on && now - stats_since >= Duration::from_secs(1) {
			let sec = (now - stats_since).as_secs_f64();
			let per = stats.pictures.max(1) as f64;
			eprintln!(
				"{:.1} frames/s, {:.1} pictures/s; emulation {:.2} ms, present (incl. vsync wait) {:.2} ms per picture; sound queued {:.0} ms",
				stats.frames as f64 / sec,
				stats.pictures as f64 / sec,
				stats.emulation.as_secs_f64() * 1000.0 / per,
				stats.present.as_secs_f64() * 1000.0 / per,
				queued_ms
			);
			stats = Stats::default();
			stats_since = now;
		}
	}
}
