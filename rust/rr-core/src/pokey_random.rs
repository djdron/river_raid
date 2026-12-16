//! POKEY's RANDOM register ($D20A): the top bits of a 17-bit polynomial counter that advances
//! every machine cycle; a read returns whatever state the counter is in at that moment
//! (port/src/pokey_random.h). The counter's jumps are linear over GF(2): a jump of n steps
//! applies the images of n's set bits, and the few lengths the game uses are cached as maps
//! read 4 bits at a time.

use crate::tv::{TvSystem, CYCLES_PER_LINE};
use std::sync::OnceLock;

const PERIOD: u32 = 0x1FFFF;
const BITS: usize = 17;
type Map = [u32; BITS];

#[derive(Clone)]
struct Jump {
	steps: u64,
	nibble: [[u32; 16]; 5],
}

#[derive(Clone)]
pub struct PokeyRandom {
	frame_state: u32,
	cycles_per_frame: i64,
	last_state: u32,
	last_at: u64,
	read_this_frame: bool,
	cache: [Jump; 6],
	next_jump: usize,
}

fn apply(m: &Map, mut s: u32) -> u32 {
	let mut r = 0;
	let mut j = 0;
	while s != 0 {
		if s & 1 != 0 {
			r ^= m[j];
		}
		j += 1;
		s >>= 1;
	}
	r
}

fn jumps() -> &'static [Map; BITS] {
	static T: OnceLock<[Map; BITS]> = OnceLock::new();
	T.get_or_init(|| {
		let mut m = [[0u32; BITS]; BITS];
		for (j, v) in m[0].iter_mut().enumerate() {
			*v = PokeyRandom::step(1 << j);
		}
		for k in 1..BITS {
			for j in 0..BITS {
				m[k][j] = apply(&m[k - 1], m[k - 1][j]);
			}
		}
		m
	})
}

impl PokeyRandom {
	pub fn new(seed: u32, tv: &TvSystem) -> Self {
		let s = seed % PERIOD;
		PokeyRandom {
			frame_state: if s != 0 { s } else { 1 },
			cycles_per_frame: tv.cycles_per_frame(),
			last_state: 0,
			last_at: 0,
			read_this_frame: false,
			cache: std::array::from_fn(|_| Jump { steps: 0, nibble: [[0; 16]; 5] }),
			next_jump: 0,
		}
	}

	/// Value read on `scanline` at cycle `cycle` of the current frame.
	pub fn read(&mut self, scanline: i32, cycle: i32) -> u8 {
		let at = scanline as u64 * CYCLES_PER_LINE as u64 + cycle as u64;
		if !self.read_this_frame || at > self.last_at {
			self.last_state = self.jump(at, self.frame_state);
			self.last_at = at;
			self.read_this_frame = true;
		}
		(self.last_state >> 9) as u8
	}
	/// Start of the next frame: the counter a whole frame on.
	pub fn next_frame(&mut self) {
		self.frame_state = self.jump(self.cycles_per_frame as u64, self.frame_state);
		self.read_this_frame = false;
	}

	/// The counter `steps` cycles on.
	pub fn advance(mut s: u32, steps: u64) -> u32 {
		let mut n = (steps % PERIOD as u64) as u32;
		let mut k = 0;
		while n != 0 {
			if n & 1 != 0 {
				s = apply(&jumps()[k], s);
			}
			k += 1;
			n >>= 1;
		}
		s
	}
	/// One cycle: x^17 + x^12 + 1.
	pub fn step(s: u32) -> u32 {
		(s >> 1) | (((s ^ (s >> 5)) & 1) << 16)
	}

	fn jump(&mut self, cycles: u64, s: u32) -> u32 {
		let steps = cycles % PERIOD as u64;
		if steps == 0 {
			return s;
		}
		let idx = match self.cache.iter().rposition(|c| c.steps == steps) {
			Some(i) => i,
			None => {
				let i = self.next_jump;
				self.next_jump = (self.next_jump + 1) % self.cache.len();
				let c = &mut self.cache[i];
				c.steps = steps;
				// (the fifth nibble is bit 16 alone: values 0 and 1)
				for (k, nibble) in c.nibble.iter_mut().enumerate() {
					for (v, out) in nibble.iter_mut().enumerate().take(if k < 4 { 16 } else { 2 }) {
						*out = Self::advance((v as u32) << (4 * k), steps);
					}
				}
				i
			}
		};
		let n = &self.cache[idx].nibble;
		n[0][(s & 15) as usize]
			^ n[1][((s >> 4) & 15) as usize]
			^ n[2][((s >> 8) & 15) as usize]
			^ n[3][((s >> 12) & 15) as usize]
			^ n[4][(s >> 16) as usize]
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_jump_is_the_steps_one_by_one() {
		let mut s = 0x1234;
		for n in [1u64, 2, 113, 29868, 35568, 0x1FFFE] {
			let mut t = s;
			for _ in 0..n {
				t = PokeyRandom::step(t);
			}
			assert_eq!(PokeyRandom::advance(s, n), t, "{n} steps");
			s = t;
		}
		assert_eq!(PokeyRandom::advance(s, 0x1FFFF), s, "the period");
	}
}
