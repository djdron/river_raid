# River Raid на Rust

[English](README.md) | Русский | [Українська](README.uk.md) | [Deutsch](README.de.md) | [Polski](README.pl.md) | [Italiano](README.it.md) | [Español](README.es.md) | [中文](README.zh.md) | [日本語](README.ja.md)

Неофициальный фанатский проект в учебных целях, не связанный с Activision; никаких частей игры в нём нет (см. оговорку в [../README.ru.md](../README.ru.md)). Как и порт на C++, он читает графику и таблицы из вашего собственного файла ROM.

Порт на C++ из ветки `main` (`port/src`, `port/game/river_raid.cpp`), перенесённый на Rust файл за файлом и класс за классом, в учебных целях. Главным остаётся порт на C++: он сверяется с оригиналом (atari800), а порт на Rust сверяется с ним.

## Устройство
- `rr-core`: игра, без зависимостей. Один модуль на каждый файл C++, под теми же именами (`river_gen.rs` — это `river_gen.h/.cpp`, `objects.rs` — `objects.h/.cpp`...); `Game` разделена как в C++ (`game.rs` — это `game.cpp`, `game_plane.cpp`, `game_players.cpp`, `game_reset.cpp`, `game_state.cpp`; `display.rs` — `display.cpp`). Не перенесена карта RAM оригинала (`ram_map`, `game_ram.cpp`): ею пользуются только сверки с оригиналом. Шрифт AltirraOS берётся из `port/src/os_font.cpp` при сборке (`build.rs`), так что его копия одна.
- `rr-trace`: `game_trace`, пишущий ту же строку на кадр, что и `port/tools/game_trace.cpp`.
- `river-raid`: игра для десктопа на SDL3 (crate `sdl3`), с ключами и управлением игры на C++. Как и там, на дисплее с частотой, кратной частоте Atari, игра идёт с этой частотой, делённой на кратность (каждый кадр на экране одинаковое число обновлений), а звук пересчитывается под неё; есть и `-fullscreen_exclusive`, `-stats`, `-shot`. SDL3 ищется как в сборке C++ (`river-raid/build.rs`): установленный (pkg-config; на Windows — `SDL3.lib` в `SDL3_LIB_DIR` или `LIB`, а `SDL3.dll` рядом с программой), а если его нет — собирается из исходников один раз и подключается статически. Под Windows это программа без консоли, с иконкой игры на C++ (`port/windows/river_raid.rc`, встраивается через `build.rs`); `-stats` печатает в консоль, из которой её запустили. Окно с высокой плотностью пикселей, как у игры на C++. На macOS `rust/macos/bundle.sh [rom]` собирает `target/release/river_raid.app` так же, как `port/macos/macos.cmake`: тот же `Info.plist`, иконка и ваш ROM внутри (только для вас, не распространяйте). Вьювер реки — `river_view` (`src/river_view.rs`, из `port/viewer/river_view.cpp`), с ключами и клавишами вьювера на C++; общее у двух программ (окно, масштабирование, палитра, темп по дисплею, указатель мыши) — библиотека `rr_host` (`src/host.rs`, как `port/sdl/host_sdl3.cpp`). Хост на C++ умеет и SDL2 (для Switch; UWP собирается на форке SDL3, где UWP сохранён); здесь только SDL3, порт на Rust — для десктопа.
- Обе программы по умолчанию собирают картинку на GPU из текстур (река и её объекты, панель и бегущая строка), а с `-render buffer` (G) рисуют её попиксельно, как программы на C++ (`src/sprite_render.rs`, из `port/sdl/sprite_render.cpp`); `-check_render` сравнивает оба способа. В `.vscode/` задачи сборки и конфигурации запуска для VS Code (rust-analyzer; CodeLLDB, на Windows отладчик Microsoft).

## Как C++ стал Rust
- Байты остаются `u8` и переполняются как в C++: каждое переполнение, задуманное игрой, там и тут записано через `lo()` (`fixed.rs`); проверки переполнения Rust в отладочной сборке найдут любое другое.
- Классы стали структурами с блоками `impl`; виды объектов (`ObjectKind` и его подклассы) — trait с одним статическим объектом на вид (`object_kind()`).
- Ссылки на ROM, которые хранит C++, стали заимствованным `&Rom`: он передаётся (генератору и объектам) или хранится с временем жизни (`Game<'r>`).
- `std::function` стал `&mut dyn FnMut`: RANDOM у POKEY (`random`), вызов после столкновений (`after_display`, теперь аргумент `Game::frame`).
- Сохранённое состояние — копия структур (`SavedState`), а не упакованные байты: в Rust нет `memcpy` объектов, а в памяти он и не нужен.

## Сборка
```
cd rust
cargo build --release                                            # установленный SDL3, а если его нет — SDL3 из исходников (нужен CMake)
cargo build --release --features river-raid/build-from-source    # SDL3 из исходников, даже если он установлен
target/release/river_raid ../rom/River_Raid.rom
macos/bundle.sh                                                  # macOS: target/release/river_raid.app
```

В IDE: `rust/CMakeLists.txt` делает решение Visual Studio или проект Xcode, сборка в котором вызывает cargo (Debug — `cargo build`, остальные — `cargo build --release`, в тот же `target/`), а программы `river_raid` и `river_view` запускаются под отладчиком IDE (F5, Cmd+R), каждая со своим главным файлом; каждый крейт — отдельный проект со своими файлами, чтобы их видеть и ставить точки останова.
```
cmake -S rust -B rust/build/vs -G "Visual Studio 17 2022" -DRR_ARGS="путь/к/River_Raid.rom -stats"
cmake -S rust -B rust/build/xcode -G Xcode -DRR_ARGS="путь/к/River_Raid.rom"
```
`RR_ARGS` — аргументы программ, `RR_WORKING_DIR` — папка, в которой они запускаются. Есть ли что собирать, знает только cargo, поэтому Visual Studio при каждом запуске считает его проекты устаревшими и спрашивает; Tools → Options → Projects and Solutions → Build and Run → «Always build» убирает вопрос (сборка без изменений занимает мгновение; настройка общая для всех решений Visual Studio).

Без рабочего стола (консоль Linux, например на Raspberry Pi): SDL сам рисует на экран (драйвер `kmsdrm`) и читает клавиатуру из `/dev/input`; для этого нужны группы `video`, `render` и `input` (`sudo usermod -aG video,render,input $USER`, затем войти заново), а для SDL, собранного из исходников, — `libudev-dev`. Там курсор скрыт, а Esc закрывает программу.

## Сверка с портом на C++
```
rust/check.sh [-quick] <rom> [папка сборки C++]
```
играет 17 прогонов из `port/tools/trace/runs.txt` (700 000 кадров) с `game_trace` на Rust и сравнивает каждый с `golden.txt` — хешем строк порта на C++. При отличии, если указана папка сборки C++ с `game_trace`, печатает первый отличающийся кадр. Все 17 прогонов совпадают с портом на C++. `cargo test -p rr-core` запускает тесты без ROM; с `RR_ROM=<rom>` — ещё и сохранённое состояние, сыгранное дальше и сравненное с игрой, из которой оно сохранено.
