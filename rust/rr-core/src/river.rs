//! The river on the screen: its lines, newest first, each its shores and the decorations on
//! its banks (port/src/river.h, .cpp). The river and its objects (World) make the lines; push()
//! adds the next one at the top.

use crate::river_draw::line_bank_colour;
use crate::river_gen::{line_bytes, Decoration, Line, Shores, LINE_BYTES};
use crate::rom::Rom;
use crate::world::{World, WorldState};

/// The newest N items, newest first ([0]), in a ring.
#[derive(Clone)]
pub struct Recent<T: Clone + Default, const N: usize> {
	items: Vec<T>,
	head: usize,
	size: usize,
}

impl<T: Clone + Default, const N: usize> Default for Recent<T, N> {
	fn default() -> Self {
		assert!(N.is_power_of_two());
		Recent { items: Vec::new(), head: 0, size: 0 }
	}
}

impl<T: Clone + Default, const N: usize> Recent<T, N> {
	pub fn len(&self) -> usize {
		self.size
	}
	pub fn is_empty(&self) -> bool {
		self.size == 0
	}
	pub fn get(&self, i: usize) -> &T {
		&self.items[(self.head + i) & (N - 1)]
	}
	pub fn back(&self) -> &T {
		self.get(self.size - 1)
	}
	pub fn clear(&mut self) {
		self.head = 0;
		self.size = 0;
	}
	pub fn push(&mut self, item: T) {
		if self.items.is_empty() {
			self.items.resize(N, T::default());
		}
		self.head = (self.head + N - 1) & (N - 1);
		self.items[self.head] = item;
		if self.size < N {
			self.size += 1;
		}
	}
}

pub const KEPT: usize = 256;

#[derive(Clone, Default)]
pub struct River {
	pub lines: Recent<Line, KEPT>,
	/// The decorations whose rows are on the lines kept, oldest first.
	pub decorations: Vec<Decoration>,
	pub count: i64,
	pub line_bank: Recent<u8, KEPT>,
	pub keep_line_states: bool,
	pub line_states: Recent<WorldState, KEPT>,
}

impl River {
	pub fn clear(&mut self) {
		self.lines.clear();
		self.decorations.clear();
		self.count = 0;
		self.line_bank.clear();
		self.line_states.clear();
	}

	fn add(&mut self, rom: &Rom, world: &World, line: &Line) {
		self.lines.push(*line);
		self.line_bank.push(line_bank_colour(rom, &world.gen.s, &world.objects));
		if line.deco.width != 0 {
			let d = &line.deco;
			let first = self.count - line.row as i64;
			let same = self.decorations.last().is_some_and(|b| b.line == first && b.bitmap == d.bitmap && b.pos == d.pos);
			if !same {
				let mut nd = *d;
				nd.line = first;
				self.decorations.push(nd);
			}
		}
		self.count += 1;
		while let Some(f) = self.decorations.first() {
			if f.line + f.rows as i64 <= self.count - KEPT as i64 {
				self.decorations.remove(0);
			} else {
				break;
			}
		}
	}

	/// The next line goes above the others.
	pub fn push(&mut self, rom: &Rom, world: &mut World) {
		if self.keep_line_states {
			self.line_states.push(world.state());
		}
		let mut line = Line::default();
		world.next_line(rom, &mut line);
		self.add(rom, world, &line);
	}

	/// The lines again: `count` of them from the state before the oldest.
	pub fn rebuild(&mut self, rom: &Rom, mut world: World, oldest: &WorldState, count: i32) {
		world.set_state(oldest);
		self.clear();
		let mut line = Line::default();
		for _ in 0..count {
			if self.keep_line_states {
				self.line_states.push(world.state());
			}
			world.next_line(rom, &mut line);
			self.add(rom, &world, &line);
		}
	}

	/// The shores of the river's row r (0: its top line), None past the lines made.
	pub fn shores_at(&self, r: i32) -> Option<&Shores> {
		if r >= 0 && (r as usize) < self.lines.len() {
			Some(&self.lines.get(r as usize).shores)
		} else {
			None
		}
	}

	/// Line k as the original's screen memory has it.
	pub fn line_bytes(&self, rom: &Rom, k: usize, out: &mut [u8; LINE_BYTES]) {
		let n = self.count - 1 - k as i64;
		let deco = self.decorations.iter().rev().find(|d| n >= d.line && n < d.line + d.rows as i64);
		line_bytes(rom, &self.lines.get(k).shores, deco, deco.map_or(0, |d| (n - d.line) as i32), out);
	}
}
