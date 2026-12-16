# Settings for SDL3 when it is built from its source (river-raid's feature build-from-source),
# read by CMake as a toolchain file (.cargo/config.toml sets CMAKE_TOOLCHAIN_FILE): the SDL
# source in the sdl3-src crate has no test folder, so SDL's test library and tests are off.
set(SDL_TEST_LIBRARY OFF CACHE BOOL "" FORCE)
set(SDL_TESTS OFF CACHE BOOL "" FORCE)
set(SDL_EXAMPLES OFF CACHE BOOL "" FORCE)
