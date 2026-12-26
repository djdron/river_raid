//! The river area drawn on the GPU (render "sprites", G switches; port/sdl/sprite_render.h's
//! Rust counterpart): what Game::draw_river() draws pixel by pixel, put together from textures:
//! - the river's lines: a ring of 256 rows (a texture), each line drawn into its row once, when
//!   it is new on screen or its colours changed; shown by two copies at the frame's scroll;
//! - the banks' decorations (houses, roads, mountains): one picture for each width in an
//!   atlas of their own (src/pics.asm's deco_pics on the Next and TS-Conf), its bank dots
//!   transparent, the edge's and the water's in the frame's colours (the water flashes after
//!   a bridge is hit); each run of lines showing one decoration's rows copied from it;
//! - the objects: one atlas of their pictures, each made from the cartridge's shape and colour
//!   tables the first time it is needed, 2 pixels a dot, stretched x2 or x4 for the wide ones;
//!   in colour indices with a palette where SDL has palette textures, else in colours, drawn
//!   again from the indices kept when the palette changes;
//! - the plane, the tank and its shell: white pictures of their shapes in the same atlas,
//!   coloured by the texture's colour modulation;
//! - the plane's bullet and the helicopter's missile: filled rectangles;
//!
//! all in the order draw_river() draws them, clipped to the river's area, into a target texture
//! the picture's size. Below the river, what draw_status_bar() draws, the same way: the panel's
//! grey, the fuel needle and the logo's rows as filled rectangles, each character of the
//! panel's 3 rows and of the scrolling line copied from one atlas of both character sets'
//! shapes (each shape once, white, drawn once) in its colour by the colour modulation, as ANTIC
//! draws text from character codes, the line at its fine scroll; so the pixels are not needed for the picture at all. capture() and capture_status()
//! take what the frame shows when draw_river() and draw_status_bar() would draw it (the game
//! goes on before the picture is drawn, and a reset clears the river).

use std::collections::HashMap;

use rr_core::game::{Game, COLOUR_EDGE, COLOUR_WATER, COLOUR_WATER_FLASH};
use rr_core::objects::slotflag;
use rr_core::river_draw::ROW_WIDTH;
use rr_core::river_gen::{line_bytes, Decoration, Shores, LINE_BYTES};
use rr_core::rom::Rom;
use rr_core::status_bar::{
	needle_position, status_layout, Charsets, Scroller, BACK_FIRST, BACK_LAST, NORMAL_LEFT, PANEL_BYTES, PANEL_COLOURS, PANEL_TOP,
	SCROLLER_CHARS, SCROLLER_COLOUR, VIS_FIRST, VIS_LAST,
};
use sdl3::pixels::{PixelFormat, PixelFormatEnum};
use sdl3::rect::Rect;
use sdl3::render::{BlendMode, FRect, ScaleMode, Texture, TextureCreator, WindowCanvas};
use sdl3::video::WindowContext;

const RIVER_FIRST_LINE: i32 = 28;
const RIVER_LINES: usize = 160;
const FIRST_COLUMN: i32 = 24;
const LAST_COLUMN: i32 = 359;
const RING: usize = 256;
/// The objects' atlas (palette textures).
const OBJ_ATLAS_WIDTH: usize = 128;
const OBJ_ATLAS_HEIGHT: usize = 256;
/// The decorations' atlas.
const DECO_ATLAS_WIDTH: usize = 128;
const DECO_ATLAS_HEIGHT: usize = 128;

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
	palette_hash: u32,
}

/// What draw_status_bar() draws (its arguments but the character sets).
#[derive(Clone)]
pub struct Status {
	pub valid: bool,
	panel: [u8; PANEL_BYTES],
	fuel: u8,
	scroller: Scroller,
	logo_x: u8,
	pal: bool,
	/// the panel's (panel_colours())
	colours: [u8; 4],
}

impl Default for Status {
	fn default() -> Self {
		Status {
			valid: false,
			panel: [0; PANEL_BYTES],
			fuel: 0,
			scroller: Scroller::default(),
			logo_x: 0,
			pal: false,
			colours: PANEL_COLOURS,
		}
	}
}

/// What draw_status_bar() would draw now.
pub fn capture_status(panel: &[u8; PANEL_BYTES], fuel: u8, scroller: &Scroller, logo_x: u8, pal: bool, colours: &[u8; 4], s: &mut Status) {
	*s = Status { valid: true, panel: *panel, fuel, scroller: *scroller, logo_x, pal, colours: *colours };
}

/// The atlas of the characters' shapes: 64 in a row, 16 x 8 each, white.
const ATLAS_WIDTH: usize = 64 * 16;
const ATLAS_ROWS: usize = 2;

/// SDL 3.4's palette textures (the sdl3 crate's bindings are 3.2's); build.rs sets sdl_palette
/// when the SDL linked has them.
#[cfg(sdl_palette)]
mod palette_sys {
	extern "C" {
		pub fn SDL_SetTexturePalette(texture: *mut sdl3::sys::render::SDL_Texture, palette: *mut sdl3::sys::pixels::SDL_Palette) -> bool;
	}
}

/// The atlas's index for white (the plane's, the tank's and the shell's pictures, coloured by
/// the modulation); the Atari colours from the next.
const WHITE: u8 = 1;

/// A white picture of the frame: shape, rows, its place in the atlas.
/// An error shown, the program ended.
fn fail_text(msg: &str) -> ! {
	eprintln!("River Raid: {msg}");
	let _ = sdl3::messagebox::show_simple_message_box(sdl3::messagebox::MessageBoxFlag::ERROR, "River Raid", msg, None);
	std::process::exit(1)
}

/// A decoration's picture in its atlas: bitmap, width (bytes), rows, its top in the atlas.
struct DecoPicture {
	bitmap: u16,
	width: u8,
	rows: i32,
	y: i32,
}

/// The decorations' colours' atlases: the edge and the water, the flashing water (a hit
/// bridge). While the screen is cleared (all colours 0) the first, made black by the colour
/// modulation (colour 0 is black in every palette).
const DECO_EDGE: [u8; 2] = [COLOUR_EDGE, COLOUR_EDGE];
const DECO_WATER: [u8; 2] = [COLOUR_WATER, COLOUR_WATER_FLASH];

struct White {
	shape: u16,
	rows: i32,
	place: Option<(i32, i32)>,
}

pub struct SpriteRender<'r, 't> {
	rom: &'r Rom,
	creator: &'t TextureCreator<WindowContext>,
	ring: Option<Texture<'t>>,
	/// Without palette textures two rings of colours, each line drawn into both: the edge and
	/// the water (ring), the edge and the flashing water (ring_flash: a hit bridge); while the
	/// screen is cleared (all colours 0) none drawn, the first shown black by the colour
	/// modulation.
	ring_flash: Option<Texture<'t>>,
	/// The ring as colour indices where SDL can (3.4): 0 the background, 1 the edges, 2 the
	/// water, from 4 the banks' colours (each colour its index, as they come); its palette gives
	/// the colours, so a colour change (the water flashing after a bridge is hit, another
	/// palette) only changes the palette, as a colour register on the Atari.
	ring_palette: *mut sdl3::sys::pixels::SDL_Palette,
	bank_index: [u8; 256],
	index_colour: [u8; 256],
	index_count: usize,
	ring_colours: Option<[u32; 256]>,
	/// The pictures (the objects', and the plane's, the tank's and the shell's white): one atlas,
	/// of colour indices where SDL has palette textures (index 0 transparent, WHITE, then the
	/// Atari colours as they come; its palette gives them, so another palette changes only it);
	/// all made at the start (all_pictures; a picture not made then is an error).
	obj_atlas: Option<Texture<'t>>,
	obj_palette: *mut sdl3::sys::pixels::SDL_Palette,
	obj_tried: bool,
	obj_places: HashMap<(u16, u16, i32), (i32, i32)>,
	obj_x: usize,
	obj_y: usize,
	obj_index: [u8; 256],
	obj_colour: [u8; 256],
	obj_count: usize,
	obj_colours: Option<[u32; 256]>,
	/// the atlas's indices, kept both ways; without palette textures the atlas holds colours,
	/// drawn from them (all again for another palette: obj_drawn, the palette's hash)
	obj_indexed: bool,
	obj_indices: Vec<u8>,
	obj_drawn: u32,
	/// The decorations' atlas: a picture for each width (3, 4, 5, 6, 8, 10 bytes), one under
	/// another, 8 pixels a byte, its last row at the top (the bitmap's first row is the lowest),
	/// a border of its own edge's pixels around it; the dots' values: 0 transparent (the bank's
	/// dots: the bank's colour of each line under them), 1 black, 2 the edge, 3 the water. With
	/// palette textures one atlas, its palette the frame's colours; else two of colours, both
	/// made at the start (DECO_EDGE, DECO_WATER); drawn again only for another palette
	/// (deco_drawn: its hash).
	deco_tried: bool,
	deco_atlas: [Option<Texture<'t>>; 2],
	deco_palette: *mut sdl3::sys::pixels::SDL_Palette,
	deco_argb: Option<[u32; 4]>,
	deco_drawn: Option<u32>,
	deco_indices: Vec<u8>,
	deco_pictures: Vec<DecoPicture>,
	ring_keys: Vec<Option<RingKey>>,
	palette_hash: u32,
	/// The picture put together (the picture's size)
	pub layers: Option<Texture<'t>>,
	charsets: Charsets,
	/// the panel's characters (3 rows) and the scrolling line's: textures and what they hold
	/// the atlases of the panel's characters (codes 0-255: 4 colours) and the scrolling line's
	/// (codes 0-63, one colour); drawn again for another palette
	/// The atlas of the panel's and the scrolling line's character sets' shapes, each shape once
	/// (the same letters are in both sets, at other codes); a code's place in it by set (0 the
	/// panel's, 1 the line's), None: blank. The sets do not change: drawn once.
	atlas: Option<Texture<'t>>,
	atlas_place: [[Option<u8>; 64]; 2],
}

fn bytes(p: &[u32]) -> Vec<u8> {
	p.iter().flat_map(|c| c.to_ne_bytes()).collect()
}

impl<'r, 't> SpriteRender<'r, 't> {
	pub fn new(rom: &'r Rom, charsets: Charsets, creator: &'t TextureCreator<WindowContext>) -> Self {
		SpriteRender {
			rom,
			creator,
			ring: None,
			ring_flash: None,
			ring_palette: std::ptr::null_mut(),
			bank_index: [0; 256],
			index_colour: [0; 256],
			index_count: 4,
			ring_colours: None,
			obj_atlas: None,
			obj_palette: std::ptr::null_mut(),
			obj_tried: false,
			obj_places: HashMap::new(),
			obj_x: 0,
			obj_y: 0,
			obj_index: [0; 256],
			obj_colour: [0; 256],
			obj_count: WHITE as usize + 1,
			obj_colours: None,
			obj_indexed: false,
			obj_indices: Vec::new(),
			obj_drawn: 0,
			deco_tried: false,
			deco_atlas: [None, None],
			deco_palette: std::ptr::null_mut(),
			deco_argb: None,
			deco_drawn: None,
			deco_indices: Vec::new(),
			deco_pictures: Vec::new(),
			ring_keys: vec![None; RING],
			palette_hash: 0,
			layers: None,
			charsets,
			atlas: None,
			atlas_place: [[None; 64]; 2],
		}
	}

	fn texture(&self, w: u32, h: u32, opaque: bool) -> Option<Texture<'t>> {
		let mut t = self.creator.create_texture_static(PixelFormat::from(PixelFormatEnum::ARGB8888), w, h).ok()?;
		t.set_scale_mode(ScaleMode::Nearest);
		t.set_blend_mode(if opaque { BlendMode::None } else { BlendMode::Blend });
		Some(t)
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
			if let Some((t, p)) = self.indexed_texture(ROW_WIDTH as u32, RING as u32, true) {
				self.ring = Some(t);
				self.ring_palette = p;
			}
			if self.ring.is_none() {
				self.ring = self.texture(ROW_WIDTH as u32, RING as u32, true);
				self.ring_flash = self.texture(ROW_WIDTH as u32, RING as u32, true);
			}
		}
		if self.ring_palette.is_null() {
			self.ring_keys.iter_mut().for_each(|k| *k = None); // (indices: only the palette changes)
		}
	}

	/// A texture of 8-bit colour indices with a palette of its own (opaque, blocky), the palette
	/// kept in ring_palette; None where SDL has no palette textures.
	/// (testing: RR_NO_PALETTE set, the way without palette textures, as on SDL2)
	#[cfg(sdl_palette)]
	fn indexed_texture(&self, w: u32, h: u32, opaque: bool) -> Option<(Texture<'t>, *mut sdl3::sys::pixels::SDL_Palette)> {
		if std::env::var_os("RR_NO_PALETTE").is_some() {
			return None;
		}
		let mut t = self.creator.create_texture_static(PixelFormat::from(PixelFormatEnum::Index8), w, h).ok()?;
		let p = unsafe {
			let p = sdl3::sys::pixels::SDL_CreatePalette(256);
			if p.is_null() {
				return None;
			}
			if !palette_sys::SDL_SetTexturePalette(t.raw(), p) {
				sdl3::sys::pixels::SDL_DestroyPalette(p);
				return None;
			}
			p
		};
		t.set_scale_mode(ScaleMode::Nearest);
		t.set_blend_mode(if opaque { BlendMode::None } else { BlendMode::Blend });
		Some((t, p))
	}
	#[cfg(not(sdl_palette))]
	fn indexed_texture(&self, _w: u32, _h: u32, _opaque: bool) -> Option<(Texture<'t>, *mut sdl3::sys::pixels::SDL_Palette)> {
		None
	}

	/// A palette's colours, 0xAARRGGBB each.
	fn set_palette(p: *mut sdl3::sys::pixels::SDL_Palette, argb: &[u32; 256]) {
		let c = argb.map(|v| sdl3::sys::pixels::SDL_Color { r: (v >> 16) as u8, g: (v >> 8) as u8, b: v as u8, a: (v >> 24) as u8 });
		unsafe {
			sdl3::sys::pixels::SDL_SetPaletteColors(p, c.as_ptr(), 0, 256);
		}
	}

	/// A picture made in the atlas (once), false if it does not fit: an object's (its tables
	/// bottom up), or with colours 0 a white one (top down); in a column 18 wide, top down, with
	/// a border of its own edge's pixels.
	fn object_place(&mut self, shapes: u16, colours: u16, rows: i32, palette: &[u32; 256]) -> bool {
		if self.obj_places.contains_key(&(shapes, colours, rows)) {
			return true;
		}
		let (w, h) = (18usize, rows as usize + 2);
		if h > OBJ_ATLAS_HEIGHT {
			return false;
		}
		if self.obj_y + h > OBJ_ATLAS_HEIGHT {
			self.obj_x += w;
			self.obj_y = 0;
		}
		// the colours this picture needs; false if the atlas or its indices are full
		let white = colours == 0;
		let mut seen = [false; 256];
		let mut needed = 0;
		for r in (0..rows).filter(|_| !white) {
			let c = self.rom.at(colours.wrapping_add(r as u16)) as usize;
			if self.obj_index[c] == 0 && !seen[c] {
				needed += 1;
			}
			seen[c] = true;
		}
		if self.obj_x + w > OBJ_ATLAS_WIDTH || self.obj_count + needed > 256 {
			return false;
		}
		let mut cell = vec![0u8; w * h];
		for r in 0..rows as usize {
			// (the objects' tables are bottom up)
			let i = if white { r } else { rows as usize - 1 - r };
			let bits = self.rom.at(shapes.wrapping_add(i as u16));
			let mut index = WHITE;
			if !white {
				let c = self.rom.at(colours.wrapping_add(i as u16)) as usize;
				if self.obj_index[c] == 0 {
					self.obj_colour[self.obj_count] = c as u8;
					self.obj_index[c] = self.obj_count as u8;
					self.obj_count += 1;
				}
				index = self.obj_index[c];
			}
			let row = &mut cell[w * (r + 1)..w * (r + 2)];
			for b in 0..8 {
				if bits & (0x80 >> b) != 0 {
					row[1 + 2 * b] = index;
					row[2 + 2 * b] = index;
				}
			}
			row[0] = row[1];
			row[17] = row[16];
		}
		cell.copy_within(w..2 * w, 0);
		cell.copy_within(w * (h - 2)..w * (h - 1), w * (h - 1));
		for r in 0..h {
			let at = (self.obj_y + r) * OBJ_ATLAS_WIDTH + self.obj_x;
			self.obj_indices[at..at + w].copy_from_slice(&cell[w * r..w * (r + 1)]);
		}
		if self.obj_indexed {
			if let Some(t) = self.obj_atlas.as_mut() {
				let _ = t.update(Rect::new(self.obj_x as i32, self.obj_y as i32, w as u32, h as u32), &cell, w);
			}
		} else {
			self.object_colours(self.obj_x, self.obj_y, w, h, palette);
		}
		self.obj_places.insert((shapes, colours, rows), (self.obj_x as i32 + 1, self.obj_y as i32 + 1));
		self.obj_y += h;
		true
	}

	/// A picture's place in the atlas (its top left); one not there ends the program.
	fn object_find(&self, shapes: u16, colours: u16, rows: i32) -> (i32, i32) {
		match self.obj_places.get(&(shapes, colours, rows)) {
			Some(&p) => p,
			None => Self::fail(shapes, colours, rows, "is not in the atlas"),
		}
	}

	/// A picture the atlas cannot have: the error shown, the program ended (all_pictures()
	/// missed a picture the game draws, or the atlas is too small for them).
	fn fail(shapes: u16, colours: u16, rows: i32, what: &str) -> ! {
		fail_text(&format!("GPU sprites: the picture of shapes ${shapes:04X}, colours ${colours:04X} (0: white), {rows} rows {what}."))
	}

	/// All the pictures into the atlas at the start, as the Next's and TS-Conf's ports make their
	/// sprites' (src/pics.asm, obj_pics and pl_frames): for each type 7-15 (the objects placed)
	/// the kinds it can have (its own, those next_kind() animates it into (kinds below $0C), an
	/// explosion's (2, 3 and on)), each also mirrored, in the type's colours, height + 1 rows;
	/// the plane's 10 frames, the tank's 8 and the shell's 7, white.
	fn all_pictures(&mut self, palette: &[u32; 256]) {
		let make = |s: &mut Self, shapes: u16, colours: u16, rows: i32| {
			if !s.object_place(shapes, colours, rows, palette) {
				Self::fail(shapes, colours, rows, "does not fit in the atlas");
			}
		};
		for ty in 7u8..16 {
			let mut reach = [false; 16];
			reach[ty as usize] = true;
			reach[2] = true;
			reach[3] = true;
			for _ in 0..16 {
				for k in 0u8..12 {
					if reach[k as usize] {
						reach[(self.rom.next_kind(k) & 15) as usize] = true;
					}
				}
			}
			// (0, 1: the empty shape, not drawn)
			for k in (2..16).filter(|&k| reach[k as usize]) {
				for mirrored in [0, 0x10] {
					let rows = self.rom.object_height(ty) as i32 + 1;
					make(self, self.rom.shape_address(k + mirrored), self.rom.colours_address(ty), rows);
				}
			}
		}
		for i in 0..10 {
			make(self, self.rom.plane_shape(i), 0, 14);
		}
		for i in 0..8 {
			make(self, self.rom.tank_shape(i), 0, 11);
		}
		for i in 0..7 {
			make(self, self.rom.shell_shape(i), 0, 16);
		}
	}

	/// The decorations' pictures into their atlas's indices, at the start: a picture for each
	/// width the generator can choose (the ROM's widths table, by the indices it uses: 0-7 on
	/// odd levels, by the river's width 2-$18 with an island's $0B added).
	fn deco_pictures(&mut self) {
		self.deco_indices = vec![0; DECO_ATLAS_WIDTH * DECO_ATLAS_HEIGHT];
		let mut y = 0usize;
		for i in 0..=0x18 {
			let width = self.rom.deco_width(i);
			if self.deco_pictures.iter().any(|p| p.width == width) {
				continue;
			}
			let rows = self.rom.deco_rows(width as i32) as usize;
			let bitmap = self.rom.deco_bitmap(width as i32);
			let (w, h) = (8 * width as usize + 2, rows + 2);
			if w > DECO_ATLAS_WIDTH || y + h > DECO_ATLAS_HEIGHT {
				fail_text(&format!("GPU sprites: the decoration {width} bytes wide, {rows} rows does not fit in its atlas."));
			}
			// black, the bank (none), the edge, the water
			const INDEX: [u8; 4] = [1, 0, 2, 3];
			for r in 0..rows {
				// (the first row the lowest)
				let at = (y + rows - r) * DECO_ATLAS_WIDTH;
				let row = &mut self.deco_indices[at..at + w];
				for b in 0..width as usize {
					let v = self.rom.at(bitmap.wrapping_add((r * width as usize + b) as u16));
					for p in 0..4 {
						let i = INDEX[((v >> (6 - 2 * p)) & 3) as usize];
						row[1 + 8 * b + 2 * p] = i;
						row[2 + 8 * b + 2 * p] = i;
					}
				}
				row[0] = row[1];
				row[w - 1] = row[w - 2];
			}
			let a = y * DECO_ATLAS_WIDTH;
			self.deco_indices.copy_within(a + DECO_ATLAS_WIDTH..a + DECO_ATLAS_WIDTH + w, a);
			let b = (y + h - 1) * DECO_ATLAS_WIDTH;
			self.deco_indices.copy_within(b - DECO_ATLAS_WIDTH..b - DECO_ATLAS_WIDTH + w, b);
			self.deco_pictures.push(DecoPicture { bitmap, width, rows: rows as i32, y: y as i32 + 1 });
			y += h;
		}
		if !self.deco_palette.is_null() {
			if let Some(t) = self.deco_atlas[0].as_mut() {
				let _ = t.update(None, &self.deco_indices, DECO_ATLAS_WIDTH);
			}
		}
	}

	/// The decorations' atlas's indices into colours' atlas `atlas`: the edge and the water in
	/// these colours.
	fn deco_colours_draw(&mut self, atlas: usize, edge: u8, water: u8, palette: &[u32; 256]) {
		let argb = [0, 0xFF00_0000 | palette[0], 0xFF00_0000 | palette[edge as usize], 0xFF00_0000 | palette[water as usize]];
		let out: Vec<u32> = self.deco_indices.iter().map(|&i| argb[i as usize]).collect();
		if let Some(t) = self.deco_atlas[atlas].as_mut() {
			let _ = t.update(None, &bytes(&out), DECO_ATLAS_WIDTH * 4);
		}
	}

	/// The decorations' atlas for this frame (made the first time, its colours set): which one,
	/// and whether it is drawn black.
	fn deco_atlas_for(&mut self, f: &Frame, palette: &[u32; 256]) -> Option<(usize, bool)> {
		if !self.deco_tried {
			self.deco_tried = true;
			if let Some((t, p)) = self.indexed_texture(DECO_ATLAS_WIDTH as u32, DECO_ATLAS_HEIGHT as u32, false) {
				self.deco_atlas[0] = Some(t);
				self.deco_palette = p;
			} else {
				for a in 0..2 {
					self.deco_atlas[a] = self.texture(DECO_ATLAS_WIDTH as u32, DECO_ATLAS_HEIGHT as u32, false);
				}
			}
			self.deco_pictures();
		}
		self.deco_atlas[0].as_ref()?;
		if !self.deco_palette.is_null() {
			let argb = [
				0,
				0xFF00_0000 | palette[0],
				0xFF00_0000 | palette[f.colour_edge as usize],
				0xFF00_0000 | palette[f.colour_water as usize],
			];
			if self.deco_argb != Some(argb) {
				let mut all = [0u32; 256];
				all[..4].copy_from_slice(&argb);
				Self::set_palette(self.deco_palette, &all);
				self.deco_argb = Some(argb);
			}
			return Some((0, false));
		}
		if self.deco_drawn != Some(self.palette_hash) {
			// at the start, and for another palette
			for a in 0..2 {
				self.deco_colours_draw(a, DECO_EDGE[a], DECO_WATER[a], palette);
			}
			self.deco_drawn = Some(self.palette_hash);
		}
		if f.colour_edge == 0 && f.colour_water == 0 {
			// the screen being cleared: black
			return Some((0, true));
		}
		let Some(atlas) = (0..2).find(|&a| f.colour_edge == DECO_EDGE[a] && f.colour_water == DECO_WATER[a]) else {
			fail_text(&format!(
				"GPU sprites: no decorations' atlas for the edge ${:02X} and the water ${:02X}.",
				f.colour_edge, f.colour_water
			));
		};
		Some((atlas, false))
	}

	/// The decorations over the ring: each run of lines showing the same decoration's rows (a
	/// line shows the last one on it, as River::line_bytes), from its picture, at its byte (8
	/// pixels a byte, none past the line's 48): (source, destination).
	fn deco_draws(&self, f: &Frame, view_left: i32) -> Vec<(FRect, FRect)> {
		let top = RIVER_FIRST_LINE - 8;
		let mut draws = Vec::new();
		let lines = f.lines.len();
		let mut k = 0;
		while k < lines {
			let Some((d, row_top)) = f.lines[k].deco else {
				k += 1;
				continue;
			};
			// the run: older lines (k up) show its rows down to 0
			let mut end = k + 1;
			while end < lines && matches!(f.lines[end].deco, Some((e, _)) if e.line == d.line && e.bitmap == d.bitmap) {
				end += 1;
			}
			let Some(pic) = self.deco_pictures.iter().find(|p| p.width == d.width && p.bitmap == d.bitmap) else {
				fail_text(&format!("GPU sprites: the decoration {} bytes wide at ${:04X} is not in its atlas.", d.width, d.bitmap));
			};
			let w = 8 * (d.width as i32).min(LINE_BYTES as i32 - d.pos as i32);
			if w > 0 {
				let n = (end - k) as f32;
				draws.push((
					FRect::new(1.0, (pic.y + pic.rows - 1 - row_top) as f32, w as f32, n),
					FRect::new((8 * d.pos as i32 - view_left) as f32, (top + k as i32) as f32, w as f32, n),
				));
			}
			k = end;
		}
		draws
	}

	/// A rectangle of the atlas's indices into the colours' atlas.
	fn object_colours(&mut self, x: usize, y: usize, w: usize, h: usize, palette: &[u32; 256]) {
		let mut out = vec![0u32; w * h];
		for r in 0..h {
			for c in 0..w {
				let i = self.obj_indices[(y + r) * OBJ_ATLAS_WIDTH + x + c];
				out[r * w + c] = match i {
					0 => 0,
					WHITE => 0xFFFF_FFFF,
					_ => 0xFF00_0000 | palette[self.obj_colour[i as usize] as usize],
				};
			}
		}
		if let Some(t) = self.obj_atlas.as_mut() {
			let _ = t.update(Rect::new(x as i32, y as i32, w as u32, h as u32), &bytes(&out), w * 4);
		}
	}

	/// The frame's river area and the rows below it put together into `layers` (w x h, the
	/// picture's size; view_left: the screen buffer's column at its x 0). False: no render
	/// targets here.
	#[allow(clippy::too_many_arguments)]
	pub fn draw(
		&mut self,
		canvas: &mut WindowCanvas,
		f: &Frame,
		st: &Status,
		palette: &[u32; 256],
		view_left: i32,
		w: u32,
		h: u32,
	) -> bool {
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
		// (the rows drawn again go up in runs, one upload a run: all 160 at once for another
		// palette)
		let indexed = !self.ring_palette.is_null();
		// without palette textures: the ring of the frame's colours (the screen being cleared:
		// none drawn, the first shown black)
		let cleared = !indexed && f.colour_edge == 0 && f.colour_water == 0;
		let flash = !indexed && !cleared && f.colour_water == COLOUR_WATER_FLASH;
		if !indexed && !cleared && (f.colour_edge != COLOUR_EDGE || (f.colour_water != COLOUR_WATER && !flash)) {
			fail_text(&format!("GPU sprites: no ring for the edge ${:02X} and the water ${:02X}.", f.colour_edge, f.colour_water));
		}
		let lines_drawn = if cleared { 0 } else { lines };
		let mut ring_pixels = vec![0u32; if indexed { 0 } else { RING * ROW_WIDTH }];
		let mut ring_flash = vec![0u32; if indexed { 0 } else { RING * ROW_WIDTH }];
		let mut ring_indices = vec![0u8; if indexed { RING * ROW_WIDTH } else { 0 }];
		let mut dirty = [false; RING];
		let mut k = 0;
		while k < lines_drawn {
			// (with the indices the colours are in the palette, not in the row)
			// (the decorations are not in the ring: draw_decorations)
			let line = Line { deco: None, ..f.lines[k] };
			let key = RingKey { line, palette_hash: if indexed { 0 } else { self.palette_hash } };
			let row = ring_row(f.river_count - 1 - k as i64);
			k += 1;
			if self.ring_keys[row] == Some(key) {
				continue;
			}
			let mut src = [0u8; LINE_BYTES];
			let l = &key.line;
			line_bytes(self.rom, &l.shores, None, 0, &mut src);
			if indexed {
				if self.bank_index[l.bank as usize] == 0 {
					if self.index_count > 255 {
						// more bank colours than indices: all made again
						self.bank_index = [0; 256];
						self.ring_keys.iter_mut().for_each(|k| *k = None);
						self.index_count = 4;
						k = 0;
						continue;
					}
					self.index_colour[self.index_count] = l.bank;
					self.bank_index[l.bank as usize] = self.index_count as u8;
					self.index_count += 1;
				}
				let indices = [0, self.bank_index[l.bank as usize], 1, 2];
				let out = &mut ring_indices[row * ROW_WIDTH..(row + 1) * ROW_WIDTH];
				for (b, &v) in src.iter().enumerate() {
					for p in 0..4 {
						let c = indices[((v >> (6 - 2 * p)) & 3) as usize];
						out[8 * b + 2 * p] = c;
						out[8 * b + 2 * p + 1] = c;
					}
				}
				self.ring_keys[row] = Some(key);
				dirty[row] = true;
				continue;
			}
			// into both rings
			let colours = [palette[0], palette[l.bank as usize], palette[COLOUR_EDGE as usize], palette[COLOUR_WATER as usize]]
				.map(|c| 0xFF00_0000 | c);
			let water_flash = 0xFF00_0000 | palette[COLOUR_WATER_FLASH as usize];
			for (b, &v) in src.iter().enumerate() {
				for p in 0..4 {
					let i = ((v >> (6 - 2 * p)) & 3) as usize;
					let at = row * ROW_WIDTH + 8 * b + 2 * p;
					ring_pixels[at] = colours[i];
					ring_pixels[at + 1] = colours[i];
					let c = if i == 3 { water_flash } else { colours[i] };
					ring_flash[at] = c;
					ring_flash[at + 1] = c;
				}
			}
			self.ring_keys[row] = Some(key);
			dirty[row] = true;
		}
		let mut row = 0;
		while row < RING {
			if !dirty[row] {
				row += 1;
				continue;
			}
			let mut end = row;
			while end < RING && dirty[end] {
				end += 1;
			}
			if let Some(ring) = self.ring.as_mut() {
				let rect = Rect::new(0, row as i32, ROW_WIDTH as u32, (end - row) as u32);
				if indexed {
					let _ = ring.update(rect, &ring_indices[row * ROW_WIDTH..end * ROW_WIDTH], ROW_WIDTH);
				} else {
					let _ = ring.update(rect, &bytes(&ring_pixels[row * ROW_WIDTH..end * ROW_WIDTH]), ROW_WIDTH * 4);
					if let Some(t) = self.ring_flash.as_mut() {
						let _ = t.update(rect, &bytes(&ring_flash[row * ROW_WIDTH..end * ROW_WIDTH]), ROW_WIDTH * 4);
					}
				}
			}
			row = end;
		}
		if indexed {
			// the colours: 0 the background, 1 the edges, 2 the water, from 4 the banks
			let mut colours = [0u32; 256];
			colours[0] = palette[0];
			colours[1] = palette[f.colour_edge as usize];
			colours[2] = palette[f.colour_water as usize];
			for i in 4..self.index_count {
				colours[i] = palette[self.index_colour[i] as usize];
			}
			if self.ring_colours != Some(colours) {
				Self::set_palette(self.ring_palette, &colours.map(|c| 0xFF00_0000 | c));
				self.ring_colours = Some(colours);
			}
		}
		// the atlases of the panel's and the scrolling line's characters
		if st.valid && self.atlas.is_none() {
			self.atlas = self.texture(ATLAS_WIDTH as u32, (8 * ATLAS_ROWS) as u32, false);
			let mut out = vec![0u32; ATLAS_WIDTH * 8 * ATLAS_ROWS];
			let mut shapes: Vec<[u8; 8]> = Vec::new();
			for (set, chars) in [&self.charsets.panel, &self.charsets.scroller].into_iter().enumerate() {
				for c in 0..64 {
					let mut g = [0u8; 8];
					g.copy_from_slice(&chars[c * 8..c * 8 + 8]);
					if g == [0; 8] {
						self.atlas_place[set][c] = None; // blank: nothing to draw
						continue;
					}
					let i = shapes.iter().position(|s| *s == g).unwrap_or_else(|| {
						let i = shapes.len();
						let (x0, y0) = (i % 64 * 16, i / 64 * 8);
						for (row, &bits) in g.iter().enumerate() {
							for bit in 0..8 {
								if bits & (0x80 >> bit) != 0 {
									out[(y0 + row) * ATLAS_WIDTH + x0 + 2 * bit] = 0xFFFF_FFFF;
									out[(y0 + row) * ATLAS_WIDTH + x0 + 2 * bit + 1] = 0xFFFF_FFFF;
								}
							}
						}
						shapes.push(g);
						i
					});
					self.atlas_place[set][c] = Some(i as u8);
				}
			}
			if let Some(t) = self.atlas.as_mut() {
				let _ = t.update(None, &bytes(&out), ATLAS_WIDTH * 4);
			}
		}
		// the objects' atlas: the pictures placed (new colours given indices) and the palette set
		// first, then drawn; without palette textures in colours (a streaming texture: SDL's
		// software renderer keeps a static one with alpha run-length encoded, and an update of a
		// part of it loses the rest)
		if !self.obj_tried {
			self.obj_tried = true;
			if let Some((t, p)) = self.indexed_texture(OBJ_ATLAS_WIDTH as u32, OBJ_ATLAS_HEIGHT as u32, false) {
				self.obj_atlas = Some(t);
				self.obj_palette = p;
				self.obj_indexed = true;
			} else if let Ok(mut t) = self.creator.create_texture_streaming(
				PixelFormat::from(PixelFormatEnum::ARGB8888),
				OBJ_ATLAS_WIDTH as u32,
				OBJ_ATLAS_HEIGHT as u32,
			) {
				t.set_scale_mode(ScaleMode::Nearest);
				t.set_blend_mode(BlendMode::Blend);
				self.obj_atlas = Some(t);
			}
			self.obj_indices = vec![0; OBJ_ATLAS_WIDTH * OBJ_ATLAS_HEIGHT];
			if self.obj_atlas.is_some() {
				self.all_pictures(palette);
			}
		}
		// the pictures' places (all made at the start): the objects', then the plane's, the
		// tank's and the shell's (white)
		let mut atlas_draws: Vec<(FRect, FRect)> = Vec::new();
		let mut whites = [
			White { shape: f.plane, rows: 14, place: None },
			White { shape: f.tank, rows: 11, place: None },
			White { shape: f.shell, rows: 16, place: None },
		];
		if f.valid && self.obj_atlas.is_some() {
			for o in &f.objects {
				let rows = o.height as i32 + 1;
				let (x, y) = self.object_find(o.shapes, o.colours, rows);
				let dx = 2 * (o.x as i32 - 32) - view_left;
				atlas_draws.push((
					FRect::new(x as f32, y as f32, 16.0, rows as f32),
					FRect::new(dx as f32, (o.top - 8) as f32, (16 * dot_width(o.size)) as f32, rows as f32),
				));
			}
			if f.sprites_shown {
				for w in whites.iter_mut() {
					w.place = Some(self.object_find(w.shape, 0, w.rows));
				}
			}
			if self.obj_indexed {
				let mut argb = [0u32; 256]; // index 0: transparent
				argb[WHITE as usize] = 0xFFFF_FFFF;
				for i in WHITE as usize + 1..self.obj_count {
					argb[i] = 0xFF00_0000 | palette[self.obj_colour[i] as usize];
				}
				if self.obj_colours != Some(argb) {
					Self::set_palette(self.obj_palette, &argb);
					self.obj_colours = Some(argb);
				}
			} else if self.obj_drawn != self.palette_hash {
				// another palette: the colours drawn again
				self.object_colours(0, 0, OBJ_ATLAS_WIDTH, OBJ_ATLAS_HEIGHT, palette);
				self.obj_drawn = self.palette_hash;
			}
		}

		let deco_atlas = if lines > 0 { self.deco_atlas_for(f, palette) } else { None };
		let deco_draws = if deco_atlas.is_some() { self.deco_draws(f, view_left) } else { Vec::new() };

		let mut layers = self.layers.take().unwrap();
		let top = RIVER_FIRST_LINE - 8;
		let ok = canvas.with_texture_canvas(&mut layers, |c| {
			let rgb = |v: u32| sdl3::pixels::Color::RGB((v >> 16) as u8, (v >> 8) as u8, v as u8);
			c.set_clip_rect(None);
			c.set_draw_color(rgb(palette[0]));
			c.clear();
			c.set_clip_rect(Rect::new(FIRST_COLUMN - view_left, top, (LAST_COLUMN + 1 - FIRST_COLUMN) as u32, RIVER_LINES as u32));
			if lines > 0 {
				let ring = if flash { self.ring_flash.as_mut() } else { self.ring.as_mut() }.unwrap();
				let m = if cleared { 0 } else { 255 };
				ring.set_color_mod(m, m, m);
				let first = ring_row(f.river_count - 1);
				let part = lines.min(RING - first) as f32;
				let width = ROW_WIDTH as f32 - view_left as f32;
				let vl = view_left as f32;
				let _ = c.copy(ring, FRect::new(vl, first as f32, width, part), FRect::new(0.0, top as f32, width, part));
				if (part as usize) < lines {
					let rest = (lines - part as usize) as f32;
					let _ = c.copy(ring, FRect::new(vl, 0.0, width, rest), FRect::new(0.0, top as f32 + part, width, rest));
				}
				ring.set_color_mod(255, 255, 255);
			}
			if let Some((a, black)) = deco_atlas {
				if let Some(t) = self.deco_atlas[a].as_mut() {
					if black {
						t.set_color_mod(0, 0, 0);
					}
					for &(src, dst) in &deco_draws {
						let _ = c.copy(t, src, dst);
					}
					t.set_color_mod(255, 255, 255);
				}
			}
			if let Some(t) = self.obj_atlas.as_ref() {
				for &(src, dst) in &atlas_draws {
					let _ = c.copy(t, src, dst);
				}
			}
			if f.valid && f.sprites_shown {
				let mut white = |c: &mut WindowCanvas, w: &White, x: u8, line: i32, colour: u8| {
					if let (Some((sx, sy)), Some(t)) = (w.place, self.obj_atlas.as_mut()) {
						let m = palette[colour as usize];
						t.set_color_mod((m >> 16) as u8, (m >> 8) as u8, m as u8);
						let rows = w.rows as f32;
						let dst = FRect::new((2 * (x as i32 - 32) - view_left) as f32, (line - 8) as f32, 16.0, rows);
						let _ = c.copy(t, FRect::new(sx as f32, sy as f32, 16.0, rows), dst);
						t.set_color_mod(255, 255, 255);
					}
				};
				let fill = |c: &mut WindowCanvas, x: i32, y: i32, w: i32, h: i32, colour: u8| {
					c.set_draw_color(rgb(palette[colour as usize]));
					let _ = c.fill_rect(FRect::new(x as f32, y as f32, w as f32, h as f32));
				};
				white(c, &whites[0], f.plane_x, 0xAA, f.plane_colour);
				if let Some(top) = f.bullet {
					fill(c, 2 * (f.plane_x as i32 + 4 - 32) - view_left, top - 8, 2, 8, f.plane_colour);
				}
				white(c, &whites[1], f.tank_x, f.tank_y as i32, 0x00);
				if let Some((x, y)) = f.missile {
					fill(c, 2 * (x as i32 - 32) - view_left, y as i32 - 8, 8, 1, f.shell_colour);
				}
				white(c, &whites[2], f.shell_x, f.shell_y as i32, f.shell_colour);
			}
			// below the river, in draw_status_bar()'s order, clipped to columns VIS_FIRST..=VIS_LAST
			if st.valid {
				let layout = status_layout(st.pal);
				let top = (RIVER_FIRST_LINE - 8) + RIVER_LINES as i32;
				c.set_clip_rect(Rect::new(VIS_FIRST - view_left, top, (VIS_LAST + 1 - VIS_FIRST) as u32, (h as i32 - top).max(0) as u32));
				let fill = |c: &mut WindowCanvas, x: i32, y: i32, w: i32, h: i32, colour: u8| {
					c.set_draw_color(rgb(palette[colour as usize]));
					let _ = c.fill_rect(FRect::new(x as f32, y as f32, w as f32, h as f32));
				};
				fill(
					c,
					BACK_FIRST as i32 - view_left,
					PANEL_TOP as i32,
					(BACK_LAST + 1 - BACK_FIRST) as i32,
					(layout.panel_bottom + 1 - PANEL_TOP) as i32,
					0x06,
				);
				fill(c, 2 * (needle_position(st.fuel) - 32) - view_left, layout.needle_top as i32, 4, 10, 0x1E);
				// a character of a set: its shape's place in the atlas, in its colour, to column x of row y
				let places = self.atlas_place;
				let character = |c: &mut WindowCanvas, atlas: &mut Texture, set: usize, code: u8, colour: u8, x: i32, y: usize| {
					if let Some(i) = places[set][(code & 0x3F) as usize] {
						let m = palette[colour as usize];
						atlas.set_color_mod((m >> 16) as u8, (m >> 8) as u8, m as u8);
						let src = FRect::new((i as usize % 64 * 16) as f32, (i as usize / 64 * 8) as f32, 16.0, 8.0);
						let _ = c.copy(atlas, src, FRect::new((x - view_left) as f32, y as f32, 16.0, 8.0));
					}
				};
				if let Some(t) = self.atlas.as_mut() {
					for (r, &row) in layout.rows.iter().enumerate() {
						for col in 0..20 {
							let code = st.panel[r * 20 + col];
							character(c, t, 0, code, st.colours[(code >> 6) as usize], NORMAL_LEFT + 16 * col as i32, row);
						}
					}
				}
				for k in 0..7 {
					let colour = self.rom.logo_colour(6 - k);
					let y = (layout.scroller_top + k as usize) as i32;
					fill(c, 2 * (st.logo_x as i32 - 32) - view_left, y, 48, 1, colour);
					fill(c, 2 * ((st.logo_x as i32 + 0x15 - k) as u8 as i32 - 32) - view_left, y, 16, 1, colour);
				}
				if let Some(t) = self.atlas.as_mut() {
					for i in 0..SCROLLER_CHARS {
						let code = self.rom.scroller_text(st.scroller.text_lo as u32 + i as u32);
						let x = 2 + 2 * st.scroller.fine_scroll as i32 + 16 * i as i32;
						character(c, t, 1, code, SCROLLER_COLOUR, x, layout.scroller_top);
					}
				}
			}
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

impl Drop for SpriteRender<'_, '_> {
	fn drop(&mut self) {
		self.ring = None; // (the textures first, then their palettes)
		self.obj_atlas = None;
		self.deco_atlas = [None, None];
		for p in [self.ring_palette, self.obj_palette, self.deco_palette] {
			if !p.is_null() {
				unsafe { sdl3::sys::pixels::SDL_DestroyPalette(p) };
			}
		}
	}
}
