# River Raid in Rust

[English](README.md) | [Русский](README.ru.md) | [Українська](README.uk.md) | [Deutsch](README.de.md) | [Polski](README.pl.md) | Italiano | [Español](README.es.md) | [中文](README.zh.md) | [日本語](README.ja.md)

Un progetto amatoriale non ufficiale a scopo didattico, non affiliato ad Activision; non contiene alcuna parte del gioco (vedi l'avvertenza in [../README.it.md](../README.it.md)). Come il port in C++, legge la grafica e le tabelle dal tuo file ROM.

Il port in C++ del ramo `main` (`port/src`, `port/game/river_raid.cpp`) portato in Rust file per file e classe per classe, per imparare. Il port in C++ resta quello principale: è verificato contro l'originale (atari800), e il port in Rust è verificato contro di esso.

## Struttura
- `rr-core`: il gioco, senza dipendenze. Un modulo per ogni file C++, con gli stessi nomi (`river_gen.rs` è `river_gen.h/.cpp`, `objects.rs` è `objects.h/.cpp`...); `Game` è divisa come in C++ (`game.rs` contiene `game.cpp`, `game_plane.cpp`, `game_players.cpp`, `game_reset.cpp`, `game_state.cpp`; `display.rs` è `display.cpp`). Non portata: la mappa della RAM dell'originale (`ram_map`, `game_ram.cpp`), usata solo dalle verifiche contro l'originale. Il font di AltirraOS è preso da `port/src/os_font.cpp` in compilazione (`build.rs`), quindi ce n'è una sola copia.
- `rr-trace`: `game_trace`, che scrive la stessa riga per fotogramma di `port/tools/game_trace.cpp`.
- `river-raid`: il gioco per desktop su SDL3 (crate `sdl3`), con le opzioni e i comandi del gioco in C++. Come lì, su uno schermo con frequenza multipla di quella dell'Atari il gioco va a quella frequenza divisa per il multiplo (ogni fotogramma sullo schermo per lo stesso numero di refresh), con il suono ricampionato; ci sono anche `-fullscreen_exclusive`, `-stats` e `-shot`. SDL3 è cercato come nella build C++ (`river-raid/build.rs`): uno installato (pkg-config; su Windows `SDL3.lib` in `SDL3_LIB_DIR` o `LIB`, con `SDL3.dll` accanto al programma), altrimenti compilato una volta dai sorgenti e collegato staticamente. Su Windows è un programma senza console, con l'icona del gioco in C++ (`port/windows/river_raid.rc`, collegata da `build.rs`); `-stats` scrive nella console da cui è stato avviato. La finestra ha alta densità di pixel, come quella del gioco in C++. Su macOS `rust/macos/bundle.sh [rom]` crea `target/release/river_raid.app` come `port/macos/macos.cmake`: lo stesso `Info.plist`, l'icona e la tua ROM dentro (solo tua: non condividerla). Il visualizzatore del fiume è `river_view` (`src/river_view.rs`, da `port/viewer/river_view.cpp`), con le opzioni e i tasti del visualizzatore in C++; ciò che i due programmi condividono (finestra, scala, palette, ritmo dello schermo, puntatore del mouse) è la libreria `rr_host` (`src/host.rs`, come `port/sdl/host_sdl3.cpp`). L'host in C++ supporta anche SDL2 (per la Switch; UWP si compila su un fork di SDL3 che lo mantiene); qui solo SDL3, il port in Rust è per desktop.
- Entrambi i programmi compongono per default l'immagine sulla GPU da texture (il fiume e i suoi oggetti, il pannello e la riga che scorre), con `-render buffer` (G) la disegnano pixel per pixel, come quelli in C++ (`src/sprite_render.rs`, da `port/sdl/sprite_render.cpp`); `-check_render` confronta i due modi. `.vscode/` contiene i task di build e le configurazioni di avvio per VS Code (rust-analyzer; CodeLLDB, su Windows il debugger di Microsoft).

## Come il C++ è diventato Rust
- I byte restano `u8` e ricominciano da capo come in C++: ogni giro voluto dal gioco è scritto con `lo()` lì e qui (`fixed.rs`); i controlli di overflow di Rust nella build di debug trovano qualunque altro.
- Le classi diventano struct con blocchi `impl`; i tipi di oggetti (`ObjectKind` e le sue sottoclassi) un trait con un oggetto statico per tipo (`object_kind()`).
- I riferimenti alla ROM che il C++ tiene diventano un `&Rom` preso in prestito, passato (al generatore e agli oggetti) o tenuto con un lifetime (`Game<'r>`).
- `std::function` diventa `&mut dyn FnMut`: il RANDOM di POKEY (`random`), la chiamata dopo le collisioni (`after_display`, ora un argomento di `Game::frame`).
- Uno stato salvato è una copia delle struct (`SavedState`), non byte impacchettati: Rust non ha il `memcpy` di oggetti, e in memoria non serve.

## Compilazione
```
cd rust
cargo build --release                                            # un SDL3 installato, altrimenti SDL3 compilato dai sorgenti (serve CMake)
cargo build --release --features river-raid/build-from-source    # SDL3 dai sorgenti anche se ne è installato uno
target/release/river_raid ../rom/River_Raid.rom
macos/bundle.sh                                                  # macOS: target/release/river_raid.app
```

In un IDE: `rust/CMakeLists.txt` crea una soluzione Visual Studio o un progetto Xcode la cui compilazione chiama cargo (Debug: `cargo build`, le altre: `cargo build --release`, nello stesso `target/`) e i cui programmi `river_raid` e `river_view` partono nel debugger dell'IDE (F5, Cmd+R), ciascuno con il suo file principale; ogni crate è un progetto a sé con i suoi file, per vederli e mettere punti di interruzione.
```
cmake -S rust -B rust/build/vs -G "Visual Studio 17 2022" -DRR_ARGS="percorso/di/River_Raid.rom -stats"
cmake -S rust -B rust/build/xcode -G Xcode -DRR_ARGS="percorso/di/River_Raid.rom"
```
`RR_ARGS` dà gli argomenti dei programmi, `RR_WORKING_DIR` la cartella in cui partono. Se c'è qualcosa da compilare lo sa solo cargo, quindi Visual Studio a ogni avvio considera i suoi progetti non aggiornati e chiede; Tools → Options → Projects and Solutions → Build and Run → «Always build» toglie la domanda (una compilazione senza novità dura un attimo; l'impostazione vale in Visual Studio per tutte le soluzioni).

Senza desktop (una console Linux, per esempio quella di un Raspberry Pi): SDL disegna da sé sullo schermo (il suo driver `kmsdrm`) e legge la tastiera da `/dev/input`; servono i gruppi `video`, `render` e `input` (`sudo usermod -aG video,render,input $USER`, poi rientrare) e, per un SDL compilato dai sorgenti, `libudev-dev`. Lì il puntatore è nascosto ed Esc chiude il programma.

## Verifica contro il port in C++
```
rust/check.sh [-quick] <rom> [cartella di build C++]
```
gioca le 17 partite di `port/tools/trace/runs.txt` (700 000 fotogrammi) con il `game_trace` in Rust e confronta ciascuna con `golden.txt`, l'hash delle righe del port in C++. In caso di differenza, se è data una cartella di build C++ con `game_trace`, stampa il primo fotogramma diverso. Tutte le 17 partite sono uguali al port in C++. `cargo test -p rr-core` esegue i test senza la ROM; con `RR_ROM=<rom>` anche uno stato salvato, giocato avanti e confrontato con il gioco da cui è stato salvato.
