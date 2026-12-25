# River Raid на Rust

[English](README.md) | [Русский](README.ru.md) | Українська | [Deutsch](README.de.md) | [Polski](README.pl.md) | [Italiano](README.it.md) | [Español](README.es.md) | [中文](README.zh.md) | [日本語](README.ja.md)

Неофіційний фанатський проєкт з навчальною метою, не пов'язаний з Activision; жодних частин гри в ньому немає (див. застереження в [../README.uk.md](../README.uk.md)). Як і порт на C++, він читає графіку й таблиці з вашого власного файлу ROM.

Порт на C++ з гілки `main` (`port/src`, `port/game/river_raid.cpp`), перенесений на Rust файл за файлом і клас за класом, з навчальною метою. Головним лишається порт на C++: він звіряється з оригіналом (atari800), а порт на Rust звіряється з ним.

## Будова
- `rr-core`: гра, без залежностей. Один модуль на кожен файл C++, під тими самими іменами (`river_gen.rs` — це `river_gen.h/.cpp`, `objects.rs` — `objects.h/.cpp`...); `Game` поділена як у C++ (`game.rs` — це `game.cpp`, `game_plane.cpp`, `game_players.cpp`, `game_reset.cpp`, `game_state.cpp`; `display.rs` — `display.cpp`). Не перенесена карта RAM оригіналу (`ram_map`, `game_ram.cpp`): нею користуються лише звірки з оригіналом. Шрифт AltirraOS береться з `port/src/os_font.cpp` під час збирання (`build.rs`), тож його копія одна.
- `rr-trace`: `game_trace`, що пише той самий рядок на кадр, що й `port/tools/game_trace.cpp`.
- `river-raid`: гра для десктопа на SDL3 (crate `sdl3`), з ключами й керуванням гри на C++. Як і там, на дисплеї з частотою, кратною частоті Atari, гра йде з цією частотою, поділеною на кратність (кожен кадр на екрані однакову кількість оновлень), а звук перераховується під неї; є й `-fullscreen_exclusive`, `-stats`, `-shot`. SDL3 шукається як у збиранні C++ (`river-raid/build.rs`): установлений (pkg-config; на Windows — `SDL3.lib` у `SDL3_LIB_DIR` або `LIB`, а `SDL3.dll` поруч із програмою), а якщо його немає — збирається з сирців один раз і підключається статично. Під Windows це програма без консолі, з іконкою гри на C++ (`port/windows/river_raid.rc`, вбудовується через `build.rs`); `-stats` друкує в консоль, з якої її запустили. Вікно з високою щільністю пікселів, як у гри на C++. На macOS `rust/macos/bundle.sh [rom]` збирає `target/release/river_raid.app` так само, як `port/macos/macos.cmake`: той самий `Info.plist`, іконка і ваш ROM усередині (лише для вас, не поширюйте). Переглядач річки — `river_view` (`src/river_view.rs`, з `port/viewer/river_view.cpp`), з ключами й клавішами переглядача на C++; спільне для двох програм (вікно, масштабування, палітра, темп за дисплеєм, вказівник миші) — бібліотека `rr_host` (`src/host.rs`, як `port/sdl/host_sdl3.cpp`). Хост на C++ уміє й SDL2 (для Switch; UWP збирається на форку SDL3, де UWP збережено); тут лише SDL3, порт на Rust — для десктопа.
- Обидві програми типово збирають картинку на GPU з текстур (річка та її об'єкти, панель і рядок, що біжить), а з `-render buffer` (G) малюють її попіксельно, як програми на C++ (`src/sprite_render.rs`, з `port/sdl/sprite_render.cpp`); `-check_render` порівнює обидва способи. У `.vscode/` задачі збирання і конфігурації запуску для VS Code (rust-analyzer; CodeLLDB, на Windows налагоджувач Microsoft).

## Як C++ став Rust
- Байти лишаються `u8` і переповнюються як у C++: кожне переповнення, задумане грою, там і тут записане через `lo()` (`fixed.rs`); перевірки переповнення Rust у налагоджувальному збиранні знайдуть будь-яке інше.
- Класи стали структурами з блоками `impl`; види об'єктів (`ObjectKind` і його підкласи) — trait з одним статичним об'єктом на вид (`object_kind()`).
- Посилання на ROM, які зберігає C++, стали позиченим `&Rom`: він передається (генераторові й об'єктам) або зберігається з часом життя (`Game<'r>`).
- `std::function` став `&mut dyn FnMut`: RANDOM у POKEY (`random`), виклик після зіткнень (`after_display`, тепер аргумент `Game::frame`).
- Збережений стан — копія структур (`SavedState`), а не запаковані байти: у Rust немає `memcpy` об'єктів, а в пам'яті він і не потрібен.

## Збирання
```
cd rust
cargo build --release                                            # установлений SDL3, а якщо його немає — SDL3 з сирців (потрібен CMake)
cargo build --release --features river-raid/build-from-source    # SDL3 з сирців, навіть якщо його встановлено
target/release/river_raid ../rom/River_Raid.rom
macos/bundle.sh                                                  # macOS: target/release/river_raid.app
```

В IDE: `rust/CMakeLists.txt` створює рішення Visual Studio або проєкт Xcode, збірка в якому викликає cargo (Debug — `cargo build`, решта — `cargo build --release`, у той самий `target/`), а програми `river_raid` і `river_view` запускаються під налагоджувачем IDE (F5, Cmd+R), кожна зі своїм головним файлом; кожен крейт — окремий проєкт зі своїми файлами, щоб їх бачити й ставити точки зупину.
```
cmake -S rust -B rust/build/vs -G "Visual Studio 17 2022" -DRR_ARGS="шлях/до/River_Raid.rom -stats"
cmake -S rust -B rust/build/xcode -G Xcode -DRR_ARGS="шлях/до/River_Raid.rom"
```
`RR_ARGS` — аргументи програм, `RR_WORKING_DIR` — тека, в якій вони запускаються. Чи є що збирати, знає лише cargo, тому Visual Studio при кожному запуску вважає його проєкти застарілими й питає; Tools → Options → Projects and Solutions → Build and Run → «Always build» прибирає питання (збірка без змін триває мить; налаштування спільне для всіх рішень Visual Studio).

Без робочого столу (консоль Linux, наприклад на Raspberry Pi): SDL сам малює на екран (драйвер `kmsdrm`) і читає клавіатуру з `/dev/input`; для цього потрібні групи `video`, `render` і `input` (`sudo usermod -aG video,render,input $USER`, потім увійти знову), а для SDL, зібраного з вихідних кодів, — `libudev-dev`. Там курсор приховано, а Esc закриває програму.

## Звірка з портом на C++
```
rust/check.sh [-quick] <rom> [тека збирання C++]
```
грає 17 прогонів з `port/tools/trace/runs.txt` (700 000 кадрів) з `game_trace` на Rust і порівнює кожен з `golden.txt` — гешем рядків порту на C++. У разі відмінності, якщо вказано теку збирання C++ з `game_trace`, друкує перший відмінний кадр. Усі 17 прогонів збігаються з портом на C++. `cargo test -p rr-core` запускає тести без ROM; з `RR_ROM=<rom>` — ще й збережений стан, зіграний далі й порівняний з грою, з якої його збережено.
