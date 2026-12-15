// The river on the screen: its lines, newest first (the river area shows 0..159), each its
// shores (where its bank and water are: the collisions look at them), and the decorations on
// its banks, each an object of its own (where, which bitmap, from which line); the display
// draws the shores, the decorations over them.
// The river and its objects (World) make the lines; push() adds the next one at the top.
#pragma once
#include <array>
#include <cstdint>
#include <vector>

#include "world.h"

namespace rr {

// The newest N items, newest first ([0]), in a ring: a new one goes in without moving the
// others, and past N the oldest goes. The storage (N items) is made by the first push and kept
// by clear().
template <class T, size_t N> class Recent {
	static_assert((N & (N - 1)) == 0, "a power of two");

public:
	size_t size() const { return size_; }
	bool empty() const { return size_ == 0; }
	const T &operator[](size_t i) const { return items_[(head_ + i) & (N - 1)]; }
	const T &front() const { return (*this)[0]; }
	const T &back() const { return (*this)[size_ - 1]; }
	void clear() { head_ = size_ = 0; }
	void push(const T &item) {
		if (items_.empty()) items_.resize(N);
		head_ = (head_ + N - 1) & (N - 1);
		items_[head_] = item;
		if (size_ < N) size_++;
	}

private:
	std::vector<T> items_;
	size_t head_ = 0, size_ = 0;
};

struct River {
	static constexpr size_t kKept = 256;   // lines kept: the screen's 160 and more
	Recent<Line, kKept> lines;       // newest first
	// The decorations whose rows are on the lines kept, oldest first; `count`: the lines made
	// since clear() (line k, 0 the newest, is number count - 1 - k: Decoration::line)
	std::vector<Decoration> decorations;
	long count = 0;
	// The bank colour each line keeps on screen (lineBankColour(), as it enters): Game::drawRiver
	// colours the bank by them
	Recent<uint8_t, kKept> lineBank;
	// If set: the river's and the objects' state before each line, newest first, so the lines
	// can be made again from the oldest one (small saved states, Game::save)
	bool keepLineStates = false;
	Recent<World::State, kKept> lineStates;

	void clear();
	// The next line goes above the others.
	void push(World &world);
	// The lines again: `count` of them from the state before the oldest.
	void rebuild(World world, const World::State &oldest, int count);
	// The shores of the river's row r (0: its top line), nullptr past the lines made
	const Shores *shoresAt(int r) const { return r >= 0 && size_t(r) < lines.size() ? &lines[size_t(r)].shores : nullptr; }
	// Line k as the original's screen memory has it: its shores, a decoration's row over them
	void lineBytes(const Rom &rom, size_t k, uint8_t out[kLineBytes]) const;

	// The top line against the original's: its screen memory's top line (at $3F04/$3F05, as
	// its display list shows it). The rest of the river follows from the generator's state, which
	// is compared on its own; false if they differ (true with no line yet)
	bool topLineMatchesRam(const Rom &rom, const uint8_t *ram) const;

private:
	void add(const World &world, const Line &line);
};

}  // namespace rr
