// The river on the screen. See river.h.
#include "river.h"

#include <cstring>

#include "river_draw.h"

namespace rr {

void River::clear() {
	lines.clear();
	lineBank.clear();
	lineStates.clear();
}

void River::add(const World &world, const Line &line) {
	lines.push(line);
	lineBank.push(lineBankColour(world.rom(), world.gen.s, world.objects));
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

bool River::topLineMatchesRam(const uint8_t *ram) const {
	if (lines.empty()) return true;
	uint8_t mine[kLineBytes];
	lines[0].bytes(mine);
	const uint16_t top = uint16_t(ram[0x3F04] | (ram[0x3F05] << 8));
	return top + kLineBytes <= 0x4000 && std::memcmp(mine, ram + top, kLineBytes) == 0;
}

}  // namespace rr
