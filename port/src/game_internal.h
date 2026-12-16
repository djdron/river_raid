// Names the parts of Game share (game.cpp, game_plane.cpp, game_players.cpp, game_reset.cpp,
// game_state.cpp; each has `using namespace game_detail`). Only for those files.
#pragma once
#include <cstdint>

#include "fixed.h"
#include "game.h"

namespace rr::game_detail {

// the plane's states
inline constexpr uint8_t kFlying = Plane::kFlying, kWaiting = Plane::kWaiting, kLifeLost = Plane::kLifeLost;
inline constexpr uint8_t kCrashed = Plane::kCrashed, kNoPlane = Plane::kNoPlane;

// channel 1's event sounds
inline constexpr uint8_t kCrashSound = Sounds::kCrash, kOutOfFuelSound = Sounds::kOutOfFuel;
inline constexpr uint8_t kTankFullSound = Sounds::kTankFull, kRefuelSound = Sounds::kRefuel;

}  // namespace rr::game_detail
