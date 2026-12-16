// The OS font (AltirraOS, its licence in port/src/os_font.cpp) is taken from the C++ port's
// source at build time, so there is one copy of it: the bytes of kAltirraFont go to
// $OUT_DIR/os_font.bin (include_bytes! in os_font.rs).
use std::{env, fs, path::Path};

fn main() {
	let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../port/src/os_font.cpp");
	println!("cargo:rerun-if-changed={}", src.display());
	let text = fs::read_to_string(&src).expect("port/src/os_font.cpp");
	let start = text.find("kAltirraFont[kOsFontBytes] = {").expect("kAltirraFont");
	let end = start + text[start..].find("};").expect("end of kAltirraFont");
	let mut bytes = Vec::new();
	for line in text[start..end].lines().skip(1) {
		let code = line.split("//").next().unwrap_or("");
		for item in code.split(',') {
			let item = item.trim();
			if let Some(hex) = item.strip_prefix("0x") {
				bytes.push(u8::from_str_radix(hex, 16).expect("a hex byte"));
			}
		}
	}
	assert_eq!(bytes.len(), 1024, "the font is 128 characters of 8 rows");
	fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("os_font.bin"), bytes).unwrap();
}
