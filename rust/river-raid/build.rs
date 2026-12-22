// SDL3 for the game, as the C++ build finds it (port/CMakeLists.txt): an installed SDL3 if
// there is one, otherwise SDL3 built from its source (the sdl3-src crate, with CMake) and linked
// in statically. The sdl3 crate's own linking is off (sdl3-sys's feature no-link); this script
// says what to link.
//
// An installed SDL3: found by pkg-config (Linux, macOS with Homebrew...), or on Windows as
// SDL3.lib in a folder of SDL3_LIB_DIR or LIB (SDL3.dll then goes next to the program).
// The feature build-from-source always builds it from its source.
//
// On Windows the program's icon is linked in from the C++ game's resource file
// (port/windows/river_raid.rc): Explorer shows it, and SDL takes it for the window.
use std::{env, error::Error, path::Path, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
	// sdl_palette: the SDL linked has palette textures (3.4 or later; sprite_render.rs uses them)
	println!("cargo::rustc-check-cfg=cfg(sdl_palette)");
	for var in ["SDL3_LIB_DIR", "LIB", "PKG_CONFIG_PATH", "CMAKE_TOOLCHAIN_FILE"] {
		println!("cargo::rerun-if-env-changed={var}");
	}
	if env::var("DOCS_RS").is_ok() {
		return Ok(());
	}
	if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
		let rc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../port/windows/river_raid.rc");
		println!("cargo::rerun-if-changed={}", rc.display());
		println!("cargo::rerun-if-changed={}", rc.with_file_name("river_raid.ico").display());
		embed_resource::compile(&rc, embed_resource::NONE).manifest_optional().map_err(|e| e.to_string())?;
	}
	if env::var_os("CARGO_FEATURE_BUILD_FROM_SOURCE").is_some() {
		return from_source();
	}
	match installed() {
		Ok(()) => return Ok(()),
		Err(why) => println!("cargo::warning=SDL3 built from its source (once; it is kept in target/): {why}"),
	}
	from_source()
}

/// An installed SDL3: its link flags given to cargo; why not, if there is none.
fn installed() -> Result<(), String> {
	if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
		let mut dirs: Vec<PathBuf> = env::var_os("SDL3_LIB_DIR").into_iter().map(PathBuf::from).collect();
		if let Some(lib) = env::var_os("LIB") {
			dirs.extend(env::split_paths(&lib));
		}
		for dir in dirs {
			if dir.join("SDL3.lib").is_file() {
				println!("cargo::rustc-link-search=native={}", dir.display());
				println!("cargo::rustc-link-lib=SDL3");
				return Ok(());
			}
		}
		return Err("no SDL3.lib in SDL3_LIB_DIR or LIB".into());
	}
	let lib = pkg_config::Config::new()
		.atleast_version("3.2")
		.probe("sdl3")
		.map_err(|_| "pkg-config finds no sdl3 (3.2 or later)".to_string())?;
	let mut v = lib.version.split('.').map(|n| n.parse::<u32>().unwrap_or(0));
	if (v.next().unwrap_or(0), v.next().unwrap_or(0)) >= (3, 4) {
		println!("cargo::rustc-cfg=sdl_palette");
	}
	Ok(())
}

/// SDL3 from the sdl3-src crate's source, static, with the libraries it needs (from its sdl3.pc).
fn from_source() -> Result<(), Box<dyn Error>> {
	let mut v = sdl3_src::VERSION.split('.').map(|n| n.parse::<u32>().unwrap_or(0));
	if (v.next().unwrap_or(0), v.next().unwrap_or(0)) >= (3, 4) {
		println!("cargo::rustc-cfg=sdl_palette");
	}
	let mut config = cmake::Config::new(sdl3_src::SOURCE_DIR);
	// the C runtime as the Rust program's on MSVC: static with crt-static (rust/.cargo/config.toml),
	// else the DLL; set by its own CMake variable (SDL's CMake picks it so, not by the /MT or /MD
	// the cmake crate passes in the flags)
	if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
		let features = env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
		let static_crt = features.split(',').any(|f| f == "crt-static");
		config
			.define("CMAKE_POLICY_DEFAULT_CMP0091", "NEW")
			.define("CMAKE_MSVC_RUNTIME_LIBRARY", if static_crt { "MultiThreaded" } else { "MultiThreadedDLL" })
			.static_crt(static_crt);
	}
	let out = config
		.define("SDL_REVISION", sdl3_src::REVISION)
		.define("SDL_STATIC", "ON")
		.define("SDL_SHARED", "OFF")
		// the source in the crate has no test folder
		.define("SDL_TEST_LIBRARY", "OFF")
		.define("SDL_TESTS", "OFF")
		.define("SDL_EXAMPLES", "OFF")
		.build();
	let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
	let pc = ["lib", "lib64"].iter().map(|d| out.join(d).join("pkgconfig/sdl3.pc")).find(|p| p.is_file());
	let Some(pc) = pc else {
		println!("cargo::rustc-link-search=native={}", out.join("lib").display());
		println!("cargo::rustc-link-lib=static={}", if msvc { "SDL3-static" } else { "SDL3" });
		return Ok(());
	};
	use rpkg_config::{Link, PkgConfig};
	for link in PkgConfig::open(&pc)?.libs_with_private(true)? {
		match link {
			Link::SearchLib(p) => println!("cargo::rustc-link-search=native={}", p.display()),
			Link::SearchFramework(p) => println!("cargo::rustc-link-search=framework={}", p.display()),
			Link::Lib(p) if p == Path::new("SDL3") => {
				println!("cargo::rustc-link-lib=static={}", if msvc { "SDL3-static" } else { "SDL3" })
			}
			Link::Lib(p) => println!("cargo::rustc-link-lib={}", p.display()),
			Link::Framework(p) => println!("cargo::rustc-link-lib=framework={}", p.display()),
			Link::WeakFramework(p) => println!("cargo::rustc-link-arg=-Wl,-weak_framework,{}", p.display()),
			_ => {}
		}
	}
	Ok(())
}
