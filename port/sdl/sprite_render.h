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
// all in the order drawRiver() draws them, clipped to the river's area. The rest of the
// picture (the panel, the scrolling line) stays the host's pixels.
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

	void capture(const rr::Game &game, Frame &f) const;
	// The frame's river area into the host's layers (between beginLayers and endLayers);
	// palette: the 256 colours, 0xRRGGBB; viewLeft: the screen buffer's column at the
	// picture's x 0.
	void draw(Host &host, const Frame &f, const uint32_t palette[256], int viewLeft);

private:
	struct RingKey {
		Frame::Line line;
		uint8_t edge = 0, water = 0;
		uint32_t paletteHash = 0;
		bool operator==(const RingKey &o) const;
	};
	int picture(Host &host, uint16_t shapes, uint16_t colours, int rows, bool white, const uint32_t palette[256]);
	void ensurePalette(Host &host, const uint32_t palette[256]);

	const rr::Rom &rom_;
	static constexpr int kRing = 256;
	int ring_ = -1;                         // the ring's texture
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
};

}  // namespace host
