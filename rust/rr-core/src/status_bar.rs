//! The part of the screen below the river: the status panel and the scrolling line
//! (port/src/status_bar.h, .cpp; the layout of rows is described there).

use crate::fixed::lo;
use crate::os_font::OS_FONT_BYTES;
use crate::rom::Rom;

pub const SCREEN_WIDTH: usize = 384;
pub const SCREEN_HEIGHT: usize = 240;
pub const RIVER_TOP: usize = 20;
pub const RIVER_ROWS: usize = 160;
pub const PICTURE_LEFT: usize = 4;
pub const PICTURE_WIDTH: usize = 376;
pub const PICTURE_TOP: usize = 19;
pub fn picture_height(pal: bool) -> usize {
	if pal {
		213
	} else {
		200
	}
}

pub type Screen = [[u8; SCREEN_WIDTH]; SCREEN_HEIGHT];

#[derive(Clone)]
pub struct Charsets {
	pub scroller: [u8; 512], // $0600
	pub panel: [u8; 512],    // $0800
}

/// RAM $0600-$09FF as A0FB-A143 leaves it.
pub fn build_charsets(rom: &Rom, os_font: &[u8; OS_FONT_BYTES]) -> Charsets {
	let mut ram = [0u8; 0x400];
	// the copy loop starts at byte 8, so character 0 of each OS page stays blank
	ram[0x208..0x300].copy_from_slice(&os_font[0x008..0x100]); // $0800 <- $E000: characters 0-31
	ram[0x308..0x400].copy_from_slice(&os_font[0x108..0x200]); // $0900 <- $E100: characters 32-63
	ram[0x008..0x100].copy_from_slice(&os_font[0x108..0x200]); // $0600 <- $E100
	ram[0x108..0x200].copy_from_slice(&os_font[0x308..0x400]); // $0700 <- $E300: lower case
	for x in 0..0x40 {
		ram[0x0C0 + x] = rom.logo_lettering(x as i32);
	}
	for x in 0..0x70 {
		ram[0x218 + x] = rom.panel_symbols(x as i32);
	}
	for x in 0..0x18 {
		ram[0x2D0 + x] = rom.player_labels(x as i32);
	}
	for x in 0..0x30 {
		ram[0x1D0 + x] = rom.year_digits(x as i32);
	}
	let mut cs = Charsets { scroller: [0; 512], panel: [0; 512] };
	cs.scroller.copy_from_slice(&ram[..512]);
	cs.panel.copy_from_slice(&ram[0x200..0x400]);
	cs
}

/// Panel memory $1000-$103B: 3 rows of 20 characters.
pub const PANEL_BYTES: usize = 60;
pub const PANEL_BRIDGES: usize = 0x23;
pub const DIGITS_BRIDGES: u8 = 0x90;

/// Panel as set up at power-on for a one-player game.
pub fn initial_panel(rom: &Rom, panel: &mut [u8; PANEL_BYTES]) {
	for (i, c) in panel.iter_mut().enumerate() {
		*c = rom.panel_text(i as i32);
	}
	panel[0x0B] = 0xDB;
	panel[0x12] = 0xD0;
}

/// The bridge counter in the panel (bridge 1..99999).
pub fn show_panel_bridge(panel: &mut [u8; PANEL_BYTES], bridge: i32) {
	let count = if bridge >= 10000 { 5 } else { 4 };
	let mut divisor = if count == 5 { 10000 } else { 1000 };
	let mut leading = true;
	for i in 0..count {
		let digit = bridge / divisor % 10;
		leading = leading && digit == 0;
		panel[PANEL_BRIDGES + i] = if leading { 0 } else { DIGITS_BRIDGES + digit as u8 };
		divisor /= 10;
	}
}

/// State of the scrolling line, updated once per frame in the vertical blank (B44B-B47F).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scroller {
	pub text_lo: u8,     // $3FB3
	pub fine_scroll: u8, // $26
	pub logo_x: u8,      // $27
}

impl Default for Scroller {
	fn default() -> Self {
		Scroller { text_lo: 0x4B, fine_scroll: 0, logo_x: 0 }
	}
}

impl Scroller {
	pub fn step(&mut self, attract: bool) {
		if !attract {
			self.logo_x = 0x44;
			self.text_lo = 0xE7;
			self.fine_scroll = 0;
			return;
		}
		let mut logo = lo(self.logo_x as i32 - 1);
		if self.fine_scroll == 0 {
			self.text_lo = lo(self.text_lo as i32 + 1);
			if self.text_lo >= 0xD7 {
				self.text_lo = 0x4B;
			}
			if self.text_lo < 0x7E || self.text_lo >= 0x9B {
				logo = 0;
			} else if self.text_lo == 0x7E {
				logo = 0xEC;
			}
			self.fine_scroll = 7;
		} else {
			self.fine_scroll -= 1;
		}
		self.logo_x = logo;
	}
}

fn column_of(hpos: i32) -> i32 {
	2 * (hpos - 32)
}
/// Where the parts of rows 180..239 are, for draw_status_bar() and the GPU's sprites
/// (river-raid's sprite_render.rs): the panel background spans columns BACK_FIRST..=BACK_LAST,
/// characters and sprites VIS_FIRST..=VIS_LAST.
pub const BACK_FIRST: usize = 24;
pub const BACK_LAST: usize = 359;
pub const VIS_FIRST: i32 = 4;
pub const VIS_LAST: i32 = 379;

fn plot(screen: &mut Screen, y: usize, x: i32, w: i32, c: u8) {
	for i in x..x + w {
		if (VIS_FIRST..=VIS_LAST).contains(&i) {
			screen[y][i as usize] = c;
		}
	}
}

fn draw_mode6(screen: &mut Screen, top: usize, text: &[u8], charset: &[u8; 512], colours: &[u8; 4], left: i32) {
	for (c, &code) in text.iter().enumerate() {
		let glyph = &charset[(code & 0x3F) as usize * 8..];
		for (row, &bits) in glyph.iter().take(8).enumerate() {
			for bit in 0..8 {
				if bits & (0x80 >> bit) != 0 {
					plot(screen, top + row, left + c as i32 * 16 + bit * 2, 2, colours[(code >> 6) as usize]);
				}
			}
		}
	}
}

/// Rows of the panel and the scrolling line, as the end of the display list ($B77A, NTSC or
/// PAL variant) places them; the needle's and the logo's sprite rows move with them.
pub struct StatusLayout {
	/// grey from PANEL_TOP to here
	pub panel_bottom: usize,
	/// mode 6 rows
	pub rows: [usize; 3],
	/// first of the needle's 10 rows
	pub needle_top: usize,
	/// the scrolling line, and the logo's 7 rows
	pub scroller_top: usize,
}
pub const PANEL_TOP: usize = 181;
const NTSC_LAYOUT: StatusLayout = StatusLayout { panel_bottom: 209, rows: [182, 191, 199], needle_top: 0xCC - 8, scroller_top: 211 };
const PAL_LAYOUT: StatusLayout = StatusLayout { panel_bottom: 219, rows: [186, 198, 206], needle_top: 0xCC + 7 - 8, scroller_top: 223 };
pub fn status_layout(pal: bool) -> &'static StatusLayout {
	if pal {
		&PAL_LAYOUT
	} else {
		&NTSC_LAYOUT
	}
}
/// normal-width playfield (DMACTL $3E): the panel's left column
pub const NORMAL_LEFT: i32 = 32;
/// by bits 7-6 of a code
pub const PANEL_COLOURS: [u8; 4] = [0x1E, 0x8E, 0x1E, 0x00];
/// The panel's colours this frame (DLI B67F-B6AA), from PANEL_COLOURS: PF2 $8E for player 2 once a
/// plane of the game has been lost (the panel marks the player); and while the plane waits or the
/// river refills ($76 $01-$7F, not in the attract mode), the player's colour (PF0, or PF1 for the
/// marked player 2) is the panel's grey $06 in the frames whose bits 5-4 of $18 are 0: it blinks.
pub fn panel_colours(plane_state: u8, attract_flags: u8, frame_count: u8, respawned: u8, player: u8) -> [u8; 4] {
	let mut colours = PANEL_COLOURS;
	// B68E-B696: Y and X
	let marked = usize::from(respawned != 0 && player != 0);
	if marked != 0 {
		colours[2] = 0x8E;
	}
	// B69A-B6AA
	if plane_state != 0 && (plane_state | attract_flags) & 0x80 == 0 && frame_count & 0x30 == 0 {
		colours[marked] = 0x06;
	}
	colours
}
pub const SCROLLER_COLOUR: u8 = 0x0C;
/// the scrolling line's characters (wide playfield)
pub const SCROLLER_CHARS: usize = 25;
/// The fuel needle's horizontal position (colour clock): $5B / 8 + $5C (B527).
pub fn needle_position(fuel: u8) -> i32 {
	fuel as i32 / 8 + 0x5C
}

/// Draws rows 180..239: the panel, the fuel needle, the logo and the scrolling line; colours: the
/// panel's (panel_colours()).
#[allow(clippy::too_many_arguments)]
pub fn draw_status_bar(
	rom: &Rom,
	cs: &Charsets,
	panel: &[u8; PANEL_BYTES],
	fuel: u8,
	scroller: &Scroller,
	logo_x: u8,
	screen: &mut Screen,
	pal: bool,
	colours: &[u8; 4],
) {
	let layout = status_layout(pal);
	for row in screen.iter_mut().skip(RIVER_TOP + RIVER_ROWS) {
		row.fill(0);
	}
	for row in screen.iter_mut().take(layout.panel_bottom + 1).skip(PANEL_TOP) {
		row[BACK_FIRST..=BACK_LAST].fill(0x06);
	}
	let needle_x = column_of(needle_position(fuel));
	for y in layout.needle_top..layout.needle_top + 10 {
		plot(screen, y, needle_x, 4, 0x1E);
	}
	for r in 0..3 {
		draw_mode6(screen, layout.rows[r], &panel[r * 20..r * 20 + 20], &cs.panel, colours, NORMAL_LEFT);
	}
	for k in 0..7 {
		let colour = rom.logo_colour(6 - k);
		let y = layout.scroller_top + k as usize;
		for bit in 0..6 {
			plot(screen, y, column_of(logo_x as i32) + bit * 8, 8, colour);
		}
		let p2 = lo(logo_x as i32 + 0x15 - k);
		plot(screen, y, column_of(p2 as i32), 16, colour);
	}
	let mut text = [0u8; SCROLLER_CHARS];
	for (i, t) in text.iter_mut().enumerate() {
		*t = rom.scroller_text(scroller.text_lo as u32 + i as u32);
	}
	const SCROLLER_COLOURS: [u8; 4] = [SCROLLER_COLOUR; 4];
	draw_mode6(screen, layout.scroller_top, &text, &cs.scroller, &SCROLLER_COLOURS, 2 + 2 * scroller.fine_scroll as i32);
}
