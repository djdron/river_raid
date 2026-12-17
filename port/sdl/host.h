// The window, sound and input of the game and the viewer: a thin layer over SDL, so that the
// programs don't depend on its version. host_sdl3.cpp implements it with SDL3 (the default),
// host_sdl2.cpp with SDL2 (CMake option RR_SDL2, for platforms SDL3 has dropped, such as UWP
// on the Xbox).
//
// It also does the things both programs want from their window: the picture keeps its
// proportions, centred, scaled as chosen (setFilter); a mouse click or going full screen hides
// the mouse pointer until the mouse moves (more than a few pixels); gamepads are opened as
// they are connected.
#pragma once

#include <algorithm>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <memory>
#include <string>

namespace host {

enum class Key {
	None,
	Up, Down, Left, Right,
	W, A, S, D, B, C, F, L, M, O, P, V, X, Z,
	LeftCtrl, RightCtrl, Alt, Return, Space, Backspace, Escape,   // Alt: either Alt key (keyHeld only)
	PageUp, PageDown, Home,
	F1, F2, F3, F4, F7, F8, F11,
};

struct Event {
	enum class Type { None, Quit, KeyDown, MouseWheel };
	Type type = Type::None;
	Key key = Key::None;      // KeyDown
	bool repeat = false;      // KeyDown: held down, repeated
	bool alt = false, shift = false, ctrl = false;
	float wheel = 0;          // MouseWheel: steps, positive away from the user
};

// How the picture is scaled to the window.
enum class Filter {
	Nearest,   // sharp square pixels; at a scale that is not a whole number some columns and
	           // rows come out one screen pixel wider than others
	Linear,    // smooth, blurred
	Sharp,     // scaled by whole numbers with sharp pixels, then smoothly to the window: sharp,
	           // and all pixels the same size (only their edges are blended)
};
inline const char *filterName(Filter f) {
	return f == Filter::Nearest ? "nearest" : f == Filter::Linear ? "linear" : "sharp";
}

// A gamepad as an Atari joystick.
struct Gamepad {
	uint8_t stick = 0x0F;     // the D-pad: bit 0 up, 1 down, 2 left, 3 right; 0 = pressed
	float stickX = 0, stickY = 0;   // the left stick, -1..1 (y down)
	bool fire = false;        // A, B, Y or the right trigger
	bool x = false;           // X: the key that pauses
	bool start = false;       // Start
	bool select = false;      // Back
	bool leftShoulder = false, rightShoulder = false;   // LB, RB
	bool leftTrigger = false;   // LT (pressed past halfway)
};

class Host {
public:
	Host();
	~Host();
	Host(const Host &) = delete;
	Host &operator=(const Host &) = delete;

	// The window: a picture of width x height pixels, each pixelAspect as wide as it is high,
	// first at scale times its size, or smaller if that would not fit on the screen. sampleRate: mono 16-bit sound, 0 for none. false on
	// failure (see error()).
	bool open(const char *title, int width, int height, double pixelAspect, int scale, int sampleRate);
	const std::string &error() const;
	std::string info() const;             // renderer, vsync, window size
	std::string displayModes() const;     // the desktop's mode and the full screen modes' rates at its size
	double refreshRate() const;           // of the display the window is on, 0 if unknown

	bool poll(Event &e);                  // the next event, false when there are none
	bool keyHeld(Key key) const;
	int gamepadCount() const;
	Gamepad gamepad(int index) const;

	void setTitle(const std::string &title);
	// The part of the picture shown in the window (by default all of it). In a window (not
	// full screen) the window keeps its width and takes the height of the new proportions;
	// also on leaving full screen. Called before open(), it sets the window's first size.
	void setView(int x, int y, int width, int height);
	// Changes the pixelAspect given to open() (the window keeps its size: for full screen).
	void setPixelAspect(double pixelAspect);
	// The display's mode in full screen: hz > 0, an exclusive mode at the desktop's resolution
	// and about hz or a whole multiple of it, the one nearest the desktop's own rate (so the
	// desktop's if it is one; at once if in full screen; on the Xbox the window always is: the
	// TV's mode);
	// 0, or no such mode: full screen on the desktop as it is (the default). refreshRate() gives
	// the rate in use. false if there is no such mode, or the display cannot be switched (a PC
	// under UWP).
	bool setRefreshRate(double hz);
	void setFilter(Filter filter);        // Filter::Sharp by default
	bool fullscreen() const;
	void setFullscreen(bool on);

	// The picture: width x height pixels, 0xRRGGBB, one row after another. Fill it, then
	// present() (which waits for the display's refresh).
	uint32_t *pixels();
	void present();
	bool savePicture(const char *bmpPath);   // the window's picture as it would be presented

	// Sound to play after what is queued; more than 1/5 s queued (after a stall) is dropped.
	void playSound(const int16_t *samples, size_t count);
	size_t queuedSound() const;           // samples not played yet

	static uint64_t ticksNs();
	static void delayNs(uint64_t ns);
	static void showError(const char *title, const std::string &message);
	// The folder of the program (on UWP: the app's installed package), ending in a separator;
	// empty if unknown.
	static std::string basePath();

private:
	struct Impl;
	std::unique_ptr<Impl> impl_;
};

// Frames per second and how many display refreshes show one frame, for a program running at
// the Atari's rate (the game, the viewer): on a display whose refresh rate is a multiple of the
// Atari's (60, 120 Hz... for NTSC's 59.92; 50, 100 Hz... for PAL's 49.86) exactly that rate
// divided by the multiple, so that every frame stays on screen the same number of refreshes;
// otherwise the Atari's own rate (frameRate).
struct Pace {
	double rate = 0;
	int refreshesPerFrame = 0;   // 0: not locked to the display
};
inline Pace paceFor(double refreshRate, double frameRate) {
	Pace p;
	p.rate = frameRate;
	if (refreshRate <= 0) return p;
	const int n = int(refreshRate / frameRate + 0.5);
	if (n >= 1 && std::abs(refreshRate / n - frameRate) < frameRate * 0.01) {
		p.rate = refreshRate / n;
		p.refreshesPerFrame = n;
	}
	return p;
}

// Whether the display's refreshes pace the loop. Where the rate is locked to the display
// (Pace::refreshesPerFrame), the loop tries vsync: it does not wait by the clock, so drawing a
// picture waits for a refresh wherever the system makes it wait: in present() (Direct3D, full
// screen) or when the next buffer to draw into is taken (Metal, whose present() returns at once).
// drawn() is told how long drawing and presenting a picture took: if 8 pictures in a row took
// less than a quarter of a refresh, nothing waits, and the loop is paced by the clock again,
// trying vsync anew every 2 seconds (after going full screen, say). While the refreshes pace it,
// refreshRate() gives their rate as measured where it is not the one the system reports.
class VsyncPacing {
public:
	bool paced(const Pace &pace, uint64_t nowNs) {
		if (!works_ && nowNs >= retryAtNs_) {
			works_ = true;
			quick_ = 0;
			count_ = 0;
		}
		trying_ = pace.refreshesPerFrame && works_;
		return trying_;
	}
	void drawn(uint64_t drawNs, double refreshRate, uint64_t nowNs) {
		if (trying_) {
			if (refreshRate > 0 && double(drawNs) > 0.25e9 / refreshRate) quick_ = 0;
			else if (++quick_ >= 8) {
				works_ = false;
				retryAtNs_ = nowNs + 2000000000ull;
				count_ = 0;
			}
			// the time from picture to picture while the refreshes pace the loop: one refresh
			// each; the last 16 kept, their median taken (an adaptive display changes its rate)
			const double period = double(nowNs - lastNs_) / 1e9;
			if (lastNs_ && period > 0.002 && period < 0.05) {
				periods_[next_] = period;
				next_ = (next_ + 1) % kPeriods;
				if (count_ < kPeriods) count_++;
			}
		} else {
			count_ = 0;
		}
		lastNs_ = nowNs;
	}
	// The display's rate as the refreshes come: where they come at another rate than the system
	// says (a ProMotion display at 120 Hz while it reports 60, say), the measured one.
	double refreshRate(double reported) const {
		if (!works_ || count_ < kPeriods) return reported;
		double sorted[kPeriods];
		std::copy(periods_, periods_ + kPeriods, sorted);
		std::nth_element(sorted, sorted + kPeriods / 2, sorted + kPeriods);
		const double measured = 1 / sorted[kPeriods / 2];
		return std::abs(measured - reported) > reported * 0.05 ? measured : reported;
	}
private:
	static constexpr int kPeriods = 16;
	bool works_ = true, trying_ = false;
	int quick_ = 0;
	uint64_t retryAtNs_ = 0;
	uint64_t lastNs_ = 0;
	double periods_[kPeriods] = {};
	int next_ = 0, count_ = 0;
};


}  // namespace host
