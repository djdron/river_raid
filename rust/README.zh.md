# River Raid 的 Rust 版

[English](README.md) | [Русский](README.ru.md) | [Українська](README.uk.md) | [Deutsch](README.de.md) | [Polski](README.pl.md) | [Italiano](README.it.md) | [Español](README.es.md) | 中文 | [日本語](README.ja.md)

非官方的爱好者学习项目，与 Activision 无关；不包含游戏的任何部分（见 [../README.zh.md](../README.zh.md) 中的声明）。与 C++ 移植版一样，它从你自己的 ROM 文件中读取图形和数据表。

把分支 `main` 的 C++ 移植版（`port/src`、`port/game/river_raid.cpp`）逐个文件、逐个类地搬到 Rust，用于学习。C++ 移植版仍是主版本：它与原版（atari800）对照校验，Rust 版再与它对照校验。

## 结构
- `rr-core`：游戏本身，无依赖。每个 C++ 文件对应一个同名模块（`river_gen.rs` 即 `river_gen.h/.cpp`，`objects.rs` 即 `objects.h/.cpp`……）；`Game` 按 C++ 的方式拆分（`game.rs` 包含 `game.cpp`、`game_plane.cpp`、`game_players.cpp`、`game_reset.cpp`、`game_state.cpp`；`display.rs` 即 `display.cpp`）。未搬过来的是原版 RAM 映射（`ram_map`、`game_ram.cpp`），它只用于与原版的对照。AltirraOS 字体在构建时从 `port/src/os_font.cpp` 中取出（`build.rs`），因此只有一份。
- `rr-trace`：`game_trace`，每帧写出与 `port/tools/game_trace.cpp` 相同的一行。
- `river-raid`：基于 SDL3（`sdl3` crate）的桌面版游戏，选项和操作与 C++ 版相同。与 C++ 版一样，在刷新率是 Atari 帧率整数倍的显示器上，游戏按刷新率除以倍数运行（每帧在屏幕上停留相同次数的刷新），声音随之重采样；`-fullscreen_exclusive`、`-stats` 和 `-shot` 也都有了。SDL3 的查找方式与 C++ 构建相同（`river-raid/build.rs`）：优先使用已安装的（pkg-config；Windows 上为 `SDL3_LIB_DIR` 或 `LIB` 中的 `SDL3.lib`，`SDL3.dll` 放在程序旁边），若没有则从源码构建一次并静态链接。在 Windows 上它是没有控制台的程序，带有 C++ 版游戏的图标（`port/windows/river_raid.rc`，由 `build.rs` 链接进来）；`-stats` 输出到启动它的控制台。窗口与 C++ 版一样使用高像素密度。在 macOS 上，`rust/macos/bundle.sh [rom]` 按 `port/macos/macos.cmake` 的方式生成 `target/release/river_raid.app`：相同的 `Info.plist`、图标，以及放在其中的你的 ROM（仅供自己使用，请勿分享）。河流查看器是 `river_view`（`src/river_view.rs`，来自 `port/viewer/river_view.cpp`），选项和按键与 C++ 查看器相同；两个程序共用的部分（窗口、缩放、调色板、按显示器定节奏、鼠标指针）在库 `rr_host` 中（`src/host.rs`，对应 `port/sdl/host_sdl3.cpp`）。C++ 宿主层也支持 SDL2（用于 Switch；UWP 基于保留了 UWP 支持的 SDL3 分支构建）；这里只用 SDL3，因为 Rust 版只面向桌面。
- 两个程序默认在 GPU 上用纹理拼出画面（河流及其物体、仪表板和滚动字幕），用 `-render buffer`（G）则逐像素绘制，与 C++ 版相同（`src/sprite_render.rs`，来自 `port/sdl/sprite_render.cpp`）；`-check_render` 比较两种方式。`.vscode/` 里有 VS Code 的构建任务和启动配置（rust-analyzer；CodeLLDB，Windows 上用微软的调试器）。

## C++ 如何变成 Rust
- 字节仍是 `u8`，像 C++ 中一样回绕：游戏有意的每一处回绕在两边都用 `lo()` 写出（`fixed.rs`）；Rust 在调试构建中的溢出检查会发现其他任何回绕。
- 类变成带 `impl` 块的结构体；各种物体（`ObjectKind` 及其子类）变成一个 trait，每种一个静态对象（`object_kind()`）。
- C++ 保存的 ROM 引用变成借用的 `&Rom`：或作为参数传入（生成器和物体），或带生命周期保存（`Game<'r>`）。
- `std::function` 变成 `&mut dyn FnMut`：POKEY 的 RANDOM（`random`），碰撞之后的回调（`after_display`，现在是 `Game::frame` 的参数）。
- 存档是结构体的副本（`SavedState`），而不是打包的字节：Rust 没有对象的 `memcpy`，而在内存里也不需要。

## 构建
```
cd rust
cargo build --release                                            # 使用已安装的 SDL3；若没有，则从源码构建 SDL3（需要 CMake）
cargo build --release --features river-raid/build-from-source    # 即使已安装也从源码构建 SDL3
target/release/river_raid ../rom/River_Raid.rom
macos/bundle.sh                                                  # macOS：target/release/river_raid.app
```

在 IDE 中：`rust/CMakeLists.txt` 生成 Visual Studio 解决方案或 Xcode 项目，其构建调用 cargo（Debug 为 `cargo build`，其余为 `cargo build --release`，输出到同一个 `target/`），其中的程序 `river_raid` 和 `river_view` 在 IDE 的调试器中启动（F5、Cmd+R），各自带着主文件；每个 crate 都是带有自身文件的独立项目，便于查看和设置断点。
```
cmake -S rust -B rust/build/vs -G "Visual Studio 17 2022" -DRR_ARGS="路径/River_Raid.rom -stats"
cmake -S rust -B rust/build/xcode -G Xcode -DRR_ARGS="路径/River_Raid.rom"
```
`RR_ARGS` 是程序的参数，`RR_WORKING_DIR` 是程序启动时所在的文件夹。是否有东西要构建只有 cargo 知道，所以 Visual Studio 每次启动都认为这些项目已过期并询问；Tools → Options → Projects and Solutions → Build and Run → “Always build” 可去掉该询问（没有改动的构建只需片刻；该设置属于 Visual Studio，对所有解决方案生效）。

没有桌面时（Linux 控制台，例如树莓派上）：SDL 自己在屏幕上绘制（它的 `kmsdrm` 驱动），并从 `/dev/input` 读取键盘；为此需要 `video`、`render` 和 `input` 组（`sudo usermod -aG video,render,input $USER`，然后重新登录），从源码构建的 SDL 还需要 `libudev-dev`。此时鼠标指针隐藏，按 Esc 退出程序。

## 与 C++ 版对照
```
rust/check.sh [-quick] <rom> [C++ 构建目录]
```
用 Rust 版 `game_trace` 运行 `port/tools/trace/runs.txt` 中的 17 局（700 000 帧），并把每局与 `golden.txt`（C++ 版各行的哈希）比较。若有差异且给出了含 `game_trace` 的 C++ 构建目录，则打印第一个不同的帧。全部 17 局都与 C++ 版相同。`cargo test -p rr-core` 运行不需要 ROM 的测试；设置 `RR_ROM=<rom>` 时，还会测试一个存档：继续运行后与存档来源的那局游戏比较。
