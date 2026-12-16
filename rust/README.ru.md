# River Raid на Rust

[English](README.md) | Русский | [Українська](README.uk.md) | [Deutsch](README.de.md) | [Polski](README.pl.md) | [Italiano](README.it.md) | [Español](README.es.md) | [中文](README.zh.md) | [日本語](README.ja.md)

Неофициальный фанатский проект в учебных целях, не связанный с Activision; никаких частей игры в нём нет (см. оговорку в [../README.ru.md](../README.ru.md)). Как и порт на C++, он читает графику и таблицы из вашего собственного файла ROM.

Порт на C++ из ветки `oop` (`port/src`, `port/game/river_raid.cpp`), перенесённый на Rust файл за файлом и класс за классом, в учебных целях. Главным остаётся порт на C++: он сверяется с оригиналом (atari800), а порт на Rust сверяется с ним.

## Устройство
- `rr-core`: игра, без зависимостей. Один модуль на каждый файл C++, под теми же именами (`river_gen.rs` — это `river_gen.h/.cpp`, `objects.rs` — `objects.h/.cpp`...); `Game` разделена как в C++ (`game.rs` — это `game.cpp`, `game_plane.cpp`, `game_players.cpp`, `game_reset.cpp`, `game_state.cpp`; `display.rs` — `display.cpp`). Не перенесена карта RAM оригинала (`ram_map`, `game_ram.cpp`): ею пользуются только сверки с оригиналом. Шрифт AltirraOS берётся из `port/src/os_font.cpp` при сборке (`build.rs`), так что его копия одна.
- `rr-trace`: `game_trace`, пишущий ту же строку на кадр, что и `port/tools/game_trace.cpp`.
- `river-raid`: игра для десктопа на SDL3 (crate `sdl3`), с ключами и управлением игры на C++. Как и там, на дисплее с частотой, кратной частоте Atari, игра идёт с этой частотой, делённой на кратность (каждый кадр на экране одинаковое число обновлений), а звук пересчитывается под неё; есть и `-fullscreen_exclusive`, `-stats`, `-shot`.

## Как C++ стал Rust
- Байты остаются `u8` и переполняются как в C++: каждое переполнение, задуманное игрой, там и тут записано через `lo()` (`fixed.rs`); проверки переполнения Rust в отладочной сборке найдут любое другое.
- Классы стали структурами с блоками `impl`; виды объектов (`ObjectKind` и его подклассы) — trait с одним статическим объектом на вид (`object_kind()`).
- Ссылки на ROM, которые хранит C++, стали заимствованным `&Rom`: он передаётся (генератору и объектам) или хранится с временем жизни (`Game<'r>`).
- `std::function` стал `&mut dyn FnMut`: RANDOM у POKEY (`random`), вызов после столкновений (`after_display`, теперь аргумент `Game::frame`).
- Сохранённое состояние — копия структур (`SavedState`), а не упакованные байты: в Rust нет `memcpy` объектов, а в памяти он и не нужен.

## Сборка
```
cd rust
cargo build --release                                       # с установленным SDL3
cargo build --release --features river-raid/build-from-source   # SDL3 собирается из исходников (нужен CMake)
target/release/river_raid ../rom/River_Raid.rom
```

## Сверка с портом на C++
```
rust/check.sh [-quick] <rom> [папка сборки C++]
```
играет 17 прогонов из `port/tools/trace/runs.txt` (700 000 кадров) с `game_trace` на Rust и сравнивает каждый с `golden.txt` — хешем строк порта на C++. При отличии, если указана папка сборки C++ с `game_trace`, печатает первый отличающийся кадр. Все 17 прогонов совпадают с портом на C++. `cargo test -p rr-core` запускает тесты без ROM; с `RR_ROM=<rom>` — ещё и сохранённое состояние, сыгранное дальше и сравненное с игрой, из которой оно сохранено.
