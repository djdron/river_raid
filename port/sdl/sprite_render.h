// The river area drawn on the GPU (render "sprites", G switches; the ZX Spectrum Next's and
// TS-Conf's way): what Game::drawRiver() draws pixel by pixel, put together from textures
// instead, by the host's layers (host.h):
// - the river's lines: a ring of 256 rows (a texture), each line drawn into its row once, when
//   it is new on screen or its colours changed; shown by two copies at the frame's scroll;
// - the banks' decorations (houses, roads, mountains): one picture for each width in an atlas
//   of their own (src/pics.asm's deco_pics on the Next and TS-Conf), its bank dots
//   transparent, the edge's and the water's in the colours of the frame (the water flashes
//   after a bridge is hit); each run of lines showing one decoration's rows copied from it;
// - each object (ships, helicopters, jets, balloons, fuel depots, bridges, explosions): a
//   picture made from the cartridge's shape and colour tables the first time it is needed, a
//   row's colour in it, 2 pixels a dot, stretched x2 or x4 for the wide ones;
// - the plane, the tank and its shell: white pictures of their shapes, coloured by the
//   texture's colour modulation (the shell's colour changes every 8 frames);
//   all these pictures in one atlas;
// - the plane's bullet and the helicopter's missile: filled rectangles;
// all in the order drawRiver() draws them, clipped to the river's area. Below it, what
// drawStatusBar() draws (src/status_bar.h), the same way:
// - the panel's grey, the fuel needle and the logo's rows: filled rectangles;
// - the panel's 3 rows of characters and the scrolling line's 25: each character copied from
//   one atlas of the shapes of both character sets (each shape once, white, drawn once), in
//   its colour by the texture's colour modulation, as ANTIC draws text from character codes;
//   the line at its fine scroll.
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
		uint8_t colours[4] = {};   // the panel's (rr::panelColours())
	};

	void capture(const rr::Game &game, Frame &f) const;
	static void capture(const rr::Charsets &cs, const uint8_t panel[rr::kPanelBytes], uint8_t fuel,
			const rr::Scroller &scroller, uint8_t logoX, bool pal, Status &s,
			const uint8_t colours[4] = rr::kPanelColours);
	// The frame's river area and the rows below it into the host's layers (between beginLayers
	// and endLayers); palette: the 256 colours, 0xRRGGBB; viewLeft: the screen buffer's column
	// at the picture's x 0.
	void draw(Host &host, const Frame &f, const Status &s, const uint32_t palette[256], int viewLeft);

private:
	struct RingKey {
		Frame::Line line;
		uint32_t paletteHash = 0;
		bool operator==(const RingKey &o) const;
	};
	void ensurePalette(Host &host, const uint32_t palette[256]);
	void drawDecorations(Host &host, const Frame &f, const uint32_t palette[256], int viewLeft);
	void drawStatus(Host &host, const Status &s, const uint32_t palette[256], int viewLeft);

	const rr::Rom &rom_;
	static constexpr int kRing = 256;
	static constexpr int kObjAtlasWidth = 128, kObjAtlasHeight = 256;   // the atlas: 7 columns of pictures
	int ring_ = -1;                         // the ring's texture
	// Without palette textures two rings of colours, each line drawn into both: the edge and
	// the water, the edge and the flashing water (a hit bridge); while the screen is cleared
	// (all colours 0) none drawn, the first shown black by the colour modulation.
	int ringFlash_ = -1;
	std::vector<uint32_t> scratchFlash_;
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
	// The pictures: one atlas, of colour indices where SDL has palette textures (3.4),
	// elsewhere of the colours themselves, drawn again from the indices kept here for another
	// palette. All made at the start (allPictures; a picture not made then is an error). Each
	// picture in a column 18 wide, top down, a column after another, with a border of its own edge's pixels around it (a picture
	// clipped at the river's edges samples its own edge there, as a texture of its own would);
	// index 0 transparent, 1 white (the plane's, the tank's and the shell's pictures, coloured
	// by the modulation), from 2 the Atari colours as they come.
	static constexpr uint8_t kWhite = 1;
	int objAtlas_ = -1;
	bool objAtlasTried_ = false;
	bool objIndexed_ = false;
	std::vector<uint8_t> objIndices_;       // the atlas's indices (both ways)
	uint32_t objDrawnHash_ = 0;             // the palette the colours' atlas was drawn in
	std::map<std::tuple<uint16_t, uint16_t, int>, std::pair<int, int>> objPlaces_;   // (shapes, colours (0: white), rows): x, y
	int objX_ = 0, objY_ = 0;
	uint8_t objIndex_[256] = {};            // an Atari colour's index, 0: none yet
	uint8_t objColour_[256] = {};           // the colour behind an index from 1
	int objCount_ = kWhite + 1;
	uint32_t objPalette_[256] = {};
	bool objPaletteSet_ = false;
	std::vector<uint8_t> objScratch_;
	// a picture made in the atlas (once), false if it does not fit: an object's (its tables
	// bottom up), or with colours 0 a white one (top down)
	bool objectPlace(Host &host, uint16_t shapes, uint16_t colours, int rows, const uint32_t palette[256]);
	// a picture's place in the atlas (its top left); one not there ends the program
	void objectFind(uint16_t shapes, uint16_t colours, int rows, int &x, int &y) const;
	[[noreturn]] static void fail(uint16_t shapes, uint16_t colours, int rows, const char *what);
	void allPictures(Host &host, const uint32_t palette[256]);
	// a rectangle of the atlas's indices into the colours' atlas
	void objectColours(Host &host, int x, int y, int w, int h, const uint32_t palette[256]);
	std::vector<uint32_t> scratch_;
	// The decorations' atlas: a picture for each width (3, 4, 5, 6, 8, 10 bytes), one under
	// another, 8 pixels a byte, its last row at the top (the bitmap's first row is the lowest),
	// a border of its own edge's pixels around it; the dots' values: 0 transparent (the bank's
	// dots: the bank's colour of each line under them), 1 black, 2 the edge, 3 the water. With
	// palette textures one atlas, its palette the frame's colours; else two of colours, both
	// made at the start: the edge and the water, the edge and the flashing water (a hit
	// bridge); drawn again only for another palette. While the screen is cleared (all colours
	// 0) the first, made black by the colour modulation (colour 0 is black in every palette).
	static constexpr int kDecoAtlasWidth = 128, kDecoAtlasHeight = 128;
	bool decoTried_ = false, decoIndexed_ = false;
	int decoAtlas_[2] = {-1, -1};
	uint32_t decoDrawnHash_ = 0;            // the palette the colours' atlases were drawn in
	uint32_t decoPalette_[4] = {};
	std::vector<uint8_t> decoIndices_;
	struct DecoPicture {
		uint16_t bitmap;
		int width, rows, y;   // bytes, rows, the picture's top in the atlas
	};
	std::vector<DecoPicture> decoPictures_;
	void decoPictures(Host &host);
	void decoColours(Host &host, int atlas, uint8_t edge, uint8_t water, const uint32_t palette[256]);
	// The atlas of the characters' shapes: the panel's and the scrolling line's character sets'
	// shapes, each shape once (the same letters in both sets, at other codes), 16 x 8 each, 64 in
	// a row, white; a code's place in it by set (0 the panel's, 1 the line's), 255: blank.
	int atlas_ = -1;
	const rr::Charsets *atlasCharsets_ = nullptr;
	uint8_t atlasPlace_[2][64] = {};
};

}  // namespace host
