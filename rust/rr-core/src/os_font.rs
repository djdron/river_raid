//! The Atari OS character set (port/src/os_font.h, .cpp). The game copies most of its letters
//! and digits from the OS ROM's font at power-on. The built-in one is AltirraOS's (its licence
//! in port/src/os_font.cpp, whose bytes build.rs takes); Atari's own can be loaded from a file.

pub const OS_FONT_BYTES: usize = 1024;

static ALTIRRA_FONT: &[u8; OS_FONT_BYTES] = include_bytes!(concat!(env!("OUT_DIR"), "/os_font.bin"));

/// Built-in font: AltirraOS.
pub fn builtin_os_font() -> [u8; OS_FONT_BYTES] {
	*ALTIRRA_FONT
}

/// The font from an OS ROM image (10 KB OS-B at $D800, 16 KB XL/XE at $C000) or a 1 KB font
/// file; None for other sizes.
pub fn load_os_font(path: &str) -> Option<[u8; OS_FONT_BYTES]> {
	let data = std::fs::read(path).ok()?;
	let at = match data.len() {
		0x400 => 0,
		0x2800 => 0xE000 - 0xD800,
		0x4000 => 0xE000 - 0xC000,
		_ => return None,
	};
	let mut f = [0u8; OS_FONT_BYTES];
	f.copy_from_slice(&data[at..at + OS_FONT_BYTES]);
	Some(f)
}
