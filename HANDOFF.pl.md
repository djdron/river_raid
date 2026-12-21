# River Raid (Atari 8-bit) → port na C++: stan projektu

[English](HANDOFF.md) | [Русский](HANDOFF.ru.md) | [Українська](HANDOFF.uk.md) | [Deutsch](HANDOFF.de.md) | Polski | [Italiano](HANDOFF.it.md) | [Español](HANDOFF.es.md) | [中文](HANDOFF.zh.md) | [日本語](HANDOFF.ja.md)

Ten plik służy do podjęcia pracy na dowolnym komputerze lub w nowym czacie. Zacznij nową sesję od „przeczytaj HANDOFF.pl.md i docs/NOTES.pl.md”.

## Cel
Port River Raid (Activision, Atari 800, 1983, autorka Carol Shaw) na C++ dla Windows, Linuksa i macOS:
- logika gry identyczna z oryginałem, czytelna dla zwykłego programisty bez znajomości 6502;
- identyczny dźwięk: ten sam sterownik dźwięku plus rdzeń POKEY;
- warstwa wieloplatformowa: SDL3 (SDL2 jako opcja; UWP na Xboksie na forku SDL3, który go zachował, zob. [port/uwp/README.pl.md](port/uwp/README.pl.md); homebrew na Nintendo Switch na SDL2 z devkitPro, zob. [port/switch/README.pl.md](port/switch/README.pl.md));
- żadne oryginalne dane nie są rozpowszechniane; port czyta ROM użytkownika w czasie działania (postanowione: żadnych danych ROM w kodzie).

## Stan
Gra jest gotowa i grywalna: `port/game/river_raid.cpp` (tryb demonstracyjny, gry 1–8, jeden i dwóch graczy, samolot, paliwo, wrogowie, czołgi, mosty, punkty, życia, rekordy, pauza, dźwięk). Zbudowana i sprawdzona w grze na Windows, macOS (Apple M2) i Linuksie. Porównana klatka po klatce z RAM-em oryginału w przebiegach bota, gry dla dwóch, bezczynności i długich przebiegach; sterownik dźwięku zapisuje do POKEY te same wartości. Wiersz poleceń i klawisze: [port/README.pl.md](port/README.pl.md), „Gra”. Jak działa gra, dla każdego: [docs/HOW_IT_WORKS.pl.md](docs/HOW_IT_WORKS.pl.md).

## Czego potrzebujesz
- Całego folderu projektu.
- Własnego ROM-u `River_Raid.rom`: 8192 bajty, bez nagłówka, ładowany pod $A000–$BFFF. Nie ma go w repozytorium; połóż go w `rom/River_Raid.rom`.

## Układ
| Ścieżka | Co |
|---|---|
| `port/` | port na C++: gra, przeglądarka rzeki, narzędzia porównawcze; zob. [port/README.pl.md](port/README.pl.md) (budowanie, opcje, klawisze, zawartość, weryfikacja) |
| [docs/HOW_IT_WORKS.pl.md](docs/HOW_IT_WORKS.pl.md) | jak działa gra, dla każdego: rzeka, wrogowie, mosty, kolizje, dlaczego robi się trudniej |
| [docs/NOTES.pl.md](docs/NOTES.pl.md) | odkrycia z adresami |
| [docs/DLI_REMOVAL.pl.md](docs/DLI_REMOVAL.pl.md) | eksperymenty: wyświetlanie bez modelu DLI (gałęzie `dli_removal`, `dli_removed`) |
| [docs/OOP.pl.md](docs/OOP.pl.md) | przepisanie na kod obiektowy (gałąź `oop`): zasady, sprawdzenia, kroki |
| `disasm/river_raid_a8.asm` | pełny listing z nagłówkiem (punkty wejścia, klatka, zmienne) |
| `tools/dis6502.py` | deasembler: `python dis6502.py <rom> <out.asm> B500 B2A5 B485` |
| `tools/check_lfsr.py`, `tools/verify_trace.py` | sprawdzanie udokumentowanych reguł na śladach wzorcowych |
| `tools/level_map.py` | obrazy całej rzeki, odcinek po odcinku |
| `tools/doc_figures.py` | obrazki w [docs/HOW_IT_WORKS.pl.md](docs/HOW_IT_WORKS.pl.md) (`docs/img/`), z `port/tools/river_dump` |
| `oracle/` | przebieg wzorcowy na libatari800: `rr_oracle.c`, `build.sh`, `README.md`, skrypty wejścia, autopilot `-bot`, niezniszczalny samolot `-ghost` |
| `docs/oracle_demo.png` | klatki z przebiegu wzorcowego |

## Ustalone fakty (wszystko sprawdzone)
1. **Procedury obsługi.** Pętla główna A000–AF5A, jeden przebieg = jedna klatka (synchronizacja po VCOUNT $50/$78). VBI $B2A5 = sterownik dźwięku POKEY i liczniki. DLI $B500 = multipleksowanie sprite'ów linia po linii i odczyt kolizji. IRQ $B485 = zaślepka.
2. **Generator rzeki.** Programowy 24-bitowy LFSR (`sub_B183`, $AA/$AB/$AC), jeden krok na linię; wszystko (brzegi, wyspy, ozdoby, obiekty) pochodzi z niego i z poziomu. Nie zależy ani od gracza, ani od RANDOM. Rzeka nie powtarza się przez 16,8 mln mostów (okres LFSR: 16 766 977 kroków, 993 kroki na most). C++ (`port/src/river_gen.cpp`) zgadza się bajt w bajt: 119 758 linii i starty od zera.
3. **Punkty startowe.** Gry 1–8 zaczynają się przy mostach 1/5/20/50 tej samej rzeki: tablice $B494–$B4A8 zawierają tam LFSR, brzeg, poziom i licznik mostów; generator uruchomiony od startu gry 1 dochodzi dokładnie do tych wartości. Port wypełnia tę samą tablicę przebiegiem generatora dla `-seed N` (inna rzeka) i `-bridge N` (start od dowolnego mostu).
4. **Trudność.** Poziom (= most, do którego lecisz, do 80, potem na zmianę 79/80) przesuwa progi, z którymi porównywane są liczby losowe: wrogowie w środku bloku, mniej stacji paliw do poziomu 46 (47 na PAL), balony od 3, myśliwce od 5, czołgi na brzegu od 7, helikoptery z rakietami od 13, szersze zakręty. Tabela w [docs/HOW_IT_WORKS.pl.md](docs/HOW_IT_WORKS.pl.md).
5. **RANDOM ($D20A).** Logika gry czyta go tylko w A205: co 16 klatek budzi się losowy slot (0–10) (bit $40 w `$42,X`). B362/B3D0: szum dla dźwięku. Wartość zależy od taktu odczytu; port modeluje licznik (`src/pokey_random.h`), uruchamiany od zegara jak przy prawdziwym włączeniu; `-random N` powtarza przebieg.
6. **Kolizje** pochodzą z rejestrów kolizji GTIA, które DLI czyta po pasie każdego obiektu; czy dotknięcie w linii odczytu się liczy, zależy od taktu. Port wykonuje DLI z liczeniem taktów (`src/display.cpp`, nie co do taktu dokładne taktowanie atari800). W gałęziach `dli_removed` i `oop` nie ma DLI: kolizje to zwykła geometria (niżej).
7. **PAL/NTSC.** Jeden kartridż dla obu: bit PAL ($D014 → $BF) wybiera wariant listy wyświetlania ($B77A) i limit stacji paliw ($CB = $2E/$2F). Logika gry na klatkę jest ta sama, więc na PAL cała gra działa z 50 klatkami na sekundę, około 17% wolniej; różni się tylko to, co zależy od czasu procesora w klatce: włączenie dochodzi do trybu demonstracyjnego w klatce 25 zamiast 38, sub $B0F1 czyści pamięć w 8 klatek zamiast 13, a przy końcu gry VBI przychodzi przed sub $B21A. `-pal` portu robi to wszystko (sprawdzone z `rr_oracle -pal`, zob. [port/README.pl.md](port/README.pl.md)). Brytyjska wersja kasetowa (`.cas`, 2 pliki: loader pod $0A00, gra pod $1000–$31FF) to ten sam kod przeniesiony do RAM-u, z innym zabezpieczeniem przed kopiowaniem i „1982, 1983, 1984” w przewijanym pasku.
8. **Czcionka** jest kopiowana z ROM-u systemu ($E000/$E100/$E300); port ma wbudowaną czcionkę AltirraOS, `-os` wczytuje czcionkę Atari.
9. **Przebieg wzorcowy.** atari800 uruchamia POKEY od zegara; `rr_oracle -seed` (domyślnie 0) sprawia, że przebiegi są identyczne co do bajtu. Budowanie atari800 kończy się błędem z `-Werror` na redefinicji ULONG; `build.sh` buduje z `CFLAGS="-g -O2 -DNETSIO"`. Sprawdzony commit atari800: 98cc2dc.
10. **Determinizm.** Rzeka zależy tylko od mostu (993 kroki LFSR od mostu do mostu; powtarza się po 16,8 mln mostów), obiekty tylko od ostatnich ~200 klatek. Dlatego do dowolnej chwili można dojść, przepuszczając samą rzekę, a potem kilkaset całych klatek; tak przewija przeglądarka. Szczegóły: [docs/NOTES.pl.md](docs/NOTES.pl.md), „Determinizm i skoki”. Zapisy stanu w grze korzystają z tego samego: pamięć ekranu jest odtwarzana ze stanu generatora (w gałęzi `oop` — rzeki i obiektów), więc zapis zajmuje około 0,2–0,6 KB.

## Ograniczenia środowiska
- `oracle/build.sh` buduje się na Linuksie, macOS, WSL i MSYS2 (przechwytywane funkcje emulatora są przemianowywane przy kompilacji, bez GNU `--wrap`); port na C++ buduje się zwykłym CMake (MSVC, Xcode, gcc).
- ROM-u nie ma w repozytorium (`.gitignore`); połóż swój zrzut w `rom/River_Raid.rom`.
- Kod jest wcinany tabulatorami, także linie kontynuacji (`.editorconfig`). Dokumentacja: `X.md` po angielsku, `X.ru.md` po rosyjsku, a także `X.uk.md`, `X.de.md`, `X.pl.md`, `X.it.md`, `X.es.md`, `X.zh.md`, `X.ja.md`; `tools/doc_languages.py` zapisuje linię języków pod każdym tytułem, podpisy obrazków są w `tools/doc_figures_i18n.py`. Zmiana dokumentu trafia do wszystkich języków.

## UWP i Xbox
- Budowane na forku SDL3, który zachowuje UWP: [djdron/SDL3-uwp](https://github.com/djdron/SDL3-uwp), gałąź `river-raid` (na XboxEmulationHub/SDL3-uwp, gałąź `uwp-3.4.20`); `port/CMakeLists.txt` bierze go przy `CMAKE_SYSTEM_NAME=WindowsStore`. Łatki są tylko dla tego projektu: SDL nie przyjmuje zmian napisanych z pomocą generatywnej SI, więc nie są tam proponowane. Co zmieniają: [docs/NOTES.pl.md](docs/NOTES.pl.md), „UWP i fork SDL3”. Po zmianie forka usuń `_deps/sdl3-*` w katalogu budowania i uruchom CMake od nowa.
- CI: `.github/workflows/uwp.yml` buduje aplikację UWP na windows-latest, bez ROM, przy każdym pushu zmieniającym `port/`; pokazuje tylko, że kompiluje się i pakuje. Sama zmiana forka go nie uruchamia.
- Wypróbowane w Visual Studio 2026 na Windows 11 (przy skalowaniu 175%) i na Xboksie Series S w Dev Mode, na SDL2 i na SDL3.
- Na Xboksie: ktoś musi być zalogowany (inaczej Visual Studio zgłasza 0x8004090a); w Dev Home ustaw App type na Game. Przycisk trzymany przy starcie aplikacji nigdy do niej nie dociera, więc PAL wybiera się w grze (Back + Start). W Launch with parameters w Dev Home (Use custom protocol) wszystko po pierwszej spacji jest odrzucane, więc spacje zapisuje się jako `%20`: `riverraid:-pal%20-bridge%20100`. Na PC link (Win+R) i Command Line Arguments w Visual Studio przyjmują spacje bez zmian.

## Gałąź `dli_removed`
Ta gałąź (od `dli_removal`) nie ma DLI: `Game::displayGeometry` stawia każdy obiekt na y jego slotu i liczy kolizje jako zwykłą geometrię, tam gdzie linie sprite'ów i obiektów w ogóle się stykają; brzeg i krawędź według pierwszego i ostatniego punktu linii względem odcinków linii. Tu jest to tryb domyślny (`RR_DISPLAY=geometry`); `RR_DISPLAY=simple` to pętla DLI z jej odczytami, jak w oryginale, `beam` to model z taktami, `check` oba. Gra różni się od oryginału w 0,01–0,25% klatek (dotknięcie, które oryginał widzi klatkę później albo wcale; bez kolizji z wybuchami, które w oryginale mogły przepuścić samolot przez wroga; krawędź tylko tam, gdzie gra ją czyta), więc `game_check` względem oryginału uruchamia się z `RR_DISPLAY=simple`; `RR_DISPLAY=simple RR_GEOMCHECK=1` liczy klatki, w których geometria i odczyty się różnią (`=2` wypisuje każdą). Porty na ZX Spectrum Next i TS-Conf ([river_raid_zx](https://github.com/djdron/river_raid_zx)) są zbudowane na tym wyświetlaniu i porównywane z nim klatka po klatce. Kroki i ich sprawdzenia: [docs/DLI_REMOVAL.pl.md](docs/DLI_REMOVAL.pl.md).

## Gałąź `oop` (scalona do `main`)
Ta gałąź (od `dli_removed`) to ta sama gra napisana obiektami, które trzymają własny stan: samolot, jego pocisk, generator rzeki (`RiverGen`, sama rzeka), obiekty na rzece (`Objects`, klasa na każdy rodzaj zachowania), czołg, jego pocisk i rakieta, gracze, panel, dźwięki, rzeka na ekranie; `World` prowadzi rzekę i jej obiekty razem, `Game` trzyma wszystko i wykonuje klatkę. Bajty i BCD jak w oryginale, bez liczb zmiennoprzecinkowych; bez pamięci sprite'ów i bez żadnego z modeli DLI (`RR_DISPLAY` usunięty: wyświetlaniem jest geometria z `dli_removed`). Kolizje z rzeką patrzą na brzegi każdej linii (gdzie jest jej brzeg i woda), które generator zapisuje ze swoich kawałków krawędzi. Linia to tylko jej brzegi i to, który wiersz której ozdoby na niej leży: ozdoby są osobnymi obiektami (`River::decorations`), a pamięci ekranu nie ma; `lineBytes()` rysuje linię tak, jak ma ją pamięć ekranu oryginału, a z RAM oryginału porównywana jest tylko górna linia. Gra tak jak `dli_removed`, poza kilkoma kolizjami liczonymi tylko tam, gdzie gra je czyta (wybuch niżej niż wróg nie przepuszcza już samolotu przez tego wroga: [docs/DLI_REMOVAL.pl.md](docs/DLI_REMOVAL.pl.md), „Liczone tylko tam, gdzie gra to czyta”): `port/tools/trace/compare.sh` porównuje 17 przebiegów z commitem wzorcowym klatka po klatce (`-quick`: 5). Każda klasa wymienia swoje bajty w RAM oryginału (`mapRam`), więc `game_check` i sprawdzenia portów na ZX nadal działają. Wyświetlanie sprawdza jak porty ZX: pusty sprite lub obiekt niczego nie dotyka, wiersz spotyka swoją linię rzeki według taktów swoich końców przeciw przerwom linii (`rowTouches`), a nic nie jest przycinane do playfieldu (samolot-duch zostaje nad nim). Kroki: [docs/OOP.pl.md](docs/OOP.pl.md). Wyświetlanie klatki to dwa kroki: `collide()` ustawia obiekty i liczy kolizje, `drawRiver()` rysuje z wierszy, które tamto zostawia (`objRows()`). Ten sam port w Ruście, w celach edukacyjnych: `rust/` (`rr-core`, `rr-trace`, `river-raid` na SDL3), porównywany z portem w C++ przez `rust/check.sh` (17 przebiegów, wszystkie takie same; [rust/README.pl.md](rust/README.pl.md)).

Od grudnia 2026 `main` to ta gałąź; dokładny port, którego wyświetlanie wykonuje przerwanie listy wyświetlania oryginału (dawna `main`), to tag `dli_exact`.

## Metoda
Regułę odczytuje się z listingu, a potem sprawdza na śladzie wzorcowym (`tools/verify_trace.py`, potem narzędzia porównawcze C++). Same ślady służą tylko do znalezienia, gdzie szukać. Zmiany, które nie powinny zmieniać zachowania (zmiana nazw, przebudowa), sprawdza się `port/tools/equivalence` wobec starszego commitu: wymagane 0 różnic, plus wszystkie sprawdzenia z [port/README.pl.md](port/README.pl.md), „Weryfikacja”. Obiektowe przepisanie (gałąź `oop`) sprawdza zamiast tego `port/tools/trace/compare.sh`: 17 przebiegów gry, klatka po klatce, wobec commitu wzorcowego.

## Decyzje
- Port jest pisany w C++, a nie jako nakładka na emulator.
- Weryfikacja porównuje RAM portu z wzorcowym `ram.bin` klatka po klatce; wartości RANDOM do niej pochodzą z wzorcowego `random.log`.
- Żadnych danych ROM w kodzie: tablice kartridża są czytane przez nazwane funkcje (`port/src/rom.h`).
- Domyślne kolory: PAL, model Altirra; NTSC i model atari800 pod klawiszami.
- Okno pokazuje obraz gry (364×200 (`-pal`: 364×213) z całym przewijanym paskiem), a nie całą klatkę z czarną ramką (`-border`, O); skalowany ostro o całkowitą wielokrotność, potem płynnie (`-filter`, L).
- Obraz jest domyślnie składany na GPU z tekstur, tak jak porty na ZX Next i TS-Conf używają sprite'ów sprzętowych: linie rzeki w teksturze pierścieniowej; dekoracje na brzegach, obiekty, samolot, czołg i jego pocisk kopiowane z atlasów tworzonych raz przy starcie, tak jak tamte porty tworzą swoje sprite'y (`src/pics.asm`: rodzaje, jakie może mieć każdy typ obiektu, zwrócone w obie strony; klatki graczy białe, barwione przez modulację koloru; dekoracja na każdą szerokość, jej punkty brzegu przezroczyste); pod nimi panel, wskazówka paliwa, logo i przewijany napis, których znaki pochodzą z jednego białego atlasu kształtów barwionego przez modulację koloru (`-render sprites`; `port/sdl/sprite_render.cpp`, `rust/river-raid/src/sprite_render.rs`). Tam, gdzie SDL 3.4 ma tekstury z paletą, pierścień i atlasy przechowują indeksy kolorów, więc zmiana koloru dotyczy tylko palety; w przeciwnym razie (SDL2 na Switchu, SDL3 przed 3.4) kolory, z drugim pierścieniem i drugim atlasem dekoracji dla migającej wody oraz czernią przez modulację koloru, gdy ekran jest czyszczony, więc są przerysowywane tylko przy innej palecie (zmienna środowiskowa `RR_NO_PALETTE` wybiera tę drogę do testów). Obrazek, którego nie ma w jego atlasie, to błąd. Podczas gry wysyłana jest tylko nowa linia rzeki; SDL łączy kopie w około 7 wywołań rysowania na klatkę. Bufor ekranu nie jest wtedy w ogóle rysowany. `-render buffer` (G) rysuje go piksel po pikselu jak dawniej. Obraz w obu przypadkach jest ten sam, sprawdzone przez `-check_render`.
- Wyścig taktów przy końcu gry (czy licznik klatek zostanie wyzerowany przed, czy po VBI tej klatki, zależy od taktów pętli głównej, zob. [port/README.pl.md](port/README.pl.md), „Weryfikacja”) świadomie nie jest odtwarzany.
- Na ekranie 60/120 Hz gra wiąże się z ekranem (60,00 zamiast 59,92 klatek na sekundę; z `-pal` na ekranie 50/100 Hz 50,00 zamiast 49,86), dźwięk jest pod to przeliczany.
- PAL/NTSC można też przełączyć w grze (P; na gamepadzie Back + Start): komputer włącza się od nowa jako drugi; na Xboksie telewizor przechodzi na 50 Hz i z powrotem.

## Otwarte pytania
- Samo włączenie (A000–A17C, pierwsze 38 klatek) jest rysowane jako pusty ekran; `Game::powerOn` nie jest dokładny.

## Następne kroki
Nic nie jest zaplanowane.
