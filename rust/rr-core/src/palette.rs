//! Colours of the Atari: RGB for the 256 colour codes (hue << 4 | luminance), as an NTSC or a
//! PAL machine shows them, in two models: Altirra's (the default) and atari800's
//! (port/src/palette.h, .cpp; the sources of the numbers are named there). The numbers are
//! written as there, digit for digit.
#![allow(clippy::excessive_precision)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaletteModel {
	Altirra,
	Atari800,
}

pub fn palette_name(model: PaletteModel) -> &'static str {
	match model {
		PaletteModel::Altirra => "Altirra",
		PaletteModel::Atari800 => "atari800",
	}
}

/// sRGB colour of an Atari colour code.
pub fn atari_rgb(colour: u8, pal: bool, model: PaletteModel) -> [u8; 3] {
	match model {
		PaletteModel::Altirra => altirra_rgb(colour, pal),
		PaletteModel::Atari800 => atari800_rgb(colour, pal),
	}
}

// ---- Altirra (computed in f32, as there)

const ALTIRRA_LUMA: [f32; 16] = [
	0.0, 0.0658340, 0.1435022, 0.2093362, 0.2750246, 0.3408586, 0.4185267, 0.4843608, 0.5156392, 0.5814733, 0.6591414, 0.7249754,
	0.7906638, 0.8564978, 0.9341660, 1.0,
];
const TWO_PI: f32 = std::f32::consts::TAU;

struct AltirraSettings {
	hue_start: f32,
	hue_range: f32,
	brightness: f32,
	contrast: f32,
	saturation: f32,
	pal_quirks: bool,
	srgb_matching: bool,
}
const ALTIRRA_NTSC: AltirraSettings = AltirraSettings {
	hue_start: -57.0,
	hue_range: 27.1 * 15.0,
	brightness: -0.04,
	contrast: 1.04,
	saturation: 0.20,
	pal_quirks: false,
	srgb_matching: true,
};
const ALTIRRA_PAL: AltirraSettings = AltirraSettings {
	hue_start: -12.0,
	hue_range: 18.3 * 15.0,
	brightness: 0.0,
	contrast: 1.0,
	saturation: 0.29,
	pal_quirks: true,
	srgb_matching: false,
};

/// (even phase, even inversion, odd phase, odd inversion) of each PAL hue
const PAL_PHASES: [[f32; 4]; 15] = [
	[0.0, 1.0, 0.0, 1.0],
	[1.0, 1.0, 1.0, 1.0],
	[-6.0, -1.0, 2.0, 1.0],
	[-5.0, -1.0, -5.0, -1.0],
	[-4.0, -1.0, -4.0, -1.0],
	[-3.0, -1.0, -3.0, -1.0],
	[-1.0, -1.0, -1.0, -1.0],
	[0.0, -1.0, 0.0, -1.0],
	[1.0, -1.0, 1.0, -1.0],
	[-6.0, 1.0, 2.0, -1.0],
	[-4.0, 1.0, -4.0, 1.0],
	[-3.0, 1.0, -3.0, 1.0],
	[-2.0, 1.0, -2.0, 1.0],
	[-1.0, 1.0, -1.0, 1.0],
	[0.0, 1.0, 0.0, 1.0],
];

const NTSC_TO_XYZ: [[f32; 3]; 3] =
	[[0.6068909, 0.1735011, 0.2003480], [0.2989164, 0.5865990, 0.1144845], [0.0000000, 0.0660957, 1.1162243]];
const XYZ_TO_SRGB: [[f32; 3]; 3] =
	[[3.2404542, -1.5371385, -0.4985314], [-0.9692660, 1.8760108, 0.0415560], [0.0556434, -0.2040259, 1.0572252]];

fn to_byte(c: f32) -> u8 {
	(c * 255.0).round_ties_even().clamp(0.0, 255.0) as u8
}

fn altirra_rgb(colour: u8, pal: bool) -> [u8; 3] {
	let set = if pal { &ALTIRRA_PAL } else { &ALTIRRA_NTSC };
	let hue = (colour >> 4) as usize;
	let lum = (colour & 0x0F) as usize;
	let start = set.hue_start * (TWO_PI / 360.0);
	let step = set.hue_range * (TWO_PI / (360.0 * 15.0));
	let (mut i, mut q) = (0.0f32, 0.0f32);
	if hue != 0 && set.pal_quirks {
		let p = PAL_PHASES[hue - 1];
		let a2 = start + step * p[0];
		let a3 = start + step * p[2];
		i = (a2.cos() * p[1] + a3.cos() * p[3]) * (0.5 * set.saturation);
		q = (a2.sin() * p[1] + a3.sin() * p[3]) * (0.5 * set.saturation);
	} else if hue != 0 {
		let mut angle = start;
		for _ in 1..hue {
			angle += step;
		}
		i = set.saturation * (angle as f64).cos() as f32;
		q = set.saturation * (angle as f64).sin() as f32;
	}
	let y = set.contrast * ALTIRRA_LUMA[lum] + set.brightness;
	let mut c = [y + 0.956 * i + 0.621 * q, y - 0.272 * i - 0.647 * q, y - 1.107 * i + 1.704 * q];
	if set.srgb_matching {
		let lin = c.map(|v| v.max(0.0).powf(2.2));
		let xyz: [f32; 3] = std::array::from_fn(|r| NTSC_TO_XYZ[r][0] * lin[0] + NTSC_TO_XYZ[r][1] * lin[1] + NTSC_TO_XYZ[r][2] * lin[2]);
		for r in 0..3 {
			let v = XYZ_TO_SRGB[r][0] * xyz[0] + XYZ_TO_SRGB[r][1] * xyz[1] + XYZ_TO_SRGB[r][2] * xyz[2];
			c[r] = if v < 0.0031308 { v * 12.92 } else { 1.055 * v.max(0.0).powf(1.0 / 2.4) - 0.055 };
		}
	}
	c.map(|v| to_byte(v.max(0.0)))
}

// ---- atari800

const LUMA: [f64; 16] =
	[0.6941, 0.7091, 0.7241, 0.7401, 0.7560, 0.7741, 0.7931, 0.8121, 0.8260, 0.8470, 0.8700, 0.8930, 0.9160, 0.9420, 0.9690, 1.0000];
const PI: f64 = std::f64::consts::PI;
const CHROMA: f64 = 0.175;
const CRT_GAMMA: f64 = 2.35;

fn to_srgb(c: f64) -> u8 {
	let linear = if c >= 0.0 { c.powf(CRT_GAMMA) } else { c / 12.92 };
	let s = if linear <= 0.0031308 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 };
	((s * 255.0) as i32).clamp(0, 255) as u8
}

fn ntsc_colour(hue: usize) -> (f64, f64) {
	let angle = (303.0 + (hue as f64 - 1.0) * 26.8) * PI / 180.0;
	(angle.cos() * CHROMA, angle.sin() * CHROMA)
}

fn pal_colour(hue: usize) -> (f64, f64) {
	const EVEN: [(i32, i32); 15] =
		[(1, 5), (1, 6), (1, 7), (0, 0), (0, 1), (0, 2), (0, 4), (0, 5), (0, 6), (0, 7), (1, 1), (1, 2), (1, 3), (1, 4), (1, 5)];
	const ODD: [(i32, i32); 15] =
		[(1, 1), (1, 0), (0, 7), (0, 6), (0, 5), (0, 4), (0, 2), (0, 1), (0, 0), (1, 7), (1, 5), (1, 4), (1, 3), (1, 2), (1, 1)];
	let (base, extra, step) = (0.421894970414201, 0.446563064859117, 23.2 / 360.0);
	let delay = |d: (i32, i32)| base + extra * d.0 as f64 + step * d.1 as f64;
	let even_burst = delay(EVEN[0]);
	let odd_burst = delay(ODD[0]);
	let subcarrier = (even_burst + odd_burst) / 2.0;
	let mut burst_diff = even_burst - odd_burst;
	burst_diff -= burst_diff.floor();
	let amplitude = 2f64.sqrt() / (2.0 * (burst_diff * 2.0 * PI).cos() + 2.0).sqrt();
	let even_angle = (0.5 - (delay(EVEN[hue - 1]) - subcarrier)) * 2.0 * PI;
	let odd_angle = (0.5 + (delay(ODD[hue - 1]) - subcarrier)) * 2.0 * PI;
	let sat = CHROMA * amplitude;
	((even_angle.cos() + odd_angle.cos()) * sat / 2.0, (even_angle.sin() + odd_angle.sin()) * sat / 2.0)
}

fn atari800_rgb(colour: u8, pal: bool) -> [u8; 3] {
	let hue = (colour >> 4) as usize;
	let lum = (colour & 0x0F) as usize;
	// (the luminance in the video levels 16-235, atari800's standard preset's black and white)
	const BLACK: f64 = 16.0 / 255.0;
	const WHITE: f64 = 235.0 / 255.0;
	let y = BLACK + (LUMA[lum] - LUMA[0]) / (LUMA[15] - LUMA[0]) * (WHITE - BLACK);
	let (mut r, mut g, mut b) = (y, y, y);
	if hue != 0 && pal {
		let (u, v) = pal_colour(hue);
		r = y + 1.13983 * v;
		g = y - 0.39465 * u - 0.58060 * v;
		b = y + 2.03211 * u;
	} else if hue != 0 {
		let (i, q) = ntsc_colour(hue);
		r = y + 0.9563 * i + 0.6210 * q;
		g = y - 0.2721 * i - 0.6474 * q;
		b = y - 1.1070 * i + 1.7046 * q;
	}
	[to_srgb(r), to_srgb(g), to_srgb(b)]
}
