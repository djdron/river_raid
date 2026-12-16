//! The players' counters: the other player's data, and the high scores with their check bytes
//! (port/src/players.h).

use crate::fixed::Bcd;

/// The other player's copy of a player's data ($6B-$75).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerData {
	pub level: u8,
	pub bridges: Bcd<2>,
	pub score: Bcd<3>,
	pub checkpoint: [u8; 4],
	pub lives: u8,
}

/// The high score of each pair of games ($80-$8F) and 16 check bytes ($90-$9F).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HighScores {
	pub table: [u8; 16],
	pub check: [u8; 16],
}

impl HighScores {
	pub fn of(&self, game_number: u8) -> Bcd<3> {
		let at = (game_number & 0x0E) as usize * 2;
		Bcd::new([self.table[at], self.table[at + 1], self.table[at + 2]])
	}
	/// sub $B261, then the check bytes (sub $B298)
	pub fn update(&mut self, score: &Bcd<3>, game_number: u8) {
		if score.less(&self.of(game_number)) {
			return;
		}
		let at = (game_number & 0x0E) as usize * 2;
		self.table[at..at + 3].copy_from_slice(&score.d);
		for c in (0..16).rev() {
			let mut sum: i32 = 0;
			let mut carry: i32 = 0;
			for i in (0..15).rev() {
				let r = sum + self.table[i] as i32 + carry;
				carry = (r > 0xFF) as i32;
				sum = (r & 0xFF) ^ c;
			}
			self.check[c as usize] = sum as u8;
		}
	}
}
