//! The river generator: one screen line at a time, as the original does it (code $A711-$AE96;
//! port/src/river_gen.h, .cpp). The geometry is computed in bytes with 8-bit wrap-around; in a
//! few places the original carries the 6502's carry flag from one addition into the next, and
//! add_with_carry / subtract_with_borrow keep those exact.

use crate::fixed::lo;
use crate::rom::Rom;

pub const LINE_BYTES: usize = 48; // one screen line: 192 pixels, 4 per byte

// RiverState::block_flags
pub const BRIDGE_BLOCK: u8 = 0x80;
pub const NEW_BLOCK: u8 = 0x10;
pub const BANK_SHADE: u8 = 0x04;
// RiverState::island_flags
pub const ISLAND: u8 = 0x80;
pub const ISLAND_OPENING: u8 = 0x40;
// RiverState::deco_flags
pub const DECO_LEFT: u8 = 0x80;

/// A stretch of pixels a..b-1 of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stretch {
	pub a: i32,
	pub b: i32,
}

/// A line's shores: where its bank and its water are, left to right; the edge is between them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shores {
	pub bank: [Stretch; 3],
	pub water: [Stretch; 2],
	pub banks: i32,
	pub waters: i32,
}

/// A decoration on a bank (a house, a road, mountains): `rows` rows of `width` bytes at byte
/// `pos`, its first row (at `bitmap`) the lowest; `line`: the line its first row is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Decoration {
	pub pos: u8,
	pub width: u8,
	pub rows: u8,
	pub bitmap: u16,
	pub line: i64,
}

/// A generated line: its shores, and the decoration whose row `row` is on it (width 0: none).
#[derive(Clone, Copy, Debug, Default)]
pub struct Line {
	pub shores: Shores,
	pub deco: Decoration,
	pub row: u8,
}

/// The original's screen memory's line: its shores' colours (1 bank, 2 edge, 3 water), row
/// `row` of a decoration over them.
pub fn line_bytes(rom: &Rom, shores: &Shores, deco: Option<&Decoration>, row: i32, out: &mut [u8; LINE_BYTES]) {
	let mut dots = [2u8; LINE_BYTES * 4];
	let mut put = |st: &Stretch, c: u8| {
		for p in st.a.max(0)..st.b.min(LINE_BYTES as i32 * 4) {
			dots[p as usize] = c;
		}
	};
	for st in &shores.bank[..shores.banks as usize] {
		put(st, 1);
	}
	for st in &shores.water[..shores.waters as usize] {
		put(st, 3);
	}
	for (i, o) in out.iter_mut().enumerate() {
		*o = dots[4 * i] << 6 | dots[4 * i + 1] << 4 | dots[4 * i + 2] << 2 | dots[4 * i + 3];
	}
	if let Some(d) = deco {
		for i in 0..d.width as usize {
			if d.pos as usize + i < LINE_BYTES {
				out[d.pos as usize + i] = rom.at((d.bitmap as i32 + row * d.width as i32 + i as i32) as u16);
			}
		}
	}
}

/// The object still being drawn in at the top, which the bank keeps clear of.
#[derive(Clone, Copy, Debug, Default)]
pub struct BankObstacle {
	pub present: bool,
	pub x: u8,
	pub size: u8,
	pub island_side: u8,
}

/// The generator's state (RAM addresses as in river_gen.h).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RiverState {
	pub line_in_block: u8,        // $2F
	pub blocks_left: u8,          // $5A
	pub sections_left: u8,        // $5D
	pub level: u8,                // $60
	pub block_flags: u8,          // $23
	pub island_flags: u8,         // $2D
	pub corridor: u8,             // $052D
	pub bridge_hit: u8,           // $2E
	pub rnd_a: u8,                // $AA
	pub rnd_b: u8,                // $AB
	pub rnd_c: u8,                // $AC
	pub checkpoint: [u8; 4],      // $66-$69
	pub prev_checkpoint: [u8; 4], // $AD-$B0
	pub bank: u8,                 // $52
	pub bank_dir: u8,             // $C3
	pub bank_min: u8,             // $C4
	pub bank_max: u8,             // $C5
	pub water_width: u8,          // $53
	pub island_width: u8,         // $54
	pub island_target_width: u8,  // $34
	pub island_step: u8,          // $35
	pub section_width: u8,        // $5F
	pub prev_section_width: u8,   // $2C
	pub bank_margin: u8,          // $B5
	pub deco_flags: u8,           // $36
	pub deco_bitmap: u16,         // $BA/$BB
	pub deco_width: u8,           // $BC
	pub deco_offset: u8,          // $BD
	pub deco_rows: u8,            // $BE
	pub section_bank_colour: u8,  // $0B
	pub flash_lines: u8,          // $4F
	pub depot_level_limit: u8,    // $CB
}

impl Default for RiverState {
	fn default() -> Self {
		RiverState {
			line_in_block: 0,
			blocks_left: 0,
			sections_left: 0,
			level: 0,
			block_flags: 0,
			island_flags: 0,
			corridor: 0,
			bridge_hit: 0,
			rnd_a: 0,
			rnd_b: 0,
			rnd_c: 0,
			checkpoint: [0; 4],
			prev_checkpoint: [0; 4],
			bank: 0,
			bank_dir: 0,
			bank_min: 0,
			bank_max: 0,
			water_width: 0,
			island_width: 0,
			island_target_width: 0,
			island_step: 0,
			section_width: 0,
			prev_section_width: 0,
			bank_margin: 0,
			deco_flags: 0,
			deco_bitmap: 0,
			deco_width: 0,
			deco_offset: 0,
			deco_rows: 0,
			section_bank_colour: 0,
			flash_lines: 0,
			depot_level_limit: 0x2E,
		}
	}
}

/// Where a game starts: the generator's checkpoint there, the level, the bridge (1..99999).
#[derive(Clone, Copy, Debug, Default)]
pub struct Start {
	pub checkpoint: [u8; 4],
	pub level: u8,
	pub bridge: i32,
}

// a + b + carry as the 6502's ADC: carry becomes the carry out.
fn add_with_carry(a: u8, b: u8, carry: &mut i32) -> u8 {
	let r = a as i32 + b as i32 + *carry;
	*carry = (r > 0xFF) as i32;
	lo(r)
}
// a - b as the 6502's SBC: one more is taken off when carry is 0; carry becomes "no borrow".
fn subtract_with_borrow(a: u8, b: u8, carry: &mut i32) -> u8 {
	let r = a as i32 - b as i32 - (1 - *carry);
	*carry = (r >= 0) as i32;
	lo(r)
}
// a - b - c with two SBCs.
fn subtract_twice(a: u8, b: u8, c: u8) -> u8 {
	let mut carry = 1;
	let r = subtract_with_borrow(a, b, &mut carry);
	subtract_with_borrow(r, c, &mut carry)
}

const BLOCK_LINES: u8 = 32;
const SECTIONS_PER_BRIDGE: u8 = 16;

#[derive(Clone)]
pub struct RiverGen {
	pub s: RiverState,
	starts: [Start; 4],
}

impl RiverGen {
	pub fn new(rom: &Rom) -> Self {
		let mut g = RiverGen { s: RiverState::default(), starts: [Start::default(); 4] };
		g.starts_from_rom(rom);
		g
	}

	pub fn start(&self, n: usize) -> &Start {
		&self.starts[n]
	}
	pub fn set_start(&mut self, n: usize, start: Start) {
		self.starts[n] = start;
	}

	/// sub $B183: the 24-bit LFSR.
	fn step_lfsr(&mut self) {
		let s = &mut self.s;
		let feedback = (lo((s.rnd_b as i32) << 5) ^ s.rnd_b) >> 7;
		let out_a = s.rnd_a >> 7;
		let out_c = s.rnd_c >> 7;
		s.rnd_a = lo((s.rnd_a as i32) << 1 | feedback as i32);
		s.rnd_c = lo((s.rnd_c as i32) << 1 | out_a as i32);
		s.rnd_b = lo((s.rnd_b as i32) << 1 | out_c as i32);
	}

	/// sub $B194: remember the current river position as the restart point, next level.
	pub fn section_checkpoint(&mut self) {
		let s = &mut self.s;
		let level = if s.level >= 0x50 { 0x4E } else { s.level };
		s.prev_checkpoint = s.checkpoint;
		s.checkpoint = [s.rnd_a, s.rnd_b, s.rnd_c, s.bank];
		s.level = lo(level as i32 + 1);
	}

	/// $A711-$A7FA
	fn count_lines(&mut self) {
		self.s.bank_margin = if self.s.level < 9 { 6 } else { 0 };
		self.s.line_in_block = lo(self.s.line_in_block as i32 + 1);
		if self.s.line_in_block < BLOCK_LINES {
			if self.s.block_flags & BRIDGE_BLOCK == 0 {
				self.step_lfsr();
			}
			return;
		}
		// $A72B: a new block
		{
			let s = &mut self.s;
			s.line_in_block = 0;
			s.deco_flags = 0;
			s.corridor = 0;
			s.block_flags = (s.block_flags & BANK_SHADE) | NEW_BLOCK;
			s.prev_section_width = s.section_width;
			s.blocks_left = lo(s.blocks_left as i32 - 1);
		}
		if self.s.blocks_left != 0 {
			if self.s.sections_left == 1 {
				self.s.bridge_hit = 0;
				self.s.block_flags = if self.s.level & 1 != 0 { BRIDGE_BLOCK } else { BRIDGE_BLOCK | BANK_SHADE };
			}
			self.step_lfsr();
			return;
		}
		// $A75C: a new section
		self.s.sections_left = lo(self.s.sections_left as i32 - 1);
		if self.s.sections_left == 0 {
			self.section_checkpoint();
			self.s.sections_left = SECTIONS_PER_BRIDGE;
		}
		self.step_lfsr();
		let island_target;
		if self.s.sections_left == 1 {
			let s = &mut self.s;
			s.island_flags = 0;
			s.section_width = 0x0D;
			if s.level & 1 != 0 {
				s.corridor = lo(s.corridor as i32 - 1); // 0 -> $FF: bit 7 is the corridor
			}
			island_target = 0x36;
		} else {
			let width = if self.s.level & 1 != 0 { 7 } else { self.choose_section_width() };
			self.s.section_width = width;
			island_target = lo((width as i32) << 2);
		}
		let s = &mut self.s;
		s.blocks_left = 2;
		s.island_target_width = island_target;
		let change = lo(island_target as i32 - s.island_width as i32);
		if change == 0 {
			return;
		}
		if island_target < s.island_width {
			s.island_step = if change >= 0xE0 { 0xFF } else { 0xFE };
		} else {
			s.island_step = if change >= 0x20 { 2 } else { 1 };
		}
	}

	/// $A781-$A7DB, even levels: the width code of a new section.
	fn choose_section_width(&mut self) -> u8 {
		let s = &mut self.s;
		let mut open_or_close = false;
		if s.sections_left == 2 {
			if s.island_flags == (ISLAND | ISLAND_OPENING) {
				open_or_close = true;
			} else {
				s.island_flags = 0;
			}
		} else if (lo((s.island_flags as i32) << 1) ^ s.island_flags) & 0x80 != 0 {
			s.island_flags = if s.island_flags & ISLAND_OPENING != 0 { ISLAND | ISLAND_OPENING } else { 0 };
		} else if s.rnd_a & 0x30 == 0 {
			open_or_close = true;
		}
		if open_or_close {
			s.island_flags = if s.island_flags & ISLAND != 0 { ISLAND } else { ISLAND_OPENING };
			return 0;
		}
		let mut limit: u8 = 0x0F;
		if s.island_flags & ISLAND != 0 {
			limit -= 1;
		}
		if s.level < 0x14 {
			limit -= 1;
		}
		if s.bank_margin != 0 {
			limit = 8;
		}
		let mut width = s.rnd_a & 0x0F;
		if width < 2 {
			width += 2;
		}
		width.min(limit)
	}

	/// $A7FB-$A825
	fn change_island(&mut self) {
		let s = &mut self.s;
		if s.island_step == 0 {
			return;
		}
		let shrinking = s.island_step & 0x80 != 0;
		let reached = if shrinking { s.island_target_width >= s.island_width } else { s.island_width >= s.island_target_width };
		if reached {
			s.island_step = 0;
			return;
		}
		s.island_width = lo(s.island_width as i32 + s.island_step as i32);
		s.water_width = lo(s.water_width as i32 - 2 * s.island_step as i32);
	}

	/// $A8D2-$A95E: would one more bank step run into the object still being drawn in?
	fn bank_would_hit_object(&self, obstacle: &BankObstacle, moving_left: bool) -> bool {
		if !obstacle.present {
			return false;
		}
		let s = &self.s;
		let obj = obstacle;
		let island = s.island_flags & ISLAND != 0;
		let object_right_of_island = island && (obj.island_side & 0x80 != 0);
		let island_width = s.island_width.max(s.island_target_width);
		let gap = lo((0x40 - island_width as i32) << 1);
		if moving_left {
			let mut edge: u8 = 0;
			let mut from_gap = true;
			if object_right_of_island {
				edge = lo(s.bank as i32 + 0x80);
				from_gap = edge == 0;
			}
			if !island {
				edge = lo(s.bank as i32 + gap as i32 + island_width as i32);
			} else if from_gap {
				edge = lo((gap >> 1) as i32 + s.bank as i32);
				if edge == 0 {
					edge = lo(edge as i32 + gap as i32 + island_width as i32);
				}
			}
			let mut left = lo(obj.x as i32 - 0x17 + s.bank_margin as i32);
			if obj.size != 0 {
				left = lo(left as i32 + 8);
			}
			return left >= edge;
		}
		let mut edge = s.bank;
		if !island {
			edge = lo(edge as i32 + island_width as i32);
		} else if object_right_of_island {
			let mut carry = 1;
			edge = add_with_carry(s.bank, 0x3F, &mut carry);
			edge = add_with_carry(edge, island_width, &mut carry);
			if edge == 0 {
				edge = lo(edge as i32 + island_width as i32);
			}
		}
		edge = lo(edge as i32 + 2);
		lo(obj.x as i32 - 0x20 - s.bank_margin as i32) < edge
	}

	/// $A826-$A96B: the bank position for this line.
	fn move_bank(&mut self, rom: &Rom, obstacle: &BankObstacle) {
		if self.s.block_flags & BRIDGE_BLOCK != 0 {
			let s = &mut self.s;
			s.bank_dir = 0;
			s.bank = lo(rom.bridge_bank_step(s.line_in_block as i32) as i32 + s.bank as i32);
			return;
		}
		if self.s.corridor != 0 {
			if self.s.bank < 0x18 {
				self.s.bank += 1;
				return;
			}
			if self.s.bank >= 0x29 {
				self.s.bank -= 1;
				return;
			}
		}
		let s = &mut self.s;
		let (mut low, mut high) = (1u8, 0x40u8);
		if s.level < 3 {
			low = 0x1C;
			high = 0x24;
		} else if s.level & 1 == 0 || s.corridor != 0 || s.level < 0x0A {
			low = 0x19;
			high = 0x28;
		} else {
			if s.level < 0x14 {
				low = 0x0D;
				high = 0x34;
			}
			if s.deco_flags != 0 {
				if s.deco_flags & DECO_LEFT != 0 {
					low = 0x19;
				} else {
					high = 0x28;
				}
			}
		}
		s.bank_min = low;
		s.bank_max = high;

		let r = s.rnd_c & 0x0F;
		if s.bank_dir == 0 {
			s.bank_dir = if r >= 8 { 1 } else { 0xFF };
		} else {
			if r < 8 {
				return;
			}
			if r == 0x0D {
				s.bank_dir ^= 0xFE;
			} else if r == 0x0F {
				let narrow = if s.island_flags & ISLAND != 0 { 0x0D } else { 0x0E };
				if narrow < s.section_width || narrow < s.prev_section_width {
					return;
				}
			}
		}
		if self.s.bank_dir & 0x80 != 0 {
			if self.s.bank >= self.s.bank_min && !self.bank_would_hit_object(obstacle, true) {
				self.s.bank -= 1;
				return;
			}
		} else if self.s.bank < self.s.bank_max && !self.bank_would_hit_object(obstacle, false) {
			self.s.bank += 1;
			return;
		}
		self.s.bank_dir ^= 0xFE;
	}

	/// $A96C-$A9D6: at the start of some blocks, a house or mountain for the bank.
	fn start_decoration(&mut self, rom: &Rom) {
		let s = &mut self.s;
		if s.block_flags & BRIDGE_BLOCK != 0 || s.line_in_block != 0 || s.rnd_c & 0x20 == 0 {
			return;
		}
		let mut index: i32 = 0;
		let mut offset: u8 = 0x80;
		if s.level & 1 != 0 {
			index = (s.rnd_a & 7) as i32;
			offset = rom.deco_offset_odd_level(index);
		}
		if offset & 0x80 != 0 {
			index = s.section_width.min(s.prev_section_width) as i32;
			if index < 2 {
				return;
			}
			if s.island_flags & ISLAND != 0 {
				if index < 5 {
					return;
				}
				index = lo(index + 0x0B) as i32;
			}
			offset = rom.deco_offset_for_width(index);
		}
		s.deco_offset = offset;
		s.deco_width = rom.deco_width(index);
		s.deco_rows = rom.deco_rows(s.deco_width as i32);
		let mut side = s.rnd_c & DECO_LEFT;
		if side != 0 {
			if s.bank < 0x18 {
				side ^= DECO_LEFT;
			}
		} else if s.bank >= 0x29 {
			side ^= DECO_LEFT;
		}
		s.deco_flags = lo(side as i32 + 1);
		s.deco_bitmap = rom.deco_bitmap(s.deco_width as i32);
	}

	/// $AA8C-$AB75: draw the line (only where each part starts counts; see river_gen.cpp).
	fn draw_line(&mut self, rom: &Rom, line: &mut Line) {
		let mut pos: i32 = 0;
		let mut shore = [0i32; 4];
		let mut shore_count = 0usize;
		line.deco = Decoration::default();
		line.row = 0;
		let s = &mut self.s;
		let fill = |pos: &mut i32, count: u8| {
			if count == 0 || count > 0x80 {
				return;
			}
			*pos += count as i32;
		};
		let edge_index = |x: u8| lo(((x & 3) as i32) << 2);
		let edge_piece = |pos: &mut i32, shore: &mut [i32; 4], n: &mut usize, piece: u8| {
			shore[*n] = 4 * *pos + ((piece >> 2) & 3) as i32;
			*n += 1;
			*pos += 2;
		};
		let deco_row = |pos: &mut i32, s: &mut RiverState, line: &mut Line| {
			let first = rom.deco_bitmap(s.deco_width as i32);
			line.deco = Decoration { pos: lo(*pos), width: s.deco_width, rows: s.deco_rows, bitmap: first, line: 0 };
			line.row = if s.deco_width != 0 { lo((s.deco_bitmap as i32 - first as i32) / s.deco_width as i32) } else { 0 };
			s.deco_bitmap = s.deco_bitmap.wrapping_add(s.deco_width as u16);
			*pos += s.deco_width as i32;
		};
		let island = s.island_flags & ISLAND != 0;
		let mut small_island = false;
		let deco_rows_left = s.line_in_block < s.deco_rows;

		let mut x = if island { s.bank } else { lo(s.bank as i32 + s.island_width as i32) };
		let mut count = lo((x >> 2) as i32 - 1);
		if !island && (s.deco_flags & DECO_LEFT != 0) && deco_rows_left {
			fill(&mut pos, s.deco_offset);
			deco_row(&mut pos, s, line);
			count = subtract_twice(count, s.deco_width, s.deco_offset);
		}
		fill(&mut pos, count);
		edge_piece(&mut pos, &mut shore, &mut shore_count, edge_index(x));
		let mut water = s.water_width;
		if island {
			if s.island_width < 6 {
				let mut carry = 0;
				water = add_with_carry(water, s.island_width, &mut carry);
				water = add_with_carry(water, s.island_width, &mut carry);
			} else {
				x = lo((water >> 1) as i32 + x as i32);
				let n = lo((x >> 2) as i32 - pos);
				fill(&mut pos, n);
				let small = s.island_width < 8;
				small_island = small;
				edge_piece(&mut pos, &mut shore, &mut shore_count, lo(edge_index(x) as i32 + 2));
				let mut carry = (s.island_width >> 7) as i32;
				x = add_with_carry(lo((s.island_width as i32) << 1), x, &mut carry);
				count = lo((x >> 2) as i32 - pos - 1);
				if !small && s.deco_flags != 0 && deco_rows_left {
					let before = lo(s.deco_offset as i32 - pos);
					let after = subtract_twice(count, before, s.deco_width);
					fill(&mut pos, before);
					deco_row(&mut pos, s, line);
					count = after;
				}
				fill(&mut pos, count);
				edge_piece(&mut pos, &mut shore, &mut shore_count, edge_index(x));
				water = s.water_width >> 1;
			}
		}
		x = lo(water as i32 + x as i32);
		let n = lo((x >> 2) as i32 - pos);
		fill(&mut pos, n);
		edge_piece(&mut pos, &mut shore, &mut shore_count, lo(edge_index(x) as i32 + 2));
		let count = lo(LINE_BYTES as i32 - pos);
		if !island && s.deco_flags != 0 && s.deco_flags & DECO_LEFT == 0 && deco_rows_left {
			fill(&mut pos, lo(subtract_twice(count, s.deco_offset, s.deco_width) as i32 + 1));
			deco_row(&mut pos, s, line);
		}
		let sh = &mut line.shores;
		*sh = Shores::default();
		let mut i = 0;
		while i + 1 < shore_count {
			sh.water[sh.waters as usize] = Stretch { a: shore[i] + 4, b: shore[i + 1] };
			sh.waters += 1;
			i += 2;
		}
		if s.flash_lines == 0 {
			sh.bank[sh.banks as usize] = Stretch { a: 0, b: shore[0] };
			sh.banks += 1;
			if shore_count == 4 && !small_island {
				sh.bank[sh.banks as usize] = Stretch { a: shore[1] + 4, b: shore[2] };
				sh.banks += 1;
			}
			sh.bank[sh.banks as usize] = Stretch { a: shore[shore_count - 1] + 4, b: LINE_BYTES as i32 * 4 };
			sh.banks += 1;
		}
	}

	/// Respawn (also the game start): sub $B0F1's river part, then $A3C8.
	pub fn restore_checkpoint(&mut self, rom: &Rom) {
		let reset = |addr: i32| rom.reset_value(addr - 0x4D);
		let s = &mut self.s;
		s.flash_lines = reset(0x4F);
		s.bank = reset(0x52);
		s.water_width = reset(0x53);
		s.island_width = reset(0x54);
		s.blocks_left = reset(0x5A);
		s.sections_left = reset(0x5D);
		s.section_width = reset(0x5F);
		s.prev_section_width = 0;
		s.island_flags = 0;
		s.bridge_hit = 0;
		s.line_in_block = 0;
		s.island_target_width = 0;
		s.island_step = 0;
		s.deco_flags = 0;
		s.corridor = 0;
		s.section_bank_colour = if s.level & 1 != 0 { 0xD6 } else { 0xD2 };
		s.block_flags = s.section_bank_colour & (BRIDGE_BLOCK | BANK_SHADE);
		s.rnd_a = s.checkpoint[0];
		s.rnd_b = s.checkpoint[1];
		s.rnd_c = s.checkpoint[2];
		s.bank = s.checkpoint[3];
	}

	/// The cartridge's starts.
	pub fn starts_from_rom(&mut self, rom: &Rom) {
		for n in 0..4 {
			let st = &mut self.starts[n];
			for i in 0..4 {
				st.checkpoint[i] = rom.start_checkpoint(n as i32, i as i32);
			}
			st.level = rom.start_level(n as i32);
			let bcd = rom.start_bridges(n as i32);
			st.bridge = (bcd >> 4) as i32 * 10 + (bcd & 0x0F) as i32;
		}
	}

	/// Game start as after START: gameNumber 1..8.
	pub fn start_game(&mut self, rom: &Rom, game_number: i32, pal: bool) {
		self.s = RiverState::default();
		self.s.depot_level_limit = if pal { 0x2F } else { 0x2E };
		let start = (((game_number - 1) & 7) >> 1) as usize;
		self.s.checkpoint = self.starts[start].checkpoint;
		self.s.level = self.starts[start].level;
		self.restore_checkpoint(rom);
	}

	/// Generate one line: its shores, and the decoration whose row is on it.
	pub fn next_line(&mut self, rom: &Rom, line: &mut Line, obstacle: &BankObstacle) {
		self.count_lines();
		self.change_island();
		self.move_bank(rom, obstacle);
		self.start_decoration(rom);
		self.draw_line(rom, line);
		if self.s.flash_lines != 0 {
			self.s.flash_lines -= 1;
		}
	}
}
