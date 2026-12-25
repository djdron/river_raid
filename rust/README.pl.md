# River Raid w Ruście

[English](README.md) | [Русский](README.ru.md) | [Українська](README.uk.md) | [Deutsch](README.de.md) | Polski | [Italiano](README.it.md) | [Español](README.es.md) | [中文](README.zh.md) | [日本語](README.ja.md)

Nieoficjalny projekt fanowski do celów edukacyjnych, niezwiązany z Activision; nie zawiera żadnej części gry (zob. zastrzeżenie w [../README.pl.md](../README.pl.md)). Tak jak port w C++, czyta grafikę i tabele z Twojego własnego pliku ROM.

Port w C++ z gałęzi `main` (`port/src`, `port/game/river_raid.cpp`) przeniesiony do Rusta plik po pliku i klasa po klasie, w celach edukacyjnych. Głównym pozostaje port w C++: jest porównywany z oryginałem (atari800), a port w Ruście jest porównywany z nim.

## Układ
- `rr-core`: gra, bez zależności. Jeden moduł na każdy plik C++, pod tymi samymi nazwami (`river_gen.rs` to `river_gen.h/.cpp`, `objects.rs` to `objects.h/.cpp`...); `Game` jest podzielona jak w C++ (`game.rs` to `game.cpp`, `game_plane.cpp`, `game_players.cpp`, `game_reset.cpp`, `game_state.cpp`; `display.rs` to `display.cpp`). Nie przeniesiono mapy RAM oryginału (`ram_map`, `game_ram.cpp`), z której korzystają tylko porównania z oryginałem. Czcionka AltirraOS jest brana z `port/src/os_font.cpp` przy budowaniu (`build.rs`), więc jej kopia jest jedna.
- `rr-trace`: `game_trace`, piszący ten sam wiersz na klatkę co `port/tools/game_trace.cpp`.
- `river-raid`: gra na desktop na SDL3 (crate `sdl3`), z opcjami i sterowaniem gry w C++. Tak jak tam, na ekranie o częstotliwości będącej wielokrotnością częstotliwości Atari gra idzie z tą częstotliwością podzieloną przez krotność (każda klatka tyle samo odświeżeń), a dźwięk jest do niej przeliczany; są też `-fullscreen_exclusive`, `-stats` i `-shot`. SDL3 jest szukany jak w budowaniu C++ (`river-raid/build.rs`): zainstalowany (pkg-config; na Windows `SDL3.lib` w `SDL3_LIB_DIR` lub `LIB`, a `SDL3.dll` obok programu), a jeśli go nie ma — budowany raz ze źródeł i dołączany statycznie. Pod Windows to program bez konsoli, z ikoną gry w C++ (`port/windows/river_raid.rc`, dołączaną przez `build.rs`); `-stats` pisze do konsoli, z której go uruchomiono. Okno ma wysoką gęstość pikseli, jak w grze w C++. Na macOS `rust/macos/bundle.sh [rom]` buduje `target/release/river_raid.app` tak jak `port/macos/macos.cmake`: ten sam `Info.plist`, ikona i Twój ROM w środku (tylko dla Ciebie: nie udostępniaj). Przeglądarka rzeki to `river_view` (`src/river_view.rs`, z `port/viewer/river_view.cpp`), z opcjami i klawiszami przeglądarki w C++; to, co oba programy dzielą (okno, skalowanie, paleta, tempo według ekranu, wskaźnik myszy), to biblioteka `rr_host` (`src/host.rs`, jak `port/sdl/host_sdl3.cpp`). Host w C++ obsługuje też SDL2 (dla Switcha; UWP jest budowany na forku SDL3, który go zachowuje); tu tylko SDL3, port w Ruście jest na desktop.
- Oba programy domyślnie składają obraz na GPU z tekstur (rzeka i jej obiekty, panel i przewijany napis), a z `-render buffer` (G) rysują go piksel po pikselu, jak programy w C++ (`src/sprite_render.rs`, z `port/sdl/sprite_render.cpp`); `-check_render` porównuje oba sposoby. W `.vscode/` są zadania budowania i konfiguracje uruchamiania dla VS Code (rust-analyzer; CodeLLDB, na Windows debugger Microsoftu).

## Jak C++ stał się Rustem
- Bajty pozostają `u8` i przekręcają się jak w C++: każde przekręcenie zamierzone przez grę jest tam i tu zapisane przez `lo()` (`fixed.rs`); sprawdzanie przepełnień Rusta w wersji debug znajdzie każde inne.
- Klasy stały się strukturami z blokami `impl`; rodzaje obiektów (`ObjectKind` i jego podklasy) — traitem z jednym statycznym obiektem na rodzaj (`object_kind()`).
- Referencje do ROM-u trzymane w C++ stały się pożyczonym `&Rom`, przekazywanym (generatorowi i obiektom) albo trzymanym z czasem życia (`Game<'r>`).
- `std::function` stał się `&mut dyn FnMut`: RANDOM POKEY-a (`random`), wywołanie po kolizjach (`after_display`, teraz argument `Game::frame`).
- Zapisany stan to kopia struktur (`SavedState`), a nie spakowane bajty: Rust nie ma `memcpy` obiektów, a w pamięci nie jest on potrzebny.

## Budowanie
```
cd rust
cargo build --release                                            # zainstalowany SDL3, a jeśli go nie ma — SDL3 ze źródeł (potrzebny CMake)
cargo build --release --features river-raid/build-from-source    # SDL3 ze źródeł, nawet jeśli jest zainstalowany
target/release/river_raid ../rom/River_Raid.rom
macos/bundle.sh                                                  # macOS: target/release/river_raid.app
```

W IDE: `rust/CMakeLists.txt` tworzy rozwiązanie Visual Studio lub projekt Xcode, którego budowanie wywołuje cargo (Debug: `cargo build`, pozostałe: `cargo build --release`, do tego samego `target/`), a programy `river_raid` i `river_view` startują pod debugerem IDE (F5, Cmd+R), każdy ze swoim głównym plikiem; każdy crate jest osobnym projektem ze swoimi plikami, by je widzieć i stawiać punkty przerwania.
```
cmake -S rust -B rust/build/vs -G "Visual Studio 17 2022" -DRR_ARGS="ścieżka/do/River_Raid.rom -stats"
cmake -S rust -B rust/build/xcode -G Xcode -DRR_ARGS="ścieżka/do/River_Raid.rom"
```
`RR_ARGS` to argumenty programów, `RR_WORKING_DIR` folder, w którym startują. Czy jest co budować, wie tylko cargo, więc Visual Studio przy każdym uruchomieniu uznaje jego projekty za nieaktualne i pyta; Tools → Options → Projects and Solutions → Build and Run → „Always build” usuwa pytanie (budowanie bez zmian trwa chwilę; ustawienie dotyczy wszystkich rozwiązań Visual Studio).

Bez pulpitu (konsola Linuksa, np. na Raspberry Pi): SDL sam rysuje na ekranie (sterownik `kmsdrm`) i czyta klawiaturę z `/dev/input`; potrzebne są do tego grupy `video`, `render` i `input` (`sudo usermod -aG video,render,input $USER`, potem zalogować się ponownie), a dla SDL budowanego ze źródeł — `libudev-dev`. Tam kursor jest ukryty, a Esc zamyka program.

## Porównanie z portem w C++
```
rust/check.sh [-quick] <rom> [katalog budowania C++]
```
gra 17 przebiegów z `port/tools/trace/runs.txt` (700 000 klatek) z `game_trace` w Ruście i porównuje każdy z `golden.txt`, haszem wierszy portu w C++. Przy różnicy, jeśli podano katalog budowania C++ z `game_trace`, wypisuje pierwszą różniącą się klatkę. Wszystkie 17 przebiegów jest takich samych jak w porcie w C++. `cargo test -p rr-core` uruchamia testy bez ROM-u; z `RR_ROM=<rom>` także zapisany stan, grany dalej i porównany z grą, z której go zapisano.
