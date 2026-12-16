//! The river part of the display: where the objects are this frame, the collisions, and the
//! picture of the river (port/src/display.cpp; the method and its differences from the
//! original's display list interrupt are described there). Part of Game.

use crate::fixed::lo;
use crate::game::{Collisions, Game, ObjectRows};
use crate::objects::{object_kind, slotflag, SLOTS};
use crate::river_draw::ROW_WIDTH;
use crate::river_gen::{Shores, LINE_BYTES};
use crate::rom::object;

const RIVER_FIRST_LINE: i32 = 28;
const RIVER_LINES: i32 = 160;
const CLOCKS: i32 = LINE_BYTES as i32 * 4;

/// A sprite's row on a scanline: its bits, each 1, 2 or 4 colour clocks wide, and the clocks
/// from its first to its last set bit.
#[derive(Clone, Copy, Default)]
struct Span {
	bits: u8,
	count: i32,
	hpos: i32,
	width: i32,
	left: i32,
	right: i32,
}

fn dot_width(size: u8) -> i32 {
	match size & 3 {
		3 => 4,
		1 => 2,
		_ => 1,
	}
}
fn high_bit(v: u8) -> i32 {
	7 - v.leading_zeros() as i32
}
fn low_bit(v: u8) -> i32 {
	v.trailing_zeros() as i32
}

fn sprite_span(bits: u8, count: i32, hpos: u8, size: u8) -> Span {
	let mut sp = Span { bits, count, hpos: hpos as i32, width: dot_width(size), left: 0, right: 0 };
	if bits == 0 {
		return sp;
	}
	let first = count - 1 - high_bit(bits);
	let last = count - 1 - low_bit(bits);
	sp.left = sp.hpos - 32 + first * sp.width;
	sp.right = sp.hpos - 32 + (last + 1) * sp.width;
	sp
}

/// A box across: the clocks from the leftmost to the rightmost set dot over all its rows.
#[derive(Clone, Copy)]
struct XBox {
	left: i32,
	right: i32,
}
impl Default for XBox {
	fn default() -> Self {
		XBox { left: 1 << 30, right: -(1 << 30) }
	}
}
impl XBox {
	fn add(&mut self, sp: &Span) {
		if sp.bits == 0 {
			return;
		}
		self.left = self.left.min(sp.left);
		self.right = self.right.max(sp.right);
	}
	fn meets(&self, o: &XBox) -> bool {
		self.left < o.right && o.left < self.right
	}
}

/// The colour clocks a sprite's row can reach, one bit each.
#[derive(Default)]
struct Mask {
	w: [u64; 5],
}
impl Mask {
	fn set(&mut self, from: i32, count: i32) {
		for x in from + 32..from + 32 + count {
			self.w[(x >> 6) as usize] |= 1u64 << (x & 63);
		}
	}
	fn meets(&self, o: &Mask) -> bool {
		self.w.iter().zip(o.w.iter()).any(|(a, b)| a & b != 0)
	}
}
fn sprite_mask(sp: &Span) -> Mask {
	let mut m = Mask::default();
	for b in 0..sp.count {
		if sp.bits & (1 << (sp.count - 1 - b)) != 0 {
			m.set(sp.hpos + b * sp.width - 32, sp.width);
		}
	}
	m
}

/// A line's numbers as the ZX ports keep them: its water's gaps and its bank's gaps.
#[derive(Clone, Copy)]
struct Gap {
	s: u8,
	e: u8,
}
const NO_GAP: Gap = Gap { s: 255, e: 255 };
struct LineGaps {
	water: [Gap; 2],
	bank: [Gap; 2],
}
fn gaps_of(sh: &Shores) -> LineGaps {
	let mut g = LineGaps { water: [NO_GAP; 2], bank: [NO_GAP; 2] };
	for i in 0..sh.waters as usize {
		g.water[i] = Gap { s: (sh.water[i].a + 32) as u8, e: (sh.water[i].b + 32) as u8 };
	}
	if sh.banks == 0 {
		g.bank[0] = Gap { s: 32, e: (32 + CLOCKS) as u8 };
	}
	let mut i = 0;
	while i + 1 < sh.banks as usize {
		g.bank[i] = Gap { s: (sh.bank[i].b + 32) as u8, e: (sh.bank[i + 1].a + 32) as u8 };
		i += 1;
	}
	g
}

#[derive(Clone, Copy, PartialEq)]
enum Touch {
	Edge,
	Bank,
	Under,
}

fn row_touches(bits: u8, count: i32, hpos: u8, size: u8, shores: Option<&Shores>, t: Touch) -> bool {
	let Some(shores) = shores else { return false };
	if bits == 0 {
		return false;
	}
	let w = dot_width(size);
	let d = lo(hpos as i32 + (count - 1 - high_bit(bits)) * w);
	let e = lo(hpos as i32 + (count - low_bit(bits)) * w);
	let g = gaps_of(shores);
	let inside = |p: &Gap| d >= p.s && p.e >= e;
	let over = |p: &Gap| d < p.e && p.s < e;
	match t {
		Touch::Edge => !inside(&g.water[0]) && !inside(&g.water[1]) && (over(&g.bank[0]) || over(&g.bank[1])),
		Touch::Bank => !inside(&g.bank[0]) && !inside(&g.bank[1]),
		Touch::Under => !inside(&g.water[0]) && !inside(&g.water[1]),
	}
}

#[derive(Clone, Copy)]
struct SpriteRow {
	bits: u8,
	count: i32,
	hpos: u8,
	size: u8,
}

fn sprites_touch(a: SpriteRow, b: SpriteRow) -> bool {
	if a.bits == 0 || b.bits == 0 {
		return false;
	}
	let p = sprite_span(a.bits, a.count, a.hpos, a.size);
	let q = sprite_span(b.bits, b.count, b.hpos, b.size);
	if p.left >= q.right || q.left >= p.right {
		return false;
	}
	sprite_mask(&p).meets(&sprite_mask(&q))
}

/// A sprite's rows: the scanlines y0..=y1 (none when y1 < y0).
#[derive(Clone, Copy)]
struct Rows {
	y0: i32,
	y1: i32,
}
impl Default for Rows {
	fn default() -> Self {
		Rows { y0: 0, y1: -1 }
	}
}

const LINES: i32 = 262;
const FIRST_LINE: i32 = 24;
const END_LINE: i32 = 187; // the river's last scanline

fn rows_box(y0: i32, y1: i32) -> Rows {
	Rows { y0: y0.max(FIRST_LINE), y1: y1.min(LINES - 1) }
}

impl Game<'_> {
	fn sprite_at(&self, sprite: i32, l: i32) -> SpriteRow {
		let objs = &self.world.objects;
		let below = l > END_LINE;
		let bits = self.sprite_row(sprite, l);
		match sprite {
			0 => SpriteRow { bits, count: 8, hpos: if below { 0 } else { objs.shell.x }, size: 0 },
			1 => SpriteRow { bits, count: 8, hpos: if below { 0 } else { objs.tank.x }, size: 0 },
			2 => SpriteRow { bits, count: 8, hpos: self.st.plane.x, size: 0 },
			4 => SpriteRow { bits, count: 2, hpos: if below { 0 } else { objs.missile.x }, size: 1 },
			_ => SpriteRow { bits, count: 2, hpos: lo(self.st.plane.x as i32 + 4), size: 0 },
		}
	}

	fn pf_at(&self, l: i32) -> Option<&Shores> {
		let r = l - RIVER_FIRST_LINE;
		if r < RIVER_LINES {
			self.river.shores_at(r)
		} else {
			None
		}
	}

	/// A sprite's rows with dots only.
	fn box_of(&self, shape: u16, y0: i32, y1: i32) -> Rows {
		let mut a = 0;
		let mut b = y1 - y0;
		while a <= b && self.rom.at(shape.wrapping_add(a as u16)) == 0 {
			a += 1;
		}
		while b >= a && self.rom.at(shape.wrapping_add(b as u16)) == 0 {
			b -= 1;
		}
		if a > b {
			Rows::default()
		} else {
			rows_box(y0 + a, y0 + b)
		}
	}

	fn pf_any(&self, sprite: i32, b: Rows, t: Touch) -> bool {
		(b.y0..=b.y1).any(|l| {
			let s = self.sprite_at(sprite, l);
			row_touches(s.bits, s.count, s.hpos, s.size, self.pf_at(l), t)
		})
	}

	fn x_box_of(&self, sprite: i32, b: Rows) -> XBox {
		let (mut in_river, mut below) = (0u8, 0u8);
		let (mut hpos_in, mut hpos_below, mut size, mut count) = (0u8, 0u8, 0u8, 0);
		for l in b.y0..=b.y1 {
			let s = self.sprite_at(sprite, l);
			count = s.count;
			size = s.size;
			if l > END_LINE {
				below |= s.bits;
				hpos_below = s.hpos;
			} else {
				in_river |= s.bits;
				hpos_in = s.hpos;
			}
		}
		let mut x = XBox::default();
		x.add(&sprite_span(in_river, count, hpos_in, size));
		x.add(&sprite_span(below, count, hpos_below, size));
		x
	}

	fn pair_any(&self, a: i32, ba: Rows, xa: &XBox, b: i32, bb: Rows, xb: &XBox) -> bool {
		if !xa.meets(xb) {
			return false;
		}
		(ba.y0.max(bb.y0)..=ba.y1.min(bb.y1)).any(|l| sprites_touch(self.sprite_at(a, l), self.sprite_at(b, l)))
	}

	fn touches(&self, sprite: i32, b: Rows, x: &XBox, o: &ObjectRows) -> bool {
		if !x.meets(&XBox { left: o.left, right: o.right }) {
			return false;
		}
		let y0 = o.first.max(b.y0);
		let y1 = (o.first + o.count - 1).min(b.y1);
		(y0..=y1).any(|l| {
			let row = SpriteRow { bits: o.rows[(l - o.first) as usize], count: 8, hpos: o.x, size: o.size };
			sprites_touch(self.sprite_at(sprite, l), row)
		})
	}

	fn edge_of(&self, o: &ObjectRows) -> bool {
		o.edge && (0..o.count).any(|i| row_touches(o.rows[i as usize], 8, o.x, o.size, self.pf_at(o.first + i), Touch::Edge))
	}

	/// Each object at its slot's y; the collisions as plain geometry; no drawing.
	pub fn collide(&mut self) {
		self.st.hit = Collisions::default();
		let objs = self.world.objects;
		let rom = self.rom;
		let shell_box = self.box_of(rom.shell_shape(objs.shell.frame as i32), objs.shell.y as i32, objs.shell.y as i32 + 15);
		let tank_box = self.box_of(rom.tank_shape(objs.tank.kind as i32), objs.tank.y as i32, objs.tank.y as i32 + 10);
		let plane_box = self.box_of(rom.plane_shape(self.st.plane.frame as i32), 0xAA, 0xAA + 13);
		let missile_box = if objs.missile.y >= 0x1C { rows_box(objs.missile.y as i32, objs.missile.y as i32) } else { Rows::default() };
		let bullet_box = if self.st.bullet.shown() { rows_box(self.st.bullet.top(), self.st.bullet.top() + 7) } else { Rows::default() };
		let shell_x = self.x_box_of(0, shell_box);
		let plane_x = self.x_box_of(2, plane_box);
		let missile_x = self.x_box_of(4, missile_box);
		let bullet_x = self.x_box_of(5, bullet_box);
		let mut hit = Collisions::default();
		if objs.tank.fires & 0x80 != 0 && self.pf_any(1, tank_box, Touch::Edge) {
			hit.tank_at_edge = 0;
		}
		if self.pf_any(2, plane_box, Touch::Bank) {
			hit.plane_hit_bank = 0;
		}
		if self.pf_any(4, missile_box, Touch::Under) {
			hit.missile_hit_bank = 0;
		}
		if self.pf_any(5, bullet_box, Touch::Under) {
			hit.bullet_hit_bank = 0;
		}
		if self.pair_any(2, plane_box, &plane_x, 0, shell_box, &shell_x) {
			hit.plane_hit_shell = 0;
		}
		if self.pair_any(4, missile_box, &missile_x, 2, plane_box, &plane_x) {
			hit.missile_hit_plane = 0;
		}

		// Each object at its own y: its rows from scanline y - 65 down, cut at the river's top
		// and at its end.
		let mut rows = std::mem::take(&mut self.obj_rows);
		rows.clear();
		for (n, sl) in objs.slot.iter().enumerate().skip(objs.first_slot as usize) {
			let start = (sl.y as i32).max(0x5D);
			let row = lo(sl.y as i32 + rom.object_height(sl.ty) as i32 - start) as i32;
			if row >= 0x80 {
				continue;
			}
			let x0 = start + 3;
			if x0 > 0xFF {
				break;
			}
			let facing_left = sl.flags & slotflag::FACING_LEFT != 0;
			let shapes = rom.shape_address(sl.kind as i32 + if facing_left { 0x10 } else { 0 });
			let count = (row + 1).min(0x100 - x0);
			let mut o = ObjectRows {
				slot: n as i32,
				first: x0 - 0x44,
				top: row,
				x: sl.x,
				size: sl.size,
				edge: object_kind(sl.kind).turns_at_edge(),
				bridge: sl.flags & slotflag::BRIDGE != 0,
				count,
				cut_at_end: count < row + 1,
				..Default::default()
			};
			let mut bits = 0u8;
			for k in 0..count {
				o.rows[k as usize] = rom.at(shapes.wrapping_add((row - k) as u16));
				bits |= o.rows[k as usize];
			}
			let mut b = XBox::default();
			b.add(&sprite_span(bits, 8, o.x, o.size));
			o.left = b.left;
			o.right = b.right;
			rows.push(o);
		}
		for o in &rows {
			let slot = o.slot as usize;
			if slot < SLOTS && objs.slot[slot].kind <= 1 {
				continue;
			}
			let n = o.slot as u8;
			if slot >= SLOTS || objs.slot[slot].kind >= object::JET {
				if self.touches(5, bullet_box, &bullet_x, o) {
					hit.bullet_hit_object = n;
				}
				if !o.bridge && self.touches(0, shell_box, &shell_x, o) {
					hit.shell_hit_object = n;
				}
				if self.touches(2, plane_box, &plane_x, o) {
					hit.plane_hit_object = n;
				}
			}
			if slot < SLOTS {
				let fc = self.st.console.frame_count as i32;
				let obj = &self.world.objects.slot[slot];
				let read = (o.slot ^ fc ^ objs.slot_parity as i32) & 1 == 0 && (obj.flags & slotflag::AWAKE != 0 || fc & 0x0F == 0);
				if !o.edge || read || o.cut_at_end {
					let edge = self.edge_of(o);
					let obj = &mut self.world.objects.slot[slot];
					obj.flags = (obj.flags & !slotflag::TOUCHING_EDGE) | if edge { slotflag::TOUCHING_EDGE } else { 0 };
				}
			}
		}
		self.obj_rows = rows;
		self.st.hit = hit;
	}

	/// The sprites' rows from their state: 0 the shell, 1 the tank, 2 the plane, 4 the
	/// helicopter's missile, 5 the bullet.
	pub(crate) fn sprite_row(&self, sprite: i32, line: i32) -> u8 {
		if !self.st.sprites_shown {
			return 0;
		}
		let objs = &self.world.objects;
		let rom = self.rom;
		let shape = |address: u16, y: i32, rows: i32| -> u8 {
			if line >= y && line < y + rows {
				rom.at(address.wrapping_add((line - y) as u16))
			} else {
				0
			}
		};
		match sprite {
			0 => shape(rom.shell_shape(objs.shell.frame as i32), objs.shell.y as i32, 16),
			1 => shape(rom.tank_shape(objs.tank.kind as i32), objs.tank.y as i32, 11),
			2 => shape(rom.plane_shape(self.st.plane.frame as i32), 0xAA, 14),
			4 => {
				if objs.missile.x != 0 && objs.missile.y >= 0x1C && line == objs.missile.y as i32 {
					0x03
				} else {
					0
				}
			}
			_ => {
				let b = &self.st.bullet;
				if b.shown() && line >= b.top() && line < b.top() + 8 {
					0x02
				} else {
					0
				}
			}
		}
	}

	/// The river area as the original shows it this frame: rows RIVER_TOP.. of the screen.
	pub fn draw_river(&self, out: &mut [[u8; ROW_WIDTH]; 240]) {
		let objs = &self.world.objects;
		let rom = self.rom;
		fn put(row: &mut [u8; ROW_WIDTH], x0: i32, w: i32, c: u8) {
			for x in x0.max(0)..(x0 + w).min(ROW_WIDTH as i32) {
				row[x as usize] = c;
			}
		}
		fn sprite(row: &mut [u8; ROW_WIDTH], bits: u8, hpos: u8, size: u8, c: u8) {
			let w = dot_width(size);
			for b in 0..8 {
				if bits & (0x80 >> b) != 0 {
					put(row, 2 * (hpos as i32 + b * w - 32), 2 * w, c);
				}
			}
		}
		for k in 0..RIVER_LINES {
			let line = RIVER_FIRST_LINE + k;
			let row = &mut out[(line - 8) as usize];
			let ku = k as usize;
			let bank = if self.st.console.screen_on != 0 && ku < self.river.line_bank.len() {
				*self.river.line_bank.get(ku)
			} else {
				self.st.colour_bank
			};
			let colours = [0x00, bank, self.st.colour_edge, self.st.colour_water];
			if ku < self.river.lines.len() {
				let mut src = [0u8; LINE_BYTES];
				self.river.line_bytes(rom, ku, &mut src);
				for (i, &v) in src.iter().enumerate() {
					let d = &mut row[8 * i..8 * i + 8];
					d[0] = colours[(v >> 6) as usize];
					d[1] = d[0];
					d[2] = colours[((v >> 4) & 3) as usize];
					d[3] = d[2];
					d[4] = colours[((v >> 2) & 3) as usize];
					d[5] = d[4];
					d[6] = colours[(v & 3) as usize];
					d[7] = d[6];
				}
			} else {
				row.fill(0);
			}
			for o in &self.obj_rows {
				if line >= o.first && line < o.first + o.count {
					let k = line - o.first;
					let colours = rom.colours_address(objs.slot[o.slot as usize].ty);
					sprite(row, o.rows[k as usize], o.x, o.size, rom.at(colours.wrapping_add((o.top - k) as u16)));
				}
			}
			let plane_colour = if self.st.matsh.player != 0 { 0x8E } else { 0x1E };
			sprite(row, self.sprite_row(2, line), self.st.plane.x, 0, plane_colour);
			let m2 = self.sprite_row(5, line);
			for b in 0..2 {
				if m2 & (2 >> b) != 0 {
					put(row, 2 * (self.st.plane.x as i32 + 4 + b - 32), 2, plane_colour);
				}
			}
			sprite(row, self.sprite_row(1, line), objs.tank.x, 0, 0x00);
			let m0 = self.sprite_row(4, line);
			for b in 0..2 {
				if m0 & (2 >> b) != 0 {
					put(row, 2 * (objs.missile.x as i32 + b * 2 - 32), 4, objs.shell.colour);
				}
			}
			sprite(row, self.sprite_row(0, line), objs.shell.x, 0, objs.shell.colour);
			row[..24].fill(0);
			row[360..].fill(0);
		}
	}
}
