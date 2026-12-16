//! POKEY sound: the four channels of the Atari's sound chip, from pulse to pulse
//! (port/src/pokey_sound.h, .cpp). Each channel divides the 64 kHz clock by AUDF+1; AUDC picks
//! what a pulse does to its output bit and the volume. The polynomial counters make the noise;
//! only their state at the 64 kHz ticks matters, so each is a position in its precomputed
//! sequence moved on by whole stretches of cycles. AUDCTL stays 0 in River Raid.

use crate::tv::NTSC;
use std::sync::OnceLock;

const CYCLES_PER_64K: i64 = 28;

fn poly_sequence(start: u32, mask: u32, tap1: u32, tap2: u32) -> Vec<u8> {
	let mut bits = Vec::new();
	let mut p = start;
	loop {
		bits.push((p & 1) as u8);
		p = ((p << 1) | (((p >> tap1) ^ (p >> tap2)) & 1)) & mask;
		if p == start {
			break;
		}
	}
	bits
}
fn poly4() -> &'static [u8] {
	static S: OnceLock<Vec<u8>> = OnceLock::new();
	S.get_or_init(|| poly_sequence(0x0F, 0x0F, 3, 2))
}
fn poly5() -> &'static [u8] {
	static S: OnceLock<Vec<u8>> = OnceLock::new();
	S.get_or_init(|| poly_sequence(0x1F, 0x1F, 4, 2))
}
fn poly17() -> &'static [u8] {
	static S: OnceLock<Vec<u8>> = OnceLock::new();
	S.get_or_init(|| poly_sequence(0x1FFFF, 0x1FFFF, 16, 11))
}

#[derive(Clone)]
pub struct PokeySound {
	sample_rate: f64,
	clock: f64,
	audf: [u8; 4],
	audc: [u8; 4],
	counter: [i32; 4],
	output: [u8; 4],
	tick: i32,
	poly4_pos: u32,
	poly5_pos: u32,
	poly17_pos: u32,
	level: i32,
	sample_pos: f64,
	sum: i64,
	sum_cycles: i64,
	dc_level: f64,
}

impl Default for PokeySound {
	fn default() -> Self {
		Self::new(48000, NTSC.clock)
	}
}

impl PokeySound {
	/// sample_rate: samples per second; clock: machine cycles per second.
	pub fn new(sample_rate: i32, clock: f64) -> Self {
		PokeySound {
			sample_rate: sample_rate as f64,
			clock,
			audf: [0; 4],
			audc: [0; 4],
			counter: [0; 4],
			output: [0; 4],
			tick: 0,
			poly4_pos: 0,
			poly5_pos: 0,
			poly17_pos: 0,
			level: 0,
			sample_pos: 0.0,
			sum: 0,
			sum_cycles: 0,
			dc_level: 0.0,
		}
	}
	pub fn clock(&self) -> f64 {
		self.clock
	}
	pub fn set_sample_rate(&mut self, rate: f64) {
		self.sample_rate = rate;
	}

	/// $D200-$D207 (AUDF1, AUDC1, ... AUDC4)
	pub fn write(&mut self, reg: i32, value: u8) {
		if !(0..=7).contains(&reg) {
			return;
		}
		if reg & 1 != 0 {
			self.audc[(reg >> 1) as usize] = value;
		} else {
			self.audf[(reg >> 1) as usize] = value;
		}
		self.level = self.compute_level();
	}

	fn compute_level(&self) -> i32 {
		let mut sum = 0;
		for c in 0..4 {
			let volume = (self.audc[c] & 0x0F) as i32;
			if self.audc[c] & 0x10 != 0 || self.output[c] != 0 {
				sum += volume;
			}
		}
		sum
	}

	fn do_tick(&mut self) {
		let p4 = poly4()[self.poly4_pos as usize];
		let p5 = poly5()[self.poly5_pos as usize];
		let p17 = poly17()[self.poly17_pos as usize];
		for c in 0..4 {
			self.counter[c] -= 1;
			if self.counter[c] >= 0 {
				continue;
			}
			self.counter[c] = self.audf[c] as i32;
			let v = self.audc[c];
			if v & 0x80 == 0 && p5 == 0 {
				continue;
			}
			if v & 0x20 != 0 {
				self.output[c] ^= 1;
			} else if v & 0x40 != 0 {
				self.output[c] = p4;
			} else {
				self.output[c] = p17;
			}
		}
		self.level = self.compute_level();
	}

	fn count(&mut self, mut cycles: i64, out: &mut Vec<i16>) {
		let cycles_per_sample = self.clock / self.sample_rate;
		if self.sample_pos + (cycles as f64) < cycles_per_sample {
			self.sum += self.level as i64 * cycles;
			self.sum_cycles += cycles;
			self.sample_pos += cycles as f64;
			return;
		}
		while cycles > 0 {
			let mut to_sample = (cycles_per_sample - self.sample_pos).ceil() as i64;
			if to_sample < 1 {
				to_sample = 1;
			}
			if to_sample > cycles {
				self.sum += self.level as i64 * cycles;
				self.sum_cycles += cycles;
				self.sample_pos += cycles as f64;
				return;
			}
			self.sum += self.level as i64 * to_sample;
			self.sum_cycles += to_sample;
			self.sample_pos += to_sample as f64 - cycles_per_sample;
			let v = self.sum as f64 / self.sum_cycles as f64;
			self.sum = 0;
			self.sum_cycles = 0;
			self.dc_level += (v - self.dc_level) * 0.0005;
			let s = (v - self.dc_level) * 800.0;
			out.push(s.clamp(-32767.0, 32767.0) as i16);
			cycles -= to_sample;
		}
	}

	fn advance_polys(&mut self, n: i64) {
		fn wrap(pos: &mut u32, n: i64, size: i64) {
			let p = *pos as i64;
			*pos = if n < size {
				if p + n >= size {
					p + n - size
				} else {
					p + n
				}
			} else {
				(p + n) % size
			} as u32;
		}
		wrap(&mut self.poly4_pos, n, poly4().len() as i64);
		wrap(&mut self.poly5_pos, n, poly5().len() as i64);
		wrap(&mut self.poly17_pos, n, poly17().len() as i64);
	}

	/// Runs `cycles` machine cycles and appends the resulting samples to `out`.
	pub fn run(&mut self, mut cycles: i64, out: &mut Vec<i16>) {
		while cycles > 0 {
			let to_tick = self.tick.max(1) as i64;
			let ticks = *self.counter.iter().min().unwrap() + 1;
			let to_pulse = to_tick + (ticks as i64 - 1) * CYCLES_PER_64K;
			if to_pulse > cycles {
				if cycles >= to_tick {
					let passed = 1 + (cycles - to_tick) / CYCLES_PER_64K;
					for c in self.counter.iter_mut() {
						*c -= passed as i32;
					}
					self.tick = (CYCLES_PER_64K - (cycles - to_tick - (passed - 1) * CYCLES_PER_64K)) as i32;
				} else {
					self.tick -= cycles as i32;
				}
				self.advance_polys(cycles);
				self.count(cycles, out);
				return;
			}
			for c in self.counter.iter_mut() {
				*c -= ticks - 1;
			}
			self.count(to_pulse - 1, out);
			self.advance_polys(to_pulse);
			self.tick = CYCLES_PER_64K as i32;
			self.do_tick();
			self.count(1, out);
			cycles -= to_pulse;
		}
	}
}
