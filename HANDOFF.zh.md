# River Raid (Atari 8-bit) → C++ 移植：项目状态

[English](HANDOFF.md) | [Русский](HANDOFF.ru.md) | [Українська](HANDOFF.uk.md) | [Deutsch](HANDOFF.de.md) | [Polski](HANDOFF.pl.md) | [Italiano](HANDOFF.it.md) | [Español](HANDOFF.es.md) | 中文 | [日本語](HANDOFF.ja.md)

这个文件用于在任何电脑上或在新的对话中接着工作。开始新会话时先说“阅读 HANDOFF.zh.md 和 docs/NOTES.zh.md”。

## 目标
把 River Raid（Activision，Atari 800，1983，作者 Carol Shaw）移植到 C++，运行于 Windows、Linux 和 macOS：
- 游戏逻辑与原版完全相同，不懂 6502 的普通程序员也能读懂；
- 声音完全相同：同样的声音驱动加一个 POKEY 核心；
- 跨平台层：SDL3（SDL2 作为选项；Xbox 上的 UWP 使用保留了它的 SDL3 分支，见 [port/uwp/README.zh.md](port/uwp/README.zh.md)；Nintendo Switch 的 homebrew 使用 devkitPro 的 SDL2，见 [port/switch/README.zh.md](port/switch/README.zh.md)）；
- 不分发任何原版资源；移植版在运行时读取用户的 ROM（已决定：代码中没有 ROM 数据）。

## 状态
游戏已完成、可以玩：`port/game/river_raid.cpp`（演示模式、游戏 1–8、单人和双人、飞机、燃料、敌人、坦克、桥、分数、生命、最高分、暂停、声音）。已在 Windows、macOS（Apple M2）和 Linux 上构建并试玩。在机器人、双人、空闲和长时间运行中，逐帧与原版的 RAM 对照过；声音驱动写入 POKEY 的值相同。命令行和按键：[port/README.zh.md](port/README.zh.md) 的“游戏”。游戏如何运作，写给所有人：[docs/HOW_IT_WORKS.zh.md](docs/HOW_IT_WORKS.zh.md)。

## 需要什么
- 整个项目文件夹。
- 你自己的 ROM `River_Raid.rom`：8192 字节，无文件头，加载到 $A000–$BFFF。仓库中没有它；请放到 `rom/River_Raid.rom`。

## 结构
| 路径 | 内容 |
|---|---|
| `port/` | C++ 移植：游戏、河流查看器、比对工具；见 [port/README.zh.md](port/README.zh.md)（构建、选项、按键、内容、验证） |
| [docs/HOW_IT_WORKS.zh.md](docs/HOW_IT_WORKS.zh.md) | 游戏如何运作，写给所有人：河、敌人、桥、碰撞、为什么越来越难 |
| [docs/NOTES.zh.md](docs/NOTES.zh.md) | 带地址的发现 |
| [docs/DLI_REMOVAL.zh.md](docs/DLI_REMOVAL.zh.md) | 实验：去掉 DLI 模型的显示（分支 `dli_removal`、`dli_removed`） |
| [docs/OOP.zh.md](docs/OOP.zh.md) | 面向对象的重写（分支 `oop`）：规则、检查、步骤 |
| `disasm/river_raid_a8.asm` | 带文件头的完整反汇编（入口点、帧、变量） |
| `tools/dis6502.py` | 反汇编器：`python dis6502.py <rom> <out.asm> B500 B2A5 B485` |
| `tools/check_lfsr.py`、`tools/verify_trace.py` | 用参考记录检验文档中的规则 |
| `tools/level_map.py` | 整条河的图片，一段一段 |
| `tools/doc_figures.py` | [docs/HOW_IT_WORKS.zh.md](docs/HOW_IT_WORKS.zh.md) 中的图（`docs/img/`），来自 `port/tools/river_dump` |
| `oracle/` | 基于 libatari800 的参考运行：`rr_oracle.c`、`build.sh`、`README.md`、输入脚本、自动驾驶 `-bot`、无敌飞机 `-ghost` |
| `docs/oracle_demo.png` | 一次参考运行的帧 |

## 已确立的事实（全部经过验证）
1. **处理程序。**主循环 A000–AF5A，执行一遍 = 一帧（按 VCOUNT $50/$78 同步）。VBI $B2A5 = POKEY 声音驱动和计数器。DLI $B500 = 逐行的精灵复用和碰撞读取。IRQ $B485 = 空桩。
2. **河流生成器。**软件实现的 24 位 LFSR（`sub_B183`，$AA/$AB/$AC），每行走一步；一切（河岸、岛、装饰、物体）都来自它和关卡。它既不依赖玩家，也不依赖 RANDOM。河在 1680 万座桥之内不会重复（LFSR 周期为 16 766 977 步，每座桥 993 步）。C++（`port/src/river_gen.cpp`）逐字节一致：119 758 行，以及从零开始的起点。
3. **起点。**游戏 1–8 从同一条河的第 1/5/20/50 座桥开始：表 $B494–$B4A8 保存那里的 LFSR、河岸、关卡和桥计数；从游戏 1 起点运行生成器，恰好到达这些值。移植版通过运行生成器来填同一张表，用于 `-seed N`（另一条河）和 `-bridge N`（从任意桥开始）。
4. **难度。**关卡（= 你正飞向的桥，到 80 为止，之后 79/80 交替）移动与随机数比较的阈值：块中间的敌人、加油站减少到第 46 关（PAL 上为 47）、热气球从 3 关起、喷气战机从 5 关起、岸上坦克从 7 关起、导弹直升机从 13 关起、弯道更大。表格见 [docs/HOW_IT_WORKS.zh.md](docs/HOW_IT_WORKS.zh.md)。
5. **RANDOM（$D20A）。**游戏逻辑只在 A205 读取它：每 16 帧随机唤醒一个槽位（0–10）（`$42,X` 的位 $40）。B362/B3D0：声音用的噪声。其值取决于读取时的 CPU 周期；移植版模拟了这个计数器（`src/pokey_random.h`），像真机开机一样从时钟启动；`-random N` 可重复一次运行。
6. **碰撞**来自 GTIA 的碰撞寄存器，DLI 在每个物体的带之后读取；在读取那一行上的接触是否算数取决于周期。移植版按周期计数运行 DLI（`src/display.cpp`，即 atari800 的非周期精确时序）。在 `dli_removed` 和 `oop` 分支上没有 DLI：碰撞就是简单的几何（见下文）。
7. **PAL/NTSC。**两者共用一个卡带：PAL 位（$D014 → $BF）选择显示列表的变体（$B77A）和加油站界限（$CB = $2E/$2F）。每帧的游戏逻辑相同，所以在 PAL 上整个游戏以每秒 50 帧运行，大约慢 17%；不同的只有取决于每帧 CPU 时间的部分：开机在第 25 帧而不是第 38 帧进入演示模式，sub $B0F1 用 8 帧而不是 13 帧清空内存，游戏结束时 VBI 先于 sub $B21A。移植版的 `-pal` 都做到了（与 `rr_oracle -pal` 核对过，见 [port/README.zh.md](port/README.zh.md)）。英国的磁带版（`.cas`，2 个文件：加载器在 $0A00，游戏在 $1000–$31FF）是同样的代码搬到了 RAM 中，有不同的防拷贝措施，滚动字幕中是“1982, 1983, 1984”。
8. **字体**从操作系统 ROM 复制（$E000/$E100/$E300）；移植版内置 AltirraOS 的字体，`-os` 加载 Atari 的字体。
9. **参考运行。**atari800 从时钟启动 POKEY；`rr_oracle -seed`（默认 0）使运行逐字节相同。atari800 的构建在 `-Werror` 下因 ULONG 重定义而失败；`build.sh` 用 `CFLAGS="-g -O2 -DNETSIO"` 构建。测试过的 atari800 提交：98cc2dc。
10. **确定性。**河只取决于桥（桥与桥之间 LFSR 走 993 步；1680 万座桥后才重复），物体只取决于最近约 200 帧。因此只跑河、再跑几百个完整帧，就能到达任意时刻；查看器就是这样跳转的。详见 [docs/NOTES.zh.md](docs/NOTES.zh.md) 的“确定性与跳转”。游戏中的存档也用了同样的方法：屏幕内存由生成器状态重新生成（在 `oop` 分支上是河道和物体的状态），所以一个存档约 0.2–0.6 KB。

## 环境限制
- `oracle/build.sh` 可在 Linux、macOS、WSL 和 MSYS2 上构建（被拦截的模拟器函数在编译时重命名，不用 GNU 的 `--wrap`）；C++ 移植用普通的 CMake 构建（MSVC、Xcode、gcc）。
- ROM 不在仓库中（`.gitignore`）；把你的转储放到 `rom/River_Raid.rom`。
- 代码用制表符缩进，续行也一样（`.editorconfig`）。文档：`X.md` 为英文，`X.ru.md` 为俄文，另有 `X.uk.md`、`X.de.md`、`X.pl.md`、`X.it.md`、`X.es.md`、`X.zh.md`、`X.ja.md`；`tools/doc_languages.py` 在每个标题下写入语言行，图片的文字在 `tools/doc_figures_i18n.py` 中。修改一个文档时要改所有语言。

## UWP 与 Xbox
- 用保留了 UWP 的 SDL3 分支构建：[djdron/SDL3-uwp](https://github.com/djdron/SDL3-uwp) 的 `river-raid` 分支（基于 XboxEmulationHub/SDL3-uwp 的 `uwp-3.4.20` 分支）；`port/CMakeLists.txt` 在 `CMAKE_SYSTEM_NAME=WindowsStore` 时使用它。这些补丁只供本项目使用：SDL 不接受用生成式 AI 写的贡献，所以不向上游提交。改了什么：[docs/NOTES.zh.md](docs/NOTES.zh.md)，“UWP 与 SDL3 分支”。分支有改动后，删除构建目录中的 `_deps/sdl3-*` 并重新运行 CMake。
- CI：`.github/workflows/uwp.yml` 在每次改动 `port/` 的推送时于 windows-latest 上构建 UWP 应用（不含 ROM）；它只说明能编译和打包。只改分支不会触发它。
- 已用 Visual Studio 2026 在 Windows 11（175% 缩放）和 Dev Mode 下的 Xbox Series S 上试过，SDL2 与 SDL3 都试过。
- 在 Xbox 上：必须有人登录（否则 Visual Studio 报 0x8004090a）；在 Dev Home 中把 App type 设为 Game。应用启动时按住的键永远传不到应用，所以 PAL 在游戏中选择（Back + Start）。Dev Home 的 Launch with parameters（Use custom protocol）会丢掉第一个空格之后的所有内容，所以空格要写成 `%20`：`riverraid:-pal%20-bridge%20100`。在 PC 上，链接（Win+R）和 Visual Studio 的 Command Line Arguments 可以直接带空格。

## 分支 `dli_removed`
这个分支（从 `dli_removal` 分出）没有 DLI：`Game::displayGeometry` 把每个物体放在其槽位的 y 上，把碰撞当作简单的几何来计算——只要精灵和物体的行有任何接触就算；河岸和边缘用一行的第一个和最后一个点与该行的色段比较。这里它是默认模式（`RR_DISPLAY=geometry`）；`RR_DISPLAY=simple` 是带读取的 DLI 循环，与原版一样，`beam` 是周期模型，`check` 两者都跑。游戏在 0.01–0.25% 的帧上与原版不同（原版晚一帧才看到或根本看不到的接触；与爆炸不做碰撞，原版中爆炸可能让飞机穿过敌人；边缘只在游戏读取的地方计算），所以与原版比较的 `game_check` 要用 `RR_DISPLAY=simple` 运行；`RR_DISPLAY=simple RR_GEOMCHECK=1` 统计几何与读取不一致的帧（`=2` 逐帧打印）。ZX Spectrum Next 和 TS-Conf 的移植版（[river_raid_zx](https://github.com/djdron/river_raid_zx)）建立在这种显示之上，并逐帧与它比较。各步骤及其检验：[docs/DLI_REMOVAL.zh.md](docs/DLI_REMOVAL.zh.md)。

## 分支 `oop`（已合并到 `main`）
本分支（自 `dli_removed`）是同一个游戏，用各自保存状态的对象写成：飞机、它的子弹、河道生成器（`RiverGen`，只管河道）、河上的物体（`Objects`，每种行为一个类）、坦克、它的炮弹和导弹、玩家、面板、声音、屏幕上的河；`World` 让河道和物体一起推进，`Game` 持有一切并运行每一帧。字节和 BCD 与原版的存放方式相同，没有浮点数；没有 player-missile 内存，也没有任何 DLI 模型（`RR_DISPLAY` 已去掉：显示就是 `dli_removed` 的几何）。与河的碰撞看每一行的岸（河岸和水在哪里），由生成器根据它的岸边片段记下。一行只是它的岸以及其上是哪个装饰的哪一行：装饰是独立的对象（`River::decorations`），也没有屏幕内存；`lineBytes()` 按原版屏幕内存中的样子画出一行，与原版的 RAM 只比较最上一行。它的运行与 `dli_removed` 相同，只有少数碰撞只在游戏读取的地方计算（在敌人下方的爆炸不再让飞机穿过那个敌人：[docs/DLI_REMOVAL.zh.md](docs/DLI_REMOVAL.zh.md)，“只在游戏读取的地方计算”）：`port/tools/trace/compare.sh` 把 17 段录制与参考提交逐帧比较（`-quick`：5 段）。每个类列出自己在原版 RAM 中的字节（`mapRam`），因此 `game_check` 和 ZX 移植的检查仍然可用。显示的检测与 ZX 移植相同：空的精灵或物体碰不到任何东西，一行按它两端的色钟与河流行的空隙比较（`rowTouches`），不按 playfield 裁剪任何东西（幽灵模式的飞机保持在它上方）。步骤：[docs/OOP.zh.md](docs/OOP.zh.md)。一帧的显示分两步：`collide()` 放置物体并算出碰撞，`drawRiver()` 按它留下的行（`objRows()`）绘制。 同一移植版的 Rust 版，用于学习：`rust/`（`rr-core`、`rr-trace`、基于 SDL3 的 `river-raid`），用 `rust/check.sh` 与 C++ 版对照（17 局全部相同；[rust/README.zh.md](rust/README.zh.md)）。

自 2026 年 12 月起，`main` 就是这个分支；运行原版显示列表中断的精确移植版（之前的 `main`）是标签 `dli_exact`。

## 方法
规则先从反汇编中读出，再用参考记录检验（`tools/verify_trace.py`，然后是 C++ 比对工具）。记录本身只用来找该看哪里。不应改变行为的修改（重命名、重构）用 `port/tools/equivalence` 与旧提交对比：要求 0 差异，并通过 [port/README.zh.md](port/README.zh.md)“验证”中的所有检查。面向对象的重写（分支 `oop`）则用 `port/tools/trace/compare.sh` 检查：游戏的 17 段录制与参考提交逐帧对比。

## 决定
- 移植用 C++ 编写，而不是包装一个模拟器。
- 验证逐帧比较移植版的 RAM 与参考的 `ram.bin`；所用的 RANDOM 值来自参考的 `random.log`。
- 代码中没有 ROM 数据：卡带的表通过具名访问函数读取（`port/src/rom.h`）。
- 默认颜色：PAL，Altirra 的模型；NTSC 和 atari800 的模型用按键切换。
- 窗口显示游戏画面（376×200 (`-pal`: 376×213)，含完整的滚动字幕），而不是带黑边的整帧（`-border`、O）；先清晰地整数倍放大，再平滑缩放（`-filter`、L）。
- 画面默认在 GPU 上用纹理拼出，就像 ZX Next 和 TS-Conf 移植版使用硬件精灵：河流的各行放在环形纹理中；岸边的装饰、物体、飞机、坦克和它的炮弹从启动时一次建好的图集中复制，就像那些移植版生成它们的精灵（`src/pics.asm`：每类物体可能出现的种类，朝两个方向；玩家的各帧为白色，用颜色调制上色；每种宽度一个装饰，其河岸点为透明）；下方是仪表板、油量指针、徽标和滚动字幕，它们的字符来自一张白色的形状图集，用颜色调制上色（`-render sprites`；`port/sdl/sprite_render.cpp`、`rust/river-raid/src/sprite_render.rs`）。SDL 3.4 支持调色板纹理时，环形纹理和图集保存颜色索引，因此改变颜色只改调色板；否则（Switch 上的 SDL2、3.4 之前的 SDL3）保存颜色，为闪烁的水另备一张环形纹理和一张装饰图集，清屏期间用颜色调制画成黑色，所以只有更换调色板时才重画（设置环境变量 `RR_NO_PALETTE` 可走这条路径，用于测试）。图集中没有的图像会报错。游戏中只上传新出现的一行河流；SDL 把这些复制合并成每帧大约 7 次绘制调用。此时屏幕缓冲区完全不画。`-render buffer`（G）照旧逐像素绘制。两种方式画面相同，已用 `-check_render` 验证。
- 游戏结束时的周期竞争（帧计数器在该帧 VBI 之前还是之后被重置，取决于主循环的周期，见 [port/README.zh.md](port/README.zh.md) 的“验证”）有意不重现。
- 在 60/120 Hz 的屏幕上，游戏锁定到屏幕（每秒 60.00 帧而不是 59.92；用 `-pal` 时在 50/100 Hz 的屏幕上为 50.00 而不是 49.86），声音相应重新采样。
- PAL/NTSC 也可以在游戏中切换（P；手柄 Back + Start）：机器作为另一种重新开机；在 Xbox 上电视切换到 50 Hz 再切回。

## 未决问题
- 开机本身（A000–A17C，前 38 帧）画成空屏幕；`Game::powerOn` 不精确。

## 下一步
暂无计划。
