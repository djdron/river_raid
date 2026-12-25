# River Raid in Rust

[English](README.md) | [Русский](README.ru.md) | [Українська](README.uk.md) | Deutsch | [Polski](README.pl.md) | [Italiano](README.it.md) | [Español](README.es.md) | [中文](README.zh.md) | [日本語](README.ja.md)

Ein inoffizielles Fanprojekt zu Lernzwecken, nicht mit Activision verbunden; kein Teil des Spiels ist enthalten (siehe den Hinweis in [../README.de.md](../README.de.md)). Wie die C++-Portierung liest es Grafik und Tabellen aus Ihrer eigenen ROM-Datei.

Die C++-Portierung des Zweigs `main` (`port/src`, `port/game/river_raid.cpp`), Datei für Datei und Klasse für Klasse nach Rust übertragen, zum Lernen. Die C++-Portierung bleibt die Hauptversion: Sie wird mit dem Original (atari800) abgeglichen, die Rust-Portierung mit ihr.

## Aufbau
- `rr-core`: das Spiel, ohne Abhängigkeiten. Ein Modul je C++-Datei, unter denselben Namen (`river_gen.rs` ist `river_gen.h/.cpp`, `objects.rs` ist `objects.h/.cpp`...); `Game` ist wie in C++ aufgeteilt (`game.rs` enthält `game.cpp`, `game_plane.cpp`, `game_players.cpp`, `game_reset.cpp`, `game_state.cpp`; `display.rs` ist `display.cpp`). Nicht übertragen: die RAM-Karte des Originals (`ram_map`, `game_ram.cpp`), die nur die Abgleiche mit dem Original nutzen. Die AltirraOS-Schrift wird beim Bauen aus `port/src/os_font.cpp` genommen (`build.rs`), es gibt also nur eine Kopie.
- `rr-trace`: `game_trace`, das dieselbe Zeile je Frame schreibt wie `port/tools/game_trace.cpp`.
- `river-raid`: das Desktop-Spiel auf SDL3 (Crate `sdl3`), mit den Optionen und der Steuerung des C++-Spiels. Wie dort läuft das Spiel auf einem Bildschirm, dessen Rate ein Vielfaches der des Atari ist, mit dieser Rate geteilt durch das Vielfache (jeder Frame gleich viele Bildwiederholungen lang), der Ton darauf umgerechnet; auch `-fullscreen_exclusive`, `-stats` und `-shot`. SDL3 wird gesucht wie im C++-Build (`river-raid/build.rs`): ein installiertes (pkg-config; unter Windows `SDL3.lib` in `SDL3_LIB_DIR` oder `LIB`, `SDL3.dll` neben dem Programm), sonst einmal aus den Quellen gebaut und statisch eingebunden. Unter Windows ist es ein Programm ohne Konsole, mit dem Symbol des C++-Spiels (`port/windows/river_raid.rc`, von `build.rs` eingebunden); `-stats` schreibt in die Konsole, aus der es gestartet wurde. Sein Fenster hat hohe Pixeldichte wie das des C++-Spiels. Unter macOS baut `rust/macos/bundle.sh [rom]` `target/release/river_raid.app` wie `port/macos/macos.cmake`: dieselbe `Info.plist`, das Symbol und Ihr ROM darin (nur für Sie: nicht weitergeben). Der Fluss-Betrachter ist `river_view` (`src/river_view.rs`, aus `port/viewer/river_view.cpp`), mit den Optionen und Tasten des C++-Betrachters; was beide Programme teilen (Fenster, Skalierung, Palette, Tempo nach dem Bildschirm, Mauszeiger), ist die Bibliothek `rr_host` (`src/host.rs`, wie `port/sdl/host_sdl3.cpp`). Der C++-Host kann auch SDL2 (für die Switch; UWP wird auf einem Fork von SDL3 gebaut, der es behält); hier nur SDL3, die Rust-Portierung ist für den Desktop.
- Beide Programme setzen das Bild standardmäßig auf der GPU aus Texturen zusammen (der Fluss und seine Objekte, die Anzeige und die Laufschrift), mit `-render buffer` (G) zeichnen sie es Pixel für Pixel, wie die C++-Programme (`src/sprite_render.rs`, aus `port/sdl/sprite_render.cpp`); `-check_render` vergleicht beides. `.vscode/` enthält Build-Tasks und Startkonfigurationen für VS Code (rust-analyzer; CodeLLDB, unter Windows der Debugger von Microsoft).

## Wie aus C++ Rust wurde
- Bytes bleiben `u8` und laufen über wie in C++: Jeder Überlauf, den das Spiel meint, ist dort wie hier mit `lo()` geschrieben (`fixed.rs`); Rusts Überlaufprüfungen im Debug-Build finden jeden anderen.
- Die Klassen werden Structs mit `impl`-Blöcken; die Arten der Objekte (`ObjectKind` und seine Unterklassen) ein Trait mit einem statischen Objekt je Art (`object_kind()`).
- Die Referenzen auf das ROM, die C++ hält, werden ein geliehenes `&Rom`, übergeben (Generator und Objekte) oder mit einer Lebensdauer gehalten (`Game<'r>`).
- `std::function` wird `&mut dyn FnMut`: POKEYs RANDOM (`random`), der Aufruf nach den Kollisionen (`after_display`, jetzt ein Argument von `Game::frame`).
- Ein gespeicherter Zustand ist eine Kopie der Structs (`SavedState`), keine gepackten Bytes: Rust hat kein `memcpy` von Objekten, und im Speicher braucht es keines.

## Bauen
```
cd rust
cargo build --release                                            # ein installiertes SDL3, sonst SDL3 aus den Quellen gebaut (braucht CMake)
cargo build --release --features river-raid/build-from-source    # SDL3 aus den Quellen, auch wenn eines installiert ist
target/release/river_raid ../rom/River_Raid.rom
macos/bundle.sh                                                  # macOS: target/release/river_raid.app
```

In einer IDE: `rust/CMakeLists.txt` erzeugt eine Visual-Studio-Projektmappe oder ein Xcode-Projekt, dessen Build cargo aufruft (Debug: `cargo build`, die übrigen: `cargo build --release`, in dasselbe `target/`) und dessen Programme `river_raid` und `river_view` im Debugger der IDE starten (F5, Cmd+R), jedes mit seiner Hauptdatei; jedes Crate ist ein eigenes Projekt mit seinen Dateien, um sie zu sehen und Haltepunkte zu setzen.
```
cmake -S rust -B rust/build/vs -G "Visual Studio 17 2022" -DRR_ARGS="pfad/zu/River_Raid.rom -stats"
cmake -S rust -B rust/build/xcode -G Xcode -DRR_ARGS="pfad/zu/River_Raid.rom"
```
`RR_ARGS` gibt die Argumente der Programme an, `RR_WORKING_DIR` den Ordner, in dem sie starten. Ob es etwas zu bauen gibt, weiß nur cargo, daher hält Visual Studio seine Projekte bei jedem Start für veraltet und fragt; Tools → Options → Projects and Solutions → Build and Run → „Always build“ beendet die Frage (ein Build ohne Neues dauert einen Moment; die Einstellung gilt in Visual Studio für alle Projektmappen).

Ohne Desktop (eine Linux-Konsole, etwa die eines Raspberry Pi): SDL zeichnet selbst auf den Bildschirm (sein Treiber `kmsdrm`) und liest die Tastatur aus `/dev/input`; dafür braucht es die Gruppen `video`, `render` und `input` (`sudo usermod -aG video,render,input $USER`, dann neu anmelden) und für ein aus dem Quelltext gebautes SDL `libudev-dev`. Dort ist der Mauszeiger ausgeblendet, und Esc beendet das Programm.

## Abgleich mit der C++-Portierung
```
rust/check.sh [-quick] <rom> [C++-Build-Verzeichnis]
```
spielt die 17 Läufe aus `port/tools/trace/runs.txt` (700 000 Frames) mit dem Rust-`game_trace` und vergleicht jeden mit `golden.txt`, dem Hash der Zeilen der C++-Portierung. Bei einem Unterschied gibt es, wenn ein C++-Build-Verzeichnis mit `game_trace` angegeben ist, den ersten abweichenden Frame aus. Alle 17 Läufe sind gleich wie bei der C++-Portierung. `cargo test -p rr-core` führt die Tests ohne ROM aus; mit `RR_ROM=<rom>` auch einen gespeicherten Zustand, weitergespielt und mit dem Spiel verglichen, aus dem er gespeichert wurde.
