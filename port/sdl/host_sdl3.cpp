// host.h with SDL3.
#include "host.h"

#include <SDL3/SDL.h>
#include <SDL3/SDL_vulkan.h>   // (SDL_Vulkan_GetVkGetInstanceProcAddr: adapterOf)

#ifdef _WIN32   // AttachConsole (Host::attachConsole)
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#if !defined(SDL_PLATFORM_WINRT)   // (the adapter's name: adapterOf)
#include <d3d11.h>
#include <d3d12.h>
#include <dxgi1_4.h>
#endif
#endif
#ifdef __APPLE__
#include <dlfcn.h>
#endif
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <string>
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
	case SDLK_W: return Key::W;
	case SDLK_A: return Key::A;
	case SDLK_S: return Key::S;
	case SDLK_D: return Key::D;
	case SDLK_B: return Key::B;
	case SDLK_C: return Key::C;
	case SDLK_F: return Key::F;
	case SDLK_G: return Key::G;
	case SDLK_L: return Key::L;
	case SDLK_M: return Key::M;
	case SDLK_O: return Key::O;
	case SDLK_P: return Key::P;
	case SDLK_V: return Key::V;
	case SDLK_X: return Key::X;
	case SDLK_Z: return Key::Z;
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

constexpr float kPointerMoveDistance = 20.0f;   // pixels on the screen that show the hidden pointer again

}  // namespace

struct Host::Impl {
	SDL_Window *window = nullptr;
	SDL_Renderer *renderer = nullptr;
	SDL_Texture *texture = nullptr;
	SDL_Texture *sharp = nullptr;      // Filter::Sharp: the picture scaled by whole numbers
	int sharpW = 0, sharpH = 0;
	Filter filter = Filter::Sharp;
	SDL_AudioStream *audio = nullptr;
	int width = 0, height = 0, sampleRate = 0;
	int16_t lastSample = 0;   // playSound's last
	std::function<void()> liveResize;   // onLiveResize's
	int viewX = 0, viewY = 0, viewW = 0, viewH = 0;   // the part shown
	double pixelAspect = 1;
	bool vsync = false;
	std::vector<uint32_t> pixels;
	std::vector<SDL_Texture *> layerTextures;   // makeTexture's
	std::vector<SDL_Palette *> palettes;        // makeIndexedTexture's
	std::string openTimes;                      // open()'s steps' times
	SDL_Texture *layers = nullptr;              // beginLayers' target, the picture's size
	bool showLayers = false;                    // endLayers: the target shown (until pixels())
	std::vector<SDL_Gamepad *> pads;
	float hiddenX = 0, hiddenY = 0;   // where the mouse pointer was hidden, on the screen
	std::string error;

	int windowedW = 0;   // width of the window before it went full screen

	// In a window: keeps the window's width (by default its current one) and sets its height
	// to the proportions of the part shown. Full screen draws the part as large as fits, so
	// nothing changes there.
	void fitHeight(int w = 0) {
		if (SDL_GetWindowFlags(window) & SDL_WINDOW_FULLSCREEN) return;
		int ht = 0;
		if (w <= 0) SDL_GetWindowSize(window, &w, &ht);
		// (no SDL_SyncWindow: on macOS it waited out its whole second for the resize; the picture
		// is fitted to the output size at each drawing anyway)
		SDL_SetWindowSize(window, w, int(w * viewH / (viewW * pixelAspect) + 0.5));
	}
	void hidePointer() {
		SDL_HideCursor();
		SDL_GetGlobalMouseState(&hiddenX, &hiddenY);
	}
	void draw() {
		SDL_Texture *source = texture;
		if (showLayers && layers) source = layers;
		else SDL_UpdateTexture(texture, nullptr, pixels.data(), width * int(sizeof(uint32_t)));
		int outW = 0, outH = 0;
		SDL_GetRenderOutputSize(renderer, &outW, &outH);
		const double imageW = viewW * pixelAspect;
		const double scale = std::min(outW / imageW, double(outH) / viewH);
		SDL_FRect dst;
		dst.w = float(imageW * scale);
		dst.h = float(viewH * scale);
		dst.x = (float(outW) - dst.w) / 2;
		dst.y = (float(outH) - dst.h) / 2;
		const SDL_FRect src{float(viewX), float(viewY), float(viewW), float(viewH)};
		SDL_Texture *picture = source;
		const SDL_FRect *part = &src;
		SDL_SetTextureScaleMode(source, filter == Filter::Linear ? SDL_SCALEMODE_LINEAR : SDL_SCALEMODE_NEAREST);
		if (filter == Filter::Sharp) {
			// first scaled by whole numbers, as large as fits, into a texture of its own
			const int w = viewW * std::max(1, int(dst.w / float(viewW)));
			const int h = viewH * std::max(1, int(dst.h / float(viewH)));
			if (!sharp || sharpW != w || sharpH != h) {
				if (sharp) SDL_DestroyTexture(sharp);
				sharp = SDL_CreateTexture(renderer, SDL_PIXELFORMAT_XRGB8888, SDL_TEXTUREACCESS_TARGET, w, h);
				if (sharp) SDL_SetTextureScaleMode(sharp, SDL_SCALEMODE_LINEAR);
				sharpW = w;
				sharpH = h;
			}
			if (sharp && SDL_SetRenderTarget(renderer, sharp)) {
				SDL_RenderTexture(renderer, source, &src, nullptr);
				SDL_SetRenderTarget(renderer, nullptr);
				picture = sharp;
				part = nullptr;
			}
		}
		SDL_SetRenderDrawColor(renderer, 0, 0, 0, 255);
		SDL_RenderClear(renderer);
		SDL_RenderTexture(renderer, picture, part, &dst);
	}
};

Host::Host() : impl_(std::make_unique<Impl>()) {}

void Host::preferRenderer(const char *name) {
	SDL_SetHint(SDL_HINT_RENDER_DRIVER, name);
#ifdef __APPLE__
	// Vulkan on macOS is MoltenVK, which SDL looks for by its name only, and dyld's fallback for
	// a name is /usr/lib alone: the places it is installed in are tried here (unless
	// SDL_VULKAN_LIBRARY is set): the Vulkan SDK's global installation and Homebrew on Intel
	// (/usr/local/lib), Homebrew on Apple silicon, the Vulkan SDK in the home folder (the newest)
	if (SDL_strcmp(name, "vulkan") || SDL_GetHint(SDL_HINT_VULKAN_LIBRARY)) return;
	std::vector<std::string> paths = {"/usr/local/lib/libMoltenVK.dylib", "/opt/homebrew/lib/libMoltenVK.dylib"};
	if (const char *home = SDL_getenv("HOME")) {
		const std::string sdk = std::string(home) + "/VulkanSDK";
		int n = 0;
		if (char **versions = SDL_GlobDirectory(sdk.c_str(), "*", 0, &n)) {
			std::vector<std::string> v(versions, versions + n);
			SDL_free(versions);
			std::sort(v.rbegin(), v.rend());
			for (const std::string &version : v) paths.push_back(sdk + "/" + version + "/macOS/lib/libMoltenVK.dylib");
		}
	}
	for (const std::string &p : paths) {
		SDL_PathInfo info;
		if (SDL_GetPathInfo(p.c_str(), &info) && info.type == SDL_PATHTYPE_FILE) {
			SDL_SetHint(SDL_HINT_VULKAN_LIBRARY, p.c_str());
			return;
		}
	}
#endif
}

static bool SDLCALL liveResizeWatch(void *data, SDL_Event *e);

Host::~Host() {
	Impl &h = *impl_;
	if (h.liveResize) SDL_RemoveEventWatch(liveResizeWatch, &h.liveResize);
	for (SDL_Gamepad *p : h.pads) SDL_CloseGamepad(p);
	if (h.audio) SDL_DestroyAudioStream(h.audio);
	if (h.sharp) SDL_DestroyTexture(h.sharp);
	if (h.texture) SDL_DestroyTexture(h.texture);
	for (SDL_Texture *t : h.layerTextures) SDL_DestroyTexture(t);
	for (SDL_Palette *p : h.palettes) SDL_DestroyPalette(p);
	if (h.layers) SDL_DestroyTexture(h.layers);
	if (h.renderer) SDL_DestroyRenderer(h.renderer);
	if (h.window) SDL_DestroyWindow(h.window);
	SDL_Quit();
}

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
	uint64_t t = SDL_GetTicksNS();
	const auto step = [&](const char *what) {   // (openTimes)
		const uint64_t now = SDL_GetTicksNS();
		char line[96];
		std::snprintf(line, sizeof line, "%s%s %.0f ms", h.openTimes.empty() ? "" : ", ", what, double(now - t) / 1e6);
		h.openTimes += line;
		t = now;
	};
	if (!SDL_Init(SDL_INIT_VIDEO | SDL_INIT_AUDIO | SDL_INIT_GAMEPAD) && !SDL_Init(SDL_INIT_VIDEO)) {
		h.error = std::string("SDL_Init: ") + SDL_GetError();
		return false;
	}
	step("SDL_Init");
	// the part shown at the given scale, but no larger than 90% of the screen's usable area
	// (for the whole picture, so showing it later still fits)
	double s = scale;
	SDL_Rect area;
	if (SDL_GetDisplayUsableBounds(SDL_GetPrimaryDisplay(), &area) && area.w > 0 && area.h > 0)
		s = std::min({s, 0.9 * area.w / (width * pixelAspect), 0.9 * area.h / height});
	// High pixel density: on macOS (and Wayland) the window gets the display's native pixels, not
	// its size in points scaled up by the system; on Windows (and X11) the window's size is in
	// pixels already, SDL making the program DPI aware. draw() scales to the output size in pixels.
	// (the window and the renderer made apart, their times apart: -stats)
	h.window = SDL_CreateWindow(title, int(h.viewW * s * pixelAspect + 0.5), int(h.viewH * s + 0.5),
			SDL_WINDOW_RESIZABLE | SDL_WINDOW_HIGH_PIXEL_DENSITY);
	if (!h.window) {
		h.error = std::string("SDL_CreateWindow: ") + SDL_GetError();
		return false;
	}
	step("the window");
	h.renderer = SDL_CreateRenderer(h.window, nullptr);
	if (!h.renderer) {
		h.error = std::string("SDL_CreateRenderer: ") + SDL_GetError();
		return false;
	}
	step("the renderer");
	// kmsdrm (no desktop: the screen is the program's, and the window not flagged full screen)
	// shows SDL's own pointer, which the game does not use
	if (noDesktop()) h.hidePointer();
#ifdef SDL_PLATFORM_WINRT
	h.fitHeight();   // UWP opens the window in the size it had the last time
#endif
	h.vsync = SDL_SetRenderVSync(h.renderer, 1);
	h.texture = SDL_CreateTexture(h.renderer, SDL_PIXELFORMAT_XRGB8888, SDL_TEXTUREACCESS_STREAMING, width, height);
	SDL_SetTextureScaleMode(h.texture, SDL_SCALEMODE_NEAREST);
	if (sampleRate > 0) {
		const SDL_AudioSpec spec{SDL_AUDIO_S16, 1, sampleRate};
		h.audio = SDL_OpenAudioDeviceStream(SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK, &spec, nullptr, nullptr);
		if (h.audio) SDL_ResumeAudioStreamDevice(h.audio);
		h.sampleRate = sampleRate;
	}
	step(sampleRate > 0 ? "the picture's texture and the sound" : "the picture's texture");
	return true;
}

std::string Host::openTimes() const { return impl_->openTimes; }

const std::string &Host::error() const { return impl_->error; }

// The adapter the renderer runs on, for -stats: its name, as the API gives it; for gpu the API
// SDL's GPU device took first ("direct3d12, NVIDIA ..."). Empty if not known (software).
static std::string adapterOf(SDL_Renderer *renderer) {
	const SDL_PropertiesID props = SDL_GetRendererProperties(renderer);
	const std::string name = SDL_GetRendererName(renderer);
	if (name == "gpu") {
		auto *device = static_cast<SDL_GPUDevice *>(SDL_GetPointerProperty(props, SDL_PROP_RENDERER_GPU_DEVICE_POINTER, nullptr));
		if (!device) return std::string();
		const char *adapter = SDL_GetStringProperty(SDL_GetGPUDeviceProperties(device), SDL_PROP_GPU_DEVICE_NAME_STRING, nullptr);
		return std::string(SDL_GetGPUDeviceDriver(device)) + (adapter ? std::string(", ") + adapter : std::string());
	}
	if (name == "vulkan") {
		void *instance = SDL_GetPointerProperty(props, SDL_PROP_RENDERER_VULKAN_INSTANCE_POINTER, nullptr);
		void *physical = SDL_GetPointerProperty(props, SDL_PROP_RENDERER_VULKAN_PHYSICAL_DEVICE_POINTER, nullptr);
		using GetProc = void *(*)(void *, const char *);
		using GetProps = void (*)(void *, void *);
		const auto getProc = reinterpret_cast<GetProc>(SDL_Vulkan_GetVkGetInstanceProcAddr());
		if (!instance || !physical || !getProc) return std::string();
		const auto getProps = reinterpret_cast<GetProps>(getProc(instance, "vkGetPhysicalDeviceProperties"));
		if (!getProps) return std::string();
		// VkPhysicalDeviceProperties (824 bytes): five uint32_t, then deviceName[256]
		alignas(8) unsigned char p[1024] = {};
		getProps(physical, p);
		return std::string(reinterpret_cast<const char *>(p + 20));
	}
	if (name == "opengl" || name == "opengles2") {   // (the renderer's context is current)
		using GetString = const unsigned char *(*)(unsigned);
		const auto getString = reinterpret_cast<GetString>(SDL_GL_GetProcAddress("glGetString"));
		const unsigned char *s = getString ? getString(0x1F01) : nullptr;   // GL_RENDERER
		return s ? std::string(reinterpret_cast<const char *>(s)) : std::string();
	}
#if defined(_WIN32) && !defined(SDL_PLATFORM_WINRT)
	// the adapter's description, UTF-16 to UTF-8
	const auto describe = [](IDXGIAdapter *adapter) {
		DXGI_ADAPTER_DESC desc;
		std::string result;
		if (SUCCEEDED(adapter->GetDesc(&desc))) {
			char utf8[256];
			WideCharToMultiByte(CP_UTF8, 0, desc.Description, -1, utf8, sizeof utf8, nullptr, nullptr);
			result = utf8;
		}
		adapter->Release();
		return result;
	};
	if (name == "direct3d11") {
		auto *device = static_cast<ID3D11Device *>(SDL_GetPointerProperty(props, SDL_PROP_RENDERER_D3D11_DEVICE_POINTER, nullptr));
		IDXGIDevice *dxgi = nullptr;
		IDXGIAdapter *adapter = nullptr;
		if (!device || FAILED(device->QueryInterface(__uuidof(IDXGIDevice), reinterpret_cast<void **>(&dxgi)))) return std::string();
		const HRESULT hr = dxgi->GetAdapter(&adapter);
		dxgi->Release();
		return SUCCEEDED(hr) ? describe(adapter) : std::string();
	}
	if (name == "direct3d12") {   // (by the device's adapter LUID; dxgi.dll loaded here, not linked)
		auto *device = static_cast<ID3D12Device *>(SDL_GetPointerProperty(props, SDL_PROP_RENDERER_D3D12_DEVICE_POINTER, nullptr));
		SDL_SharedObject *dll = SDL_LoadObject("dxgi.dll");
		using Create = HRESULT(WINAPI *)(REFIID, void **);
		const auto create = dll ? reinterpret_cast<Create>(SDL_LoadFunction(dll, "CreateDXGIFactory1")) : nullptr;
		std::string result;
		IDXGIFactory4 *factory = nullptr;
		IDXGIAdapter *adapter = nullptr;
		if (device && create && SUCCEEDED(create(__uuidof(IDXGIFactory4), reinterpret_cast<void **>(&factory)))) {
			if (SUCCEEDED(factory->EnumAdapterByLuid(device->GetAdapterLuid(), __uuidof(IDXGIAdapter), reinterpret_cast<void **>(&adapter))))
				result = describe(adapter);
			factory->Release();
		}
		return result;   // (dxgi.dll stays loaded: SDL's renderer uses it)
	}
#endif
#ifdef __APPLE__
	if (name == "metal") {   // [layer.device.name UTF8String], by the Objective-C runtime's C functions
		void *layer = SDL_GetRenderMetalLayer(renderer);
		void *send = dlsym(RTLD_DEFAULT, "objc_msgSend"), *sel = dlsym(RTLD_DEFAULT, "sel_registerName");
		if (!layer || !send || !sel) return std::string();
		using Selector = void *(*)(const char *);
		using Send = void *(*)(void *, void *);
		const auto msg = [&](void *object, const char *selector) {
			return object ? reinterpret_cast<Send>(send)(object, reinterpret_cast<Selector>(sel)(selector)) : nullptr;
		};
		const char *s = static_cast<const char *>(msg(msg(msg(layer, "device"), "name"), "UTF8String"));
		return s ? std::string(s) : std::string();
	}
#endif
	return std::string();
}

std::string Host::info() const {
	const Impl &h = *impl_;
	int w = 0, hh = 0, pw = 0, ph = 0;
	SDL_GetWindowSize(h.window, &w, &hh);
	SDL_GetWindowSizeInPixels(h.window, &pw, &ph);
	const std::string adapter = adapterOf(h.renderer);
	char buf[320];
	std::snprintf(buf, sizeof buf, "SDL %d.%d.%d, renderer %s%s%s%s, vsync %s, window %dx%d (%dx%d pixels)",
		SDL_VERSIONNUM_MAJOR(SDL_GetVersion()), SDL_VERSIONNUM_MINOR(SDL_GetVersion()), SDL_VERSIONNUM_MICRO(SDL_GetVersion()),
		SDL_GetRendererName(h.renderer), adapter.empty() ? "" : " (", adapter.c_str(), adapter.empty() ? "" : ")", h.vsync ? "on" : "off",
		w, hh, pw, ph);
	return buf;
}

std::string Host::displayModes() const {
	const SDL_DisplayID display = SDL_GetDisplayForWindow(impl_->window);
	const SDL_DisplayMode *desktop = SDL_GetDesktopDisplayMode(display);
	if (!desktop) return "no display mode";
	char buf[160];
	std::snprintf(buf, sizeof buf, "desktop %dx%d (x%.2f) at %.2f Hz; full screen modes at that size:", desktop->w,
		desktop->h, desktop->pixel_density, desktop->refresh_rate);
	std::string s = buf;
	int count = 0;
	SDL_DisplayMode **modes = SDL_GetFullscreenDisplayModes(display, &count);
	for (int i = 0; i < count; i++) {
		const SDL_DisplayMode *m = modes[i];
		if (m->w != desktop->w || m->h != desktop->h) continue;
		std::snprintf(buf, sizeof buf, " %.2f Hz (x%.2f)", m->refresh_rate, m->pixel_density);
		s += buf;
	}
	SDL_free(modes);
	return s;
}

double Host::refreshRate() const {
	const SDL_DisplayMode *mode = SDL_GetCurrentDisplayMode(SDL_GetDisplayForWindow(impl_->window));
	if (!mode) return 0;
	if (mode->refresh_rate_numerator > 0 && mode->refresh_rate_denominator > 0)
		return double(mode->refresh_rate_numerator) / mode->refresh_rate_denominator;
	return mode->refresh_rate;
}

bool Host::poll(Event &out) {
	Impl &h = *impl_;
	SDL_Event e;
	while (SDL_PollEvent(&e)) {
		out = Event();
		switch (e.type) {
		case SDL_EVENT_QUIT:
			out.type = Event::Type::Quit;
			return true;
		case SDL_EVENT_KEY_DOWN:
			out.type = Event::Type::KeyDown;
			out.key = keyFromEvent(e.key.key);
			out.repeat = e.key.repeat;
			out.alt = (e.key.mod & SDL_KMOD_ALT) != 0;
			out.shift = (e.key.mod & SDL_KMOD_SHIFT) != 0;
			out.ctrl = (e.key.mod & SDL_KMOD_CTRL) != 0;
			return true;
		case SDL_EVENT_MOUSE_WHEEL:
			out.type = Event::Type::MouseWheel;
			out.wheel = e.wheel.y;
			return true;
		case SDL_EVENT_GAMEPAD_ADDED:
			if (SDL_Gamepad *pad = SDL_OpenGamepad(e.gdevice.which)) h.pads.push_back(pad);
			break;
		case SDL_EVENT_GAMEPAD_REMOVED:
			for (size_t i = 0; i < h.pads.size(); i++)
				if (SDL_GetGamepadID(h.pads[i]) == e.gdevice.which) {
					SDL_CloseGamepad(h.pads[i]);
					h.pads.erase(h.pads.begin() + long(i));
					break;
				}
			break;
		case SDL_EVENT_MOUSE_BUTTON_DOWN:
		case SDL_EVENT_WINDOW_ENTER_FULLSCREEN:
			h.hidePointer();
			break;
		case SDL_EVENT_WINDOW_LEAVE_FULLSCREEN:
			h.fitHeight(h.windowedW);   // also when the system took the window out of full screen
			break;
		case SDL_EVENT_MOUSE_MOTION:
			if (!SDL_CursorVisible()) {
				// When the window changes size or place (going full screen), the pointer stays
				// where it is on the screen, but its position in the window changes and SDL
				// reports that as motion. Only moving it on the screen, more than a shake of the
				// mouse, shows it again.
				float x, y;
				SDL_GetGlobalMouseState(&x, &y);
				const float dx = x - h.hiddenX, dy = y - h.hiddenY;
				if (dx * dx + dy * dy >= kPointerMoveDistance * kPointerMoveDistance) SDL_ShowCursor();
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
	SDL_Gamepad *p = impl_->pads[size_t(index)];
	g.stickX = std::max(SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_LEFTX) / 32767.0f, -1.0f);
	g.stickY = std::max(SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_LEFTY) / 32767.0f, -1.0f);
	if (SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_DPAD_UP)) g.stick &= ~1;
	if (SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_DPAD_DOWN)) g.stick &= ~2;
	if (SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_DPAD_LEFT)) g.stick &= ~4;
	if (SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_DPAD_RIGHT)) g.stick &= ~8;
	g.fire = SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_SOUTH) || SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_EAST) ||
		SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_NORTH) || SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_RIGHT_TRIGGER) > 16000;
	g.x = SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_WEST);
	g.start = SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_START);
	g.select = SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_BACK);
	g.leftShoulder = SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_LEFT_SHOULDER);
	g.rightShoulder = SDL_GetGamepadButton(p, SDL_GAMEPAD_BUTTON_RIGHT_SHOULDER);
	g.leftTrigger = SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_LEFT_TRIGGER) > 16000;
	return g;
}

void Host::setTitle(const std::string &title) { SDL_SetWindowTitle(impl_->window, title.c_str()); }

bool Host::noDesktop() const {
	const char *driver = SDL_GetCurrentVideoDriver();
	return driver && !SDL_strcmp(driver, "kmsdrm");
}

bool Host::fullscreen() const { return (SDL_GetWindowFlags(impl_->window) & SDL_WINDOW_FULLSCREEN) != 0; }

// Full screen on the desktop's resolution (SDL3 changes the video mode only when asked to).
// The pointer is hidden by the SDL_EVENT_WINDOW_ENTER_FULLSCREEN event.
void Host::setFullscreen(bool on) {
	Impl &h = *impl_;
	if (on == fullscreen()) return;
	if (on) {
		int ht = 0;
		SDL_GetWindowSize(h.window, &h.windowedW, &ht);
	}
	SDL_SetWindowFullscreen(h.window, on);
	SDL_SyncWindow(h.window);
	if (!on) h.fitHeight(h.windowedW);   // the view may have changed while in full screen
}

void Host::setPixelAspect(double pixelAspect) { impl_->pixelAspect = pixelAspect; }

// SDL3 keeps the mode with the window and uses it whenever the window is in full screen.
bool Host::setRefreshRate(double hz) {
	SDL_Window *window = impl_->window;
#ifdef SDL_PLATFORM_WINRT
	// on the Xbox the display's full screen modes are the TV's (SDL3 with UWP, uwp/README.md);
	// on a PC an app under UWP does not take over the monitor
	if (SDL_GetWinRTDeviceFamily() != SDL_WINRT_DEVICEFAMILY_XBOX) return false;
#endif
	const SDL_DisplayMode *found = nullptr;
	SDL_DisplayMode **modes = nullptr;
	if (hz > 0) {
		// the desktop's resolution, a rate of about hz or a multiple of it (60 may be 59.94,
		// 120 119.88), the one nearest the desktop's rate
		const SDL_DisplayID display = SDL_GetDisplayForWindow(window);
		const SDL_DisplayMode *desktop = SDL_GetDesktopDisplayMode(display);
		int count = 0;
		modes = SDL_GetFullscreenDisplayModes(display, &count);
		for (int i = 0; i < count && desktop; i++) {
			const SDL_DisplayMode *m = modes[i];
			const int k = int(m->refresh_rate / hz + 0.5);
			if (m->w == desktop->w && m->h == desktop->h && m->pixel_density == desktop->pixel_density && k >= 1 &&
					std::abs(m->refresh_rate / k - hz) < 0.5 &&
					(!found || std::abs(m->refresh_rate - desktop->refresh_rate) < std::abs(found->refresh_rate - desktop->refresh_rate)))
				found = m;
		}
	}
	bool ok = SDL_SetWindowFullscreenMode(window, found) && (found || hz <= 0);
	SDL_free(modes);
#ifdef SDL_PLATFORM_WINRT
	SDL_SetWindowFullscreen(window, true);
#endif
	if (fullscreen()) SDL_SyncWindow(window);
	return ok;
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
	SDL_SetTextureScaleMode(t, SDL_SCALEMODE_NEAREST);
	SDL_SetTextureBlendMode(t, opaque ? SDL_BLENDMODE_NONE : SDL_BLENDMODE_BLEND);
	m.layerTextures.push_back(t);
	return int(m.layerTextures.size()) - 1;
}

void Host::setTexture(int id, int y, int h, const uint32_t *argb) {
	SDL_Texture *t = impl_->layerTextures[size_t(id)];
	float w = 0, th = 0;
	SDL_GetTextureSize(t, &w, &th);
	const SDL_Rect rect{0, y, int(w), h};
	SDL_UpdateTexture(t, &rect, argb, int(w) * int(sizeof(uint32_t)));
}

void Host::setTextureRect(int id, int x, int y, int w, int h, const uint32_t *argb) {
	const SDL_Rect rect{x, y, w, h};
	SDL_UpdateTexture(impl_->layerTextures[size_t(id)], &rect, argb, w * int(sizeof(uint32_t)));
}

int Host::makeIndexedTexture(int w, int h, bool opaque) {
	// (testing: RR_NO_PALETTE set, the way without palette textures, as on SDL2)
	if (SDL_getenv("RR_NO_PALETTE")) return -1;
#if SDL_VERSION_ATLEAST(3, 4, 0)
	Impl &m = *impl_;
	SDL_Texture *t = SDL_CreateTexture(m.renderer, SDL_PIXELFORMAT_INDEX8, SDL_TEXTUREACCESS_STATIC, w, h);
	if (!t) return -1;
	SDL_Palette *p = SDL_CreatePalette(256);
	if (!p || !SDL_SetTexturePalette(t, p)) {
		if (p) SDL_DestroyPalette(p);
		SDL_DestroyTexture(t);
		return -1;
	}
	m.palettes.push_back(p);
	SDL_SetTextureScaleMode(t, SDL_SCALEMODE_NEAREST);
	SDL_SetTextureBlendMode(t, opaque ? SDL_BLENDMODE_NONE : SDL_BLENDMODE_BLEND);
	m.layerTextures.push_back(t);
	return int(m.layerTextures.size()) - 1;
#else
	(void)w;
	(void)h;
	(void)opaque;
	return -1;
#endif
}

void Host::setIndexedTexture(int id, int y, int h, const uint8_t *indices) {
	SDL_Texture *t = impl_->layerTextures[size_t(id)];
	float w = 0, th = 0;
	SDL_GetTextureSize(t, &w, &th);
	const SDL_Rect rect{0, y, int(w), h};
	SDL_UpdateTexture(t, &rect, indices, int(w));
}

void Host::setIndexedTexture(int id, int x, int y, int w, int h, const uint8_t *indices) {
	const SDL_Rect rect{x, y, w, h};
	SDL_UpdateTexture(impl_->layerTextures[size_t(id)], &rect, indices, w);
}

void Host::setTexturePalette(int id, const uint32_t argb[256]) {
#if SDL_VERSION_ATLEAST(3, 4, 0)
	SDL_Palette *p = SDL_GetTexturePalette(impl_->layerTextures[size_t(id)]);
	if (!p) return;
	SDL_Color colours[256];
	for (int c = 0; c < 256; c++)
		colours[c] = SDL_Color{Uint8(argb[c] >> 16), Uint8(argb[c] >> 8), Uint8(argb[c]), Uint8(argb[c] >> 24)};
	SDL_SetPaletteColors(p, colours, 0, 256);
#else
	(void)id;
	(void)argb;
#endif
}

bool Host::beginLayers(uint32_t rgb) {
	Impl &m = *impl_;
	if (!m.layers) {
		m.layers = SDL_CreateTexture(m.renderer, SDL_PIXELFORMAT_ARGB8888, SDL_TEXTUREACCESS_TARGET, m.width, m.height);
		if (!m.layers) return false;
		SDL_SetTextureBlendMode(m.layers, SDL_BLENDMODE_NONE);
	}
	if (!SDL_SetRenderTarget(m.renderer, m.layers)) return false;
	SDL_SetRenderClipRect(m.renderer, nullptr);
	SDL_SetRenderDrawColor(m.renderer, uint8_t(rgb >> 16), uint8_t(rgb >> 8), uint8_t(rgb), 255);
	SDL_RenderClear(m.renderer);
	return true;
}

void Host::layerClip(int x, int y, int w, int h) {
	const SDL_Rect r{x, y, w, h};
	SDL_SetRenderClipRect(impl_->renderer, w > 0 ? &r : nullptr);
}

void Host::layerTexture(int id, int sx, int sy, int sw, int sh, int dx, int dy, int dw, int dh, uint32_t mod) {
	SDL_Texture *t = impl_->layerTextures[size_t(id)];
	SDL_SetTextureColorMod(t, uint8_t(mod >> 16), uint8_t(mod >> 8), uint8_t(mod));
	const SDL_FRect src{float(sx), float(sy), float(sw), float(sh)}, dst{float(dx), float(dy), float(dw), float(dh)};
	SDL_RenderTexture(impl_->renderer, t, &src, &dst);
}

void Host::layerFill(int x, int y, int w, int h, uint32_t rgb) {
	SDL_SetRenderDrawColor(impl_->renderer, uint8_t(rgb >> 16), uint8_t(rgb >> 8), uint8_t(rgb), 255);
	const SDL_FRect r{float(x), float(y), float(w), float(h)};
	SDL_RenderFillRect(impl_->renderer, &r);
}

void Host::layerPixels(int y, int h) {
	Impl &m = *impl_;
	const SDL_Rect rows{0, y, m.width, h};
	SDL_UpdateTexture(m.texture, &rows, m.pixels.data() + size_t(y) * size_t(m.width), m.width * int(sizeof(uint32_t)));
	SDL_SetTextureScaleMode(m.texture, SDL_SCALEMODE_NEAREST);
	const SDL_FRect r{0, float(y), float(m.width), float(h)};
	SDL_Rect clip;
	const bool clipped = SDL_GetRenderClipRect(m.renderer, &clip) && !SDL_RectEmpty(&clip);
	SDL_SetRenderClipRect(m.renderer, nullptr);
	SDL_RenderTexture(m.renderer, m.texture, &r, &r);
	if (clipped) SDL_SetRenderClipRect(m.renderer, &clip);
}

void Host::endLayers() {
	Impl &m = *impl_;
	SDL_SetRenderClipRect(m.renderer, nullptr);
	SDL_SetRenderTarget(m.renderer, nullptr);
	m.showLayers = true;
}

bool Host::readLayers(std::vector<uint32_t> &rgb) {
	Impl &m = *impl_;
	if (!m.layers || !SDL_SetRenderTarget(m.renderer, m.layers)) return false;
	SDL_Surface *s = SDL_RenderReadPixels(m.renderer, nullptr);
	SDL_SetRenderTarget(m.renderer, nullptr);
	if (!s) return false;
	SDL_Surface *c = SDL_ConvertSurface(s, SDL_PIXELFORMAT_XRGB8888);
	SDL_DestroySurface(s);
	if (!c) return false;
	rgb.resize(size_t(m.width) * size_t(m.height));
	for (int y = 0; y < m.height; y++) {
		const uint32_t *row = reinterpret_cast<const uint32_t *>(static_cast<const uint8_t *>(c->pixels) + size_t(y) * size_t(c->pitch));
		for (int x = 0; x < m.width; x++) rgb[size_t(y) * size_t(m.width) + size_t(x)] = row[x] & 0xFFFFFF;
	}
	SDL_DestroySurface(c);
	return true;
}

bool Host::savePicture(const char *bmpPath) {
	impl_->draw();
	SDL_Surface *shot = SDL_RenderReadPixels(impl_->renderer, nullptr);
	if (!shot) return false;
	const bool ok = SDL_SaveBMP(shot, bmpPath);
	SDL_DestroySurface(shot);
	return ok;
}

void Host::playSound(const int16_t *samples, size_t count) {
	Impl &h = *impl_;
	if (!h.audio || count == 0) return;
	if (SDL_GetAudioStreamQueued(h.audio) > int(sizeof(int16_t)) * h.sampleRate / 5) SDL_ClearAudioStream(h.audio);
	SDL_PutAudioStreamData(h.audio, samples, int(count * sizeof(int16_t)));
	h.lastSample = samples[count - 1];
}

static bool SDLCALL liveResizeWatch(void *data, SDL_Event *e) {
	auto *f = static_cast<std::function<void()> *>(data);
	// (data1 1: sent from the system's loop holding the window, SDL_OnWindowLiveResizeUpdate)
	if (e->type == SDL_EVENT_WINDOW_EXPOSED && e->window.data1 == 1 && *f) (*f)();
	return true;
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
	SDL_PutAudioStreamData(h.audio, pad.data(), int(pad.size() * sizeof(int16_t)));
}

size_t Host::queuedSound() const {
	return impl_->audio ? size_t(std::max(0, SDL_GetAudioStreamQueued(impl_->audio))) / sizeof(int16_t) : 0;
}

uint64_t Host::ticksNs() { return SDL_GetTicksNS(); }

void Host::delayNs(uint64_t ns) { SDL_DelayNS(ns); }

std::string Host::basePath() {
	const char *path = SDL_GetBasePath();   // owned by SDL
	return path ? path : "";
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
	SDL_ShowSimpleMessageBox(SDL_MESSAGEBOX_ERROR, title, message.c_str(), nullptr);
}

}  // namespace host
