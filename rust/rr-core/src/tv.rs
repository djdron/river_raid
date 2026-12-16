//! The two kinds of Atari: NTSC and PAL (port/src/tv.h).

#[derive(Clone, Copy, Debug)]
pub struct TvSystem {
	pub pal: bool,
	/// Scanlines per frame.
	pub lines_per_frame: i32,
	/// Machine cycles per second.
	pub clock: f64,
}

pub const CYCLES_PER_LINE: i32 = 114;

impl TvSystem {
	pub fn cycles_per_frame(&self) -> i64 {
		CYCLES_PER_LINE as i64 * self.lines_per_frame as i64
	}
	pub fn frame_rate(&self) -> f64 {
		self.clock / self.cycles_per_frame() as f64
	}
	/// Width of a pixel column / height of a line as the TV shows them.
	pub fn pixel_aspect(&self) -> f64 {
		if self.pal {
			1.03
		} else {
			0.86
		}
	}
}

pub const NTSC: TvSystem = TvSystem { pal: false, lines_per_frame: 262, clock: 1_789_772.5 };
pub const PAL: TvSystem = TvSystem { pal: true, lines_per_frame: 312, clock: 1_773_447.0 };

pub fn tv_system(pal: bool) -> TvSystem {
	if pal {
		PAL
	} else {
		NTSC
	}
}
