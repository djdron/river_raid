//! Drawing a generated line the way the game shows it (port/src/river_draw.h, .cpp): the bank's
//! colour by section and next to a bridge, and a line as it enters the screen.

use crate::fixed::lo;
use crate::objects::{slotflag, Objects, SLOTS};
use crate::river_gen::{RiverState, BANK_SHADE, LINE_BYTES};
use crate::rom::Rom;

/// One screen row: 384 half colour clocks; columns VISIBLE_FIRST..=VISIBLE_LAST are on screen.
pub const ROW_WIDTH: usize = 384;
pub const VISIBLE_FIRST: usize = 24;
pub const VISIBLE_LAST: usize = 359;

const BACKGROUND: u8 = 0x00;
const BANK_EDGE: u8 = 0x20;
const WATER: u8 = 0x84;
const ENTRY_SCANLINE: i32 = 0x5D;
const SPRITE_LEFT: i32 = 32;

/// Bank colour (COLPF0) of a line when it enters the screen (sub $AFD0).
pub fn bank_colour(s: &RiverState, o: &Objects) -> u8 {
	let mut c = (s.block_flags & BANK_SHADE) ^ 0xD6;
	if (o.entering_slot as usize) < SLOTS {
		let sl = &o.slot[o.entering_slot as usize];
		if sl.flags & slotflag::BRIDGE != 0 && sl.y < 0x5C {
			c ^= BANK_SHADE;
		}
	}
	c
}

/// The bank colour a line keeps on screen, from the state right after generating it.
pub fn line_bank_colour(rom: &Rom, s: &RiverState, o: &Objects) -> u8 {
	for sl in &o.slot[o.first_slot as usize..SLOTS] {
		if sl.flags & slotflag::BRIDGE == 0 {
			continue;
		}
		let height = rom.object_height(sl.ty);
		let row = lo(sl.y as i32 + height as i32 - (ENTRY_SCANLINE + 1));
		if row <= height && row < 0x80 {
			return rom.road_colour(row as i32);
		}
	}
	bank_colour(s, o)
}

/// Draws a generated line (state `s` right after generating it) as Atari colour codes.
pub fn draw_screen_line(rom: &Rom, s: &RiverState, o: &Objects, line: &[u8; LINE_BYTES], out: &mut [u8; ROW_WIDTH]) {
	let mut bank = bank_colour(s, o);
	let mut sprite = None;
	for sl in &o.slot[o.first_slot as usize..SLOTS] {
		let height = rom.object_height(sl.ty);
		let row = lo(sl.y as i32 + height as i32 - ENTRY_SCANLINE);
		if row > height || row >= 0x80 {
			continue;
		}
		if sl.flags & slotflag::BRIDGE != 0 {
			bank = rom.road_colour(row as i32);
		}
		let frame = sl.kind as i32 + if sl.flags & slotflag::FACING_LEFT != 0 { 0x10 } else { 0 };
		let shape = rom.at(rom.shape_address(frame) + row as u16);
		let colour = rom.at(rom.colours_address(sl.ty) + row as u16);
		sprite = Some((shape, colour, sl.x, sl.size));
		break;
	}
	let colours = [BACKGROUND, bank, BANK_EDGE, WATER];
	for p in 0..LINE_BYTES * 4 {
		let v = (line[p >> 2] >> (6 - 2 * (p & 3))) & 3;
		out[2 * p] = colours[v as usize];
		out[2 * p + 1] = colours[v as usize];
	}
	if let Some((shape, colour, x, size)) = sprite {
		let width = match size & 3 {
			3 => 4,
			1 => 2,
			_ => 1,
		};
		for b in 0..8 {
			if shape & (0x80 >> b) == 0 {
				continue;
			}
			let x0 = 2 * (x as i32 + b * width - SPRITE_LEFT);
			for xx in x0.max(0)..(x0 + 2 * width).min(ROW_WIDTH as i32) {
				out[xx as usize] = colour;
			}
		}
	}
	out[..VISIBLE_FIRST].fill(0);
	out[VISIBLE_LAST + 1..].fill(0);
}
