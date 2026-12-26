// River Raid (Activision, 1982, Atari 8-bit), the game, C++ port (window, sound and input through
// SDL: sdl/host.h).
//
// usage (river_raid -help prints it with the keys: help/river_raid.txt):
// river_raid [rom] [-os file] [-pal] [-colours ntsc|pal] [-palette altirra|atari800] [-border] [-filter sharp|nearest|linear] [-renderer NAME] [-fullscreen] [-fullscreen_exclusive] [-stats] [-nosound] [-seed N] [-bridge N] [-random N]
//   rom: the cartridge image; by default rom/River_Raid.rom is looked for in the current
//   folder and up to three folders above it.
//   -os file: an Atari OS ROM (10 KB or 16 KB) or its 1 KB font, for Atari's own letters;
//   without it the AltirraOS font is used (os_font.h).
//   -pal: a PAL machine (Europe): 49.86 frames per second instead of 59.92 (the game about 17%
//   slower), its panel layout, sound clock and fuel depot odds, and PAL colours (src/tv.h)
//   -seed N: another river (and objects): game 1's river starts from generator state N
//            (1..16777215); games 3-8 start at its bridges 5, 20, 50; difficulty grows as usual
//   -bridge N: every game starts at bridge N (1..99999) of the river, at that bridge's level;
//            past 9999 the bridge counter shows its last 4 digits, as the original's goes round
//   -random N: start of POKEY's random counter (otherwise taken from the clock, as on the real
//   machine, where it depends on the moment of power-on).
//   -border: show the whole frame with its black border, not just the game's picture
//   -filter: how the picture is scaled to the window: sharp (default: whole-number scale, then
//   smoothly to fit), nearest (blocky, pixels of slightly uneven size) or linear (blurred)
//   -renderer NAME: SDL's render driver (direct3d11, direct3d12, vulkan, opengl, metal, gpu,
//   software...; -stats shows the one in use). On a machine with two GPUs direct3d12 and gpu
//   take the high-performance one, direct3d11 (Windows' default) the first Windows lists.
//   -fullscreen: start in full screen (F switches)
//   -fullscreen_exclusive: full screen switches the display to 60 Hz (PAL: 50) or a multiple of
//   it, the one nearest the desktop's rate, at the desktop's resolution, where it has such a
//   mode; otherwise full screen is the desktop as it is
//
// The whole game runs as the original does (src/game.cpp): after power-on the attract mode
// flies over the river; START begins a game, SELECT (or OPTION) chooses games 1-8 (even
// numbers are two-player games, the players taking turns; 3-4, 5-6, 7-8 start at bridges 5,
// 20 and 50); any key of the Atari keyboard pauses.
//
// Controls (keyboard drives both joysticks, so one person can also play a two-player game):
//   arrows or W A S D        joystick: left/right steer, up faster, down slower
//   Left/Right Ctrl, Z, X     fire
//   F4 or Enter               START
//   F3                        SELECT
//   F2                        OPTION
//   Space                     a key of the Atari keyboard: pause
//   F, F11 or Alt+Enter       full screen
//   C / V                     NTSC / PAL colours; Altirra / atari800 colour model
//   O                         the game's picture only / the whole frame with its border
//   P                         another machine, NTSC / PAL: switched on again (as -pal)
//   L                         scaling: sharp / nearest / linear
//   F7 / F8                   save the game's state / go back to it (in memory, until quitting)
//   Esc                       leave full screen
// A mouse click or going full screen hides the mouse pointer until the mouse moves. Closing the window (or Alt+F4,
// Cmd+Q) quits.
// Gamepads: the first one is joystick 1 (and 2 while there is no second), the second one
// joystick 2. D-pad or left stick: joystick; A, B, Y or the right trigger: fire; X: the key
// that pauses; Start: START; Back: SELECT; RB / LB: save the state / go back to it (as F7 / F8);
// LT: the next scaling (as L); Back and Start together: the other machine (as P).
// The left stick goes by its angle (see AnalogStick).
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <ctime>
#include <optional>
#include <string>
#include <vector>

#include "game.h"
#include "os_font.h"
#include "pokey_random.h"
#include "pokey_sound.h"
#include "status_bar.h"

#include "host.h"
#include "host_main.h"
#include "river_raid_help.h"
#include "sprite_render.h"

namespace {

// Part of the 384 x 240 screen buffer shown in the window: everything that is ever drawn.
constexpr int kViewLeft = 4, kViewWidth = 376;
constexpr int kViewTop = 0, kViewHeight = rr::kScreenHeight;
constexpr int kScale = 6;               // initial window scale (less if the screen is smaller)

// Frames of the game per second, and how many display refreshes show one frame. On a display
// whose refresh rate is a multiple of the Atari's (60, 120 Hz... for NTSC's 59.92; 50, 100 Hz...
// for PAL's 49.86) the game runs at exactly that rate divided by the multiple, so that every
// frame stays on screen the same number of refreshes (at 59.92 against 60 Hz, one frame in 750
// would be shown twice); otherwise at the Atari's own rate (frameRate).
constexpr int kSampleRate = 48000;
constexpr uint64_t kStallNs = 100000000;   // a pass this late: a stall, not caught up

// The Atari with the River Raid cartridge: the game, its random counter and sound chip, and
// the picture it produces.
class Atari {
public:
	Atari(const rr::Rom &rom, const uint8_t osFont[rr::kOsFontBytes], bool pal, uint32_t seed)
		: rom_(rom), game_(rom), pal_(pal), tv_(rr::tvSystem(pal)), random_(seed, tv_), pokey_(kSampleRate, tv_.clock),
		charsets_(rr::buildCharsets(rom, osFont)), sprites_(rom) {
		game_.keepLineStates(true);   // for small saved states
		rr::initialPanel(rom, powerOnPanel_);
		std::memset(screen_, 0, sizeof screen_);
		game_.afterDisplay = [this] {
			if (drawPixels_) {
				std::memset(screen_, 0, size_t(rr::kRiverTop + rr::kRiverRows) * rr::kRowWidth);
				game_.drawRiver(screen_);
			}
			if (captureSprites_) sprites_.capture(game_, spriteFrame_);
		};
	}

	// How the river area is drawn: into the screen buffer (drawRiver), and/or as what the
	// GPU's sprites draw (spriteFrame(), sdl/sprite_render.h); both for the checks.
	void setRender(bool pixels, bool sprites) {
		drawPixels_ = pixels;
		captureSprites_ = sprites;
	}
	const host::SpriteRender::Frame &spriteFrame() const { return spriteFrame_; }
	const host::SpriteRender::Status &status() const { return status_; }
	void setSound(bool on) { sound_ = on; }

	// One frame (1/60 s, 1/50 s on PAL) of the machine.
	void frame(const rr::Input &input) {
		frame_++;
		const long gameStart = rr::Game::attractStartFrame(pal_);
		if (frame_ < gameStart) {
			// power-on: memory cleared, the attract mode about to start; only the scrolling
			// line moves (from frame 11, 9 on PAL)
			powerOnLogo_ = powerOnScroller_.logoX;
			if (frame_ >= rr::Game::scrollerStartFrame(pal_)) powerOnScroller_.step(true);
			statusBar(powerOnPanel_, 0xFF, powerOnScroller_, powerOnLogo_);
		} else {
			if (frame_ == gameStart) {
				game_.startAttract(pal_);
			} else {
				// RANDOM is read in the main loop around scanline 192 (A205; 191, earlier in the
				// line, on PAL) and in the VBI (249)
				int reads = 0;
				game_.frame(input, [this, &reads] {
					return reads++ ? random_.read(249, 13) : pal_ ? random_.read(191, 24) : random_.read(192, 13);
				});
			}
			const rr::Game::Output out = game_.output();
			if (out.screenOff) {
				std::memset(screen_, 0, sizeof screen_);   // screen off after a long time unused
				spriteFrame_.valid = false;
				status_.valid = false;
			} else {
				statusBar(out.panel.chars, out.fuel, out.scroller, out.logoX, out.panelColours);
			}
		}
		random_.nextFrame();
		// sound: the registers the VBI set at the end of the previous frame play for one frame
		// (none made with -nosound)
		if (sound_) pokey_.run(tv_.cyclesPerFrame(), audio_);
		for (int c = 0; c < 4; c++) {
			pokey_.write(2 * c, game_.pokey().audf[c]);
			pokey_.write(2 * c + 1, game_.pokey().audc[c]);
		}
	}

	const uint8_t (*screen() const)[rr::kScreenWidth] { return screen_; }
	std::vector<int16_t> &audio() { return audio_; }
	void setSoundRate(double rate) { pokey_.setSampleRate(rate); }
	const rr::Game &state() const { return game_; }

	void setRiver(uint32_t seed, int bridge) { game_.setRiver(seed, bridge); }

	// Saved state (F7 / F8): the whole machine, in memory: the game's own (Game::save, only what
	// it cannot make again), POKEY's random counter and sound, the power-on screen's scrolling
	// line. The picture is drawn again by the next frame.
	void saveState() { saved_.emplace(*this); }
	size_t savedBytes() const { return saved_ ? sizeof(Saved) - sizeof(std::vector<uint8_t>) + saved_->game.size() : 0; }
	bool loadState() {
		if (!saved_) return false;
		game_.load(saved_->game);
		random_ = saved_->random;
		pokey_ = saved_->pokey;
		powerOnScroller_ = saved_->powerOnScroller;
		powerOnLogo_ = saved_->powerOnLogo;
		frame_ = saved_->frame;
		spriteFrame_.valid = false;   // (drawn again by the next frame)
		status_.valid = false;
		return true;
	}

private:
	const rr::Rom &rom_;
	rr::Game game_;
	bool pal_;
	rr::TvSystem tv_;
	rr::PokeyRandom random_;
	rr::PokeySound pokey_;
	rr::Charsets charsets_;
	uint8_t powerOnPanel_[rr::kPanelBytes];
	rr::Scroller powerOnScroller_;
	uint8_t powerOnLogo_ = 0;
	long frame_ = 0;
	uint8_t screen_[rr::kScreenHeight][rr::kScreenWidth];
	host::SpriteRender sprites_;   // (its capture() only: the textures are main's)
	host::SpriteRender::Frame spriteFrame_;
	host::SpriteRender::Status status_;   // what drawStatusBar() draws, for the GPU's sprites
	bool sound_ = true;

	// The rows below the river: into the screen buffer, and/or captured for the GPU's sprites.
	void statusBar(const uint8_t panel[rr::kPanelBytes], uint8_t fuel, const rr::Scroller &scroller, uint8_t logoX,
			const uint8_t colours[4] = rr::kPanelColours) {
		if (drawPixels_) rr::drawStatusBar(rom_, charsets_, panel, fuel, scroller, logoX, screen_, pal_, colours);
		if (captureSprites_) host::SpriteRender::capture(charsets_, panel, fuel, scroller, logoX, pal_, status_, colours);
	}
	bool drawPixels_ = true, captureSprites_ = false;
	std::vector<int16_t> audio_;
	struct Saved {
		std::vector<uint8_t> game;
		rr::PokeyRandom random;
		rr::PokeySound pokey;
		rr::Scroller powerOnScroller;
		uint8_t powerOnLogo;
		long frame;
		explicit Saved(const Atari &a)
			: game(a.game_.save()), random(a.random_), pokey(a.pokey_), powerOnScroller(a.powerOnScroller_),
			  powerOnLogo(a.powerOnLogo_), frame(a.frame_) {}
	};
	std::optional<Saved> saved_;
};

// A gamepad's left stick as the Atari's digital joystick. The direction comes from the stick's
// angle: up, left and right get 60 degrees each, down 42, the diagonals the rest (30 each, 39 the
// two down the sides), so pulling back to slow down with the stick a little to one side stays
// straight back, yet turning while slowing down is not far from it. Up and down count once the stick
// is out past kOn, left and right (which turn the plane at once) only further out, past kOnSide;
// each until the stick is back inside kOff / kOffSide.
class AnalogStick {
public:
	static constexpr float kOn = 0.30f, kOff = 0.22f, kOnSide = 0.55f, kOffSide = 0.45f;
	// The joystick (PORTA bits, 0 = pressed) for the stick at x, y (-1..1, y down).
	uint8_t read(float x, float y) {
		const float r = std::sqrt(x * x + y * y);
		uint8_t bits = 0x0F;
		if (r >= ((last_ & 0x03) != 0x03 ? kOff : kOn) || r >= ((last_ & 0x0C) != 0x0C ? kOffSide : kOnSide)) {
			// the angle from the right, counter-clockwise (y points down), 0..360
			float a = std::atan2(-y, x) * 57.29578f;
			if (a < 0) a += 360;
			// 8 sectors, each up to its upper edge: right (from -30), up-right, up, up-left, left,
			// down-left, down (270 +-21), down-right
			static const float kEdge[8] = {30, 60, 120, 150, 210, 249, 291, 330};
			static const uint8_t kDirs[8] = {0x07, 0x06, 0x0E, 0x0A, 0x0B, 0x09, 0x0D, 0x05};
			const float from = a >= kEdge[7] ? a - 360 : a;   // right reaches down to -30
			for (int k = 0; k < 8; k++)
				if (from < kEdge[k]) { bits = kDirs[k]; break; }
			// each part only past its own threshold
			if (r < ((last_ & 0x03) != 0x03 ? kOff : kOn)) bits |= 0x03;
			if (r < ((last_ & 0x0C) != 0x0C ? kOffSide : kOnSide)) bits |= 0x0C;
		}
		last_ = bits;
		return bits;
	}

private:
	uint8_t last_ = 0x0F;   // the last result: which parts are on, for the hysteresis
};

// Joystick and console keys from the keyboard and up to two gamepads.
// padConsole false: the gamepads' Start and Back are left out (after switching the machine with
// both, until they are let go).
rr::Input readControls(const host::Host &h, AnalogStick sticks[2], bool padConsole) {
	using host::Key;
	rr::Input in;
	uint8_t keys = 0x0F;   // PORTA bits: 0 up, 1 down, 2 left, 3 right; 0 = pressed
	if (h.keyHeld(Key::Up) || h.keyHeld(Key::W)) keys &= ~1;
	if (h.keyHeld(Key::Down) || h.keyHeld(Key::S)) keys &= ~2;
	if (h.keyHeld(Key::Left) || h.keyHeld(Key::A)) keys &= ~4;
	if (h.keyHeld(Key::Right) || h.keyHeld(Key::D)) keys &= ~8;
	const bool keyFire = h.keyHeld(Key::LeftCtrl) || h.keyHeld(Key::RightCtrl) || h.keyHeld(Key::Z) || h.keyHeld(Key::X);
	for (int j = 0; j < 2; j++) {
		in.stick[j] = keys;
		in.trigger[j] = keyFire;
	}
	in.start = h.keyHeld(Key::F4) || (h.keyHeld(Key::Return) && !h.keyHeld(Key::Alt));   // (Alt+Enter: full screen)
	in.select = h.keyHeld(Key::F3);
	in.option = h.keyHeld(Key::F2);
	in.key = h.keyHeld(Key::Space);
	const int pads = std::min(h.gamepadCount(), 2);
	for (int i = 0; i < pads; i++) {
		const host::Gamepad pad = h.gamepad(i);
		const int last = pads == 1 ? 1 : i;   // one pad: both joysticks
		const uint8_t stick = pad.stick & sticks[i].read(pad.stickX, pad.stickY);
		for (int j = i; j <= last; j++) {
			in.stick[j] &= stick;
			in.trigger[j] = in.trigger[j] || pad.fire;
		}
		in.key = in.key || pad.x;   // X: the key that pauses (the Xbox has no keyboard)
		in.start = in.start || (padConsole && pad.start);
		in.select = in.select || (padConsole && pad.select);
	}
	return in;
}

std::string findRom(int argc, char **argv) {
	for (int i = 1; i < argc; i++) {
		if (argv[i][0] == '-') {
			if (!std::strcmp(argv[i], "-os") || !std::strcmp(argv[i], "-seed") || !std::strcmp(argv[i], "-bridge") ||
				!std::strcmp(argv[i], "-random") ||
				!std::strcmp(argv[i], "-shot") ||
				!std::strcmp(argv[i], "-colours") || !std::strcmp(argv[i], "-palette") ||
				!std::strcmp(argv[i], "-filter") || !std::strcmp(argv[i], "-renderer") ||
				!std::strcmp(argv[i], "-render") || !std::strcmp(argv[i], "-check_render"))
				i++;
			continue;
		}
		return argv[i];
	}
	// next to the program (on UWP: in the app's package; on the Switch: in the .nro's RomFS, then
	// in its folder on the SD card, from argv[0]), then the current folder and up to 3 above it
	std::vector<std::string> places = {host::Host::basePath()};
	if (argc > 0) {
		const std::string self = argv[0];
		const size_t slash = self.find_last_of("/\\");
		if (slash != std::string::npos) places.push_back(self.substr(0, slash + 1));
	}
	std::string up;
	for (int d = 0; d < 4; d++, up += "../") places.push_back(up);
	for (const std::string &place : places) {
		const std::string p = place + "rom/River_Raid.rom";
		if (FILE *f = std::fopen(p.c_str(), "rb")) { std::fclose(f); return p; }
	}
	return "rom/River_Raid.rom";
}

void fail(const std::string &msg) { host::Host::showError("River Raid", msg); }

}  // namespace

int main(int argc, char **argv) {
	const uint64_t startNs = host::Host::ticksNs();   // (-stats: how long starting takes)
	std::vector<std::string> args = host::options(argc, argv);   // -b, --bridge: -bridge
	std::vector<char *> argvList = host::argvOf(args);
	argv = argvList.data();
	bool pal = false;
	host::Filter filter = host::Filter::Sharp;   // -filter (L switches)
	bool border = false;       // -border: the whole frame with its black border (O switches)
	bool palColours = true;    // colours of a PAL machine (C switches to NTSC)
	bool fullscreen = false;            // -fullscreen: start in full screen
	bool fullscreenExclusive = false;   // -fullscreen_exclusive: full screen at 60 / 50 Hz
	rr::PaletteModel paletteModel = rr::PaletteModel::Altirra;   // V switches
	const char *osPath = nullptr;
	bool showStats = false;            // -stats: renderer, frame rate and timings once a second
	bool sound = true;                 // -nosound: no sound made at all (to measure its cost)
	bool gpu = true;                   // -render buffer|sprites: the river area by the GPU's sprites (the default) or into the pixels (G switches)
	long checkRender = 0;              // testing: -check_render N[:start@F]: both ways for N frames, compared
	std::string checkScript;
	const char *shotPath = nullptr;   // testing: -shot file.bmp:N[:script] saves frame N and quits
	long shotFrame = 0;
	std::string shotScript;
	uint32_t seed = uint32_t(uint64_t(std::time(nullptr)) ^ host::Host::ticksNs());
	uint32_t riverSeed = 0;            // -seed: 0 = the cartridge's river
	int startBridge = 0;               // -bridge: 0 = the cartridge's starting bridges
	for (int i = 1; i < argc; i++)   // -help: the options and the keys
		if (!std::strcmp(argv[i], "-help") || !std::strcmp(argv[i], "--help") || !std::strcmp(argv[i], "-h") ||
				!std::strcmp(argv[i], "-?") || !std::strcmp(argv[i], "/?")) {
			host::Host::showText("River Raid", kHelp);
			return 0;
		}
	for (int i = 1; i < argc; i++) {
		if (!std::strcmp(argv[i], "-pal")) pal = palColours = true;
		else if (!std::strcmp(argv[i], "-border")) border = true;
		else if (!std::strcmp(argv[i], "-fullscreen")) fullscreen = true;
		else if (!std::strcmp(argv[i], "-fullscreen_exclusive")) fullscreenExclusive = true;
		else if (!std::strcmp(argv[i], "-renderer") && i + 1 < argc) host::Host::preferRenderer(argv[++i]);
		else if (!std::strcmp(argv[i], "-filter") && i + 1 < argc) {
			const char *name = argv[++i];
			filter = !std::strcmp(name, "nearest") ? host::Filter::Nearest
				: !std::strcmp(name, "linear") ? host::Filter::Linear : host::Filter::Sharp;
		}
		else if (!std::strcmp(argv[i], "-colours") && i + 1 < argc) palColours = !std::strcmp(argv[++i], "pal");
		else if (!std::strcmp(argv[i], "-palette") && i + 1 < argc)
			paletteModel = !std::strcmp(argv[++i], "atari800") ? rr::PaletteModel::Atari800 : rr::PaletteModel::Altirra;
		else if (!std::strcmp(argv[i], "-os") && i + 1 < argc) osPath = argv[++i];
		else if (!std::strcmp(argv[i], "-random") && i + 1 < argc) seed = uint32_t(std::strtoul(argv[++i], nullptr, 0));
		else if (!std::strcmp(argv[i], "-seed") && i + 1 < argc) riverSeed = uint32_t(std::strtoul(argv[++i], nullptr, 0)) & 0xFFFFFF;
		else if (!std::strcmp(argv[i], "-bridge") && i + 1 < argc) startBridge = std::atoi(argv[++i]);
		else if (!std::strcmp(argv[i], "-stats")) showStats = true;
		else if (!std::strcmp(argv[i], "-nosound")) sound = false;
		else if (!std::strcmp(argv[i], "-render") && i + 1 < argc) gpu = std::strcmp(argv[++i], "buffer") != 0;
		else if (!std::strcmp(argv[i], "-check_render") && i + 1 < argc) {
			const std::string spec = argv[++i];
			checkRender = std::atol(spec.c_str());
			const size_t c = spec.find(':');
			if (c != std::string::npos) checkScript = spec.substr(c + 1);
		}
		else if (!std::strcmp(argv[i], "-shot") && i + 1 < argc) {
			static std::string path;
			path = argv[++i];
			const size_t c1 = path.find(':');
			if (c1 != std::string::npos) {
				const size_t c2 = path.find(':', c1 + 1);
				shotFrame = std::atol(path.c_str() + c1 + 1);
				if (c2 != std::string::npos) shotScript = path.substr(c2 + 1);
				path.resize(c1);
			}
			shotPath = path.c_str();
		}
	}

	const std::string romPath = findRom(argc, argv);
	rr::Rom rom;
	if (!rom.load(romPath)) {
		fail("Cannot read the ROM: " + romPath + "\nPass the path to the River Raid cartridge image as the first argument.");
		return 1;
	}
	uint8_t osFont[rr::kOsFontBytes];
	if (osPath) {
		if (!rr::loadOsFont(osPath, osFont)) {
			fail(std::string("Cannot read the OS font from ") + osPath + " (expected a 10 KB or 16 KB OS ROM or a 1 KB font)");
			return 1;
		}
	} else {
		rr::builtinOsFont(osFont);
	}

	rr::TvSystem tv = rr::tvSystem(pal);
	host::Host window;
	// the game's picture only, or the whole frame
	auto showBorder = [&]() {
		if (border) window.setView(0, 0, kViewWidth, kViewHeight);
		else window.setView(rr::kPictureLeft - kViewLeft, rr::kPictureTop - kViewTop, rr::kPictureWidth, rr::pictureHeight(pal));
	};
	showBorder();   // before open(): the window is made in the size of the part shown
	if (showStats) host::Host::attachConsole();   // (Windows: the console it was started from)
	if (!window.open("River Raid", kViewWidth, kViewHeight, tv.pixelAspect(), kScale, shotPath || !sound ? 0 : kSampleRate)) {
		fail(window.error());
		return 1;
	}
	const uint64_t openedNs = host::Host::ticksNs();
	// The display's rate in full screen: with -fullscreen_exclusive 60 Hz, 50 on PAL, or a
	// multiple of it (an exclusive mode at the desktop's resolution, the rate nearest the
	// desktop's); on the Xbox the TV at 50 Hz (or 100) on PAL, if the console allows it
	// (Settings - TV & display options - Video modes - Allow 50 Hz). Otherwise, or without such
	// a mode, the desktop as it is.
	auto fullscreenRate = [&]() {
#ifdef RR_UWP
		if (pal) return 50.0;
#endif
		return fullscreenExclusive ? (pal ? 50.0 : 60.0) : 0.0;
	};
	const bool rateSet = window.setRefreshRate(fullscreenRate());
	if (fullscreen && !shotPath) window.setFullscreen(true);
	auto displayRate = [&]() { return window.refreshRate(); };
	if (showStats) {
		std::fprintf(stderr, "%s\n", window.displayModes().c_str());
		if (fullscreenRate() > 0)
			std::fprintf(stderr, "full screen at %.0f Hz: %s\n", fullscreenRate(), rateSet
				? "an exclusive mode at about that rate or a multiple" : "no mode at about that rate or a multiple, the desktop as it is");
		const host::Pace pace = host::paceFor(displayRate(), tv.frameRate());
		std::fprintf(stderr, "%s, display %.2f Hz, game %.3f frames/s%s\n", window.info().c_str(), displayRate(),
			pace.rate, pace.refreshesPerFrame ? " (locked to the display)" : "");
	}

	uint32_t palette[256];
	auto makePalette = [&]() {
		for (int c = 0; c < 256; c++) {
			uint8_t rgb[3];
			rr::atariRgb(uint8_t(c), rgb, palColours, paletteModel);
			palette[c] = (uint32_t(rgb[0]) << 16) | (uint32_t(rgb[1]) << 8) | rgb[2];
		}
	};
	makePalette();
	// the window title shows the colours in use
	std::string stateNote;   // shown in the title after F7 / F8
	auto showColours = [&]() {
		const std::string title = std::string("River Raid - ") + (pal ? "PAL machine (50 Hz)" : "NTSC machine (60 Hz)") + ", " +
			(palColours ? "PAL" : "NTSC") + " colours, " +
			rr::paletteName(paletteModel) + ", " + host::filterName(filter) + " scaling" + (gpu ? ", sprites on the GPU" : "") +
			stateNote;
		window.setTitle(title);
	};
	window.setFilter(filter);
	showColours();

	std::optional<Atari> atari;   // (made again for the other machine)
	atari.emplace(rom, osFont, pal, seed);
	atari->setSound(sound && !shotPath);
	atari->setRiver(riverSeed, startBridge);
	atari->setRender(!gpu || checkRender, gpu || checkRender);
	host::SpriteRender spriteRender(rom);   // the GPU's textures (render "sprites")
	// The picture: the screen buffer into the host's pixels; with the sprites, the river area
	// put together by the GPU instead, the pixels not needed (both for the checks)
	auto showPicture = [&]() {
		if (!gpu || checkRender) {
			uint32_t *pixels = window.pixels();
			const auto *scr = atari->screen();
			for (int y = 0; y < kViewHeight; y++)
				for (int x = 0; x < kViewWidth; x++) pixels[y * kViewWidth + x] = palette[scr[kViewTop + y][kViewLeft + x]];
		}
		if (!gpu && !checkRender) return;
		if (!window.beginLayers(palette[0])) {
			gpu = false;   // no render targets here
			atari->setRender(true, false);
			return;
		}
		spriteRender.draw(window, atari->spriteFrame(), atari->status(), palette, kViewLeft);
		window.endLayers();
	};
	double pending = 0;   // original frames still to run
	host::VsyncPacing vsync;   // whether the display's refreshes pace the loop
	struct Stats {
		uint64_t since = 0, emulation = 0, present = 0;
		long frames = 0, pictures = 0;
	} stats;
	stats.since = host::Host::ticksNs();
	uint64_t last = stats.since;

	if (checkRender) {
		// testing: N frames (START at frame F with "start@F", then fire and up held), each drawn
		// both ways: the GPU's sprites against the screen buffer, pixel by pixel
		long startAt = -1;
		if (checkScript.rfind("start@", 0) == 0) startAt = std::atol(checkScript.c_str() + 6);
		std::vector<uint32_t> layers;
		long differing = 0;
		for (long f = 1; f <= checkRender; f++) {
			rr::Input in;
			if (f >= startAt && f < startAt + 10) in.start = true;
			if (startAt >= 0 && f > startAt + 200) { in.stick[0] = 0x0E; in.trigger[0] = (f / 8) & 1; }
			atari->frame(in);
			atari->audio().clear();
			showPicture();
			if (!window.readLayers(layers)) {
				std::fprintf(stderr, "check_render: no render targets here\n");
				return 1;
			}
			const uint32_t *pixels = window.pixels();
			for (size_t i = 0; i < layers.size(); i++)
				if (layers[i] != pixels[i]) {
					if (differing < 10)
						std::fprintf(stderr, "frame %ld: first difference at x %d, y %d: sprites %06X, buffer %06X\n", f,
							int(i % kViewWidth), int(i / kViewWidth), layers[i], pixels[i]);
					differing++;
					break;
				}
		}
		std::printf("check_render: %ld frames, %ld differ\n", checkRender, differing);
		return differing ? 1 : 0;
	}

	if (shotPath) {
		// testing: run N frames with a fixed input ("start@F" presses START at frame F,
		// "fire" holds fire and up from then on), then save the picture
		long startAt = -1;
		if (shotScript.rfind("start@", 0) == 0) startAt = std::atol(shotScript.c_str() + 6);
		for (long f = 1; f <= shotFrame; f++) {
			rr::Input in;
			if (f >= startAt && f < startAt + 10) in.start = true;
			if (startAt >= 0 && f > startAt + 200) { in.stick[0] = 0x0E; in.trigger[0] = (f / 8) & 1; }
			atari->frame(in);
		}
		atari->audio().clear();
	}

	auto saveState = [&]() {
		atari->saveState();
		stateNote = " - state saved";
		showColours();
	};
	auto nextFilter = [&]() {
		filter = host::Filter((int(filter) + 1) % 3);
		window.setFilter(filter);
		showColours();
	};
	auto loadState = [&]() {
		stateNote = atari->loadState() ? " - state loaded" : " - no state saved (F7)";
		showColours();
	};
	// P, or Back and Start together on a gamepad: the other machine, NTSC or PAL, switched on
	// again (as with -pal or without it); the full screen rate follows (on the Xbox the TV goes
	// to 50 Hz or back)
	bool padConsole = true;   // the gamepads' Start and Back go to the game (see readControls)
	auto switchMachine = [&]() {
		pal = !pal;
		if (pal && !palColours) {
			palColours = true;
			makePalette();
		}
		tv = rr::tvSystem(pal);
		window.setPixelAspect(tv.pixelAspect());
		showBorder();
		window.setRefreshRate(fullscreenRate());
		atari.emplace(rom, osFont, pal, seed);
		atari->setSound(sound && !shotPath);
		atari->setRiver(riverSeed, startBridge);
		atari->setRender(!gpu, gpu);
		pending = 0;
		stateNote.clear();
		showColours();
	};
	bool padHeld[4] = {};   // RB, LB, LT, Back and Start together, on any gamepad, last pass
	AnalogStick sticks[2];       // the gamepads' left sticks

	// One pass: the frames due, the sound, the picture. live: from the event watch while the
	// system holds the window (moving or resizing it on Windows, resizing on macOS), so the
	// picture follows the window and the game goes on: no events read, no waiting for a frame.
	bool running = true, inPass = false;
	bool firstShown = false;   // (-stats: the first picture's time)
	auto pass = [&](bool live) {
		const uint64_t now = host::Host::ticksNs();
		// A stall (the system holding the window: switching windows, moving it): the game goes on
		// from now, one frame, not catching up the frames missed in a burst, and the sound queue
		// (played out meanwhile) is topped up to its 50 ms, so it neither lags nor runs dry.
		const bool stalled = now - last > kStallNs && !shotPath;
		const double dt = stalled ? 0 : double(now - last) / 1e9;
		last = now;
		bool vsyncPaced = false;
		if (!shotPath) {
			const host::Pace pace = host::paceFor(displayRate(), tv.frameRate());
			vsyncPaced = vsync.paced(pace, now);
			// Drawing waits for the display's refresh (host::VsyncPacing): the frames follow the
			// whole refreshes that have come, refreshesPerFrame each. Otherwise the clock.
			if (vsyncPaced) pending += double(vsync.refreshes(dt, displayRate())) / pace.refreshesPerFrame;
			else pending += dt * pace.rate;
			if (stalled) pending = std::max(pending, 1.0);
			if (pending < 1 && !vsyncPaced && !live) {
				// No new frame yet (a display faster than 60 Hz, or no vsync): wait for it instead
				// of drawing the same picture again.
				host::Host::delayNs(uint64_t((1 - pending) / pace.rate * 1e9));
				return;
			}
			if (pending >= 1) {
				const uint64_t t0 = host::Host::ticksNs();
				const rr::Input input = readControls(window, sticks, padConsole);
				for (; pending >= 1; pending--) {
					atari->frame(input);
					stats.frames++;
				}
				stats.emulation += host::Host::ticksNs() - t0;
			}
		}
		std::vector<int16_t> &samples = atari->audio();
		window.playSound(samples.data(), samples.size());
		if (!shotPath && sound) {
			// The sound for the next frames: as many samples per second as the output plays.
			// When the game runs at the display's rate rather than the Atari's, each frame's
			// sound is resampled to its real length (the pitch follows the speed, 0.13% at
			// 60 Hz); and the queue is kept near 50 ms, so the sound card's clock drifting
			// against the display's neither starves nor fills it (at most 0.5% either way).
			const double target = kSampleRate * 0.05;
			const double queued = double(window.queuedSound());
			const double correction = 1 + 0.005 * std::clamp((target - queued) / target, -1.0, 1.0);
			atari->setSoundRate(kSampleRate * tv.frameRate() / host::paceFor(displayRate(), tv.frameRate()).rate * correction);
			if (stalled) window.padSound(size_t(target));
		}
		samples.clear();

		showPicture();
		atari->setRender(!gpu, gpu);
		if (shotPath) {
			for (int i = 0; i < 3; i++) {             // let a resized window settle
				for (host::Event settle; window.poll(settle);) {}
				window.present();
			}
			window.savePicture(shotPath);
			running = false;
		}
		const uint64_t t1 = host::Host::ticksNs();
		window.present();
		const uint64_t presentNs = host::Host::ticksNs() - t1;   // (present() draws the picture too)
		if (showStats && !firstShown) {
			firstShown = true;
			std::fprintf(stderr, "startup: %.0f ms to open (%s); then the first picture %.0f ms, its present() %.0f ms\n",
					double(openedNs - startNs) / 1e6, window.openTimes().c_str(), double(host::Host::ticksNs() - openedNs) / 1e6,
					double(presentNs) / 1e6);
		}
		vsync.drawn(presentNs, displayRate(), host::Host::ticksNs());
		stats.present += presentNs;
		stats.pictures++;
		if (showStats && now - stats.since >= 1000000000) {
			const double sec = double(now - stats.since) / 1e9;
			std::fprintf(stderr, "display %.2f Hz, %s, render %s; %.1f frames/s, %.1f pictures/s; emulation %.2f ms, drawing (incl. vsync wait) %.2f ms per picture; sound queued %.0f ms\n",
				displayRate(), vsyncPaced ? "paced by the refreshes" : "paced by the clock", gpu ? "sprites" : "buffer",
				stats.frames / sec, stats.pictures / sec, stats.emulation / 1e6 / std::max(1L, stats.pictures),
				stats.present / 1e6 / std::max(1L, stats.pictures), 1000.0 * double(window.queuedSound()) / kSampleRate);
			stats = Stats();
			stats.since = now;
		}
	};
	window.onLiveResize([&]() {
		if (inPass || !running) return;
		inPass = true;
		pass(true);
		inPass = false;
	});

	while (running) {
		{
			// gamepad: RB saves the state, LB goes back to it, LT the next scaling, Back and Start
			// the other machine (on pressing)
			bool held[4] = {}, console = false;
			for (int i = 0; i < window.gamepadCount(); i++) {
				const host::Gamepad pad = window.gamepad(i);
				held[0] = held[0] || pad.rightShoulder;
				held[1] = held[1] || pad.leftShoulder;
				held[2] = held[2] || pad.leftTrigger;
				held[3] = held[3] || (pad.select && pad.start);
				console = console || pad.select || pad.start;
			}
			if (held[0] && !padHeld[0]) saveState();
			if (held[1] && !padHeld[1]) loadState();
			if (held[2] && !padHeld[2]) nextFilter();
			if (held[3] && !padHeld[3]) {
				switchMachine();
				padConsole = false;
			}
			if (!console) padConsole = true;
			for (int i = 0; i < 4; i++) padHeld[i] = held[i];
		}
		host::Event e;
		while (window.poll(e)) {
			using host::Key;
			if (e.type == host::Event::Type::Quit) running = false;
			if (e.type != host::Event::Type::KeyDown || e.repeat) continue;
			if (e.key == Key::F || e.key == Key::F11 || (e.alt && e.key == Key::Return)) {
				window.setFullscreen(!window.fullscreen());
			} else if (e.key == Key::Escape && window.noDesktop()) {
				running = false;   // (no desktop: nothing else closes the game)
			} else if (e.key == Key::Escape && window.fullscreen()) {
				window.setFullscreen(false);
			} else if (e.key == Key::C) {
				palColours = !palColours;
				makePalette();
				showColours();
			} else if (e.key == Key::L) {
				nextFilter();
			} else if (e.key == Key::G) {
				gpu = !gpu;
				atari->setRender(true, true);   // this frame both, so the picture is there either way
				showColours();
			} else if (e.key == Key::O) {
				border = !border;
				showBorder();
			} else if (e.key == Key::P) {
				switchMachine();
			} else if (e.key == Key::F7) {
				saveState();
			} else if (e.key == Key::F8) {
				loadState();
			} else if (e.key == Key::V) {
				paletteModel = paletteModel == rr::PaletteModel::Altirra ? rr::PaletteModel::Atari800 : rr::PaletteModel::Altirra;
				makePalette();
				showColours();
			}
		}

		inPass = true;
		pass(false);
		inPass = false;
	}

	return 0;
}
