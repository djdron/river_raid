//! The match: which game is played, whose turn it is, both players' score, bridges and lives,
//! the high scores; Scoreboard shows them in the status panel (port/src/match.h, .cpp).

use crate::fixed::Bcd;
use crate::panel::{self, Panel};
use crate::players::{HighScores, PlayerData};
use crate::river_gen::{RiverGen, RiverState};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Match {
	pub game_number: u8, // $09
	pub player: u8,      // $77
	pub bridges: Bcd<2>, // $61-$62
	pub score: Bcd<3>,   // $63-$65
	pub lives: u8,       // $6A
	pub other: PlayerData,
	pub respawned: u8, // $79
	pub high_scores: HighScores,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Points {
	Added,
	BonusLife,
	GameEnds,
}

impl Match {
	pub fn two_players(&self) -> bool {
		self.game_number & 1 != 0
	}

	/// sub $AF80
	pub fn set_up(&mut self, gen: &mut RiverGen, panel: &mut Panel, attract: bool) {
		{
			let board = Scoreboard { m: self, panel, attract };
			if self.two_players() {
				board.player2_score();
			} else {
				board.high_score();
			}
		}
		panel.mark_players(self.two_players());
		let start = *gen.start((self.game_number >> 1) as usize);
		gen.s.checkpoint = start.checkpoint;
		self.other.checkpoint = start.checkpoint;
		gen.s.level = start.level;
		self.other.level = start.level;
		let b = start.bridge % 10000;
		self.bridges = Bcd::new([(((b / 1000) << 4) | (b / 100 % 10)) as u8, (((b / 10 % 10) << 4) | (b % 10)) as u8]);
		self.other.bridges = self.bridges;
	}

	/// A69B-A6BA
	pub fn select_next(&mut self, panel: &mut Panel) {
		self.game_number = (self.game_number + 1) & 7;
		panel.show_game_number(self.game_number);
		self.lives = 0;
		self.other.lives = 0;
		self.player = 0;
		self.score = Bcd::default();
		self.other.score = Bcd::default();
	}

	/// sub $B247
	pub fn swap_players(&mut self, river: &mut RiverState) {
		if !self.two_players() {
			return;
		}
		self.player ^= 1;
		let current =
			PlayerData { level: river.level, bridges: self.bridges, score: self.score, checkpoint: river.checkpoint, lives: self.lives };
		river.level = self.other.level;
		self.bridges = self.other.bridges;
		self.score = self.other.score;
		river.checkpoint = self.other.checkpoint;
		self.lives = self.other.lives;
		self.other = current;
	}

	/// sub $B261
	pub fn update_high_score(&mut self, other_player: bool) {
		let s = if other_player { self.other.score } else { self.score };
		self.high_scores.update(&s, self.game_number);
	}

	/// A547
	pub fn add_points(&mut self, points: u8) -> Points {
		let ten_thousands = self.score.d[1] & 0xF0;
		if self.score.add(points, 0) {
			self.score = Bcd::new([0x99, 0x99, 0x99]);
			self.lives = 0;
			return Points::GameEnds;
		}
		if (self.score.d[1] & 0xF0) != ten_thousands && self.lives != 9 {
			self.lives += 1;
			return Points::BonusLife;
		}
		Points::Added
	}
}

/// The match's numbers and lives in the status panel; none in the attract mode.
pub struct Scoreboard<'a> {
	pub m: &'a Match,
	pub panel: &'a mut Panel,
	pub attract: bool,
}

impl Scoreboard<'_> {
	fn show<const N: usize>(&mut self, bcd: Bcd<N>, at: usize, digit_zero: u8) {
		if !self.attract {
			self.panel.print(&bcd, at, digit_zero);
		}
	}
	/// sub $AF5B
	pub fn lives(&mut self, bonus_sound: u8) {
		let mut shown = self.m.lives as i32;
		if shown != 0 && bonus_sound & 0x08 != 0 {
			shown -= 1;
		}
		self.panel.show_lives(shown);
	}
	pub fn bridges(mut self) -> Self {
		self.show(self.m.bridges, panel::BRIDGES, panel::DIGITS_BRIDGE);
		self
	}
	pub fn score(mut self) -> Self {
		self.show(self.m.score, panel::SCORE, panel::DIGITS_SCORE);
		self
	}
	pub fn player2_score(mut self) -> Self {
		self.show(self.m.score, panel::HIGH_SCORE, panel::DIGITS_OTHER);
		self
	}
	pub fn high_score(mut self) -> Self {
		self.show(self.m.high_scores.of(self.m.game_number), panel::HIGH_SCORE, panel::DIGITS_HIGH_SCORE);
		self
	}
	pub fn other_bridges(mut self) -> Self {
		self.show(self.m.other.bridges, panel::OTHER_BRIDGES, panel::DIGITS_OTHER);
		self
	}
}
