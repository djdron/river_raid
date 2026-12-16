//! River Raid's game in Rust: the C++ port of branch oop (port/src) carried over class by
//! class, for learning. It contains no graphics or tables of the original: they are read from
//! the user's ROM file (Rom). Checked line by line against the C++ port's game_trace
//! (rust/check.sh); the C++ port is checked against the original in atari800.

pub mod console;
pub mod display;
pub mod fixed;
pub mod game;
pub mod match_;
pub mod objects;
pub mod os_font;
pub mod palette;
pub mod panel;
pub mod plane;
pub mod players;
pub mod pokey_random;
pub mod pokey_sound;
pub mod river;
pub mod river_draw;
pub mod river_gen;
pub mod rom;
pub mod sound;
pub mod status_bar;
pub mod tank;
pub mod tv;
pub mod world;
