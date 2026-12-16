//! The status panel's 60 characters below the river ($1000-$103B), as the game writes them
//! (port/src/panel.h).

use crate::fixed::Bcd;
use crate::status_bar::{DIGITS_BRIDGES, PANEL_BRIDGES, PANEL_BYTES};

pub const SCORE: usize = 0x02;
pub const PLAYER1_MARK: usize = 0x0B;
pub const PLAYER2_MARK: usize = 0x12;
pub const HIGH_SCORE: usize = 0x0C;
pub const GAME_NUMBER: usize = 0x2A;
pub const LIVES: usize = 0x33;
pub const OTHER_BRIDGES: usize = 0x37;
pub const BRIDGES: usize = PANEL_BRIDGES;
pub const LIFE_SYMBOL: u8 = 0x9C;
pub const DIGITS_SCORE: u8 = 0x10;
pub const DIGITS_OTHER: u8 = 0x50;
pub const DIGITS_HIGH_SCORE: u8 = 0xD0;
pub const DIGITS_BRIDGE: u8 = DIGITS_BRIDGES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Panel {
	pub chars: [u8; PANEL_BYTES],
}

impl Default for Panel {
	fn default() -> Self {
		Panel { chars: [0; PANEL_BYTES] }
	}
}

impl Panel {
	/// B086-B0C6: BCD digits from `at`, leading zeros blank.
	pub fn print<const N: usize>(&mut self, bcd: &Bcd<N>, mut at: usize, digit_zero: u8) {
		let mut leading = true;
		for k in 0..2 * N {
			let digit = bcd.digit(k);
			if leading && digit == 0 {
				self.chars[at] = 0;
			} else {
				leading = false;
				self.chars[at] = digit + digit_zero;
			}
			at += 1;
		}
	}
	/// sub $AF5B: `shown` plane symbols
	pub fn show_lives(&mut self, shown: i32) {
		for i in 0..9 {
			self.chars[LIVES + i] = if (i as i32) < shown { LIFE_SYMBOL } else { 0 };
		}
	}
	/// sub $AF80: the one- or two-player markers
	pub fn mark_players(&mut self, two_players: bool) {
		self.chars[PLAYER1_MARK] = if two_players { 0x4F } else { 0xDB };
		self.chars[PLAYER2_MARK] = if two_players { 0x50 } else { 0xD0 };
	}
	/// A699: the game number, digit 1-8
	pub fn show_game_number(&mut self, game_number: u8) {
		self.chars[GAME_NUMBER] = 0;
		self.chars[GAME_NUMBER + 1] = game_number.wrapping_add(0xD1);
	}
}
