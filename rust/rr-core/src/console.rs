//! The console's modes and counters: the frame counter, the attract mode and its timer, the
//! time without input, the pause, SELECT's repeat, the screen being cleared (port/src/console.h).

use crate::fixed::lo;

pub const PLAYING: u8 = 0;
pub const RESUMING: u8 = 1;
pub const PAUSED: u8 = 2;
pub const PAUSING: u8 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Console {
	pub frame_count: u8,   // $18
	pub attract_flags: u8, // $29
	pub attract_timer: u8, // $2A
	pub idle_time: u8,     // $78
	pub pause_state: u8,   // $24
	pub select_delay: u8,  // $25
	pub power_on_done: u8, // $28
	pub screen_on: u8,     // $C7
}

impl Console {
	pub fn attract(&self) -> bool {
		self.attract_flags & 0x80 != 0
	}
	pub fn paused(&self) -> bool {
		self.pause_state >= PAUSED
	}
	pub fn screen_off(&self) -> bool {
		self.idle_time & 0x80 != 0
	}

	/// A19E-A1F5: false when the main loop stops here this frame.
	pub fn keys(&mut self, active: bool, key_down: bool) -> bool {
		if active {
			self.idle_time = 0;
			self.pause_state = PLAYING;
		}
		if key_down {
			self.idle_time = 0;
		}
		match self.pause_state {
			PLAYING => {
				if key_down {
					self.pause_state = PAUSING;
					return false;
				}
			}
			RESUMING => {
				if !key_down {
					self.pause_state -= 1;
				}
			}
			PAUSED => {
				if !key_down {
					return false;
				}
				self.pause_state -= 1;
			}
			_ => {
				if key_down {
					return false;
				}
				self.pause_state -= 1;
				return false;
			}
		}
		!self.screen_off()
	}

	/// A2F5: true when the attract timer has just run out.
	pub fn attract_timer_tick(&mut self) -> bool {
		if self.attract_timer == 0 || self.frame_count & 7 != 0 {
			return false;
		}
		self.attract_timer = lo(self.attract_timer as i32 - 1);
		if self.attract_timer != 0 {
			return false;
		}
		self.attract_timer = 0xFF;
		true
	}

	/// The VBI's counters (B3D9-B3F0).
	pub fn count_frame(&mut self) {
		self.frame_count = lo(self.frame_count as i32 + 1);
		if self.frame_count == 0 {
			self.attract_flags = ((self.attract_flags as i32 + 1) & 0xC7) as u8;
			if self.attract_flags & 7 == 0 {
				self.idle_time = lo(self.idle_time as i32 + 1);
				if self.idle_time == 0 {
					self.idle_time = 0x80;
				}
			}
		}
	}

	/// A699: SELECT or OPTION held: true at once and then every 30 frames.
	pub fn select_repeat(&mut self, held: bool) -> bool {
		if !held {
			self.select_delay = 0;
			return false;
		}
		let repeat = self.select_delay == 0;
		self.select_delay = lo(self.select_delay as i32 - 1);
		repeat
	}
}
