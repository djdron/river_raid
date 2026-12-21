# River Raid (Atari 8-bit) → C++-Portierung: Projektstand

[English](HANDOFF.md) | [Русский](HANDOFF.ru.md) | [Українська](HANDOFF.uk.md) | Deutsch | [Polski](HANDOFF.pl.md) | [Italiano](HANDOFF.it.md) | [Español](HANDOFF.es.md) | [中文](HANDOFF.zh.md) | [日本語](HANDOFF.ja.md)

Diese Datei dient dazu, die Arbeit auf jedem Rechner oder in einem neuen Chat wieder aufzunehmen. Beginnen Sie eine neue Sitzung mit „lies HANDOFF.de.md und docs/NOTES.de.md“.

## Ziel
Eine C++-Portierung von River Raid (Activision, Atari 800, 1983, von Carol Shaw) für Windows, Linux und macOS:
- Spiellogik identisch mit dem Original, lesbar für einen gewöhnlichen Programmierer ohne 6502-Kenntnisse;
- identischer Sound: derselbe Soundtreiber plus ein POKEY-Kern;
- eine plattformübergreifende Schicht: SDL3 (SDL2 als Option; UWP auf der Xbox mit einem Fork von SDL3, der es behält, siehe [port/uwp/README.de.md](port/uwp/README.de.md); das Homebrew für die Nintendo Switch mit dem SDL2 von devkitPro, siehe [port/switch/README.de.md](port/switch/README.de.md));
- keine Originaldaten werden verteilt; die Portierung liest zur Laufzeit das ROM des Benutzers (entschieden: keine ROM-Daten im Code).

## Stand
Das Spiel ist fertig und spielbar: `port/game/river_raid.cpp` (Demo-Modus, Spiele 1–8, ein und zwei Spieler, das Flugzeug, Treibstoff, Gegner, Panzer, Brücken, Punkte, Leben, Highscores, Pause, Sound). Gebaut und gespielt unter Windows, macOS (Apple M2) und Linux. Bild für Bild mit dem RAM des Originals verglichen, in Bot-, Zwei-Spieler-, Leerlauf- und langen Läufen; der Soundtreiber schreibt dieselben POKEY-Werte. Kommandozeile und Tasten: [port/README.de.md](port/README.de.md), „Das Spiel“. Wie das Spiel funktioniert, für alle: [docs/HOW_IT_WORKS.de.md](docs/HOW_IT_WORKS.de.md).

## Was Sie brauchen
- Den ganzen Projektordner.
- Ihr eigenes ROM `River_Raid.rom`: 8192 Bytes, ohne Header, wird bei $A000–$BFFF geladen. Es ist nicht im Repository; legen Sie es unter `rom/River_Raid.rom` ab.

## Aufbau
| Pfad | Was |
|---|---|
| `port/` | die C++-Portierung: Spiel, Fluss-Betrachter, Prüfwerkzeuge; siehe [port/README.de.md](port/README.de.md) (Bauen, Optionen, Tasten, Inhalt, Überprüfung) |
| [docs/HOW_IT_WORKS.de.md](docs/HOW_IT_WORKS.de.md) | wie das Spiel funktioniert, für alle: Fluss, Gegner, Brücken, Kollisionen, warum es schwerer wird |
| [docs/NOTES.de.md](docs/NOTES.de.md) | Erkenntnisse mit Adressen |
| [docs/DLI_REMOVAL.de.md](docs/DLI_REMOVAL.de.md) | Experimente: die Anzeige ohne das DLI-Modell (Branches `dli_removal`, `dli_removed`) |
| [docs/OOP.de.md](docs/OOP.de.md) | die objektorientierte Neufassung (Branch `oop`): Regeln, Prüfungen, Schritte |
| `disasm/river_raid_a8.asm` | vollständiges Listing mit Kopf (Einsprungpunkte, Bild, Variablen) |
| `tools/dis6502.py` | Disassembler: `python dis6502.py <rom> <out.asm> B500 B2A5 B485` |
| `tools/check_lfsr.py`, `tools/verify_trace.py` | Prüfung dokumentierter Regeln an Referenz-Traces |
| `tools/level_map.py` | Bilder des ganzen Flusses, Abschnitt für Abschnitt |
| `tools/doc_figures.py` | die Bilder in [docs/HOW_IT_WORKS.de.md](docs/HOW_IT_WORKS.de.md) (`docs/img/`), aus `port/tools/river_dump` |
| `oracle/` | Referenzlauf auf libatari800: `rr_oracle.c`, `build.sh`, `README.md`, Eingabeskripte, Autopilot `-bot`, unverwundbares Flugzeug `-ghost` |
| `docs/oracle_demo.png` | Bilder eines Referenzlaufs |

## Gesicherte Fakten (alle geprüft)
1. **Handler.** Hauptschleife A000–AF5A, ein Durchlauf = ein Bild (synchronisiert über VCOUNT $50/$78). VBI $B2A5 = POKEY-Soundtreiber und Zähler. DLI $B500 = Sprite-Multiplexing pro Zeile und Lesen der Kollisionen. IRQ $B485 = Platzhalter.
2. **Flussgenerator.** Software-LFSR mit 24 Bit (`sub_B183`, $AA/$AB/$AC), ein Schritt pro Zeile; alles (Ufer, Inseln, Verzierungen, Objekte) stammt daraus und aus dem Level. Er hängt weder vom Spieler noch von RANDOM ab. Der Fluss wiederholt sich 16,8 Millionen Brücken lang nicht (LFSR-Periode 16 766 977 Schritte, 993 Schritte pro Brücke). C++ (`port/src/river_gen.cpp`) stimmt Byte für Byte: 119 758 Zeilen und Starts von Grund auf.
3. **Startpunkte.** Die Spiele 1–8 beginnen an den Brücken 1/5/20/50 desselben Flusses: Die Tabellen $B494–$B4A8 enthalten dort LFSR, Ufer, Level und Brückenzähler; der Generator, ab dem Start von Spiel 1 laufen gelassen, erreicht genau diese Werte. Die Portierung füllt dieselbe Tabelle, indem sie den Generator laufen lässt, für `-seed N` (ein anderer Fluss) und `-bridge N` (Start an einer beliebigen Brücke).
4. **Schwierigkeit.** Das Level (= die Brücke, auf die man zufliegt, bis 80, dann abwechselnd 79/80) verschiebt die Schwellen, mit denen die Zufallszahlen verglichen werden: Gegner mitten im Block, weniger Tanklager bis Level 46 (47 auf PAL), Ballons ab 3, Düsenjäger ab 5, Uferpanzer ab 7, Raketen-Hubschrauber ab 13, weitere Kurven. Tabelle in [docs/HOW_IT_WORKS.de.md](docs/HOW_IT_WORKS.de.md).
5. **RANDOM ($D20A).** Die Spiellogik liest es nur bei A205: alle 16 Bilder erwacht ein zufälliger Slot (0–10) (Bit $40 von `$42,X`). B362/B3D0: Rauschen für den Sound. Der Wert hängt vom CPU-Takt des Lesens ab; die Portierung bildet den Zähler nach (`src/pokey_random.h`), gestartet von der Uhr wie bei einem echten Einschalten; `-random N` wiederholt einen Lauf.
6. **Kollisionen** kommen aus den Kollisionsregistern des GTIA, die der DLI nach jedem Objektstreifen liest; ob eine Berührung in der Lesezeile zählt, hängt vom Takt ab. Die Portierung führt den DLI mit Taktzählung aus (`src/display.cpp`, das nicht taktgenaue Timing von atari800). In den Branches `dli_removed` und `oop` gibt es keinen DLI: Die Kollisionen sind einfache Geometrie (unten).
7. **PAL/NTSC.** Ein Modul für beide: Das PAL-Bit ($D014 → $BF) wählt die Variante der Display List ($B77A) und die Tanklager-Grenze ($CB = $2E/$2F). Die Spiellogik pro Bild ist dieselbe, auf PAL läuft das ganze Spiel also mit 50 Bildern pro Sekunde, etwa 17 % langsamer; anders ist nur, was von der CPU-Zeit pro Bild abhängt: Das Einschalten erreicht den Demo-Modus bei Bild 25 statt 38, sub $B0F1 löscht den Speicher in 8 statt 13 Bildern, und beim Game Over kommt der VBI vor sub $B21A. Das `-pal` der Portierung macht all das (geprüft gegen `rr_oracle -pal`, siehe [port/README.de.md](port/README.de.md)). Die britische Kassettenversion (`.cas`, 2 Dateien: Lader bei $0A00, Spiel bei $1000–$31FF) ist derselbe Code, in den RAM verschoben, mit einem anderen Kopierschutz und „1982, 1983, 1984“ in der Laufschrift.
8. **Schrift** wird aus dem OS-ROM kopiert ($E000/$E100/$E300); die Portierung hat die Schrift von AltirraOS eingebaut, `-os` lädt die von Atari.
9. **Referenzlauf.** atari800 startet POKEY von der Uhr; `rr_oracle -seed` (Standard 0) macht Läufe Byte für Byte gleich. Der Build von atari800 scheitert mit `-Werror` an einer Neudefinition von ULONG; `build.sh` baut mit `CFLAGS="-g -O2 -DNETSIO"`. Geprüfter atari800-Commit: 98cc2dc.
10. **Determinismus.** Der Fluss hängt nur von der Brücke ab (993 LFSR-Schritte von Brücke zu Brücke; er wiederholt sich nach 16,8 Millionen Brücken), die Objekte nur von den letzten ~200 Bildern. Daher erreicht man jeden Zeitpunkt, indem man nur den Fluss laufen lässt und dann einige hundert ganze Bilder; so spult der Betrachter. Einzelheiten: [docs/NOTES.de.md](docs/NOTES.de.md), „Determinismus und Sprünge“. Spielstände im Spiel nutzen dasselbe: Der Bildschirmspeicher wird aus dem Zustand des Generators neu erzeugt (im Branch `oop` aus dem des Flusses und der Objekte), daher ist ein Spielstand etwa 0,2–0,6 KB groß.

## Grenzen der Umgebung
- `oracle/build.sh` baut unter Linux, macOS, WSL und MSYS2 (abgefangene Emulatorfunktionen werden beim Kompilieren umbenannt, kein GNU `--wrap`); die C++-Portierung baut mit gewöhnlichem CMake (MSVC, Xcode, gcc).
- Das ROM ist nicht im Repository (`.gitignore`); legen Sie Ihr Abbild unter `rom/River_Raid.rom` ab.
- Code wird mit Tabs eingerückt, auch Fortsetzungszeilen (`.editorconfig`). Dokumentation: `X.md` auf Englisch, `X.ru.md` auf Russisch, dazu `X.uk.md`, `X.de.md`, `X.pl.md`, `X.it.md`, `X.es.md`, `X.zh.md`, `X.ja.md`; `tools/doc_languages.py` schreibt die Sprachzeile unter jeden Titel, die Bildbeschriftungen stehen in `tools/doc_figures_i18n.py`. Eine Änderung an einem Dokument geht in alle Sprachen.

## UWP und die Xbox
- Gebaut mit einem Fork von SDL3, der UWP behält: [djdron/SDL3-uwp](https://github.com/djdron/SDL3-uwp), Zweig `river-raid` (auf XboxEmulationHub/SDL3-uwp, Zweig `uwp-3.4.20`); `port/CMakeLists.txt` nimmt ihn bei `CMAKE_SYSTEM_NAME=WindowsStore`. Die Patches sind nur für dieses Projekt: SDL nimmt keine Beiträge an, die mit generativer KI geschrieben wurden, deshalb werden sie dort nicht angeboten. Was sie ändern: [docs/NOTES.de.md](docs/NOTES.de.md), „UWP und der SDL3-Fork“. Nach einer Änderung am Fork `_deps/sdl3-*` im Build-Ordner löschen und CMake neu laufen lassen.
- CI: `.github/workflows/uwp.yml` baut die UWP-App auf windows-latest, ohne ROM, bei jedem Push, der `port/` ändert; er zeigt nur, dass sie kompiliert und sich verpacken lässt. Eine Änderung nur am Fork startet ihn nicht.
- Ausprobiert mit Visual Studio 2026 unter Windows 11 (bei 175 % Skalierung) und auf einer Xbox Series S im Dev Mode, mit SDL2 und mit SDL3.
- Auf der Xbox: jemand muss angemeldet sein (sonst meldet Visual Studio 0x8004090a); in Dev Home App type auf Game stellen. Eine Taste, die beim Start der App gehalten wird, kommt nie bei ihr an, deshalb wird PAL im Spiel gewählt (Back + Start). In Dev Homes Launch with parameters (Use custom protocol) fällt alles nach dem ersten Leerzeichen weg, deshalb werden Leerzeichen als `%20` geschrieben: `riverraid:-pal%20-bridge%20100`. Am PC nehmen der Link (Win+R) und die Command Line Arguments von Visual Studio Leerzeichen so, wie sie sind.

## Branch `dli_removed`
Dieser Branch (von `dli_removal`) hat keinen DLI: `Game::displayGeometry` setzt jedes Objekt auf das y seines Slots und berechnet die Kollisionen als einfache Geometrie, wo sich die Zeilen der Sprites und der Objekte überhaupt berühren; Ufer und Kante über den ersten und letzten Punkt einer Zeile gegen die Läufe der Zeile. Hier ist das der Standard (`RR_DISPLAY=geometry`); `RR_DISPLAY=simple` ist die Schleife des DLI mit ihren Lesevorgängen wie im Original, `beam` das Taktmodell, `check` beide. Das Spiel weicht auf 0,01–0,25 % der Bilder vom Original ab (eine Berührung, die das Original ein Bild später oder gar nicht sieht; keine Kollisionen mit Explosionen, die im Original das Flugzeug durch einen Feind lassen konnten; die Kante nur dort, wo das Spiel sie liest), daher läuft `game_check` gegen das Original mit `RR_DISPLAY=simple`; `RR_DISPLAY=simple RR_GEOMCHECK=1` zählt die Bilder, in denen Geometrie und Lesevorgänge abweichen (`=2` gibt jedes aus). Die Ports für den ZX Spectrum Next und TS-Conf ([river_raid_zx](https://github.com/djdron/river_raid_zx)) bauen auf dieser Anzeige auf und werden Bild für Bild mit ihr verglichen. Die Schritte und ihre Prüfungen: [docs/DLI_REMOVAL.de.md](docs/DLI_REMOVAL.de.md).

## Branch `oop` (in `main` gemergt)
Dieser Branch (von `dli_removed`) ist dasselbe Spiel, geschrieben als Objekte, die ihren eigenen Zustand halten: das Flugzeug, sein Geschoss, der Flussgenerator (`RiverGen`, nur der Fluss), die Objekte auf dem Fluss (`Objects`, eine Klasse je Art von Verhalten), der Panzer, seine Granate und die Rakete, die Spieler, die Statusleiste, die Töne, der Fluss auf dem Bildschirm; `World` lässt den Fluss und seine Objekte zusammen laufen, `Game` hält alles und führt das Bild aus. Bytes und BCD wie im Original, keine Gleitkommazahlen; kein Player-Missile-Speicher und keines der DLI-Modelle (`RR_DISPLAY` ist weg: die Geometrie aus `dli_removed` ist die Anzeige). Die Kollisionen mit dem Fluss sehen die Ufer jeder Zeile an (wo ihr Ufer und ihr Wasser sind), die der Generator aus seinen Kantenstücken festhält. Eine Zeile ist nur ihre Ufer und welche Zeile welcher Verzierung auf ihr liegt: die Verzierungen sind eigene Objekte (`River::decorations`), und einen Bildschirmspeicher gibt es nicht; `lineBytes()` zeichnet eine Zeile, wie der Bildschirmspeicher des Originals sie hat, und mit dem RAM des Originals wird nur die oberste Zeile verglichen. Er spielt wie `dli_removed` bis auf einige Kollisionen, die nur dort gerechnet werden, wo das Spiel sie liest (eine Explosion weiter unten als ein Gegner lässt das Flugzeug nicht mehr durch ihn hindurch: [docs/DLI_REMOVAL.de.md](docs/DLI_REMOVAL.de.md), „Nur dort gerechnet, wo das Spiel es liest“): `port/tools/trace/compare.sh` vergleicht 17 Läufe Bild für Bild mit dem Referenz-Commit (`-quick`: 5). Jede Klasse listet ihre Bytes im RAM des Originals auf (`mapRam`), sodass `game_check` und die Prüfungen der ZX-Portierungen weiter funktionieren. Die Anzeige prüft wie die ZX-Ports: ein leeres Sprite oder Objekt berührt nichts, eine Zeile trifft ihre Flusszeile nach den Takten ihrer Enden gegen die Lücken der Zeile (`rowTouches`), und nichts wird aufs Playfield beschnitten (das Flugzeug im Geistmodus bleibt darüber). Die Schritte: [docs/OOP.de.md](docs/OOP.de.md). Das Display eines Frames sind zwei Schritte: `collide()` setzt die Objekte und ermittelt die Kollisionen, `drawRiver()` zeichnet aus den Zeilen, die es hinterlässt (`objRows()`). Dieselbe Portierung in Rust, zum Lernen: `rust/` (`rr-core`, `rr-trace`, `river-raid` auf SDL3), mit `rust/check.sh` gegen die C++-Portierung abgeglichen (die 17 Läufe, alle gleich; [rust/README.de.md](rust/README.de.md)).

Seit Dezember 2026 ist `main` dieser Branch; die genaue Portierung, deren Anzeige den Display-List-Interrupt des Originals ausführt (das frühere `main`), ist der Tag `dli_exact`.

## Methode
Eine Regel wird aus dem Listing gelesen und dann an einem Referenz-Trace geprüft (`tools/verify_trace.py`, dann die C++-Prüfwerkzeuge). Traces allein dienen nur dazu, die richtige Stelle zu finden. Änderungen, die das Verhalten nicht ändern sollen (Umbenennung, Umbau), werden mit `port/tools/equivalence` gegen einen älteren Commit geprüft: 0 Unterschiede verlangt, dazu alle Prüfungen in [port/README.de.md](port/README.de.md), „Überprüfung“. Die objektorientierte Neufassung (Branch `oop`) wird stattdessen mit `port/tools/trace/compare.sh` geprüft: 17 Läufe des Spiels, Bild für Bild, gegen den Referenz-Commit.

## Entscheidungen
- Die Portierung ist in C++ geschrieben, nicht als Hülle um einen Emulator.
- Die Überprüfung vergleicht das RAM der Portierung Bild für Bild mit dem Referenz-`ram.bin`; die RANDOM-Werte dafür stammen aus dem Referenz-`random.log`.
- Keine ROM-Daten im Code: Die Tabellen des Moduls werden über benannte Zugriffsfunktionen gelesen (`port/src/rom.h`).
- Standardfarben: PAL, Modell von Altirra; NTSC und das Modell von atari800 per Taste.
- Das Fenster zeigt das Spielbild (364×200 (`-pal`: 364×213) mit der ganzen Laufschrift), nicht das ganze Bild mit seinem schwarzen Rand (`-border`, O); skaliert scharf um ganze Zahlen, dann weich (`-filter`, L).
- Das Bild wird standardmäßig auf der GPU aus Texturen zusammengesetzt, so wie die Portierungen für ZX Next und TS-Conf Hardware-Sprites nutzen: die Flusszeilen in einer Ringtextur (wo SDL 3.4 Palettentexturen hat, Farbindizes mit einer Palette, sodass eine Farbänderung nur die Palette betrifft), seine Objekte, Flugzeug und Panzer, darunter die Anzeige, die Tanknadel, das Logo und die Laufschrift, deren Zeichen aus einem weißen Atlas der Formen kommen und per Colour Mod gefärbt werden (`-render sprites`; `port/sdl/sprite_render.cpp`, `rust/river-raid/src/sprite_render.rs`); der Bildschirmpuffer wird dann gar nicht gezeichnet. `-render buffer` (G) zeichnet es wie bisher Pixel für Pixel. Beide ergeben dasselbe Bild, geprüft mit `-check_render`.
- Das Taktrennen beim Spielende (ob der Bildzähler vor oder nach dem VBI dieses Bilds zurückgesetzt wird, hängt von den Takten der Hauptschleife ab, siehe [port/README.de.md](port/README.de.md), „Überprüfung“) wird bewusst nicht nachgebildet.
- Auf einem 60/120-Hz-Bildschirm koppelt sich das Spiel an den Bildschirm (60,00 statt 59,92 Bilder pro Sekunde; mit `-pal` auf einem 50/100-Hz-Bildschirm 50,00 statt 49,86), der Sound wird entsprechend umgerechnet.
- PAL/NTSC lässt sich auch im Spiel umschalten (P; Gamepad Back + Start): das Gerät wird als das andere neu eingeschaltet; auf der Xbox geht der Fernseher auf 50 Hz und zurück.

## Offene Fragen
- Das Einschalten selbst (A000–A17C, die ersten 38 Bilder) wird als leerer Bildschirm gezeichnet; `Game::powerOn` ist nicht genau.

## Nächste Schritte
Nichts geplant.
