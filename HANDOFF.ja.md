# River Raid (Atari 8-bit) → C++ 移植：プロジェクトの状態

[English](HANDOFF.md) | [Русский](HANDOFF.ru.md) | [Українська](HANDOFF.uk.md) | [Deutsch](HANDOFF.de.md) | [Polski](HANDOFF.pl.md) | [Italiano](HANDOFF.it.md) | [Español](HANDOFF.es.md) | [中文](HANDOFF.zh.md) | 日本語

このファイルは、どのコンピューターでも、新しいチャットでも作業を引き継げるようにするためのものです。新しいセッションは「HANDOFF.ja.md と docs/NOTES.ja.md を読んで」から始めてください。

## 目標
River Raid（Activision、Atari 800、1983、作者 Carol Shaw）の C++ 移植。Windows、Linux、macOS 向け：
- ゲームロジックはオリジナルと同一で、6502 を知らない普通のプログラマーにも読めること。
- サウンドも同一：同じサウンドドライバーと POKEY のコア。
- クロスプラットフォームの層：SDL3（SDL2 はオプション。Xbox の UWP は UWP を残した SDL3 のフォークで、[port/uwp/README.ja.md](port/uwp/README.ja.md) を参照。Nintendo Switch の homebrew は devkitPro の SDL2 で、[port/switch/README.ja.md](port/switch/README.ja.md) を参照）。
- オリジナルのデータは配布しない。移植版は実行時にユーザーの ROM を読む（決定済み：コードに ROM のデータを入れない）。

## 状態
ゲームは完成していて遊べます：`port/game/river_raid.cpp`（デモモード、ゲーム 1–8、1 人と 2 人プレイ、飛行機、燃料、敵、戦車、橋、得点、残機、ハイスコア、一時停止、サウンド）。Windows、macOS（Apple M2）、Linux でビルドして遊べることを確認済みです。ボット、2 人プレイ、放置、長時間の実行で、オリジナルの RAM とフレームごとに照合しました。サウンドドライバーは POKEY に同じ値を書きます。コマンドラインとキー：[port/README.ja.md](port/README.ja.md) の「ゲーム」。ゲームのしくみ、誰でも読める解説：[docs/HOW_IT_WORKS.ja.md](docs/HOW_IT_WORKS.ja.md)。

## 必要なもの
- プロジェクトのフォルダ全体。
- 自分の ROM `River_Raid.rom`：8192 バイト、ヘッダーなし、$A000–$BFFF に読み込まれるもの。リポジトリには入っていないので、`rom/River_Raid.rom` に置いてください。

## 構成
| パス | 内容 |
|---|---|
| `port/` | C++ 移植：ゲーム、川のビューア、照合ツール。[port/README.ja.md](port/README.ja.md) を参照（ビルド、オプション、キー、内容、検証） |
| [docs/HOW_IT_WORKS.ja.md](docs/HOW_IT_WORKS.ja.md) | ゲームのしくみ、誰でも読める解説：川、敵、橋、衝突、なぜ難しくなるか |
| [docs/NOTES.ja.md](docs/NOTES.ja.md) | アドレス付きの調査結果 |
| [docs/DLI_REMOVAL.ja.md](docs/DLI_REMOVAL.ja.md) | 実験：DLI モデルなしの表示（ブランチ `dli_removal`、`dli_removed`） |
| [docs/OOP.ja.md](docs/OOP.ja.md) | オブジェクト指向への書き直し（ブランチ `oop`）：方針、確認、手順 |
| `disasm/river_raid_a8.asm` | ヘッダー付きの完全な逆アセンブル（エントリーポイント、フレーム、変数） |
| `tools/dis6502.py` | 逆アセンブラ：`python dis6502.py <rom> <out.asm> B500 B2A5 B485` |
| `tools/check_lfsr.py`、`tools/verify_trace.py` | 文書化した規則を基準の記録で確認する |
| `tools/level_map.py` | 川全体の画像、区間ごと |
| `tools/doc_figures.py` | [docs/HOW_IT_WORKS.ja.md](docs/HOW_IT_WORKS.ja.md) の図（`docs/img/`）、`port/tools/river_dump` から |
| `oracle/` | libatari800 による基準実行：`rr_oracle.c`、`build.sh`、`README.md`、入力スクリプト、自動操縦 `-bot`、無敵の飛行機 `-ghost` |
| `docs/oracle_demo.png` | 基準実行のフレーム |

## 確定した事実（すべて検証済み）
1. **ハンドラー。**メインループ A000–AF5A、1 周 = 1 フレーム（VCOUNT $50/$78 で同期）。VBI $B2A5 = POKEY のサウンドドライバーとカウンター。DLI $B500 = ラインごとのスプライト多重化と衝突の読み取り。IRQ $B485 = 何もしないスタブ。
2. **川の生成器。**ソフトウェアの 24 ビット LFSR（`sub_B183`、$AA/$AB/$AC）で、1 ラインに 1 歩進みます。すべて（岸、島、飾り、物体）はこれとレベルから決まります。プレイヤーにも RANDOM にも依存しません。川は 1680 万個の橋のあいだ繰り返しません（LFSR の周期は 16 766 977 歩、橋 1 つあたり 993 歩）。C++（`port/src/river_gen.cpp`）はバイト単位で一致：119 758 ラインと、ゼロからのスタート。
3. **スタート地点。**ゲーム 1–8 は同じ川の橋 1/5/20/50 から始まります。テーブル $B494–$B4A8 にはそこでの LFSR、岸、レベル、橋のカウンターが入っており、ゲーム 1 のスタートから生成器を走らせるとちょうどその値になります。移植版は `-seed N`（別の川）と `-bridge N`（任意の橋からスタート）のために、生成器を走らせて同じテーブルを埋めます。
4. **難しさ。**レベル（= 向かっている橋、80 まで、その後は 79/80 を交互に）が、乱数と比べるしきい値を動かします：ブロック途中の敵、レベル 46 まで（PAL では 47）補給所が減る、気球はレベル 3 から、ジェット機は 5 から、岸の戦車は 7 から、ミサイルヘリは 13 から、カーブが大きくなる。表は [docs/HOW_IT_WORKS.ja.md](docs/HOW_IT_WORKS.ja.md) にあります。
5. **RANDOM（$D20A）。**ゲームロジックが読むのは A205 だけです：16 フレームごとにランダムなスロット（0–10）が目覚めます（`$42,X` のビット $40）。B362/B3D0：サウンド用のノイズ。値は読み取ったときの CPU サイクルで決まります。移植版はこのカウンターをモデル化し（`src/pokey_random.h`）、実際の電源投入と同じく時計から始めます。`-random N` で実行を繰り返せます。
6. **衝突**は GTIA の衝突レジスタから来ます。DLI が各物体の帯の後にそれを読みます。読み取りのラインでの接触が数えられるかどうかはサイクルで決まります。移植版は DLI をサイクルを数えて実行します（`src/display.cpp`、atari800 のサイクル単位ではないタイミング）。`dli_removed` と `oop` のブランチには DLI がありません。衝突は単純な幾何です（下記）。
7. **PAL/NTSC。**両方に 1 つのカートリッジ：PAL ビット（$D014 → $BF）が、ディスプレイリストの種類（$B77A）と補給所の上限（$CB = $2E/$2F）を選びます。1 フレームあたりのゲームロジックは同じなので、PAL ではゲーム全体が 1 秒 50 フレームで、約 17% 遅く動きます。違うのはフレーム内の CPU 時間に左右される部分だけです：電源投入からデモモードまでが 38 ではなく 25 フレーム、sub $B0F1 のメモリ消去が 13 ではなく 8 フレーム、ゲームオーバーでは VBI が sub $B21A より先に来ます。移植版の `-pal` はこのすべてを再現します（`rr_oracle -pal` と照合済み、[port/README.ja.md](port/README.ja.md) を参照）。イギリスのカセット版（`.cas`、2 ファイル：ローダーは $0A00、ゲームは $1000–$31FF）は同じコードを RAM に移したもので、コピープロテクトが違い、流れる文字に「1982, 1983, 1984」と出ます。
8. **フォント**は OS ROM からコピーされます（$E000/$E100/$E300）。移植版は AltirraOS のフォントを内蔵し、`-os` で Atari のフォントを読み込みます。
9. **基準実行。**atari800 は POKEY を時計から始めます。`rr_oracle -seed`（標準 0）で実行がバイト単位で同一になります。atari800 のビルドは `-Werror` で ULONG の再定義のため失敗します。`build.sh` は `CFLAGS="-g -O2 -DNETSIO"` でビルドします。確認した atari800 のコミット：98cc2dc。
10. **決定性。**川は橋だけで決まり（橋から橋まで LFSR は 993 歩。1680 万個の橋の後に繰り返す）、物体は直前の約 200 フレームだけで決まります。そのため、川だけを進めてから完全なフレームを数百進めれば、どの瞬間にも行けます。ビューアーはこの方法でシークします。詳しくは [docs/NOTES.ja.md](docs/NOTES.ja.md) の「決定性とジャンプ」。ゲームのセーブも同じ方法です。画面メモリーは生成器の状態（`oop` ブランチでは川と物体の状態）から作り直すので、セーブは約 0.2〜0.6 KB です。

## 環境の制約
- `oracle/build.sh` は Linux、macOS、WSL、MSYS2 でビルドできます（横取りするエミュレータの関数はコンパイル時に名前を変えるので、GNU の `--wrap` は使いません）。C++ 移植は普通の CMake でビルドできます（MSVC、Xcode、gcc）。
- ROM はリポジトリに含まれていません（`.gitignore`）。自分のダンプを `rom/River_Raid.rom` に置いてください。
- コードのインデントはタブで、継続行も同じです（`.editorconfig`）。ドキュメント：`X.md` は英語、`X.ru.md` はロシア語、ほかに `X.uk.md`、`X.de.md`、`X.pl.md`、`X.it.md`、`X.es.md`、`X.zh.md`、`X.ja.md`。`tools/doc_languages.py` が各タイトルの下に言語の行を書き、図のラベルは `tools/doc_figures_i18n.py` にあります。ドキュメントを変更するときは全言語に反映します。

## UWP と Xbox
- UWP を残した SDL3 のフォークでビルドします：[djdron/SDL3-uwp](https://github.com/djdron/SDL3-uwp) の `river-raid` ブランチ（XboxEmulationHub/SDL3-uwp の `uwp-3.4.20` ブランチがもと）。`port/CMakeLists.txt` が `CMAKE_SYSTEM_NAME=WindowsStore` のときにこれを使います。パッチはこのプロジェクト専用です：SDL は生成 AI で書かれた貢献を受け付けないので、本家には提案しません。何を変えたか：[docs/NOTES.ja.md](docs/NOTES.ja.md)、「UWP と SDL3 のフォーク」。フォークを変えたら、ビルド フォルダーの `_deps/sdl3-*` を消して CMake をやり直します。
- CI：`.github/workflows/uwp.yml` が `port/` を変えるプッシュのたびに windows-latest で UWP アプリを（ROM なしで）ビルドします。わかるのはコンパイルとパッケージ化ができることだけです。フォークだけの変更では動きません。
- Visual Studio 2026 で Windows 11（拡大率 175%）と Dev Mode の Xbox Series S で、SDL2 と SDL3 の両方で試しました。
- Xbox では：誰かがサインインしている必要があります（そうでないと Visual Studio が 0x8004090a を報告）。Dev Home で App type を Game にします。アプリの起動中に押し続けたボタンはアプリに届かないので、PAL はゲームの中で選びます（Back + Start）。Dev Home の Launch with parameters（Use custom protocol）では最初の空白より後ろが捨てられるので、空白は `%20` と書きます：`riverraid:-pal%20-bridge%20100`。PC ではリンク（Win+R）と Visual Studio の Command Line Arguments は空白をそのまま受け付けます。

## ブランチ `dli_removed`
このブランチ（`dli_removal` から分岐）には DLI がありません。`Game::displayGeometry` は各物体をそのスロットの y に置き、衝突を単純な幾何として計算します。スプライトと物体の行が少しでも触れればそこで衝突です。岸と縁は、行の最初と最後の点をその行のランと比べます。ここではこれが既定です（`RR_DISPLAY=geometry`）。`RR_DISPLAY=simple` は読み取りのある DLI のループで元のゲームと同じ、`beam` はサイクルのモデル、`check` は両方です。ゲームはフレームの 0.01–0.25% で元のゲームと違います（元のゲームが 1 フレーム遅れて見る、または見ない接触；爆発との衝突はなし、オリジナルではそれが飛行機に敵を通り抜けさせえた；縁はゲームが読むところだけ）。そのため元のゲームとの `game_check` は `RR_DISPLAY=simple` で実行します。`RR_DISPLAY=simple RR_GEOMCHECK=1` は幾何と読み取りが違うフレームを数えます（`=2` で各フレームを表示）。ZX Spectrum Next と TS-Conf の移植（[river_raid_zx](https://github.com/djdron/river_raid_zx)）はこの表示の上に作られ、フレームごとにこれと比べて検証されます。各段階とその検証：[docs/DLI_REMOVAL.ja.md](docs/DLI_REMOVAL.ja.md)。

## ブランチ `oop`（`main` にマージ済み）
このブランチ（`dli_removed` から）は、同じゲームを、自分の状態を持つオブジェクトで書いたものです：飛行機、その弾、川の生成器（`RiverGen`、川だけ）、川の上の物体（`Objects`、振る舞いの種類ごとのクラス）、戦車、その砲弾とミサイル、プレイヤー、パネル、音、画面上の川。`World` が川とその物体をいっしょに進め、`Game` がすべてを持ってフレームを実行します。バイトと BCD はオリジナルの持ち方のままで、浮動小数点は使いません。プレイヤー/ミサイルのメモリーも DLI のモデルもありません（`RR_DISPLAY` はなくなり、表示は `dli_removed` の幾何です）。川との衝突は各ラインの岸（岸と水がどこにあるか）を見ます。生成器が縁の断片から記録します。ラインはその岸と、どの飾りのどの行が乗っているかだけ：飾りは独立したオブジェクト（`River::decorations`）で、画面メモリーはありません。`lineBytes()` がオリジナルの画面メモリーのとおりにラインを描き、オリジナルの RAM とは最上ラインだけを比べます。動きは `dli_removed` と同じですが、いくつかの衝突はゲームが読むところだけで計算します（敵より下の爆発はもう飛行機にその敵をすり抜けさせません：[docs/DLI_REMOVAL.ja.md](docs/DLI_REMOVAL.ja.md)、「ゲームが読むところだけで計算」）：`port/tools/trace/compare.sh` が 17 本の走行を基準コミットとフレームごとに比べます（`-quick`：5 本）。各クラスはオリジナルの RAM での自分のバイトを列挙する（`mapRam`）ので、`game_check` と ZX 移植版の確認もそのまま使えます。表示の判定は ZX 移植と同じ：空のスプライトや物体は何にも触れず、行は両端のクロックをラインの隙間と比べて川のラインと出会い（`rowTouches`）、playfield で切るものはない（ゴーストの飛行機はその上に留まる）。手順：[docs/OOP.ja.md](docs/OOP.ja.md)。1 フレームの表示は 2 段階：`collide()` がオブジェクトを置いて衝突を求め、`drawRiver()` がそれの残す行（`objRows()`）から描く。 同じ移植版の Rust 版（学習用）：`rust/`（`rr-core`、`rr-trace`、SDL3 による `river-raid`）。`rust/check.sh` で C++ 版と照合します（17 回の実行すべてが同じ。[rust/README.ja.md](rust/README.ja.md)）。

2026 年 12 月から `main` はこのブランチです。表示がオリジナルのディスプレイリスト割り込みを実行する正確な移植版（以前の `main`）はタグ `dli_exact` です。

## 方法
規則は逆アセンブルから読み取り、その後で基準の記録で確認します（`tools/verify_trace.py`、次に C++ の照合ツール）。記録だけでは、どこを見ればよいかを探すのにしか使いません。動作を変えないはずの変更（名前の変更、構成の見直し）は `port/tools/equivalence` で古いコミットと比べます：差分 0 が必要で、さらに [port/README.ja.md](port/README.ja.md) の「検証」のすべての確認を通ること。オブジェクト指向への書き直し（ブランチ `oop`）は代わりに `port/tools/trace/compare.sh` で確認します：ゲームの 17 本の走行を、基準コミットとフレームごとに比べます。

## 決定事項
- 移植は C++ で書き、エミュレータのラッパーにはしない。
- 検証は、移植版の RAM を基準の `ram.bin` とフレームごとに比べる。そのための RANDOM の値は基準の `random.log` から取る。
- コードに ROM のデータを入れない：カートリッジのテーブルは名前付きアクセス関数で読む（`port/src/rom.h`）。
- 標準の色：PAL、Altirra のモデル。NTSC と atari800 のモデルはキーで。
- ウィンドウはゲームの画面（364×200 (`-pal`: 364×213)、流れる文字全体を含む）を表示し、黒い枠を含むフレーム全体（`-border`、O）は表示しない。拡大はくっきりと整数倍、その後なめらかに（`-filter`、L）。
- 画面は既定で GPU 上でテクスチャから組み立てます。ZX Next と TS-Conf の移植版がハードウェアスプライトを使うのと同じです：川のラインはリング状のテクスチャ、岸の装飾・物体・飛行機・戦車とその砲弾は起動時に一度だけ作るアトラスからコピーします。あの移植版がスプライトを作るのと同じです（`src/pics.asm`：物体の各タイプが取りうる種類を左右両向きで、プレイヤーの各コマは白でカラーモジュレーションで着色、装飾は幅ごとに 1 枚で岸の点は透明）。その下にパネル・燃料の針・ロゴ・流れる文字があり、文字は形の白いアトラス 1 枚からカラーモジュレーションで着色します（`-render sprites`；`port/sdl/sprite_render.cpp`、`rust/river-raid/src/sprite_render.rs`）。SDL 3.4 にパレットテクスチャがあれば、リングとアトラスは色のインデックスを持つので、色の変更はパレットだけです。ない場合（Switch の SDL2、3.4 より前の SDL3）は色を持ち、点滅する水のために 2 つ目のリングと装飾のアトラスを用意し、画面の消去中はカラーモジュレーションで黒にするので、描き直すのは別のパレットのときだけです（環境変数 `RR_NO_PALETTE` を設定するとテスト用にこの方法になります）。アトラスにない画像はエラーです。プレイ中にアップロードするのは新しい川のライン 1 本だけで、SDL がコピーをまとめて 1 フレームあたり約 7 回の描画呼び出しにします。このとき画面バッファは一切描きません。`-render buffer`（G）は以前どおり 1 ピクセルずつ描きます。どちらも同じ画面になることを `-check_render` で確かめています。
- ゲームオーバー時のサイクルの競合（そのフレームの VBI の前と後のどちらでフレームカウンターがリセットされるかはメインループのサイクルで決まる。[port/README.ja.md](port/README.ja.md) の「検証」を参照）は意図的に再現しない。
- 60/120 Hz の画面ではゲームを画面に同期させ（59.92 ではなく 1 秒 60.00 フレーム。`-pal` で 50/100 Hz の画面なら 49.86 ではなく 50.00）、サウンドはそれに合わせて変換する。
- PAL/NTSC はゲームの中でも切り替えられます（P、ゲームパッドでは Back + Start）：もう一方の機として電源を入れ直します。Xbox ではテレビが 50 Hz に切り替わり、また戻ります。

## 未解決の問題
- 電源投入そのもの（A000–A17C、最初の 38 フレーム）は空の画面として描いている。`Game::powerOn` は正確ではない。

## 次の作業
予定はありません。
