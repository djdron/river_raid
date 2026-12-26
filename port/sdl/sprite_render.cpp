// The river area drawn on the GPU (sprite_render.h). The numbers are drawRiver()'s
// (src/display.cpp): river lines 28..187 are the screen buffer's rows 20..179, its columns
// 24..359 shown; a dot of a sprite of size w (1, 2, 4 colour clocks) at clock hpos + b * w is
// 2 * w columns from column 2 * (hpos + b * w - 32).
#include "sprite_render.h"

#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#include "river_draw.h"
#include "status_bar.h"

namespace host {

namespace {

constexpr int kRiverFirstLine = 28, kRiverLines = 160;
constexpr int kFirstColumn = 24, kLastColumn = 359;   // the river's columns shown

int dotWidth(uint8_t size) { return (size & 3) == 3 ? 4 : (size & 3) == 1 ? 2 : 1; }

}  // namespace

bool SpriteRender::RingKey::operator==(const RingKey &o) const {
	const rr::Shores &a = line.shores, &b = o.line.shores;
	if (a.banks != b.banks || a.waters != b.waters) return false;
	for (int i = 0; i < a.banks; i++)
		if (a.bank[i].a != b.bank[i].a || a.bank[i].b != b.bank[i].b) return false;
	for (int i = 0; i < a.waters; i++)
		if (a.water[i].a != b.water[i].a || a.water[i].b != b.water[i].b) return false;
	// (the decorations are not in the ring: drawDecorations)
	return line.bank == o.line.bank && paletteHash == o.paletteHash;
}

void SpriteRender::capture(const rr::Game &g, Frame &f) const {
	const rr::River &river = g.river();
	f.valid = true;
	f.riverCount = river.count;
	f.screenOn = g.console().screenOn;
	f.lines.resize(std::min<size_t>(river.lines.size(), kRiverLines));
	for (size_t k = 0; k < f.lines.size(); k++) {
		Frame::Line &l = f.lines[k];
		l.shores = river.lines[k].shores;
		l.deco = rr::Decoration{};
		l.decoRow = 0;
		const long n = river.count - 1 - long(k);
		for (const rr::Decoration &d : river.decorations)
			if (n >= d.line && n < d.line + d.rows) {   // the last one, as River::lineBytes
				l.deco = d;
				l.decoRow = int(n - d.line);
			}
		l.bank = g.console().screenOn && k < river.lineBank.size() ? river.lineBank[k] : g.colourBank();
	}
	f.colourBank = g.colourBank();
	f.colourEdge = g.colourEdge();
	f.colourWater = g.colourWater();
	const rr::Objects &objs = g.world().objects;
	f.objects.clear();
	for (const rr::Game::ObjectRows &o : g.objRows()) {
		const rr::Slot &sl = objs.slot[size_t(o.slot)];
		if (sl.kind <= 1) continue;   // the ROM's empty shape: nothing drawn
		Frame::Object b;
		b.shapes = rom_.shapeAddress(sl.kind + ((sl.flags & rr::slotflag::kFacingLeft) ? 0x10 : 0));
		b.colours = rom_.coloursAddress(sl.type);
		b.height = rom_.objectHeight(sl.type);
		// its rows top, top - 1... from line first: the picture's (height down to 0) top row
		// height - top rows above it
		b.top = o.first - (b.height - o.top);
		b.x = o.x;
		b.size = o.size;
		f.objects.push_back(b);
	}
	f.spritesShown = g.spritesShown();
	if (!f.spritesShown) return;
	const rr::Plane &plane = g.plane();
	f.plane = rom_.planeShape(plane.frame);
	f.planeX = plane.x;
	f.planeColour = g.match().player ? 0x8E : 0x1E;
	f.bullet = g.bullet().shown();
	f.bulletTop = g.bullet().top();
	f.tank = rom_.tankShape(objs.tank.kind);
	f.tankX = objs.tank.x;
	f.tankY = objs.tank.y;
	f.missile = objs.missile.x != 0 && objs.missile.y >= 0x1C;
	f.missileX = objs.missile.x;
	f.missileY = objs.missile.y;
	f.shell = rom_.shellShape(objs.shell.frame);
	f.shellX = objs.shell.x;
	f.shellY = objs.shell.y;
	f.shellColour = objs.shell.colour;
}

void SpriteRender::ensurePalette(Host &host, const uint32_t palette[256]) {
	uint32_t h = 2166136261u;
	for (int c = 0; c < 256; c++) h = (h ^ palette[c]) * 16777619u;
	if (h == paletteHash_ && ring_ >= 0) return;
	paletteHash_ = h;
	if (ring_ < 0) {
		ring_ = host.makeIndexedTexture(rr::kRowWidth, kRing);
		indexed_ = ring_ >= 0;
		if (!indexed_) {
			ring_ = host.makeTexture(rr::kRowWidth, kRing, true);
			ringFlash_ = host.makeTexture(rr::kRowWidth, kRing, true);
		}
		ringKeys_.assign(kRing, RingKey{});
		ringValid_.assign(kRing, false);
	}
	if (!indexed_) std::fill(ringValid_.begin(), ringValid_.end(), false);   // (indices: only the palette changes)
}

void SpriteRender::objectColours(Host &host, int x, int y, int w, int h, const uint32_t palette[256]) {
	scratch_.resize(size_t(w * h));
	for (int r = 0; r < h; r++)
		for (int c = 0; c < w; c++) {
			const uint8_t i = objIndices_[size_t((y + r) * kObjAtlasWidth + x + c)];
			scratch_[size_t(r * w + c)] = i == kWhite ? 0xFFFFFFFFu : i ? 0xFF000000u | palette[objColour_[i]] : 0;
		}
	host.setTextureRect(objAtlas_, x, y, w, h, scratch_.data());
}

bool SpriteRender::objectPlace(Host &host, uint16_t shapes, uint16_t colours, int rows, const uint32_t palette[256]) {
	const auto key = std::make_tuple(shapes, colours, rows);
	if (objPlaces_.count(key)) return true;
	if (rows + 2 > kObjAtlasHeight) return false;
	if (objY_ + rows + 2 > kObjAtlasHeight) {   // the next column
		objX_ += 18;
		objY_ = 0;
	}
	// the colours this picture needs; false if the atlas or its indices are full
	if (objX_ + 18 > kObjAtlasWidth) return false;
	const bool white = !colours;
	int needed = 0;
	bool seen[256] = {};
	for (int r = 0; r < rows && !white; r++) {
		const uint8_t c = rom_.at(uint16_t(colours + r));
		if (!objIndex_[c] && !seen[c]) needed++;
		seen[c] = true;
	}
	if (objCount_ + needed > 256) return false;
	// the picture at (1, 1) of an 18 x (rows + 2) cell, its edges repeated around it
	const int w = 18, h = rows + 2;
	objScratch_.assign(size_t(w * h), 0);
	for (int r = 0; r < rows; r++) {
		const int i = white ? r : rows - 1 - r;   // the objects' tables are bottom up
		const uint8_t bits = rom_.at(uint16_t(shapes + i));
		uint8_t index = kWhite;
		if (!white) {
			const uint8_t c = rom_.at(uint16_t(colours + i));
			if (!objIndex_[c]) {
				objColour_[objCount_] = c;
				objIndex_[c] = uint8_t(objCount_++);
			}
			index = objIndex_[c];
		}
		uint8_t *row = &objScratch_[size_t(w * (r + 1))];
		for (int b = 0; b < 8; b++)
			if (bits & (0x80 >> b)) row[1 + 2 * b] = row[2 + 2 * b] = index;
		row[0] = row[1];
		row[17] = row[16];
	}
	std::memcpy(&objScratch_[0], &objScratch_[size_t(w)], size_t(w));
	std::memcpy(&objScratch_[size_t(w * (h - 1))], &objScratch_[size_t(w * (h - 2))], size_t(w));
	for (int r = 0; r < h; r++)
		std::memcpy(&objIndices_[size_t((objY_ + r) * kObjAtlasWidth + objX_)], &objScratch_[size_t(r * w)], size_t(w));
	if (objIndexed_) host.setIndexedTexture(objAtlas_, objX_, objY_, w, h, objScratch_.data());
	else objectColours(host, objX_, objY_, w, h, palette);
	objPlaces_.emplace(key, std::make_pair(objX_ + 1, objY_ + 1));
	objY_ += h;
	return true;
}

// All the pictures into the atlas at the start, as the Next's and TS-Conf's ports make their
// sprites' (src/pics.asm, obj_pics and pl_frames): for each type 7-15 (the objects placed)
// the kinds it can have (its own, those nextKind() animates it into (kinds below $0C), an
// explosion's (2, 3 and on)), each also mirrored, in the type's colours, height + 1 rows; the
// plane's 10 frames, the tank's 8 and the shell's 7, white.
void SpriteRender::allPictures(Host &host, const uint32_t palette[256]) {
	const auto make = [&](uint16_t shapes, uint16_t colours, int rows) {
		if (!objectPlace(host, shapes, colours, rows, palette)) fail(shapes, colours, rows, "does not fit in the atlas");
	};
	for (uint8_t type = 7; type < 16; type++) {
		bool reach[16] = {};
		reach[type] = reach[2] = reach[3] = true;
		for (int pass = 0; pass < 16; pass++)
			for (uint8_t k = 0; k < 12; k++)
				if (reach[k]) reach[rom_.nextKind(k) & 15] = true;
		for (int k = 2; k < 16; k++)   // (0, 1: the empty shape, not drawn)
			if (reach[k])
				for (int mirrored : {0, 0x10})
					make(rom_.shapeAddress(k + mirrored), rom_.coloursAddress(type), rom_.objectHeight(type) + 1);
	}
	for (int i = 0; i < 10; i++) make(rom_.planeShape(i), 0, 14);
	for (int i = 0; i < 8; i++) make(rom_.tankShape(i), 0, 11);
	for (int i = 0; i < 7; i++) make(rom_.shellShape(i), 0, 16);
}

void SpriteRender::objectFind(uint16_t shapes, uint16_t colours, int rows, int &x, int &y) const {
	const auto it = objPlaces_.find(std::make_tuple(shapes, colours, rows));
	if (it == objPlaces_.end()) fail(shapes, colours, rows, "is not in the atlas");
	x = it->second.first;
	y = it->second.second;
}

// A picture the atlas cannot have: the error shown, the program ended (allPictures() missed
// a picture the game draws, or the atlas is too small for them).
void SpriteRender::fail(uint16_t shapes, uint16_t colours, int rows, const char *what) {
	char text[160];
	std::snprintf(text, sizeof text, "GPU sprites: the picture of shapes $%04X, colours $%04X (0: white), %d rows %s.", shapes,
			colours, rows, what);
	Host::showError("River Raid", text);
	std::exit(1);
}

// The decorations' pictures into their atlas's indices, at the start: a picture for each
// width the generator can choose (the ROM's widths table, by the indices it uses: 0-7 on odd
// levels, by the river's width 2-$18 with an island's $0B added).
void SpriteRender::decoPictures(Host &host) {
	decoIndices_.assign(size_t(kDecoAtlasWidth) * kDecoAtlasHeight, 0);
	int y = 0;
	for (int i = 0; i <= 0x18; i++) {
		const int width = rom_.decoWidth(i);
		bool made = false;
		for (const DecoPicture &p : decoPictures_) made |= p.width == width;
		if (made) continue;
		const int rows = rom_.decoRows(width);
		const uint16_t bitmap = rom_.decoBitmap(width);
		const int w = 8 * width + 2, h = rows + 2;
		if (w > kDecoAtlasWidth || y + h > kDecoAtlasHeight) {
			char text[120];
			std::snprintf(text, sizeof text, "GPU sprites: the decoration %d bytes wide, %d rows does not fit in its atlas.", width, rows);
			Host::showError("River Raid", text);
			std::exit(1);
		}
		uint8_t *cell = &decoIndices_[size_t(y) * kDecoAtlasWidth];
		for (int r = 0; r < rows; r++) {
			uint8_t *row = cell + size_t(rows - r) * kDecoAtlasWidth;   // the first row the lowest
			for (int b = 0; b < width; b++) {
				const uint8_t v = rom_.at(uint16_t(bitmap + r * width + b));
				for (int p = 0; p < 4; p++) {
					static constexpr uint8_t kIndex[4] = {1, 0, 2, 3};   // black, the bank (none), edge, water
					row[1 + 8 * b + 2 * p] = row[2 + 8 * b + 2 * p] = kIndex[(v >> (6 - 2 * p)) & 3];
				}
			}
			row[0] = row[1];
			row[w - 1] = row[w - 2];
		}
		std::memcpy(cell, cell + kDecoAtlasWidth, size_t(w));
		std::memcpy(cell + size_t(h - 1) * kDecoAtlasWidth, cell + size_t(h - 2) * kDecoAtlasWidth, size_t(w));
		decoPictures_.push_back({bitmap, width, rows, y + 1});
		y += h;
	}
	if (decoIndexed_) host.setIndexedTexture(decoAtlas_[0], 0, kDecoAtlasHeight, decoIndices_.data());
}

// The atlas's indices into colours' atlas `atlas`: the edge and the water in these colours.
void SpriteRender::decoColours(Host &host, int atlas, uint8_t edge, uint8_t water, const uint32_t palette[256]) {
	const uint32_t argb[4] = {0, 0xFF000000u | palette[0], 0xFF000000u | palette[edge], 0xFF000000u | palette[water]};
	scratch_.resize(decoIndices_.size());
	for (size_t i = 0; i < decoIndices_.size(); i++) scratch_[i] = argb[decoIndices_[i]];
	host.setTexture(decoAtlas_[atlas], 0, kDecoAtlasHeight, scratch_.data());
}

// The decorations over the ring: each run of lines showing the same decoration's rows (a line
// shows the last one on it, as River::lineBytes), from its picture, at its byte (8 pixels a
// byte, none past the line's 48).
void SpriteRender::drawDecorations(Host &host, const Frame &f, const uint32_t palette[256], int viewLeft) {
	if (!decoTried_) {
		decoTried_ = true;
		decoAtlas_[0] = host.makeIndexedTexture(kDecoAtlasWidth, kDecoAtlasHeight, false);
		decoIndexed_ = decoAtlas_[0] >= 0;
		if (!decoIndexed_)
			for (int &t : decoAtlas_) t = host.makeTexture(kDecoAtlasWidth, kDecoAtlasHeight, false);
		decoPictures(host);
	}
	int atlas = 0;
	uint32_t mod = 0xFFFFFF;
	// the colours' atlases: the edge and the water, the flashing water
	static constexpr uint8_t kDecoEdge[2] = {rr::Game::kColourEdge, rr::Game::kColourEdge},
		kDecoWater[2] = {rr::Game::kColourWater, rr::Game::kColourWaterFlash};
	if (decoIndexed_) {
		const uint32_t argb[4] = {0, 0xFF000000u | palette[0], 0xFF000000u | palette[f.colourEdge], 0xFF000000u | palette[f.colourWater]};
		if (std::memcmp(argb, decoPalette_, sizeof argb)) {
			uint32_t all[256] = {};
			std::memcpy(all, argb, sizeof argb);
			host.setTexturePalette(decoAtlas_[0], all);
			std::memcpy(decoPalette_, argb, sizeof argb);
		}
	} else {
		if (decoDrawnHash_ != paletteHash_) {   // at the start, and for another palette
			for (int a = 0; a < 2; a++) decoColours(host, a, kDecoEdge[a], kDecoWater[a], palette);
			decoDrawnHash_ = paletteHash_;
		}
		atlas = -1;
		for (int a = 0; a < 2; a++)
			if (f.colourEdge == kDecoEdge[a] && f.colourWater == kDecoWater[a]) atlas = a;
		if (!f.colourEdge && !f.colourWater) {   // the screen being cleared: black
			atlas = 0;
			mod = 0;
		}
		if (atlas < 0) {
			char text[120];
			std::snprintf(text, sizeof text, "GPU sprites: no decorations' atlas for the edge $%02X and the water $%02X.", f.colourEdge,
					f.colourWater);
			Host::showError("River Raid", text);
			std::exit(1);
		}
	}
	if (decoAtlas_[atlas] < 0) return;
	const int top = kRiverFirstLine - 8;
	const int lines = int(f.lines.size());
	for (int k = 0; k < lines;) {
		const rr::Decoration &d = f.lines[size_t(k)].deco;
		if (!d.width) {
			k++;
			continue;
		}
		// the run: older lines (k up) show its rows down to 0
		int end = k + 1;
		while (end < lines && f.lines[size_t(end)].deco.width && f.lines[size_t(end)].deco.line == d.line &&
				f.lines[size_t(end)].deco.bitmap == d.bitmap)
			end++;
		const DecoPicture *pic = nullptr;
		for (const DecoPicture &p : decoPictures_)
			if (p.width == d.width && p.bitmap == d.bitmap) pic = &p;
		if (!pic) {
			char text[120];
			std::snprintf(text, sizeof text, "GPU sprites: the decoration %d bytes wide at $%04X is not in its atlas.", d.width, d.bitmap);
			Host::showError("River Raid", text);
			std::exit(1);
		}
		const int rowTop = f.lines[size_t(k)].decoRow;   // the run's top line's row
		const int w = 8 * std::min<int>(d.width, rr::kLineBytes - d.pos);
		if (w > 0)
			host.layerTexture(decoAtlas_[atlas], 1, pic->y + (pic->rows - 1 - rowTop), w, end - k, 8 * d.pos - viewLeft, top + k, w, end - k,
					mod);
		k = end;
	}
}

void SpriteRender::capture(const rr::Charsets &cs, const uint8_t panel[rr::kPanelBytes], uint8_t fuel,
		const rr::Scroller &scroller, uint8_t logoX, bool pal, Status &s, const uint8_t colours[4]) {
	s.valid = true;
	s.charsets = &cs;
	std::memcpy(s.panel, panel, rr::kPanelBytes);
	s.fuel = fuel;
	s.scroller = scroller;
	s.logoX = logoX;
	s.pal = pal;
	std::memcpy(s.colours, colours, 4);
}

// drawStatusBar()'s order: the grey, the needle, the panel's characters over them, the logo,
// the scrolling line over it; all clipped to columns kVisFirst..kVisLast (its plot()).
void SpriteRender::drawStatus(Host &host, const Status &s, const uint32_t palette[256], int viewLeft) {
	if (!s.valid || !s.charsets) return;
	const rr::StatusLayout &layout = rr::statusLayout(s.pal);
	const int top = rr::kRiverTop + rr::kRiverRows;
	host.layerClip(rr::kVisFirst - viewLeft, top, rr::kVisLast + 1 - rr::kVisFirst, rr::kScreenHeight - top);
	host.layerFill(rr::kBackFirst - viewLeft, rr::kPanelTop, rr::kBackLast + 1 - rr::kBackFirst,
			layout.panelBottom + 1 - rr::kPanelTop, palette[0x06]);
	host.layerFill(2 * (rr::needlePosition(s.fuel) - 32) - viewLeft, layout.needleTop, 4, 10, palette[0x1E]);

	// the atlas: each shape of both sets once (the character sets do not change while running,
	// the colours are the colour modulation's: drawn once)
	constexpr int kAtlasWidth = 64 * 16, kAtlasRows = 2;
	if (atlas_ < 0) atlas_ = host.makeTexture(kAtlasWidth, 8 * kAtlasRows, false);
	if (atlas_ >= 0 && atlasCharsets_ != s.charsets) {
		scratch_.assign(size_t(kAtlasWidth * 8 * kAtlasRows), 0);
		const uint8_t *sets[2] = {s.charsets->panel, s.charsets->scroller};
		std::vector<const uint8_t *> shapes;   // the shapes placed, by place
		for (int set = 0; set < 2; set++)
			for (int c = 0; c < 64; c++) {
				const uint8_t *g = sets[set] + c * 8;
				uint8_t &place = atlasPlace_[set][c];
				if (std::all_of(g, g + 8, [](uint8_t b) { return b == 0; })) {
					place = 255;   // blank: nothing to draw
					continue;
				}
				size_t i = 0;
				while (i < shapes.size() && std::memcmp(shapes[i], g, 8)) i++;
				if (i == shapes.size()) {
					shapes.push_back(g);
					const int x0 = int(i % 64) * 16, y0 = int(i / 64) * 8;
					for (int row = 0; row < 8; row++)
						for (int bit = 0; bit < 8; bit++)
							if (g[row] & (0x80 >> bit))
								scratch_[size_t((y0 + row) * kAtlasWidth + x0 + 2 * bit)] =
										scratch_[size_t((y0 + row) * kAtlasWidth + x0 + 2 * bit + 1)] = 0xFFFFFFFFu;
				}
				place = uint8_t(i);
			}
		host.setTexture(atlas_, 0, 8 * kAtlasRows, scratch_.data());
		atlasCharsets_ = s.charsets;
	}
	// a character of a set: its shape's place in the atlas, in its colour, to column x of row y
	const auto character = [&](int set, uint8_t code, uint8_t colour, int x, int y) {
		const uint8_t place = atlasPlace_[set][code & 0x3F];
		if (place == 255 || atlas_ < 0) return;
		host.layerTexture(atlas_, (place % 64) * 16, (place / 64) * 8, 16, 8, x - viewLeft, y, 16, 8, palette[colour]);
	};
	for (int r = 0; r < 3; r++)
		for (int c = 0; c < 20; c++) {
			const uint8_t code = s.panel[r * 20 + c];
			character(0, code, s.colours[code >> 6], rr::kNormalLeft + 16 * c, layout.rows[r]);
		}

	for (int k = 0; k < 7; k++) {
		const uint32_t colour = palette[rom_.logoColour(6 - k)];
		const int y = layout.scrollerTop + k;
		host.layerFill(2 * (s.logoX - 32) - viewLeft, y, 48, 1, colour);
		host.layerFill(2 * (uint8_t(s.logoX + 0x15 - k) - 32) - viewLeft, y, 16, 1, colour);
	}

	for (int i = 0; i < rr::kScrollerChars; i++)   // (one colour: the codes' bits 7-6 do not matter)
		character(1, rom_.scrollerText(s.scroller.textLo + unsigned(i)), rr::kScrollerColour, 2 + 2 * s.scroller.fineScroll + 16 * i,
				layout.scrollerTop);
}

void SpriteRender::draw(Host &host, const Frame &f, const Status &s, const uint32_t palette[256], int viewLeft) {
	ensurePalette(host, palette);
	drawStatus(host, s, palette, viewLeft);
	if (!f.valid || ring_ < 0) return;
	const int top = kRiverFirstLine - 8;   // the river's first row in the screen buffer
	host.layerClip(kFirstColumn - viewLeft, top, kLastColumn + 1 - kFirstColumn, kRiverLines);

	// the lines: line k (0 the newest) is line number riverCount - 1 - k, in the ring's row by it
	const auto ringRow = [](long n) { return int((kRing - 1) - ((n % kRing) + kRing) % kRing); };
	// (the rows drawn again go up in runs, one upload a run: all 160 at once for another palette)
	const int lines = int(f.lines.size());
	// without palette textures: the ring of the frame's colours (the screen being cleared:
	// none drawn, the first shown black)
	int ring = ring_;
	uint32_t mod = 0xFFFFFF;
	const bool cleared = !indexed_ && !f.colourEdge && !f.colourWater;
	if (!indexed_) {
		if (cleared) mod = 0;
		else if (f.colourEdge == rr::Game::kColourEdge && f.colourWater == rr::Game::kColourWaterFlash) ring = ringFlash_;
		else if (f.colourEdge != rr::Game::kColourEdge || f.colourWater != rr::Game::kColourWater) {
			char text[120];
			std::snprintf(text, sizeof text, "GPU sprites: no ring for the edge $%02X and the water $%02X.", f.colourEdge, f.colourWater);
			Host::showError("River Raid", text);
			std::exit(1);
		}
	}
	if (indexed_) ringIndices_.resize(size_t(kRing) * rr::kRowWidth);
	else {
		scratch_.resize(size_t(kRing) * rr::kRowWidth);
		scratchFlash_.resize(size_t(kRing) * rr::kRowWidth);
	}
	std::vector<bool> dirty(size_t(kRing), false);
	for (int k = 0; k < (cleared ? 0 : lines); k++) {
		RingKey key;
		key.line = f.lines[size_t(k)];
		if (!indexed_) key.paletteHash = paletteHash_;   // (the colours in the pixels)
		const int row = ringRow(f.riverCount - 1 - k);
		if (ringValid_[size_t(row)] && ringKeys_[size_t(row)] == key) continue;
		uint8_t src[rr::kLineBytes];
		const Frame::Line &l = key.line;
		rr::lineBytes(rom_, l.shores, nullptr, 0, src);
		if (indexed_) {
			if (!bankIndex_[l.bank]) {
				if (indexCount_ > 255) {   // (more bank colours than indices: all made again)
					std::fill(std::begin(bankIndex_), std::end(bankIndex_), uint8_t(0));
					std::fill(ringValid_.begin(), ringValid_.end(), false);
					indexCount_ = 4;
					k = -1;
					continue;
				}
				indexColour_[indexCount_] = l.bank;
				bankIndex_[l.bank] = uint8_t(indexCount_++);
			}
			const uint8_t indices[4] = {0, bankIndex_[l.bank], 1, 2};
			uint8_t *out = &ringIndices_[size_t(row) * rr::kRowWidth];
			for (int b = 0; b < rr::kLineBytes; b++)
				for (int p = 0; p < 4; p++) out[8 * b + 2 * p] = out[8 * b + 2 * p + 1] = indices[(src[b] >> (6 - 2 * p)) & 3];
			ringKeys_[size_t(row)] = key;
			ringValid_[size_t(row)] = true;
			dirty[size_t(row)] = true;
			continue;
		}
		// into both rings
		const uint32_t colours[4] = {0xFF000000u | palette[0], 0xFF000000u | palette[l.bank],
			0xFF000000u | palette[rr::Game::kColourEdge], 0xFF000000u | palette[rr::Game::kColourWater]};
		const uint32_t flash = 0xFF000000u | palette[rr::Game::kColourWaterFlash];
		uint32_t *out = &scratch_[size_t(row) * rr::kRowWidth], *outFlash = &scratchFlash_[size_t(row) * rr::kRowWidth];
		for (int b = 0; b < rr::kLineBytes; b++)
			for (int p = 0; p < 4; p++) {
				const int v = (src[b] >> (6 - 2 * p)) & 3;
				out[8 * b + 2 * p] = out[8 * b + 2 * p + 1] = colours[v];
				outFlash[8 * b + 2 * p] = outFlash[8 * b + 2 * p + 1] = v == 3 ? flash : colours[v];
			}
		ringKeys_[size_t(row)] = key;
		ringValid_[size_t(row)] = true;
		dirty[size_t(row)] = true;
	}
	for (int row = 0; row < kRing;) {
		if (!dirty[size_t(row)]) {
			row++;
			continue;
		}
		int end = row;
		while (end < kRing && dirty[size_t(end)]) end++;
		if (indexed_) host.setIndexedTexture(ring_, row, end - row, &ringIndices_[size_t(row) * rr::kRowWidth]);
		else {
			host.setTexture(ring_, row, end - row, &scratch_[size_t(row) * rr::kRowWidth]);
			host.setTexture(ringFlash_, row, end - row, &scratchFlash_[size_t(row) * rr::kRowWidth]);
		}
		row = end;
	}
	if (indexed_) {   // the colours: 0 the background, 1 the edges, 2 the water, from 4 the banks
		uint32_t colours[256] = {};
		colours[0] = palette[0];
		colours[1] = palette[f.colourEdge];
		colours[2] = palette[f.colourWater];
		for (int i = 4; i < indexCount_; i++) colours[i] = palette[indexColour_[i]];
		if (!ringPaletteSet_ || std::memcmp(colours, ringPalette_, sizeof colours)) {
			uint32_t argb[256];
			for (int i = 0; i < 256; i++) argb[i] = 0xFF000000u | colours[i];
			host.setTexturePalette(ring_, argb);
			std::memcpy(ringPalette_, colours, sizeof colours);
			ringPaletteSet_ = true;
		}
	}
	if (lines > 0) {
		const int first = ringRow(f.riverCount - 1);
		const int part = std::min(lines, kRing - first);
		host.layerTexture(ring, viewLeft, first, rr::kRowWidth - viewLeft, part, 0, top, rr::kRowWidth - viewLeft, part, mod);
		if (part < lines)
			host.layerTexture(ring, viewLeft, 0, rr::kRowWidth - viewLeft, lines - part, 0, top + part, rr::kRowWidth - viewLeft, lines - part,
					mod);
	}

	drawDecorations(host, f, palette, viewLeft);

	// the objects, then the plane, its bullet, the tank, the missile, the shell
	if (!objAtlasTried_) {
		objAtlasTried_ = true;
		objAtlas_ = host.makeIndexedTexture(kObjAtlasWidth, kObjAtlasHeight, false);
		objIndexed_ = objAtlas_ >= 0;
		if (!objIndexed_) objAtlas_ = host.makeTexture(kObjAtlasWidth, kObjAtlasHeight, false, true);
		objIndices_.assign(size_t(kObjAtlasWidth) * kObjAtlasHeight, 0);
		if (objAtlas_ >= 0) allPictures(host, palette);
	}
	if (objAtlas_ < 0) return;
	// the pictures' places (all made at the start) and the palette set first, then drawn: the
	// objects', then the plane's, the tank's and the shell's (white)
	std::vector<std::pair<int, int>> places(f.objects.size());
	struct White {
		uint16_t shape;
		int rows;
		int x, y;
	} whites[3] = {{f.plane, 14, -1, -1}, {f.tank, 11, -1, -1}, {f.shell, 16, -1, -1}};
	for (size_t n = 0; n < f.objects.size(); n++) {
		const Frame::Object &o = f.objects[n];
		int x = -1, y = -1;
		objectFind(o.shapes, o.colours, o.height + 1, x, y);
		places[n] = {x, y};
	}
	if (f.spritesShown)
		for (White &w : whites) objectFind(w.shape, 0, w.rows, w.x, w.y);
	if (objIndexed_) {
		uint32_t argb[256] = {};   // index 0: transparent
		argb[kWhite] = 0xFFFFFFFFu;
		for (int i = kWhite + 1; i < objCount_; i++) argb[i] = 0xFF000000u | palette[objColour_[i]];
		if (!objPaletteSet_ || std::memcmp(argb, objPalette_, sizeof argb)) {
			host.setTexturePalette(objAtlas_, argb);
			std::memcpy(objPalette_, argb, sizeof argb);
			objPaletteSet_ = true;
		}
	} else if (objDrawnHash_ != paletteHash_) {   // another palette: the colours drawn again
		objectColours(host, 0, 0, kObjAtlasWidth, kObjAtlasHeight, palette);
		objDrawnHash_ = paletteHash_;
	}
	for (size_t n = 0; n < f.objects.size(); n++) {
		const Frame::Object &o = f.objects[n];
		if (places[n].first < 0) continue;
		const int rows = o.height + 1;
		host.layerTexture(objAtlas_, places[n].first, places[n].second, 16, rows, 2 * (o.x - 32) - viewLeft, o.top - 8,
				16 * dotWidth(o.size), rows);
	}
	if (!f.spritesShown) return;
	const auto white = [&](const White &w, uint8_t x, int line, uint8_t colour) {
		if (w.x >= 0) host.layerTexture(objAtlas_, w.x, w.y, 16, w.rows, 2 * (x - 32) - viewLeft, line - 8, 16, w.rows, palette[colour]);
	};
	white(whites[0], f.planeX, 0xAA, f.planeColour);
	if (f.bullet) host.layerFill(2 * (f.planeX + 4 - 32) - viewLeft, f.bulletTop - 8, 2, 8, palette[f.planeColour]);
	white(whites[1], f.tankX, f.tankY, 0x00);
	if (f.missile) host.layerFill(2 * (f.missileX - 32) - viewLeft, f.missileY - 8, 8, 1, palette[f.shellColour]);
	white(whites[2], f.shellX, f.shellY, f.shellColour);
}

}  // namespace host
