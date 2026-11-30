// The river on the screen. See river.h.
#include "river.h"

#include <cstring>

#include "river_draw.h"

namespace rr {

void River::clear() {
	lines.clear();
	decorations.clear();
	count = 0;
	lineBank.clear();
	lineStates.clear();
}

void River::add(const World &world, const Line &line) {
	lines.push(line);
	lineBank.push(lineBankColour(world.rom(), world.gen.s, world.objects));
	if (line.deco.width) {   // its row: a new decoration, unless it goes on with the newest one
		const Decoration &d = line.deco;
		const long first = count - line.row;
		const bool same = !decorations.empty() && decorations.back().line == first && decorations.back().bitmap == d.bitmap && decorations.back().pos == d.pos;
		if (!same) {
			decorations.push_back(d);
			decorations.back().line = first;
		}
	}
	count++;
	while (!decorations.empty() && decorations.front().line + decorations.front().rows <= count - long(kKept))
		decorations.erase(decorations.begin());
}

void River::lineBytes(const Rom &rom, size_t k, uint8_t out[kLineBytes]) const {
	const long n = count - 1 - long(k);
	const Decoration *deco = nullptr;
	for (const Decoration &d : decorations)
		if (n >= d.line && n < d.line + d.rows) deco = &d;
	rr::lineBytes(rom, lines[k].shores, deco, deco ? int(n - deco->line) : 0, out);
}

void River::push(World &world) {
	if (keepLineStates) lineStates.push(world.state());
	Line line;
	world.nextLine(line);
	add(world, line);
}

void River::rebuild(World world, const World::State &oldest, int count) {
	world.setState(oldest);
	clear();
	Line line;
	for (int i = 0; i < count; i++) {
		if (keepLineStates) lineStates.push(world.state());
		world.nextLine(line);
		add(world, line);
	}
}

bool River::topLineMatchesRam(const Rom &rom, const uint8_t *ram) const {
	if (lines.empty()) return true;
	uint8_t mine[kLineBytes];
	lineBytes(rom, 0, mine);
	const uint16_t top = uint16_t(ram[0x3F04] | (ram[0x3F05] << 8));
	return top + kLineBytes <= 0x4000 && std::memcmp(mine, ram + top, kLineBytes) == 0;
}

}  // namespace rr
