# River Raid als C++-Portierung

[English](README.md) | [Русский](README.ru.md) | [Українська](README.uk.md) | Deutsch | [Polski](README.pl.md) | [Italiano](README.it.md) | [Español](README.es.md) | [中文](README.zh.md) | [日本語](README.ja.md)

Ein inoffizielles Fanprojekt zu Lernzwecken, ohne Verbindung zu Activision oder Microsoft; kein Teil des Spiels ist enthalten (siehe den Hinweis in [../README.de.md](../README.de.md)).

Das ganze Spiel: `river_raid` spielt River Raid wie das Original — Demo-Modus, Spielauswahl, ein und zwei Spieler, das Flugzeug, Treibstoff, Gegner, Brücken, Punkte, Leben, Highscores, Pause und Sound. Der Flussgenerator und die Spiellogik erzeugen Bild für Bild denselben RAM-Zustand wie das Original, das Zeichnen denselben Bildschirm (siehe Überprüfung).

## Bauen
```
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build
```
Der Kern und die Werkzeuge brauchen nur einen C++17-Compiler. Das Spiel `river_raid` und der Betrachter `river_view` brauchen SDL3: CMake verwendet ein installiertes SDL3 (3.4 oder neuer), wenn es eines findet, sonst lädt es beim Konfigurieren SDL 3.4.20 von GitHub (braucht git und Internet) und linkt es statisch. Unter Linux braucht das Bauen von SDL aus den Quellen die X11/Wayland-Entwicklungspakete (siehe `docs/README-linux.md` von SDL). SDL 3.4 bricht mit einem Fehler ab, wenn ein solches Paket fehlt, und nennt die Option, die ohne es baut (zum Beispiel `-DSDL_X11_XCURSOR=OFF`). Ganz ohne SDL: `cmake -S . -B build -DRR_VIEWER=OFF`.

Mit SDL2 statt SDL3 (für Plattformen, die SDL3 nicht unterstützt): `cmake -S . -B build -DRR_SDL2=ON`. CMake verwendet dann ein installiertes SDL2 (2.0.18 oder neuer) oder lädt SDL 2.32.10. Die Programme sprechen mit SDL nur über `sdl/host.h`, das für jede Version einmal umgesetzt ist; beide liefern dasselbe Bild. Das Spiel als UWP-App für Windows und die Xbox: [uwp/README.de.md](uwp/README.de.md). Als Homebrew für die Nintendo Switch: [switch/README.de.md](switch/README.de.md).

Unter Windows mit Visual Studio: `cmake --build build --config Release`, die Programme landen in `build\Release\`. Gebaut und gespielt unter Windows (MSVC), macOS (Xcode, Apple M2) und Linux (gcc).

Ohne Desktop (eine Linux-Konsole, etwa die eines Raspberry Pi): SDL zeichnet selbst auf den Bildschirm (sein Treiber `kmsdrm`) und liest die Tastatur aus `/dev/input`; dafür braucht es die Gruppen `video`, `render` und `input` (`sudo usermod -aG video,render,input $USER`, dann neu anmelden) und für ein aus dem Quelltext gebautes SDL `libudev-dev`. Dort ist der Mauszeiger ausgeblendet, und Esc beendet das Programm.

Unter Windows tragen die Programme ihr Symbol (`windows/river_raid.ico`), im Explorer und am Fenster. Unter macOS wird das Spiel als App gebaut, `build/river_raid.app`, mit Symbol und dem ROM darin (`rom/River_Raid.rom` des Repositorys, ein anderes mit `-DRR_MACOS_ROM=...`), es startet also aus dem Finder; eine solche App gehört nur Ihnen, nicht weitergeben. Optionen aus dem Terminal: `open build/river_raid.app --args -pal` oder `build/river_raid.app/Contents/MacOS/river_raid -pal`. Der Betrachter bleibt ein gewöhnliches Programm. Das Fenster des Spiels hat hohe Pixeldichte: auf einem Retina-Display (und unter Wayland) wird das Bild in den eigenen Pixeln des Bildschirms gezeichnet, nicht vom System hochskaliert; unter Windows ist das Programm DPI-aware (SDL).

## Das Spiel
```
river_raid [rom] [Optionen]
```
Ohne Argumente findet es das ROM selbst (siehe `rom`) und startet wie das Modul: Demo-Modus, dann START.

| Option | Was sie bewirkt |
|---|---|
| `rom` | das Modulabbild (8192 Bytes). Standardmäßig wird `rom/River_Raid.rom` im aktuellen Ordner und bis zu drei Ordner darüber gesucht, sodass es aus dem Repository oder aus `port/build/Release` ohne Argumente startet |
| `-os Datei` | Buchstaben und Ziffern aus Ataris eigenem Betriebssystem: ein OS-ROM-Abbild (10 KB oder 16 KB) oder eine 1-KB-Schrift. Ohne sie wird die eingebaute AltirraOS-Schrift verwendet |
| `-seed N`, `-s N` | ein anderer Fluss mit anderen Gegnern und Tanklagern. N ist der Zustand, mit dem der Flussgenerator beginnt, 1 bis 16777215. Spiel 1 beginnt am Anfang dieses Flusses, Spiele 3–8 an seinen Brücken 5, 20 und 50; jedes Spiel behält sein übliches Level, die Schwierigkeit steigt also wie gewohnt. Der Fluss des Moduls selbst ist `-seed 16241891` |
| `-bridge N`, `-b N` | jedes Spiel (1–8) beginnt an Brücke N, 1 bis 99999: mit N auf dem Brückenzähler (über 9999 seine letzten 4 Ziffern, da der Zähler des Originals rundherum läuft) und dem Level dieser Brücke (nach 80 wechselt das Level zwischen 79/80, wie im Original). Funktioniert auch mit `-seed`. Der Start wird gefunden, indem der Flussgenerator bis dorthin läuft (unter einer Sekunde für 9999, etwa 8 für 99999) |
| `-random N`, `-r N` | der Startwert von POKEYs RANDOM-Zähler, der entscheidet, welcher Gegner wann erwacht, und das Rauschen der Explosionen. Standardmäßig von der Uhr genommen, wie der des echten Geräts vom Moment des Einschaltens abhängt, sodass jeder Lauf anders ist; mit demselben N und denselben Eingaben wiederholt sich ein Lauf genau |
| `-pal`, `-p` | als PAL-Gerät spielen (Europa): 49,86 Bilder pro Sekunde statt 59,92, das ganze Spiel läuft also etwa 17 % langsamer, wie an einem europäischen Fernseher; das Panel so angeordnet, wie ein PAL-Gerät es zeigt (höher); Töne etwas tiefer; Tanklager werden bis Level 47 statt 46 seltener; PAL-Farben. Auf einem 50- oder 100-Hz-Bildschirm läuft das Spiel in dessen Takt |
| `-colours ntsc\|pal`, `-c ntsc\|pal` | die Farben eines NTSC- oder PAL-Geräts; standardmäßig PAL. C schaltet während des Spiels um |
| `-palette altirra\|atari800`, `-v altirra\|atari800` | das Farbmodell: `altirra` (Standard) oder `atari800` (wie der Emulator atari800 sie standardmäßig zeigt). V schaltet während des Spiels um |
| `-border`, `-o` | zeigt das ganze Bild mit seinem schwarzen Rand (384×240 abzüglich 10 Spalten an jeder Seite), wie Emulatoren es tun. Standardmäßig zeigt das Fenster nur das Spielbild mit der ganzen Laufschrift, 364×200 (`-pal`: 364×213), daher ist es im Vollbild etwa 20 % größer, und ein Fenster ist um so viel niedriger. O schaltet während des Spiels um |
| `-filter sharp\|nearest\|linear`, `-l sharp\|nearest\|linear` | wie das Bild auf Fenster oder Bildschirm skaliert wird: `sharp` (Standard) skaliert um ganze Zahlen mit scharfen Pixeln und dann weich auf die Endgröße, so bleibt es scharf und jedes Pixel gleich groß; `nearest` sind einfache Blöcke, aber bei nicht ganzzahligem Maßstab (waagerecht immer, da Atari-Pixel nicht quadratisch sind) werden manche Spalten ein Bildschirmpixel breiter; `linear` ist weich und unscharf. L schaltet während des Spiels um |
| `-render sprites\|buffer`, `-g sprites\|buffer` | wie das Bild gezeichnet wird: `sprites` (Standard) setzt es auf der GPU aus Texturen zusammen, so wie die Portierungen für ZX Spectrum Next und TS-Conf die Objekte mit Hardware-Sprites zeichnen. Die Flusszeilen liegen in einer Ringtextur, jede einmal gezeichnet, wenn sie ins Bild kommt; der Fluss scrollt dadurch, von wo der Ring kopiert wird, wie bei ANTIC durch die Adresse in der Display-Liste. Die Dekorationen an den Ufern, die Objekte, das Flugzeug, der Panzer und seine Granate werden aus Atlanten kopiert, die einmal beim Start entstehen, so wie jene Portierungen ihre Sprites beim Start laden: einer der Dekorationen, ein Bild je Breite; einer der Objektbilder in beide Blickrichtungen und der Phasen von Flugzeug, Panzer und Granate, weiß, per Farbmodulation eingefärbt. Wo SDL Palettentexturen hat (3.4), halten Ring und Atlanten Farbindizes, sodass das Aufblinken des Wassers nach einem Brückentreffer und eine andere Palette nur ihre Paletten ändern, wie ein Farbregister; sonst halten sie Farben, mit einem zweiten Ring und einem zweiten Dekorationsatlas für das blinkende Wasser, sodass sie nur für eine andere Palette (C, V) neu gezeichnet werden. Das Grau der Anzeige, die Tanknadel und das Logo sind gefüllte Rechtecke; jedes Zeichen der Anzeige und der Laufschrift wird aus einem Atlas der Zeichenformen kopiert, weiß, in seiner Farbe (`sdl/sprite_render.cpp`). Ein Bild, das das Spiel braucht und das nicht in seinem Atlas ist, ist ein Fehler. Während des Spiels wird nur eine neue Flusszeile hochgeladen; SDL fasst die Kopien zusammen, etwa 7 Zeichenaufrufe pro Bild. `buffer` zeichnet alles Pixel für Pixel in den Bildschirmpuffer, wie das Original. Beide ergeben dasselbe Bild; mit `sprites` wird der Bildschirmpuffer gar nicht gezeichnet, die Emulation braucht also weniger Zeit (`-stats` zeigt, welches aktiv ist). G schaltet während des Spiels um |
| `-renderer NAME`, `-d NAME` | der Render-Treiber von SDL: `direct3d11`, `direct3d12`, `vulkan`, `opengl`, `metal`, `gpu`, `software`… (sonst wählt SDL; `-stats` zeigt, welcher läuft und auf welcher GPU). `gpu` ist der Renderer von SDL auf seiner GPU-API, die Metal, Direct3D 12 oder Vulkan nimmt, die erste vorhandene (`SDL_GPU_DRIVER` wählt). Auf einem Rechner mit zwei GPUs nehmen `direct3d11` (Standard unter Windows) und `vulkan` die erste in der Liste, oft die eingebaute, während `direct3d12` und `gpu` die leistungsstarke anfordern (`gpu` mit `SDL_RENDER_GPU_LOW_POWER=1` die eingebaute): nützlich, wenn der Treiber der eingebauten GPU alt ist. Ein Direct3D-12- oder Vulkan-Gerät anzulegen kann beim Start auf jeder GPU etwa eine Sekunde dauern, gegenüber einigen zehn Millisekunden bei `direct3d11` (`-stats`). Unter macOS ist `vulkan` MoltenVK, das SDL nur nach seinem Namen sucht: ist `SDL_VULKAN_LIBRARY` nicht gesetzt, gibt ihm das Programm die erste `libMoltenVK.dylib` aus `/usr/local/lib` (globale Installation des Vulkan SDK, Homebrew auf Intel), `/opt/homebrew/lib` oder `~/VulkanSDK/<Version>/macOS/lib`. Ein Renderer, der sich nicht öffnen lässt, ist ein Fehler |
| `-fullscreen`, `-f` | startet im Vollbild (F schaltet um; mit `-fullscreen_exclusive` in dessen Modus) |
| `-fullscreen_exclusive`, `-fe` | Vollbild (F) schaltet die Anzeige in einen exklusiven Modus mit der Auflösung des Desktops und 60 Hz, mit `-pal` 50 Hz, oder einem Vielfachen (120, 100 …), dem der Rate des Desktops nächsten (P schaltet mit dem Gerät um), sodass sich das Spiel an sie bindet; hat die Anzeige keine davon, bleibt das Vollbild auf dem Desktop, wie er ist. Beim Verlassen des Vollbilds kehrt der Modus des Desktops zurück. Nicht unter Wayland, das Programme den Modus der Anzeige nicht ändern lässt |
| `-stats`, `-st` | gibt den Renderer mit der GPU, auf der er läuft (bei `gpu` auch die gewählte API), und die Bildwiederholrate aus, wie lange der Start dauerte (SDL_Init, das Fenster, der Renderer, die Textur des Bildes und der Ton; dann das erste Bild und sein present()), dann einmal pro Sekunde, was das Tempo vorgibt (die Bildwiederholungen oder die Uhr), Frames und Bilder pro Sekunde, die Zeit für Emulation und Zeichnen (mit dem Warten auf vsync) und die Tonwarteschlange |
| `-nosound`, `-ns` | kein Ton: der Soundchip läuft gar nicht (auch um zu messen, was er kostet; `-stats`) |
| `-help`, `-h` | die Optionen und die Tasten (unter Windows in die Konsole, aus der das Programm gestartet wurde, sonst in einem Meldungsfenster). Die meisten Optionen haben eine Kurzform nach der Taste, die dasselbe tut, und jede kann mit zwei Strichen geschrieben werden: `-b 60`, `--bridge 60` und `-bridge 60` sind dasselbe; `-help` listet sie auf |

Der Fenstertitel zeigt das Gerät (PAL oder NTSC), die aktuellen Farben und die Skalierung. Auf einem Bildschirm mit 60 Hz (oder 120 Hz ...) läuft das Spiel genau mit dessen Rate (60 statt der 59,92 Bilder pro Sekunde des Atari), damit jedes Bild gleich lang zu sehen ist; auf anderen Bildschirmen mit der Rate des Atari. Wo das Zeichnen eines Bildes auf die Bildwiederholung wartet (im Vollbild unter Windows; auf dem Mac auch im Fenster, wo Metal auf seinen nächsten Puffer wartet statt in present()), geben die Bildwiederholungen das Tempo vor: die Frames folgen den ganzen Wiederholungen, die vergangen sind, ein zusätzliches Bild dazwischen zeigt nur denselben Frame noch einmal; sonst gibt die Uhr das Tempo vor, und jeder Frame wird einmal gezeichnet, wenn er fällig ist.

Hält das System das Spiel länger als 0,1 s auf (etwa beim Wechseln der Fenster), läuft das Spiel von diesem Moment an weiter, statt die verpassten Frames auf einmal nachzuholen, und der Ton hängt weder nach noch reißt er ab. Während das Fenster verschoben oder in der Größe verändert wird (auf dem Mac in der Größe verändert), läuft das Spiel weiter und das Bild folgt dem Fenster: Das System hält das Programm dann in seiner eigenen Schleife, und die Expose-Ereignisse von SDL, von einem Event-Watch abgefangen, lassen die Durchläufe des Spiels laufen. Windows zeigt dann etwa 30 Bilder pro Sekunde, beim Ändern der Größe etwas weniger.

Beispiele: `river_raid -bridge 30` startet an Brücke 30; `river_raid -seed 12345` ist ein anderer Fluss; `river_raid -seed 12345 -bridge 80` ist dieser Fluss in seiner schwersten Form.

Nach dem Einschalten fliegt der Demo-Modus über den Fluss. START beginnt ein Spiel; SELECT (oder OPTION) wählt die Spiele 1–8: gerade Nummern sind Spiele für zwei Spieler (die sich abwechseln), die Spiele 3–4, 5–6 und 7–8 beginnen an den Brücken 5, 20 und 50. Jede Taste der Atari-Tastatur hält an. Nach dem Spielende bleibt das Bild stehen, bis der Demo-Modus wieder beginnt (etwa 35 s). Spiel und Betrachter werden auf die übliche Weise beendet: Fenster schließen, Alt+F4, Cmd+Q.

| Taste | Atari |
|---|---|
| Pfeiltasten oder W A S D | Joystick: links/rechts lenken, hoch schneller, runter langsamer; jede Richtung startet das Flugzeug an der Brücke |
| linke/rechte Strg, Z, X | Feuer |
| F4 oder Enter | START |
| F3 | SELECT |
| F2 | OPTION |
| Leertaste | eine Taste der Tastatur: Pause |
| F, F11 oder Alt+Enter | Vollbild |
| C | NTSC- / PAL-Farben |
| V | Farbmodell Altirra / atari800 |
| O | nur das Spielbild / das ganze Bild mit Rand |
| P | das andere Gerät, NTSC / PAL, neu eingeschaltet (wie `-pal`; auf der Xbox geht der Fernseher auf 50 Hz und zurück) |
| L | Skalierung: sharp / nearest / linear |
| G | Flussbereich: auf der GPU aus Texturen / Pixel für Pixel (wie `-render`) |
| F7 / F8 | Spielstand speichern / zu ihm zurückkehren (im Speicher, bis zum Beenden) |
| Esc | Vollbild verlassen; ohne Desktop (kmsdrm): beenden |
| Mausklick | blendet den Mauszeiger aus, bis die Maus bewegt wird (ebenso der Wechsel ins Vollbild) |

Die Tastatur steuert beide Joysticks, sodass auch eine Person ein Spiel für zwei spielen kann. Gamepads: das erste ist Joystick 1 (und 2, solange es kein zweites gibt), das zweite ist Joystick 2; Steuerkreuz oder linker Stick, A/B/Y oder der rechte Trigger zum Feuern, X = Pause, Start = START, Back = SELECT, RB / LB = F7 / F8 (Stand speichern / zu ihm zurückkehren), LT = L (Skalierung), Back und Start zusammen = P (das andere Gerät). Der linke Stick geht nach seinem Winkel: Zieht man ihn etwas schräg zurück, bremst das Flugzeug nur; zum Lenken muss er weiter ausgelenkt werden (55 %) als zum Beschleunigen oder Bremsen (30 %).

## Fluss-Betrachter
```
river_view [rom] [Optionen]
```
Er zeigt den Demo-Modus des Originals, den Flug über den Fluss, der läuft, wenn niemand START drückt: Nach dem Einschalten füllt sich der Bildschirm mit dem Fluss von Spiel 1, der dann 1 Zeile pro Bild scrollt; Schiffe und Hubschrauber erwachen und bewegen sich, Panzer fahren zu den Brücken und feuern, Hubschrauber schießen Raketen (die portierte Spiellogik, `src/game*.cpp`); darunter die Anzeige und die Laufschrift mit den Mitwirkenden, „Press START key“ und dem regenbogenfarbenen Activision-Logo. Die Optionen sind die des Spiels: `rom`, `-os`, `-seed`, `-bridge` (der Betrachter fliegt zuerst vom Anfang des Flusses dorthin, nur mit dem Fluss, bei 9999 einige Sekunden, und zeigt sie so, wie der Flug sie zeigen würde; der Weg zurück bis zum Anfang lässt sich ansehen), `-random`, `-pal`, `-colours`, `-palette`, `-border`, `-filter`, `-render`, `-renderer`, `-fullscreen`; dazu sein eigenes `-sound` (`-m`): der Demo-Modus mit Ton (siehe M). `-stats` wie beim Spiel. Das Tempo des Betrachters folgt dem des Spiels: bei x1 bleibt jeder Frame gleich lang auf dem Bildschirm.

Buchstaben und die Ziffern 1–9 stammen aus der Schrift des Betriebssystems, die nicht im Modul steckt. Die Portierung hat die Schrift von AltirraOS eingebaut: dem freien Ersatz-Betriebssystem, das mit atari800 ausgeliefert wird (Lizenz: Kopieren und Ändern erlaubt, wenn der Copyright-Hinweis erhalten bleibt, siehe `src/os_font.cpp`); auch die Referenz-Traces wurden damit erstellt. `-os Datei` nimmt die Schrift von Ataris eigenem Betriebssystem aus einem OS-ROM-Abbild (10 KB oder 16 KB) oder einer 1-KB-Schriftdatei.

| Taste | Aktion |
|---|---|
| Leertaste | Pause |
| Hoch / Runter | schneller / langsamer, über einen Halt bis zum Rückwärtsflug (x1/4 bis x16 in beide Richtungen) |
| Mausrad, Bild↑ / Bild↓ | den Fluss von Hand verschieben, um einen Bildschirm |
| Rücktaste | zurück zur neuesten Zeile mit normaler Geschwindigkeit |
| B / Umschalt+B | nächste / vorige Brücke |
| Alt+B / Alt+Umschalt+B | 10 Brücken vor / zurück |
| Strg+B / Strg+Umschalt+B | 100 Brücken vor / zurück |
| Pos1 | zu Brücke 1, an den Anfang des Flusses |
| F1 / F2 / F3 | Soundtest: Explosion / Schuss / Punkteton über den Soundtreiber des Spiels (der Demo-Modus selbst ist stumm, wie im Original) |
| F | Vollbild |
| C | NTSC- / PAL-Farben |
| V | Farbmodell Altirra / atari800 |
| O | nur das Spielbild / das ganze Bild mit Rand |
| L | Skalierung: sharp / nearest / linear |
| G | Flussbereich: auf der GPU aus Texturen / Pixel für Pixel (wie `-render`) |
| M | Ton an / aus: Panzergranaten, Hubschrauberraketen und der Motor eines Flugzeugs, wie im Spiel (nicht im Original, dessen Demo-Modus stumm ist); beim Vorwärtsfliegen bei jeder Geschwindigkeit, der Motor folgt ihr wie bei einem Flugzeug, das beschleunigt oder bremst; rückwärts läuft der Ton rückwärts wie ein Band |
| Esc | Vollbild verlassen; ohne Desktop (kmsdrm): beenden |
| Mausklick | blendet den Mauszeiger aus, bis die Maus bewegt wird (ebenso der Wechsel ins Vollbild) |

Verglichen mit den Bildschirmen des Originals (Demo-Modus, Bilder 1000–2300, mit den RANDOM-Werten des Originals): Flussbereich und Anzeige stimmen Pixel für Pixel überein, die Laufschrift ebenfalls bis auf ihre äußeren Spalten (links von 24, rechts von 359), wo der Emulator das feine Scrollen am Rand anders behandelt.

Welches Objekt wann erwacht, entscheidet POKEYs RANDOM-Register, ein Hardwarezähler, der zu einem Zeitpunkt gelesen wird, der vom Timing der ganzen Maschine abhängt. Die Portierung bildet den Zähler nach (`src/pokey_random.h`) und startet ihn von der Uhr, so wie das echte Gerät ihn beim Einschalten startet; jeder Lauf ist also anders, wie auf dem echten Gerät; `-random N` wiederholt einen Lauf.

## Inhalt
| Datei | Was |
|---|---|
| `src/rom.h` | das Modulabbild und benannte Zugriffsfunktionen für jede Tabelle, die die Portierung daraus liest (Formen, Farben, Punkte, Generatortabellen, Anzeigetext ...); Objekttypen |
| `src/fixed.h` | die kleinen Zahlentypen des Spiels, so wie das Original sie hält: Bytes mit Überlauf, ein Bruchteil-Byte, dessen Übertrag ein ganzes weiterzählt, BCD-Zähler (`Bcd<N>`); `tools/fixed_check.cpp` prüft sie |
| `src/river_gen.h/.cpp` | der Flussgenerator: `RiverGen::startGame(n)`, dann `nextLine(line, shores, obstacle)` — eine Bildschirmzeile pro Aufruf; von den Objekten kennt er nur die Lage des Objekts, das oben gerade hereinkommt (`BankObstacle`) |
| `src/objects.h/.cpp` | die Objekte: `Objects` hält die 11 Slots, den Panzer, seine Granate und die Rakete des Hubschraubers und setzt neue Objekte, während der Fluss kommt (`afterLine`); eine Klasse je Art von Verhalten (`Jet`, `Helicopter`, `Balloon`, `Ship`, `Bridge`, `FuelDepot`, `Explosion`) animiert und bewegt sie |
| `src/tank.h/.cpp` | der Panzer auf der Uferstraße, seine Granate und die Rakete des Hubschraubers, mit ihren Bewegungen |
| `src/world.h/.cpp` | `World`: Fluss und Objekte zusammen, Zeile für Zeile; `World::State` ist, was Spielstände von ihnen behalten |
| `src/river.h/.cpp` | der Fluss auf dem Bildschirm: seine Zeilen, die Ufer jeder Zeile (wo ihr Ufer und ihr Wasser sind, vom Generator festgehalten: die Kollisionen sehen sie an), die Verzierungen auf seinen Ufern, jede ein eigenes Objekt (`Decoration`: wo, welche Bitmap, ab welcher Zeile); `lineBytes()` zeichnet eine Zeile, wie der Bildschirmspeicher des Originals sie hat; `topLineMatchesRam` vergleicht die oberste Zeile mit der des Originals |
| `src/river_draw.h/.cpp` | eine Zeile so zeichnen, wie sie auf dem Bildschirm aussieht: Ufertöne, Straßen an Brücken, Objekt-Sprites (`drawScreenLine`) |
| `src/plane.h`, `src/bullet.h` | das Flugzeug (Steuerung, Tempo, Treibstoff, Zustand) und sein Geschoss |
| `src/match.h/.cpp` | die Partie: Spielnummer, wer dran ist, Punkte, Brücken und Leben beider Spieler, die Highscores; Punkte und Bonusflugzeuge; ihre Anzeige in der Statusleiste |
| `src/players.h`, `src/panel.h` | Punkte, Brücken und Leben des anderen Spielers, die Highscores mit ihren Prüfbytes; die 60 Zeichen der Statusleiste |
| `src/sound.h/.cpp` | die Töne, die das Spiel anfordert, und der Treiber, der sie spielt (VBI B2A5–B3D8) |
| `src/palette.h/.cpp` | Atari-Farben von NTSC- und PAL-Geräten (`atariRgb`): die Modelle von Altirra und atari800 |
| `src/game.h`, `src/game*.cpp` | das Spiel: Hauptschleife und VBI des Originals Bild für Bild — Demo-Modus, Konsolentasten, das Flugzeug, Treibstoff, Kollisionen, Explosionen, Punkte, Leben, Spieler, Absturz und Neustart, Spielende, Highscores; es hält die Teile oben |
| `src/console.h/.cpp` | Modi und Zähler der Konsole: der Bildzähler, der Demo-Modus und sein Zeitgeber, die Zeit ohne Eingabe (der Bildschirm geht aus), die Pause, die Wiederholung von SELECT |
| `src/display.cpp` | der Flussteil der Anzeige: jedes Objekt auf der Höhe seines Slots, die Kollisionen als einfache Geometrie (ohne Display-List-Interrupt, siehe [docs/DLI_REMOVAL.de.md](../docs/DLI_REMOVAL.de.md)), das Bild des Flussbereichs |
| `src/pokey_random.h` | POKEYs RANDOM-Zähler |
| `src/pokey_sound.h/.cpp` | POKEY-Sound: vier Kanäle, Teiler und Rauschzähler, Takt für Takt erzeugt |
| `src/status_bar.h/.cpp` | Anzeige und Laufschrift: Zeichensätze, Anzeige, Schritt der Laufschrift, Zeichnen |
| `src/os_font.h/.cpp` | Betriebssystem-Schrift: AltirraOS eingebaut oder aus einem OS-ROM geladen |
| `src/ram_map.h`, `src/ram_map.cpp`, `src/game_ram.cpp` | die RAM-Adressen des Originals für die Bytes des Spiels: jede Klasse listet ihre eigenen auf (`mapRam`), `RamMap` lädt, schreibt und vergleicht sie (für die Überprüfung) |
| `game/river_raid.cpp` | das Spiel (SDL3): Bild, Sound, Tastatur und Gamepads |
| `viewer/river_view.cpp` | der Fluss-Betrachter (SDL3), siehe oben |
| `sdl/host.h`, `host_sdl3.cpp`, `host_sdl2.cpp` | Fenster, Bild, Sound, Tastatur und Gamepads für Spiel und Betrachter, über SDL3 oder SDL2; Ausblenden des Mauszeigers |
| `tools/river_map.cpp` | erzeugt den Fluss und speichert ein PNG so, wie das Spiel ihn zeigt: `river_map <rom> <Spiel 1..8> <Zeilen> out.png [-pal] [-flat]` (`-flat`: nur die Bitmap, feste Farben) |
| `tools/river_dump.cpp` | schreibt den erzeugten Fluss als Text (Farbe jedes Punkts, platzierte Objekte) für `tools/doc_figures.py`, das die Bilder in [docs/HOW_IT_WORKS.de.md](../docs/HOW_IT_WORKS.de.md) zeichnet: `python tools/doc_figures.py rom/River_Raid.rom` (braucht matplotlib) |
| `tools/sound_check.cpp` | vergleicht den Soundtreiber mit den POKEY-Schreibzugriffen des Originals (`rr_oracle -vbi`) |
| `tools/sound_render.cpp` | rendert ein Protokoll der POKEY-Schreibzugriffe mit dem POKEY der Portierung zu WAV, zum Vergleich mit dem Sound des Emulators (`rr_oracle -wav`) |
| `tools/game_check.cpp` | vergleicht das Spiel Bild für Bild mit einem RAM-Trace des Originals, mit dessen Eingaben und RANDOM-Werten (und den Flussbereich mit seinen Bildschirmen) |
| `tools/status_check.cpp` | vergleicht Anzeige und Laufschrift mit vollständigen Bildschirmen des Originals (`rr_oracle -screens A:B -ram A:B`) |
| `tools/render_check.cpp` | vergleicht das Zeichnen mit dem Bildschirm des Originals (`oracle/rr_oracle -ghost -strip 20`) |
| `tools/terrain_check.cpp` | Vergleich mit einem Referenz-Trace (`oracle/rr_oracle -ram A:B`) |
| `tools/equivalence/` | Refactoring-Prüfung: ein älterer Commit der Portierung gegen die Arbeitskopie, Bild für Bild (siehe Code) |
| `tools/game_trace.cpp`, `tools/trace/` | eine Zeile pro Bild darüber, was das Spiel tut, in seinen eigenen Namen; `tools/trace/compare.sh` spielt 17 Läufe und vergleicht sie Bild für Bild mit einem Referenz-Commit (`-quick`: 5 davon): die Prüfung für Änderungen, die das Spiel nicht ändern sollen (siehe Code) |
| `tools/display_bench.cpp` | lässt das Spiel viele Bilder lang mit einem Autopiloten laufen (Zeitmessung, lange Läufe) |
| `tools/fixed_check.cpp` | prüft die Zahlentypen aus `src/fixed.h` für jede Eingabe gegen den Code, den sie ersetzt haben |

Der Generator liest Tabellen und Grafik aus dem ROM des Benutzers (`rom/River_Raid.rom`); im Code stecken keine Spieldaten.

## Code
Die Portierung ist so geschrieben, dass man sie ohne das Listing des Originals lesen kann:
- das Spiel besteht aus Objekten, die ihren eigenen Zustand halten und wissen, was sie tun: das Flugzeug, sein Geschoss, der Fluss (`RiverGen`), die Objekte darauf (`Objects`, eine Klasse je Art von Verhalten), der Panzer, seine Granate und die Rakete, die Spieler, die Statusleiste, die Töne; `World` lässt den Fluss und seine Objekte Zeile für Zeile laufen, `Game` hält alles und führt das Bild aus wie das Original ([docs/OOP.de.md](../docs/OOP.de.md): wie der Code dorthin kam);
- Felder, Funktionen und Konstanten sind nach ihrer Bedeutung benannt (`plane.state`, `shell.timer`, `enteringSlot`, `positionObject`, `kFacingLeft`); der Kommentar jedes Felds nennt seine RAM-Adresse im Original und jede Funktion die Codeadressen, aus denen sie stammt, sodass sich Listing (`disasm/`) und Traces weiter verfolgen lassen; jede Klasse listet außerdem ihre Bytes mit Adressen auf (`mapRam`), sodass der Zustand mit dem RAM des Originals verglichen werden kann;
- die Tabellen des Moduls werden über benannte Zugriffsfunktionen in `src/rom.h` gelesen (`rom.points(type)`, `rom.objectHeight(type)`, `rom.shellRise(t)` ...), nicht über Adressen;
- Werte bleiben 8-bittig mit Überlauf, wo das im Original so ist (`lo()`), denn Positionen laufen um den Bildschirm herum; wo das Original das Übertragsflag des 6502 von einer Summe in die nächste trägt, sagen `addWithCarry`/`subtractWithBorrow` das ausdrücklich; BCD-Zähler (`Bcd<N>`, `src/fixed.h`) addieren wie der 6502 im Dezimalmodus, und Gleitkommazahlen gibt es keine;
- die Anzeige hat keinen Display-List-Interrupt: Jedes Objekt steht auf der Höhe seines Slots, und die Kollisionen sind einfache Geometrie (`display.cpp`); das Spiel weicht in 0,01–0,25 % der Bilder vom Original ab, bei einer Berührung, die das Original ein Bild später oder gar nicht sieht; eine Explosion wird nicht gegen das Flugzeug und die Geschosse geprüft (im Original ließ eine weiter unten das Flugzeug durch einen Feind), und die Kante eines Objekts nur in den Frames, in denen das Spiel sie liest ([docs/DLI_REMOVAL.de.md](../docs/DLI_REMOVAL.de.md)).

Änderungen, die das Verhalten nicht ändern sollen, werden mit `tools/equivalence` geprüft: Es baut einen älteren Commit (ab 06ffc73) neben der Arbeitskopie und lässt beide auf 150 000 Flusszeilen jedes Spiels (NTSC und PAL), auf zufälligem Spiel ab dem Einschalten und ab 194 Zuständen aus den Traces des Originals laufen und vergleicht nach jedem Schritt den ganzen Zustand, den Bildschirm und die Soundregister. Umbenennung und Umbau von Generator, Spiel und Anzeige wurden so geprüft (0 Unterschiede), ebenso mit allen Prüfungen unten.

```
port/tools/equivalence/build.sh 06ffc73
port/build/eq/eq
```

Die objektorientierte Neufassung (Branch `oop`) wird mit `tools/trace/compare.sh` geprüft: `game_trace` schreibt pro Bild eine Zeile darüber, was das Spiel tut (das Flugzeug, sein Geschoss, der Panzer, seine Granate, die Rakete, die Slots, Punkte, Leben, der Fluss, die Soundregister und ein Hash des Bilds), in den eigenen Namen des Spiels, sodass sich Versionen der Portierung vergleichen lassen, die ihren Zustand verschieden halten. Das Skript spielt 17 Läufe (NTSC und PAL, ein und zwei Spieler, der Demo-Modus, Abstürze und Spielenden, ein Autopilot, der über die Ufer steuert) und vergleicht sie Bild für Bild mit dem Referenz-Commit in `tools/trace/REFERENCE`; `-quick` spielt 5 davon. Jeder Schritt der Neufassung ergab dieselben Läufe wie `dli_removed`.

```
port/tools/trace/compare.sh -quick rom/River_Raid.rom
```

## Wie der Generator funktioniert
Jeder Aufruf von `World::nextLine()` erzeugt eine neue oberste Bildschirmzeile:
1. `countLines`: Zeilenzählung (ein Block hat 32 Zeilen, ein Abschnitt 2 Blöcke, 16 Abschnitte bis zur Brücke), LFSR-Schritt, ein neues Breitenziel am Abschnittsanfang (`chooseSectionWidth`: Inseln öffnen und schließen sich);
2. `changeIsland`: Insel und Wasserbreite bewegen sich gleichmäßig zum Ziel;
3. `moveBank`: der Zufallsweg des Ufers, Umkehr an den Grenzen und vor dem neuen Objekt (`bankWouldHitObject`);
4. `startDecoration`: ein Haus oder Berg am Ufer;
5. `drawLine`: die Ufer der Zeile (aus ihren Füllungen und Randstücken aus der Tabelle bei `$B800`) und welche Zeile welcher Verzierung auf ihr liegt; der Fluss macht jede Verzierung zu einem Objekt (`River::decorations`), und `lineBytes()` setzt daraus die 48 Bytes einer Zeile zusammen;
6. dann die Objekte (`Objects::afterLine`): Die Slots rücken eine Zeile nach unten, und alle 16 Zeilen wird ein neues Objekt gesetzt (`chooseEnemy`, `positionObject`, `placeTank`). Der Generator selbst kennt von den Objekten nur die Lage des neuesten (`BankObstacle`), dem Schritt 3 ausweicht.

Die Erzeugung hängt weder vom Spieler noch von `RANDOM` ab. Das wurde am Referenzlauf geprüft: verschiedene POKEY-Seeds und ein Bot-Lauf gegenüber einem Flug ohne Eingabe ergeben in jeder Zeile denselben Zustand.

## Überprüfung
Die Prüfungen gegen das Original unten wurden in der genauen Portierung gemacht (Tag `dli_exact`, bis Dezember 2026 der Branch `main`), deren Anzeige den Display-List-Interrupt des Originals ausführt. Dieser Branch spielt wie `dli_removed` (`tools/trace/compare.sh`) bis auf einige Kollisionen, die nur dort gerechnet werden, wo das Spiel sie liest; beide unterscheiden sich vom Original nur in den Kollisionen ([docs/DLI_REMOVAL.de.md](../docs/DLI_REMOVAL.de.md)).

- Ab dem Referenzzustand: 119 758 Zeilen des ganzen Flusses (120 000 Bilder), 0 Unterschiede im Zustand und in den Bitmap-Zeilen.
- Von Grund auf (`startGame(1)`, ohne Emulator): nach den 165 Zeilen, die den Bildschirm füllen, stimmt der Zustand mit dem Original überein, dann 29 757 Zeilen ohne Unterschiede.
- Bot-Spiel mit zerstörten Brücken und dem Blitzeffekt: Unterschiede nur in den Bildern des Wiedereinstiegs. Die stammen aus dem Neustart-Code, der noch nicht portiert ist.
- Die Prüfung erkennt eingebaute Fehler: jede von vier absichtlichen Beschädigungen (Wanderbedingung, Wasserbreite, Zeichnen, Füllfarbe) erzeugte Unterschiede.

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/ghost_film.txt 30001 out -ghost -ram 0:30000
port/build/terrain_check rom/River_Raid.rom out/ram.bin 0 240 29760 5 -fresh 1 145
```

Zeichnen: In jedem Bild, in dem eine neue Zeile in Bildschirmzeile 20 kommt, wird die Zeile des Originals mit `drawScreenLine()` der Zeile aus dem C++-Generator (von Grund auf gestartet) verglichen.
- Mit den Objekten dort, wo der Generator sie platziert hat: 96,8 % der Zeilen identisch über 29 000 Bilder (95,3 % über 120 000). Die übrigen unterscheiden sich, wo das Spiel ein Objekt bewegt hat.
- Mit Objektpositionen aus dem laufenden Spiel (`-ram`, Slot-x, Flags, Art): 98,1 % identisch; jede verbleibende Zeile unterscheidet sich nur, solange der Panzer auf der Straße (`$38`) aktiv ist, den die Spiellogik zeichnet. 0 ungeklärte Zeilen in 29 600.

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/ghost_film.txt 30001 out -ghost -strip 20 -ram 0:30000
port/build/render_check rom/River_Raid.rom out/strip.bin out/frames.csv -ram out/ram.bin
```
Anzeige und Laufschrift: Die aus Betriebssystem-Schrift und Modul gebauten Zeichensätze gleichen dem RAM des Originals, der Zustand der Laufschrift ($3FB3/$26/$27) stimmt in jedem Bild, und die gezeichneten Zeilen 180–239 sind in allen 1299 Bildern identisch, außer den äußeren Spalten der Laufschrift (siehe Fluss-Betrachter).

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/attract_idle.txt 2300 out -screens 1000:2299 -ram 1000:2299
port/build/status_check rom/River_Raid.rom out/screens.bin out/ram.bin
```
Spielbild im Demo-Modus (`game_check`): Ab dem Zustand nach dem Einschalten (`Game::startAttract`) gestartet und mit den RANDOM-Werten des Originals versorgt, läuft die Portierung 19 900 Bilder (bis Brücke 20) ohne Unterschied zum RAM des Originals in irgendeinem verglichenen Byte: Generatorzustand, Objekt-Slots (Position, Richtung, Art, Kollisionsbit), Panzer, seine Granate, Hubschrauberrakete, Kollisionsergebnisse, Player-Missile-Speicher, die Flusszeilen auf dem Bildschirm. Der daraus gezeichnete Flussbereich gleicht den Bildschirmen des Originals in allen 1299 verglichenen Bildern.

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/attract_idle.txt 20000 out -strip 20
port/build/game_check rom/River_Raid.rom out/ram.bin out/random.log 38 19900 -attract
```

Das Spiel mit einem Spieler (`game_check` bei Läufen mit Eingabe). Ab dem Zustand des Demo-Modus bekommt die Portierung die Eingaben und RANDOM-Werte des Originals und läuft dann selbständig, ohne je neu geladen zu werden; in jedem Bild wird ihr RAM mit dem des Originals verglichen (Generator, Slots, Flugzeug, Treibstoff, Kugel, Kollisionen, Punkte, Leben, beide Spieler, Highscores und ihre Prüfbytes, Anzeige, Laufschrift, Player-Missile-Speicher, Bildschirmzeilen):
- Bot-Spiel für einen Spieler (`start_only.txt -bot -seed 3`, 8 950 Bilder: Demo-Modus, START, 4 Flugzeuge, Brücken, Abstürze und Neustarts, Spielende, wieder Demo-Modus): in jedem verglichenen Bild identisch;
- Spiel für zwei mit SELECT und der Pausetaste (`two_players.txt`, bis zum Spielende in Bild 3 007): identisch bis zum Spielende (ein Bild, siehe unten);
- der von der Portierung gezeichnete Flussbereich (Flugzeug, Kugel, Gegner, Explosionen, Panzer, Granaten) gleicht den Bildschirmen des Originals in allen 1 565 verglichenen Bildern eines Bot-Spiels.

Das PAL-Gerät (`rr_oracle -pal`, `game_check -pal`): dieselben Prüfungen an Läufen des Originals als PAL-Atari: Demo-Modus (2 974 Bilder), ein Bot-Spiel bis Game Over (5 974), ein Zwei-Spieler-Spiel (7 774), der Flussbereich auf Bildschirmen (2 546 Bilder), der Soundtreiber (2 991) sowie Panel und Laufzeile (1 299): keine Unterschiede. So fand sich auch, was ein PAL-Bild außer der Display List ändert: Mit 312 Zeilen bleibt der CPU pro Bild mehr Zeit, daher erreicht das Einschalten den Demo-Modus bei Bild 25 statt 38, und sub $B0F1 löscht den Speicher in 8 statt 13 Bildern; und da der Display-Interrupt des Panels 12 Zeilen später endet, kommt beim Game Over der VBI vor sub $B21A.

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/start_only.txt 6000 out -pal -bot
port/build/game_check rom/River_Raid.rom out/ram.bin out/random.log 25 5974 -attract -pal
```

Wo das Ergebnis des Originals von CPU-Takten abhängt:
- Der DLI (`display.cpp` im Tag `dli_exact`) läuft mit Taktzählung, so wie der Referenz-Emulator eine Rasterzeile einteilt: Player/Missile- und Display-List-Zugriffe am Anfang, die CPU bis Takt 28, dann wird die ganze Zeile gezeichnet (samt Kollisionen), dann die Bildschirmdaten-Zugriffe, WSYNC bei Takt 106. So ist bekannt, ob ein Lesen eines Kollisionsregisters die aktuelle Rasterzeile schon sieht: Eine Kugel, die ein Objekt nur in der Zeile des Lesens berührt, zählt auf einer Brücke (dieser Pfad liest nach Takt 28) und anderswo nicht, wie im Original.
- Der RAM-Schnappschuss wird am Ende des Bilds genommen; normalerweise wartet die Hauptschleife des Originals dann auf das nächste Bild (AE99–AE9E). Gleich nach dem Spielbeginn, während der Fluss mit 2 Zeilen pro Bild neu gefüllt wird, zeichnet sie manchmal noch die zweite Zeile (1 Bild pro Neufüllung). `game_check` meldet solche Bilder getrennt und vergleicht sie nicht; das nächste Bild ist wieder identisch.
- Nicht nachgebildet: das Spielende. Die Spiellogik der Hauptschleife beginnt in Rasterzeile 160 und teilt sich die CPU mit DLI und VBI (Rasterzeile 248). Im Bild des Spielendes brauchen die Highscore-Prüfung und ihre Prüfbytes (sub $B261, $B298) tausende Takte, sodass `sub_B21A` den Bildzähler vor dem VBI auf $FF setzt, nach ihm oder (Spiel für zwei) erst im nächsten Bild, je nach den Takten von allem davor in diesem Bild. Die Portierung tut es vor dem VBI; dann kann der Bildzähler um eins abweichen, was den folgenden Demo-Modus um ein Bild verschiebt. Um das nachzubilden, bräuchte man die Taktzahl der ganzen Hauptschleife in diesem Bild (einschließlich des Interrupt-Handlers des Betriebssystems).

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/start_only.txt 9000 out -bot -seed 3
port/build/game_check rom/River_Raid.rom out/ram.bin out/random.log 38 8950 -attract
```

Sound. Der Soundtreiber (VBI B2A5–B3D8, `Game::soundDriver`) lief auf dem RAM, den das Original zu Beginn jedes VBI eines Bot-Spiels hatte (2989 Bilder, 2199 mit Sound: Motor, Treibstoffwarnung, Explosionen, Schüsse, Punkte, Panzergranate): Jeder AUDF/AUDC-Wert gleicht dem, was das Original geschrieben hat. Das POKEY-Modell (`src/pokey_sound.cpp`) wurde mit dem Sound von atari800 für dieselben Registerschreibzugriffe verglichen: dieselbe Lautstärke über die Zeit (Korrelation der Hüllkurven 0,95), dieselben reinen Töne in derselben Höhe, Rauschen mit derselben Spektrumsform (Kosinus der geglätteten Spektren 0,94); das Muster des Rauschens von Abtastwert zu Abtastwert unterscheidet sich, da es davon abhängt, wo die Rauschzähler gerade stehen.

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/start_only.txt 3000 out -bot -wav -vbi
port/build/sound_check rom/River_Raid.rom out/vbi.bin out/pokey.log out/random.log
port/build/sound_render out/pokey.log port.wav
```

Die beiden Arten, den Flussbereich zu zeichnen (`-render`), werden Pixel für Pixel verglichen: `river_raid -check_render N[:start@F]` spielt N Frames (mit `start@F` ein Spiel, gestartet bei Frame F und mit gehaltenem Hoch und Feuer geflogen), `river_view -check_render N` zeigt N Frames des Attract-Modus (jeder 97. ein zurückliegender Moment); jeder Frame wird auf beide Arten gezeichnet, abweichende Frames werden ausgegeben, und der Exit-Code ist 1, wenn es welche gibt. 0 Abweichungen in Läufen von 3000–15 000 Frames: NTSC und PAL, beide Farbmodelle, `-bridge 60`, andere Flüsse; die Rust-Programme ebenso. Verglichen wird das ganze Bild, samt Anzeige, Laufschrift und Einschaltbild.

## Noch nicht erledigt
- Das Einschalten selbst (A000–A17C: die ersten 38 Bilder vor dem Demo-Modus) wird als leerer Bildschirm gezeichnet; `Game::powerOn` ist noch nicht genau.
- Die Farben folgen den Modellen der GTIA-Ausgabe aus den Emulatoren (standardmäßig Altirra, atari800 auf V; beide Byte für Byte gegen den Palettencode der Emulatoren selbst mit ihren Standardeinstellungen geprüft, atari800 von seinen Videopegeln 16–235 auf 0–255 gestreckt), nicht einer an einem echten Fernseher gemessenen Palette; wie hell es aussieht, hängt ebenso von den Einstellungen des Fernsehers ab wie vom Gerät.
