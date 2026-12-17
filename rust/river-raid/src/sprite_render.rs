//! The river area drawn on the GPU (render "sprites", G switches; port/sdl/sprite_render.h's
//! Rust counterpart): what Game::draw_river() draws pixel by pixel, put together from textures:
//! - the river's lines: a ring of 256 rows (a texture), each line drawn into its row once, when
//!   it is new on screen or its colours changed; shown by two copies at the frame's scroll;
//! - each object: a picture made from the cartridge's shape and colour tables the first time it
//!   is needed, a row's colour in it, 2 pixels a dot, stretched x2 or x4 for the wide ones;
//! - the plane, the tank and its shell: white pictures of their shapes, coloured by the
//!   texture's colour modulation;
//! - the plane's bullet and the helicopter's missile: filled rectangles;
//!
//! all in the order draw_river() draws them, clipped to the river's area, into a target texture
//! the picture's size, over which the rest of the picture (the panel, the scrolling line) is
//! copied from the pixels' texture. capture() takes what the frame shows when draw_river()
//! would draw it (the game goes on before the picture is drawn, and a reset clears the river).

use std::collections::HashMap;

use rr_core::game::Game;
use rr_core::objects::slotflag;
use rr_core::river_draw::ROW_WIDTH;
use rr_core::river_gen::{line_bytes, Decoration, Shores, LINE_BYTES};
use rr_core::rom::Rom;
use sdl3::pixels::{PixelFormat, PixelFormatEnum};
use sdl3::rect::Rect;
use sdl3::render::{BlendMode, FRect, ScaleMode, Texture, TextureCreator, WindowCanvas};
use sdl3::video::WindowContext;

const RIVER_FIRST_LINE: i32 = 28;
const RIVER_LINES: usize = 160;
const FIRST_COLUMN: i32 = 24;
const LAST_COLUMN: i32 = 359;
const RING: usize = 256;

fn dot_width(size: u8) -> i32 {
	match size & 3 {
		3 => 4,
		1 => 2,
		_ => 1,
	}
}

/// A river line shown: what it is drawn from.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Line {
	pub shores: Shores,
	pub deco: Option<(Decoration, i32)>,
	pub bank: u8,
}

#[derive(Clone, Copy, Default)]
pub struct Object {
	shapes: u16,
	colours: u16,
	height: u8,
	top: i32,
	x: u8,
	size: u8,
}

/// What a frame shows in the river area.
#[derive(Clone, Default)]
pub struct Frame {
	pub valid: bool,
	river_count: i64,
	lines: Vec<Line>,
	colour_edge: u8,
	colour_water: u8,
	objects: Vec<Object>,
	sprites_shown: bool,
	plane: u16,
	tank: u16,
	shell: u16,
	plane_x: u8,
	plane_colour: u8,
	tank_x: u8,
	tank_y: u8,
	shell_x: u8,
	shell_y: u8,
	shell_colour: u8,
	bullet: Option<i32>,
	missile: Option<(u8, u8)>,
}

/// The frame's river area as draw_river() would draw it now.
pub fn capture(rom: &Rom, g: &Game, f: &mut Frame) {
	let river = g.river();
	let screen_on = g.console().screen_on != 0;
	f.valid = true;
	f.river_count = river.count;
	f.lines.clear();
	for k in 0..river.lines.len().min(RIVER_LINES) {
		let n = river.count - 1 - k as i64;
		// the last decoration on it, as River::line_bytes
		let deco = river.decorations.iter().rev().find(|d| n >= d.line && n < d.line + d.rows as i64);
		f.lines.push(Line {
			shores: river.lines.get(k).shores,
			deco: deco.map(|d| (*d, (n - d.line) as i32)),
			bank: if screen_on && k < river.line_bank.len() { *river.line_bank.get(k) } else { g.colour_bank() },
		});
	}
	f.colour_edge = g.colour_edge();
	f.colour_water = g.colour_water();
	let objs = &g.world().objects;
	f.objects.clear();
	for o in g.obj_rows() {
		let sl = &objs.slot[o.slot as usize];
		if sl.kind <= 1 {
			continue; // the ROM's empty shape: nothing drawn
		}
		let height = rom.object_height(sl.ty);
		f.objects.push(Object {
			shapes: rom.shape_address(sl.kind as i32 + if sl.flags & slotflag::FACING_LEFT != 0 { 0x10 } else { 0 }),
			colours: rom.colours_address(sl.ty),
			height,
			// its rows top, top - 1... from line first: the picture's (height down to 0) top
			// row height - top rows above it
			top: o.first - (height as i32 - o.top),
			x: o.x,
			size: o.size,
		});
	}
	f.sprites_shown = g.sprites_shown();
	if !f.sprites_shown {
		return;
	}
	let plane = g.plane();
	f.plane = rom.plane_shape(plane.frame as i32);
	f.plane_x = plane.x;
	f.plane_colour = if g.match_().player != 0 { 0x8E } else { 0x1E };
	let b = g.bullet();
	f.bullet = if b.shown() { Some(b.top()) } else { None };
	f.tank = rom.tank_shape(objs.tank.kind as i32);
	f.tank_x = objs.tank.x;
	f.tank_y = objs.tank.y;
	f.missile = if objs.missile.x != 0 && objs.missile.y >= 0x1C { Some((objs.missile.x, objs.missile.y)) } else { None };
	f.shell = rom.shell_shape(objs.shell.frame as i32);
	f.shell_x = objs.shell.x;
	f.shell_y = objs.shell.y;
	f.shell_colour = objs.shell.colour;
}

#[derive(Clone, Copy, PartialEq)]
struct RingKey {
	line: Line,
	edge: u8,
	water: u8,
	palette_hash: u32,
}

/// A picture's key: shapes, colours (0: white), rows, white.
type PictureKey = (u16, u16, i32, bool);

pub struct SpriteRender<'r, 't> {
	rom: &'r Rom,
	creator: &'t TextureCreator<WindowContext>,
	ring: Option<Texture<'t>>,
	ring_keys: Vec<Option<RingKey>>,
	palette_hash: u32,
	pictures: HashMap<PictureKey, Texture<'t>>,
	/// The picture put together (the picture's size)
	pub layers: Option<Texture<'t>>,
	scratch: Vec<u32>,
}

fn bytes(p: &[u32]) -> Vec<u8> {
	p.iter().flat_map(|c| c.to_ne_bytes()).collect()
}

impl<'r, 't> SpriteRender<'r, 't> {
	pub fn new(rom: &'r Rom, creator: &'t TextureCreator<WindowContext>) -> Self {
		SpriteRender {
			rom,
			creator,
			ring: None,
			ring_keys: vec![None; RING],
			palette_hash: 0,
			pictures: HashMap::new(),
			layers: None,
			scratch: Vec::new(),
		}
	}

	fn texture(&self, w: u32, h: u32, opaque: bool) -> Option<Texture<'t>> {
		let mut t = self.creator.create_texture_static(PixelFormat::from(PixelFormatEnum::ARGB8888), w, h).ok()?;
		t.set_scale_mode(ScaleMode::Nearest);
		t.set_blend_mode(if opaque { BlendMode::None } else { BlendMode::Blend });
		Some(t)
	}

	/// A shape's rows, 2 pixels a dot: white with its rows top down, or each row in its own
	/// colour with its rows bottom up (the objects' tables).
	fn shape_pixels(&mut self, key: PictureKey, palette: &[u32; 256]) {
		let (shapes, colours, rows, white) = key;
		self.scratch.clear();
		self.scratch.resize(16 * rows as usize, 0);
		for r in 0..rows {
			let i = if white { r } else { rows - 1 - r };
			let bits = self.rom.at(shapes.wrapping_add(i as u16));
			let c = if white { 0xFFFF_FFFF } else { 0xFF00_0000 | palette[self.rom.at(colours.wrapping_add(i as u16)) as usize] };
			for b in 0..8 {
				if bits & (0x80 >> b) != 0 {
					let p = (16 * r + 2 * b) as usize;
					self.scratch[p] = c;
					self.scratch[p + 1] = c;
				}
			}
		}
	}

	fn ensure_palette(&mut self, palette: &[u32; 256]) {
		let mut h: u32 = 2166136261;
		for &c in palette {
			h = (h ^ (c & 0xFF_FFFF)).wrapping_mul(16777619);
		}
		if h == self.palette_hash && self.ring.is_some() {
			return;
		}
		self.palette_hash = h;
		if self.ring.is_none() {
			self.ring = self.texture(ROW_WIDTH as u32, RING as u32, true);
		}
		self.ring_keys.iter_mut().for_each(|k| *k = None);
		// the objects' pictures carry their colours: made again
		let keys: Vec<PictureKey> = self.pictures.keys().copied().filter(|k| !k.3).collect();
		for k in keys {
			self.shape_pixels(k, palette);
			let data = bytes(&self.scratch);
			if let Some(t) = self.pictures.get_mut(&k) {
				let _ = t.update(None, &data, 16 * 4);
			}
		}
	}

	fn picture(&mut self, shapes: u16, colours: u16, rows: i32, white: bool, palette: &[u32; 256]) -> Option<PictureKey> {
		let key = (shapes, if white { 0 } else { colours }, rows, white);
		if !self.pictures.contains_key(&key) {
			let mut t = self.texture(16, rows as u32, false)?;
			self.shape_pixels(key, palette);
			let _ = t.update(None, &bytes(&self.scratch), 16 * 4);
			self.pictures.insert(key, t);
		}
		Some(key)
	}

	/// The frame's river area and the rows from `pixels_from` of the pixels' texture (the
	/// picture's size, view_left: the screen buffer's column at its x 0) put together into
	/// `layers`. False: no render targets here.
	pub fn draw(
		&mut self,
		canvas: &mut WindowCanvas,
		f: &Frame,
		palette: &[u32; 256],
		view_left: i32,
		pixels: &Texture,
		pixels_from: i32,
	) -> bool {
		let (w, h) = (pixels.width(), pixels.height());
		if self.layers.is_none() {
			match self.creator.create_texture_target(PixelFormat::from(PixelFormatEnum::ARGB8888), w, h) {
				Ok(mut t) => {
					t.set_blend_mode(BlendMode::None);
					self.layers = Some(t);
				}
				Err(_) => return false,
			}
		}
		self.ensure_palette(palette);

		// the lines into the ring: line k (0 the newest) is line number river_count - 1 - k
		let ring_row = |n: i64| (RING as i64 - 1 - n.rem_euclid(RING as i64)) as usize;
		let lines = if f.valid && self.ring.is_some() { f.lines.len() } else { 0 };
		let mut row_pixels = [0u32; ROW_WIDTH];
		for k in 0..lines {
			let key = RingKey { line: f.lines[k], edge: f.colour_edge, water: f.colour_water, palette_hash: self.palette_hash };
			let row = ring_row(f.river_count - 1 - k as i64);
			if self.ring_keys[row] == Some(key) {
				continue;
			}
			let mut src = [0u8; LINE_BYTES];
			let l = &key.line;
			line_bytes(self.rom, &l.shores, l.deco.as_ref().map(|d| &d.0), l.deco.map_or(0, |d| d.1), &mut src);
			let colours =
				[palette[0], palette[l.bank as usize], palette[key.edge as usize], palette[key.water as usize]].map(|c| 0xFF00_0000 | c);
			for (b, &v) in src.iter().enumerate() {
				for p in 0..4 {
					let c = colours[((v >> (6 - 2 * p)) & 3) as usize];
					row_pixels[8 * b + 2 * p] = c;
					row_pixels[8 * b + 2 * p + 1] = c;
				}
			}
			if let Some(ring) = self.ring.as_mut() {
				let _ = ring.update(Rect::new(0, row as i32, ROW_WIDTH as u32, 1), &bytes(&row_pixels), ROW_WIDTH * 4);
			}
			self.ring_keys[row] = Some(key);
		}
		// the pictures needed, made first (the drawing below only borrows them)
		let mut draws: Vec<(PictureKey, FRect, u8)> = Vec::new();
		if f.valid {
			for o in &f.objects {
				let rows = o.height as i32 + 1;
				if let Some(k) = self.picture(o.shapes, o.colours, rows, false, palette) {
					let x = 2 * (o.x as i32 - 32) - view_left;
					draws.push((k, FRect::new(x as f32, (o.top - 8) as f32, (16 * dot_width(o.size)) as f32, rows as f32), 0));
				}
			}
		}

		let mut layers = self.layers.take().unwrap();
		let top = RIVER_FIRST_LINE - 8;
		let ok = canvas.with_texture_canvas(&mut layers, |c| {
			let rgb = |v: u32| sdl3::pixels::Color::RGB((v >> 16) as u8, (v >> 8) as u8, v as u8);
			c.set_clip_rect(None);
			c.set_draw_color(rgb(palette[0]));
			c.clear();
			c.set_clip_rect(Rect::new(FIRST_COLUMN - view_left, top, (LAST_COLUMN + 1 - FIRST_COLUMN) as u32, RIVER_LINES as u32));
			if lines > 0 {
				let ring = self.ring.as_ref().unwrap();
				let first = ring_row(f.river_count - 1);
				let part = lines.min(RING - first) as f32;
				let width = ROW_WIDTH as f32 - view_left as f32;
				let vl = view_left as f32;
				let _ = c.copy(ring, FRect::new(vl, first as f32, width, part), FRect::new(0.0, top as f32, width, part));
				if (part as usize) < lines {
					let rest = (lines - part as usize) as f32;
					let _ = c.copy(ring, FRect::new(vl, 0.0, width, rest), FRect::new(0.0, top as f32 + part, width, rest));
				}
			}
			for (k, dst) in draws.iter().map(|d| (d.0, d.1)) {
				let t = &self.pictures[&k];
				let _ = c.copy(t, FRect::new(0.0, 0.0, 16.0, k.2 as f32), dst);
			}
			if f.valid && f.sprites_shown {
				let mut white = |c: &mut WindowCanvas, shape: u16, rows: i32, x: u8, line: i32, colour: u8| {
					if let Some(k) = self.picture(shape, 0, rows, true, palette) {
						let t = self.pictures.get_mut(&k).unwrap();
						let m = palette[colour as usize];
						t.set_color_mod((m >> 16) as u8, (m >> 8) as u8, m as u8);
						let dst = FRect::new((2 * (x as i32 - 32) - view_left) as f32, (line - 8) as f32, 16.0, rows as f32);
						let _ = c.copy(t, FRect::new(0.0, 0.0, 16.0, rows as f32), dst);
					}
				};
				let fill = |c: &mut WindowCanvas, x: i32, y: i32, w: i32, h: i32, colour: u8| {
					c.set_draw_color(rgb(palette[colour as usize]));
					let _ = c.fill_rect(FRect::new(x as f32, y as f32, w as f32, h as f32));
				};
				white(c, f.plane, 14, f.plane_x, 0xAA, f.plane_colour);
				if let Some(top) = f.bullet {
					fill(c, 2 * (f.plane_x as i32 + 4 - 32) - view_left, top - 8, 2, 8, f.plane_colour);
				}
				white(c, f.tank, 11, f.tank_x, f.tank_y as i32, 0x00);
				if let Some((x, y)) = f.missile {
					fill(c, 2 * (x as i32 - 32) - view_left, y as i32 - 8, 8, 1, f.shell_colour);
				}
				white(c, f.shell, 16, f.shell_x, f.shell_y as i32, f.shell_colour);
			}
			// the rest of the picture: the pixels'
			c.set_clip_rect(None);
			let r = FRect::new(0.0, pixels_from as f32, w as f32, (h as i32 - pixels_from) as f32);
			let _ = c.copy(pixels, r, r);
		});
		self.layers = Some(layers);
		ok.is_ok()
	}

	/// The picture put together, 0xRRGGBB a pixel (for the checks).
	pub fn read(&mut self, canvas: &mut WindowCanvas) -> Option<Vec<u32>> {
		let layers = self.layers.as_mut()?;
		let (w, h) = (layers.width(), layers.height());
		let mut out = None;
		let _ = canvas.with_texture_canvas(layers, |c| {
			out = c.read_pixels(None).ok().and_then(|s| s.convert_format(PixelFormat::from(PixelFormatEnum::ARGB8888)).ok());
		});
		let s = out?;
		let pitch = s.pitch() as usize;
		s.with_lock(|p| {
			let mut v = Vec::with_capacity((w * h) as usize);
			for y in 0..h as usize {
				for x in 0..w as usize {
					let i = y * pitch + 4 * x;
					v.push(u32::from_ne_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]]) & 0xFF_FFFF);
				}
			}
			Some(v)
		})
	}
}
