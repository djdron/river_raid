# River Raid en Rust

[English](README.md) | [Русский](README.ru.md) | [Українська](README.uk.md) | [Deutsch](README.de.md) | [Polski](README.pl.md) | [Italiano](README.it.md) | Español | [中文](README.zh.md) | [日本語](README.ja.md)

Un proyecto de aficionados no oficial con fines educativos, sin relación con Activision; no incluye ninguna parte del juego (ver el aviso en [../README.es.md](../README.es.md)). Como el port en C++, lee los gráficos y las tablas de tu propio archivo ROM.

El port en C++ de la rama `main` (`port/src`, `port/game/river_raid.cpp`) llevado a Rust archivo por archivo y clase por clase, para aprender. El port en C++ sigue siendo el principal: se comprueba contra el original (atari800), y el port en Rust se comprueba contra él.

## Estructura
- `rr-core`: el juego, sin dependencias. Un módulo por cada archivo de C++, con los mismos nombres (`river_gen.rs` es `river_gen.h/.cpp`, `objects.rs` es `objects.h/.cpp`...); `Game` está dividida como en C++ (`game.rs` contiene `game.cpp`, `game_plane.cpp`, `game_players.cpp`, `game_reset.cpp`, `game_state.cpp`; `display.rs` es `display.cpp`). No se ha llevado: el mapa de la RAM del original (`ram_map`, `game_ram.cpp`), que solo usan las comprobaciones contra el original. La fuente de AltirraOS se toma de `port/src/os_font.cpp` al compilar (`build.rs`), así que hay una sola copia.
- `rr-trace`: `game_trace`, que escribe la misma línea por fotograma que `port/tools/game_trace.cpp`.
- `river-raid`: el juego de escritorio sobre SDL3 (crate `sdl3`), con las opciones y los controles del juego en C++. Como allí, en una pantalla cuya frecuencia es múltiplo de la del Atari el juego va a esa frecuencia dividida por el múltiplo (cada fotograma en pantalla el mismo número de refrescos), con el sonido remuestreado; también están `-fullscreen_exclusive`, `-stats` y `-shot`. SDL3 se busca como en la compilación de C++ (`river-raid/build.rs`): uno instalado (pkg-config; en Windows `SDL3.lib` en `SDL3_LIB_DIR` o `LIB`, con `SDL3.dll` junto al programa), y si no lo hay, se compila una vez desde sus fuentes y se enlaza estáticamente. En Windows es un programa sin consola, con el icono del juego en C++ (`port/windows/river_raid.rc`, enlazado por `build.rs`); `-stats` escribe en la consola desde la que se lanzó. Su ventana tiene alta densidad de píxeles, como la del juego en C++. En macOS `rust/macos/bundle.sh [rom]` crea `target/release/river_raid.app` como `port/macos/macos.cmake`: el mismo `Info.plist`, el icono y tu ROM dentro (solo tuya: no la compartas). El visor del río es `river_view` (`src/river_view.rs`, de `port/viewer/river_view.cpp`), con las opciones y teclas del visor en C++; lo que comparten ambos programas (ventana, escala, paleta, ritmo de la pantalla, puntero del ratón) es la biblioteca `rr_host` (`src/host.rs`, como `port/sdl/host_sdl3.cpp`). El host en C++ admite también SDL2 (para la Switch; UWP se compila sobre un fork de SDL3 que lo conserva); aquí solo SDL3, el port en Rust es para escritorio.
- Los dos programas componen por defecto la imagen en la GPU con texturas (el río y sus objetos, el panel y la línea que se desplaza), y con `-render buffer` (G) la dibujan píxel a píxel, como los de C++ (`src/sprite_render.rs`, de `port/sdl/sprite_render.cpp`); `-check_render` compara las dos formas. `.vscode/` tiene tareas de compilación y configuraciones de inicio para VS Code (rust-analyzer; CodeLLDB, en Windows el depurador de Microsoft).

## Cómo el C++ se convirtió en Rust
- Los bytes siguen siendo `u8` y dan la vuelta como en C++: cada vuelta que el juego busca está escrita con `lo()` allí y aquí (`fixed.rs`); las comprobaciones de desbordamiento de Rust en la compilación de depuración encuentran cualquier otra.
- Las clases pasan a ser structs con bloques `impl`; los tipos de objetos (`ObjectKind` y sus subclases), un trait con un objeto estático por tipo (`object_kind()`).
- Las referencias a la ROM que guarda C++ pasan a ser un `&Rom` prestado, que se pasa (al generador y a los objetos) o se guarda con un tiempo de vida (`Game<'r>`).
- `std::function` pasa a ser `&mut dyn FnMut`: el RANDOM de POKEY (`random`), la llamada tras las colisiones (`after_display`, ahora un argumento de `Game::frame`).
- Un estado guardado es una copia de las structs (`SavedState`), no bytes empaquetados: Rust no tiene `memcpy` de objetos, y en memoria no hace falta.

## Compilación
```
cd rust
cargo build --release                                            # un SDL3 instalado, o si no lo hay, SDL3 compilado desde sus fuentes (necesita CMake)
cargo build --release --features river-raid/build-from-source    # SDL3 desde sus fuentes aunque haya uno instalado
target/release/river_raid ../rom/River_Raid.rom
macos/bundle.sh                                                  # macOS: target/release/river_raid.app
```

En un IDE: `rust/CMakeLists.txt` crea una solución de Visual Studio o un proyecto de Xcode cuya compilación llama a cargo (Debug: `cargo build`, las demás: `cargo build --release`, en el mismo `target/`) y cuyos programas `river_raid` y `river_view` arrancan en el depurador del IDE (F5, Cmd+R), cada uno con su archivo principal; cada crate es un proyecto propio con sus archivos, para verlos y poner puntos de interrupción.
```
cmake -S rust -B rust/build/vs -G "Visual Studio 17 2022" -DRR_ARGS="ruta/a/River_Raid.rom -stats"
cmake -S rust -B rust/build/xcode -G Xcode -DRR_ARGS="ruta/a/River_Raid.rom"
```
`RR_ARGS` da los argumentos de los programas, `RR_WORKING_DIR` la carpeta en la que arrancan. Solo cargo sabe si hay algo que compilar, así que Visual Studio cree en cada arranque que sus proyectos están desactualizados y pregunta; Tools → Options → Projects and Solutions → Build and Run → «Always build» quita la pregunta (una compilación sin cambios tarda un instante; el ajuste es de Visual Studio, para todas las soluciones).

Sin escritorio (una consola de Linux, por ejemplo la de una Raspberry Pi): SDL dibuja él mismo en la pantalla (su driver `kmsdrm`) y lee el teclado de `/dev/input`, para lo que hacen falta los grupos `video`, `render` e `input` (`sudo usermod -aG video,render,input $USER` y volver a iniciar sesión) y, para un SDL compilado desde el código fuente, `libudev-dev`. Ahí el puntero está oculto y Esc cierra el programa.

## Comprobación contra el port en C++
```
rust/check.sh [-quick] <rom> [carpeta de compilación de C++]
```
juega las 17 partidas de `port/tools/trace/runs.txt` (700 000 fotogramas) con el `game_trace` en Rust y compara cada una con `golden.txt`, el hash de las líneas del port en C++. Si hay una diferencia y se da una carpeta de compilación de C++ con `game_trace`, imprime el primer fotograma distinto. Las 17 partidas son iguales que en el port en C++. `cargo test -p rr-core` ejecuta las pruebas sin la ROM; con `RR_ROM=<rom>`, también un estado guardado, jugado después y comparado con el juego del que se guardó.
