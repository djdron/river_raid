//! Tests that need the cartridge image: set RR_ROM to its path (they pass without it, as the
//! ROM is not in the repository).

use rr_core::game::{Game, Input};
use rr_core::pokey_random::PokeyRandom;
use rr_core::rom::Rom;
use rr_core::tv::NTSC;

fn rom() -> Option<Rom> {
	Rom::load(&std::env::var("RR_ROM").ok()?)
}

/// A game's state after each frame, as the parts the trace shows.
fn snapshot(g: &Game) -> String {
	format!("{:?} {:?} {:?} {:?} {:?}", g.world().state(), g.plane(), g.match_(), g.pokey(), g.river().lines.len())
}

/// Game 1 with fire held and the stick still: lives are lost, the river resets.
fn play(g: &mut Game, random: &mut PokeyRandom, from: i64, to: i64, out: &mut Vec<String>) {
	for f in from..to {
		let mut inp = Input::default();
		if f < 40 {
			inp.select = f < 2;
		} else if f < 44 {
			inp.start = true;
		} else {
			inp.trigger[0] = f & 1 != 0;
		}
		let mut reads = 0;
		let mut rnd = || {
			reads += 1;
			if reads > 1 {
				random.read(249, 13)
			} else {
				random.read(192, 13)
			}
		};
		g.frame(&inp, &mut rnd, &mut |_| {});
		random.next_frame();
		out.push(snapshot(g));
	}
}

#[test]
fn a_saved_state_plays_on_the_same() {
	let Some(rom) = rom() else { return };
	let mut g = Game::new(&rom);
	g.keep_line_states(true);
	g.start_attract(false);
	let mut random = PokeyRandom::new(5, &NTSC);
	let mut first = Vec::new();
	play(&mut g, &mut random, 0, 1500, &mut first);
	let saved = g.save();
	let saved_random = random.clone();
	play(&mut g, &mut random, 1500, 3000, &mut first);
	g.load(&saved);
	random = saved_random;
	let mut again = Vec::new();
	play(&mut g, &mut random, 1500, 3000, &mut again);
	assert_eq!(first[1500..], again[..]);
}
