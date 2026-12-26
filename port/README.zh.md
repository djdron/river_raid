# River Raid 的 C++ 移植

[English](README.md) | [Русский](README.ru.md) | [Українська](README.uk.md) | [Deutsch](README.de.md) | [Polski](README.pl.md) | [Italiano](README.it.md) | [Español](README.es.md) | 中文 | [日本語](README.ja.md)

一个出于学习目的的非官方爱好者项目，与 Activision 和 Microsoft 无关；不包含游戏的任何部分（见 [../README.zh.md](../README.zh.md) 中的声明）。

完整的游戏：`river_raid` 像原版一样运行 River Raid——演示模式、选择游戏、单人和双人、飞机、燃料、敌人、桥、分数、生命、最高分、暂停和声音。河流生成器和游戏逻辑逐帧产生与原版相同的 RAM 状态，绘制出相同的屏幕（见“验证”）。

## 构建
```
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build
```
核心和工具只需要 C++17 编译器。游戏 `river_raid` 和查看器 `river_view` 需要 SDL3：如果 CMake 找到已安装的 SDL3（3.4 或更新），就使用它，否则在配置时从 GitHub 下载 SDL 3.4.20（需要 git 和网络）并静态链接。在 Linux 上从源码构建 SDL 需要 X11/Wayland 开发包（见 SDL 的 `docs/README-linux.md`）。缺少这类包时 SDL 3.4 会报错停止，并给出不带它构建的选项（例如 `-DSDL_X11_XCURSOR=OFF`）。完全不用 SDL：`cmake -S . -B build -DRR_VIEWER=OFF`。

用 SDL2 代替 SDL3（用于 SDL3 不支持的平台）：`cmake -S . -B build -DRR_SDL2=ON`。这时 CMake 使用已安装的 SDL2（2.0.18 或更新）或下载 SDL 2.32.10。程序只通过 `sdl/host.h` 与 SDL 打交道，它为每个版本各实现一次；两者给出相同的画面。游戏作为适用于 Windows 和 Xbox 的 UWP 应用：[uwp/README.zh.md](uwp/README.zh.md)。作为 Nintendo Switch 的 homebrew：[switch/README.zh.md](switch/README.zh.md)。

在 Windows 上用 Visual Studio：`cmake --build build --config Release`，程序位于 `build\Release\`。已在 Windows（MSVC）、macOS（Xcode，Apple M2）和 Linux（gcc）上构建并试玩。

没有桌面时（Linux 控制台，例如树莓派上）：SDL 自己在屏幕上绘制（它的 `kmsdrm` 驱动），并从 `/dev/input` 读取键盘；为此需要 `video`、`render` 和 `input` 组（`sudo usermod -aG video,render,input $USER`，然后重新登录），从源码构建的 SDL 还需要 `libudev-dev`。此时鼠标指针隐藏，按 Esc 退出程序。

在 Windows 上，程序带有图标（`windows/river_raid.ico`），显示在资源管理器和窗口上。在 macOS 上，游戏构建为应用 `build/river_raid.app`，内含图标和 ROM（仓库中的 `rom/River_Raid.rom`，其他 ROM 用 `-DRR_MACOS_ROM=...`），因此可以从 Finder 启动；这样的应用只属于你，不要分享。从终端传选项：`open build/river_raid.app --args -pal` 或 `build/river_raid.app/Contents/MacOS/river_raid -pal`。查看器仍是普通程序。游戏窗口使用高像素密度：在 Retina 显示器（以及 Wayland）上，画面按屏幕自身的像素绘制，而不是由系统放大；在 Windows 上程序是 DPI 感知的（由 SDL 实现）。

## 游戏
```
river_raid [rom] [选项]
```
不带参数时，它会自己找到 ROM（见 `rom`），并像卡带一样启动：先演示模式，然后按 START。

| 选项 | 作用 |
|---|---|
| `rom` | 卡带映像（8192 字节）。默认在当前文件夹及其上至三层文件夹中寻找 `rom/River_Raid.rom`，所以从仓库或 `port/build/Release` 不带参数即可启动 |
| `-os 文件` | 来自 Atari 自己操作系统的字母和数字：一个 OS ROM 映像（10 KB 或 16 KB）或一个 1 KB 的字体。不指定时使用内置的 AltirraOS 字体 |
| `-seed N`, `-s N` | 另一条河，有另外的敌人和加油站。N 是河流生成器开始时的状态，从 1 到 16777215。游戏 1 从这条河的起点开始，游戏 3–8 从它的第 5、20、50 座桥开始；每局保持通常的关卡，所以难度照常增长。卡带自己的河是 `-seed 16241891` |
| `-bridge N`, `-b N` | 每局（1–8）都从第 N 座桥开始，1 到 99999：桥计数器显示 N（超过 9999 时显示其后 4 位，因为原版的计数器会循环），关卡为该桥的关卡（80 之后关卡在 79/80 之间交替，与原版一样）。也可以和 `-seed` 一起用。起点通过让河流生成器一直运行到那里来求得（9999 不到一秒，99999 约 8 秒） |
| `-random N`, `-r N` | POKEY 的 RANDOM 计数器的初始值，它决定哪个敌人何时醒来以及爆炸的噪声。默认取自时钟，就像真机的值取决于开机的时刻，所以每次运行都不同；相同的 N 加上相同的输入，运行会完全重复 |
| `-pal`, `-p` | 作为 PAL 机器运行（欧洲）：每秒 49.86 帧而不是 59.92，所以整个游戏慢约 17%，就像在欧洲电视上一样；面板按 PAL 机器的显示方式排列（更高）；声音略低；加油站一直变少到第 47 关而不是第 46 关；PAL 颜色。在 50 或 100 Hz 的屏幕上游戏与之同步 |
| `-colours ntsc\|pal`, `-c ntsc\|pal` | NTSC 或 PAL 机器的颜色；默认 PAL。游戏中按 C 切换 |
| `-palette altirra\|atari800`, `-v altirra\|atari800` | 颜色模型：`altirra`（默认）或 `atari800`（与模拟器 atari800 默认显示的一致）。游戏中按 V 切换 |
| `-border`, `-o` | 像模拟器那样显示带黑色边框的整帧（384×240，两侧各去掉 10 列）。默认窗口只显示游戏画面和完整的滚动字幕，364×200 (`-pal`: 364×213)，因此全屏时画面大约大 20%，窗口则相应地矮一些。游戏中按 O 切换 |
| `-filter sharp\|nearest\|linear`, `-l sharp\|nearest\|linear` | 画面如何缩放到窗口或屏幕：`sharp`（默认）先以整数倍、清晰的像素放大，再平滑缩放到最终尺寸，因此保持清晰且每个像素一样大；`nearest` 是简单的方块，但在非整数倍缩放时（横向总是如此，因为 Atari 的像素不是正方形）有些列会宽出一个屏幕像素；`linear` 平滑但模糊。游戏中按 L 切换 |
| `-render sprites\|buffer`, `-g sprites\|buffer` | 画面怎样绘制：`sprites`（默认）在 GPU 上用纹理拼出来，就像 ZX Spectrum Next 和 TS-Conf 移植版用硬件精灵画物体那样。河流的各行放在一张环形纹理里，每行在出现时只画一次；河流滚动靠改变从环形纹理复制的起点，就像 ANTIC 靠显示列表中的地址。岸边的装饰、物体、飞机、坦克和它的炮弹都从启动时一次建好的图集中复制，就像那些移植版在启动时载入精灵：一张装饰图集，每种宽度一幅图；一张物体图集，含朝两个方向的物体图像，以及飞机、坦克和炮弹的各帧，白色，用颜色调制上色。在 SDL 支持调色板纹理（3.4）时，环形纹理和图集保存颜色索引，因此击中桥后水面的闪烁和更换调色板只改变它们的调色板，就像颜色寄存器；否则它们保存颜色，并为闪烁的水另备一张环形纹理和一张装饰图集，所以只有更换调色板（C、V）时才重画。仪表板的灰底、油量指针和徽标是填充矩形；仪表板和滚动字幕的每个字符都从一张白色的字符形状图集中按各自的颜色复制（`sdl/sprite_render.cpp`）。游戏需要而图集里没有的图像会报错。游戏中只上传新出现的一行河流；SDL 会合并这些复制，每帧大约 7 次绘制调用。`buffer` 像原版一样把一切逐像素画进屏幕缓冲区。两种方式画面完全相同；用 `sprites` 时屏幕缓冲区完全不画，所以模拟耗时更少（`-stats` 会显示正在用哪种）。游戏中按 G 切换 |
| `-renderer NAME`, `-d NAME` | SDL 的渲染驱动：`direct3d11`、`direct3d12`、`vulkan`、`opengl`、`metal`、`gpu`、`software`…（否则由 SDL 选择；`-stats` 显示正在使用的驱动及其所用显卡）。`gpu` 是 SDL 建在其 GPU API 之上的渲染器，该 API 依次尝试 Metal、Direct3D 12、Vulkan，取第一个可用的（可用 `SDL_GPU_DRIVER` 指定）。在有两块显卡的电脑上，`direct3d11`（Windows 上的默认）和 `vulkan` 使用列表中的第一块，通常是集成显卡，而 `direct3d12` 和 `gpu` 请求高性能显卡（`gpu` 加 `SDL_RENDER_GPU_LOW_POWER=1` 时用集成显卡）：集成显卡驱动较旧时有用。在任何显卡上，创建 Direct3D 12 或 Vulkan 设备启动时都可能要约一秒，而 `direct3d11` 只要几十毫秒（`-stats`）。在 macOS 上 `vulkan` 是 MoltenVK，SDL 只按名字查找它：若未设置 `SDL_VULKAN_LIBRARY`，程序把 `/usr/local/lib`（Vulkan SDK 的全局安装、Intel 上的 Homebrew）、`/opt/homebrew/lib` 或 `~/VulkanSDK/<版本>/macOS/lib` 中找到的第一个 `libMoltenVK.dylib` 交给它。无法打开的渲染器会报错 |
| `-fullscreen`, `-f` | 启动时即全屏（F 切换；配合 `-fullscreen_exclusive` 时使用其模式） |
| `-fullscreen_exclusive`, `-fe` | 全屏（F）把显示器切换到独占模式：桌面的分辨率，60 Hz，`-pal` 时 50 Hz，或其倍数（120、100……）中最接近桌面刷新率的那个（P 切换机器时一起切换），游戏随之与显示器同步；显示器都没有时，全屏仍是原样的桌面。退出全屏后恢复桌面的模式。Wayland 下无效：它不允许程序更改显示器的模式 |
| `-stats`, `-st` | 输出渲染器及其所用显卡（`gpu` 还有它选用的 API）和屏幕刷新率、启动各步用时（SDL_Init、窗口、渲染器、画面纹理与声音；然后是第一幅画面及其 present()），然后每秒输出：由什么决定游戏节奏（屏幕刷新或时钟）、每秒帧数和画面数、模拟和绘制所用时间（含等待 vsync）以及声音队列 |
| `-nosound`, `-ns` | 无声音：完全不运行声音芯片（也可用来测量它的开销；`-stats`） |
| `-help`、`-h` | 选项和按键（在 Windows 上输出到启动程序的控制台，否则显示在消息框中）。大多数选项有按对应按键命名的简写，任何选项也可以写成两个短横线：`-b 60`、`--bridge 60` 和 `-bridge 60` 相同；`-help` 会列出它们 |

窗口标题显示当前的机器（PAL 或 NTSC）、颜色和缩放方式。在 60 Hz（或 120 Hz……）的屏幕上，游戏正好以屏幕的刷新率运行（60 帧/秒，而不是 Atari 的 59.92），以便每帧在屏幕上停留同样长的时间；在其他屏幕上则以 Atari 的速率运行。在绘制画面需要等待屏幕刷新的场合（Windows 全屏；Mac 上窗口中也是如此，Metal 在取下一个缓冲区时等待，而不是在 present() 中），由屏幕刷新决定节奏：帧随已过去的完整刷新次数前进，因此中间多出的画面只是再次显示同一帧；其他情况下由时钟决定节奏，每帧在到时间时只绘制一次。

如果系统让游戏停顿超过 0.1 秒（例如切换窗口时），游戏从那一刻继续，而不是一口气补跑错过的帧，声音既不落后也不中断。拖动窗口或改变窗口大小时（在 Mac 上是改变大小），游戏继续运行，画面跟着窗口：这时系统把程序留在它自己的循环里，由 event watch 捕获的 SDL expose 事件来运行游戏的每一轮。此时 Windows 每秒显示约 30 幅画面，改变大小时略少。

示例：`river_raid -bridge 30` 从第 30 座桥开始；`river_raid -seed 12345` 是另一条河；`river_raid -seed 12345 -bridge 80` 是这条河最难的部分。

开机后，演示模式在河上飞行。START 开始游戏；SELECT（或 OPTION）选择游戏 1–8：偶数编号是双人游戏（玩家轮流），游戏 3–4、5–6、7–8 从第 5、20、50 座桥开始。Atari 键盘上的任意键可以暂停。游戏结束后画面会停住，直到演示模式重新开始（约 35 秒）。游戏和查看器用常规方式退出：关闭窗口、Alt+F4、Cmd+Q。

| 按键 | Atari |
|---|---|
| 方向键或 W A S D | 摇杆：左/右转向，上加速，下减速；任意方向都会让飞机从桥边出发 |
| 左/右 Ctrl、Z、X | 开火 |
| F4 或 Enter | START |
| F3 | SELECT |
| F2 | OPTION |
| 空格 | 键盘上的一个键：暂停 |
| F、F11 或 Alt+Enter | 全屏 |
| C | NTSC / PAL 颜色 |
| V | 颜色模型 Altirra / atari800 |
| O | 只显示游戏画面 / 带边框的整帧 |
| P | 另一种机器，NTSC / PAL，重新开机（同 `-pal`；在 Xbox 上电视切换到 50 Hz 再切回） |
| L | 缩放：sharp / nearest / linear |
| G | 河流区域：在 GPU 上用纹理拼出 / 逐像素绘制（同 `-render`） |
| F7 / F8 | 保存游戏状态 / 回到该状态（仅在内存中，退出即失效） |
| Esc | 退出全屏；无桌面（kmsdrm）时退出程序 |
| 鼠标点击 | 隐藏鼠标指针，直到鼠标移动（进入全屏也一样） |

键盘同时控制两个摇杆，所以一个人也能玩双人游戏。手柄：第一个是摇杆 1（在没有第二个时也是摇杆 2），第二个是摇杆 2；十字键或左摇杆，A/B/Y 或右扳机开火，X = 暂停，Start = START，Back = SELECT，RB / LB = F7 / F8（保存状态 / 回到该状态），LT = L（缩放），Back 与 Start 同时按 = P（另一种机器）。 左摇杆按倾斜角度判断，所以向后拉时稍微偏向一侧也只会减速；转向需要推得更远（55%），加速或减速只需 30%。

## 河流查看器
```
river_view [rom] [选项]
```
它显示原版的演示模式，即没人按 START 时播放的河上飞行：开机后屏幕被游戏 1 的河填满，然后每帧滚动 1 行；船和直升机醒来并移动，坦克开向桥并开火，直升机发射导弹（移植的游戏逻辑，`src/game*.cpp`）；下面是状态栏和滚动字幕，有制作人员、“Press START key”和彩虹色的 Activision 标志。选项与游戏相同：`rom`、`-os`、`-seed`、`-bridge`（查看器先只用河道从河的起点飞到该桥，9999 需要几秒，然后按连续飞行时的样子显示它；可以一直往回看到起点）、`-random`、`-pal`、`-colours`、`-palette`、`-border`、`-filter`, `-render`, `-renderer`, `-fullscreen`；以及它自己的 `-sound` (`-m`)：带声音的演示模式（见 M）。`-stats` 与游戏相同。查看器的节奏与游戏一致：在 x1 下每帧在屏幕上停留的时间相同。

字母和数字 1–9 来自操作系统的字体，卡带里没有。移植版内置了 AltirraOS 的字体：随 atari800 一起发布的免费替代操作系统（许可：保留版权声明即可复制和修改，见 `src/os_font.cpp`）；参考记录也是用它做的。`-os 文件` 从 OS ROM 映像（10 KB 或 16 KB）或 1 KB 字体文件中读取 Atari 自己操作系统的字体。

| 按键 | 动作 |
|---|---|
| 空格 | 暂停 |
| 上 / 下 | 更快 / 更慢，经过停止直到倒着飞（两个方向都从 x1/4 到 x16） |
| 鼠标滚轮、PgUp / PgDn | 手动沿河滚动，每次一屏 |
| Backspace | 回到最新的一行，以正常速度 |
| B / Shift+B | 下一座 / 上一座桥 |
| Alt+B / Alt+Shift+B | 前进 / 后退 10 座桥 |
| Ctrl+B / Ctrl+Shift+B | 前进 / 后退 100 座桥 |
| Home | 回到第 1 座桥，即河的起点 |
| F1 / F2 / F3 | 声音测试：通过游戏的声音驱动播放爆炸 / 射击 / 得分声（演示模式本身是无声的，和原版一样） |
| F | 全屏 |
| C | NTSC / PAL 颜色 |
| V | 颜色模型 Altirra / atari800 |
| O | 只显示游戏画面 / 带边框的整帧 |
| L | 缩放：sharp / nearest / linear |
| G | 河流区域：在 GPU 上用纹理拼出 / 逐像素绘制（同 `-render`） |
| M | 声音开 / 关：坦克炮弹、直升机导弹和飞机引擎，与游戏中相同（原版没有：原版演示模式是无声的）；向前时任何速度都有声音，引擎随速度变化，就像飞机加速或减速；倒退时声音倒放，像倒带一样 |
| Esc | 退出全屏；无桌面（kmsdrm）时退出程序 |
| 鼠标点击 | 隐藏鼠标指针，直到鼠标移动（进入全屏也一样） |

与原版的屏幕相比（演示模式，第 1000–2300 帧，使用原版的 RANDOM 值）：河的区域和状态栏逐像素一致，滚动字幕也一致，只有最外侧的列除外（24 以左、359 以右），那里模拟器对边缘的精细滚动处理不同。

哪个物体何时醒来，由 POKEY 的 RANDOM 寄存器决定，它是一个硬件计数器，读取的时刻取决于整台机器的时序。移植版模拟了这个计数器（`src/pokey_random.h`），并从时钟启动它，就像真机在开机时启动它一样，因此每次运行都不同，和真机一样；`-random N` 可以重复一次运行。

## 内容
| 文件 | 内容 |
|---|---|
| `src/rom.h` | 卡带映像，以及移植版从中读取的每张表的具名访问函数（形状、颜色、分数、生成器表、状态栏文字……）；物体类型 |
| `src/fixed.h` | 游戏的小数值类型，按原版的存放方式：会回绕的字节、进位推动整数字节的小数字节、BCD 计数器（`Bcd<N>`）；由 `tools/fixed_check.cpp` 检验 |
| `src/river_gen.h/.cpp` | 河道生成器：`RiverGen::startGame(n)`，然后 `nextLine(line, shores, obstacle)`——每次调用生成一行屏幕；关于物体它只知道正在顶部出现的那个在哪里（`BankObstacle`） |
| `src/objects.h/.cpp` | 物体：`Objects` 保存 11 个槽位、坦克、它的炮弹和直升机的导弹，并随着河道的到来放置新物体（`afterLine`）；每种行为一个类（`Jet`、`Helicopter`、`Balloon`、`Ship`、`Bridge`、`FuelDepot`、`Explosion`），负责动画和移动 |
| `src/tank.h/.cpp` | 岸边道路上的坦克、它的炮弹和直升机的导弹，以及它们的移动 |
| `src/world.h/.cpp` | `World`：河道和物体一起逐行运行；`World::State` 是存档中保存的它们的状态 |
| `src/river.h/.cpp` | 屏幕上的河：它的各行，每行的岸（河岸和水在哪里，由生成器记下：碰撞看的就是它），河岸上的装饰，每个都是独立的对象（`Decoration`：在哪里、哪个位图、从哪一行起）；`lineBytes()` 按原版屏幕内存中的样子画出一行；`topLineMatchesRam` 把最上一行与原版的比较 |
| `src/river_draw.h/.cpp` | 像屏幕上那样绘制一行：河岸色调、桥边的公路、物体的精灵（`drawScreenLine`） |
| `src/plane.h`、`src/bullet.h` | 飞机（转向、速度、燃料、状态）和它的子弹 |
| `src/match.h/.cpp` | 一局游戏：游戏编号、轮到谁、两位玩家的分数、桥数和生命、最高分；加分和奖励飞机；它们在面板上的显示 |
| `src/players.h`、`src/panel.h` | 另一位玩家的分数、桥数和生命，最高分及其校验字节；状态面板的 60 个字符 |
| `src/sound.h/.cpp` | 游戏请求的声音，以及播放它们的驱动（VBI B2A5–B3D8） |
| `src/palette.h/.cpp` | NTSC 和 PAL 机器的 Atari 颜色（`atariRgb`）：Altirra 和 atari800 的模型 |
| `src/game.h`、`src/game*.cpp` | 游戏：原版的主循环和 VBI，逐帧——演示模式、控制台按键、飞机、燃料、碰撞、爆炸、分数、生命、玩家、坠毁与重开、游戏结束、最高分；它包含上面各部分 |
| `src/console.h/.cpp` | 主机的模式和计数器：帧计数、演示模式及其计时器、无输入的时间（屏幕会关闭）、暂停、SELECT 的重复 |
| `src/display.cpp` | 显示中河的部分：每个物体位于其槽位的 y，碰撞是简单的几何（没有显示列表中断，见 [docs/DLI_REMOVAL.zh.md](../docs/DLI_REMOVAL.zh.md)），河区域的画面 |
| `src/pokey_random.h` | POKEY 的 RANDOM 计数器 |
| `src/pokey_sound.h/.cpp` | POKEY 声音：四个声道、分频器和噪声计数器，逐周期生成 |
| `src/status_bar.h/.cpp` | 状态栏和滚动字幕：字符集、状态栏、滚动步进、绘制 |
| `src/os_font.h/.cpp` | 操作系统字体：内置 AltirraOS，或从 OS ROM 加载 |
| `src/ram_map.h`、`src/ram_map.cpp`、`src/game_ram.cpp` | 游戏各字节在原版 RAM 中的地址：每个类列出自己的字节（`mapRam`），`RamMap` 负责加载、写入和比较（用于验证） |
| `game/river_raid.cpp` | 游戏（SDL3）：画面、声音、键盘和手柄 |
| `viewer/river_view.cpp` | 河流查看器（SDL3），见上文 |
| `sdl/host.h`、`host_sdl3.cpp`、`host_sdl2.cpp` | 游戏和查看器的窗口、画面、声音、键盘和手柄，基于 SDL3 或 SDL2；隐藏鼠标指针 |
| `tools/river_map.cpp` | 生成河并保存为 PNG，样子和游戏中一样：`river_map <rom> <游戏 1..8> <行数> out.png [-pal] [-flat]`（`-flat`：只有位图，固定颜色） |
| `tools/river_dump.cpp` | 把生成的河以文本写出（每个点的颜色、放置的物体），供 `tools/doc_figures.py` 使用，后者绘制 [docs/HOW_IT_WORKS.zh.md](../docs/HOW_IT_WORKS.zh.md) 中的图：`python tools/doc_figures.py rom/River_Raid.rom`（需要 matplotlib） |
| `tools/sound_check.cpp` | 把声音驱动与原版写入 POKEY 的值比较（`rr_oracle -vbi`） |
| `tools/sound_render.cpp` | 用移植版的 POKEY 把 POKEY 写入记录渲染成 WAV，以便与模拟器的声音比较（`rr_oracle -wav`） |
| `tools/game_check.cpp` | 用原版的输入和 RANDOM 值，把游戏与原版的 RAM 记录逐帧比较（并把河的区域与其屏幕比较） |
| `tools/status_check.cpp` | 把状态栏和滚动字幕与原版的完整屏幕比较（`rr_oracle -screens A:B -ram A:B`） |
| `tools/render_check.cpp` | 把绘制结果与原版屏幕比较（`oracle/rr_oracle -ghost -strip 20`） |
| `tools/terrain_check.cpp` | 与参考记录比较（`oracle/rr_oracle -ram A:B`） |
| `tools/equivalence/` | 重构检查：移植版的旧提交与工作副本逐帧对比（见“代码”） |
| `tools/game_trace.cpp`、`tools/trace/` | 每帧一行，用游戏自己的名称记录游戏做了什么；`tools/trace/compare.sh` 运行 17 段录制并与参考提交逐帧比较（`-quick`：其中 5 段）：检查不应改变游戏的修改（见“代码”） |
| `tools/display_bench.cpp` | 用自动驾驶让游戏运行很多帧（计时、长时间运行） |
| `tools/fixed_check.cpp` | 对每个输入，把 `src/fixed.h` 的数值类型与它们取代的代码对照检验 |

生成器从用户的 ROM（`rom/River_Raid.rom`）读取表和图形；代码中没有游戏数据。

## 代码
移植版写得不需要手边有原版的反汇编也能读懂：
- 游戏由各自保存状态、知道自己该做什么的对象组成：飞机、它的子弹、河道（`RiverGen`）、河上的物体（`Objects`，每种行为一个类）、坦克、它的炮弹和导弹、玩家、面板、声音；`World` 逐行推进河道及其物体，`Game` 持有一切并像原版一样运行每一帧（[docs/OOP.zh.md](../docs/OOP.zh.md)：代码是如何走到这一步的）；
- 字段、函数和常量按含义命名（`plane.state`、`shell.timer`、`enteringSlot`、`positionObject`、`kFacingLeft`）；每个字段的注释给出它在原版 RAM 中的地址，每个函数给出它所来自的代码地址，因此仍可对照反汇编（`disasm/`）和记录；每个类还列出自己的字节及其地址（`mapRam`），因此状态可以与原版的 RAM 比较；
- 卡带的表通过 `src/rom.h` 中的具名访问函数读取（`rom.points(type)`、`rom.objectHeight(type)`、`rom.shellRise(t)`……），而不是按地址；
- 原版中 8 位回绕的值在这里也保持 8 位回绕（`lo()`），因为位置会绕过屏幕边缘；原版把 6502 的进位标志从一次加法带到下一次时，`addWithCarry`/`subtractWithBorrow` 会明确写出来；BCD 计数器（`Bcd<N>`，`src/fixed.h`）按 6502 十进制模式的方式相加，没有浮点数；
- 显示没有显示列表中断：每个物体位于其槽位的 y，碰撞是简单的几何（`display.cpp`）；游戏在 0.01–0.25% 的帧上与原版不同，即原版晚一帧才看到或根本没看到的某次接触；爆炸不和飞机及子弹做测试（原版中更靠下的爆炸会让飞机穿过敌人），物体的边缘只在游戏读取它的帧里计算（[docs/DLI_REMOVAL.zh.md](../docs/DLI_REMOVAL.zh.md)）。

不应改变行为的修改用 `tools/equivalence` 检查：它在工作副本旁构建一个旧提交（06ffc73 及以后），让两者在每局的 150 000 行河上（NTSC 和 PAL）、在从开机开始和从原版记录中 194 个状态开始的随机游戏上运行，每一步之后比较全部状态、屏幕和声音寄存器。生成器、游戏和显示的重命名和重构都这样检查过（0 差异），也通过了下面所有的检查。

```
port/tools/equivalence/build.sh 06ffc73
port/build/eq/eq
```

面向对象的重写（分支 `oop`）用 `tools/trace/compare.sh` 检查：`game_trace` 用游戏自己的名称，每帧写一行游戏做了什么（飞机、它的子弹、坦克、它的炮弹、导弹、槽位、分数、生命、河道、声音寄存器和画面的哈希），因此可以比较以不同方式保存状态的移植版本。脚本运行 17 段录制（NTSC 和 PAL、单人和双人、演示模式、坠毁和游戏结束、在河岸上空飞行的自动驾驶），并与 `tools/trace/REFERENCE` 中的参考提交逐帧比较；`-quick` 只运行其中 5 段。重写的每一步得到的录制都与 `dli_removed` 相同。

```
port/tools/trace/compare.sh -quick rom/River_Raid.rom
```

## 生成器如何工作
每次调用 `World::nextLine()` 生成屏幕最上方的新一行：
1. `countLines`：数行（块是 32 行，段是 2 块，到桥共 16 段），LFSR 走一步，在段的开头设定新的目标宽度（`chooseSectionWidth`：岛的出现与合拢）；
2. `changeIsland`：岛和水宽平滑地趋向目标；
3. `moveBank`：河岸的随机游走，在界限处和新物体前掉头（`bankWouldHitObject`）；
4. `startDecoration`：河岸上的房子或山；
5. `drawLine`：这一行的岸（根据它的填充和来自 `$B800` 表的岸边片段）以及其上是哪个装饰的哪一行；河把每个装饰做成对象（`River::decorations`），`lineBytes()` 由此拼出一行的 48 个字节；
6. 然后是物体（`Objects::afterLine`）：槽位下移一行，每 16 行放置一个新物体（`chooseEnemy`、`positionObject`、`placeTank`）。生成器本身对物体只知道最新那个在哪里（`BankObstacle`），第 3 步会避开它。

生成既不依赖玩家，也不依赖 `RANDOM`。这在参考运行上检查过：不同的 POKEY 种子，以及机器人运行与无输入飞行相比，每一行的状态都相同。

## 验证
下面与原版的比对是在精确移植版上做的（标签 `dli_exact`，2026 年 12 月以前的 `main` 分支），那里的显示运行原版的显示列表中断。本分支的运行与 `dli_removed` 相同（`tools/trace/compare.sh`），只有少数碰撞只在游戏读取的地方计算；两者与原版的区别都只在碰撞（[docs/DLI_REMOVAL.zh.md](../docs/DLI_REMOVAL.zh.md)）。

- 从参考状态开始：整条河 119 758 行（120 000 帧），状态和位图行 0 差异。
- 从零开始（`startGame(1)`，不用模拟器）：在填满屏幕的 165 行之后，状态与原版一致，之后 29 757 行没有差异。
- 摧毁桥并有闪光效果的机器人游戏：只有重生帧有差异。它们来自尚未移植的重开代码。
- 检查能抓住故意引入的错误：四处故意破坏（游走条件、水宽、绘制、填充色）每一处都产生了差异。

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/ghost_film.txt 30001 out -ghost -ram 0:30000
port/build/terrain_check rom/River_Raid.rom out/ram.bin 0 240 29760 5 -fresh 1 145
```

绘制：在每个有新行进入屏幕第 20 行的帧，把原版的这一行与 C++ 生成器（从零启动）该行的 `drawScreenLine()` 比较。
- 物体放在生成器放置的位置：29 000 帧中 96.8% 的行相同（120 000 帧中 95.3%）。其余的在游戏移动过物体的地方不同。
- 物体位置取自运行中的游戏（`-ram`，槽位 x、标志、种类）：98.1% 相同；剩下的每一行只在公路上的坦克（`$38`）活动时不同，坦克由游戏逻辑绘制。29 600 行中 0 行无法解释。

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/ghost_film.txt 30001 out -ghost -strip 20 -ram 0:30000
port/build/render_check rom/River_Raid.rom out/strip.bin out/frames.csv -ram out/ram.bin
```
状态栏和滚动字幕：由操作系统字体和卡带构建的字符集与原版的 RAM 相同，滚动状态（$3FB3/$26/$27）每帧一致，绘制的第 180–239 行在全部 1299 帧中相同，只有滚动字幕最外侧的列除外（见“河流查看器”）。

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/attract_idle.txt 2300 out -screens 1000:2299 -ram 1000:2299
port/build/status_check rom/River_Raid.rom out/screens.bin out/ram.bin
```
演示模式中的游戏帧（`game_check`）：从开机后的状态（`Game::startAttract`）启动并给予原版的 RANDOM 值，移植版运行 19 900 帧（到第 20 座桥），在每个比较的字节上都与原版的 RAM 没有差异：生成器状态、物体槽位（位置、方向、种类、碰撞位）、坦克、它的炮弹、直升机导弹、碰撞结果、player-missile 内存、屏幕上的河流行。由此绘制的河的区域在全部 1299 个比较帧中与原版屏幕相同。

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/attract_idle.txt 20000 out -strip 20
port/build/game_check rom/River_Raid.rom out/ram.bin out/random.log 38 19900 -attract
```

有玩家的游戏（对带输入的运行做 `game_check`）。从演示模式的状态开始，移植版获得原版的输入和 RANDOM 值，然后独立运行，从不重新加载；每一帧都把它的 RAM 与原版比较（生成器、槽位、飞机、燃料、子弹、碰撞、分数、生命、两名玩家、最高分及其校验字节、状态栏、滚动字幕、player-missile 内存、屏幕行）：
- 单人机器人游戏（`start_only.txt -bot -seed 3`，8 950 帧：演示模式、START、4 架飞机、桥、坠毁与重开、游戏结束、再次演示模式）：每个比较帧都相同；
- 带 SELECT 和暂停键的双人游戏（`two_players.txt`，直到第 3 007 帧游戏结束）：直到游戏结束都相同（一帧，见下文）；
- 移植版绘制的河的区域（飞机、子弹、敌人、爆炸、坦克、炮弹）在一局机器人游戏的全部 1 565 个比较帧中与原版屏幕相同。

PAL 机器（`rr_oracle -pal`、`game_check -pal`）：在把原版当作 PAL Atari 运行的记录上做同样的检查：演示模式（2 974 帧）、机器人一直玩到游戏结束（5 974）、双人游戏（7 774）、屏幕上的河流区域（2 546 帧）、声音驱动（2 991）以及面板和滚动行（1 299）：没有差异。PAL 帧除显示列表外还改变了什么，也是这样找到的：312 行的一帧给 CPU 留的时间更多，所以开机在第 25 帧而不是第 38 帧进入演示模式，sub $B0F1 用 8 帧而不是 13 帧清空内存；又因为面板的显示中断晚结束 12 行，游戏结束时 VBI 先于 sub $B21A。

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/start_only.txt 6000 out -pal -bot
port/build/game_check rom/River_Raid.rom out/ram.bin out/random.log 25 5974 -attract -pal
```

原版结果取决于 CPU 周期的地方：
- DLI（标签 `dli_exact` 的 `display.cpp`）按周期计数运行，与参考模拟器对一条扫描线的时间分配相同：开头是 player/missile 和显示列表的读取，CPU 运行到第 28 周期，然后绘制整行（包括碰撞），再读取屏幕数据，WSYNC 在第 106 周期。这样就知道读取碰撞寄存器时是否已经看到当前扫描线：只在读取那一行碰到物体的子弹，在桥上算数（那条路径在第 28 周期之后读取），在别处不算，与原版一样。
- RAM 快照在帧末获取；通常这时原版的主循环正在等待下一帧（AE99–AE9E）。刚开始游戏时，河以每帧 2 行重新填充，此时它有时还在绘制第二行（每次填充 1 帧）。`game_check` 单独报告这样的帧，不做比较；下一帧又完全相同。
- 未模拟：游戏结束。主循环的游戏逻辑从第 160 条扫描线开始，与 DLI 和 VBI（第 248 条扫描线）共享 CPU。在游戏结束的那一帧，最高分检查及其校验字节（sub $B261、$B298）要花几千个周期，因此 `sub_B21A` 把帧计数器设为 $FF 的时机可能在 VBI 之前、之后，或者（双人游戏）在下一帧，取决于该帧中它之前所有代码的周期数。移植版在 VBI 之前做；这时帧计数器可能相差一，使之后的演示模式移动一帧。要重现它，需要该帧整个主循环的周期数（包括操作系统的中断处理程序）。

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/start_only.txt 9000 out -bot -seed 3
port/build/game_check rom/River_Raid.rom out/ram.bin out/random.log 38 8950 -attract
```

声音。声音驱动（VBI B2A5–B3D8，`Game::soundDriver`）在原版于一局机器人游戏每个 VBI 开始时的 RAM 上运行（2989 帧，其中 2199 帧有声音：引擎、燃料不足警告、爆炸、射击、得分、坦克炮弹）：每个 AUDF/AUDC 值都与原版写入的相同。POKEY 模型（`src/pokey_sound.cpp`）与 atari800 对相同寄存器写入产生的声音做了比较：随时间的响度相同（包络相关系数 0.95），相同音高的纯音相同，噪声的频谱形状相同（平滑频谱的余弦 0.94）；噪声逐个采样的图样不同，因为它取决于噪声计数器当时所处的位置。

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/start_only.txt 3000 out -bot -wav -vbi
port/build/sound_check rom/River_Raid.rom out/vbi.bin out/pokey.log out/random.log
port/build/sound_render out/pokey.log port.wav
```

两种绘制河流区域的方式（`-render`）逐像素比较：`river_raid -check_render N[:start@F]` 运行 N 帧（带 `start@F` 时，在第 F 帧开始一局，按住上和开火飞行），`river_view -check_render N` 显示 N 帧演示模式（每第 97 帧回看过去的某一时刻）；每帧都用两种方式绘制，打印出不同的帧，只要有不同，退出码就是 1。每次 3000–15 000 帧的运行中差异为 0：NTSC 和 PAL、两种颜色模型、`-bridge 60`、其他河流；Rust 程序也一样。比较的是整幅画面，包括仪表板、滚动字幕和开机画面。

## 尚未完成
- 开机本身（A000–A17C：演示模式之前的前 38 帧）画成空屏幕；`Game::powerOn` 还不精确。
- 颜色遵循模拟器对 GTIA 输出的模型（默认 Altirra，按 V 为 atari800；两者都在默认设置下与模拟器自己的调色板代码逐字节核对过，atari800 从其视频电平 16–235 拉伸到 0–255），而不是在真电视上测得的调色板；看起来有多亮，既取决于机器，也同样取决于电视的设置。
