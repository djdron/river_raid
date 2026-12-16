//! The player's plane: where it is, how it banks, the river's speed under it, its fuel and its
//! state (port/src/plane.h).

use crate::fixed::lo;

pub const FLYING: u8 = 0;
pub const WAITING: u8 = 0x2F;
pub const LIFE_LOST: u8 = 0x30;
pub const CRASHED: u8 = 0xFE;
pub const NO_PLANE: u8 = 0xFF;
pub const LEFT: u8 = 7;
pub const RIGHT: u8 = 8;
pub const LEVEL: u8 = 9;
pub const EXPLODING: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plane {
	pub state: u8,      // $76
	pub x: u8,          // $57
	pub x_frac: u8,     // $58
	pub accel: u8,      // $2B
	pub frame: u8,      // $5E
	pub speed: u8,      // $59
	pub fuel: u8,       // $5B
	pub fuel_frac: u8,  // $5C
	pub stick: u8,      // $19
	pub stick_prev: u8, // $B9
}

impl Default for Plane {
	fn default() -> Self {
		Plane { state: 0, x: 0, x_frac: 0, accel: 0, frame: 0, speed: 0, fuel: 0, fuel_frac: 0, stick: 0x0F, stick_prev: 0 }
	}
}

impl Plane {
	pub fn flying(&self) -> bool {
		self.state == FLYING
	}
	pub fn exploding(&self) -> bool {
		self.state & 0x80 != 0
	}

	/// A455-A496
	pub fn steer(&mut self) {
		let mut f = LEVEL;
		let left = self.stick & 0x04 == 0;
		let right = self.stick & 0x08 == 0;
		if !left && !right {
			self.accel = 0;
			self.x_frac = 0;
		} else {
			let a = self.accel as i32 + 8;
			let full = a > 0xFF;
			if !full {
				self.accel = a as u8;
			}
			if !right {
				f = LEFT;
				if full {
					self.x = lo(self.x as i32 - 1);
					self.x_frac = 0x08;
				} else {
					let frac = self.x_frac as i32 - self.accel as i32;
					if frac < 0 {
						self.x = lo(self.x as i32 - 1);
					}
					self.x_frac = lo(frac);
				}
			} else {
				f = RIGHT;
				if full {
					self.x = lo(self.x as i32 + 1);
					self.x_frac = 0;
				} else {
					let start = if self.stick_prev & 0x80 != 0 { 0xFF } else { self.x_frac };
					let frac = start as i32 + self.accel as i32;
					if frac > 0xFF {
						self.x = lo(self.x as i32 + 1);
					}
					self.x_frac = lo(frac);
				}
			}
		}
		self.frame = f;
	}

	/// A497-A4B5
	pub fn change_speed(&mut self) {
		let faster = if self.stick & 0x01 == 0 {
			true
		} else if self.stick & 0x02 == 0 {
			false
		} else if self.speed == 0x80 {
			return;
		} else {
			self.speed < 0x80
		};
		if faster {
			if self.speed <= 0xFD {
				self.speed += 2;
			}
		} else if self.speed >= 0x41 {
			self.speed -= 2;
		}
	}

	/// A43F; false when the fuel has run out.
	pub fn burn_fuel(&mut self) -> bool {
		let frac = self.fuel_frac as i32 - 0x20;
		if frac < 0 {
			if self.fuel == 0 {
				return false;
			}
			self.fuel -= 1;
		}
		self.fuel_frac = lo(frac);
		true
	}

	/// A40A; true when the tank is full.
	pub fn refuel(&mut self) -> bool {
		let f = self.fuel as i32 + 2;
		if f > 0xFF {
			self.fuel = 0xFF;
			self.fuel_frac = 0xFF;
			return true;
		}
		self.fuel = f as u8;
		false
	}
}

/// The plane's bullet (missile 2): y ($56) is the row above its top row; 1 (or 0): none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bullet {
	pub y: u8,
}

impl Bullet {
	pub fn shown(&self) -> bool {
		self.y > 1
	}
	pub fn top(&self) -> i32 {
		(if (self.y as i32) - 1 < 0x1B { 0x1B } else { self.y as i32 - 1 }) + 1
	}
	pub fn move_to(&mut self, to: i32) {
		self.y = to as u8;
	}
	pub fn remove(&mut self) {
		self.y = 1;
	}
}
