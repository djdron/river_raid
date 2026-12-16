//! The sounds the game asks for, and the driver that plays them on POKEY's four channels once a
//! frame (the vertical blank's B2A5-B3D8; port/src/sound.h, .cpp).

use crate::fixed::lo;
use crate::plane::{Plane, FLYING};
use crate::rom::Rom;

/// POKEY sound registers ($D200-$D207). AUDCTL stays 0 in River Raid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PokeyRegs {
	pub audf: [u8; 4],
	pub audc: [u8; 4],
}

/// Not in the original: the attract mode with sound (river viewer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttractSound {
	pub on: bool,
	pub engine_pitch: u8,
	pub engine_stick: u8,
}

impl Default for AttractSound {
	fn default() -> Self {
		AttractSound { on: false, engine_pitch: 0, engine_stick: 0x0F }
	}
}

/// What the driver needs of the rest of the game this frame.
pub struct SoundContext<'a> {
	pub plane: &'a Plane,
	pub paused: bool,
	pub attract: bool,
	pub shell_timer: u8,
	pub attract_sound: AttractSound,
}

pub const CRASH: u8 = 1;
pub const OUT_OF_FUEL: u8 = 2;
pub const TANK_FULL: u8 = 3;
pub const REFUEL: u8 = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sounds {
	pub start_beep: u8,  // $C6
	pub event: u8,       // $7A
	pub event_time: u8,  // $7B
	pub explosion: u8,   // $7C
	pub fire: u8,        // $7D
	pub bonus: u8,       // $7E
	pub missile: u8,     // $7F
	pub crash_pitch: u8, // $052C
}

impl Sounds {
	/// B2A5-B3D8: sets the four channels from the sounds asked for and the game.
	pub fn drive(&mut self, p: &mut PokeyRegs, c: &SoundContext, random: &mut dyn FnMut() -> u8, rom: &Rom) {
		let silence_234 = |p: &mut PokeyRegs| {
			p.audc[1] = 0;
			p.audc[2] = 0;
			p.audc[3] = 0;
		};
		if self.start_beep != 0 {
			self.start_beep -= 1;
			p.audf[0] = 0x40;
			p.audc[0] = 0xAF;
			silence_234(p);
			return;
		}
		if c.paused {
			p.audc[0] = 0;
			silence_234(p);
			return;
		}
		// channel 1
		let mut pitch: u8 = 0x39;
		let mut control: u8 = 0;
		let mut last: u8 = 0;
		let mut set_pitch = true;
		let attract_on = c.attract_sound.on && c.attract;
		if self.event != 0 {
			let mut volume = self.event_time;
			if self.event <= OUT_OF_FUEL {
				if self.event == OUT_OF_FUEL {
					pitch = 0x11;
				}
				volume = (volume >> 1) | 0x80;
			} else {
				pitch = if self.event == TANK_FULL { 0x1F } else { 0x3F };
				volume = lo(volume as i32 + 0xA0);
			}
			control = volume;
			last = volume;
			self.event_time = lo(self.event_time as i32 - 1);
			if self.event_time == 0 {
				self.event = 0;
				last = 0;
			}
		} else if c.plane.state != FLYING && !attract_on {
			last = c.plane.state;
			set_pitch = false;
		} else {
			let mut engine = true;
			if c.plane.fuel < 0x40 {
				let time = lo(if self.event_time != 0 { self.event_time } else { 0x3F } as i32 - 1);
				self.event_time = time;
				let mut beep: u8 = 0;
				if c.plane.fuel < 0x04 {
					beep = lo(((c.plane.fuel as i32) << 2) | (c.plane.fuel_frac >> 6) as i32);
					beep = lo((lo((beep ^ 0xFF) as i32 + 0x20) as i32) << 1);
				}
				if beep == 0 && time >= 0x1C {
					beep = time;
				}
				if beep != 0 {
					pitch = lo((beep as i32) << 1);
					last = pitch;
					control = 0xAF;
					engine = false;
				}
			}
			if engine {
				pitch = lo(0x1F - (c.plane.speed >> 4) as i32);
				if self.crash_pitch >= 0x1B {
					pitch = self.crash_pitch;
					self.crash_pitch -= 1;
				}
				control = rom.engine_tone(c.plane.stick as i32);
				last = control;
				if attract_on {
					if c.attract_sound.engine_pitch != 0 {
						pitch = c.attract_sound.engine_pitch;
					}
					control = rom.engine_tone(c.attract_sound.engine_stick as i32);
					last = control;
				}
			}
		}
		if set_pitch {
			p.audf[0] = pitch;
		}
		p.audc[0] = control;
		// channel 2
		pitch = last;
		control = self.explosion;
		if control != 0 {
			self.explosion -= 1;
			control = (((control >> 1) + 4) & 0x0F) + 0x80;
			pitch = random() | 0x18;
		}
		let t = self.missile;
		if t != 0 {
			self.missile -= 1;
			if !c.attract || c.attract_sound.on {
				control = lo(t as i32 + 0x46);
				pitch = (lo((control ^ 0x0E) as i32 + 4) & 0x0F) << 2;
			}
		}
		p.audf[1] = pitch;
		p.audc[1] = control;
		// channel 3
		control = 0;
		pitch = 0;
		let t = self.fire;
		if t != 0 {
			self.fire -= 1;
			let twice = lo((lo(0x1C - t as i32) as i32) << 1);
			pitch = lo(lo((twice as i32) << 1) as i32 + twice as i32 + (twice >> 7) as i32);
			control = 0xA8;
		}
		if self.bonus != 0 {
			self.bonus -= 1;
			let t = self.bonus;
			control = (t & 0x0F) + 0xA0;
			pitch = rom.score_pitch((t >> 4) as i32);
		}
		p.audf[2] = pitch;
		p.audc[2] = control;
		// channel 4
		control = 0;
		if (!c.attract || c.attract_sound.on) && c.shell_timer & 0x80 == 0 && c.shell_timer != 0 {
			if c.shell_timer < 0x11 {
				p.audf[3] = rom.shell_pitch(c.shell_timer as i32);
				control = 0xAC;
			} else {
				control = 0x8C;
				p.audf[3] = random() | 0x20;
			}
		}
		p.audc[3] = control;
	}
}
