# River Raid (Atari 8-bit) → port a C++: estado del proyecto

[English](HANDOFF.md) | [Русский](HANDOFF.ru.md) | [Українська](HANDOFF.uk.md) | [Deutsch](HANDOFF.de.md) | [Polski](HANDOFF.pl.md) | [Italiano](HANDOFF.it.md) | Español | [中文](HANDOFF.zh.md) | [日本語](HANDOFF.ja.md)

Este archivo sirve para retomar el trabajo en cualquier ordenador o en un chat nuevo. Empiece una sesión nueva con «lee HANDOFF.es.md y docs/NOTES.es.md».

## Objetivo
Un port a C++ de River Raid (Activision, Atari 800, 1983, de Carol Shaw) para Windows, Linux y macOS:
- lógica del juego idéntica a la del original, legible para un programador cualquiera sin saber 6502;
- sonido idéntico: el mismo controlador de sonido más un núcleo POKEY;
- una capa multiplataforma: SDL3 (SDL2 como opción; UWP en la Xbox con un fork de SDL3 que lo conserva, ver [port/uwp/README.es.md](port/uwp/README.es.md); el homebrew para Nintendo Switch con el SDL2 de devkitPro, ver [port/switch/README.es.md](port/switch/README.es.md));
- no se distribuye ningún dato original; el port lee la ROM del usuario al ejecutarse (decidido: ningún dato de la ROM en el código).

## Estado
El juego está completo y se puede jugar: `port/game/river_raid.cpp` (modo de demostración, partidas 1–8, uno y dos jugadores, el avión, el combustible, los enemigos, los tanques, los puentes, los puntos, las vidas, los récords, la pausa, el sonido). Compilado y probado en Windows, macOS (Apple M2) y Linux. Comparado fotograma a fotograma con la RAM del original en ejecuciones del bot, a dos jugadores, en reposo y largas; el controlador de sonido escribe en POKEY los mismos valores. Línea de comandos y teclas: [port/README.es.md](port/README.es.md), «El juego». Cómo funciona el juego, para todos: [docs/HOW_IT_WORKS.es.md](docs/HOW_IT_WORKS.es.md).

## Qué necesita
- Toda la carpeta del proyecto.
- Su propia ROM `River_Raid.rom`: 8192 bytes, sin cabecera, se carga en $A000–$BFFF. No está en el repositorio; póngala en `rom/River_Raid.rom`.

## Estructura
| Ruta | Qué |
|---|---|
| `port/` | el port a C++: juego, visor del río, herramientas de comparación; vea [port/README.es.md](port/README.es.md) (compilación, opciones, teclas, contenido, verificación) |
| [docs/HOW_IT_WORKS.es.md](docs/HOW_IT_WORKS.es.md) | cómo funciona el juego, para todos: río, enemigos, puentes, colisiones, por qué se vuelve más difícil |
| [docs/NOTES.es.md](docs/NOTES.es.md) | hallazgos con direcciones |
| [docs/DLI_REMOVAL.es.md](docs/DLI_REMOVAL.es.md) | experimentos: la visualización sin el modelo del DLI (ramas `dli_removal`, `dli_removed`) |
| [docs/OOP.es.md](docs/OOP.es.md) | la reescritura orientada a objetos (rama `oop`): reglas, comprobaciones, pasos |
| `disasm/river_raid_a8.asm` | listado completo con cabecera (puntos de entrada, fotograma, variables) |
| `tools/dis6502.py` | desensamblador: `python dis6502.py <rom> <out.asm> B500 B2A5 B485` |
| `tools/check_lfsr.py`, `tools/verify_trace.py` | comprobación de las reglas documentadas con las trazas de referencia |
| `tools/level_map.py` | imágenes de todo el río, sección por sección |
| `tools/doc_figures.py` | las imágenes de [docs/HOW_IT_WORKS.es.md](docs/HOW_IT_WORKS.es.md) (`docs/img/`), a partir de `port/tools/river_dump` |
| `oracle/` | ejecución de referencia sobre libatari800: `rr_oracle.c`, `build.sh`, `README.md`, scripts de entrada, piloto automático `-bot`, avión invulnerable `-ghost` |
| `docs/oracle_demo.png` | fotogramas de una ejecución de referencia |

## Hechos establecidos (todos verificados)
1. **Manejadores.** Bucle principal A000–AF5A, una pasada = un fotograma (sincronizado con VCOUNT $50/$78). VBI $B2A5 = controlador de sonido POKEY y contadores. DLI $B500 = multiplexado de sprites por línea y lectura de colisiones. IRQ $B485 = vacío.
2. **Generador del río.** LFSR por software de 24 bits (`sub_B183`, $AA/$AB/$AC), un paso por línea; todo (orillas, islas, adornos, objetos) sale de él y del nivel. No depende ni del jugador ni de RANDOM. El río no se repite en 16,8 millones de puentes (periodo del LFSR: 16 766 977 pasos, 993 pasos por puente). El C++ (`port/src/river_gen.cpp`) coincide byte a byte: 119 758 líneas e inicios desde cero.
3. **Puntos de inicio.** Las partidas 1–8 empiezan en los puentes 1/5/20/50 del mismo río: las tablas $B494–$B4A8 guardan allí el LFSR, la orilla, el nivel y el contador de puentes; el generador, puesto en marcha desde el inicio de la partida 1, llega exactamente a esos valores. El port rellena la misma tabla haciendo correr el generador para `-seed N` (otro río) y `-bridge N` (empezar en cualquier puente).
4. **Dificultad.** El nivel (= el puente hacia el que se vuela, hasta 80, luego 79/80 alternados) desplaza los umbrales con los que se comparan los números aleatorios: enemigos a mitad de bloque, menos depósitos hasta el nivel 46 (47 en PAL), globos desde el 3, cazas desde el 5, tanques en la orilla desde el 7, helicópteros con misiles desde el 13, curvas más amplias. Tabla en [docs/HOW_IT_WORKS.es.md](docs/HOW_IT_WORKS.es.md).
5. **RANDOM ($D20A).** La lógica del juego solo lo lee en A205: cada 16 fotogramas despierta un slot al azar (0–10) (bit $40 de `$42,X`). B362/B3D0: ruido para el sonido. El valor depende del ciclo de la CPU en que se lee; el port modela el contador (`src/pokey_random.h`), arrancado desde el reloj como en un encendido real; `-random N` repite una ejecución.
6. **Las colisiones** vienen de los registros de colisión del GTIA, que el DLI lee tras la franja de cada objeto; que un contacto en la línea de lectura cuente depende del ciclo. El port ejecuta el DLI contando ciclos (`src/display.cpp`, la temporización no exacta al ciclo de atari800). En las ramas `dli_removed` y `oop` no hay DLI: las colisiones son geometría simple (abajo).
7. **PAL/NTSC.** Un solo cartucho para ambos: el bit PAL ($D014 → $BF) elige la variante de la lista de visualización ($B77A) y el límite de depósitos ($CB = $2E/$2F). La lógica del juego por fotograma es la misma, así que en PAL todo el juego va a 50 fotogramas por segundo, un 17% más lento; solo cambia lo que depende del tiempo de CPU en un fotograma: el encendido llega al modo de demostración en el fotograma 25 en lugar del 38, sub $B0F1 borra la memoria en 8 fotogramas en lugar de 13 y en el fin de partida el VBI llega antes que sub $B21A. El `-pal` del port hace todo esto (comprobado con `rr_oracle -pal`, ver [port/README.es.md](port/README.es.md)). La versión británica en casete (`.cas`, 2 archivos: cargador en $0A00, juego en $1000–$31FF) es el mismo código trasladado a la RAM, con otra protección anticopia y «1982, 1983, 1984» en la línea deslizante.
8. **La fuente** se copia de la ROM del sistema ($E000/$E100/$E300); el port lleva integrada la fuente de AltirraOS, `-os` carga la del Atari.
9. **Ejecución de referencia.** atari800 arranca POKEY desde el reloj; `rr_oracle -seed` (0 por defecto) hace las ejecuciones idénticas byte a byte. La compilación de atari800 falla con `-Werror` por una redefinición de ULONG; `build.sh` compila con `CFLAGS="-g -O2 -DNETSIO"`. Commit de atari800 probado: 98cc2dc.
10. **Determinismo.** El río depende solo del puente (993 pasos del LFSR de un puente al siguiente; se repite tras 16,8 millones de puentes), los objetos solo de los últimos ~200 fotogramas. Así se llega a cualquier momento haciendo correr el río solo y luego unos cientos de fotogramas enteros; así busca el visor. Detalles: [docs/NOTES.es.md](docs/NOTES.es.md), «Determinismo y saltos». Las partidas guardadas en el juego usan lo mismo: la memoria de pantalla se rehace a partir del estado del generador (en la rama `oop`, del río y de los objetos), así que una partida guardada ocupa unos 0,2–0,6 KB.

## Límites del entorno
- `oracle/build.sh` compila en Linux, macOS, WSL y MSYS2 (las funciones del emulador interceptadas se renombran al compilar, sin `--wrap` de GNU); el port a C++ compila con un CMake normal (MSVC, Xcode, gcc).
- La ROM no está en el repositorio (`.gitignore`); ponga su volcado en `rom/River_Raid.rom`.
- El código se sangra con tabuladores, también las líneas de continuación (`.editorconfig`). Documentación: `X.md` en inglés, `X.ru.md` en ruso, y además `X.uk.md`, `X.de.md`, `X.pl.md`, `X.it.md`, `X.es.md`, `X.zh.md`, `X.ja.md`; `tools/doc_languages.py` escribe la línea de idiomas bajo cada título, los rótulos de las imágenes están en `tools/doc_figures_i18n.py`. Un cambio en un documento se hace en todos los idiomas.

## UWP y la Xbox
- Se compila con un fork de SDL3 que mantiene UWP: [djdron/SDL3-uwp](https://github.com/djdron/SDL3-uwp), rama `river-raid` (sobre XboxEmulationHub/SDL3-uwp, rama `uwp-3.4.20`); `port/CMakeLists.txt` lo toma con `CMAKE_SYSTEM_NAME=WindowsStore`. Los parches son solo para este proyecto: SDL no acepta contribuciones escritas con IA generativa, así que no se proponen allí. Qué cambian: [docs/NOTES.es.md](docs/NOTES.es.md), «UWP y el fork de SDL3». Tras un cambio en el fork, borre `_deps/sdl3-*` en la carpeta de compilación y vuelva a ejecutar CMake.
- CI: `.github/workflows/uwp.yml` compila la app UWP en windows-latest, sin la ROM, en cada push que cambia `port/`; solo muestra que compila y se empaqueta. Un cambio solo en el fork no lo lanza.
- Probado con Visual Studio 2026 en Windows 11 (con escala al 175 %) y en una Xbox Series S en Dev Mode, con SDL2 y con SDL3.
- En la Xbox: alguien tiene que haber iniciado sesión (si no, Visual Studio informa de 0x8004090a); en Dev Home ponga App type en Game. Un botón mantenido mientras arranca la app nunca le llega, así que PAL se elige en el juego (Back + Start). En Launch with parameters de Dev Home (Use custom protocol) se descarta todo lo que sigue al primer espacio, así que los espacios se escriben como `%20`: `riverraid:-pal%20-bridge%20100`. En el PC el enlace (Win+R) y los Command Line Arguments de Visual Studio aceptan los espacios tal cual.

## Rama `dli_removed`
Esta rama (desde `dli_removal`) no tiene DLI: `Game::displayGeometry` coloca cada objeto en la y de su slot y calcula las colisiones como geometría simple, donde las filas de los sprites y de los objetos se tocan en cualquier punto; la orilla y el borde por el primer y el último punto de una fila frente a los tramos de la línea. Aquí es el modo por defecto (`RR_DISPLAY=geometry`); `RR_DISPLAY=simple` es el bucle del DLI con sus lecturas, como el original, `beam` el modelo de ciclos, `check` ambos. El juego difiere del original en el 0,01–0,25% de los fotogramas (un contacto que el original ve un fotograma después o no ve; sin colisiones con explosiones, que en el original podían dejar pasar el avión a través de un enemigo; el borde solo donde el juego lo lee), así que `game_check` frente al original se ejecuta con `RR_DISPLAY=simple`; `RR_DISPLAY=simple RR_GEOMCHECK=1` cuenta los fotogramas en que la geometría y las lecturas difieren (`=2` imprime cada uno). Los ports para ZX Spectrum Next y TS-Conf ([river_raid_zx](https://github.com/djdron/river_raid_zx)) se basan en esta visualización y se comparan con ella fotograma a fotograma. Los pasos y sus comprobaciones: [docs/DLI_REMOVAL.es.md](docs/DLI_REMOVAL.es.md).

## Rama `oop` (fusionada en `main`)
Esta rama (desde `dli_removed`) es el mismo juego escrito como objetos que guardan su propio estado: el avión, su bala, el generador del río (`RiverGen`, solo el río), los objetos del río (`Objects`, una clase por cada tipo de comportamiento), el tanque, su proyectil y el misil, los jugadores, el panel, los sonidos, el río en la pantalla; `World` hace avanzar juntos el río y sus objetos, `Game` lo contiene todo y ejecuta el fotograma. Bytes y BCD como los guarda el original, sin coma flotante; sin memoria de player-missile y sin ninguno de los modelos del DLI (`RR_DISPLAY` ya no está: la visualización es la geometría de `dli_removed`). Las colisiones con el río miran las orillas de cada línea (dónde están su orilla y su agua), que el generador anota a partir de sus piezas de borde. Una línea es solo sus orillas y qué fila de qué adorno está en ella: los adornos son objetos propios (`River::decorations`), y no hay memoria de pantalla; `lineBytes()` dibuja una línea como la tiene la memoria de pantalla del original, y con la RAM del original solo se compara la línea de arriba. Juega como `dli_removed`, salvo algunas colisiones calculadas solo donde el juego las lee (una explosión más abajo que un enemigo ya no deja pasar al avión a través de él: [docs/DLI_REMOVAL.es.md](docs/DLI_REMOVAL.es.md), «Calculado solo donde el juego lo lee»): `port/tools/trace/compare.sh` compara 17 recorridos con el commit de referencia fotograma a fotograma (`-quick`: 5). Cada clase enumera sus bytes en la RAM del original (`mapRam`), así que `game_check` y las comprobaciones de los ports de ZX siguen funcionando. La pantalla comprueba como los ports de ZX: un sprite u objeto vacío no toca nada, una fila se encuentra con su línea del río por los ciclos de sus extremos contra los huecos de la línea (`rowTouches`), y nada se recorta al playfield (el avión fantasma se queda encima). Los pasos: [docs/OOP.es.md](docs/OOP.es.md). La pantalla de un fotograma son dos pasos: `collide()` coloca los objetos y calcula las colisiones, `drawRiver()` dibuja a partir de las filas que deja (`objRows()`). El mismo port en Rust, para aprender: `rust/` (`rr-core`, `rr-trace`, `river-raid` sobre SDL3), comprobado contra el port en C++ con `rust/check.sh` (las 17 partidas, todas iguales; [rust/README.es.md](rust/README.es.md)).

Desde diciembre de 2026, `main` es esta rama; el port exacto, cuya visualización ejecuta la interrupción de la lista de visualización del original (la `main` anterior), es la etiqueta `dli_exact`.

## Método
Una regla se lee del listado y luego se comprueba con una traza de referencia (`tools/verify_trace.py`, luego las herramientas de comparación en C++). Las trazas por sí solas solo sirven para saber dónde mirar. Los cambios que no deberían alterar el comportamiento (renombrados, reestructuraciones) se comprueban con `port/tools/equivalence` frente a un commit anterior: se exigen 0 diferencias, más todas las comprobaciones de [port/README.es.md](port/README.es.md), «Verificación». La reescritura orientada a objetos (rama `oop`) se comprueba en cambio con `port/tools/trace/compare.sh`: 17 recorridos del juego, fotograma a fotograma, frente al commit de referencia.

## Decisiones
- El port está escrito en C++, no como envoltorio de un emulador.
- La verificación compara la RAM del port con el `ram.bin` de referencia fotograma a fotograma; los valores RANDOM para ello vienen del `random.log` de referencia.
- Ningún dato de la ROM en el código: las tablas del cartucho se leen mediante funciones de acceso con nombre (`port/src/rom.h`).
- Colores por defecto: PAL, modelo de Altirra; NTSC y el modelo de atari800 con teclas.
- La ventana muestra la imagen del juego (364×200 (`-pal`: 364×213) con todo el rótulo deslizante), no el fotograma completo con su borde negro (`-border`, O); escalada nítida por números enteros y luego suavemente (`-filter`, L).
- La imagen se compone por defecto en la GPU con texturas, como los ports para ZX Next y TS-Conf usan sprites por hardware: las líneas del río en una textura en anillo (donde SDL 3.4 tiene texturas con paleta, índices de color con una paleta, así que un cambio de color solo cambia la paleta), sus objetos, el avión y el tanque, y debajo el panel, la aguja del combustible, el logo y la línea que se desplaza, cuyos caracteres salen de un único atlas blanco de formas coloreado con colour mod (`-render sprites`; `port/sdl/sprite_render.cpp`, `rust/river-raid/src/sprite_render.rs`); el búfer de pantalla entonces no se dibuja en absoluto. `-render buffer` (G) la dibuja píxel a píxel como antes. Los dos dan la misma imagen, comprobado con `-check_render`.
- La carrera de ciclos al final de la partida (que el contador de fotogramas se reinicie antes o después del VBI de ese fotograma depende de los ciclos del bucle principal, vea [port/README.es.md](port/README.es.md), «Verificación») no se reproduce a propósito.
- En una pantalla de 60/120 Hz el juego se sincroniza con la pantalla (60,00 en lugar de 59,92 fotogramas por segundo; con `-pal` en una pantalla de 50/100 Hz, 50,00 en lugar de 49,86), y el sonido se recalcula en consecuencia.
- PAL/NTSC también se puede cambiar en el juego (P; mando Back + Start): la máquina se enciende de nuevo como la otra; en la Xbox el televisor pasa a 50 Hz y vuelve.

## Preguntas abiertas
- El encendido en sí (A000–A17C, los primeros 38 fotogramas) se dibuja como una pantalla vacía; `Game::powerOn` no es exacto.

## Próximos pasos
Nada previsto.
