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
#include <functional>
#include <vector>

namespace host {

// The command line with the short and the long forms of the options made the usual ones:
// --bridge (any --NAME) is -bridge, -b is -bridge (port/help/*.txt lists them; the keys they
// go with where there is one: -c colours as C, -l the filter as L...). Anything else as it is.
inline std::vector<std::string> options(int argc, char **argv) {
	static const struct { const char *shortName, *name; } kShort[] = {
		{"-p", "-pal"},
		{"-c", "-colours"},
		{"-v", "-palette"},
		{"-o", "-border"},
		{"-l", "-filter"},
		{"-g", "-render"},
		{"-d", "-renderer"},
		{"-f", "-fullscreen"},
		{"-fe", "-fullscreen_exclusive"},
		{"-st", "-stats"},
		{"-ns", "-nosound"},
		{"-m", "-sound"},
		{"-b", "-bridge"},
		{"-s", "-seed"},
		{"-r", "-random"},
		{"-h", "-help"},
	};
	std::vector<std::string> args;
	for (int i = 0; i < argc; i++) {
		std::string a = argv[i];
		if (i > 0 && a.size() > 2 && a[0] == '-' && a[1] == '-') a.erase(0, 1);
		else if (i > 0)
			for (const auto &s : kShort)
				if (a == s.shortName) a = s.name;
		args.push_back(a);
	}
	return args;
}

// options() put back as argc / argv (the strings kept in `args`).
inline std::vector<char *> argvOf(std::vector<std::string> &args) {
	std::vector<char *> v;
	for (auto &a : args) v.push_back(a.data());
	v.push_back(nullptr);
	return v;
}

enum class Key {
	None,
	Up, Down, Left, Right,
	W, A, S, D, B, C, F, G, L, M, O, P, V, X, Z,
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
	// The SDL render driver to use (direct3d11, direct3d12, vulkan, opengl, metal, gpu,
	// software...), before open(): SDL's own choice otherwise. On a machine with two GPUs,
	// direct3d12 and gpu ask Windows for the high-performance one; direct3d11 takes the first.
	static void preferRenderer(const char *name);
	// How long open()'s steps took, for -stats: "SDL_Init N ms, the window N ms, the renderer N ms...".
	std::string openTimes() const;
	bool open(const char *title, int width, int height, double pixelAspect, int scale, int sampleRate);
	const std::string &error() const;
	std::string info() const;             // renderer, vsync, window size
	std::string displayModes() const;     // the desktop's mode and the full screen modes' rates at its size
	double refreshRate() const;           // of the display the window is on, 0 if unknown

	bool poll(Event &e);                  // the next event, false when there are none
	// Called while the system holds the window in its own loop (Windows: moving or resizing it;
	// macOS: resizing), where poll() does not return: a pass of the program's, so the picture
	// follows the window. SDL3: the expose events sent then (live resizing); SDL2: the window's
	// expose events.
	void onLiveResize(std::function<void()> f);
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
	// no desktop (SDL's kmsdrm, e.g. a Raspberry Pi's console): the screen is the program's, no
	// window to leave full screen and none to close; Esc quits there
	bool noDesktop() const;
	void setFullscreen(bool on);

	// The picture: width x height pixels, 0xRRGGBB, one row after another. Fill it, then
	// present() (which waits for the display's refresh).
	uint32_t *pixels();
	void present();
	bool savePicture(const char *bmpPath);   // the window's picture as it would be presented

	// The picture put together on the GPU instead (render "sprites", sdl/sprite_render.h): ARGB
	// textures drawn into a target of the picture's size, which present() and savePicture()
	// then show as they show pixels(). Coordinates are the picture's pixels.
	// (inParts: updated in parts while in use, kept streaming: SDL's software renderer keeps a
	// static texture with alpha run-length encoded, and an update of a part of it loses the rest)
	int makeTexture(int w, int h, bool opaque, bool inParts = false);   // -1 if it cannot be made
	// Rows y .. y + h - 1 of texture `id` from `argb` (w pixels a row, one row after another).
	void setTexture(int id, int y, int h, const uint32_t *argb);
	void setTextureRect(int id, int x, int y, int w, int h, const uint32_t *argb);   // a rectangle of it
	// A texture of 8-bit colour indices (opaque, scaled blocky), coloured through a palette of
	// its own on the GPU: a palette change recolours it without drawing it again (as a colour
	// register on the Atari). -1 if the renderer cannot (SDL2, SDL before 3.4).
	// (opaque: copied as it is; else blended by the palette's alpha)
	int makeIndexedTexture(int w, int h, bool opaque = true);
	void setIndexedTexture(int id, int y, int h, const uint8_t *indices);   // rows y.. of the whole width
	void setIndexedTexture(int id, int x, int y, int w, int h, const uint8_t *indices);   // a rectangle
	void setTexturePalette(int id, const uint32_t argb[256]);   // 0xAARRGGBB a colour
	bool beginLayers(uint32_t rgb);       // the target cleared to rgb; false: no targets here
	void layerClip(int x, int y, int w, int h);   // w <= 0: none
	// Part of texture `id` drawn stretched (nearest) into a rectangle, each pixel's colour
	// multiplied by mod (white textures take mod's colour).
	void layerTexture(int id, int sx, int sy, int sw, int sh, int dx, int dy, int dw, int dh, uint32_t mod = 0xFFFFFF);
	void layerFill(int x, int y, int w, int h, uint32_t rgb);
	void layerPixels(int y, int h);       // rows y .. y + h - 1 of pixels() as they are
	void endLayers();                     // the next present() shows the target
	bool readLayers(std::vector<uint32_t> &rgb);   // the target's pixels, 0xRRGGBB (the checks)

	// Sound to play after what is queued; more than 1/5 s queued (after a stall) is dropped.
	void playSound(const int16_t *samples, size_t count);
	size_t queuedSound() const;           // samples not played yet
	// The queue topped up to `samples` with the last sample played (after a stall, when the
	// output has played everything: a pause instead of catching up, without a click).
	void padSound(size_t samples);

	static uint64_t ticksNs();
	static void delayNs(uint64_t ns);
	static void showError(const char *title, const std::string &message);
	// Text for the command line (-help): to standard output; on Windows, where a program with
	// windows has no console of its own, to the console it was started from, or in a message
	// box when there is none.
	static void showText(const char *title, const char *text);
	// Windows: standard output and error to the console the program was started from, if any
	// (for -stats); elsewhere nothing to do. True if there is one.
	static bool attachConsole();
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
// trying vsync anew every 2 seconds (after going full screen, say).
// While the refreshes pace it, the loop does not take one pass for one refresh: Metal in a window
// hands out its buffers about twice a refresh on a 60 Hz Mac, one pass waiting, the next not.
// refreshes() counts the whole refreshes the time since the last pass makes, so the frames follow
// the refreshes and not the passes.
class VsyncPacing {
public:
	bool paced(const Pace &pace, uint64_t nowNs) {
		if (!works_ && nowNs >= retryAtNs_) {
			works_ = true;
			quick_ = 0;
		}
		trying_ = pace.refreshesPerFrame && works_;
		if (!trying_) part_ = 0;
		return trying_;
	}
	// The whole refreshes that `seconds` since the last pass make, the rest kept for the next
	// pass (a quarter of a refresh's timing jitter either way still counts as a whole one).
	int refreshes(double seconds, double refreshRate) {
		part_ += seconds * refreshRate;
		const int whole = int(std::floor(part_ + 0.25));
		part_ -= whole;
		return whole;
	}
	void drawn(uint64_t drawNs, double refreshRate, uint64_t nowNs) {
		if (!trying_) return;
		if (refreshRate > 0 && double(drawNs) > 0.25e9 / refreshRate) quick_ = 0;
		else if (++quick_ >= 8) {
			works_ = false;
			retryAtNs_ = nowNs + 2000000000ull;
		}
	}
private:
	bool works_ = true, trying_ = false;
	int quick_ = 0;
	uint64_t retryAtNs_ = 0;
	double part_ = 0;
};


}  // namespace host
