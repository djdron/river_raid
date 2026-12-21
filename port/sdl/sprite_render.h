// The river area drawn on the GPU (render "sprites", G switches; the ZX Spectrum Next's and
// TS-Conf's way): what Game::drawRiver() draws pixel by pixel, put together from textures
// instead, by the host's layers (host.h):
// - the river's lines: a ring of 256 rows (a texture), each line drawn into its row once, when
//   it is new on screen or its colours changed; shown by two copies at the frame's scroll;
// - each object (ships, helicopters, jets, balloons, fuel depots, bridges, explosions): a
//   picture made from the cartridge's shape and colour tables the first time it is needed, a
//   row's colour in it, 2 pixels a dot, stretched x2 or x4 for the wide ones;
// - the plane, the tank and its shell: white pictures of their shapes, coloured by the
//   texture's colour modulation (the shell's colour changes every 8 frames);
// - the plane's bullet and the helicopter's missile: filled rectangles;
// all in the order drawRiver() draws them, clipped to the river's area. Below it, what
// drawStatusBar() draws (src/status_bar.h), the same way:
// - the panel's grey, the fuel needle and the logo's rows: filled rectangles;
// - the panel's 3 rows of characters: a texture, drawn again when a character changes (the
//   score, the lives, the bridge);
// - the scrolling line: a texture of its 25 characters, drawn again when the line moves on by
//   a character (every 8 frames in the attract mode), shown at the fine scroll.
// So the host's pixels are not needed for the picture at all.
//
// capture() takes what the frame shows where drawRiver() would draw it (Game::afterDisplay):
// the lines' shores and decorations, the objects' places and the colours then (the game goes on
// before the picture is drawn, and a reset clears the river); draw() draws it.
#pragma once

#include <cstdint>
#include <map>
#include <tuple>
#include <vector>

#include "game.h"
#include "host.h"
#include "status_bar.h"

namespace host {

class SpriteRender {
public:
	explicit SpriteRender(const rr::Rom &rom) : rom_(rom) {}

	struct Frame {
		bool valid = false;
		long riverCount = 0;     // River::count when captured
		// the river's lines shown (at most 160, the newest first): what each is drawn from
		struct Line {
			rr::Shores shores;
			rr::Decoration deco;   // width 0: none
			int decoRow = 0;
			uint8_t bank = 0;      // its bank's colour
		};
		std::vector<Line> lines;
		bool screenOn = false;
		uint8_t colourBank = 0, colourEdge = 0, colourWater = 0;
		struct Object {
			uint16_t shapes = 0, colours = 0;   // its picture: shape and colour tables
			uint8_t height = 0;                  // rows - 1
			int top = 0;                         // the picture's top row's screen line
			uint8_t x = 0, size = 0;
		};
		std::vector<Object> objects;
		bool spritesShown = false;
		uint16_t plane = 0, tank = 0, shell = 0;   // shapes (0: none)
		uint8_t planeX = 0, planeColour = 0, tankX = 0, tankY = 0, shellX = 0, shellY = 0, shellColour = 0;
		bool bullet = false;
		int bulletTop = 0;
		bool missile = false;
		uint8_t missileX = 0, missileY = 0;
	};

	// What drawStatusBar() draws (its arguments), captured where it would draw it.
	struct Status {
		bool valid = false;
		const rr::Charsets *charsets = nullptr;
		uint8_t panel[rr::kPanelBytes] = {};
		uint8_t fuel = 0;
		rr::Scroller scroller;
		uint8_t logoX = 0;
		bool pal = false;
	};

	void capture(const rr::Game &game, Frame &f) const;
	static void capture(const rr::Charsets &cs, const uint8_t panel[rr::kPanelBytes], uint8_t fuel,
			const rr::Scroller &scroller, uint8_t logoX, bool pal, Status &s);
	// The frame's river area and the rows below it into the host's layers (between beginLayers
	// and endLayers); palette: the 256 colours, 0xRRGGBB; viewLeft: the screen buffer's column
	// at the picture's x 0.
	void draw(Host &host, const Frame &f, const Status &s, const uint32_t palette[256], int viewLeft);

private:
	struct RingKey {
		Frame::Line line;
		uint8_t edge = 0, water = 0;
		uint32_t paletteHash = 0;
		bool operator==(const RingKey &o) const;
	};
	int picture(Host &host, uint16_t shapes, uint16_t colours, int rows, bool white, const uint32_t palette[256]);
	void ensurePalette(Host &host, const uint32_t palette[256]);
	void drawStatus(Host &host, const Status &s, const uint32_t palette[256], int viewLeft);
	// a row of mode 6 characters into scratch_ (kNormalLeft's 2 pixels a colour clock), rows
	// 8 high, at row y of a picture `width` wide
	void mode6(const uint8_t *text, int count, const uint8_t *charset, const uint8_t colours[4],
			const uint32_t palette[256], int width, int y);

	const rr::Rom &rom_;
	static constexpr int kRing = 256;
	int ring_ = -1;                         // the ring's texture
	// The ring as colour indices where the renderer can (SDL 3.4): 0 the background, 1 the
	// edges, 2 the water, from 4 the banks' colours (each colour its index, as they come); the
	// ring's palette gives the colours, so a colour change (the water flashing after a bridge is
	// hit, another palette) only changes it, as a colour register on the Atari.
	bool indexed_ = false;
	uint8_t bankIndex_[256] = {};           // a bank colour's index, 0: none yet
	uint8_t indexColour_[256] = {};         // the colour behind an index from 4
	int indexCount_ = 4;
	uint32_t ringPalette_[256] = {};
	bool ringPaletteSet_ = false;
	std::vector<uint8_t> ringIndices_;
	std::vector<RingKey> ringKeys_;         // what each row holds
	std::vector<bool> ringValid_;
	uint32_t paletteHash_ = 0;
	struct Picture {
		int texture;
		uint16_t shapes, colours;
		int rows;
		bool white;
	};
	std::map<std::tuple<uint16_t, uint16_t, int, bool>, Picture> pictures_;
	std::vector<uint32_t> scratch_;
	// the panel's characters (3 rows) and the scrolling line's: their textures and what they hold
	int panelTexture_ = -1, scrollerTexture_ = -1;
	bool panelValid_ = false, scrollerValid_ = false;
	uint8_t panelShown_[rr::kPanelBytes] = {};
	const rr::Charsets *panelCharsets_ = nullptr, *scrollerCharsets_ = nullptr;
	uint8_t scrollerShown_ = 0;
};

}  // namespace host
