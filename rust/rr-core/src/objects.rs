//! The game's objects on the river: the ones in the slots (ships, helicopters, jets, balloons,
//! fuel depots, bridges, explosions), the tank on the bank road, its shell and the helicopter's
//! missile (port/src/objects.h, .cpp). A slot's kind is also its animation frame; what a kind
//! does is looked up each frame: object_kind(slot.kind) gives the one object of the type that
//! knows it (a trait object, as the C++ classes are).

use crate::fixed::lo;
use crate::river_gen::{BankObstacle, RiverState, BANK_SHADE, BRIDGE_BLOCK, DECO_LEFT, ISLAND};
use crate::rom::{object, Rom};
use crate::tank::{Missile, Shell, Tank};

pub const SLOTS: usize = 11;
pub const NO_SLOT: u8 = 11;

pub mod slotflag {
	pub const BRIDGE: u8 = 0x80;
	pub const AWAKE: u8 = 0x40;
	pub const TURNED: u8 = 0x10;
	pub const FACING_LEFT: u8 = 0x08;
	pub const TOUCHING_EDGE: u8 = 0x01;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slot {
	pub y: u8,     // $0C+i
	pub x: u8,     // $0516+i
	pub flags: u8, // $42+i
	pub kind: u8,  // $0500+i
	pub ty: u8,    // $050B+i (type)
	pub size: u8,  // $0521+i
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Objects {
	pub slot: [Slot; SLOTS],
	pub first_slot: u8,     // $4D
	pub entering_slot: u8,  // $4E
	pub shooter_slot: u8,   // $51
	pub entering_lines: u8, // $32
	pub slot_parity: u8,    // $33
	pub wide_object: u8,    // $B8
	pub place_width: u8,    // $B3
	pub tank: Tank,
	pub shell: Shell,
	pub missile: Missile,
	pub island_object_side: u8, // $37
}

// a + b + carry as the 6502's ADC
fn add_with_carry(a: u8, b: u8, carry: &mut i32) -> u8 {
	let r = a as i32 + b as i32 + *carry;
	*carry = (r > 0xFF) as i32;
	lo(r)
}
// a - b as the 6502's SBC
fn subtract_with_borrow(a: u8, b: u8, carry: &mut i32) -> u8 {
	let r = a as i32 - b as i32 - (1 - *carry);
	*carry = (r >= 0) as i32;
	lo(r)
}

#[derive(PartialEq, Clone, Copy)]
enum Side {
	Random,
	Left,
	Right,
	RightOfIsland,
}

impl Objects {
	/// $AB76-$ABF2: everything moves down one line; the slots shift when the lowest leaves.
	fn scroll(&mut self) {
		self.tank.y = lo(self.tank.y as i32 + 1);
		self.shell.y = lo(self.shell.y as i32 + 1);
		self.missile.y = lo(self.missile.y as i32 + 1);
		for s in self.slot.iter_mut() {
			s.y = lo(s.y as i32 + 1);
		}
		if self.slot[SLOTS - 1].y == 0 && self.first_slot < NO_SLOT {
			let mut n = SLOTS as i32 - 2;
			while n >= 0 && n >= self.first_slot as i32 {
				self.slot[n as usize + 1] = self.slot[n as usize];
				n -= 1;
			}
			self.slot_parity ^= 1;
			self.first_slot += 1;
			if self.shooter_slot < NO_SLOT {
				self.shooter_slot += 1;
			}
			if self.entering_slot < NO_SLOT {
				self.entering_slot += 1;
			}
		}
	}

	/// $AC62-$AC8B
	fn choose_enemy(&mut self, r: &RiverState, rom: &Rom) -> u8 {
		let mut ty = rom.enemy_choice((r.rnd_b & 7) as i32);
		if ty == object::JET {
			if r.level < 5 {
				ty = object::SHIP;
			}
		} else if ty == object::BALLOON && (r.line_in_block != 0 || r.level < 3) {
			ty = object::HELICOPTER;
		}
		if ty == object::SHIP {
			self.wide_object = 5;
		}
		ty
	}

	/// $AC8C-$AD28
	fn position_object(&mut self, r: &mut RiverState, ty: &mut u8, x: &mut u8, facing_left: &mut bool) {
		let island = r.island_flags & ISLAND != 0;
		if r.section_width == r.prev_section_width {
			self.place_width = r.section_width;
			if r.level & 1 != 0 {
				let limit = lo(if self.wide_object != 0 { 0x37 } else { 0x3F } - r.bank_margin as i32);
				*x = lo((r.rnd_a & 0x3F) as i32 + r.bank_margin as i32).min(limit);
				*x = lo(*x as i32 + r.island_width as i32);
				*facing_left = r.rnd_a & 0x80 != 0;
				return;
			}
			*x = r.level >> 1;
		} else {
			self.place_width = r.section_width.max(r.prev_section_width);
			*x = self.place_width;
		}
		let too_narrow = if island { 0x0D } else { 0x0E };
		if too_narrow < self.place_width && *ty != object::JET {
			*ty = 1;
			return;
		}
		let narrow = if r.sections_left == 1 {
			r.bank_margin = lo(r.bank_margin as i32 + 2);
			true
		} else {
			(if island { 0x0A } else { 0x0D }) < self.place_width
		};
		if narrow && *ty == object::SHIP {
			self.wide_object = 0;
			*ty = object::HELICOPTER;
		}
		let mut carry = ((self.place_width >> 6) & 1) as i32;
		*x = lo((self.place_width as i32) << 2);
		let mut side = Side::Random;
		if *x != 0 && island {
			*x = add_with_carry(!*x, 0x41, &mut carry);
			self.island_object_side = r.rnd_a;
			if r.rnd_a & 0x80 == 0 {
				side = Side::RightOfIsland;
			} else {
				*x = add_with_carry(!*x, 0x80, &mut carry);
				if *x != 0 {
					side = Side::Left;
				}
			}
		}
		if side == Side::Random {
			side = if r.rnd_a & 0x80 != 0 { Side::Right } else { Side::Left };
		}
		if side == Side::Left {
			carry = 1;
			*x = add_with_carry(*x, r.bank_margin, &mut carry);
			if *x != 0 {
				return;
			}
			side = Side::Right;
		}
		if side == Side::Right {
			*x = add_with_carry(!*x, 0x81, &mut carry);
		}
		carry = (*ty >= object::FUEL) as i32;
		*x = subtract_with_borrow(*x, 8, &mut carry);
		*x = subtract_with_borrow(*x, r.bank_margin, &mut carry);
		if self.wide_object != 0 {
			*x = subtract_with_borrow(*x, 8, &mut carry);
		}
		*facing_left = true;
	}

	/// $ABF3-$AD8D: every 16 lines a new object goes into the next free slot at the top.
	fn place(&mut self, r: &mut RiverState, rom: &Rom) {
		self.first_slot -= 1;
		let n = self.first_slot as usize;
		self.entering_slot = n as u8;
		self.wide_object = 0;
		self.slot[n].flags = r.block_flags;
		let mut ty: u8 = 1;
		let mut x: u8;
		let mut place = false;
		let mut enemy = false;
		let mut facing_left = false;
		if r.block_flags & BRIDGE_BLOCK != 0 {
			r.section_bank_colour = (r.block_flags & BANK_SHADE) | 0xD2;
			self.wide_object = 7;
			ty = object::BRIDGE;
			x = lo(r.island_width as i32 - 6);
		} else if r.line_in_block != 0 {
			x = lo(r.level as i32 - 8);
			if x & 0x80 == 0 {
				if x >= 0x20 {
					enemy = true;
				} else {
					x = lo((x as i32) << 3);
					if x >= r.rnd_b {
						enemy = true;
					}
				}
			}
		} else {
			ty = object::EMPTY;
			x = lo(r.sections_left as i32 + r.blocks_left as i32);
			if x < 0x12 {
				let level = r.level.min(r.depot_level_limit);
				x = lo((0x3F - level as i32) << 1);
				if x < r.rnd_b {
					enemy = true;
				} else if r.rnd_a & 0x40 == 0 {
					ty = object::FUEL;
					place = true;
				}
			}
		}
		if enemy {
			ty = self.choose_enemy(r, rom);
			place = true;
		}
		if place {
			self.position_object(r, &mut ty, &mut x, &mut facing_left);
		}
		if facing_left && ty != object::FUEL {
			self.slot[n].flags |= slotflag::FACING_LEFT;
		}
		// $AD37: store the object
		let mut bank = r.bank;
		if r.corridor & 0x80 != 0 {
			bank = bank.clamp(0x18, 0x28);
		}
		let obj = &mut self.slot[n];
		obj.x = lo(bank as i32 + lo(x as i32 + 0x20) as i32);
		obj.kind = ty;
		obj.ty = ty;
		if ty == object::HELICOPTER && self.shooter_slot >= NO_SLOT && r.sections_left < 0x0E && r.rnd_c & 0x70 == 0 && r.level >= 0x0D {
			obj.kind = object::SHOOTER;
			obj.ty = object::SHOOTER;
			self.missile.x = 0;
			self.shooter_slot = n as u8;
		}
		self.entering_lines = lo(rom.object_height(ty) as i32 + 4);
		let obj = &mut self.slot[n];
		obj.size = rom.object_size(ty);
		obj.y = lo(0x61 - self.entering_lines as i32);
		if (r.line_in_block | self.tank.kind) == 0 {
			self.place_tank(r, rom);
		}
	}

	/// $AD8E-$AE93: at a block start, maybe a tank on a road.
	fn place_tank(&mut self, r: &RiverState, rom: &Rom) {
		if r.block_flags & BRIDGE_BLOCK != 0 {
			let rnd = r.rnd_a & 0x7F;
			self.tank.y = 0x0B;
			self.tank.fires = 0;
			self.shell.speed_frac = 0;
			self.shell.speed = 2;
			self.tank.kind = if rnd >= 0x40 { 6 } else { 5 };
			self.tank.x = lo(rnd as i32 + 0x40);
			return;
		}
		let width = r.section_width.min(r.prev_section_width);
		if self.slot[self.entering_slot as usize].kind < object::HELICOPTER
			|| r.level < 7
			|| r.sections_left < 5
			|| r.sections_left >= 0x0E
			|| r.rnd_c & 0xC0 != 0
			|| !(2..0x0E).contains(&width)
		{
			return;
		}
		let mut speed = r.rnd_c >> 3;
		if r.level == 0x0A {
			speed ^= 7;
		}
		speed &= 6;
		if speed == 0 && r.island_flags & ISLAND == 0 && width < 8 {
			speed = 8;
		}
		self.shell.speed = rom.shell_speed(speed as i32);
		self.shell.speed_frac = rom.shell_speed_frac(speed as i32);
		let mut kind: u8 = 5;
		let x: u8;
		let deco_left = r.deco_flags & DECO_LEFT != 0;
		let deco_right = r.deco_flags != 0 && !deco_left;
		if r.island_flags & ISLAND != 0 {
			if r.deco_flags != 0 || !(4..0x0B).contains(&width) {
				return;
			}
			if r.rnd_c & 1 != 0 {
				kind += 1;
			}
			x = 0x7C;
		} else {
			let odd = r.level & 1 != 0;
			let mut start = if odd { r.rnd_c & 0x1F } else { rom.tank_start_x(width as i32) };
			let right_bank = start >= if odd { 0x10 } else { 0x50 };
			if odd && right_bank {
				start = lo(start as i32 + 0x58);
			}
			let mirror;
			if right_bank {
				mirror = deco_right;
				if !deco_right {
					kind += 1;
				}
			} else {
				mirror = deco_left;
				if deco_left {
					kind += 1;
				}
			}
			if odd {
				if mirror {
					start = lo(0x78 - start as i32);
				}
				x = lo(start as i32 + r.bank as i32 + 0x20);
			} else {
				if mirror {
					start = lo(0x98 - start as i32);
				}
				x = lo(start as i32 + 0x30);
			}
		}
		self.tank.x = x;
		self.tank.kind = kind;
		self.tank.y = 0x0C;
		self.shell.timer = 0xFF;
		self.tank.fires = 0xFF;
	}

	/// The entering object, which the bank keeps clear of.
	pub fn obstacle(&self) -> BankObstacle {
		let mut o = BankObstacle::default();
		if self.entering_slot < NO_SLOT && self.slot[self.entering_slot as usize].ty >= object::HELICOPTER {
			let s = &self.slot[self.entering_slot as usize];
			o.present = true;
			o.x = s.x;
			o.size = s.size;
		}
		o.island_side = self.island_object_side;
		o
	}

	/// After the river's line ($AB76-$AE96).
	pub fn after_line(&mut self, river: &mut RiverState, rom: &Rom) {
		self.scroll();
		if self.entering_slot < NO_SLOT {
			if self.entering_lines >= 1 && self.entering_lines <= 0x80 {
				self.entering_lines -= 1;
				return;
			}
			self.entering_slot = NO_SLOT;
		}
		if river.line_in_block & 0x0F != 0 || self.first_slot == 0 {
			return;
		}
		self.place(river, rom);
		self.entering_lines = lo(self.entering_lines as i32 - 1);
	}

	/// Respawn ($B0F1, $B15E).
	pub fn restore_checkpoint(&mut self, river: &RiverState, rom: &Rom) {
		let reset = |addr: i32| rom.reset_value(addr - 0x4D);
		self.first_slot = reset(0x4D);
		self.entering_slot = reset(0x4E);
		self.shell.timer = reset(0x50);
		self.shooter_slot = reset(0x51);
		self.entering_lines = 0;
		self.slot_parity = 0;
		self.island_object_side = 0;
		self.tank.kind = 0;
		self.tank.x = 0;
		self.tank.y = 0;
		self.shell.speed = 0;
		self.shell.speed_frac = 0;
		self.shell.y = 0;
		self.tank.fires = 0;
		for s in self.slot.iter_mut() {
			s.kind = 0;
			s.x = 0;
			s.ty = 0;
			s.size = 0;
			s.flags = 0;
		}
		let bridge = &mut self.slot[SLOTS - 1];
		self.entering_lines = 0x17;
		bridge.ty = object::BRIDGE;
		bridge.y = 0x4A;
		bridge.flags = river.block_flags;
		self.first_slot = SLOTS as u8 - 1;
		self.entering_slot = SLOTS as u8 - 1;
	}
}

/// What an object's move needs from the rest of the game this frame.
#[derive(Clone, Copy, Default)]
pub struct MoveContext {
	pub frame_count: u8,
	pub slot_parity: u8,
	pub slot: i32,
	pub moving: bool,
}

/// What a kind of object does each frame.
pub trait ObjectKind: Sync {
	fn name(&self) -> &'static str;
	/// A26C-A2C9: the animation
	fn animate(&self, _obj: &mut Slot, _frame_count: u8, _rom: &Rom) {}
	/// A2CA-A2ED: the move
	fn step(&self, _obj: &mut Slot, _c: &MoveContext) {}
	/// It turns round at the river edge: the display tests its rows against the edge
	fn turns_at_edge(&self) -> bool {
		false
	}
}

/// One step left or right, wrapping round the screen (A2CA)
fn step(obj: &mut Slot) {
	if obj.flags & slotflag::FACING_LEFT != 0 {
		obj.x = lo(obj.x as i32 - 1);
		if obj.x < 0x2C {
			obj.x = 0xD4;
		}
	} else {
		obj.x = lo(obj.x as i32 + 1);
		if obj.x >= 0xD5 {
			obj.x = 0x2C;
		}
	}
}

/// The next frame from the ROM's table every `every + 1` frames
fn animate_every(every: u8, obj: &mut Slot, frame_count: u8, rom: &Rom) {
	if every & frame_count == 0 {
		obj.kind = rom.next_kind(obj.kind);
	}
}

/// What stays in the water and goes to and fro (helicopters, balloons, ships)
fn wander(obj: &mut Slot, c: &MoveContext) {
	if !c.moving {
		return;
	}
	if (c.slot ^ c.frame_count as i32 ^ c.slot_parity as i32) & 1 != 0 {
		return;
	}
	let flags = obj.flags;
	if flags & slotflag::AWAKE == 0 {
		return;
	}
	if flags & slotflag::TOUCHING_EDGE != 0 {
		if flags & slotflag::TURNED == 0 {
			obj.flags = flags ^ (slotflag::TURNED | slotflag::FACING_LEFT);
		}
	} else {
		obj.flags = flags & !slotflag::TURNED;
	}
	step(obj);
}

struct Explosion;
impl ObjectKind for Explosion {
	fn name(&self) -> &'static str {
		"explosion"
	}
	fn animate(&self, obj: &mut Slot, fc: u8, rom: &Rom) {
		animate_every(0x07, obj, fc, rom)
	}
}

struct Jet;
impl ObjectKind for Jet {
	fn name(&self) -> &'static str {
		"jet"
	}
	fn animate(&self, obj: &mut Slot, fc: u8, rom: &Rom) {
		animate_every(0x01, obj, fc, rom)
	}
	fn step(&self, obj: &mut Slot, c: &MoveContext) {
		if c.moving {
			step(obj);
		}
	}
}

struct Helicopter;
impl ObjectKind for Helicopter {
	fn name(&self) -> &'static str {
		"helicopter"
	}
	fn animate(&self, obj: &mut Slot, fc: u8, rom: &Rom) {
		animate_every(0x01, obj, fc, rom)
	}
	fn step(&self, obj: &mut Slot, c: &MoveContext) {
		wander(obj, c)
	}
	fn turns_at_edge(&self) -> bool {
		true
	}
}

struct Balloon;
impl ObjectKind for Balloon {
	fn name(&self) -> &'static str {
		"balloon"
	}
	fn step(&self, obj: &mut Slot, c: &MoveContext) {
		if c.moving && c.frame_count & 2 != 0 {
			return;
		}
		wander(obj, c)
	}
	fn turns_at_edge(&self) -> bool {
		true
	}
}

struct Ship;
impl ObjectKind for Ship {
	fn name(&self) -> &'static str {
		"ship"
	}
	fn step(&self, obj: &mut Slot, c: &MoveContext) {
		wander(obj, c)
	}
	fn turns_at_edge(&self) -> bool {
		true
	}
}

struct Bridge;
impl ObjectKind for Bridge {
	fn name(&self) -> &'static str {
		"bridge"
	}
}

struct FuelDepot;
impl ObjectKind for FuelDepot {
	fn name(&self) -> &'static str {
		"fuel depot"
	}
}

/// The class of the object of this kind
pub fn object_kind(kind: u8) -> &'static dyn ObjectKind {
	static EXPLOSION: Explosion = Explosion;
	static JET: Jet = Jet;
	static HELICOPTER: Helicopter = Helicopter;
	static BALLOON: Balloon = Balloon;
	static SHIP: Ship = Ship;
	static BRIDGE: Bridge = Bridge;
	static DEPOT: FuelDepot = FuelDepot;
	if kind < object::JET {
		&EXPLOSION
	} else if kind == object::JET {
		&JET
	} else if kind < object::BALLOON {
		&HELICOPTER
	} else if kind == object::BALLOON {
		&BALLOON
	} else if kind == object::SHIP {
		&SHIP
	} else if kind == object::BRIDGE {
		&BRIDGE
	} else {
		&DEPOT
	}
}

/// A26C-A2ED: every slot's object animates, then moves.
pub fn move_objects(s: &mut Objects, level: u8, frame_count: u8, plane_moving: bool, rom: &Rom) {
	let mut c = MoveContext { frame_count, slot_parity: s.slot_parity, slot: 0, moving: plane_moving && (level >> 1) != 0 };
	for n in s.first_slot as usize..SLOTS {
		let obj = &mut s.slot[n];
		object_kind(obj.kind).animate(obj, frame_count, rom);
		c.slot = n as i32;
		object_kind(obj.kind).step(obj, &c);
	}
}
