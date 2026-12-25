# River Raid in Rust

English | [Русский](README.ru.md) | [Українська](README.uk.md) | [Deutsch](README.de.md) | [Polski](README.pl.md) | [Italiano](README.it.md) | [Español](README.es.md) | [中文](README.zh.md) | [日本語](README.ja.md)

An unofficial fan project for educational purposes, not affiliated with Activision; no part of the game is included (see the disclaimer in [../README.md](../README.md)). As the C++ port, it reads the graphics and tables from your own ROM file.

The C++ port of branch `main` (`port/src`, `port/game/river_raid.cpp`) carried over to Rust, file by file and class by class, for learning. The C++ port stays the main one: it is checked against the original (atari800), and the Rust port is checked against it.

## Layout
- `rr-core`: the game, no dependencies. One module per C++ file, under the same names (`river_gen.rs` is `river_gen.h/.cpp`, `objects.rs` is `objects.h/.cpp`...): `Game` is split as in C++ (`game.rs` holds `game.cpp`, `game_plane.cpp`, `game_players.cpp`, `game_reset.cpp`, `game_state.cpp`; `display.rs` is `display.cpp`). Not carried over: the original's RAM map (`ram_map`, `game_ram.cpp`), which only the checks against the original use. The AltirraOS font is taken from `port/src/os_font.cpp` at build time (`build.rs`), so there is one copy of it.
- `rr-trace`: `game_trace`, writing the same line per frame as `port/tools/game_trace.cpp`.
- `river-raid`: the desktop game on SDL3 (the `sdl3` crate), with the C++ game's options and controls. As there, on a display whose rate is a multiple of the Atari's the game runs at that rate divided by the multiple (every frame on screen the same number of refreshes), the sound resampled to it; `-fullscreen_exclusive`, `-stats` and `-shot` too. SDL3, as the C++ build finds it (`river-raid/build.rs`): an installed one (pkg-config; on Windows `SDL3.lib` in `SDL3_LIB_DIR` or `LIB`, with `SDL3.dll` next to the program), otherwise built from its source once and linked in statically. On Windows it is a program without a console, with the C++ game's icon (`port/windows/river_raid.rc`, linked in by `build.rs`); `-stats` prints to the console it was started from. Its window has high pixel density, as the C++ game's. On macOS `rust/macos/bundle.sh [rom]` makes `target/release/river_raid.app` as `port/macos/macos.cmake` does: the same `Info.plist`, the icon and your ROM inside (yours alone: do not share it). The river viewer is `river_view` (`src/river_view.rs`, from `port/viewer/river_view.cpp`), with the C++ viewer's options and keys; what the two programs share (window, scaling, palette, pacing by the display, the mouse pointer) is the library `rr_host` (`src/host.rs`, as `port/sdl/host_sdl3.cpp`). The C++ host supports SDL2 too (for the Switch; UWP is built on a fork of SDL3 that keeps it); here only SDL3, as the Rust port is for the desktop.
- Both programs put the picture together on the GPU from textures by default (the river and its objects, the panel and the scrolling line), or draw it pixel by pixel with `-render buffer` (G), as the C++ ones (`src/sprite_render.rs`, from `port/sdl/sprite_render.cpp`); `-check_render` compares the two. `.vscode/` holds build tasks and launch configurations for VS Code (rust-analyzer; CodeLLDB, on Windows Microsoft's debugger).

## How the C++ became Rust
- Bytes stay `u8` and wrap as in C++: every wrap the game means is `lo()` there and here (`fixed.rs`); Rust's overflow checks in debug builds find any other.
- The classes become structs with `impl` blocks; the kinds of objects (`ObjectKind` and its subclasses) a trait with one static object per kind (`object_kind()`).
- The references C++ keeps to the ROM become a borrowed `&Rom` passed in (the generator and the objects) or kept with a lifetime (`Game<'r>`).
- `std::function` becomes `&mut dyn FnMut`: POKEY's RANDOM (`random`), the call after the collisions (`after_display`, now an argument of `Game::frame`).
- A saved state is a copy of the structs (`SavedState`), not packed bytes: Rust has no `memcpy` of objects, and in memory there is no need for one.

## Build
```
cd rust
cargo build --release                                            # an installed SDL3, or else SDL3 built from its source (needs CMake)
cargo build --release --features river-raid/build-from-source    # SDL3 built from its source even where one is installed
target/release/river_raid ../rom/River_Raid.rom
macos/bundle.sh                                                  # macOS: target/release/river_raid.app
```

In an IDE: `rust/CMakeLists.txt` makes a Visual Studio solution or an Xcode project whose build runs cargo (Debug: `cargo build`, the others: `cargo build --release`, into `target/` as above) and whose programs `river_raid` and `river_view` start under the IDE's debugger (F5, Cmd+R), each showing its main file; each crate is a project of its own with its files, to be seen and given breakpoints.
```
cmake -S rust -B rust/build/vs -G "Visual Studio 17 2022" -DRR_ARGS="path/to/River_Raid.rom -stats"
cmake -S rust -B rust/build/xcode -G Xcode -DRR_ARGS="path/to/River_Raid.rom"
```
`RR_ARGS` gives the programs' arguments, `RR_WORKING_DIR` the folder they start in. Only cargo knows whether there is anything to build, so Visual Studio takes its projects for out of date at every start and asks; Tools → Options → Projects and Solutions → Build and Run → "Always build" stops the question (a build with nothing new takes a moment; the setting is Visual Studio's, for every solution).

Without a desktop (a Linux console, e.g. a Raspberry Pi's): SDL draws on the screen itself (its `kmsdrm` driver) and reads the keyboard from `/dev/input`, which needs the groups `video`, `render` and `input` (`sudo usermod -aG video,render,input $USER`, then log in again) and, for SDL built from source, `libudev-dev`. There the pointer is hidden and Esc quits.

## Check against the C++ port
```
rust/check.sh [-quick] <rom> [C++ build dir]
```
plays the 17 runs of `port/tools/trace/runs.txt` (700 000 frames) with the Rust `game_trace` and compares each with `golden.txt`, the hash of the C++ port's lines. On a difference, given a C++ build directory with `game_trace`, it prints the first frame that differs. All 17 runs are the same as the C++ port. `cargo test -p rr-core` runs the tests without the ROM; with `RR_ROM=<rom>` also a saved state played on against the game it was saved from.
