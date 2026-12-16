//! The river and the game's objects on it, run together a line at a time (port/src/world.h,
//! .cpp): the river makes its line (keeping its bank clear of the object being drawn in), then
//! the objects move down with it and a new one is placed every 16 lines.

use crate::objects::Objects;
use crate::river_gen::{Line, RiverGen, RiverState, Start};
use crate::rom::Rom;

#[derive(Clone)]
pub struct World {
	pub gen: RiverGen,
	pub objects: Objects,
}

/// Both together, for keeping (saved states, the river before each line) and going back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldState {
	pub river: RiverState,
	pub objects: Objects,
}

impl World {
	pub fn new(rom: &Rom) -> Self {
		World { gen: RiverGen::new(rom), objects: Objects::default() }
	}

	pub fn state(&self) -> WorldState {
		WorldState { river: self.gen.s, objects: self.objects }
	}
	pub fn set_state(&mut self, s: &WorldState) {
		self.gen.s = s.river;
		self.objects = s.objects;
	}

	/// Game start ($B0F1, $AF9B, $A3C8; game_number 1..8).
	pub fn start_game(&mut self, rom: &Rom, game_number: i32, pal: bool) {
		self.objects = Objects::default();
		self.gen.start_game(rom, game_number, pal);
		self.objects.restore_checkpoint(&self.gen.s, rom);
	}
	/// Respawn at the last checkpoint ($A3C8).
	pub fn restore_checkpoint(&mut self, rom: &Rom) {
		self.gen.restore_checkpoint(rom);
		self.objects.restore_checkpoint(&self.gen.s, rom);
	}
	/// One line: the river's, then the objects'.
	pub fn next_line(&mut self, rom: &Rom, line: &mut Line) {
		let obstacle = self.objects.obstacle();
		self.gen.next_line(rom, line, &obstacle);
		self.objects.after_line(&mut self.gen.s, rom);
	}

	/// Another river and/or another starting bridge, worked out by running it (World::setRiver).
	pub fn set_river(&mut self, rom: &Rom, seed: u32, bridge: i32) {
		self.gen.starts_from_rom(rom);
		let mut starts: [Start; 4] = std::array::from_fn(|n| *self.gen.start(n));
		let seed = seed & 0xFF_FFFF;
		if seed == 0 && bridge <= 1 {
			if bridge == 1 {
				for n in 1..4 {
					self.gen.set_start(n, starts[0]);
				}
			}
			return;
		}
		let bridge = bridge.min(99999);
		let mut run = World::new(rom);
		run.gen.s.depot_level_limit = 0x2E;
		run.gen.s.checkpoint = starts[0].checkpoint;
		if seed != 0 {
			for (i, c) in run.gen.s.checkpoint.iter_mut().take(3).enumerate() {
				*c = (seed >> (8 * i)) as u8;
			}
		}
		run.gen.s.level = starts[0].level;
		run.restore_checkpoint(rom);
		let mut at = 1;
		let mut line = Line::default();
		let mut run_to = |target: i32, start: &mut Start| {
			while at < target {
				let level = run.gen.s.level;
				while run.gen.s.level == level {
					run.next_line(rom, &mut line);
				}
				at += 1;
			}
			start.checkpoint = run.gen.s.checkpoint;
			start.level = run.gen.s.level;
			start.bridge = target;
		};
		if bridge > 0 {
			run_to(bridge, &mut starts[0]);
			starts[1] = starts[0];
			starts[2] = starts[0];
			starts[3] = starts[0];
		} else {
			for st in starts.iter_mut() {
				let b = st.bridge;
				run_to(b, st);
			}
		}
		for (n, st) in starts.iter().enumerate() {
			self.gen.set_start(n, *st);
		}
	}
}
