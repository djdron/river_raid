# River Raid の Rust 版

[English](README.md) | [Русский](README.ru.md) | [Українська](README.uk.md) | [Deutsch](README.de.md) | [Polski](README.pl.md) | [Italiano](README.it.md) | [Español](README.es.md) | [中文](README.zh.md) | 日本語

学習目的の非公式ファンプロジェクトで、Activision とは関係ありません。ゲームの一部は一切含まれていません（[../README.ja.md](../README.ja.md) の免責事項を参照）。C++ 移植版と同じく、グラフィックと表はあなた自身の ROM ファイルから読み込みます。

ブランチ `main` の C++ 移植版（`port/src`、`port/game/river_raid.cpp`）を、ファイルごと・クラスごとに Rust へ移したもので、学習用です。主となるのは引き続き C++ 移植版です。C++ 版はオリジナル（atari800）と照合され、Rust 版は C++ 版と照合されます。

## 構成
- `rr-core`：ゲーム本体、依存なし。C++ のファイルごとに同じ名前のモジュールが一つ（`river_gen.rs` は `river_gen.h/.cpp`、`objects.rs` は `objects.h/.cpp`…）。`Game` は C++ と同じように分かれています（`game.rs` は `game.cpp`、`game_plane.cpp`、`game_players.cpp`、`game_reset.cpp`、`game_state.cpp`、`display.rs` は `display.cpp`）。移していないのはオリジナルの RAM マップ（`ram_map`、`game_ram.cpp`）で、オリジナルとの照合にしか使われません。AltirraOS のフォントはビルド時に `port/src/os_font.cpp` から取り出す（`build.rs`）ので、コピーは一つだけです。
- `rr-trace`：`game_trace`。`port/tools/game_trace.cpp` と同じ行を1フレームごとに書き出します。
- `river-raid`：SDL3（`sdl3` crate）によるデスクトップ版ゲーム。オプションと操作は C++ 版と同じです。C++ 版と同じく、リフレッシュレートが Atari のレートの整数倍のディスプレイでは、ゲームはそのレートを倍数で割ったレートで動き（各フレームが同じ回数のリフレッシュだけ表示される）、音もそれに合わせてリサンプリングされます。`-fullscreen_exclusive`、`-stats`、`-shot` もあります。SDL3 は C++ のビルドと同じように探します（`river-raid/build.rs`）：インストール済みのもの（pkg-config。Windows では `SDL3_LIB_DIR` か `LIB` にある `SDL3.lib`、`SDL3.dll` はプログラムの隣に）、なければソースから一度だけビルドして静的にリンクします。Windows ではコンソールのないプログラムで、C++ 版ゲームのアイコン（`port/windows/river_raid.rc`、`build.rs` でリンク）が付きます。`-stats` は起動元のコンソールに出力します。ウィンドウは C++ 版と同じく高ピクセル密度です。macOS では `rust/macos/bundle.sh [rom]` が `port/macos/macos.cmake` と同じように `target/release/river_raid.app` を作ります：同じ `Info.plist`、アイコン、そしてあなたの ROM（あなた専用です。共有しないでください）。川のビューアは `river_view`（`src/river_view.rs`、`port/viewer/river_view.cpp` から）で、オプションとキーは C++ のビューアと同じです。両方のプログラムが共有する部分（ウィンドウ、スケーリング、パレット、ディスプレイに合わせたペース、マウスポインター）はライブラリ `rr_host`（`src/host.rs`、`port/sdl/host_sdl3.cpp` に相当）です。C++ のホストは SDL2 にも対応します（Switch 用。UWP は UWP 対応を残した SDL3 のフォークでビルド）が、Rust 版はデスクトップ向けなので SDL3 のみです。
- どちらのプログラムも既定で画面を GPU 上でテクスチャから組み立て（川とその物体、パネル、スクロールする行）、`-render buffer`（G）ではピクセル単位で描きます。C++ 版と同じです（`src/sprite_render.rs`、元は `port/sdl/sprite_render.cpp`）。`-check_render` で両者を比べます。`.vscode/` には VS Code 用のビルドタスクと起動構成があります（rust-analyzer。CodeLLDB、Windows では Microsoft のデバッガー）。

## C++ がどう Rust になったか
- バイトは `u8` のままで、C++ と同じように一周します。ゲームが意図する一周はどちらでも `lo()` で書かれています（`fixed.rs`）。それ以外の一周は、Rust のデバッグビルドのオーバーフロー検査が見つけます。
- クラスは `impl` ブロック付きの構造体に、オブジェクトの種類（`ObjectKind` とそのサブクラス）は種類ごとに静的オブジェクトを一つ持つトレイトになりました（`object_kind()`）。
- C++ が保持する ROM への参照は、借用した `&Rom` になりました。引数として渡す（ジェネレーターとオブジェクト）か、ライフタイム付きで保持します（`Game<'r>`）。
- `std::function` は `&mut dyn FnMut` になりました：POKEY の RANDOM（`random`）、衝突の後の呼び出し（`after_display`、今は `Game::frame` の引数）。
- セーブ状態は詰めたバイト列ではなく構造体のコピー（`SavedState`）です。Rust にはオブジェクトの `memcpy` がなく、メモリ上なら必要もありません。

## ビルド
```
cd rust
cargo build --release                                            # インストール済みの SDL3、なければ SDL3 をソースからビルド（CMake が必要）
cargo build --release --features river-raid/build-from-source    # インストール済みでも SDL3 をソースからビルド
target/release/river_raid ../rom/River_Raid.rom
macos/bundle.sh                                                  # macOS：target/release/river_raid.app
```

IDE で：`rust/CMakeLists.txt` は Visual Studio のソリューションまたは Xcode のプロジェクトを作ります。ビルドは cargo を呼び（Debug は `cargo build`、その他は `cargo build --release`、同じ `target/` へ）、プログラム `river_raid` と `river_view` は IDE のデバッガーで起動します（F5、Cmd+R）。それぞれにメインファイルが表示され、各 crate はファイル付きの独立したプロジェクトなので、ファイルを見たりブレークポイントを置いたりできます。
```
cmake -S rust -B rust/build/vs -G "Visual Studio 17 2022" -DRR_ARGS="パス/River_Raid.rom -stats"
cmake -S rust -B rust/build/xcode -G Xcode -DRR_ARGS="パス/River_Raid.rom"
```
`RR_ARGS` はプログラムの引数、`RR_WORKING_DIR` は起動するフォルダーです。ビルドするものがあるかは cargo しか知らないため、Visual Studio は起動のたびにそのプロジェクトを古いとみなして尋ねます。Tools → Options → Projects and Solutions → Build and Run →「Always build」でこの質問は出なくなります（変更のないビルドは一瞬です。この設定は Visual Studio 全体、すべてのソリューションに効きます）。

デスクトップなし（Linux のコンソール、例えば Raspberry Pi）：SDL が自分で画面に描き（`kmsdrm` ドライバー）、キーボードを `/dev/input` から読みます。それには `video`、`render`、`input` グループが必要で（`sudo usermod -aG video,render,input $USER` のあと再ログイン）、ソースからビルドした SDL には `libudev-dev` も必要です。そこではマウスポインターは隠れ、Esc でプログラムを終了します。

## C++ 版との照合
```
rust/check.sh [-quick] <rom> [C++ のビルドディレクトリ]
```
`port/tools/trace/runs.txt` の 17 回の実行（700 000 フレーム）を Rust 版 `game_trace` でプレイし、それぞれを `golden.txt`（C++ 版の行のハッシュ）と比較します。違いがあり、`game_trace` のある C++ のビルドディレクトリが指定されていれば、最初に違うフレームを表示します。17 回すべてが C++ 版と同じです。`cargo test -p rr-core` は ROM なしのテストを実行し、`RR_ROM=<rom>` を設定すると、セーブ状態を続けてプレイし、保存元のゲームと比較するテストも実行します。
