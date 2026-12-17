// The river area drawn on the GPU (sprite_render.h). The numbers are drawRiver()'s
// (src/display.cpp): river lines 28..187 are the screen buffer's rows 20..179, its columns
// 24..359 shown; a dot of a sprite of size w (1, 2, 4 colour clocks) at clock hpos + b * w is
// 2 * w columns from column 2 * (hpos + b * w - 32).
#include "sprite_render.h"

#include <algorithm>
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
	const rr::Decoration &d = line.deco, &e = o.line.deco;
	if (d.width != e.width || (d.width && (d.pos != e.pos || d.rows != e.rows || d.bitmap != e.bitmap || line.decoRow != o.line.decoRow)))
		return false;
	return line.bank == o.line.bank && edge == o.edge && water == o.water && paletteHash == o.paletteHash;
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
		ring_ = host.makeTexture(rr::kRowWidth, kRing, true);
		ringKeys_.assign(kRing, RingKey{});
		ringValid_.assign(kRing, false);
	}
	std::fill(ringValid_.begin(), ringValid_.end(), false);
	// the objects' pictures carry their colours: made again
	for (auto &[key, p] : pictures_) {
		if (p.white) continue;
		scratch_.assign(size_t(16 * p.rows), 0);
		for (int r = 0; r < p.rows; r++) {
			const int i = p.rows - 1 - r;   // kept bottom up
			const uint8_t bits = rom_.at(uint16_t(p.shapes + i));
			const uint32_t c = 0xFF000000u | palette[rom_.at(uint16_t(p.colours + i))];
			for (int b = 0; b < 8; b++)
				if (bits & (0x80 >> b)) scratch_[size_t(16 * r + 2 * b)] = scratch_[size_t(16 * r + 2 * b + 1)] = c;
		}
		host.setTexture(p.texture, 0, p.rows, scratch_.data());
	}
}

// A picture of a shape: `rows` rows of 8 dots, 2 pixels a dot; white (coloured by the
// modulation) with its rows top down, or each row in its own colour with its rows bottom up
// (the objects' tables).
int SpriteRender::picture(Host &host, uint16_t shapes, uint16_t colours, int rows, bool white, const uint32_t palette[256]) {
	const auto key = std::make_tuple(shapes, white ? uint16_t(0) : colours, rows, white);
	const auto it = pictures_.find(key);
	if (it != pictures_.end()) return it->second.texture;
	const int t = host.makeTexture(16, rows, false);
	if (t < 0) return -1;
	scratch_.assign(size_t(16 * rows), 0);
	for (int r = 0; r < rows; r++) {
		const int i = white ? r : rows - 1 - r;
		const uint8_t bits = rom_.at(uint16_t(shapes + i));
		const uint32_t c = white ? 0xFFFFFFFFu : 0xFF000000u | palette[rom_.at(uint16_t(colours + i))];
		for (int b = 0; b < 8; b++)
			if (bits & (0x80 >> b)) scratch_[size_t(16 * r + 2 * b)] = scratch_[size_t(16 * r + 2 * b + 1)] = c;
	}
	host.setTexture(t, 0, rows, scratch_.data());
	pictures_.emplace(key, Picture{t, shapes, colours, rows, white});
	return t;
}

void SpriteRender::draw(Host &host, const Frame &f, const uint32_t palette[256], int viewLeft) {
	ensurePalette(host, palette);
	if (!f.valid || ring_ < 0) return;
	const int top = kRiverFirstLine - 8;   // the river's first row in the screen buffer
	host.layerClip(kFirstColumn - viewLeft, top, kLastColumn + 1 - kFirstColumn, kRiverLines);

	// the lines: line k (0 the newest) is line number riverCount - 1 - k, in the ring's row by it
	const auto ringRow = [](long n) { return int((kRing - 1) - ((n % kRing) + kRing) % kRing); };
	const int lines = int(f.lines.size());
	scratch_.resize(rr::kRowWidth);
	for (int k = 0; k < lines; k++) {
		RingKey key;
		key.line = f.lines[size_t(k)];
		key.edge = f.colourEdge;
		key.water = f.colourWater;
		key.paletteHash = paletteHash_;
		const int row = ringRow(f.riverCount - 1 - k);
		if (ringValid_[size_t(row)] && ringKeys_[size_t(row)] == key) continue;
		uint8_t src[rr::kLineBytes];
		const Frame::Line &l = key.line;
		rr::lineBytes(rom_, l.shores, l.deco.width ? &l.deco : nullptr, l.decoRow, src);
		const uint32_t colours[4] = {0xFF000000u | palette[0], 0xFF000000u | palette[l.bank], 0xFF000000u | palette[key.edge],
			0xFF000000u | palette[key.water]};
		for (int b = 0; b < rr::kLineBytes; b++)
			for (int p = 0; p < 4; p++) {
				const uint32_t c = colours[(src[b] >> (6 - 2 * p)) & 3];
				scratch_[size_t(8 * b + 2 * p)] = scratch_[size_t(8 * b + 2 * p + 1)] = c;
			}
		host.setTexture(ring_, row, 1, scratch_.data());
		ringKeys_[size_t(row)] = key;
		ringValid_[size_t(row)] = true;
	}
	if (lines > 0) {
		const int first = ringRow(f.riverCount - 1);
		const int part = std::min(lines, kRing - first);
		host.layerTexture(ring_, viewLeft, first, rr::kRowWidth - viewLeft, part, 0, top, rr::kRowWidth - viewLeft, part);
		if (part < lines) host.layerTexture(ring_, viewLeft, 0, rr::kRowWidth - viewLeft, lines - part, 0, top + part, rr::kRowWidth - viewLeft, lines - part);
	}

	// the objects, then the plane, its bullet, the tank, the missile, the shell
	for (const Frame::Object &o : f.objects) {
		const int rows = o.height + 1;
		const int t = picture(host, o.shapes, o.colours, rows, false, palette);
		if (t < 0) continue;
		const int w = dotWidth(o.size);
		host.layerTexture(t, 0, 0, 16, rows, 2 * (o.x - 32) - viewLeft, o.top - 8, 16 * w, rows);
	}
	if (!f.spritesShown) return;
	const auto white = [&](uint16_t shape, int rows, uint8_t x, int line, uint8_t colour) {
		const int t = picture(host, shape, 0, rows, true, palette);
		if (t >= 0) host.layerTexture(t, 0, 0, 16, rows, 2 * (x - 32) - viewLeft, line - 8, 16, rows, palette[colour]);
	};
	white(f.plane, 14, f.planeX, 0xAA, f.planeColour);
	if (f.bullet) host.layerFill(2 * (f.planeX + 4 - 32) - viewLeft, f.bulletTop - 8, 2, 8, palette[f.planeColour]);
	white(f.tank, 11, f.tankX, f.tankY, 0x00);
	if (f.missile) host.layerFill(2 * (f.missileX - 32) - viewLeft, f.missileY - 8, 8, 1, palette[f.shellColour]);
	white(f.shell, 16, f.shellX, f.shellY, f.shellColour);
}

}  // namespace host
