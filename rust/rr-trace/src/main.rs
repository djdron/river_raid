//! game_trace in Rust: the same line per frame as the C++ port's tools/game_trace.cpp (the
//! plane, its bullet, the tank, its shell, the missile, the slots, score, bridges, lives, the
//! river generator, the sound registers and a hash of the picture), so that the two can be
//! compared run by run (rust/check.sh).
//!
//! usage: game_trace <rom> <frames> [-pal] [-game N] [-seed N] [-bridge N] [-wild] [-ghost] [-attract]

use rr_core::game::{Game, Input};
use rr_core::os_font::builtin_os_font;
use rr_core::pokey_random::PokeyRandom;
use rr_core::rom::Rom;
use rr_core::status_bar::{build_charsets, draw_status_bar, Screen, PANEL_COLOURS, SCREEN_HEIGHT, SCREEN_WIDTH};
use rr_core::tv::tv_system;
use std::cell::RefCell;
use std::fmt::Write as _;
use std::io::{BufWriter, Write};

fn fnv(screen: &Screen) -> u32 {
	let mut h: u32 = 2166136261;
	for row in screen.iter() {
		for &b in row.iter() {
			h = (h ^ b as u32).wrapping_mul(16777619);
		}
	}
	h
}

fn hex(b: &[u8]) -> String {
	b.iter().fold(String::new(), |mut s, x| {
		let _ = write!(s, "{x:02X}");
		s
	})
}

fn main() {
	let args: Vec<String> = std::env::args().collect();
	if args.len() < 3 {
		eprintln!("usage: {} <rom> <frames> [-pal] [-game N] [-seed N] [-bridge N] [-wild] [-ghost] [-attract]", args[0]);
		std::process::exit(2);
	}
	let Some(rom) = Rom::load(&args[1]) else {
		eprintln!("cannot read ROM");
		std::process::exit(2);
	};
	let frames: i64 = args[2].parse().unwrap_or(0);
	let (mut pal, mut wild, mut ghost, mut attract) = (false, false, false, false);
	let (mut game, mut bridge) = (1i32, 0i32);
	let mut seed: u32 = 1;
	let mut i = 3;
	while i < args.len() {
		let next = |i: &mut usize| {
			*i += 1;
			args.get(*i).map(|s| s.parse::<i64>().unwrap_or(0)).unwrap_or(0)
		};
		match args[i].as_str() {
			"-pal" => pal = true,
			"-game" => game = next(&mut i) as i32,
			"-seed" => seed = next(&mut i) as u32,
			"-bridge" => bridge = next(&mut i) as i32,
			"-wild" => wild = true,
			"-ghost" => ghost = true,
			"-attract" => attract = true,
			_ => {}
		}
		i += 1;
	}
	let tv = tv_system(pal);
	let random = RefCell::new(PokeyRandom::new(seed, &tv));
	let cs = build_charsets(&rom, &builtin_os_font());
	let mut screen: Box<Screen> = Box::new([[0u8; SCREEN_WIDTH]; SCREEN_HEIGHT]);

	let mut g = Game::new(&rom);
	if bridge != 0 {
		g.set_river(0, bridge);
	}
	g.start_attract(pal);
	let mut menu = true;
	let stdout = std::io::stdout();
	let mut out = BufWriter::new(stdout.lock());
	for f in 0..frames {
		let mut inp = Input::default();
		if g.attract() {
			menu = true;
		}
		if menu {
			if g.match_().game_number as i32 != (game - 1) % 8 {
				inp.select = true;
			} else if !attract && f & 1 == 0 {
				inp.start = true;
				menu = false;
			}
		} else {
			let px = g.plane().x as i32 - 32 + 4;
			let row = 0xAA - 28 - 30;
			let mut target = px;
			if let Some(sh) = g.river().shores_at(row) {
				let mut best = 1 << 30;
				for w in &sh.water[..sh.waters as usize] {
					let (a, b) = (w.a, w.b - 1);
					let d = if px < a {
						a - px
					} else if px > b {
						px - b
					} else {
						0
					};
					if d < best {
						best = d;
						target = (a + b) / 2;
					}
				}
			}
			if wild {
				let mut h = ((f >> 4) as u32).wrapping_mul(2654435761) ^ seed;
				h ^= h >> 15;
				target = px + (h % 3) as i32 * 40 - 40;
			}
			let mut stick: u8 = 0x0F;
			if target < px - 3 {
				stick &= !0x04;
			} else if target > px + 3 {
				stick &= !0x08;
			}
			inp.stick[0] = stick;
			inp.trigger[0] = f & 1 != 0;
		}
		let mut reads = 0;
		let mut rnd = || {
			let mut r = random.borrow_mut();
			let v = if reads > 0 {
				r.read(249, 13)
			} else if pal {
				r.read(191, 24)
			} else {
				r.read(192, 13)
			};
			reads += 1;
			v
		};
		g.frame(&inp, &mut rnd, &mut |g: &mut Game| {
			if ghost {
				g.ghost();
			}
			for row in screen.iter_mut() {
				row.fill(0);
			}
			g.draw_river(&mut screen);
		});
		random.borrow_mut().next_frame();
		let s = &g;
		let r = &g.world().gen.s;
		let o = &g.world().objects;
		if s.console().idle_time & 0x80 != 0 {
			for row in screen.iter_mut() {
				row.fill(0);
			}
		} else {
			draw_status_bar(&rom, &cs, &s.panel().chars, s.plane().fuel, s.scroller(), s.logo_shown(), &mut screen, pal, &PANEL_COLOURS);
		}
		let c = s.console();
		let p = s.plane();
		let m = s.match_();
		let mut line = String::with_capacity(1024);
		let _ = write!(
			line,
			"{} fc{:02X} at{:02X}/{:02X} ps{:02X} pz{:02X} game{} pl{} busy{}",
			f,
			c.frame_count,
			c.attract_flags,
			c.attract_timer,
			c.pause_state,
			p.state,
			m.game_number,
			m.player,
			s.busy() as i32
		);
		let _ = write!(
			line,
			" | plane {:02X}.{:02X} a{:02X} f{} sp{:02X}.{:02X} fuel{:02X}.{:02X} bul{:02X}",
			p.x,
			p.x_frac,
			p.accel,
			p.frame,
			p.speed,
			s.scroll_frac(),
			p.fuel,
			p.fuel_frac,
			s.bullet().y
		);
		let _ = write!(line, " | tank {:02X} {:02X},{:02X} fire{:02X} shell t{:02X} f{} {:02X}.{:02X},{:02X} v{:02X}.{:02X} | missile {:02X},{:02X} st{:02X}",
			o.tank.kind, o.tank.x, o.tank.y, o.tank.fires, o.shell.timer, o.shell.frame, o.shell.x, o.shell.x_frac, o.shell.y,
			o.shell.speed, o.shell.speed_frac, o.missile.x, o.missile.y, o.missile.step);
		let _ = write!(
			line,
			" | score {} br {} lives {} other {}/{}/{} hi {}",
			hex(&m.score.d),
			hex(&m.bridges.d),
			m.lives,
			hex(&m.other.score.d),
			hex(&m.other.bridges.d),
			m.other.lives,
			hex(&m.high_scores.table)
		);
		let _ = write!(line, " | slots {}..", o.first_slot);
		for sl in &o.slot[o.first_slot as usize..] {
			let _ = write!(line, " {:02X}/{:02X} {:02X},{:02X} {:02X} s{}", sl.kind, sl.ty, sl.x, sl.y, sl.flags, sl.size);
		}
		let _ = write!(line, " ent{:02X}/{} shooter{:02X} par{}", o.entering_slot, o.entering_lines, o.shooter_slot, o.slot_parity);
		let _ = write!(
			line,
			" | river lv{:02X} lfsr{:02X}{:02X}{:02X} bank{:02X} w{:02X} isl{:02X} cp{}",
			r.level,
			r.rnd_a,
			r.rnd_b,
			r.rnd_c,
			r.bank,
			r.water_width,
			r.island_width,
			hex(&r.checkpoint)
		);
		let pk = s.pokey();
		let h = s.hit();
		let _ = write!(
			line,
			" | snd {} {} ev{}/{:02X} | hit {:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
			hex(&pk.audf),
			hex(&pk.audc),
			s.sound().event,
			s.sound().event_time,
			h.bullet_hit_bank,
			h.plane_hit_bank,
			h.bullet_hit_object,
			h.plane_hit_object,
			h.plane_hit_shell,
			h.shell_hit_object,
			h.tank_at_edge,
			h.missile_hit_plane,
			h.missile_hit_bank
		);
		let _ = writeln!(line, " | pic {:08X}", fnv(&screen));
		if out.write_all(line.as_bytes()).is_err() {
			return;
		}
	}
}
