// The river part of the display: where the objects are this frame, the collisions, and the
// picture of the river. See game.h.
//
// The original shows every object with one hardware sprite (player 3), which its display list
// interrupt (DLI) moves down the river slot by slot, and reads the hardware's collision
// registers after each object. This port has no DLI (docs/DLI_REMOVAL.md, branch dli_removed):
// each object is at its own slot's y, cut to the river, and the collisions are plain geometry,
// each where the sprites' and the objects' rows touch at all (boxes first, then the dots). An
// object hit is the last such object down the screen (as the original's stores overwrite each
// other); the shell is not tested against a bridge. The others (bank, edge, plane and shell,
// missile and plane) hold slot 0 when they happen anywhere on the sprites' rows. An object's
// edge bit (helicopters, balloons, ships) from all its rows, each row by its first and last
// dots against the line's shores (no bit by bit, so an edge in a hole of a row counts); the
// other sprites against the bank and the edge (tank, plane, missile, bullet) the same way. The
// game differs from the original on 0.01-0.25% of frames (docs/DLI_REMOVAL.md, RR_GEOMCHECK on
// the branch dli_removal): a touch the original sees a frame later or not at all. The bank's
// colour by line, not by scanline: each line keeps the one it entered with (River::lineBank:
// the bridge's road rows, the two greens), so it never changes on screen.
#include <algorithm>

#include "game.h"
#include "objects.h"
#include "river_draw.h"

namespace rr {
namespace {

// First scanline of the river (display list: 8 + 8 + 4 blank lines, then mode E from 28).
constexpr int kRiverFirstLine = 28;
constexpr int kRiverLines = 160;
constexpr int kClocks = kLineBytes * 4;   // colour clocks of a line (one per playfield pixel)

// A sprite's row on a scanline: its graphics bits (`count`: 8 a player, 2 a missile), each 1,
// 2 or 4 colour clocks wide (size), and the clocks from its first to its last set bit
// (left..right-1, not clipped to the line).
struct Span {
	uint8_t bits = 0;
	int count = 0, hpos = 0, width = 1;
	int left = 0, right = 0;
};
int dotWidth(uint8_t size) { return (size & 3) == 3 ? 4 : (size & 3) == 1 ? 2 : 1; }
// The highest and the lowest set bit of each byte (for the spans: no loop over the bits)
struct BitEnds {
	uint8_t high[256] = {}, low[256] = {};
	constexpr BitEnds() {
		for (int v = 1; v < 256; v++) {
			int h = 7, l = 0;
			while (!(v & (1 << h))) h--;
			while (!(v & (1 << l))) l++;
			high[v] = uint8_t(h);
			low[v] = uint8_t(l);
		}
	}
};
constexpr BitEnds kBitEnds;
inline Span spriteSpan(uint8_t bits, int count, uint8_t hpos, uint8_t size) {
	Span sp;
	sp.bits = bits;
	sp.count = count;
	sp.hpos = hpos;
	sp.width = dotWidth(size);
	if (!bits) return sp;
	const BitEnds &e = kBitEnds;   // dot k of the row is bit count - 1 - k
	const int first = count - 1 - e.high[bits], last = count - 1 - e.low[bits];
	sp.left = hpos - 32 + first * sp.width;
	sp.right = hpos - 32 + (last + 1) * sp.width;
	return sp;
}

// A sprite's or an object's bounding box across: the clocks from the leftmost to the rightmost
// set dot over all its rows. Two whose boxes do not meet do not touch on any line.
struct XBox {
	int left = 1 << 30, right = -(1 << 30);
	void add(const Span &sp) {
		if (!sp.bits) return;
		left = std::min(left, sp.left);
		right = std::max(right, sp.right);
	}
	bool meets(const XBox &o) const { return left < o.right && o.left < right; }
};

// The colour clocks a sprite's row can reach, one bit each (hpos 0 to 255 and a row's width
// past it: not cut to the playfield, as the ZX ports' hit_setup)
struct Mask {
	uint64_t w[5] = {};
	void set(int from, int count) {   // clocks from..from+count-1 (from the playfield's start: -32 on)
		for (int x = from + 32; x < from + 32 + count; x++) w[x >> 6] |= uint64_t(1) << (x & 63);
	}
	bool operator&(const Mask &o) const {
		uint64_t m = 0;
		for (int i = 0; i < 5; i++) m |= w[i] & o.w[i];
		return m != 0;
	}
};
Mask spriteMask(const Span &sp) {
	Mask m;
	for (int b = 0; b < sp.count; b++)
		if (sp.bits & (1 << (sp.count - 1 - b))) m.set(sp.hpos + b * sp.width - 32, sp.width);
	return m;
}

// A line's numbers as the ZX ports keep them (8-bit colour clocks: 32 + the pixel): its
// water's two gaps and the two gaps between its bank's stretches (from the start to the end;
// {255, 255}: none; a flashing line, no bank: one gap over the whole line)
struct Gap { uint8_t s = 255, e = 255; };
struct LineGaps { Gap water[2], bank[2]; };
LineGaps gapsOf(const Shores &sh) {
	LineGaps g;
	for (int i = 0; i < sh.waters; i++) g.water[i] = {uint8_t(sh.water[i].a + 32), uint8_t(sh.water[i].b + 32)};
	if (sh.banks == 0) g.bank[0] = {32, uint8_t(32 + kClocks)};
	for (int i = 0; i + 1 < sh.banks; i++) g.bank[i] = {uint8_t(sh.bank[i].b + 32), uint8_t(sh.bank[i + 1].a + 32)};
	return g;
}

// A sprite's or an object's row against a line's numbers, as the ZX ports' dh_pf and ln_edge:
// the row's first dot's clock D and past its last E (X plus the dots', 8 bits, not cut to the
// playfield), no bit by bit (what lies between them counts even when it falls into a hole of
// the row). The edge: inside neither water gap, and over a bank gap; the bank: inside neither
// bank gap; either (`under`): inside neither water gap.
enum class Touch { edge, bank, under };
bool rowTouches(uint8_t bits, int count, uint8_t hpos, uint8_t size, const Shores *shores, Touch t) {
	if (!bits || !shores) return false;
	const int w = dotWidth(size);
	const BitEnds &ends = kBitEnds;   // dot k of the row is bit count - 1 - k
	const uint8_t d = uint8_t(hpos + (count - 1 - ends.high[bits]) * w), e = uint8_t(hpos + (count - ends.low[bits]) * w);
	const LineGaps g = gapsOf(*shores);
	auto inside = [&](const Gap &p) { return d >= p.s && p.e >= e; };
	auto over = [&](const Gap &p) { return d < p.e && p.s < e; };
	switch (t) {
	case Touch::edge: return !inside(g.water[0]) && !inside(g.water[1]) && (over(g.bank[0]) || over(g.bank[1]));
	case Touch::bank: return !inside(g.bank[0]) && !inside(g.bank[1]);
	default: return !inside(g.water[0]) && !inside(g.water[1]);
	}
}

// Two sprites' rows on a scanline: their spans, then bit by bit where they meet (anywhere:
// not cut to the playfield).
bool spritesTouch(uint8_t bitsA, int countA, uint8_t hposA, uint8_t sizeA, uint8_t bitsB, int countB, uint8_t hposB, uint8_t sizeB) {
	if (!bitsA || !bitsB) return false;
	const Span p = spriteSpan(bitsA, countA, hposA, sizeA), q = spriteSpan(bitsB, countB, hposB, sizeB);
	if (p.left >= q.right || q.left >= p.right) return false;
	return spriteMask(p) & spriteMask(q);
}

}  // namespace

void Game::display() {
	Objects &objs = world_.objects;
	scan_ = {};
	hit_ = Collisions();
	constexpr int kLines = 262;
	constexpr int kFirstLine = 24;
	const int endLine = 187;   // the river's last scanline
	auto spriteAt = [&](int sprite, int l, uint8_t &bits, int &count, uint8_t &hpos, uint8_t &size) {
		const bool belowRiver = l >= endLine + 1;
		count = sprite < 4 ? 8 : 2;
		size = 0;
		switch (sprite) {
		case 0: bits = spriteRow(0, l); hpos = belowRiver ? 0 : world_.objects.shell.x; break;
		case 1: bits = spriteRow(1, l); hpos = belowRiver ? 0 : objs.tank.x; break;
		case 2: bits = spriteRow(2, l); hpos = plane_.x; break;
		case 4: bits = spriteRow(4, l); hpos = belowRiver ? 0 : objs.missile.x; size = 1; break;
		default: bits = spriteRow(5, l); hpos = uint8_t(plane_.x + 4); break;
		}
	};
	auto pfAt = [&](int l) -> const Shores * {
		const int r = l - kRiverFirstLine;
		return r < kRiverLines ? river_.shoresAt(r) : nullptr;
	};
	struct Rows { int y0 = 0, y1 = -1; };
	auto box = [&](int y0, int y1) { Rows b; b.y0 = std::max(y0, kFirstLine); b.y1 = std::min(y1, kLines - 1); return b; };
	// a sprite's rows with dots only: the empty ones above and below cut (none inside any
	// shape), the empty shape (no dots: the shell, tank or plane not there) none, so that none
	// of its collisions is looked for (the ZX ports the same: dh_lists)
	auto boxOf = [&](uint16_t shape, int y0, int y1) {
		int a = 0, b = y1 - y0;
		while (a <= b && !rom_.at(uint16_t(shape + a))) a++;
		while (b >= a && !rom_.at(uint16_t(shape + b))) b--;
		return a > b ? Rows{} : box(y0 + a, y0 + b);
	};
	const Rows shellBox = boxOf(rom_.shellShape(objs.shell.frame), objs.shell.y, objs.shell.y + 15),
		tankBox = boxOf(rom_.tankShape(objs.tank.kind), objs.tank.y, objs.tank.y + 10),
		planeBox = boxOf(rom_.planeShape(plane_.frame), 0xAA, 0xAA + 13);
	Rows missileBox, bulletBox;
	if (objs.missile.y >= 0x1C) missileBox = box(objs.missile.y, objs.missile.y);
	if (bullet_.shown()) bulletBox = box(bullet_.top(), bullet_.top() + 7);
	auto pfAny = [&](int sprite, const Rows &b, Touch t) {
		for (int l = b.y0; l <= b.y1; l++) {
			uint8_t bits, hpos, size;
			int count;
			spriteAt(sprite, l, bits, count, hpos, size);
			if (rowTouches(bits, count, hpos, size, pfAt(l), t)) return true;
		}
		return false;
	};
	// each sprite's box across, over its rows: all its rows have the same position and size
	// (but for the rows below the river, at 0), so the box is the span of their bits ORed
	auto xBoxOf = [&](int sprite, const Rows &b) {
		uint8_t inRiver = 0, below = 0;
		uint8_t hposIn = 0, hposBelow = 0, size = 0;
		int count = 0;
		for (int l = b.y0; l <= b.y1; l++) {
			uint8_t bits, hpos;
			spriteAt(sprite, l, bits, count, hpos, size);
			if (l >= endLine + 1) {
				below |= bits;
				hposBelow = hpos;
			} else {
				inRiver |= bits;
				hposIn = hpos;
			}
		}
		XBox x;
		x.add(spriteSpan(inRiver, count, hposIn, size));
		x.add(spriteSpan(below, count, hposBelow, size));
		return x;
	};
	const XBox shellX = xBoxOf(0, shellBox), planeX = xBoxOf(2, planeBox), missileX = xBoxOf(4, missileBox),
		bulletX = xBoxOf(5, bulletBox);
	auto pairAny = [&](int a, const Rows &ba, const XBox &xa, int b, const Rows &bb, const XBox &xb) {
		if (!xa.meets(xb)) return false;
		for (int l = std::max(ba.y0, bb.y0); l <= std::min(ba.y1, bb.y1); l++) {
			uint8_t bitsA, hposA, sizeA, bitsB, hposB, sizeB;
			int countA, countB;
			spriteAt(a, l, bitsA, countA, hposA, sizeA);
			spriteAt(b, l, bitsB, countB, hposB, sizeB);
			if (spritesTouch(bitsA, countA, hposA, sizeA, bitsB, countB, hposB, sizeB)) return true;
		}
		return false;
	};
	// the tank on the bank road (fires: drives to the edge and stops there) only: the one on a
	// bridge never reads it (as the ZX ports; the original's $20 differs while one is on a bridge)
	if ((objs.tank.fires & 0x80) && pfAny(1, tankBox, Touch::edge)) hit_.tankAtEdge = 0;
	if (pfAny(2, planeBox, Touch::bank)) hit_.planeHitBank = 0;
	if (pfAny(4, missileBox, Touch::under)) hit_.missileHitBank = 0;
	if (pfAny(5, bulletBox, Touch::under)) hit_.bulletHitBank = 0;
	if (pairAny(2, planeBox, planeX, 0, shellBox, shellX)) hit_.planeHitShell = 0;
	if (pairAny(4, missileBox, missileX, 2, planeBox, planeX)) hit_.missileHitPlane = 0;

	using ObjectRows = DrawnObject;
	std::vector<ObjectRows> &objects = drawn_;   // this frame's, kept for drawRiver()
	objects.clear();
	auto touches = [&](int sprite, const Rows &b, const XBox &x, const ObjectRows &o) {
		if (!x.meets(XBox{o.left, o.right})) return false;
		const int y0 = std::max(o.first, b.y0), y1 = std::min(o.first + o.count - 1, b.y1);
		for (int l = y0; l <= y1; l++) {
			uint8_t bits, hpos, size;
			int count;
			spriteAt(sprite, l, bits, count, hpos, size);
			if (spritesTouch(bits, count, hpos, size, o.rows[size_t(l - o.first)], 8, o.x, o.size)) return true;
		}
		return false;
	};
	// (the edge: each row's first and last dots against the line's numbers, rowTouches)
	auto edgeOf = [&](const ObjectRows &o) {
		if (!o.edge) return false;
		for (int i = 0; i < o.count; i++)
			if (rowTouches(o.rows[size_t(i)], 8, o.x, o.size, pfAt(o.first + i), Touch::edge)) return true;
		return false;
	};

	// Each object at its own y: its rows from scanline y - 65 down (x0 = y + 3; row k, written
	// while X = x0 + k, shows on scanline x0 + k - 68; row `height` first, as the shape tables
	// keep them bottom up), cut at the river's top (scanline 28: the DLI's first wait was
	// X = $5D) and at its end (X past 255)
	auto place = [&](std::vector<ObjectRows> &out) {
		for (int n = objs.firstSlot; n < kSlots; n++) {
			const Slot &sl = objs.slot[size_t(n)];
			const int start = std::max<int>(sl.y, 0x5D);
			const int row = uint8_t(sl.y + rom_.objectHeight(sl.type) - start);
			if (row >= 0x80) continue;
			const int x0 = start + 3;
			if (x0 > 0xFF) break;
			const bool facingLeft = sl.flags & slotflag::kFacingLeft;
			const bool bridge = sl.flags & slotflag::kBridge;
			const uint16_t shapes = rom_.shapeAddress(sl.kind + (facingLeft ? 0x10 : 0));
			const uint16_t colours = rom_.coloursAddress(sl.type);
			const int count = std::min(row + 1, 0x100 - x0);
			out.emplace_back();
			ObjectRows &o = out.back();
			o.slot = n;
			o.first = x0 - 0x44;
			o.x = sl.x;
			o.size = sl.size;
			o.edge = objectKind(sl.kind).turnsAtEdge();
			o.bridge = bridge;
			o.count = count;
			o.cutAtEnd = count < row + 1;
			uint8_t bits = 0;   // all its rows ORed: its box across
			for (int k = 0; k < count; k++) {
				o.rows[size_t(k)] = rom_.at(uint16_t(shapes + row - k));
				bits |= o.rows[size_t(k)];
				o.colours[size_t(k)] = rom_.at(uint16_t(colours + row - k));
			}
			XBox box;
			box.add(spriteSpan(bits, 8, o.x, o.size));
			o.left = box.left;
			o.right = box.right;
		}
	};
	place(objects);
	for (const ObjectRows &o : objects) {
		if (o.slot < kSlots && objs.slot[size_t(o.slot)].kind <= 1) continue;   // empty (kinds 0, 1: the empty shape): no collisions
		const uint8_t n = uint8_t(o.slot);
		// the later touch over the earlier (as the original's bands), an explosion's (kinds 2-6)
		// none (not the original's: there one over an enemy let the plane through it, lost the
		// bullet's or the shell's hit; else the game never acts on one)
		if (o.slot >= kSlots || objs.slot[size_t(o.slot)].kind >= object::kJet) {
			if (touches(5, bulletBox, bulletX, o)) hit_.bulletHitObject = n;
			if (!o.bridge && touches(0, shellBox, shellX, o)) hit_.shellHitObject = n;
			if (touches(2, planeBox, planeX, o)) hit_.planeHitObject = n;
		}
		if (o.slot < kSlots) {
			// the edge only where moveObjects reads it in this frame (Wanderer: its alternate
			// frames, awake, or woken in it: wakeObject every 16 frames), and every frame while
			// cut at the river's end (not drawn past it, the bit read as its last drawn frame
			// left it); else its bit as it was (not the original's, never read then)
			Slot &obj = objs.slot[size_t(o.slot)];
			const bool read = !((o.slot ^ console_.frameCount ^ objs.slotParity) & 1) &&
				((obj.flags & slotflag::kAwake) || !(console_.frameCount & 0x0F));
			if (!o.edge || read || o.cutAtEnd)
				obj.flags = uint8_t((obj.flags & ~slotflag::kTouchingEdge) | (edgeOf(o) ? slotflag::kTouchingEdge : 0));
		}
	}
	// the bank colour of each scanline: each river line keeps its own (lineBank, from as it
	// entered: the road's rows too), the VBI's above the river and on lines not yet drawn
	const int last = endLine + 3;
	uint8_t bank = colourBank_;
	for (int l = kFirstLine; l <= last; l++) {
		const int r = l - kRiverFirstLine;
		if (console_.screenOn && r >= 0 && r < kRiverLines && size_t(r) < river_.lineBank.size()) bank = river_.lineBank[size_t(r)];
		scan_[size_t(l)].bankColour = bank;
	}
}

// The sprites' rows from their state: each shape from the ROM at its row (as the original
// copies them into player-missile memory at the top of the frame, AE99), the missile one row,
// the bullet 8.
uint8_t Game::spriteRow(int sprite, int line) const {
	if (!spritesShown_) return 0;
	const Objects &objs = world_.objects;
	auto shape = [&](uint16_t address, int y, int rows) -> uint8_t {
		return line >= y && line < y + rows ? rom_.at(uint16_t(address + line - y)) : 0;
	};
	switch (sprite) {
	case 0: return shape(rom_.shellShape(world_.objects.shell.frame), objs.shell.y, 16);
	case 1: return shape(rom_.tankShape(objs.tank.kind), objs.tank.y, 11);
	case 2: return shape(rom_.planeShape(plane_.frame), 0xAA, 14);
	case 4: return objs.missile.x && objs.missile.y >= 0x1C && line == objs.missile.y ? 0x03 : 0;
	default: return bullet_.shown() && line >= bullet_.top() && line < bullet_.top() + 8 ? 0x02 : 0;
	}
}

void Game::drawRiver(uint8_t out[240][kRowWidth]) const {
	const Objects &objs = world_.objects;
	auto put = [&](uint8_t *row, int x0, int w, uint8_t c) {
		for (int x = std::max(0, x0); x < std::min(kRowWidth, x0 + w); x++) row[x] = c;
	};
	auto sprite = [&](uint8_t *row, uint8_t bits, uint8_t hpos, uint8_t size, uint8_t c) {
		const int w = (size & 3) == 3 ? 4 : (size & 3) == 1 ? 2 : 1;
		for (int b = 0; b < 8; b++)
			if (bits & (0x80 >> b)) put(row, 2 * (hpos + b * w - 32), 2 * w, c);
	};
	for (int k = 0; k < kRiverLines; k++) {
		const int line = kRiverFirstLine + k;
		uint8_t *row = out[line - 8];
		// the bank by the line's own colour (scan_'s is from before the frame's new lines)
		const uint8_t bank = console_.screenOn && size_t(k) < river_.lineBank.size() ? river_.lineBank[size_t(k)] : colourBank_;
		const uint8_t colours[4] = {0x00, bank, colourEdge_, colourWater_};
		if (size_t(k) < river_.lines.size()) {
			uint8_t src[kLineBytes];                                // its shores, a decoration over them
			river_.lineBytes(rom_, size_t(k), src);
			for (int i = 0; i < kLineBytes; i++) {   // 4 pixels per byte, 2 columns per pixel
				const uint8_t v = src[i];
				uint8_t *d = row + 8 * i;
				d[0] = d[1] = colours[v >> 6];
				d[2] = d[3] = colours[(v >> 4) & 3];
				d[4] = d[5] = colours[(v >> 2) & 3];
				d[6] = d[7] = colours[v & 3];
			}
		} else {
			std::fill(row, row + kRowWidth, 0);
		}
		// players over the playfield (PRIOR 1), player 0 on top
		for (const DrawnObject &o : drawn_)                                   // the objects
			if (line >= o.first && line < o.first + o.count)
				sprite(row, o.rows[size_t(line - o.first)], o.x, o.size, o.colours[size_t(line - o.first)]);
		const uint8_t planeColour = match_.player ? 0x8E : 0x1E;                 // COLPM2 (B542)
		sprite(row, spriteRow(2, line), plane_.x, 0, planeColour);         // the plane
		const uint8_t m2 = spriteRow(5, line);                              // its bullet
		for (int b = 0; b < 2; b++)
			if (m2 & (2 >> b)) put(row, 2 * (plane_.x + 4 + b - 32), 2, planeColour);
		sprite(row, spriteRow(1, line), objs.tank.x, 0, 0x00);                  // tank, COLPM1 = 0
		const uint8_t m0 = spriteRow(4, line);                              // helicopter missile, double width
		for (int b = 0; b < 2; b++)
			if (m0 & (2 >> b)) put(row, 2 * (objs.missile.x + b * 2 - 32), 4, world_.objects.shell.colour);
		sprite(row, spriteRow(0, line), world_.objects.shell.x, 0, world_.objects.shell.colour);        // tank shell
		std::fill(row, row + 24, 0);
		std::fill(row + 360, row + kRowWidth, 0);
	}
}

}  // namespace rr
