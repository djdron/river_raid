# 面向对象的重写（分支 `oop`）

[English](OOP.md) | [Русский](OOP.ru.md) | [Українська](OOP.uk.md) | [Deutsch](OOP.de.md) | [Polski](OOP.pl.md) | [Italiano](OOP.it.md) | [Español](OOP.es.md) | 中文 | [日本語](OOP.ja.md)

分支 `oop`，自 `dli_removed`。目标：把移植版的游戏写成有名字的对象（河道、飞机、它的子弹、坦克和它的炮弹、直升机的导弹、槽位中的船、直升机、喷气机、气球、燃料库、桥和爆炸、玩家和面板、声音），而不是按地址排布的原版 RAM；同时游戏的运行与 `dli_removed` 逐帧、逐位相同，只有少数碰撞只在游戏读取的地方计算（第 31 步）。ZX Spectrum 移植以 `main`（`oop` 已合并进来） 为准并与之对照；`oop` 是同一个游戏的重写，不是新游戏。

## 规则

- **同一个游戏。** 每一帧的状态、声音寄存器和画面都与 `REFERENCE` 中的提交相同（第 31 步之前与 `dli_removed` 相同）。不用 float：位置、速度、燃料和计时器仍是会回绕的字节，带着各自的小数字节；分数、桥数和最高分仍是 BCD。各种特殊行为也保留：一帧中各件事的顺序、槽位及其顺序、一个物体变成另一个、RANDOM 读取的次数和时机、重置的那些帧、两位玩家的交换。
- **每一步之后都检查**，用 `tools/trace/compare.sh`（见下）：所有录制都相同，否则这一步不算完成。
- **一次只做一件事**，每件一个提交：新的类型或类先原样包住状态，然后代码搬进去，最后去掉旧状态。
- **原版的 RAM 仍可访问**：`saveToRam` / `loadFromRam` / `diffWithRam`（`ram_map.h`、`game_ram.cpp`）保持原版的布局，供 `game_check` 和 ZX 移植的检查（`nxcheck`、`tscheck`、`pncheck`）使用，无论类内部怎样保存。

## 检查

`port/tools/game_trace` 每帧写一行游戏做了什么，按名称：飞机、子弹、坦克、炮弹、导弹、每个槽位、分数、生命、另一位玩家、最高分、河道生成器、声音寄存器、碰撞结果和画面的哈希（河和面板）。它用 `display_bench` 的自动驾驶来玩；不加 `-ghost` 时飞机会坠毁、会耗尽燃料，所以录制中有生命、重生和游戏结束。

`port/tools/trace/runs.txt` 列出 17 段录制，共 700 000 帧：演示模式、NTSC 和 PAL 上的游戏 1–8、双人、`-wild`（随机转向，也飞到河岸上空）、从第 60 和第 100 座桥开始的长 `-ghost` 录制。`golden.txt` 保存每段录制各行的哈希，即 `REFERENCE` 中的提交的运行结果（`3369475`，第 31 步；在此之前是 `dli_removed` 的，`73f661d`）。

```
port/tools/trace/compare.sh <rom> [build dir] [runs...]
```

运行它们（约 2 分钟）并比较。出现差异时，它在临时 worktree 中构建 `REFERENCE` 提交，在那里也运行这段录制，并打印第一个不同的帧的两行。`tools/fixed_check` 对每个输入，把数值类型（见下）与它们取代的代码对照检验。

## 已完成

1. `game_trace`、录制、参考。
2. 去掉了 `PokeyRandom` 约 1 MB 的表：计数器跳过 n 个周期是 GF(2) 上的线性变换，所以由 17 个映射组合而成（2^k 步，1.2 KB），游戏用到的长度保存为每次读 4 位的映射，与 ZX Spectrum 移植的做法相同（每次读取查 5 次表）。已在 600 万次读取上与旧类对照。
3. 显示只用几何：DLI 的模型（`displayBeam`、`displaySimple`、`RR_DISPLAY` 各模式、`RR_GEOMCHECK`、`Beam` 类、实验用的开关）已从本分支去掉；它们保留在 `dli_removal` 上。`display.cpp`：276 行，原来 1331 行。
4. `src/fixed.h`：`Fixed8`（一个字节和它的小数字节，带进位的加 / 减）、`Bcd<N>`（BCD 计数器：向上带进位的加法，原版的比较方式）、`addBcd`。
5. 子弹（`bullet.h`）和飞机（`plane.h`：转向、速度、燃料）成为独立类型。
6. 没有 player-missile 内存：精灵的各行由它们的状态得出（`Game::spriteRow`：每个形状取自 ROM 并位于自己的行，导弹一行，子弹 8 行），从每帧开头显示，直到重置把它们清掉。原版共用这块内存（子弹的行会清掉导弹的行），但下一帧的复制会在任何读取之前把它恢复，所以游戏相同。`saveToRam` 仍按原版的样子写出这块内存。
7. 坦克、它的炮弹和直升机的导弹（`tank.h`、`tank.cpp`）：各一个结构，由河道保存（它们随河道滚动；从第 13 步起由 `Objects` 保存），带有各自的移动（`Tank::drive`、`Shell::move`、`Missile::move`）。
8. 槽位中的物体（`objects.h`、`objects.cpp`）：每种行为一个类（`Explosion`、`Jet`、`Helicopter`、`Balloon`、`Ship`、`Bridge`、`FuelDepot`）。槽位保存原版的字节；它的种类同时也是动画帧，被击中时会改变，所以 `objectKind(kind)` 每帧给出知道这个种类该做什么的那个类的对象：它的动画、它的移动（喷气机横穿屏幕；直升机、气球和船被唤醒后来回移动，到边缘掉头）、显示是否检查它碰到边缘。
9. 玩家（`players.h`）：`PlayerData`（另一位玩家），桥数为 `Bcd<2>`、分数为 `Bcd<3>`，当前玩家用同样的类型，`HighScores`（表和它的校验字节）；面板（`panel.h`）：它的 60 个字符，带 `print`（BCD 数字）、`showLives`、`markPlayers`、`showGameNumber`。
10. 声音（`sound.h`、`sound.cpp`）：`Sounds` 保存游戏请求的声音（开始提示音、事件声音及其时长、爆炸、射击、奖励、导弹、坠毁后下降的音高），它的 `drive()` 就是驱动（B2A5–B3D8），飞机、暂停、演示模式和炮弹通过 `SoundContext` 传给它；`PokeyRegs` 也搬到了那里。
11. 屏幕上的河（`river.h`、`river.cpp`）：它的各行、去掉装饰的同样各行、它们的线段、最上一行在原版屏幕内存中的地址，以及用于小存档的生成器状态；`push()` 加入生成器的下一行，`rebuild()` 在加载状态时重新生成它们。（从第 29 步起：一行就是它的岸，装饰是独立的对象，没有屏幕内存。）
12. 没有 `GameState`：它的字段成了 `Game` 自己的成员（`eachState()` 为保存、加载和重置列出它们）。
13. 河道与物体分开（`world.h`、`world.cpp`）：`RiverGen` 只生成河道（`RiverState`：河岸、岛、区段、LFSR）；槽位、坦克、它的炮弹和导弹属于 `Objects`，它在每行之后放置新物体（`afterLine`，$ABE1–$AE93），并告诉生成器正在出现的物体在哪里（`BankObstacle`），让河岸避开它。`World` 持有两者并逐行推进；它的 `State` 就是存档和河道各行状态所保存的内容。
14. 从类导出 RAM（`ram_map.h`、`ram_map.cpp`）：每个类在自己的 `mapRam(RamMap &)` 中列出自己的字节及其地址（飞机、子弹、声音、碰撞、玩家、最高分、面板、滚动字幕、河道、槽位、坦克、它的炮弹和导弹、屏幕最上一行）；`World` 和 `Game` 把这些列表合在一起，`RamMap` 负责加载、写入和比较。算出来而不是保存的部分（player-missile 内存、按显示列表得到的屏幕各行）留在 `game_ram.cpp` 和 `River` 中。从第 29 步起不再导出屏幕的最上一行：`topLineMatchesRam` 把它画出来与原版的比较。
15. 文档：各 README 的文件表及其关于代码、生成器和验证的部分，HANDOFF（分支）、NOTES（存档）、HOW_IT_WORKS（碰撞），所有语言；源代码中仍提到 DLI 或说河道保存物体的注释。
16. 收尾：全部 17 段录制相同（700 000 帧），在启用 AddressSanitizer、UndefinedBehaviorSanitizer 和标准库断言的构建上也一样，没有任何报告；本文档的所有语言版本。
17. 按主题把 `game.cpp` 拆成多个文件，类本身不动：`game.cpp`（按原版顺序的一帧）、`game_plane.cpp`（飞机、爆炸、得分）、`game_players.cpp`（游戏与玩家、面板）、`game_reset.cpp`（开机、演示模式、新游戏、重置、下一架飞机）、`game_state.cpp`（存档）；它们共用的内容在 `game_internal.h`。
18. 一局游戏（`match.h`、`match.cpp`）：`Match` 保存游戏编号、轮到谁、两位玩家的桥数、分数和生命、`respawned` 和最高分，带有 `setUp`（sub $AF80）、`selectNext`、`swapPlayers`（接收河道状态：关卡和重生点也随之交换）、`updateHighScore`、`addPoints`（A547：加分、奖励飞机、超过 999 999 时结束）以及面板上的数字（演示模式下不显示，由 `Game` 告诉它）。它的字节顺序与原来的字段相同，所以存档不变。顺带发现：`World::State` 有两个填充字节，存档时写入的是内存里碰巧有的内容；现在它们是明确的零字节，同一状态总是存成同样的字节。
19. `Game` 的字段改为私有（`name_`）。对外提供常量 getter（`world()`、`plane()`、`match()`、`pokey()`……）、`output()`（一帧要显示和播放的内容：面板、燃料、滚动字幕、标志、关屏、声音寄存器），以及几个有名字的操作来代替直接写字段：`setRiver`、`keepLineStates`、`skipState` / `setSkipState`（河道查看器的锚点）、`playSound` 和 `stayAwake`（查看器）、`ghost`（工具的幽灵模式）、`setPokey`（`sound_check`）。`sound_check` 通过 `mapRam` 加载驱动读取的字节，与以前完全相同。
20. 主机（`console.h`、`console.cpp`）：`Console` 保存帧计数、演示模式的标志和计时器、空闲时间、暂停、SELECT 的延迟、`powerOnDone` 和 `screenOn`，带有 `keys`（A19E-A1F5：有无操作、暂停、关屏）、`attractTimerTick`（A2F5）、`countFrame`（VBI 的计数，`skipFrame` 也用）和 `selectRepeat`（A699）。在一帧的顺序把它们和其他事情交织在一起的地方（新游戏、选择游戏、游戏结束、PAL 上游戏结束前的 VBI），仍由 `Game` 自己设置字段。字节相同、顺序相同，所以存档不变；暂停、SELECT、OPTION、START 和关屏已在 390 000 帧带这些按键的运行中与前一个提交对照。
21. 主循环按原版顺序分成有名字的步骤，不移动任何东西：`mainLoop` 依次是 `console_.keys`（A19E-A1F5）、`wakeObject`（A1FF）、`driveTank`（A21B）、`moveObjects`（A26C）、`attractTimerRunsOut`（A2F5）、`readStick`（A312）、`updatePlane`（A33F）；重生后从这里继续的 `mainLoopEnd` 依次是 `moveMissile`（A5B7）、`moveShell`（A607）、`consoleKeys`（A673）、`scroll`（A6DE）。开始重置的步骤返回 true，循环在那里停下，与以前相同。最后全部 17 段录制相同，在启用 sanitizer 的构建上也一样。
22. 小清理。`game.h` 中只有河道查看器和工具才用的内容（`frame()` 的各部分、`skipFrame` 和 `SkipState`、`attractSound`、`playSound`、`stayAwake`、`ghost`、RAM 映像、`setPokey`）集中到游戏自身接口之后的一个块里；`resetState` 和 `eachState` 改为私有。查看器演示模式的声音设置合成一个 `AttractSound`（sound.h）。`game_internal.h` 改用 `namespace rr::game_detail` 和 `inline constexpr`，不再在头文件里用匿名命名空间。面板上的对局数字是 `Scoreboard`（match.h），对局、面板和演示模式只传一次；`showOtherScore` 改名为 `player2Score`，并说明它为什么打印轮到的那位玩家的分数（$63-$65）——sub $B068 就是这样做的。
23. 速度：屏幕上物体的各行（`DrawnObject`）改为固定大小的数组（最多 $80 行），放在一个保留容量的 vector 中，不再每帧为每个物体重新创建两个字节 vector。现在一帧不做任何内存分配：指令减少 44%，`display_bench`（1 000 000 帧）比 `dli_removed` 快 8–17%，此前则慢 25%。
24. 河道各行改用环形缓冲（`Recent`，river.h）：各行、去掉装饰的同样各行、它们的线段以及每行之前的状态（各 256 个）加入新行时不再移动其他行，而原来的 vector 每加一行都要整体移动。每行的复制没有了：20 000 帧只需 0.54 G 条指令（第 23 步之前是 1.17 G），`display_bench`（1 000 000 帧）比 `dli_removed` 快 25–40%。
25. RANDOM 从帧开头算起：`PokeyRandom` 保存计数器在帧开头的状态；`nextFrame()` 让它跳过整整一帧，读取则从那里跳到它在帧中的位置。这些总是同样的三四种长度，所以它们的映射（第 2 步）只建一次；以前读取是从上一次读取开始跳，游戏会遇到约 20 种长度，4 个映射的缓存在 11% 的读取上未命中，每次未命中约需 100 000 条指令。现在每帧约 9 ns（1 MB 的表：4 ns），在 340 万次读取上与表的值相同，`display_bench`（1 000 000 帧）用时 2.2–2.5 s，`dli_removed` 为 5.1–5.4 s。河道查看器跳过 100 座桥（102 000 帧）多用 0.6 ms，总共约 30 ms。
26. POKEY 的声音按脉冲推进（`pokey_sound.cpp`）：两个脉冲之间，64 kHz 的节拍只让各通道的计数递减，电平不变，所以 `run` 直接跳到下一个脉冲，`count` 一次加上一段同一电平的周期，而不是逐周期累加（ZX Spectrum Next 移植也是这样按脉冲跳）。在 2.07 亿个样本上与以前完全相同（游戏的寄存器以及在不常见采样率下的随机写入，NTSC 和 PAL）；每帧约 30 µs，以前是 85–95 µs，曾是一帧工作中最大的部分。
27. 碰撞的水平包围盒：每个精灵和每个物体覆盖其所有行的包围盒（`XBox`，从最左到最右的亮点的时钟）每帧只建一次，包围盒不相交的两者不再逐行检查（垂直包围盒原来就有）。一行的第一个和最后一个点改为查字节最高和最低置位的表，而不是循环；河道一行的线段在整个字节都是该线段颜色的地方每次处理 4 个像素，一行与线段比较时越过其右端就停止。全部 17 段录制相同；`display_bench`（1 000 000 帧）用时 1.84–1.88 s，以前为 2.5–2.7 s。水平包围盒由各行的位按 OR 合并后求得（所有行位置和宽度相同），每行一次 OR，而不是每行求一次端点：第一版的开销比节省还多（0.394 G 条指令，完全不用包围盒是 0.380 G），现在是 0.356 G；1.64–1.69 s。
28. 河岸直接来自生成器：一行就是它的河岸和水在哪里（`Shores`：最多 3 段河岸、2 段水），由 `drawLine` 根据它的岸边片段记下（左侧片段：河岸到它的 x，水从 x + 4 起；右侧片段相反；闪烁的行和小岛没有河岸）。不再把每行去掉装饰重画一遍、再逐像素切成单色色段（`bankLines`、`Runs`、`makeRuns` 已删除）。`spanTouches`：行的跨度与一段河岸重叠时碰到河岸；既不在一段水内、也不在一段河岸内时碰到岸边。ZX 移植也这样做（river_raid_zx：每行 4 个数字，有岛时 8 个；在 27 000 行上与色段相同）。全部 17 段录制相同；`display_bench` 速度差不多（1.5–1.7 秒）。
29. 没有屏幕内存，装饰作为对象（`river_gen.h`、`river.h`）：`drawLine` 不再写原版的 48 个字节；一行就是它的岸以及其上是哪个装饰的哪一行（`Line`：`Shores`、`Decoration`、`row`），河把每个装饰作为独立的对象保存（`River::decorations`：它的字节、宽度、行数、位图以及它第一行所在的行，由该行在位图中的位置推出，所以从存档重新生成的、或从原版 RAM 载入的河，都已带有开了头的装饰）。`lineBytes()` 按原版屏幕内存中的样子画出一行：装饰的那一行盖在岸上；显示和工具都由它来画。`River::top` 和 `screenTop` 去掉了，`Game::afterLine` 是 `std::function<void()>`。从原版的 RAM 只载入状态（`loadFromRam`：各行由生成器得出）；`diffWithRam` 只把画出来的最上一行与原版 $3F04 处的比较（`topLineMatchesRam`）：它不同，就是状态不同。`Game::drawn()`（每个物体画出的各行）公开给 ZX 移植的检查用。300 000 行上字节相同，全部 17 次运行相同，`game_check` 不变。ZX 移植也是这样做的（river_raid_zx：没有屏幕内存，一行按它的数字画出，装饰是精灵）。
30. 像 ZX 移植那样做显示（`display.cpp`）：处于空形状（`Rom::emptyShape`，$B900：没有炮弹、坦克或飞机）的精灵没有行，空物体（类型 0 和 1）没有碰撞，所以两者都碰不到任何东西。一行与它所在的河流行的比较是 `rowTouches`，即 ZX 移植的 `dh_pf` 和 `ln_edge` 的检测：它第一个和最后一个点的色钟（8 位，不按 playfield 裁剪）与该行的空隙比较（`gapsOf`：水的两个和河岸的两个，+ 32）：不在任何水的空隙内且在河岸的空隙上方为边缘，不在任何河岸的空隙内为河岸，不在任何水的空隙内为二者之一（`Touch::under`）。两个精灵的行在任何地方都可以相遇：不再按 playfield（色钟 32–223）裁剪任何东西。只有幽灵模式的飞机可能离开它；现在 `Game::ghost` 把它保持在其上方（X 33–215）。全部 17 段录制和 `game_check` 都不变，只有 `ghost_wild_b60` 例外（那里飞机曾飞出 playfield）；`REFERENCE` 现在只是那一个提交。
31. 只在游戏读取的地方计算（`display.cpp`；[DLI_REMOVAL.zh.md](DLI_REMOVAL.zh.md)，“只在游戏读取的地方计算”）：坦克碰河岸边缘只对河岸道路上的坦克计算（a8f8564）；物体的碰撞绝不盖在等级更高的物体上（a72ba0e）；与爆炸没有碰撞（a2e028b）；物体的边缘只在 `moveObjects` 读取它的帧计算（3369475）。录制只在这些字节上不同，游戏中只有一种情况不同：屏幕上比飞机在同一帧碰到的敌人更靠下的爆炸，不再让飞机穿过那个敌人。`REFERENCE` 现在是 3369475，`golden.txt` 是它的录制。
32. 显示分为两步（`display.cpp`）：`collide()`（原 `display()`）只把物体放到各自槽位的 y 上并算出碰撞；`drawRiver()` 按它留下的 `objRows()`（原 `drawn()`：每个物体的行，`ObjectRows`，原 `DrawnObject`）画河流区域。每个物体的行按它自己槽位的类型着色（`ObjectRows::top`），颜色在绘制时取；每条扫描线的河岸颜色（`scan_`，从未被读取）已去掉。ZX 移植也这样做（river_raid_zx：`collide` 在一幅画面的两帧中都做，`display` 只在第一帧）。画面逐帧相同（第 1、7 局 `-wild`，PAL 从第 50 座桥起：180 000 帧）。
33. 游戏有意的字节回绕都显式写出（`fixed.h` 中的 `lo()`，一处代替四份拷贝：`game_internal.h`、`objects.cpp`、`river_gen.cpp` 和 `sound.cpp` 的 `lo8`）：用 clang 的 `-fsanitize=implicit-integer-truncation,implicit-integer-sign-change` 构建，在全部 17 段录制上找到 9 处未写明的回绕，全部是有意的：滚动时物体的 y 越过 $FF、`frameCount`、`selectDelay` 0 -> $FF、走廊标志（桥前那一段 0 -> $FF，第 7 位把河岸拉近）、炮弹计时器 $FF -> 0（开火）。现在每处都是 `x = lo(x ± 1)`，构建不再报告任何问题：今后这样的构建只会显示无意的回绕。对求和、求差或丢掉高位的移位所做的显式 `uint8_t()` 也改成了 `lo()`（30 处：坦克、炮弹和导弹的位置，精灵的时钟，物体的行，`Fixed8`，声音里的移位）；只换类型的地方仍用 `uint8_t()`。全部 17 段录制相同。
34. 把 C++ 移植版搬到 Rust，用于学习（[rust/README.zh.md](../rust/README.zh.md)）：`rust/` 是一个 Cargo workspace，包含 `rr-core`（游戏本身：每个 C++ 文件对应一个同名模块）、`rr-trace`（`game_trace`，每帧写出相同的一行）和 `river-raid`（基于 SDL3 的桌面版游戏）。C++ 移植版仍是主版本；`rust/check.sh` 用 Rust 版 `game_trace` 运行 17 局并与 `golden.txt` 比较：17 局逐帧都与 C++ 版相同。颜色（`palette.rs`）在全部 256 个代码、两种模型、NTSC 和 PAL 下都与 `palette.cpp` 相同。CI：`.github/workflows/rust.yml`（构建、clippy、不需要 ROM 的测试）。

## 接下来

没有计划。`Game` 是一帧的指挥；它持有的东西都有自己的类（`World`、`Match`、`Console`、`Plane`、`Sounds`……）。今后的修改照样检查：每一步之后运行 `compare.sh -quick`，最后运行全部 17 段。
