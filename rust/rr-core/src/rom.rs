//! The cartridge image, and the game data the port reads from it (port/src/rom.h).
//!
//! The port contains no graphics or tables of the original: they are read from the user's ROM
//! file ($A000-$BFFF) through the named accessors below.

/// Object types and kinds (index of the ROM tables). A slot's type is what was placed; its kind
/// is what it is now (animation frames, explosions).
pub mod object {
	pub const EMPTY: u8 = 0; // also 1: nothing, or an object that has gone
	pub const SHOT: u8 = 2; // explosion frames 2-6 (2: shot, 3: rammed), then 0
	pub const RAMMED: u8 = 3;
	pub const JET: u8 = 7; // first live kind: everything from here on can be hit
	pub const HELICOPTER: u8 = 8; // 8, 9: rotor frames
	pub const SHOOTER: u8 = 0x0A; // $0A, $0B: helicopter that fires missiles
	pub const BALLOON: u8 = 0x0C;
	pub const SHIP: u8 = 0x0D;
	pub const BRIDGE: u8 = 0x0E;
	pub const FUEL: u8 = 0x0F; // fuel depot
	pub const BRIDGE_WITH_TANK: u8 = 0x10; // only for the points table
}

pub struct Rom {
	data: Box<[u8; 0x2000]>,
}

impl Rom {
	/// The 8 KB image from a file; None if it cannot be read or is shorter.
	pub fn load(path: &str) -> Option<Rom> {
		let bytes = std::fs::read(path).ok()?;
		Self::from_bytes(&bytes)
	}
	pub fn from_bytes(bytes: &[u8]) -> Option<Rom> {
		if bytes.len() < 0x2000 {
			return None;
		}
		let mut data = Box::new([0u8; 0x2000]);
		data.copy_from_slice(&bytes[..0x2000]);
		Some(Rom { data })
	}

	#[inline]
	pub fn at(&self, addr: u16) -> u8 {
		self.data[(addr - 0xA000) as usize]
	}
	pub fn word(&self, addr: u16) -> u16 {
		self.at(addr) as u16 | (self.at(addr.wrapping_add(1)) as u16) << 8
	}
	fn at_i(&self, base: u16, i: i32) -> u8 {
		self.at((base as i32 + i) as u16)
	}

	// --- objects
	pub fn points(&self, ty: u8) -> u8 {
		self.at_i(0xBB0B, ty as i32)
	}
	pub fn enemy_choice(&self, i: i32) -> u8 {
		self.at_i(0xBB1C, i & 7)
	}
	pub fn next_kind(&self, kind: u8) -> u8 {
		self.at_i(0xBB24, kind as i32)
	}
	pub fn object_height(&self, ty: u8) -> u8 {
		self.at_i(0xBB60, ty as i32)
	}
	pub fn object_size(&self, ty: u8) -> u8 {
		self.at_i(0xBBA2, ty as i32)
	}
	pub fn shape_address(&self, shape_index: i32) -> u16 {
		0xB900 + self.at_i(0xBB40, shape_index) as u16
	}
	pub fn colours_address(&self, ty: u8) -> u16 {
		0xB700 + self.at_i(0xBB30, ty as i32) as u16
	}
	pub const ROAD_COLOURS: u16 = 0xB4E5;
	pub fn road_colour(&self, row: i32) -> u8 {
		self.at_i(Self::ROAD_COLOURS, row)
	}

	// --- river generator
	pub fn start_checkpoint(&self, start: i32, i: i32) -> u8 {
		self.at_i(0xB494, 4 * i + start)
	}
	pub fn start_level(&self, start: i32) -> u8 {
		self.at_i(0xB4A4, start)
	}
	pub fn start_bridges(&self, start: i32) -> u8 {
		self.at_i(0xB4A8, start)
	}
	pub fn bridge_bank_step(&self, line: i32) -> u8 {
		self.at_i(0xBA8F, line)
	}
	pub fn edge_piece(&self, i: i32) -> u8 {
		self.at_i(0xB800, i & 0xFF)
	}
	pub fn deco_offset_odd_level(&self, i: i32) -> u8 {
		self.at_i(0xBBCC, i)
	}
	pub fn deco_offset_for_width(&self, width: i32) -> u8 {
		self.at_i(0xBBD4, width)
	}
	pub fn deco_width(&self, i: i32) -> u8 {
		self.at_i(0xBBB2, i)
	}
	pub fn deco_rows(&self, width: i32) -> u8 {
		self.at_i(0xBBEB, width)
	}
	pub fn deco_bitmap(&self, width: i32) -> u16 {
		self.word((0xBBF0 + ((width << 1) & 0xFF)) as u16)
	}
	pub fn shell_speed(&self, i: i32) -> u8 {
		self.at_i(0xB7F4, i)
	}
	pub fn shell_speed_frac(&self, i: i32) -> u8 {
		self.at_i(0xB7F5, i)
	}
	pub fn tank_start_x(&self, width: i32) -> u8 {
		self.at_i(0xBFE4, width)
	}

	/// The values sub $B0F1 loads at a reset into $4D..$76 (i = address - $4D).
	pub fn reset_value(&self, i: i32) -> u8 {
		self.at_i(0xBAE1, i)
	}

	// --- game
	pub fn next_tank_kind(&self, kind: u8) -> u8 {
		self.at_i(0xBAAF, kind as i32)
	}
	pub fn shell_colour(&self, i: i32) -> u8 {
		self.at_i(0xBAC5, i & 7)
	}
	pub fn shell_rise(&self, t: i32) -> u8 {
		self.at_i(0xB4AF, t)
	}
	pub fn empty_shape(&self) -> u16 {
		0xB900
	}
	pub fn tank_shape(&self, kind: i32) -> u16 {
		self.word((0xB4D1 + ((2 * kind) & 0xFF)) as u16)
	}
	pub fn shell_shape(&self, frame: i32) -> u16 {
		self.word((0xBAB7 + ((2 * frame) & 0xFF)) as u16)
	}
	pub fn plane_shape(&self, frame: i32) -> u16 {
		self.word((0xBACD + ((2 * frame) & 0xFF)) as u16)
	}

	// --- sound
	pub fn engine_tone(&self, stick: i32) -> u8 {
		self.at_i(0xB4AC, stick & 3)
	}
	pub fn shell_pitch(&self, t: i32) -> u8 {
		self.at_i(0xB4C0, t)
	}
	pub fn score_pitch(&self, i: i32) -> u8 {
		self.at_i(0xB4E1, i)
	}

	// --- status panel
	pub fn panel_text(&self, i: i32) -> u8 {
		self.at_i(0xBB70, i)
	}
	pub fn player_two_text(&self, i: i32) -> u8 {
		self.at_i(0xBB8F, i)
	}
	pub fn logo_lettering(&self, i: i32) -> u8 {
		self.at_i(0xBEEE, i)
	}
	pub fn panel_symbols(&self, i: i32) -> u8 {
		self.at_i(0xBF2E, i)
	}
	pub fn player_labels(&self, i: i32) -> u8 {
		self.at_i(0xBF9E, i)
	}
	pub fn year_digits(&self, i: i32) -> u8 {
		self.at_i(0xBFB6, i)
	}
	pub fn logo_colour(&self, i: i32) -> u8 {
		self.at_i(0xB48D, i)
	}
	/// The scrolling line's text (character codes) from $B800 + i.
	pub fn scroller_text(&self, i: u32) -> u8 {
		if 0xB800 + i < 0xC000 {
			self.at((0xB800 + i) as u16)
		} else {
			0
		}
	}
}
