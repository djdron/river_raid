//! Small number types of the game, kept as the original keeps them: bytes that wrap round, a
//! fraction byte whose carry moves a whole byte on, BCD counters added as the 6502 adds in
//! decimal mode (port/src/fixed.h).

/// The low byte of a sum or difference: a byte going round past $FF or $00, as INC, DEC, ADC
/// and SBC leave it. The arithmetic is done in i32 as C++ does it with its promoted bytes.
#[inline]
pub fn lo(v: i32) -> u8 {
	(v & 0xFF) as u8
}

/// A byte with a fraction byte below it: x + frac / 256.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fixed8 {
	pub whole: u8,
	pub frac: u8,
}

impl Fixed8 {
	/// Fraction only; true if it carried.
	pub fn add_frac(&mut self, f: u8) -> bool {
		let s = self.frac as u32 + f as u32;
		self.frac = s as u8;
		s > 0xFF
	}
	/// Fraction only; true if it borrowed.
	pub fn sub_frac(&mut self, f: u8) -> bool {
		let borrow = self.frac < f;
		self.frac = lo(self.frac as i32 - f as i32);
		borrow
	}
	pub fn add(&mut self, w: u8, f: u8) {
		let c = self.add_frac(f);
		self.whole = lo(self.whole as i32 + w as i32 + c as i32);
	}
	pub fn sub(&mut self, w: u8, f: u8) {
		let b = self.sub_frac(f);
		self.whole = lo(self.whole as i32 - w as i32 - b as i32);
	}
}

/// One byte of BCD addition with carry in and out (ADC in decimal mode, for valid BCD).
pub fn add_bcd(a: u8, b: u8, carry: &mut i32) -> u8 {
	let mut low = (a & 0x0F) as i32 + (b & 0x0F) as i32 + *carry;
	let mut high = (a >> 4) as i32 + (b >> 4) as i32;
	if low > 9 {
		low -= 10;
		high += 1;
	}
	*carry = 0;
	if high > 9 {
		high -= 10;
		*carry = 1;
	}
	((high << 4) | low) as u8
}

/// N BCD bytes, the highest first (score, bridges, high scores).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bcd<const N: usize> {
	pub d: [u8; N],
}

impl<const N: usize> Default for Bcd<N> {
	fn default() -> Self {
		Bcd { d: [0; N] }
	}
}

impl<const N: usize> Bcd<N> {
	pub fn new(d: [u8; N]) -> Self {
		Bcd { d }
	}
	/// Adds a value of up to two digits to the lowest byte and carries up; true if it went past
	/// all nines.
	pub fn add(&mut self, low: u8, carry_in: i32) -> bool {
		let mut carry = carry_in;
		self.d[N - 1] = add_bcd(self.d[N - 1], low, &mut carry);
		for i in (0..N - 1).rev() {
			self.d[i] = add_bcd(self.d[i], 0, &mut carry);
		}
		carry != 0
	}
	/// The original compares byte by byte from the highest.
	pub fn less(&self, o: &Self) -> bool {
		for i in 0..N {
			if self.d[i] != o.d[i] {
				return self.d[i] < o.d[i];
			}
		}
		false
	}
	/// Digit k, 0 the highest.
	pub fn digit(&self, k: usize) -> u8 {
		if k & 1 != 0 {
			self.d[k >> 1] & 0x0F
		} else {
			self.d[k >> 1] >> 4
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn bcd_adds_as_decimal_mode() {
		let mut s = Bcd::new([0x00, 0x99, 0x95]);
		assert!(!s.add(0x07, 0));
		assert_eq!(s.d, [0x01, 0x00, 0x02]);
		let mut full = Bcd::new([0x99, 0x99]);
		assert!(full.add(0x01, 0));
		assert_eq!(full.d, [0x00, 0x00]);
		assert!(Bcd::new([0x01, 0x00]).less(&Bcd::new([0x01, 0x01])));
		assert_eq!(Bcd::new([0x12, 0x34]).digit(2), 3);
	}

	#[test]
	fn fixed8_carries_into_the_whole_byte() {
		let mut f = Fixed8 { whole: 0xFF, frac: 0x80 };
		f.add(0, 0x80);
		assert_eq!(f, Fixed8 { whole: 0x00, frac: 0x00 });
		f.sub(0, 1);
		assert_eq!(f, Fixed8 { whole: 0xFF, frac: 0xFF });
	}
}
