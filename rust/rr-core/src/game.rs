//! River Raid game frame: what the original does once per TV frame, around the river generator
//! (port/src/game.h; game.cpp, game_plane.cpp, game_players.cpp, game_reset.cpp, game_state.cpp;
//! the display's part, collide() and draw_river(), in display.rs). Each frame:
//!   1. prepare(): the sprites shown again, the tank and its shell gone below the screen, the panel;
//!   2. collide(): each object at its slot's y, the collisions as plain geometry;
//!   3. logic(): the main loop (A197): objects, the tank, the plane, the river scrolling;
//!   4. vbi(): the vertical blank (B2A5): sound driver, frame counter, colours.

use crate::console::Console;
use crate::fixed::{lo, Bcd};
use crate::match_::{Match, Points, Scoreboard};
use crate::objects::{move_objects, slotflag, Slot, NO_SLOT, SLOTS};
use crate::panel::{self, Panel};
use crate::plane::{Bullet, Plane, CRASHED, FLYING, LIFE_LOST, NO_PLANE, WAITING};
use crate::river::River;
use crate::river_draw::bank_colour;
use crate::river_gen::{BANK_SHADE, BRIDGE_BLOCK};
use crate::rom::{object, Rom};
use crate::sound::{self, AttractSound, PokeyRegs, SoundContext, Sounds};
use crate::status_bar::{panel_colours, Scroller, PANEL_BYTES};
use crate::world::{World, WorldState};

/// The edge's and the water's colours, the water's while a hit bridge flashes (all 0 while the
/// screen is cleared).
pub const COLOUR_EDGE: u8 = 0x20;
pub const COLOUR_WATER: u8 = 0x84;
pub const COLOUR_WATER_FLASH: u8 = 0x42;

/// Collision results of one frame: the slot of the object hit ($FF = none). $1A-$22.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Collisions {
	pub bullet_hit_bank: u8,
	pub plane_hit_bank: u8,
	pub bullet_hit_object: u8,
	pub plane_hit_object: u8,
	pub plane_hit_shell: u8,
	pub shell_hit_object: u8,
	pub tank_at_edge: u8,
	pub missile_hit_plane: u8,
	pub missile_hit_bank: u8,
}

impl Default for Collisions {
	fn default() -> Self {
		Collisions {
			bullet_hit_bank: 0xFF,
			plane_hit_bank: 0xFF,
			bullet_hit_object: 0xFF,
			plane_hit_object: 0xFF,
			plane_hit_shell: 0xFF,
			shell_hit_object: 0xFF,
			tank_at_edge: 0xFF,
			missile_hit_plane: 0xFF,
			missile_hit_bank: 0xFF,
		}
	}
}

/// Controls, as the original reads them every frame.
#[derive(Clone, Copy, Debug)]
pub struct Input {
	/// PORTA nibbles of joysticks 1 and 2: bit 0 up, 1 down, 2 left, 3 right; 0 = pressed
	pub stick: [u8; 2],
	pub trigger: [bool; 2],
	pub start: bool,
	pub select: bool,
	pub option: bool,
	/// any key of the keyboard (pause)
	pub key: bool,
}

impl Default for Input {
	fn default() -> Self {
		Input { stick: [0x0F, 0x0F], trigger: [false; 2], start: false, select: false, option: false, key: false }
	}
}

/// Each object's rows this frame, as collide() places them (draw_river draws them).
#[derive(Clone, Copy)]
pub struct ObjectRows {
	pub slot: i32,
	pub first: i32,
	pub top: i32,
	pub x: u8,
	pub size: u8,
	pub edge: bool,
	pub bridge: bool,
	pub cut_at_end: bool,
	pub count: i32,
	pub left: i32,
	pub right: i32,
	pub rows: [u8; ObjectRows::MAX_ROWS],
}

impl ObjectRows {
	pub const MAX_ROWS: usize = 0x80;
}

impl Default for ObjectRows {
	fn default() -> Self {
		ObjectRows {
			slot: 0,
			first: 0,
			top: 0,
			x: 0,
			size: 0,
			edge: false,
			bridge: false,
			cut_at_end: false,
			count: 0,
			left: 0,
			right: 0,
			rows: [0; Self::MAX_ROWS],
		}
	}
}

/// What a frame shows and plays below the river.
pub struct Output<'a> {
	pub panel: &'a Panel,
	pub fuel: u8,
	pub scroller: &'a Scroller,
	pub logo_x: u8,
	pub screen_off: bool,
	pub pokey: &'a PokeyRegs,
	/// the panel's colours this frame (panel_colours())
	pub panel_colours: [u8; 4],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Resume {
	#[default]
	None,
	NewGame,
	Respawn,
}

/// The river viewer's sound keys
#[derive(Clone, Copy)]
pub enum Sound {
	Explosion,
	Fire,
	Bonus,
}

/// The state's members that a reset sets back and a saved state keeps (eachState in C++).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct State {
	pub console: Console,
	pub matsh: Match,
	pub plane: Plane,
	pub bullet: Bullet,
	pub scroll_frac: u8,
	pub bridge_flash: u8,
	pub sound: Sounds,
	pub panel: Panel,
	pub scroller: Scroller,
	pub logo_shown: u8,
	pub colour_bank: u8,
	pub colour_edge: u8,
	pub colour_water: u8,
	pub pokey: PokeyRegs,
	pub hit: Collisions,
	pub sprites_shown: bool,
}

impl Default for State {
	fn default() -> Self {
		State {
			console: Console::default(),
			matsh: Match::default(),
			plane: Plane::default(),
			bullet: Bullet::default(),
			scroll_frac: 0,
			bridge_flash: 0,
			sound: Sounds::default(),
			panel: Panel::default(),
			scroller: Scroller::default(),
			logo_shown: 0,
			colour_bank: 0xD6,
			colour_edge: COLOUR_EDGE,
			colour_water: COLOUR_WATER,
			pokey: PokeyRegs::default(),
			hit: Collisions::default(),
			sprites_shown: false,
		}
	}
}

/// A saved state: only what the game cannot make again (Game::save).
#[derive(Clone, Debug)]
pub struct SavedState {
	state: State,
	world: WorldState,
	oldest: WorldState,
	lines: u16,
	resume: Resume,
	busy: i32,
	game_over_text: bool,
	pal: bool,
}

pub type Random<'a> = &'a mut dyn FnMut() -> u8;
/// Called after each new river line (Game::after_line).
pub type AfterLine<'r> = Box<dyn FnMut(&World) + 'r>;

pub struct Game<'r> {
	pub(crate) rom: &'r Rom,
	pub(crate) world: World,
	pub(crate) river: River,
	pub(crate) st: State,
	pub(crate) obj_rows: Vec<ObjectRows>,
	pal: bool,
	resume: Resume,
	busy: i32,
	game_over_text: bool,
	vbi_sees_before_game_over: bool,
	before_game_over: [u8; 3],
	/// Not in the original: the attract mode with sound
	pub attract_sound: AttractSound,
	/// Called after each new river line, if set.
	pub after_line: Option<AfterLine<'r>>,
}

/// What Game::skip_frame changes: the river and the counters (for the river viewer's anchors).
#[derive(Clone, Copy, Debug)]
pub struct SkipState {
	pub world: WorldState,
	pub frame_count: u8,
	pub attract_flags: u8,
	pub attract_timer: u8,
	pub scroll_frac: u8,
	pub logo_shown: u8,
	pub scroller: Scroller,
}

/// A copy of the game, all but after_line (a closure belongs to its owner): the river viewer's
/// snapshots (C++ copies Game whole, its std::function with it).
impl<'r> Clone for Game<'r> {
	fn clone(&self) -> Self {
		Game {
			rom: self.rom,
			world: self.world.clone(),
			river: self.river.clone(),
			st: self.st,
			obj_rows: self.obj_rows.clone(),
			pal: self.pal,
			resume: self.resume,
			busy: self.busy,
			game_over_text: self.game_over_text,
			vbi_sees_before_game_over: self.vbi_sees_before_game_over,
			before_game_over: self.before_game_over,
			attract_sound: self.attract_sound,
			after_line: None,
		}
	}
}

impl<'r> Game<'r> {
	pub fn skip_state(&self) -> SkipState {
		let c = &self.st.console;
		SkipState {
			world: self.world.state(),
			frame_count: c.frame_count,
			attract_flags: c.attract_flags,
			attract_timer: c.attract_timer,
			scroll_frac: self.st.scroll_frac,
			logo_shown: self.st.logo_shown,
			scroller: self.st.scroller,
		}
	}
	pub fn set_skip_state(&mut self, s: &SkipState) {
		self.world.set_state(&s.world);
		let c = &mut self.st.console;
		c.frame_count = s.frame_count;
		c.attract_flags = s.attract_flags;
		c.attract_timer = s.attract_timer;
		self.st.scroll_frac = s.scroll_frac;
		self.st.logo_shown = s.logo_shown;
		self.st.scroller = s.scroller;
	}

	pub fn new(rom: &'r Rom) -> Self {
		Game {
			rom,
			world: World::new(rom),
			river: River::default(),
			st: State::default(),
			obj_rows: Vec::new(),
			pal: false,
			resume: Resume::None,
			busy: 0,
			game_over_text: false,
			vbi_sees_before_game_over: false,
			before_game_over: [0; 3],
			attract_sound: AttractSound::default(),
			after_line: None,
		}
	}

	pub fn scroller_start_frame(pal: bool) -> i32 {
		if pal {
			9
		} else {
			11
		}
	}
	pub fn attract_start_frame(pal: bool) -> i32 {
		if pal {
			25
		} else {
			38
		}
	}
	pub fn set_river(&mut self, seed: u32, bridge: i32) {
		self.world.set_river(self.rom, seed, bridge);
	}

	// --- reading the state
	pub fn world(&self) -> &World {
		&self.world
	}
	pub fn river(&self) -> &River {
		&self.river
	}
	pub fn match_(&self) -> &Match {
		&self.st.matsh
	}
	pub fn plane(&self) -> &Plane {
		&self.st.plane
	}
	pub fn bullet(&self) -> &Bullet {
		&self.st.bullet
	}
	pub fn sound(&self) -> &Sounds {
		&self.st.sound
	}
	pub fn pokey(&self) -> &PokeyRegs {
		&self.st.pokey
	}
	pub fn hit(&self) -> &Collisions {
		&self.st.hit
	}
	pub fn panel(&self) -> &Panel {
		&self.st.panel
	}
	pub fn scroller(&self) -> &Scroller {
		&self.st.scroller
	}
	pub fn logo_shown(&self) -> u8 {
		self.st.logo_shown
	}
	pub fn console(&self) -> &Console {
		&self.st.console
	}
	pub fn scroll_frac(&self) -> u8 {
		self.st.scroll_frac
	}
	pub fn busy(&self) -> bool {
		self.busy > 0
	}
	pub fn attract(&self) -> bool {
		self.st.console.attract()
	}
	pub fn obj_rows(&self) -> &[ObjectRows] {
		&self.obj_rows
	}
	/// The banks', their edges' and the water's colours this frame.
	pub fn colour_bank(&self) -> u8 {
		self.st.colour_bank
	}
	pub fn colour_edge(&self) -> u8 {
		self.st.colour_edge
	}
	pub fn colour_water(&self) -> u8 {
		self.st.colour_water
	}
	/// Whether the plane, the tank and their shots are shown.
	pub fn sprites_shown(&self) -> bool {
		self.st.sprites_shown
	}
	pub fn output(&self) -> Output<'_> {
		Output {
			panel: &self.st.panel,
			fuel: self.st.plane.fuel,
			scroller: &self.st.scroller,
			logo_x: self.st.logo_shown,
			screen_off: self.st.console.screen_off(),
			pokey: &self.st.pokey,
			panel_colours: panel_colours(
				self.st.plane.state,
				self.st.console.attract_flags,
				self.st.console.frame_count,
				self.st.matsh.respawned,
				self.st.matsh.player,
			),
		}
	}
	pub fn keep_line_states(&mut self, keep: bool) {
		self.river.keep_line_states = keep;
	}
	pub fn stay_awake(&mut self) {
		self.st.console.idle_time = 0;
	}

	/// For the tools' ghost mode, from after_display: the plane is not hit this frame, its tank
	/// stays full, and it stays over the playfield.
	pub fn ghost(&mut self) {
		let h = &mut self.st.hit;
		h.plane_hit_bank = 0xFF;
		h.plane_hit_object = 0xFF;
		h.plane_hit_shell = 0xFF;
		h.missile_hit_plane = 0xFF;
		let p = &mut self.st.plane;
		p.fuel = 0xFF;
		p.x = p.x.clamp(33, 215);
	}

	pub fn play_sound(&mut self, s: Sound) {
		match s {
			Sound::Explosion => self.st.sound.explosion = 0x17,
			Sound::Fire => self.st.sound.fire = 0x0F,
			Sound::Bonus => self.st.sound.bonus = 0x40,
		}
	}

	fn scoreboard(&mut self) -> Scoreboard<'_> {
		let attract = self.st.console.attract();
		Scoreboard { m: &self.st.matsh, panel: &mut self.st.panel, attract }
	}

	// --- game.cpp

	/// A new river line goes above the others.
	fn push_line(&mut self) {
		self.river.push(self.rom, &mut self.world);
		if let Some(f) = self.after_line.as_mut() {
			f(&self.world);
		}
	}

	/// One frame. random() returns the next value read from POKEY RANDOM ($D20A);
	/// after_display is called right after collide(), e.g. to draw the frame.
	pub fn frame(&mut self, input: &Input, random: Random, after_display: &mut dyn FnMut(&mut Game<'r>)) {
		if self.busy > 0 {
			self.busy -= 1;
			if self.busy == 1 {
				self.st.console.screen_on = 1;
			}
			self.collide();
			after_display(self);
			if self.busy == 0 {
				self.finish_reset(input, random);
			}
			self.vbi(random);
			return;
		}
		self.prepare();
		self.collide();
		after_display(self);
		self.logic(input, random);
		self.vbi(random);
	}

	/// AE99-AF38, at the top of the frame.
	pub fn prepare(&mut self) {
		let objs = &mut self.world.objects;
		self.st.sprites_shown = true;
		if objs.tank.y >= 0xBC {
			objs.tank.kind = 0;
			objs.tank.y = 0;
		}
		objs.shell.colour = self.rom.shell_colour((self.st.console.frame_count >> 3) as i32);
		if objs.shell.y >= 0xBC {
			objs.shell.timer = 0xFF;
			objs.shell.frame = 0;
			objs.shell.y = 0;
		}
		if self.st.console.attract_timer == 0 {
			self.show_lives();
		}
		let player = self.st.matsh.player;
		let board = self.scoreboard().bridges();
		if player == 0 {
			board.score();
		} else {
			board.player2_score();
		}
	}

	pub fn logic(&mut self, input: &Input, random: Random) {
		self.main_loop(input, random);
	}

	fn finish_reset(&mut self, input: &Input, random: Random) {
		let r = self.resume;
		self.resume = Resume::None;
		if r == Resume::Respawn {
			self.finish_respawn();
			self.main_loop_end(input);
		} else if r == Resume::NewGame {
			self.set_up_game();
			if !self.attract() {
				self.show_lives();
				self.scoreboard().bridges().score();
			}
			self.main_loop(input, random);
		}
	}

	/// A197-A6EA
	fn main_loop(&mut self, input: &Input, random: Random) {
		if !self.st.console.keys(Self::active(input), input.key) {
			return;
		}
		self.wake_object(random);
		self.drive_tank();
		let moving = self.attract() || self.st.plane.flying();
		move_objects(&mut self.world.objects, self.world.gen.s.level, self.st.console.frame_count, moving, self.rom);
		if self.attract_timer_runs_out() {
			return;
		}
		self.read_stick(input);
		if self.update_plane(input) {
			return;
		}
		self.main_loop_end(input);
	}

	/// A5B7-A6EA
	fn main_loop_end(&mut self, input: &Input) {
		self.move_missile();
		self.move_shell();
		if self.console_keys(input) {
			return;
		}
		self.scroll();
	}

	/// A19E: any joystick, fire or console key
	fn active(input: &Input) -> bool {
		input.stick[0] != 0x0F
			|| input.stick[1] != 0x0F
			|| input.trigger[0]
			|| input.trigger[1]
			|| input.start
			|| input.select
			|| input.option
	}

	/// A1FF-A21A: every 16 frames a random slot wakes up.
	fn wake_object(&mut self, random: Random) {
		if self.st.console.frame_count & 0x0F != 0 {
			return;
		}
		let objs = &mut self.world.objects;
		let mut n = random() & 0x0F;
		if n as usize >= SLOTS {
			n = lo(n as i32 - 5);
		}
		if n != objs.entering_slot {
			objs.slot[n as usize].flags |= slotflag::AWAKE;
		}
	}

	/// A21B-A26B
	fn drive_tank(&mut self) {
		let moving = self.attract() || self.st.plane.flying();
		let at_edge = self.st.hit.tank_at_edge & 0x80 == 0;
		let bridge_hit = self.world.gen.s.bridge_hit != 0;
		let objs = &mut self.world.objects;
		objs.tank.drive(self.st.console.frame_count, &mut objs.shell, moving, at_edge, bridge_hit, self.rom);
	}

	/// A2F5
	fn attract_timer_runs_out(&mut self) -> bool {
		if !self.st.console.attract_timer_tick() || self.attract() {
			return false;
		}
		self.st.console.attract_flags |= 0x80;
		self.new_game();
		true
	}

	/// A312-A33E
	fn read_stick(&mut self, input: &Input) {
		let stick = (self.st.matsh.player & 1) as usize;
		let p = &mut self.st.plane;
		p.stick_prev = lo((p.stick as i32) << 4);
		p.stick = input.stick[stick] & 0x0F;
		if (p.stick != 0x0F || input.trigger[stick]) && p.state == WAITING {
			p.state = FLYING;
			p.speed = 0x40;
		}
	}

	/// A33F-A36D
	fn update_plane(&mut self, input: &Input) -> bool {
		let state = self.st.plane.state;
		if state & 0x80 != 0 {
			if state != NO_PLANE {
				let p = &mut self.st.plane;
				if lo(state as i32 + 1) & 7 == 0 && p.frame != 0 {
					p.frame -= 1;
				}
				p.state -= 1;
				if p.state & 0x80 == 0 && self.respawn_or_game_over() {
					return true;
				}
			}
		} else if state == FLYING {
			self.fly_plane(input);
		} else if state >= LIFE_LOST {
			if state == LIFE_LOST {
				self.st.sound.crash_pitch = 0x80;
				self.st.matsh.lives = lo(self.st.matsh.lives as i32 - 1);
			}
			self.st.plane.state -= 1;
		}
		false
	}

	/// A5B7-A606
	fn move_missile(&mut self) {
		let moving = self.attract() || self.st.plane.flying();
		let hit_bank = self.st.hit.missile_hit_bank & 0x80 == 0;
		let objs = &mut self.world.objects;
		let n = objs.shooter_slot as usize;
		let shooter: Option<Slot> = if n < SLOTS && (objs.slot[n].kind == object::SHOOTER || objs.slot[n].kind == object::SHOOTER + 1) {
			Some(objs.slot[n])
		} else {
			None
		};
		if objs.missile.step(shooter.as_ref(), moving, hit_bank) {
			self.st.sound.missile = 9;
		}
	}

	/// A607-A672
	fn move_shell(&mut self) {
		let objs = &mut self.world.objects;
		let tank = objs.tank;
		objs.shell.step(&tank, self.st.plane.state != 0, self.rom);
	}

	/// A673-A6DC
	fn console_keys(&mut self, input: &Input) -> bool {
		if input.start {
			self.st.sound.start_beep = 2;
			self.st.console.attract_flags = 0;
			self.st.console.attract_timer = 0;
			self.new_game();
			return true;
		}
		if self.st.console.select_repeat(input.select || input.option) {
			self.select_game();
		}
		false
	}

	/// A6DE-A70F
	fn scroll(&mut self) {
		if self.st.plane.state & 0x80 != 0 {
			if !self.attract() {
				return;
			}
			self.st.plane.speed = if self.st.matsh.game_number < 4 { 0x80 } else { 0xFE };
		} else if self.st.plane.state == WAITING {
			self.st.plane.frame = 9;
			return;
		}
		self.scroll_river();
	}

	/// A6FD-A70F
	fn scroll_river(&mut self) {
		for _ in 0..2 {
			if self.st.plane.speed < 0xFE {
				let sum = self.st.scroll_frac as i32 + self.st.plane.speed as i32;
				self.st.scroll_frac = lo(sum);
				if sum < 0x100 {
					continue;
				}
			}
			self.push_line();
		}
	}

	/// B2A5-B3F0: the vertical blank.
	pub fn vbi(&mut self, random: Random) {
		if self.vbi_sees_before_game_over {
			self.st.console.frame_count = self.before_game_over[0];
			self.st.plane.state = self.before_game_over[1];
			self.st.console.attract_timer = self.before_game_over[2];
		}
		self.sound_driver(random);
		self.st.console.count_frame();
		self.st.colour_water = COLOUR_WATER;
		if !self.st.console.paused() && self.st.bridge_flash != 0 {
			if self.st.bridge_flash & 1 != 0 {
				self.st.colour_water = COLOUR_WATER_FLASH;
			}
			self.st.bridge_flash -= 1;
		}
		self.st.colour_edge = COLOUR_EDGE;
		self.st.colour_bank = bank_colour(&self.world.gen.s, &self.world.objects);
		if self.st.console.screen_on == 0 {
			self.st.colour_bank = 0;
			self.st.colour_edge = 0;
			self.st.colour_water = 0;
		}
		self.st.logo_shown = self.st.scroller.logo_x;
		self.st.scroller.step(self.st.console.attract_timer != 0);
		if self.vbi_sees_before_game_over {
			self.vbi_sees_before_game_over = false;
			self.st.console.frame_count = 0xFF;
			self.st.plane.state = NO_PLANE;
			self.st.console.attract_timer = 0xFF;
		}
		if self.game_over_text {
			self.game_over_text = false;
			self.st.scroller.text_lo = 0x20;
		}
	}

	/// B2A5-B3D8: the sound driver.
	pub fn sound_driver(&mut self, random: Random) {
		let c = SoundContext {
			plane: &self.st.plane,
			paused: self.st.console.paused(),
			attract: self.st.console.attract(),
			shell_timer: self.world.objects.shell.timer,
			attract_sound: self.attract_sound,
		};
		self.st.sound.drive(&mut self.st.pokey, &c, random, self.rom);
	}

	/// One frame of the river only, for jumping ahead in the attract mode.
	pub fn skip_frame(&mut self) {
		let objs = &mut self.world.objects;
		if objs.tank.y >= 0xBC {
			objs.tank.kind = 0;
			objs.tank.y = 0;
		}
		if objs.shell.y >= 0xBC {
			objs.shell.timer = 0xFF;
			objs.shell.frame = 0;
			objs.shell.y = 0;
		}
		self.st.console.attract_timer_tick();
		self.scroll_river();
		self.st.console.count_frame();
		self.st.colour_bank = bank_colour(&self.world.gen.s, &self.world.objects);
		self.st.logo_shown = self.st.scroller.logo_x;
		self.st.scroller.step(self.st.console.attract_timer != 0);
	}

	// --- game_plane.cpp

	/// A3E9-A5B4: the plane is flying.
	fn fly_plane(&mut self, input: &Input) {
		let touched = self.st.hit.plane_hit_object;
		if touched & 0x80 == 0 {
			let kind = self.world.objects.slot[touched as usize].kind;
			if kind >= object::JET {
				if kind <= object::BRIDGE {
					if kind == object::BRIDGE {
						self.world.gen.s.bridge_hit = lo(self.world.gen.s.bridge_hit as i32 + 1);
					}
					self.crash(sound::CRASH, 0x1F);
					self.explode(touched as usize, object::RAMMED);
					return;
				}
				let event = if self.st.plane.refuel() { sound::TANK_FULL } else { sound::REFUEL };
				if event != self.st.sound.event {
					self.st.sound.event = event;
					self.st.sound.event_time = 8;
				}
			}
		}
		let shell_exploding = self.world.objects.shell.timer >= 0x11;
		let h = self.st.hit;
		if (h.plane_hit_shell & 0x80 == 0 && shell_exploding) || h.missile_hit_plane & 0x80 == 0 || h.plane_hit_bank & 0x80 == 0 {
			self.crash(sound::CRASH, 0x1F);
			return;
		}
		if !self.st.plane.burn_fuel() {
			self.crash(sound::OUT_OF_FUEL, 0x23);
			return;
		}
		self.st.plane.steer();
		self.st.plane.change_speed();
		let shot = h.bullet_hit_object;
		if shot & 0x80 == 0 && self.world.objects.slot[shot as usize].kind >= object::JET {
			self.explode(shot as usize, object::SHOT);
			return;
		}
		let shelled = h.shell_hit_object;
		if shelled & 0x80 == 0 && shell_exploding && self.world.objects.slot[shelled as usize].kind >= object::HELICOPTER {
			self.world.objects.slot[shelled as usize].kind = object::SHOT;
			self.st.sound.explosion = 0x17;
		}
		if h.bullet_hit_bank & 0x80 == 0 {
			self.move_bullet(1);
		} else if self.st.bullet.y >= 0x1C {
			self.move_bullet(self.st.bullet.y as i32 - 6);
		} else if input.trigger[(self.st.matsh.player & 1) as usize] {
			self.st.sound.fire = 0x0F;
			self.move_bullet(0xA9);
		} else {
			self.move_bullet(1);
		}
	}

	/// A4E0-A589: the object in slot n explodes; points.
	fn explode(&mut self, n: usize, kind: u8) {
		let objs = &mut self.world.objects;
		let s = &mut self.world.gen.s;
		let obj = objs.slot[n];
		objs.slot[n].kind = kind;
		let mut ty = obj.ty;
		self.st.sound.explosion = 0x17;
		if ty == object::BRIDGE {
			self.st.bridge_flash = 0x17;
			self.st.matsh.bridges.add(0, 1);
			s.bridge_hit = lo(s.bridge_hit as i32 + 1);
			if lo(obj.x as i32 - 8) < objs.tank.x && lo(obj.x as i32 + 0x1F) >= objs.tank.x {
				objs.tank.kind |= 0x80;
				self.st.sound.explosion = 0x37;
				ty = object::BRIDGE_WITH_TANK;
			} else if self.st.matsh.bridges.d[0] != 0 || self.st.matsh.bridges.d[1] >= 5 {
				let near = if objs.tank.kind < 6 {
					lo(obj.x as i32 - objs.tank.x as i32) < 0x29
				} else {
					lo(objs.tank.x as i32 - obj.x as i32) < 0x41
				};
				if near {
					objs.shell.timer = lo(objs.shell.timer as i32 + 1);
				}
			}
		}
		let points = self.st.matsh.add_points(self.rom.points(ty));
		if points == Points::GameEnds {
			self.crash(sound::CRASH, 0x1F);
			return;
		}
		if points == Points::BonusLife {
			self.st.sound.bonus = 0x40;
		}
		self.move_bullet(1);
	}

	/// sub $B1C0: the plane crashes, with an event sound of this length.
	fn crash(&mut self, event: u8, length: u8) {
		self.st.sound.event_time = length;
		self.st.sound.event = event;
		let s = self.world.gen.s;
		if (self.world.objects.slot[SLOTS - 1].flags ^ s.block_flags) & BANK_SHADE != 0 {
			if s.bridge_hit != 0 {
				if s.block_flags & BRIDGE_BLOCK != 0 {
					self.world.gen.section_checkpoint();
				}
			} else if s.block_flags & BRIDGE_BLOCK == 0 {
				let mut level = lo(s.level as i32 - 1);
				if level == 0x4E {
					level = 0x50;
				}
				let g = &mut self.world.gen.s;
				g.level = level;
				g.checkpoint = g.prev_checkpoint;
			}
		}
		self.st.plane.frame = 6;
		self.st.plane.state = CRASHED;
		self.st.console.attract_timer = 0;
		self.remove_plane_things();
	}

	/// sub $B21A: no plane (game over or attract mode).
	fn game_over_screen(&mut self) {
		self.st.console.frame_count = 0xFF;
		self.st.plane.state = NO_PLANE;
		self.st.console.attract_timer = 0xFF;
		self.remove_plane_things();
	}

	/// B204-B220
	fn remove_plane_things(&mut self) {
		self.st.bullet.remove();
		self.world.objects.shooter_slot = NO_SLOT;
	}

	/// A5AA-A5B4
	fn move_bullet(&mut self, y: i32) {
		self.st.bullet.move_to(y);
	}

	// --- game_players.cpp

	/// sub $AF80
	fn set_up_game(&mut self) {
		let attract = self.attract();
		self.st.matsh.set_up(&mut self.world.gen, &mut self.st.panel, attract);
	}

	/// A699-A6DC
	fn select_game(&mut self) {
		self.st.matsh.select_next(&mut self.st.panel);
		self.st.console.idle_time = 0;
		self.st.console.attract_flags = 0;
		self.st.sound.start_beep = 2;
		self.st.sound.missile = 0;
		self.world.objects.shell.timer = 0xFF;
		self.set_up_game();
		self.show_lives();
		self.game_over_screen();
		self.st.console.attract_timer = 0x25;
		self.st.console.select_delay = 0x1E;
	}

	/// sub $AF5B
	fn show_lives(&mut self) {
		let bonus = self.st.sound.bonus;
		self.scoreboard().lives(bonus);
	}

	// --- game_reset.cpp

	/// The attract mode right after power-on, at the frame its river starts.
	pub fn start_attract(&mut self, pal: bool) {
		self.pal = pal;
		self.world.gen.s = Default::default();
		self.world.start_game(self.rom, 1, pal);
		self.reset_state();
		self.river.clear();
		for i in 0..PANEL_BYTES {
			self.st.panel.chars[i] = self.rom.panel_text(i as i32);
		}
		self.st.console.attract_flags = 0x80;
		self.set_up_game();
		self.st.bullet.y = 1;
		self.st.matsh.lives = 4;
		self.st.matsh.other.lives = 4;
		self.st.matsh.respawned = 1;
		let c = &mut self.st.console;
		c.power_on_done = 1;
		c.screen_on = 1;
		c.attract_flags = 0x81;
		c.attract_timer = 0xFF;
		let p = &mut self.st.plane;
		p.state = NO_PLANE;
		p.speed = 0x80;
		p.fuel = 0xFF;
		p.fuel_frac = 0xFF;
		p.x = 0x7C;
		self.st.colour_bank = bank_colour(&self.world.gen.s, &self.world.objects);
		self.st.scroller = Scroller::default();
		for _ in Self::scroller_start_frame(pal)..=Self::attract_start_frame(pal) {
			self.st.logo_shown = self.st.scroller.logo_x;
			self.st.scroller.step(true);
		}
		self.push_line();
	}

	/// A688-A17E: a new game (START), or the attract mode's river starting.
	fn new_game(&mut self) {
		self.st.matsh.player = self.st.matsh.game_number & 1;
		self.st.matsh.respawned = 0;
		let s = &mut self.st.sound;
		s.event = 0;
		s.event_time = 0;
		s.explosion = 0;
		s.fire = 0;
		s.bonus = 0;
		s.missile = 0;
		self.reset(true);
		self.resume = Resume::NewGame;
	}

	/// sub $B0F1: reset of the river and the objects.
	fn reset(&mut self, full: bool) {
		let rom = self.rom;
		let table = |addr: i32| rom.reset_value(addr - 0x4D);
		if full {
			self.world.gen.s.level = table(0x60);
		}
		self.world.restore_checkpoint(rom);
		self.st.bullet.y = table(0x56);
		let p = &mut self.st.plane;
		p.x = table(0x57);
		p.x_frac = table(0x58);
		p.speed = table(0x59);
		p.fuel = table(0x5B);
		p.fuel_frac = table(0x5C);
		p.frame = table(0x5E);
		if full {
			let m = &mut self.st.matsh;
			m.bridges = Bcd::new([table(0x61), table(0x62)]);
			m.score = Bcd::new([table(0x63), table(0x64), table(0x65)]);
			self.world.gen.s.checkpoint = std::array::from_fn(|i| table(0x66 + i as i32));
			m.lives = table(0x6A);
			m.other.level = table(0x6B);
			m.other.bridges = Bcd::new([table(0x6C), table(0x6D)]);
			m.other.score = Bcd::new([table(0x6E), table(0x6F), table(0x70)]);
			m.other.checkpoint = std::array::from_fn(|i| table(0x71 + i as i32));
			m.other.lives = table(0x75);
			self.st.plane.state = table(0x76);
		}
		self.st.plane.accel = 0;
		self.st.scroll_frac = 0;
		self.st.bridge_flash = 0;
		let sh = &mut self.world.objects.shell;
		sh.frame = 0;
		sh.x = 0;
		sh.x_frac = 0;
		self.st.sound.crash_pitch = 0;
		self.st.sprites_shown = false;
		self.river.clear();
		self.st.console.screen_on = 0;
		self.busy = if self.pal { 8 } else { 13 };
	}

	/// A36E-A3B6: the explosion is over: the next player, the next plane, or game over.
	fn respawn_or_game_over(&mut self) -> bool {
		if self.st.matsh.other.lives != 0 {
			self.st.matsh.swap_players(&mut self.world.gen.s);
		}
		self.st.matsh.respawned = 1;
		if self.st.matsh.lives != 0 {
			self.reset(false);
			self.resume = Resume::Respawn;
			return true;
		}
		self.st.matsh.update_high_score(false);
		self.st.matsh.update_high_score(true);
		if self.st.matsh.two_players() {
			if self.st.matsh.player != 0 {
				self.st.matsh.swap_players(&mut self.world.gen.s);
			}
			for i in 0..4 {
				self.st.panel.chars[panel::LIVES + i] = self.rom.player_two_text(i as i32) ^ 0xC0;
			}
			self.scoreboard().other_bridges();
		} else {
			self.scoreboard().high_score();
		}
		if self.pal {
			self.vbi_sees_before_game_over = true;
			self.before_game_over = [self.st.console.frame_count, self.st.plane.state, self.st.console.attract_timer];
		}
		self.game_over_screen();
		self.game_over_text = true;
		false
	}

	/// A3C1-A3E3
	fn finish_respawn(&mut self) {
		let s = &mut self.world.gen.s;
		s.rnd_a = s.checkpoint[0];
		s.rnd_b = s.checkpoint[1];
		s.rnd_c = s.checkpoint[2];
		s.bank = s.checkpoint[3];
		self.st.plane.x = lo(s.bank as i32 + 0x26 + s.island_width as i32);
		if self.attract() {
			self.game_over_screen();
		}
	}

	/// A000-A17C: power-on.
	pub fn power_on(&mut self, pal: bool) {
		self.pal = pal;
		self.world.gen.s = Default::default();
		self.world.gen.s.depot_level_limit = if pal { 0x2F } else { 0x2E };
		self.reset_state();
		self.river.clear();
		for i in 0..PANEL_BYTES {
			self.st.panel.chars[i] = self.rom.panel_text(i as i32);
		}
		self.reset(true);
		self.set_up_game();
		self.st.console.power_on_done = 1;
		self.st.console.attract_timer = 1;
		self.st.plane.state = NO_PLANE;
	}

	// --- game_state.cpp

	fn reset_state(&mut self) {
		self.st = State::default();
	}

	/// A saved state (needs keep_line_states).
	pub fn save(&self) -> SavedState {
		SavedState {
			state: self.st,
			world: self.world.state(),
			oldest: if self.river.lines.is_empty() { WorldState::default() } else { *self.river.line_states.back() },
			lines: self.river.lines.len() as u16,
			resume: self.resume,
			busy: self.busy,
			game_over_text: self.game_over_text,
			pal: self.pal,
		}
	}
	pub fn load(&mut self, s: &SavedState) {
		self.st = s.state;
		self.world.set_state(&s.world);
		self.resume = s.resume;
		self.busy = s.busy;
		self.game_over_text = s.game_over_text;
		self.pal = s.pal;
		let world = self.world.clone();
		self.river.rebuild(self.rom, world, &s.oldest, s.lines as i32);
	}
}
