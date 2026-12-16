//! The tank on the bank road, the shell it fires across the river, and the missile of the
//! helicopter that fires (port/src/tank.h, .cpp).

use crate::fixed::lo;
use crate::objects::{slotflag, Slot};
use crate::rom::Rom;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tank {
	pub kind: u8,  // $38 0 none; 5/6 facing right/left; bit 7: destroyed
	pub x: u8,     // $39
	pub y: u8,     // $3A
	pub fires: u8, // $41 bit 7: drives to the river and fires
}

impl Tank {
	pub fn facing_right(&self) -> bool {
		self.kind < 6
	}
	/// A21B-A26A
	pub fn drive(&mut self, frame_count: u8, shell: &mut Shell, moving: bool, at_edge: bool, bridge_hit: bool, rom: &Rom) {
		let every = if self.kind >= 4 && self.kind < 8 { 0x03 } else { 0x0F };
		if every & frame_count != 0 {
			return;
		}
		let mut go = false;
		if shell.none() && moving {
			if self.fires & 0x80 != 0 {
				if self.y >= 0x1A {
					if !at_edge {
						go = true;
					} else {
						shell.timer = lo(shell.timer as i32 + 1); // fire ($FF -> timer 0)
					}
				}
			} else if !bridge_hit {
				go = true;
			}
		}
		if go {
			if (self.kind & 0x7F) < 6 {
				self.x = lo(self.x as i32 + 1);
			} else {
				self.x = lo(self.x as i32 - 1);
			}
		}
		self.kind = if self.kind & 0x80 != 0 { 0x03 } else { rom.next_tank_kind(self.kind) };
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shell {
	pub timer: u8,      // $50 bit 7 no shell; 0 launch; 1-$10 flight; $11-$38 explosion
	pub y: u8,          // $40
	pub x: u8,          // $3C
	pub x_frac: u8,     // $3D
	pub speed: u8,      // $3E
	pub speed_frac: u8, // $3F
	pub frame: u8,      // $3B
	pub colour: u8,     // COLPM0
}

impl Shell {
	pub fn none(&self) -> bool {
		self.timer & 0x80 != 0
	}
	pub fn exploding(&self) -> bool {
		self.timer >= 0x11
	}
	/// A607-A671
	pub fn step(&mut self, tank: &Tank, no_plane: bool, rom: &Rom) {
		let mut f: u8 = 0;
		if !self.none() {
			let mut count = true;
			let right = tank.facing_right();
			if self.timer == 0 {
				if tank.y < 0x19 {
					count = false;
				} else {
					self.y = lo(tank.y as i32 - 6);
					self.x_frac = 0;
					if right {
						let sum = tank.x as i32 + 9;
						self.x = lo(sum - 4 - if sum > 0xFF { 0 } else { 1 });
					} else {
						self.x = lo(tank.x as i32 - 4);
					}
					f = 1;
				}
			} else if self.timer < 0x11 {
				self.y = lo(self.y as i32 + rom.shell_rise(self.timer as i32) as i32);
				if right {
					let frac = self.x_frac as i32 + self.speed_frac as i32;
					self.x_frac = lo(frac);
					self.x = lo(self.x as i32 + self.speed as i32 + (frac >> 8));
				} else {
					let frac = self.x_frac as i32 - self.speed_frac as i32;
					self.x_frac = lo(frac);
					self.x = lo(self.x as i32 - self.speed as i32 - if frac < 0 { 1 } else { 0 });
				}
				f = 1;
			} else {
				f = lo(((self.timer as i32 - 0x11) >> 3) + 2);
			}
			if count {
				let mut t = lo(self.timer as i32 + 1);
				if t >= 0x39 {
					t = if no_plane { 0xFF } else { 0 };
					f = 0;
				}
				self.timer = t;
			}
		}
		self.frame = f;
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Missile {
	pub x: u8,    // $C1 0: no missile
	pub y: u8,    // $C2
	pub step: u8, // $C0 +2 or -2 per frame
}

impl Missile {
	/// A5B7-A605; true when one is fired.
	pub fn step(&mut self, shooter: Option<&Slot>, moving: bool, hit_bank: bool) -> bool {
		let mut nx: u8 = 0;
		let mut fired = false;
		if let Some(sh) = shooter {
			if self.x != 0 {
				if !hit_bank {
					nx = lo(self.x as i32 + self.step as i32);
				}
			} else {
				if !moving {
					self.x = 0;
					return false;
				}
				let ny = lo(sh.y as i32 - 0x3C);
				if ny < 0x1C {
					return false;
				}
				self.y = ny;
				fired = true;
				nx = lo(sh.x as i32 - 3);
				if sh.flags & slotflag::FACING_LEFT != 0 {
					self.step = 0xFE;
				} else {
					self.step = 0x02;
					nx = lo(nx as i32 + 10);
				}
			}
		}
		self.x = nx;
		fired
	}
}
