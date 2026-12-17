# The object-oriented rewrite (branch `oop`)

English | [Русский](OOP.ru.md) | [Українська](OOP.uk.md) | [Deutsch](OOP.de.md) | [Polski](OOP.pl.md) | [Italiano](OOP.it.md) | [Español](OOP.es.md) | [中文](OOP.zh.md) | [日本語](OOP.ja.md)

Branch `oop`, from `dli_removed`. The goal: the port's game as objects with names (the river,
the plane, its bullet, the tank and its shell, the helicopter's missile, the ships, helicopters,
jets, balloons, fuel depots, bridges and explosions in their slots, the players and the panel,
the sound), instead of the original's RAM laid out by address, while the game plays as on
`dli_removed`, frame by frame and bit by bit, but for a few collisions worked out only where the
game reads them (step 31). The ZX Spectrum ports follow `main` (`oop` merged into it) and are checked against it; `oop`
is a rewrite of the same game, not a new one.

## The rules

- **The same game.** Every frame the same state, the same sound registers, the same picture as
  the commit on `REFERENCE` (until step 31, `dli_removed`). No float: positions, speeds, fuel
  and timers stay bytes that wrap round, with their fraction bytes; score, bridges and high
  scores stay BCD. The quirks stay too: the order of things in a frame, the slots and their
  order, an object turning into another, how many times RANDOM is read and when, the reset
  frames, the two players' swap.
- **Checked after every step** with `tools/trace/compare.sh` (below): all runs the same, or the
  step is not done.
- **One thing at a time**, each its own commit: a new type or class first wraps the state as it
  is, then the code moves into it, then the old state goes.
- **The original's RAM stays reachable**: `saveToRam` / `loadFromRam` / `diffWithRam`
  (`ram_map.h`, `game_ram.cpp`) keep the original's layout, for `game_check` and for the ZX
  ports' checks (`nxcheck`, `tscheck`, `pncheck`), whatever the classes keep inside.

## The checks

`port/tools/game_trace` writes one line per frame of what the game does, by name: the plane,
bullet, tank, shell, missile, every slot, score, lives, the other player, high scores, the river
generator, the sound registers, the collision results and a hash of the picture (river and
panel). It plays with the autopilot of `display_bench`; without `-ghost` the plane crashes and
runs out of fuel, so lives, respawns and game overs are in the runs.

`port/tools/trace/runs.txt` lists 17 runs, 700 000 frames: the attract mode, games 1-8 on NTSC
and PAL, two players, `-wild` (steering at random, over the banks too), long `-ghost` runs from
bridges 60 and 100. `golden.txt` holds the hash of each run's lines as the commit on `REFERENCE`
plays them (`3369475`, step 31; until then `dli_removed`'s, `73f661d`).

```
port/tools/trace/compare.sh <rom> [build dir] [runs...]
```

plays them (~2 minutes) and compares. On a difference it builds the `REFERENCE` commit in a
temporary worktree, plays the run there too and prints the first frame that differs, both
lines. `tools/fixed_check` tests the number types (below) on every input against the code they
replace.

## Done

1. `game_trace`, the runs, the reference.
2. `PokeyRandom` without its ~1 MB of tables: a jump of n cycles of the counter is linear over
   GF(2), so it is made of 17 maps (2^k steps, 1.2 KB), and the lengths the game uses are kept
   as maps read 4 bits at a time, as the ZX Spectrum ports do (5 lookups a read). Checked
   against the old class on 6 million reads.
3. The display only as geometry: the DLI's models (`displayBeam`, `displaySimple`, the
   `RR_DISPLAY` modes, `RR_GEOMCHECK`, the `Beam` class, the experiments' switches) are gone
   from this branch; they stay on `dli_removal`. `display.cpp`: 276 lines instead of 1331.
4. `src/fixed.h`: `Fixed8` (a byte and its fraction byte, add / sub with the carry), `Bcd<N>`
   (BCD counters: add with the carry up, the original's comparison), `addBcd`.
5. The bullet (`bullet.h`) and the plane (`plane.h`: steering, speed, fuel) as their own types.
6. No player-missile memory: the sprites' rows come from their state (`Game::spriteRow`: each
   shape from the ROM at its row, the missile one row, the bullet 8), shown from each frame's
   top until a reset clears them. The original's sharing of that memory (the bullet's rows
   clearing the missile's) is undone by the next frame's copy before anything reads it, so the
   game is the same. `saveToRam` still writes the memory as the original has it.
7. The tank, its shell and the helicopter's missile (`tank.h`, `tank.cpp`): one struct each,
   kept by the river (they scroll with it; from step 13 by `Objects`), with their moves
   (`Tank::drive`, `Shell::move`, `Missile::move`).
8. The objects in the slots (`objects.h`, `objects.cpp`): a class per kind of behaviour
   (`Explosion`, `Jet`, `Helicopter`, `Balloon`, `Ship`, `Bridge`, `FuelDepot`). A slot keeps
   the original's bytes; its kind is also its animation frame and changes when it is hit, so
   `objectKind(kind)` gives each frame the object of the class that knows what that kind does:
   its animation, its move (the jet across the screen; helicopters, balloons and ships to and
   fro once woken, turning round at the edge), whether the display tests it against the edge.
9. The players (`players.h`): `PlayerData` (the other player) with `Bcd<2>` bridges and
   `Bcd<3>` score, the same types for the active player, `HighScores` (the table and its check
   bytes); the panel (`panel.h`): its 60 characters with `print` (BCD digits), `showLives`,
   `markPlayers`, `showGameNumber`.
10. The sound (`sound.h`, `sound.cpp`): `Sounds` keeps what the game asks for (the start beep,
    the event sound and its time, explosion, fire, bonus, missile, the crash's falling pitch)
    and its `drive()` is the driver (B2A5-B3D8), given the plane, the pause, the attract mode
    and the shell by a `SoundContext`; `PokeyRegs` moved there too.
11. The river on the screen (`river.h`, `river.cpp`): its lines, the same without decoration,
    their runs, the top line's address in the original's screen memory and the generator's
    states for small saved states; `push()` adds the generator's next line, `rebuild()` makes
    them again when a state is loaded. (From step 29: a line is its shores, the decorations are
    objects of their own, and there is no screen memory.)
12. No `GameState`: its fields are the `Game`'s own members (`eachState()` lists them for saving,
    loading and the reset).
13. The river apart from the objects (`world.h`, `world.cpp`): `RiverGen` makes only the river
    (`RiverState`: banks, islands, sections, the LFSR); the slots, the tank, its shell and the
    missile are `Objects`, which places the new objects after each line (`afterLine`, $ABE1-
    $AE93) and tells the generator where the object being drawn in is (`BankObstacle`), so the
    bank keeps clear of it. `World` holds both and runs them line by line; its `State` is what
    the saved states and the river's line states keep.
14. The RAM export from the classes (`ram_map.h`, `ram_map.cpp`): each class lists its own
    bytes with their addresses in its `mapRam(RamMap &)` (the plane, the bullet, the sounds,
    the collisions, the players, the high scores, the panel, the scroller, the river, the
    slots, the tank, its shell and the missile, the screen's top line); `World` and `Game` put
    the lists together, and `RamMap` loads, writes and compares them. What is worked out rather
    than kept (the player-missile memory, the screen lines from the display list) stays in
    `game_ram.cpp` and `River`. From step 29 the screen's top line is not exported:
    `topLineMatchesRam` compares it, drawn, with the original's.
15. The documents: the READMEs' file tables and their Code, generator and verification parts,
    HANDOFF (the branch), NOTES (saved states), HOW_IT_WORKS (the collisions), in all languages;
    the source comments that still spoke of the DLI or of the river keeping the objects.

16. The end: all 17 runs the same (700 000 frames), also on a build with AddressSanitizer,
    UndefinedBehaviorSanitizer and the standard library's assertions, without a report; this
    document in every language.
17. `game.cpp` cut into files by subject, the class untouched: `game.cpp` (the frame in the
    original's order), `game_plane.cpp` (the plane, explosions, points), `game_players.cpp`
    (games and players, the panel), `game_reset.cpp` (power-on, the attract mode, a new game,
    the reset, the next plane), `game_state.cpp` (saved states); what they share is in
    `game_internal.h`.
18. The match (`match.h`, `match.cpp`): `Match` keeps the game number, whose turn it is, both
    players' bridges, score and lives, `respawned` and the high scores, with `setUp` (sub
    $AF80), `selectNext`, `swapPlayers` (given the river's state: the level and the restart
    point change hands too), `updateHighScore`, `addPoints` (A547: points, the bonus plane, the
    end past 999 999) and the panel's numbers (not shown in the attract mode, which `Game` tells
    it). Its bytes come in the order the fields had, so saved states stay the same. Found on the
    way: `World::State` had two bytes of padding, saved as whatever was in memory; they are now
    explicit zero bytes, and the same state is always saved as the same bytes.
19. `Game`'s fields private (`name_`). Outside, const getters (`world()`, `plane()`, `match()`,
    `pokey()`...), `output()` (what a frame shows and plays: the panel, the fuel, the scrolling
    line, the logo, screen off, the sound registers) and a few named actions instead of writes
    into the fields: `setRiver`, `keepLineStates`, `skipState` / `setSkipState` (the river
    viewer's anchors), `playSound` and `stayAwake` (the viewer), `ghost` (the tools' ghost
    mode), `setPokey` (`sound_check`). `sound_check` loads the bytes the driver reads through
    `mapRam`, the same bytes as before.
20. The console (`console.h`, `console.cpp`): `Console` keeps the frame counter, the attract
    flags and timer, the idle time, the pause, SELECT's delay, `powerOnDone` and `screenOn`,
    with `keys` (A19E-A1F5: activity, the pause, the screen off), `attractTimerTick` (A2F5),
    `countFrame` (the VBI's counters, also for `skipFrame`) and `selectRepeat` (A699). Where the
    order of the frame mixes them with the rest (a new game, choosing a game, game over, the PAL
    VBI before game over), `Game` still sets the fields itself. Same bytes in the same order, so
    saved states stay the same; pausing, SELECT, OPTION, START and the screen going off were
    checked against the commit before on 390 000 frames with such keys.
21. The main loop as named steps, in the original's order and nothing moved: `mainLoop` is
    `console_.keys` (A19E-A1F5), `wakeObject` (A1FF), `driveTank` (A21B), `moveObjects` (A26C),
    `attractTimerRunsOut` (A2F5), `readStick` (A312), `updatePlane` (A33F); `mainLoopEnd`, where
    a respawn goes on, is `moveMissile` (A5B7), `moveShell` (A607), `consoleKeys` (A673),
    `scroll` (A6DE). A step that starts a reset returns true and the loop stops there, as
    before. At the end, all 17 runs the same, also on the sanitizer build.
22. Small cleanups. In `game.h` what only the river viewer and the tools use (the parts of
    `frame()`, `skipFrame` and `SkipState`, `attractSound`, `playSound`, `stayAwake`, `ghost`,
    the RAM image, `setPokey`) is in one block after the game's own interface; `resetState` and
    `eachState` are private. The viewer's attract mode sound settings are one `AttractSound`
    (sound.h). `game_internal.h` is `namespace rr::game_detail` with `inline constexpr` instead
    of an anonymous namespace in a header. The match's numbers in the panel are `Scoreboard`
    (match.h), given the match, the panel and the attract mode once; `showOtherScore` became
    `player2Score`, with why it prints the score of the player whose turn it is ($63-$65), as
    sub $B068 does.
23. Speed: an object's rows on the screen (`DrawnObject`) are fixed arrays (at most $80 rows) in
    a vector that keeps its capacity, instead of two byte vectors made again for every object
    every frame. A frame allocates nothing now: 44% fewer instructions, and `display_bench` (1
    000 000 frames) is 8-17% faster than `dli_removed`, where it had been 25% slower.
24. The river's lines in rings (`Recent`, river.h): the lines, the same without decoration,
    their runs and the states before them (256 each) take a new line without moving the others,
    where a vector shifted all of them for every line. No more copying per line: 0.54 G
    instructions for 20 000 frames (1.17 G before step 23), and `display_bench` (1 000 000
    frames) is 25-40% faster than `dli_removed`.
25. RANDOM from the frame's start: `PokeyRandom` keeps the counter's state at the start of the
    frame; `nextFrame()` jumps it a whole frame on, and a read jumps from there to its place in
    the frame. These are always the same three or four lengths, so their maps (step 2) are made
    once; before, a read jumped from the last read, the game met some 20 lengths, a 4-map cache
    missed on 11% of the reads and each miss cost about 100 000 instructions. Now about 9 ns a
    frame (the 1 MB table: 4 ns), the same values as the table on 3.4 million reads, and
    `display_bench` (1 000 000 frames) takes 2.2-2.5 s against `dli_removed`'s 5.1-5.4 s. The
    river viewer's jump of 100 bridges (102 000 frames) gets 0.6 ms longer, on 30 ms.
26. POKEY's sound from pulse to pulse (`pokey_sound.cpp`): between two pulses the 64 kHz ticks
    only count the channels down and the level stays, so `run` jumps to the next pulse, and
    `count` adds a stretch of cycles at one level at once instead of cycle by cycle (the ZX
    Spectrum Next's port jumps from pulse to pulse the same way). The same samples as before on
    207 million (the game's registers and random writes at odd sample rates, NTSC and PAL);
    about 30 µs a frame instead of 85-95, the most of a frame's work before.
27. The collisions' boxes across: each sprite's and each object's box over all its rows (`XBox`,
    the clocks from the leftmost to the rightmost set dot) is made once a frame, and two whose
    boxes do not meet are not tested line by line (the boxes down were there already). A row's
    first and last dot come from a table of the bytes' highest and lowest set bits instead of a
    loop; a line's runs are made 4 pixels at a time where a byte is all the run's colour, and a
    row against the runs stops past its right end. All 17 runs the same; `display_bench` (1 000
    000 frames) 1.84-1.88 s instead of 2.5-2.7. A box across is made from its rows' bits ORed
    (they share one position and size), one OR a row instead of a span a row: the first version
    cost more than it saved (0.394 G instructions against 0.380 G with no boxes), now 0.356 G;
    1.64-1.69 s.
28. The river's shores straight from the generator: a line is where its bank and its water are
    (`Shores`: up to 3 stretches of bank, 2 of water), which `drawLine` records from its edge
    pieces (a left piece: bank up to its x, water from x + 4; a right one the other way; a
    flashing line and a small island have no bank). The lines are no longer drawn again without
    their decoration and cut into runs of one colour pixel by pixel (`bankLines`, `Runs`,
    `makeRuns` gone). `spanTouches`: the bank when a row's span overlaps a stretch of bank, the
    edge when it is inside neither a stretch of water nor one of bank. The ZX ports do the same
    (river_raid_zx: 4 numbers a line, 8 with an island; over 27 000 lines the same as the runs).
    All 17 runs the same; `display_bench` about as fast (1.5-1.7 s).
29. No screen memory, the decorations as objects (`river_gen.h`, `river.h`): `drawLine` no
    longer writes the original's 48 bytes; a line is its shores and which decoration's row is
    on it (`Line`: `Shores`, `Decoration`, `row`), and the river keeps each decoration as an
    object of its own (`River::decorations`: its byte, width, rows, bitmap and the line its
    first row is on, worked out from the row's place in the bitmap, so a river made again from
    a saved state, or loaded from the original's RAM, has the decorations already begun).
    `lineBytes()` draws a line as the original's screen memory has it, the decoration's row
    over its shores; the display and the tools draw from it. `River::top` and `screenTop` are
    gone, and `Game::afterLine` is a `std::function<void()>`. From the original's RAM only the state
    is loaded (`loadFromRam`: the lines follow from the generator); `diffWithRam` compares only
    the top line, drawn, with the original's at $3F04 (`topLineMatchesRam`): if it differs, the
    state does. `Game::drawn()` (each object's rows as drawn) is public for the ZX ports'
    checks. The same bytes on 300 000 lines, all 17 runs the same, `game_check` unchanged. The
    ZX ports work the same way (river_raid_zx: no screen memory, a line drawn from its numbers,
    the decorations as sprites).
30. The display as the ZX ports do it (`display.cpp`): a sprite on the empty shape
    (`Rom::emptyShape`, $B900: no shell, tank or plane) has no rows, and an empty object (kinds
    0 and 1) no collisions, so neither touches anything. A row against its river line is
    `rowTouches`, the test of the ZX ports' `dh_pf` and `ln_edge`: its first and last dots'
    clocks (8 bits, not cut to the playfield) against the line's gaps (`gapsOf`: the water's two
    and the bank's two, + 32): the edge when inside neither water gap and over a bank gap, the
    bank when inside neither bank gap, either (`Touch::under`) when inside neither water gap.
    Two sprites' rows meet anywhere: nothing is cut to the playfield (clocks 32–223) any more.
    Only the ghost's plane could leave it; `Game::ghost` now holds it over it (X 33–215). All 17
    runs and `game_check` the same but `ghost_wild_b60` (there the plane flew past the
    playfield); `REFERENCE` is now that commit alone.
31. Worked out only where the game reads it (`display.cpp`; [DLI_REMOVAL.md](DLI_REMOVAL.md),
    "Worked out only where the game reads it"): the tank's touch of the edge only for the tank
    on the bank road (a8f8564); an object's touch never over one ranked higher (a72ba0e); no
    collisions with an explosion (a2e028b); an object's edge only in the frames `moveObjects`
    reads it (3369475). The runs differ in those bytes only, but for one case in the game: an
    explosion further down the screen than an enemy the plane touched in the same frame no
    longer lets the plane through it. `REFERENCE` is now 3369475, `golden.txt` its runs.
32. The display in two (`display.cpp`): `collide()` (was `display()`) only places the objects
    at their slots' y and works out the collisions; `drawRiver()` draws the river area from
    what it leaves, `objRows()` (was `drawn()`: each object's rows, `ObjectRows`, was
    `DrawnObject`). Each object's rows are coloured by its own slot's type (`ObjectRows::top`),
    fetched while drawing; the bank's colour for every scanline (`scan_`, never read) is gone.
    The ZX ports do the same (river_raid_zx: `collide` in both of a picture's frames, `display`
    in the first only). The pictures the same frame by frame (games 1 and 7 `-wild`, PAL from
    bridge 50: 180 000 frames).
33. The wraps the game means, written so (`lo()` in `fixed.h`, once instead of four copies:
    `game_internal.h`, `objects.cpp`, `river_gen.cpp`, `sound.cpp`'s `lo8`): a build with clang's
    `-fsanitize=implicit-integer-truncation,implicit-integer-sign-change` over all 17 runs found 9
    bytes going round unwritten, all meant: the objects' y past $FF at the scroll, `frameCount`,
    `selectDelay` 0 -> $FF, the corridor's flag (0 -> $FF on the section before a bridge, bit 7
    pulls the bank in), the shell's timer $FF -> 0 (fire). Each is `x = lo(x ± 1)` now, and the
    build reports nothing: from here on such a build shows only a wrap nobody meant. The explicit
    `uint8_t()` of a sum, a difference or a shift that drops bits became `lo()` too (30 places:
    the tank's, shell's and missile's positions, the sprites' clocks, the objects' rows, `Fixed8`,
    the sound's shifts); `uint8_t()` stays where only the type changes. All 17 runs the same.
34. The C++ port carried over to Rust, for learning ([rust/README.md](../rust/README.md)): `rust/`, a Cargo workspace with `rr-core` (the game: a module per C++ file, under the same names), `rr-trace` (`game_trace`, the same line per frame) and `river-raid` (the desktop game on SDL3). The C++ port stays the main one; `rust/check.sh` plays the 17 runs with the Rust `game_trace` and compares them with `golden.txt`: all 17 the same as the C++ port, frame by frame. The colours (`palette.rs`) are the same as `palette.cpp`'s for all 256 codes, both models, NTSC and PAL. CI: `.github/workflows/rust.yml` (build, clippy, the tests without the ROM).

## Next

Nothing planned. `Game` is the conductor of the frame; what it holds has its own classes
(`World`, `Match`, `Console`, `Plane`, `Sounds`...). A change from here on is checked the same
way: `compare.sh -quick` after each step, all 17 runs at the end.
