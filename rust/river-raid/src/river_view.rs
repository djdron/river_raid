// A program with windows on Windows, no console (as the C++ viewer's WIN32).
#![cfg_attr(windows, windows_subsystem = "windows")]
//! River viewer: the game's attract mode, the flight over the river that the original shows
//! when nobody presses START (the Rust port of port/viewer/river_view.cpp; how it works, its
//! options and its keys are described there).
//!
//! usage (river_view -help prints it with the keys: port/help/river_view.txt):
//! river_view [rom] [-os file] [-pal] [-colours ntsc|pal] [-palette altirra|atari800] [-border] [-filter sharp|nearest|linear] [-renderer NAME] [-fullscreen] [-sound] [-stats] [-seed N] [-bridge N] [-random N]
//!
//! Keys: Space pause; Up / Down faster / slower, through a stop to flying backwards; mouse wheel
//! or PgUp / PgDn along the river by hand; Backspace back to the newest line; B / Shift+B next /
//! previous bridge (Alt: 10, Ctrl: 100); Home bridge 1; F1 / F2 / F3 sound test; F, F11 or
//! Alt+Enter full screen; Esc leave it; C / V colours; O picture only / whole frame; L scaling;
//! M sound on / off; G how the river area is drawn (by the GPU's sprites, the default / into
//! the picture's pixels, as -render sprites|buffer; sprite_render.rs). Testing: -check_render N draws N frames
//! both ways and compares them (exits 1 if any differ).

use rr_core::game::{Game, Input, SkipState, Sound};
use rr_core::os_font::{builtin_os_font, load_os_font, OS_FONT_BYTES};
use rr_core::palette::{palette_name, PaletteModel};
use rr_core::pokey_random::PokeyRandom;
use rr_core::pokey_sound::PokeySound;
use rr_core::river_gen::Line;
use rr_core::rom::Rom;
use rr_core::sound::AttractSound;
use rr_core::status_bar::{
	build_charsets, draw_status_bar, initial_panel, show_panel_bridge, Charsets, Screen, Scroller, PANEL_BYTES, PANEL_COLOURS, RIVER_ROWS,
	RIVER_TOP, SCREEN_HEIGHT, SCREEN_WIDTH,
};
use rr_core::tv::tv_system;
use rr_host::sprite_render::{self, SpriteRender};
use rr_host::*;
use sdl3::audio::{AudioFormat, AudioSpec, AudioStreamOwner};
use sdl3::event::{Event, WindowEvent};
use sdl3::keyboard::{Keycode, Mod};
use sdl3::render::Texture;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

const TITLE: &str = "River Raid viewer";

const SNAPSHOT_FRAMES: i64 = 128; // snapshot spacing near the present and the replay
const RECENT_FRAMES: i64 = 8192; // the stretch before the present kept so
const REPLAY_SNAPSHOTS: usize = 64; // snapshots kept around the replay
const SETTLE_FRAMES: i64 = 400; // whole frames after running on with the river only
const ANCHOR_FRAMES: i64 = 1024; // anchor spacing
const COVER_FRAMES: i64 = 512; // whole frames before a far line, for running back
/// The line where a bridge is shown on a jump (B, -bridge): a little above the bottom of the
/// river area.
const BRIDGE_MARGIN: i64 = 100;

fn blank_screen() -> Box<Screen> {
	Box::new([[0; SCREEN_WIDTH]; SCREEN_HEIGHT])
}

/// Everything that runs: the game, POKEY's random counter, the scrolling line. Copied whole for
/// a snapshot. The game's after_line notes the level of each new line in `made`, which step()
/// and skip() hand on.
struct Machine<'r> {
	game: Game<'r>,
	random: PokeyRandom,
	scroller: Scroller,
	logo_shown: u8,
	frame: i64,
	/// lines generated so far
	lines: i64,
	running: bool,
	/// the objects are right from this frame on (after a skip)
	exact_from: i64,
	made: Rc<RefCell<Vec<u8>>>,
	rom: &'r Rom,
	/// what the frame drawn shows in the river area, for the GPU's sprites (sprite_render.rs)
	sprite_frame: sprite_render::Frame,
}

/// A new line: its number and the generator's level after it.
type NewLines = Vec<(i64, u8)>;

impl<'r> Machine<'r> {
	fn new(rom: &'r Rom, seed: u32, pal: bool) -> Self {
		let mut m = Machine {
			game: Game::new(rom),
			random: PokeyRandom::new(seed, &tv_system(pal)),
			scroller: Scroller::default(),
			logo_shown: 0,
			frame: 0,
			lines: 0,
			running: false,
			exact_from: 0,
			made: Rc::default(),
			rom,
			sprite_frame: sprite_render::Frame::default(),
		};
		m.listen();
		m
	}
	fn listen(&mut self) {
		let made = self.made.clone();
		self.game.after_line = Some(Box::new(move |w| made.borrow_mut().push(w.gen.s.level)));
	}
	fn exact(&self) -> bool {
		self.frame >= self.exact_from
	}
	fn take_lines(&mut self) -> NewLines {
		let levels: Vec<u8> = self.made.borrow_mut().drain(..).collect();
		levels
			.into_iter()
			.map(|level| {
				self.lines += 1;
				(self.lines - 1, level)
			})
			.collect()
	}

	/// One frame of the original. Timing after power-on as in the original: the scrolling line
	/// starts moving at frame 11, the game (and its river) at frame 38 (9 and 25 on PAL). live:
	/// if given, the river area is drawn there (pixels) and what the GPU's sprites draw is
	/// captured (sprites).
	fn step(&mut self, pal: bool, live: Option<&mut Screen>, pixels: bool, sprites: bool) -> NewLines {
		self.frame += 1;
		if self.frame == Game::attract_start_frame(pal) as i64 {
			self.game.start_attract(pal);
			self.running = true;
		} else if self.running {
			let (game, random) = (&mut self.game, &mut self.random);
			game.prepare();
			game.collide();
			if let Some(live) = live {
				if pixels {
					game.draw_river(live);
				}
				if sprites {
					sprite_render::capture(self.rom, game, &mut self.sprite_frame);
				}
			}
			// The original turns the screen off and stops after 128 x 2048 frames without input
			// (A1F5, $78): the viewer keeps flying, as if a key had just been touched.
			game.stay_awake();
			game.logic(&Input::default(), &mut || if pal { random.read(191, 24) } else { random.read(192, 13) });
			game.vbi(&mut || random.read(248, 30));
		}
		self.random.next_frame();
		self.logo_shown = self.scroller.logo_x; // the display uses the position from before the step
		if self.frame >= Game::scroller_start_frame(pal) as i64 {
			self.scroller.step(true);
		}
		self.take_lines()
	}

	/// The same frame for the river only (Game::skip_frame): the objects stand still, so they
	/// are right again SETTLE_FRAMES whole frames later.
	fn skip(&mut self, pal: bool) -> NewLines {
		if !self.running || self.frame + 1 == Game::attract_start_frame(pal) as i64 {
			return self.step(pal, None, false, false);
		}
		self.frame += 1;
		self.exact_from = self.frame + SETTLE_FRAMES;
		self.game.stay_awake();
		self.game.skip_frame();
		self.random.next_frame();
		self.logo_shown = self.scroller.logo_x;
		self.scroller.step(true);
		self.take_lines()
	}
}

impl Clone for Machine<'_> {
	fn clone(&self) -> Self {
		let mut m = Machine {
			game: self.game.clone(),
			random: self.random.clone(),
			scroller: self.scroller,
			logo_shown: self.logo_shown,
			frame: self.frame,
			lines: self.lines,
			running: self.running,
			exact_from: self.exact_from,
			made: Rc::default(),
			rom: self.rom,
			sprite_frame: self.sprite_frame.clone(),
		};
		m.listen();
		m
	}
}

/// What Machine::skip changes: the river and the counters. A machine set to it runs on exactly,
/// but its objects are those of another moment until it has settled.
struct Anchor {
	game: SkipState,
	random: PokeyRandom,
	scroller: Scroller,
	logo_shown: u8,
	frame: i64,
	lines: i64,
}

impl Anchor {
	fn of(m: &Machine) -> Self {
		Anchor {
			game: m.game.skip_state(),
			random: m.random.clone(),
			scroller: m.scroller,
			logo_shown: m.logo_shown,
			frame: m.frame,
			lines: m.lines,
		}
	}
	fn set_up(&self, m: &mut Machine) {
		m.game.set_skip_state(&self.game);
		m.random = self.random.clone();
		m.scroller = self.scroller;
		m.logo_shown = self.logo_shown;
		m.frame = self.frame;
		m.lines = self.lines;
		m.exact_from = self.frame + SETTLE_FRAMES;
	}
}

#[derive(Clone, Copy)]
struct Section {
	/// its first line
	first: i64,
	/// the generator's $60
	level: u8,
	/// the number of the bridge it starts with, as the panel counts it
	bridge: i32,
}

struct Snapshot<'r> {
	machine: Machine<'r>,
	/// made by the replay
	cached: bool,
}

/// The attract mode: the game running without a player, from power-on, plus the status bar.
/// The present is run once (head); the sections of the river it generates (bridge to bridge)
/// are recorded. Looking back runs the past again from a saved state (replay); far back from a
/// small anchor, the river only and then SETTLE_FRAMES whole frames (port/viewer/river_view.cpp
/// says why that is exact).
struct Attract<'r> {
	rom: &'r Rom,
	pal: bool,
	seed: u32,
	river_seed: u32,
	start_bridge: i32,
	charsets: Charsets,
	panel: [u8; PANEL_BYTES],
	head: Machine<'r>,
	snapshots: BTreeMap<i64, Snapshot<'r>>,
	cached_count: usize,
	anchors: Vec<Anchor>,
	sections: Vec<Section>,
	replay: Option<Machine<'r>>,
	live: Box<Screen>,
	replay_live: Box<Screen>,
	pokey: PokeySound,
	audio: Vec<i16>,
	/// the present's last frame ran without drawing
	live_stale: bool,
	sounds: bool,
	engine: (u8, u8),
	/// how the river area is drawn: into the screen buffer, and captured for the GPU's sprites
	draw_pixels: bool,
	capture_sprites: bool,
	/// the moment shown by draw() is the replay's
	shown_replay: bool,
	/// what draw() put below the river, for the GPU's sprites
	status: sprite_render::Status,
}

impl<'r> Attract<'r> {
	fn new(rom: &'r Rom, os_font: &[u8; OS_FONT_BYTES], pal: bool, seed: u32) -> Self {
		let mut panel = [0; PANEL_BYTES];
		initial_panel(rom, &mut panel);
		let mut a = Attract {
			rom,
			pal,
			seed,
			river_seed: 0,
			start_bridge: 0,
			charsets: build_charsets(rom, os_font),
			panel,
			head: Machine::new(rom, seed, pal),
			snapshots: BTreeMap::new(),
			cached_count: 0,
			anchors: Vec::new(),
			sections: Vec::new(),
			replay: None,
			live: blank_screen(),
			replay_live: blank_screen(),
			pokey: PokeySound::new(SAMPLE_RATE, tv_system(pal).clock),
			audio: Vec::new(),
			live_stale: false,
			sounds: false,
			engine: (0, 0x0F),
			draw_pixels: true,
			capture_sprites: false,
			shown_replay: false,
			status: sprite_render::Status::default(),
		};
		a.restart();
		a
	}

	fn restart(&mut self) {
		self.head = Machine::new(self.rom, self.seed, self.pal);
		self.head.game.set_river(self.river_seed, 0);
		self.sections.clear();
		self.anchors.clear();
		self.snapshots.clear();
		self.cached_count = 0;
		self.replay = None;
		self.live = blank_screen();
		self.live_stale = false;
		self.pokey = PokeySound::new(SAMPLE_RATE, tv_system(self.pal).clock);
		self.audio.clear();
		if self.start_bridge > 1 {
			self.fly_to_bridge(self.start_bridge);
		}
	}

	fn set_river(&mut self, seed: u32, bridge: i32) {
		self.river_seed = seed;
		self.start_bridge = bridge;
		self.restart();
	}

	/// Records each new line's section: a new level starts with each bridge.
	fn record(&mut self, made: NewLines) {
		for (line, level) in made {
			match self.sections.last() {
				None => self.sections.push(Section { first: line, level, bridge: self.head.game.world().gen.start(0).bridge }),
				Some(s) if s.level != level => {
					let bridge = s.bridge + 1;
					self.sections.push(Section { first: line, level, bridge })
				}
				_ => {}
			}
		}
	}

	fn head_skip(&mut self) {
		self.keep();
		self.live_stale = true;
		let made = self.head.skip(self.pal);
		self.record(made);
	}

	/// Flies the present from where it is to bridge `n` (its line BRIDGE_MARGIN lines down), the
	/// river only until close to it.
	fn fly_to_bridge(&mut self, n: i32) {
		let mut stalled = 0;
		while self.sections.last().is_none_or(|s| s.bridge < n - 1) {
			let before = self.lines();
			self.head_skip();
			stalled = if self.lines() == before && self.head.running { stalled + 1 } else { 0 };
			if stalled >= 4096 {
				return;
			}
		}
		if self.sections.last().is_some_and(|s| s.bridge >= n) {
			return;
		}
		let next = self.next_bridge(self.lines() - 1);
		if next >= 0 {
			self.fly_to(next + BRIDGE_MARGIN);
		}
	}

	/// One frame of the original, in the present. fast: skip what is only seen or heard, for
	/// flying ahead. sound: play this frame's sound (at normal speed).
	fn frame(&mut self, fast: bool, sound: bool) {
		self.keep();
		self.live_stale = fast;
		self.head.game.attract_sound = AttractSound { on: self.sounds, engine_pitch: self.engine.0, engine_stick: self.engine.1 };
		let made = self.head.step(self.pal, if fast { None } else { Some(&mut self.live) }, self.draw_pixels, self.capture_sprites);
		self.record(made);
		self.play(false, !fast && sound);
	}

	/// The engine follows the viewer's speed (frames of the original per real frame), as a
	/// plane speeding up or slowing down would.
	fn set_engine(&mut self, speed: f64) {
		let (mut pitch, mut stick) = (0, 0x0F);
		if speed > 1.0 {
			stick = 0x0E; // up
			pitch = if speed <= 2.0 {
				0x10
			} else if speed <= 4.0 {
				0x0C
			} else if speed <= 8.0 {
				0x09
			} else {
				0x07
			};
		} else if speed < 1.0 {
			stick = 0x0D; // down
			pitch = if speed <= 0.25 { 0x1B } else { 0x19 };
		}
		self.engine = (pitch, stick);
	}

	/// Sound for `seconds` of real time from the registers as they are.
	fn play_for(&mut self, seconds: f64) {
		if self.sounds {
			self.pokey.run((seconds * self.pokey.clock()) as i64, &mut self.audio);
		}
	}

	/// Flies the present on until line `line` has come; false if the river stops coming.
	fn fly_to(&mut self, line: i64) -> bool {
		let mut stalled = 0;
		while self.lines() - 1 < line {
			let before = self.lines();
			if line - (self.lines() - 1) > SETTLE_FRAMES {
				self.head_skip();
			} else {
				self.frame(self.lines() < line, true);
			}
			stalled = if self.lines() == before { stalled + 1 } else { 0 };
			if stalled >= 4096 {
				self.frame(false, true);
				return false;
			}
		}
		true
	}

	/// First line of the section of the next bridge after `line`, generating ahead with the
	/// river alone if needed (-1 if the river stops coming).
	fn next_bridge(&self, line: i64) -> i64 {
		let known = self.bridge_after(line);
		if known >= 0 {
			return known;
		}
		let mut world = self.head.game.world().clone();
		let level = self.sections.last().map_or(world.gen.s.level, |s| s.level);
		let mut buf = Line::default();
		for n in self.lines()..self.lines() + 100000 {
			world.next_line(self.rom, &mut buf);
			if world.gen.s.level != level && n > line {
				return n;
			}
		}
		-1
	}

	fn sound_test(&mut self, which: Sound) {
		if self.head.running {
			self.head.game.play_sound(which);
		}
	}

	fn lines(&self) -> i64 {
		self.head.lines
	}
	fn section_of(&self, line: i64) -> usize {
		self.sections.partition_point(|s| s.first <= line).saturating_sub(1)
	}
	fn bridge_after(&self, line: i64) -> i64 {
		let i = self.section_of(line) + 1;
		if i < self.sections.len() {
			self.sections[i].first
		} else {
			-1
		}
	}
	/// First line of the section of bridge `number` (0 for the start or a bridge before it, -1
	/// if not generated yet).
	fn bridge_line(&self, number: i32) -> i64 {
		let Some(first) = self.sections.first() else { return -1 };
		let i = number as i64 - first.bridge as i64;
		if i <= 0 {
			0
		} else if (i as usize) < self.sections.len() {
			self.sections[i as usize].first
		} else {
			-1
		}
	}
	fn level(&self, line: i64) -> i32 {
		if line >= 0 && line < self.lines() {
			self.sections[self.section_of(line)].level as i32
		} else {
			0
		}
	}
	fn bridge(&self, line: i64) -> i32 {
		if line >= 0 && line < self.lines() {
			self.sections[self.section_of(line)].bridge
		} else {
			0
		}
	}

	/// Draws the screen at the moment line `back` lines before the newest one entered it: the
	/// present for back = 0, otherwise that moment run again. sound: when the replay has moved
	/// on by one frame, play that frame's sound.
	fn draw(&mut self, back: i64, screen: &mut Screen, sound: bool) {
		let target = self.lines() - 1 - back;
		let mut from_replay = false;
		// (the present not drawn, or not settled after a jump: run it again too)
		if (back > 0 || self.live_stale || !self.head.exact()) && target >= 0 {
			let before = self.replay.as_ref().map_or(-1, |r| r.frame);
			self.replay_to(target, COVER_FRAMES);
			if back > 0 {
				let moved = self.replay.as_ref().is_some_and(|r| r.frame == before + 1);
				self.play(true, sound && moved);
			}
			from_replay = true;
		}
		self.shown_replay = from_replay;
		let (m, live) =
			if from_replay { (self.replay.as_ref().unwrap_or(&self.head), &self.replay_live) } else { (&self.head, &self.live) };
		for row in screen.iter_mut() {
			row.fill(0);
		}
		screen[RIVER_TOP..RIVER_TOP + RIVER_ROWS].copy_from_slice(&live[RIVER_TOP..RIVER_TOP + RIVER_ROWS]);
		let mut panel = self.panel;
		if self.lines() > 0 {
			show_panel_bridge(&mut panel, self.bridge(target.max(0)));
		}
		draw_status_bar(self.rom, &self.charsets, &panel, 0xFF, &m.scroller, m.logo_shown, screen, self.pal, &PANEL_COLOURS);
		if self.capture_sprites {
			let (scroller, logo) = (m.scroller, m.logo_shown);
			sprite_render::capture_status(&panel, 0xFF, &scroller, logo, self.pal, &PANEL_COLOURS, &mut self.status);
		}
		// full tank
	}

	/// How the river area is drawn: into the screen buffer (pixels), and what the GPU's sprites
	/// draw captured (sprites); both for the checks.
	fn set_render(&mut self, pixels: bool, sprites: bool) {
		self.draw_pixels = pixels;
		self.capture_sprites = sprites;
	}
	/// What the moment draw() showed has in the river area, for the GPU's sprites.
	/// What draw() put below the river, for the GPU's sprites.
	fn shown_status(&self) -> &sprite_render::Status {
		&self.status
	}
	fn shown_sprites(&self) -> &sprite_render::Frame {
		match &self.replay {
			Some(r) if self.shown_replay => &r.sprite_frame,
			_ => &self.head.sprite_frame,
		}
	}
	/// The moment shown drawn again (after switching how): the present run again by the replay.
	fn redraw(&mut self) {
		self.live_stale = true;
		self.replay = None;
	}

	/// Gets the moment `back` lines before the newest one ready for draw(), for a jump: without
	/// the stretch kept for running back from it.
	fn jump_to(&mut self, back: i64) {
		let target = self.lines() - 1 - back;
		if back > 0 && target >= 0 {
			self.replay_to(target, 0);
		}
	}

	/// Before each frame of the present: an anchor every ANCHOR_FRAMES frames, a snapshot every
	/// SNAPSHOT_FRAMES frames while settled (the one leaving the recent stretch goes).
	fn keep(&mut self) {
		let f = self.head.frame;
		if f % ANCHOR_FRAMES == 0 && self.anchors.last().is_none_or(|a| a.frame < f) {
			self.anchors.push(Anchor::of(&self.head));
		}
		if f % SNAPSHOT_FRAMES == 0 && self.head.exact() && !self.snapshots.contains_key(&f) {
			// (frame 0: always kept)
			self.snapshots.insert(f, Snapshot { machine: self.head.clone(), cached: false });
		}
		let old = f - RECENT_FRAMES;
		if old != 0 && self.snapshots.get(&old).is_some_and(|s| !s.cached) {
			self.snapshots.remove(&old);
		}
	}

	/// Sound: the registers the VBI set at the end of the frame before play for one frame.
	fn play(&mut self, replay: bool, sound: bool) {
		if sound {
			self.pokey.run(tv_system(self.pal).cycles_per_frame(), &mut self.audio);
		}
		let m = if replay { self.replay.as_ref().unwrap_or(&self.head) } else { &self.head };
		let regs = *m.game.pokey();
		for c in 0..4 {
			self.pokey.write(2 * c as i32, regs.audf[c]);
			self.pokey.write(2 * c as i32 + 1, regs.audc[c]);
		}
	}

	/// Brings the replay to the moment line `target` entered the screen, from the nearest saved
	/// state: where the replay is, a snapshot, or (far away) an anchor.
	fn replay_to(&mut self, target: i64, cover: i64) {
		// the nearest snapshot before the line
		let snap = self.snapshots.values().take_while(|s| s.machine.lines - 1 < target).last();
		let attract_start = Game::attract_start_frame(self.pal) as i64;
		// the nearest anchor far enough before to settle
		let anchor = self.anchors.iter().rev().find(|a| a.lines - 1 < target - SETTLE_FRAMES - cover && a.frame >= attract_start);
		// run on from where the replay is, unless a snapshot or an anchor is nearer
		let usable = self.replay.as_ref().is_some_and(|r| {
			r.lines - 1 <= target && snap.is_none_or(|s| r.frame >= s.machine.frame) && anchor.is_none_or(|a| r.frame >= a.frame)
		});
		if !usable {
			let use_snap =
				snap.filter(|s| anchor.is_none_or(|a| target - s.machine.lines <= SETTLE_FRAMES + cover || a.frame <= s.machine.frame));
			self.replay = Some(if let Some(s) = use_snap {
				s.machine.clone()
			} else if let Some(a) = anchor {
				// any machine in the attract mode: its objects settle
				let mut m = self.head.clone();
				a.set_up(&mut m);
				m
			} else {
				self.snapshots.values().next().map_or_else(|| self.head.clone(), |s| s.machine.clone())
			});
		}
		let attract_sound = AttractSound { on: self.sounds, engine_pitch: self.engine.0, engine_stick: self.engine.1 };
		let pal = self.pal;
		let (pixels, sprites) = (self.draw_pixels, self.capture_sprites);
		let head_frame = self.head.frame;
		let Some(replay) = self.replay.as_mut() else { return };
		replay.game.attract_sound = attract_sound;
		let mut to_keep = Vec::new();
		while replay.lines - 1 < target {
			let before = replay.lines;
			// the river only while far; settled `cover` frames before the line, so snapshots are
			// kept behind it too and running back from there is smooth
			if target - (replay.lines - 1) > SETTLE_FRAMES + cover {
				replay.skip(pal);
			} else {
				// draw only the frames that may reach the line
				let draw = replay.lines >= target;
				replay.step(pal, if draw { Some(&mut self.replay_live) } else { None }, pixels, sprites);
				if replay.frame % SNAPSHOT_FRAMES == 0 && replay.exact() && !self.snapshots.contains_key(&replay.frame) {
					to_keep.push(replay.clone());
				}
			}
			if replay.lines == before && replay.frame > head_frame + 4096 {
				break; // the river stopped
			}
		}
		for m in to_keep {
			self.keep_replay(m);
		}
	}

	/// Keeps the replay's state as a snapshot, so running back through this stretch is quick; of
	/// those, the ones farthest from the replay go first.
	fn keep_replay(&mut self, m: Machine<'r>) {
		let at = self.replay.as_ref().map_or(m.frame, |r| r.frame);
		self.snapshots.insert(m.frame, Snapshot { machine: m, cached: true });
		self.cached_count += 1;
		if self.cached_count <= REPLAY_SNAPSHOTS {
			return;
		}
		let farthest = self.snapshots.iter().filter(|(_, s)| s.cached).max_by_key(|(&f, _)| (f - at).abs()).map(|(&f, _)| f);
		if let Some(f) = farthest {
			if self.head.frame - f < RECENT_FRAMES {
				if let Some(s) = self.snapshots.get_mut(&f) {
					s.cached = false; // it belongs anyway
				}
			} else {
				self.snapshots.remove(&f);
			}
			self.cached_count -= 1;
		}
	}
}

/// Speed in original frames per real frame; negative = backwards.
const SPEEDS: [f64; 15] = [-16.0, -8.0, -4.0, -2.0, -1.0, -0.5, -0.25, 0.0, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0];
const NORMAL_SPEED: usize = 10;

fn main() {
	let mut startup = Startup::new(); // (-stats: how long starting takes)
	let args: Vec<String> = options(std::env::args().collect()); // -b, --bridge: -bridge
	if wants_help(&args) {
		show_text("River Raid river viewer", include_str!("../../../port/help/river_view.txt"));
		return;
	}
	let mut pal = false;
	let mut filter = Filter::Sharp;
	let mut sound = false;
	let mut stats = false; // -stats: the display's rate, frames and pictures a second, to the console
	let mut border = false;
	let mut pal_colours = true;
	let mut fullscreen = false;
	let mut model = PaletteModel::Altirra;
	let mut os_path: Option<String> = None;
	let mut shot_path: Option<String> = None;
	let mut shot_frame: i64 = 0;
	let mut gpu = true; // -render buffer|sprites: the river area by the GPU's sprites (the default) or into the pixels (G switches)
	let mut check_render: i64 = 0; // testing: -check_render N: N frames drawn both ways, compared
	let mut seed =
		(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1) & 0xFFFF_FFFF) as u32;
	let mut river_seed = 0u32;
	let mut start_bridge = 0i32;
	let num = |s: Option<&String>| -> i64 {
		let s = s.map(|s| s.as_str()).unwrap_or("0");
		if let Some(h) = s.strip_prefix("0x") {
			i64::from_str_radix(h, 16).unwrap_or(0)
		} else {
			s.parse().unwrap_or(0)
		}
	};
	let mut i = 1;
	while i < args.len() {
		let next = args.get(i + 1);
		match args[i].as_str() {
			"-pal" => {
				pal = true;
				pal_colours = true;
			}
			"-border" => border = true,
			"-sound" => sound = true,
			"-stats" => stats = true,
			"-fullscreen" => fullscreen = true,
			"-renderer" => {
				// SDL's render driver (direct3d11, direct3d12, vulkan, opengl, metal, gpu...): on a
				// machine with two GPUs direct3d12 and gpu take the high-performance one
				i += 1;
				if let Some(name) = args.get(i) {
					prefer_renderer(name);
				}
			}
			"-filter" => {
				i += 1;
				filter = match next.map(|s| s.as_str()) {
					Some("nearest") => Filter::Nearest,
					Some("linear") => Filter::Linear,
					_ => Filter::Sharp,
				}
			}
			"-colours" => {
				i += 1;
				pal_colours = next.map(|s| s.as_str()) == Some("pal");
			}
			"-palette" => {
				i += 1;
				model = if next.map(|s| s.as_str()) == Some("atari800") { PaletteModel::Atari800 } else { PaletteModel::Altirra };
			}
			"-os" => {
				i += 1;
				os_path = next.cloned();
			}
			"-random" => {
				i += 1;
				seed = num(next) as u32;
			}
			"-seed" => {
				i += 1;
				river_seed = num(next) as u32 & 0xFF_FFFF;
			}
			"-bridge" => {
				i += 1;
				start_bridge = num(next) as i32;
			}
			"-render" => {
				i += 1;
				gpu = next.map(|s| s.as_str()) != Some("buffer");
			}
			"-check_render" => {
				i += 1;
				check_render = num(next);
			}
			"-shot" => {
				// testing: -shot file.bmp:N saves frame N as BMP (.raw: the screen buffer) and quits
				i += 1;
				let spec = next.cloned().unwrap_or_default();
				match spec.rsplit_once(':') {
					Some((path, n)) => {
						shot_path = Some(path.into());
						shot_frame = n.parse().unwrap_or(0);
					}
					None => shot_path = Some(spec),
				}
			}
			_ => {}
		}
		i += 1;
	}

	if stats {
		let _ = attach_console();
	}
	let rom_path = find_rom(&args);
	let rom = Rom::load(&rom_path).unwrap_or_else(|| {
		fail(TITLE, &format!("Cannot read the ROM: {rom_path}\nPass the path to the River Raid cartridge image as the first argument."))
	});
	let os_font = match &os_path {
		Some(p) => load_os_font(p)
			.unwrap_or_else(|| fail(TITLE, &format!("Cannot read the OS font from {p} (expected a 10 KB or 16 KB OS ROM or a 1 KB font)"))),
		None => builtin_os_font(),
	};

	let sdl = sdl3::init().unwrap_or_else(|e| fail(TITLE, &e.to_string()));
	let video = sdl.video().unwrap_or_else(|e| fail(TITLE, &e.to_string()));
	startup.step("SDL_Init");
	let tv = tv_system(pal);
	let window = open_window(&video, "River Raid", view(border, pal), tv.pixel_aspect()).unwrap_or_else(|e| fail(TITLE, &e));
	startup.step("the window");
	// (a renderer that cannot be opened, as vulkan on macOS without MoltenVK: an error, as in C++)
	let mut canvas = sdl3::render::create_renderer(window, None).unwrap_or_else(|e| fail(TITLE, &format!("SDL_CreateRenderer: {e}")));
	startup.step("the renderer");
	set_vsync(&canvas);
	if fullscreen && shot_path.is_none() {
		let _ = canvas.window_mut().set_fullscreen(true);
	}
	let creator = canvas.texture_creator();
	let mut texture = creator
		.create_texture_streaming(
			sdl3::pixels::PixelFormat::from(sdl3::pixels::PixelFormatEnum::ARGB8888),
			VIEW_WIDTH as u32,
			VIEW_HEIGHT as u32,
		)
		.unwrap_or_else(|e| fail(TITLE, &e.to_string()));
	let mut sharp: Option<(Texture, u32, u32)> = None;
	let audio: Option<AudioStreamOwner> = if shot_path.is_none() {
		sdl.audio().ok().and_then(|a| {
			let spec = AudioSpec { freq: Some(SAMPLE_RATE), channels: Some(1), format: Some(AudioFormat::s16_sys()) };
			let s = a.default_playback_device().open_device_stream(Some(&spec)).ok()?;
			s.resume().ok()?;
			Some(s)
		})
	} else {
		None
	};
	startup.step("the picture's texture and the sound");
	startup.opened();
	let mouse = sdl.mouse();
	let mut pointer = Pointer::default();
	// kmsdrm (no desktop: the screen is the program's, and the window not flagged full screen)
	// shows SDL's own pointer, which the game does not use
	let no_desktop = video.current_video_driver() == "kmsdrm";
	if no_desktop {
		pointer.hide(&mouse);
	}

	let mut palette = make_palette(pal_colours, model);
	let mut attract = Attract::new(&rom, &os_font, pal, seed);
	attract.sounds = sound;
	// (the shots: the screen buffer with its river, its .raw too)
	attract.set_render(!gpu || check_render > 0 || shot_path.is_some(), gpu || check_render > 0);
	attract.set_river(river_seed, start_bridge);
	let mut screen = blank_screen();
	let mut pixels = vec![0u32; VIEW_WIDTH * VIEW_HEIGHT];
	let mut sprite_render = SpriteRender::new(&rom, build_charsets(&rom, &os_font), &creator);
	let mut speed = NORMAL_SPEED;
	let mut pending = 0.0f64; // original frames still to run
	let mut last_sample = 0i16; // the last sample played (pad_sound)
	let mut paused = false;
	let mut back: i64 = 0; // look-back in lines
	let mut last = Instant::now();
	let mut title = String::new();
	let mut last_pass = last;
	// whether the display's refreshes pace the loop
	let mut vsync = VsyncPacing::default();
	// -stats: once a second the frames run and the pictures shown, the time drawing takes
	let (mut stat_frames, mut stat_pictures, mut stat_present, mut stat_since) = (0u64, 0u64, Duration::ZERO, last);
	let mut events = sdl.event_pump().unwrap_or_else(|e| fail(TITLE, &e.to_string()));

	if check_render > 0 {
		// testing: N frames of the present (every 97th a moment looked back at), each drawn both
		// ways: the GPU's sprites against the screen buffer, pixel by pixel
		let mut differing = 0;
		for f in 1..=check_render {
			attract.frame(false, false);
			attract.audio.clear();
			let back = if f % 97 == 0 { (f / 3).min(attract.lines() - 1).max(0) } else { 0 };
			attract.draw(back, &mut screen, false);
			attract.audio.clear();
			show_screen(&screen, &palette, &mut pixels, &mut texture);
			let layers = if sprite_render.draw(
				&mut canvas,
				attract.shown_sprites(),
				attract.shown_status(),
				&palette,
				VIEW_LEFT as i32,
				VIEW_WIDTH as u32,
				VIEW_HEIGHT as u32,
			) {
				sprite_render.read(&mut canvas)
			} else {
				None
			};
			let Some(layers) = layers else {
				eprintln!("check_render: no render targets here");
				std::process::exit(1);
			};
			if let Some(i) = (0..layers.len()).find(|&i| layers[i] != pixels[i] & 0xFF_FFFF) {
				if differing < 10 {
					eprintln!(
						"frame {f}: first difference at x {}, y {}: sprites {:06X}, buffer {:06X}",
						i % VIEW_WIDTH,
						i / VIEW_WIDTH,
						layers[i],
						pixels[i] & 0xFF_FFFF
					);
				}
				differing += 1;
			}
		}
		println!("check_render: {check_render} frames, {differing} differ");
		std::process::exit(if differing > 0 { 1 } else { 0 });
	}
	if shot_path.is_some() {
		for _ in 0..shot_frame {
			attract.frame(false, true);
		}
	}

	// One pass: the events, the frames due, the sound, the picture. live: from the event watch
	// while the system holds the window (moving or resizing it on Windows, resizing on macOS),
	// so the picture follows the window and the viewer goes on: no new events, no waiting for a
	// frame. False: quit.
	let pass = std::cell::RefCell::new(|live: bool, evs: Vec<Event>| -> bool {
		pointer.watch(&mouse, canvas.window_mut(), view(border, pal), tv.pixel_aspect());
		for e in evs {
			match e {
				Event::Quit { .. } => return false,
				Event::MouseWheel { y, .. } => back += (y * 16.0) as i64,
				Event::MouseButtonDown { .. } => pointer.hide(&mouse),
				Event::MouseMotion { .. } => pointer.moved(&mouse),
				Event::Window { win_event: WindowEvent::Resized(..), .. } => {}
				Event::KeyDown { keycode: Some(k), keymod, .. } => {
					let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
					let alt = keymod.intersects(Mod::LALTMOD | Mod::RALTMOD);
					let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
					match k {
						Keycode::Space => paused = !paused,
						Keycode::L => {
							filter = match filter {
								Filter::Sharp => Filter::Nearest,
								Filter::Nearest => Filter::Linear,
								Filter::Linear => Filter::Sharp,
							}
						}
						Keycode::O => {
							border = !border;
							fit_height(canvas.window_mut(), view(border, pal), tv.pixel_aspect());
						}
						Keycode::M => attract.sounds = !attract.sounds,
						Keycode::G => {
							gpu = !gpu;
							attract.set_render(!gpu, gpu);
							attract.redraw(); // the moment shown drawn again the new way
						}
						Keycode::C => {
							pal_colours = !pal_colours;
							palette = make_palette(pal_colours, model);
						}
						Keycode::V => {
							model = if model == PaletteModel::Altirra { PaletteModel::Atari800 } else { PaletteModel::Altirra };
							palette = make_palette(pal_colours, model);
						}
						Keycode::Up => speed = (speed + 1).min(SPEEDS.len() - 1),
						Keycode::Down => speed = speed.saturating_sub(1),
						Keycode::PageUp => back += RIVER_ROWS as i64,
						Keycode::PageDown => back -= RIVER_ROWS as i64,
						Keycode::Backspace => {
							back = 0;
							speed = NORMAL_SPEED;
						}
						Keycode::Home => {
							// as Shift+B back to bridge 1
							back = attract.lines() - 1 - (attract.bridge_line(0) + BRIDGE_MARGIN);
							attract.jump_to(back);
						}
						Keycode::B => {
							// B / Shift+B: next / previous bridge; with Alt 10 bridges, with Ctrl 100. The bridge
							// line is shown a little above the bottom of the river area; Shift+B just after a
							// bridge goes to the one before it.
							let count = if ctrl {
								100
							} else if alt {
								10
							} else {
								1
							};
							let shown = attract.lines() - 1 - back - BRIDGE_MARGIN;
							if shift {
								let number = attract.bridge((shown - 64).max(0)) - (count - 1);
								back = attract.lines() - 1 - (attract.bridge_line(number) + BRIDGE_MARGIN);
								attract.jump_to(back);
							} else {
								let number = attract.bridge(shown.max(0)) + count;
								if attract.bridge_line(number) < 0 {
									attract.fly_to_bridge(number); // not generated yet
								}
								let line = attract.bridge_line(number);
								if line >= 0 {
									if attract.lines() - 1 < line + BRIDGE_MARGIN {
										attract.fly_to(line + BRIDGE_MARGIN);
									}
									back = attract.lines() - 1 - (line + BRIDGE_MARGIN);
								}
							}
						}
						Keycode::F1 => attract.sound_test(Sound::Explosion),
						Keycode::F2 => attract.sound_test(Sound::Fire),
						Keycode::F3 => attract.sound_test(Sound::Bonus),
						Keycode::F | Keycode::F11 => {
							let fs = canvas.window().fullscreen_state() != sdl3::video::FullscreenType::Off;
							let _ = canvas.window_mut().set_fullscreen(!fs);
						}
						Keycode::Return if alt => {
							let fs = canvas.window().fullscreen_state() != sdl3::video::FullscreenType::Off;
							let _ = canvas.window_mut().set_fullscreen(!fs);
						}
						// (no desktop: nothing else closes the viewer)
						Keycode::Escape if no_desktop => return false,
						Keycode::Escape => {
							let _ = canvas.window_mut().set_fullscreen(false);
						}
						_ => {}
					}
				}
				_ => {}
			}
		}

		let now = Instant::now();
		// a stall: one frame's time, not the frames missed in a burst; the sound queue (played out
		// meanwhile) topped up to 50 ms below
		let stalled = now - last > STALL && shot_path.is_none();
		let gap = (now - last).as_secs_f64();
		last = now;
		let v = SPEEDS[speed];
		// The pace of the game's own (pace_for): on a display whose rate is a multiple of the
		// Atari's, that rate divided by the multiple, so at x1 every frame stays on screen the same
		// number of refreshes, and the refreshes pace the loop where drawing waits for them.
		let pace = pace_for(refresh_rate(canvas.window()), tv.frame_rate());
		let dt = if stalled { 1.0 / pace.rate } else { gap };
		let vsync_paced = vsync.paced(&pace);
		let moving = if paused || shot_path.is_some() { 0.0 } else { v };
		if !vsync_paced && shot_path.is_none() && moving == 0.0 && !live {
			// paused or stopped, and no wait in present(): about one pass per frame
			let frame = Duration::from_secs_f64(1.0 / pace.rate);
			let spent = last_pass.elapsed();
			if spent < frame {
				std::thread::sleep(frame - spent);
			}
		}
		last_pass = Instant::now();
		if moving != 0.0 {
			// paced by the refreshes: the frames follow the whole refreshes that have come
			if vsync_paced {
				pending += v * vsync.refreshes(dt, refresh_rate(canvas.window())) as f64 / pace.refreshes_per_frame as f64;
			} else {
				pending += v * dt * pace.rate;
			}
			// sound: at x1 frame by frame; faster or slower, for the real time from the registers of
			// the frame shown (the engine follows the speed); backwards the same, after draw(),
			// which sets the registers of the frame shown, so it sounds played backwards
			let normal = v == 1.0;
			attract.set_engine(v.abs());
			if v > 0.0 && !normal {
				attract.play_for(dt);
			}
			if !vsync_paced && pending.abs() < 1.0 && !live {
				// No frame due yet and no wait in present() (a window on some systems, no vsync): wait
				// for it instead of drawing the same picture again, as the game does, so each frame is
				// drawn once, when it is due
				if v < 0.0 && back < attract.lines() - 1 {
					attract.play_for(dt);
				}
				std::thread::sleep(Duration::from_secs_f64((1.0 - pending.abs()) / (v.abs() * pace.rate)));
				return true;
			}
			while pending >= 1.0 {
				stat_frames += 1;
				if back > 0 {
					back -= 1; // replay lines already generated
				} else {
					attract.frame(false, normal);
				}
				pending -= 1.0;
			}
			while pending <= -1.0 {
				back += 1;
				pending += 1.0;
			}
		}
		back = back.clamp(0, (attract.lines() - 1).max(0));
		if attract.lines() > 0 && back == attract.lines() - 1 && v < 0.0 {
			pending = 0.0;
		}

		attract.draw(back, &mut screen, !paused && shot_path.is_none() && v == 1.0);
		if !paused && shot_path.is_none() && v < 0.0 && back < attract.lines() - 1 {
			attract.play_for(dt);
		}
		// the sound: what is queued dropped when it has grown long (higher speeds, a stall)
		if let Some(stream) = &audio {
			if stream.queued_bytes().unwrap_or(0) > 2 * SAMPLE_RATE / 5 {
				let _ = stream.clear();
			}
			let _ = stream.put_data_i16(&attract.audio);
			if let Some(&s) = attract.audio.last() {
				last_sample = s;
			}
			if stalled {
				pad_sound(stream, last_sample, SAMPLE_RATE as usize / 20);
			}
		}
		attract.audio.clear();

		if let Some(path) = &shot_path {
			if path.contains(".raw") {
				// the screen buffer: 240 rows of 384 colour codes
				let bytes: Vec<u8> = screen.iter().flatten().copied().collect();
				if let Err(e) = std::fs::write(path, bytes) {
					fail(TITLE, &format!("Cannot save {path}: {e}"));
				}
			} else {
				if !gpu {
					show_screen(&screen, &palette, &mut pixels, &mut texture);
				}
				let source = if gpu
					&& sprite_render.draw(
						&mut canvas,
						attract.shown_sprites(),
						attract.shown_status(),
						&palette,
						VIEW_LEFT as i32,
						VIEW_WIDTH as u32,
						VIEW_HEIGHT as u32,
					) {
					sprite_render.layers.as_mut().unwrap()
				} else {
					&mut texture
				};
				draw(&mut canvas, &creator, source, &mut sharp, filter, view(border, pal), tv.pixel_aspect());
				if let Err(e) = save_picture(&canvas, path) {
					fail(TITLE, &format!("Cannot save {path}: {e}"));
				}
			}
			return false;
		}
		// drawing and presenting, with the wait for a refresh wherever the system has it
		let t = Instant::now();
		if !gpu {
			show_screen(&screen, &palette, &mut pixels, &mut texture);
		}
		let mut source = &mut texture;
		if gpu {
			if sprite_render.draw(
				&mut canvas,
				attract.shown_sprites(),
				attract.shown_status(),
				&palette,
				VIEW_LEFT as i32,
				VIEW_WIDTH as u32,
				VIEW_HEIGHT as u32,
			) {
				source = sprite_render.layers.as_mut().unwrap();
			} else {
				gpu = false; // no render targets here
				attract.set_render(true, false);
			}
		}
		draw(&mut canvas, &creator, source, &mut sharp, filter, view(border, pal), tv.pixel_aspect());
		canvas.present();
		let present = t.elapsed();
		if stats {
			if let Some(line) = startup.shown(present) {
				eprintln!("{line}");
			}
		}
		let refresh = refresh_rate(canvas.window());
		vsync.drawn(present, refresh);
		stat_pictures += 1;
		stat_present += present;
		if stats && now - stat_since >= Duration::from_secs(1) {
			let sec = (now - stat_since).as_secs_f64();
			eprintln!(
				"display {refresh:.2} Hz, {}, render {}; {:.1} frames/s, {:.1} pictures/s, drawing (incl. vsync wait) {:.2} ms per picture",
				if vsync_paced { "paced by the refreshes" } else { "paced by the clock" },
				if gpu { "sprites" } else { "buffer" },
				stat_frames as f64 / sec,
				stat_pictures as f64 / sec,
				stat_present.as_secs_f64() * 1000.0 / stat_pictures.max(1) as f64
			);
			(stat_frames, stat_pictures, stat_present, stat_since) = (0, 0, Duration::ZERO, now);
		}

		// the newest bridge at the top of the screen or below it: the one on screen, or the one
		// last passed
		let shown = attract.lines() - 1 - back;
		let t = format!(
			"River Raid - bridge {} (level {}) - line {} - speed x{}{}{}{} - {}, {} colours, {}, {} scaling{}",
			attract.bridge(shown),
			attract.level(shown),
			shown,
			v,
			if back > 0 { " - looking back" } else { "" },
			if paused { " - paused" } else { "" },
			if attract.sounds { " - sound" } else { "" },
			if pal { "PAL machine (50 Hz)" } else { "NTSC machine (60 Hz)" },
			if pal_colours { "PAL" } else { "NTSC" },
			palette_name(model),
			filter_name(filter),
			if gpu { ", sprites on the GPU" } else { "" }
		);
		if t != title {
			let _ = canvas.window_mut().set_title(&t);
			title = t;
		}
		true
	});
	let _live_resize = on_live_resize(|| {
		// (not from within a pass)
		if let Ok(mut pass) = pass.try_borrow_mut() {
			pass(true, Vec::new());
		}
	});
	loop {
		let evs: Vec<Event> = events.poll_iter().collect();
		if !(pass.borrow_mut())(false, evs) {
			break;
		}
	}
}
