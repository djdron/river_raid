// host.h with SDL2 (CMake option RR_SDL2).
#include "host.h"

#include <SDL.h>
#ifdef __SWITCH__
#include <switch.h>
#endif

#ifdef _WIN32   // AttachConsole (Host::attachConsole)
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#endif
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <vector>

namespace host {
namespace {

SDL_Scancode scancode(Key key) {
	switch (key) {
	case Key::Up: return SDL_SCANCODE_UP;
	case Key::Down: return SDL_SCANCODE_DOWN;
	case Key::Left: return SDL_SCANCODE_LEFT;
	case Key::Right: return SDL_SCANCODE_RIGHT;
	case Key::W: return SDL_SCANCODE_W;
	case Key::A: return SDL_SCANCODE_A;
	case Key::S: return SDL_SCANCODE_S;
	case Key::D: return SDL_SCANCODE_D;
	case Key::B: return SDL_SCANCODE_B;
	case Key::C: return SDL_SCANCODE_C;
	case Key::F: return SDL_SCANCODE_F;
	case Key::G: return SDL_SCANCODE_G;
	case Key::L: return SDL_SCANCODE_L;
	case Key::M: return SDL_SCANCODE_M;
	case Key::O: return SDL_SCANCODE_O;
	case Key::P: return SDL_SCANCODE_P;
	case Key::V: return SDL_SCANCODE_V;
	case Key::X: return SDL_SCANCODE_X;
	case Key::Z: return SDL_SCANCODE_Z;
	case Key::LeftCtrl: return SDL_SCANCODE_LCTRL;
	case Key::RightCtrl: return SDL_SCANCODE_RCTRL;
	case Key::Return: return SDL_SCANCODE_RETURN;
	case Key::Space: return SDL_SCANCODE_SPACE;
	case Key::Backspace: return SDL_SCANCODE_BACKSPACE;
	case Key::Escape: return SDL_SCANCODE_ESCAPE;
	case Key::PageUp: return SDL_SCANCODE_PAGEUP;
	case Key::PageDown: return SDL_SCANCODE_PAGEDOWN;
	case Key::Home: return SDL_SCANCODE_HOME;
	case Key::F1: return SDL_SCANCODE_F1;
	case Key::F2: return SDL_SCANCODE_F2;
	case Key::F3: return SDL_SCANCODE_F3;
	case Key::F4: return SDL_SCANCODE_F4;
	case Key::F7: return SDL_SCANCODE_F7;
	case Key::F8: return SDL_SCANCODE_F8;
	case Key::F11: return SDL_SCANCODE_F11;
	case Key::Alt:
	case Key::None: break;
	}
	return SDL_SCANCODE_UNKNOWN;
}

// Keys in events by their meaning in the keyboard layout (letters), not their position.
Key keyFromEvent(SDL_Keycode code) {
	switch (code) {
	case SDLK_UP: return Key::Up;
	case SDLK_DOWN: return Key::Down;
	case SDLK_LEFT: return Key::Left;
	case SDLK_RIGHT: return Key::Right;
	case SDLK_w: return Key::W;
	case SDLK_a: return Key::A;
	case SDLK_s: return Key::S;
	case SDLK_d: return Key::D;
	case SDLK_b: return Key::B;
	case SDLK_c: return Key::C;
	case SDLK_f: return Key::F;
	case SDLK_g: return Key::G;
	case SDLK_l: return Key::L;
	case SDLK_m: return Key::M;
	case SDLK_o: return Key::O;
	case SDLK_p: return Key::P;
	case SDLK_v: return Key::V;
	case SDLK_x: return Key::X;
	case SDLK_z: return Key::Z;
	case SDLK_LCTRL: return Key::LeftCtrl;
	case SDLK_RCTRL: return Key::RightCtrl;
	case SDLK_RETURN: return Key::Return;
	case SDLK_SPACE: return Key::Space;
	case SDLK_BACKSPACE: return Key::Backspace;
	case SDLK_ESCAPE: return Key::Escape;
	case SDLK_PAGEUP: return Key::PageUp;
	case SDLK_PAGEDOWN: return Key::PageDown;
	case SDLK_HOME: return Key::Home;
	case SDLK_F1: return Key::F1;
	case SDLK_F2: return Key::F2;
	case SDLK_F3: return Key::F3;
	case SDLK_F4: return Key::F4;
	case SDLK_F7: return Key::F7;
	case SDLK_F8: return Key::F8;
	case SDLK_F11: return Key::F11;
	default: return Key::None;
	}
}

constexpr int kPointerMoveDistance = 20;   // pixels on the screen that show the hidden pointer again

}  // namespace

struct Host::Impl {
	SDL_Window *window = nullptr;
	SDL_Renderer *renderer = nullptr;
	SDL_Texture *texture = nullptr;
	SDL_Texture *sharp = nullptr;      // Filter::Sharp: the picture scaled by whole numbers
	int sharpW = 0, sharpH = 0;
	Filter filter = Filter::Sharp;
	SDL_AudioDeviceID audio = 0;
	int width = 0, height = 0, sampleRate = 0;
	int16_t lastSample = 0;   // playSound's last
	std::function<void()> liveResize;   // onLiveResize's
	int viewX = 0, viewY = 0, viewW = 0, viewH = 0;   // the part shown
	double pixelAspect = 1;
	std::vector<uint32_t> pixels;
	std::vector<SDL_Texture *> layerTextures;   // makeTexture's
	SDL_Texture *layers = nullptr;              // beginLayers' target, the picture's size
	bool showLayers = false;                    // endLayers: the target shown (until pixels())
	std::vector<SDL_GameController *> pads;
	int hiddenX = 0, hiddenY = 0;   // where the mouse pointer was hidden, on the screen
	bool initialised = false;
	std::string error;

	int windowedW = 0;   // width of the window before it went full screen
	bool exclusive = false;   // full screen in the mode setRefreshRate() chose

	// In a window: keeps the window's width (by default its current one) and sets its height
	// to the proportions of the part shown. Full screen draws the part as large as fits, so
	// nothing changes there.
	void fitHeight(int w = 0) {
		if (SDL_GetWindowFlags(window) & SDL_WINDOW_FULLSCREEN) return;
		int ht = 0;
		if (w <= 0) SDL_GetWindowSize(window, &w, &ht);
		SDL_SetWindowSize(window, w, int(w * viewH / (viewW * pixelAspect) + 0.5));
		SDL_PumpEvents();   // the renderer learns the new size from the window's events
	}
	void hidePointer() {
		SDL_ShowCursor(SDL_DISABLE);
		SDL_GetGlobalMouseState(&hiddenX, &hiddenY);
	}
	void draw() {
		SDL_Texture *source = texture;
		if (showLayers && layers) source = layers;
		else SDL_UpdateTexture(texture, nullptr, pixels.data(), width * int(sizeof(uint32_t)));
		int outW = 0, outH = 0;
		SDL_GetRendererOutputSize(renderer, &outW, &outH);
		const double imageW = viewW * pixelAspect;
		const double scale = std::min(outW / imageW, double(outH) / viewH);
		SDL_FRect dst;
		dst.w = float(imageW * scale);
		dst.h = float(viewH * scale);
		dst.x = (float(outW) - dst.w) / 2;
		dst.y = (float(outH) - dst.h) / 2;
		const SDL_Rect src{viewX, viewY, viewW, viewH};
		SDL_Texture *picture = source;
		const SDL_Rect *part = &src;
		SDL_SetTextureScaleMode(source, filter == Filter::Linear ? SDL_ScaleModeLinear : SDL_ScaleModeNearest);
		if (filter == Filter::Sharp) {
			// first scaled by whole numbers, as large as fits, into a texture of its own
			const int w = viewW * std::max(1, int(dst.w / float(viewW)));
			const int h = viewH * std::max(1, int(dst.h / float(viewH)));
			if (!sharp || sharpW != w || sharpH != h) {
				if (sharp) SDL_DestroyTexture(sharp);
				sharp = SDL_CreateTexture(renderer, SDL_PIXELFORMAT_RGB888, SDL_TEXTUREACCESS_TARGET, w, h);
				if (sharp) SDL_SetTextureScaleMode(sharp, SDL_ScaleModeLinear);
				sharpW = w;
				sharpH = h;
			}
			if (sharp && SDL_SetRenderTarget(renderer, sharp) == 0) {
				SDL_RenderCopyF(renderer, source, &src, nullptr);
				SDL_SetRenderTarget(renderer, nullptr);
				picture = sharp;
				part = nullptr;
			}
		}
		SDL_SetRenderDrawColor(renderer, 0, 0, 0, 255);
		SDL_RenderClear(renderer);
		SDL_RenderCopyF(renderer, picture, part, &dst);
	}
};

Host::Host() : impl_(std::make_unique<Impl>()) {}

void Host::preferRenderer(const char *name) { SDL_SetHint(SDL_HINT_RENDER_DRIVER, name); }

static int SDLCALL liveResizeWatch(void *data, SDL_Event *e);

Host::~Host() {
	Impl &h = *impl_;
	if (h.liveResize) SDL_DelEventWatch(liveResizeWatch, &h.liveResize);
	for (SDL_GameController *p : h.pads) SDL_GameControllerClose(p);
	if (h.audio) SDL_CloseAudioDevice(h.audio);
	if (h.sharp) SDL_DestroyTexture(h.sharp);
	if (h.texture) SDL_DestroyTexture(h.texture);
	for (SDL_Texture *t : h.layerTextures) SDL_DestroyTexture(t);
	if (h.layers) SDL_DestroyTexture(h.layers);
	if (h.renderer) SDL_DestroyRenderer(h.renderer);
	if (h.window) SDL_DestroyWindow(h.window);
	if (h.initialised) SDL_Quit();
}

std::string Host::openTimes() const { return std::string(); }   // (not measured here)

bool Host::open(const char *title, int width, int height, double pixelAspect, int scale, int sampleRate) {
	Impl &h = *impl_;
	h.width = width;
	h.height = height;
	if (h.viewW <= 0 || h.viewH <= 0) {   // no setView before: the whole picture
		h.viewX = h.viewY = 0;
		h.viewW = width;
		h.viewH = height;
	}
	h.pixelAspect = pixelAspect;
	h.pixels.assign(size_t(width) * size_t(height), 0);
#ifdef __WINRT__
	// UWP (the Xbox): the B button is also the system's Back, which would close the app; take it
	SDL_SetHint(SDL_HINT_WINRT_HANDLE_BACK_BUTTON, "1");
#endif
	if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_AUDIO | SDL_INIT_GAMECONTROLLER) != 0 && SDL_Init(SDL_INIT_VIDEO) != 0) {
		h.error = std::string("SDL_Init: ") + SDL_GetError();
		return false;
	}
	h.initialised = true;
	// the part shown at the given scale, but no larger than 90% of the screen's usable area
	// (for the whole picture, so showing it later still fits)
	double s = scale;
	SDL_Rect area;
	if (SDL_GetDisplayUsableBounds(0, &area) == 0 && area.w > 0 && area.h > 0)
		s = std::min({s, 0.9 * area.w / (width * pixelAspect), 0.9 * area.h / height});
	h.window = SDL_CreateWindow(title, SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED, int(h.viewW * s * pixelAspect + 0.5),
		int(h.viewH * s + 0.5), SDL_WINDOW_RESIZABLE);
	if (!h.window) {
		h.error = std::string("SDL_CreateWindow: ") + SDL_GetError();
		return false;
	}
	h.renderer = SDL_CreateRenderer(h.window, -1, SDL_RENDERER_ACCELERATED | SDL_RENDERER_PRESENTVSYNC);
	if (!h.renderer) h.renderer = SDL_CreateRenderer(h.window, -1, 0);
	if (!h.renderer) {
		h.error = std::string("SDL_CreateRenderer: ") + SDL_GetError();
		return false;
	}
	SDL_SetHint(SDL_HINT_RENDER_SCALE_QUALITY, "nearest");   // sharp pixels
	h.texture = SDL_CreateTexture(h.renderer, SDL_PIXELFORMAT_RGB888, SDL_TEXTUREACCESS_STREAMING, width, height);
	if (sampleRate > 0) {
		SDL_AudioSpec want{}, have{};
		want.freq = sampleRate;
		want.format = AUDIO_S16SYS;
		want.channels = 1;
		want.samples = 1024;
		h.audio = SDL_OpenAudioDevice(nullptr, 0, &want, &have, 0);   // SDL converts to the device's format
		if (h.audio) SDL_PauseAudioDevice(h.audio, 0);
		h.sampleRate = sampleRate;
	}
	return true;
}

const std::string &Host::error() const { return impl_->error; }

std::string Host::info() const {
	const Impl &h = *impl_;
	SDL_version v;
	SDL_GetVersion(&v);
	SDL_RendererInfo r{};
	SDL_GetRendererInfo(h.renderer, &r);
	int w = 0, hh = 0, pw = 0, ph = 0;
	SDL_GetWindowSize(h.window, &w, &hh);
	SDL_GetRendererOutputSize(h.renderer, &pw, &ph);
	char buf[160];
	std::snprintf(buf, sizeof buf, "SDL %d.%d.%d, renderer %s, vsync %s, window %dx%d (%dx%d pixels)", v.major, v.minor,
		v.patch, r.name ? r.name : "?", (r.flags & SDL_RENDERER_PRESENTVSYNC) ? "on" : "off", w, hh, pw, ph);
	return buf;
}

std::string Host::displayModes() const {
	const int display = SDL_GetWindowDisplayIndex(impl_->window);
	SDL_DisplayMode desktop, m;
	if (display < 0 || SDL_GetDesktopDisplayMode(display, &desktop) != 0) return "no display mode";
	char buf[160];
	std::snprintf(buf, sizeof buf, "desktop %dx%d at %d Hz; full screen modes at that size:", desktop.w, desktop.h,
		desktop.refresh_rate);
	std::string s = buf;
	for (int i = 0; i < SDL_GetNumDisplayModes(display); i++) {
		if (SDL_GetDisplayMode(display, i, &m) != 0 || m.w != desktop.w || m.h != desktop.h) continue;
		std::snprintf(buf, sizeof buf, " %d Hz", m.refresh_rate);
		s += buf;
	}
	return s;
}

double Host::refreshRate() const {
	SDL_DisplayMode mode;
	if (SDL_GetCurrentDisplayMode(SDL_GetWindowDisplayIndex(impl_->window), &mode) != 0) return 0;
	return mode.refresh_rate;
}

bool Host::poll(Event &out) {
	Impl &h = *impl_;
	SDL_Event e;
	while (SDL_PollEvent(&e)) {
		out = Event();
		switch (e.type) {
		case SDL_QUIT:
			out.type = Event::Type::Quit;
			return true;
		case SDL_KEYDOWN:
			out.type = Event::Type::KeyDown;
			out.key = keyFromEvent(e.key.keysym.sym);
			out.repeat = e.key.repeat != 0;
			out.alt = (e.key.keysym.mod & KMOD_ALT) != 0;
			out.shift = (e.key.keysym.mod & KMOD_SHIFT) != 0;
			out.ctrl = (e.key.keysym.mod & KMOD_CTRL) != 0;
			return true;
		case SDL_MOUSEWHEEL:
			out.type = Event::Type::MouseWheel;
			out.wheel = e.wheel.preciseY;
			return true;
		case SDL_CONTROLLERDEVICEADDED:
			if (SDL_GameController *pad = SDL_GameControllerOpen(e.cdevice.which)) h.pads.push_back(pad);
			break;
		case SDL_CONTROLLERDEVICEREMOVED:
			for (size_t i = 0; i < h.pads.size(); i++)
				if (SDL_JoystickInstanceID(SDL_GameControllerGetJoystick(h.pads[i])) == e.cdevice.which) {
					SDL_GameControllerClose(h.pads[i]);
					h.pads.erase(h.pads.begin() + long(i));
					break;
				}
			break;
		case SDL_MOUSEBUTTONDOWN:
			h.hidePointer();
			break;
		case SDL_MOUSEMOTION:
			if (SDL_ShowCursor(SDL_QUERY) == SDL_DISABLE) {
				// Going full screen changes the pointer's position in the window, not on the
				// screen; only moving it on the screen, more than a shake, shows it again.
				int x, y;
				SDL_GetGlobalMouseState(&x, &y);
				const int dx = x - h.hiddenX, dy = y - h.hiddenY;
				if (dx * dx + dy * dy >= kPointerMoveDistance * kPointerMoveDistance) SDL_ShowCursor(SDL_ENABLE);
			}
			break;
		default:
			break;
		}
	}
	return false;
}

bool Host::keyHeld(Key key) const {
	const auto *state = SDL_GetKeyboardState(nullptr);
	if (key == Key::Alt) return state[SDL_SCANCODE_LALT] || state[SDL_SCANCODE_RALT];
	const SDL_Scancode code = scancode(key);
	return code != SDL_SCANCODE_UNKNOWN && state[code];
}

int Host::gamepadCount() const { return int(impl_->pads.size()); }

Gamepad Host::gamepad(int index) const {
	Gamepad g;
	SDL_GameController *p = impl_->pads[size_t(index)];
	g.stickX = std::max(SDL_GameControllerGetAxis(p, SDL_CONTROLLER_AXIS_LEFTX) / 32767.0f, -1.0f);
	g.stickY = std::max(SDL_GameControllerGetAxis(p, SDL_CONTROLLER_AXIS_LEFTY) / 32767.0f, -1.0f);
	if (SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_DPAD_UP)) g.stick &= ~1;
	if (SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_DPAD_DOWN)) g.stick &= ~2;
	if (SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_DPAD_LEFT)) g.stick &= ~4;
	if (SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_DPAD_RIGHT)) g.stick &= ~8;
	g.fire = SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_A) || SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_B) ||
		SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_Y) || SDL_GameControllerGetAxis(p, SDL_CONTROLLER_AXIS_TRIGGERRIGHT) > 16000;
	g.x = SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_X);
	g.start = SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_START);
	g.select = SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_BACK);
	g.leftShoulder = SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_LEFTSHOULDER);
	g.rightShoulder = SDL_GameControllerGetButton(p, SDL_CONTROLLER_BUTTON_RIGHTSHOULDER);
	g.leftTrigger = SDL_GameControllerGetAxis(p, SDL_CONTROLLER_AXIS_TRIGGERLEFT) > 16000;
	return g;
}

void Host::setTitle(const std::string &title) { SDL_SetWindowTitle(impl_->window, title.c_str()); }

bool Host::noDesktop() const {
	const char *driver = SDL_GetCurrentVideoDriver();
	return driver && !SDL_strcmp(driver, "kmsdrm");
}

bool Host::fullscreen() const { return (SDL_GetWindowFlags(impl_->window) & SDL_WINDOW_FULLSCREEN) != 0; }

// Full screen on the desktop's resolution (or in setRefreshRate()'s mode). SDL2 keeps the pointer at the same place in the
// window, which moves it on the screen (towards the top left corner); put it back.
void Host::setFullscreen(bool on) {
	Impl &h = *impl_;
	if (on == fullscreen()) return;
	if (on) {
		int ht = 0;
		SDL_GetWindowSize(h.window, &h.windowedW, &ht);
	}
	int x, y;
	SDL_GetGlobalMouseState(&x, &y);
	SDL_SetWindowFullscreen(h.window, !on ? 0 : h.exclusive ? SDL_WINDOW_FULLSCREEN : SDL_WINDOW_FULLSCREEN_DESKTOP);
	SDL_WarpMouseGlobal(x, y);
	if (on) h.hidePointer();
	else h.fitHeight(h.windowedW);   // the view may have changed while in full screen
}

void Host::setPixelAspect(double pixelAspect) { impl_->pixelAspect = pixelAspect; }

bool Host::setRefreshRate(double hz) {
	Impl &h = *impl_;
	h.exclusive = false;
	if (hz > 0) {
		// the desktop's resolution, a rate of about hz or a multiple of it, the one nearest the
		// desktop's rate (SDL2 gives whole numbers: 59.94 may be 59)
		const int display = SDL_GetWindowDisplayIndex(h.window);
		SDL_DisplayMode desktop, m, found;
		if (display >= 0 && SDL_GetDesktopDisplayMode(display, &desktop) == 0) {
			for (int i = 0; i < SDL_GetNumDisplayModes(display); i++) {
				if (SDL_GetDisplayMode(display, i, &m) != 0 || m.w != desktop.w || m.h != desktop.h) continue;
				const int k = int(m.refresh_rate / hz + 0.5);
				if (k < 1 || std::abs(double(m.refresh_rate) / k - hz) >= 1) continue;
				if (!h.exclusive || std::abs(m.refresh_rate - desktop.refresh_rate) < std::abs(found.refresh_rate - desktop.refresh_rate))
					found = m;
				h.exclusive = true;
			}
			if (h.exclusive) h.exclusive = SDL_SetWindowDisplayMode(h.window, &found) == 0;
		}
	}
	if (fullscreen())
		SDL_SetWindowFullscreen(h.window, h.exclusive ? SDL_WINDOW_FULLSCREEN : SDL_WINDOW_FULLSCREEN_DESKTOP);
	return h.exclusive || hz <= 0;
}

void Host::setView(int x, int y, int width, int height) {
	Impl &h = *impl_;
	h.viewX = x;
	h.viewY = y;
	h.viewW = width;
	h.viewH = height;
	if (h.window) h.fitHeight();   // before open(): the window is made in this size
}

void Host::setFilter(Filter filter) { impl_->filter = filter; }

uint32_t *Host::pixels() {
	impl_->showLayers = false;   // the picture from the pixels again (until endLayers)
	return impl_->pixels.data();
}

void Host::present() {
	impl_->draw();
	SDL_RenderPresent(impl_->renderer);
}

int Host::makeTexture(int w, int h, bool opaque, bool inParts) {
	Impl &m = *impl_;
	SDL_Texture *t = SDL_CreateTexture(m.renderer, SDL_PIXELFORMAT_ARGB8888, inParts ? SDL_TEXTUREACCESS_STREAMING : SDL_TEXTUREACCESS_STATIC, w, h);
	if (!t) return -1;
	SDL_SetTextureScaleMode(t, SDL_ScaleModeNearest);
	SDL_SetTextureBlendMode(t, opaque ? SDL_BLENDMODE_NONE : SDL_BLENDMODE_BLEND);
	m.layerTextures.push_back(t);
	return int(m.layerTextures.size()) - 1;
}

void Host::setTexture(int id, int y, int h, const uint32_t *argb) {
	SDL_Texture *t = impl_->layerTextures[size_t(id)];
	int w = 0, th = 0;
	SDL_QueryTexture(t, nullptr, nullptr, &w, &th);
	const SDL_Rect rect{0, y, w, h};
	SDL_UpdateTexture(t, &rect, argb, w * int(sizeof(uint32_t)));
}

void Host::setTextureRect(int id, int x, int y, int w, int h, const uint32_t *argb) {
	const SDL_Rect rect{x, y, w, h};
	SDL_UpdateTexture(impl_->layerTextures[size_t(id)], &rect, argb, w * int(sizeof(uint32_t)));
}

int Host::makeIndexedTexture(int, int, bool) { return -1; }   // (SDL2 has no palette textures)
void Host::setIndexedTexture(int, int, int, const uint8_t *) {}
void Host::setIndexedTexture(int, int, int, int, int, const uint8_t *) {}
void Host::setTexturePalette(int, const uint32_t[256]) {}

bool Host::beginLayers(uint32_t rgb) {
	Impl &m = *impl_;
	if (!m.layers) {
		m.layers = SDL_CreateTexture(m.renderer, SDL_PIXELFORMAT_ARGB8888, SDL_TEXTUREACCESS_TARGET, m.width, m.height);
		if (!m.layers) return false;
		SDL_SetTextureBlendMode(m.layers, SDL_BLENDMODE_NONE);
	}
	if (SDL_SetRenderTarget(m.renderer, m.layers) != 0) return false;
	SDL_RenderSetClipRect(m.renderer, nullptr);
	SDL_SetRenderDrawColor(m.renderer, uint8_t(rgb >> 16), uint8_t(rgb >> 8), uint8_t(rgb), 255);
	SDL_RenderClear(m.renderer);
	return true;
}

void Host::layerClip(int x, int y, int w, int h) {
	const SDL_Rect r{x, y, w, h};
	SDL_RenderSetClipRect(impl_->renderer, w > 0 ? &r : nullptr);
}

void Host::layerTexture(int id, int sx, int sy, int sw, int sh, int dx, int dy, int dw, int dh, uint32_t mod) {
	SDL_Texture *t = impl_->layerTextures[size_t(id)];
	SDL_SetTextureColorMod(t, uint8_t(mod >> 16), uint8_t(mod >> 8), uint8_t(mod));
	const SDL_Rect src{sx, sy, sw, sh}, dst{dx, dy, dw, dh};
	SDL_RenderCopy(impl_->renderer, t, &src, &dst);
}

void Host::layerFill(int x, int y, int w, int h, uint32_t rgb) {
	SDL_SetRenderDrawColor(impl_->renderer, uint8_t(rgb >> 16), uint8_t(rgb >> 8), uint8_t(rgb), 255);
	const SDL_Rect r{x, y, w, h};
	SDL_RenderFillRect(impl_->renderer, &r);
}

void Host::layerPixels(int y, int h) {
	Impl &m = *impl_;
	const SDL_Rect rows{0, y, m.width, h};
	SDL_UpdateTexture(m.texture, &rows, m.pixels.data() + size_t(y) * size_t(m.width), m.width * int(sizeof(uint32_t)));
	SDL_SetTextureScaleMode(m.texture, SDL_ScaleModeNearest);
	SDL_Rect clip;
	SDL_RenderGetClipRect(m.renderer, &clip);
	const bool clipped = !SDL_RectEmpty(&clip);
	SDL_RenderSetClipRect(m.renderer, nullptr);
	SDL_RenderCopy(m.renderer, m.texture, &rows, &rows);
	if (clipped) SDL_RenderSetClipRect(m.renderer, &clip);
}

void Host::endLayers() {
	Impl &m = *impl_;
	SDL_RenderSetClipRect(m.renderer, nullptr);
	SDL_SetRenderTarget(m.renderer, nullptr);
	m.showLayers = true;
}

bool Host::readLayers(std::vector<uint32_t> &rgb) {
	Impl &m = *impl_;
	if (!m.layers || SDL_SetRenderTarget(m.renderer, m.layers) != 0) return false;
	rgb.resize(size_t(m.width) * size_t(m.height));
	const bool ok = SDL_RenderReadPixels(m.renderer, nullptr, SDL_PIXELFORMAT_ARGB8888, rgb.data(), m.width * int(sizeof(uint32_t))) == 0;
	SDL_SetRenderTarget(m.renderer, nullptr);
	for (uint32_t &p : rgb) p &= 0xFFFFFF;
	return ok;
}

bool Host::savePicture(const char *bmpPath) {
	Impl &h = *impl_;
	h.draw();
	int w = 0, hh = 0;
	SDL_GetRendererOutputSize(h.renderer, &w, &hh);
	SDL_Surface *shot = SDL_CreateRGBSurfaceWithFormat(0, w, hh, 32, SDL_PIXELFORMAT_ARGB8888);
	if (!shot) return false;
	bool ok = SDL_RenderReadPixels(h.renderer, nullptr, SDL_PIXELFORMAT_ARGB8888, shot->pixels, shot->pitch) == 0;
	ok = ok && SDL_SaveBMP(shot, bmpPath) == 0;
	SDL_FreeSurface(shot);
	return ok;
}

void Host::playSound(const int16_t *samples, size_t count) {
	Impl &h = *impl_;
	if (!h.audio || count == 0) return;
	if (SDL_GetQueuedAudioSize(h.audio) > sizeof(int16_t) * size_t(h.sampleRate) / 5) SDL_ClearQueuedAudio(h.audio);
	SDL_QueueAudio(h.audio, samples, Uint32(count * sizeof(int16_t)));
	h.lastSample = samples[count - 1];
}

static int SDLCALL liveResizeWatch(void *data, SDL_Event *e) {
	auto *f = static_cast<std::function<void()> *>(data);
	if (e->type == SDL_WINDOWEVENT && e->window.event == SDL_WINDOWEVENT_EXPOSED && *f) (*f)();
	return 1;
}

void Host::onLiveResize(std::function<void()> f) {
	Impl &h = *impl_;
	if (!h.liveResize) SDL_AddEventWatch(liveResizeWatch, &h.liveResize);
	h.liveResize = std::move(f);
}

void Host::padSound(size_t samples) {
	Impl &h = *impl_;
	const size_t queued = queuedSound();
	if (!h.audio || queued >= samples) return;
	const std::vector<int16_t> pad(samples - queued, h.lastSample);
	SDL_QueueAudio(h.audio, pad.data(), Uint32(pad.size() * sizeof(int16_t)));
}

size_t Host::queuedSound() const {
	return impl_->audio ? SDL_GetQueuedAudioSize(impl_->audio) / sizeof(int16_t) : 0;
}

uint64_t Host::ticksNs() {
	const uint64_t count = SDL_GetPerformanceCounter(), freq = SDL_GetPerformanceFrequency();
	return count / freq * 1000000000ull + count % freq * 1000000000ull / freq;
}

void Host::delayNs(uint64_t ns) { SDL_Delay(Uint32(ns / 1000000)); }

std::string Host::basePath() {
#ifdef __SWITCH__
	// the .nro's own files (RomFS: the ROM put in at the build, switch/switch.cmake)
	static const bool romfs = R_SUCCEEDED(romfsInit());
	return romfs ? "romfs:/" : "";
#endif
	char *path = SDL_GetBasePath();
	if (!path) return "";
	std::string s = path;
	SDL_free(path);
	return s;
}

bool Host::attachConsole() {
#if defined(_WIN32) && (!defined(WINAPI_FAMILY) || WINAPI_FAMILY == WINAPI_FAMILY_DESKTOP_APP)
	static int attached = -1;
	if (attached < 0) {
		attached = AttachConsole(ATTACH_PARENT_PROCESS) ? 1 : 0;
		if (attached) {
			FILE *f = nullptr;
			freopen_s(&f, "CONOUT$", "w", stdout);
			freopen_s(&f, "CONOUT$", "w", stderr);
		}
	}
	return attached == 1;
#else
	return true;
#endif
}

void Host::showText(const char *title, const char *text) {
	if (attachConsole()) {
		std::fputs(text, stdout);
		std::fflush(stdout);
	} else {
		SDL_ShowSimpleMessageBox(SDL_MESSAGEBOX_INFORMATION, title, text, nullptr);
	}
}

void Host::showError(const char *title, const std::string &message) {
	std::fprintf(stderr, "%s\n", message.c_str());
#ifdef __SWITCH__
	// no message boxes there: libnx's text console, until + is pressed
	consoleInit(nullptr);
	padConfigureInput(1, HidNpadStyleSet_NpadStandard);
	PadState pad;
	padInitializeDefault(&pad);
	std::printf("%s\n\n%s\n\nPress + to exit.\n", title, message.c_str());
	while (appletMainLoop()) {
		padUpdate(&pad);
		if (padGetButtonsDown(&pad) & HidNpadButton_Plus) break;
		consoleUpdate(nullptr);
	}
	consoleExit(nullptr);
#else
	SDL_ShowSimpleMessageBox(SDL_MESSAGEBOX_ERROR, title, message.c_str(), nullptr);
#endif
}

}  // namespace host
