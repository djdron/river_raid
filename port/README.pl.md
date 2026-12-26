# River Raid — port na C++

[English](README.md) | [Русский](README.ru.md) | [Українська](README.uk.md) | [Deutsch](README.de.md) | Polski | [Italiano](README.it.md) | [Español](README.es.md) | [中文](README.zh.md) | [日本語](README.ja.md)

Nieoficjalny projekt fanowski w celach edukacyjnych, niepowiązany z Activision ani Microsoft; nie zawiera żadnej części gry (zob. zastrzeżenie w [../README.pl.md](../README.pl.md)).

Cała gra: `river_raid` gra w River Raid tak jak oryginał — tryb demonstracyjny, wybór gry, jeden i dwóch graczy, samolot, paliwo, wrogowie, mosty, punkty, życia, rekordy, pauza i dźwięk. Generator rzeki i logika gry dają klatka po klatce ten sam stan RAM co oryginał, a rysowanie ten sam ekran (zob. Weryfikacja).

## Budowanie
```
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build
```
Rdzeń i narzędzia potrzebują tylko kompilatora C++17. Gra `river_raid` i przeglądarka `river_view` potrzebują SDL3: CMake używa zainstalowanego SDL3 (3.4 lub nowszego), jeśli go znajdzie, a w przeciwnym razie podczas konfiguracji pobiera SDL 3.4.20 z GitHuba (potrzebne git i internet) i linkuje go statycznie. Na Linuksie budowanie SDL ze źródeł wymaga pakietów deweloperskich X11/Wayland (zob. `docs/README-linux.md` w SDL). SDL 3.4 kończy się błędem, gdy takiego pakietu brakuje, i podaje opcję, która buduje bez niego (na przykład `-DSDL_X11_XCURSOR=OFF`). Zupełnie bez SDL: `cmake -S . -B build -DRR_VIEWER=OFF`.

Z SDL2 zamiast SDL3 (dla platform, których SDL3 nie obsługuje): `cmake -S . -B build -DRR_SDL2=ON`. CMake używa wtedy zainstalowanego SDL2 (2.0.18 lub nowszego) albo pobiera SDL 2.32.10. Programy rozmawiają z SDL tylko przez `sdl/host.h`, zaimplementowany raz dla każdej wersji; obie dają ten sam obraz. Gra jako aplikacja UWP dla Windows i Xboksa: [uwp/README.pl.md](uwp/README.pl.md). Jako homebrew na Nintendo Switch: [switch/README.pl.md](switch/README.pl.md).

Na Windowsie z Visual Studio: `cmake --build build --config Release`, programy trafiają do `build\Release\`. Zbudowano i sprawdzono w grze na Windows (MSVC), macOS (Xcode, Apple M2) i Linuksie (gcc).

Bez pulpitu (konsola Linuksa, np. na Raspberry Pi): SDL sam rysuje na ekranie (sterownik `kmsdrm`) i czyta klawiaturę z `/dev/input`; potrzebne są do tego grupy `video`, `render` i `input` (`sudo usermod -aG video,render,input $USER`, potem zalogować się ponownie), a dla SDL budowanego ze źródeł — `libudev-dev`. Tam kursor jest ukryty, a Esc zamyka program.

Pod Windows programy mają ikonę (`windows/river_raid.ico`), w Eksploratorze i na oknie. Pod macOS gra budowana jest jako aplikacja, `build/river_raid.app`, z ikoną i ROM-em w środku (`rom/River_Raid.rom` z repozytorium, inny przez `-DRR_MACOS_ROM=...`), więc uruchamia się z Findera; taka aplikacja jest tylko twoja, nie przekazuj jej innym. Opcje z terminala: `open build/river_raid.app --args -pal` lub `build/river_raid.app/Contents/MacOS/river_raid -pal`. Przeglądarka zostaje zwykłym programem. Okno gry ma wysoką gęstość pikseli: na ekranie Retina (i w Wayland) obraz jest rysowany we własnych pikselach ekranu, a nie rozciągany przez system; pod Windows program jest DPI-aware (robi to SDL).

## Gra
```
river_raid [rom] [opcje]
```
Bez argumentów sama znajduje ROM (zob. `rom`) i startuje jak kartridż: tryb demonstracyjny, potem START.

| Opcja | Co robi |
|---|---|
| `rom` | obraz kartridża (8192 bajty). Domyślnie `rom/River_Raid.rom` jest szukany w bieżącym folderze i do trzech folderów wyżej, więc gra startuje bez argumentów z repozytorium lub z `port/build/Release` |
| `-os plik` | litery i cyfry z systemu samego Atari: obraz ROM systemu (10 KB lub 16 KB) albo plik czcionki 1 KB. Bez niej używana jest wbudowana czcionka AltirraOS |
| `-seed N`, `-s N` | inna rzeka, z innymi wrogami i stacjami paliw. N to stan, od którego zaczyna generator rzeki, od 1 do 16777215. Gra 1 zaczyna się na początku tej rzeki, gry 3–8 przy jej mostach 5, 20 i 50; każda gra zachowuje swój zwykły poziom, więc trudność rośnie jak zwykle. Własna rzeka kartridża to `-seed 16241891` |
| `-bridge N`, `-b N` | każda gra (1–8) zaczyna się przy moście N, od 1 do 99999: z N na liczniku mostów (powyżej 9999 jego ostatnie 4 cyfry, bo licznik oryginału się przekręca) i poziomem tego mostu (po 80 poziom zmienia się 79/80, jak w oryginale). Działa też z `-seed`. Start jest wyznaczany przez przebieg generatora rzeki aż do niego (poniżej sekundy dla 9999, około 8 dla 99999) |
| `-random N`, `-r N` | wartość początkowa licznika RANDOM układu POKEY, który decyduje, który wróg kiedy się budzi, i o szumie wybuchów. Domyślnie brana z zegara, tak jak w prawdziwym komputerze zależy od chwili włączenia, więc każde uruchomienie jest inne; z tym samym N i tymi samymi naciśnięciami przebieg powtarza się dokładnie |
| `-pal`, `-p` | graj jak komputer PAL (Europa): 49,86 klatki na sekundę zamiast 59,92, więc cała gra idzie o około 17% wolniej, jak na europejskim telewizorze; panel ułożony tak, jak pokazuje go komputer PAL (wyższy); dźwięki nieco niższe; stacje paliw rzedną do poziomu 47 zamiast 46; kolory PAL. Na ekranie 50 lub 100 Hz gra idzie w jego takt |
| `-colours ntsc\|pal`, `-c ntsc\|pal` | kolory komputera NTSC lub PAL; domyślnie PAL. C przełącza w trakcie gry |
| `-palette altirra\|atari800`, `-v altirra\|atari800` | model kolorów: `altirra` (domyślnie) lub `atari800` (tak jak domyślnie pokazuje je emulator atari800). V przełącza w trakcie gry |
| `-border`, `-o` | pokazuje całą klatkę z czarną ramką (384×240 bez 10 kolumn z każdej strony), jak emulatory. Domyślnie okno pokazuje tylko obraz gry z całym przewijanym paskiem, 364×200 (`-pal`: 364×213), więc na pełnym ekranie jest on o około 20% większy, a okno o tyle samo niższe. O przełącza w trakcie gry |
| `-filter sharp\|nearest\|linear`, `-l sharp\|nearest\|linear` | jak obraz jest skalowany do okna lub ekranu: `sharp` (domyślnie) skaluje o całkowitą wielokrotność z ostrymi pikselami, a potem płynnie do docelowego rozmiaru, więc pozostaje ostry, a każdy piksel ma ten sam rozmiar; `nearest` to zwykłe bloki, ale przy niecałkowitej skali (w poziomie zawsze, bo piksele Atari nie są kwadratowe) niektóre kolumny wychodzą o piksel ekranu szersze; `linear` jest gładki i rozmyty. L przełącza w trakcie gry |
| `-render sprites\|buffer`, `-g sprites\|buffer` | jak rysowany jest obraz: `sprites` (domyślnie) składa go na GPU z tekstur, tak jak porty na ZX Spectrum Next i TS-Conf rysują obiekty sprite'ami sprzętowymi. Linie rzeki leżą w teksturze pierścieniowej, każda rysowana raz, gdy pojawia się na ekranie; rzeka przewija się przez zmianę miejsca, z którego kopiowany jest pierścień, jak w ANTIC adresem w liście wyświetlania. Dekoracje na brzegach, obiekty, samolot, czołg i jego pocisk są kopiowane z atlasów tworzonych raz przy starcie, tak jak tamte porty wczytują sprite'y przy starcie: atlasu dekoracji, po obrazku na każdą szerokość; atlasu obrazków obiektów zwróconych w obie strony oraz klatek samolotu, czołgu i pocisku, białych, barwionych przez modulację koloru. Tam, gdzie SDL ma tekstury z paletą (3.4), pierścień i atlasy przechowują indeksy kolorów, więc miganie wody po trafieniu mostu i zmiana palety zmieniają tylko ich palety, jak rejestr koloru; w przeciwnym razie przechowują kolory, z drugim pierścieniem i drugim atlasem dekoracji dla migającej wody, więc są przerysowywane tylko przy innej palecie (C, V). Szare tło panelu, wskazówka paliwa i logo to wypełnione prostokąty; każdy znak panelu i przewijanego napisu jest kopiowany z jednego atlasu kształtów znaków, białego, w swoim kolorze (`sdl/sprite_render.cpp`). Obrazek potrzebny grze, którego nie ma w jego atlasie, to błąd. Podczas gry wysyłana jest tylko nowa linia rzeki; SDL łączy kopie, wychodzi około 7 wywołań rysowania na klatkę. `buffer` rysuje wszystko piksel po pikselu do bufora ekranu, jak oryginał. Obraz w obu przypadkach jest ten sam; przy `sprites` bufor ekranu w ogóle nie jest rysowany, więc emulacja zajmuje mniej czasu (`-stats` pokazuje, który sposób jest używany). G przełącza w trakcie gry |
| `-renderer NAME`, `-d NAME` | sterownik renderowania SDL: `direct3d11`, `direct3d12`, `vulkan`, `opengl`, `metal`, `gpu`, `software`… (inaczej wybiera SDL; `-stats` pokazuje, który działa i na jakiej karcie). `gpu` to renderer SDL na jego GPU API, które bierze Metal, Direct3D 12 albo Vulkan, pierwsze dostępne (wybór: `SDL_GPU_DRIVER`). Na komputerze z dwiema kartami `direct3d11` (domyślny w Windows) i `vulkan` biorą pierwszą z listy, często wbudowaną, a `direct3d12` i `gpu` proszą o wydajną (`gpu` z `SDL_RENDER_GPU_LOW_POWER=1` o wbudowaną): przydatne, gdy wbudowana ma stary sterownik. Utworzenie urządzenia Direct3D 12 lub Vulkan może przy starcie trwać około sekundy na każdej karcie, wobec kilkudziesięciu milisekund dla `direct3d11` (`-stats`). Na macOS `vulkan` to MoltenVK, którego SDL szuka tylko po nazwie: jeśli nie ustawiono `SDL_VULKAN_LIBRARY`, program podaje mu pierwszy `libMoltenVK.dylib` z `/usr/local/lib` (globalna instalacja Vulkan SDK, Homebrew na Intelu), `/opt/homebrew/lib` lub `~/VulkanSDK/<wersja>/macOS/lib`. Renderer, którego nie da się otworzyć, to błąd |
| `-fullscreen`, `-f` | start od razu na pełnym ekranie (F przełącza; z `-fullscreen_exclusive` w jego trybie) |
| `-fullscreen_exclusive`, `-fe` | pełny ekran (F) przełącza wyświetlacz w tryb wyłączny w rozdzielczości pulpitu i 60 Hz, z `-pal` 50 Hz, albo ich wielokrotności (120, 100…), najbliższej częstotliwości pulpitu (P przełącza razem z komputerem), więc gra wiąże się z nim; jeśli wyświetlacz nie ma żadnej z nich, pełny ekran zostaje na pulpicie bez zmian. Po wyjściu z pełnego ekranu wraca tryb pulpitu. Nie działa w Wayland, który nie pozwala programom zmieniać trybu wyświetlacza |
| `-stats`, `-st` | wypisuje renderer z kartą, na której działa (dla `gpu` także wybrane API), i częstotliwość ekranu, ile trwał start (SDL_Init, okno, renderer, tekstura obrazu i dźwięk; potem pierwszy obraz i jego present()), potem co sekundę: co nadaje tempo grze (odświeżanie ekranu czy zegar), klatki i obrazy na sekundę, czas emulacji i rysowania (z czekaniem na vsync) oraz kolejkę dźwięku |
| `-nosound`, `-ns` | bez dźwięku: układ dźwiękowy w ogóle nie działa (także po to, by zmierzyć, ile kosztuje; `-stats`) |
| `-help`, `-h` | opcje i klawisze (na Windows do konsoli, z której uruchomiono program, inaczej w oknie komunikatu). Większość opcji ma krótką formę według klawisza, który robi to samo, a każdą można pisać z dwoma myślnikami: `-b 60`, `--bridge 60` i `-bridge 60` to to samo; `-help` je wymienia |

Tytuł okna pokazuje komputer (PAL lub NTSC), bieżące kolory i skalowanie. Na ekranie 60 Hz (lub 120 Hz...) gra działa dokładnie z jego częstotliwością (60 zamiast 59,92 klatek na sekundę Atari), więc każda klatka jest widoczna równie długo; na innych ekranach z częstotliwością Atari. Tam, gdzie rysowanie obrazu czeka na odświeżenie ekranu (na pełnym ekranie pod Windows; na Macu także w oknie, gdzie Metal czeka na kolejny bufor, a nie w present()), tempo nadają odświeżenia: klatki idą za całymi odświeżeniami, które minęły, więc dodatkowy obraz pomiędzy tylko pokazuje tę samą klatkę jeszcze raz; w pozostałych przypadkach tempo nadaje zegar i każda klatka jest rysowana raz, gdy przychodzi na nią pora.

Jeśli system wstrzyma grę na dłużej niż 0,1 s (na przykład przy przełączaniu okien), gra toczy się dalej od tej chwili, zamiast nadrabiać opuszczone klatki naraz, a dźwięk ani się nie opóźnia, ani nie urywa. Gdy okno jest przeciągane albo zmienia się jego rozmiar (na Macu: zmienia się rozmiar), gra toczy się dalej, a obraz nadąża za oknem: system trzyma wtedy program we własnej pętli, a przebiegi gry uruchamiają zdarzenia expose z SDL, przechwytywane przez event watch. Windows pokazuje wtedy około 30 obrazów na sekundę, przy zmianie rozmiaru trochę mniej.

Przykłady: `river_raid -bridge 30` startuje przy moście 30; `river_raid -seed 12345` to inna rzeka; `river_raid -seed 12345 -bridge 80` to ta rzeka w najtrudniejszej postaci.

Po włączeniu tryb demonstracyjny przelatuje nad rzeką. START rozpoczyna grę; SELECT (lub OPTION) wybiera gry 1–8: parzyste numery to gry dla dwóch graczy (grają na zmianę), gry 3–4, 5–6 i 7–8 zaczynają się przy mostach 5, 20 i 50. Dowolny klawisz klawiatury Atari to pauza. Po końcu gry obraz stoi, dopóki znów nie ruszy tryb demonstracyjny (około 35 s). Grę i przeglądarkę zamyka się zwykłym sposobem: zamknięcie okna, Alt+F4, Cmd+Q.

| Klawisz | Atari |
|---|---|
| strzałki lub W A S D | joystick: lewo/prawo skręt, góra szybciej, dół wolniej; dowolny kierunek wypuszcza samolot przy moście |
| lewy/prawy Ctrl, Z, X | ogień |
| F4 lub Enter | START |
| F3 | SELECT |
| F2 | OPTION |
| Spacja | klawisz klawiatury: pauza |
| F, F11 lub Alt+Enter | pełny ekran |
| C | kolory NTSC / PAL |
| V | model kolorów Altirra / atari800 |
| O | tylko obraz gry / cała klatka z ramką |
| P | drugi komputer, NTSC / PAL, włączony od nowa (jak `-pal`; na Xbox telewizor przechodzi na 50 Hz i z powrotem) |
| L | skalowanie: sharp / nearest / linear |
| G | obszar rzeki: na GPU z tekstur / piksel po pikselu (jak `-render`) |
| F7 / F8 | zapisać stan gry / wrócić do niego (w pamięci, do wyjścia) |
| Esc | wyjście z pełnego ekranu; bez pulpitu (kmsdrm): wyjście z programu |
| kliknięcie myszą | ukrywa wskaźnik myszy, dopóki mysz się nie ruszy (przejście na pełny ekran też) |

Klawiatura steruje oboma joystickami, więc także jedna osoba może grać w grę dla dwóch. Gamepady: pierwszy to joystick 1 (i 2, dopóki nie ma drugiego), drugi to joystick 2; krzyżak lub lewy drążek, A/B/Y lub prawy spust do strzału, X = pauza, Start = START, Back = SELECT, RB / LB = F7 / F8 (zapisać stan / wrócić do niego), LT = L (skalowanie), Back i Start razem = P (drugi komputer). Lewa gałka działa według kąta wychylenia, więc pociągnięcie jej do tyłu lekko w bok tylko hamuje; do skrętu trzeba ją wychylić mocniej (55%) niż do przyspieszania czy hamowania (30%).

## Przeglądarka rzeki
```
river_view [rom] [opcje]
```
Pokazuje tryb demonstracyjny oryginału, przelot nad rzeką, który gra odtwarza, gdy nikt nie wciska START: po włączeniu ekran wypełnia się rzeką gry 1, która potem przewija się o 1 linię na klatkę; statki i helikoptery budzą się i pływają, czołgi jadą do mostów i strzelają, helikoptery wystrzeliwują rakiety (przeniesiona logika gry, `src/game*.cpp`); poniżej panel i przewijany pasek z autorami, „Press START key” i tęczowym logo Activision. Opcje są takie jak w grze: `rom`, `-os`, `-seed`, `-bridge` (przeglądarka najpierw dolatuje do niego od początku rzeki, samą rzeką, dla 9999 to kilka sekund, i pokazuje go tak, jak wyglądałby w locie; wstecz można oglądać aż do początku), `-random`, `-pal`, `-colours`, `-palette`, `-border`, `-filter`, `-render`, `-renderer`, `-fullscreen`; oraz własna `-sound` (`-m`): tryb demonstracyjny z dźwiękiem (zob. M). `-stats` jak w grze. Tempo przeglądarki jest takie jak gry: przy x1 każda klatka zostaje na ekranie tak samo długo.

Litery i cyfry 1–9 pochodzą z czcionki systemu, której nie ma w kartridżu. Port ma wbudowaną czcionkę AltirraOS: wolnego zamiennika systemu dostarczanego z atari800 (licencja: kopiowanie i modyfikacja dozwolone z zachowaniem informacji o prawach autorskich, zob. `src/os_font.cpp`); z nią powstały też ślady wzorcowe. `-os plik` bierze czcionkę systemu samego Atari z obrazu ROM systemu (10 KB lub 16 KB) albo z pliku czcionki 1 KB.

| Klawisz | Działanie |
|---|---|
| Spacja | pauza |
| Góra / Dół | szybciej / wolniej, przez zatrzymanie aż do lotu wstecz (x1/4 do x16 w obie strony) |
| kółko myszy, PgUp / PgDn | przewijanie rzeki ręcznie, o ekran |
| Backspace | powrót do najnowszej linii z normalną prędkością |
| B / Shift+B | następny / poprzedni most |
| Alt+B / Alt+Shift+B | 10 mostów naprzód / wstecz |
| Ctrl+B / Ctrl+Shift+B | 100 mostów naprzód / wstecz |
| Home | do mostu 1, na początek rzeki |
| F1 / F2 / F3 | test dźwięku: wybuch / strzał / dźwięk punktów przez sterownik dźwięku gry (sam tryb demonstracyjny jest cichy, jak w oryginale) |
| F | pełny ekran |
| C | kolory NTSC / PAL |
| V | model kolorów Altirra / atari800 |
| O | tylko obraz gry / cała klatka z ramką |
| L | skalowanie: sharp / nearest / linear |
| G | obszar rzeki: na GPU z tekstur / piksel po pikselu (jak `-render`) |
| M | dźwięk wł. / wył.: pociski czołgów, rakiety helikopterów i silnik samolotu, jak w grze (nie z oryginału, gdzie tryb demonstracyjny jest cichy); przy ruchu naprzód z każdą prędkością, silnik idzie za nią jak w samolocie, który przyspiesza lub zwalnia; wstecz dźwięk leci od tyłu, jak przewijana taśma |
| Esc | wyjście z pełnego ekranu; bez pulpitu (kmsdrm): wyjście z programu |
| kliknięcie myszą | ukrywa wskaźnik myszy, dopóki mysz się nie ruszy (przejście na pełny ekran też) |

W porównaniu z ekranami oryginału (tryb demonstracyjny, klatki 1000–2300, z wartościami RANDOM oryginału): obszar rzeki i panel zgadzają się piksel w piksel, przewijany pasek także, poza skrajnymi kolumnami (na lewo od 24, na prawo od 359), gdzie emulator inaczej obsługuje płynne przewijanie przy krawędzi.

To, który obiekt kiedy się budzi, rozstrzyga rejestr RANDOM układu POKEY, sprzętowy licznik odczytywany w chwili zależnej od taktowania całego komputera. Port modeluje ten licznik (`src/pokey_random.h`) i uruchamia go od zegara, tak jak prawdziwy komputer uruchamia go przy włączeniu, więc każde uruchomienie jest inne, jak na prawdziwym sprzęcie; `-random N` powtarza przebieg.

## Zawartość
| Plik | Co |
|---|---|
| `src/rom.h` | obraz kartridża i nazwane funkcje dostępu do każdej tablicy, którą port z niego czyta (kształty, kolory, punkty, tablice generatora, tekst panelu...); typy obiektów |
| `src/fixed.h` | małe typy liczbowe gry, trzymane tak jak w oryginale: bajty z zawijaniem, bajt części ułamkowej, którego przeniesienie przesuwa całość, liczniki BCD (`Bcd<N>`); sprawdza je `tools/fixed_check.cpp` |
| `src/river_gen.h/.cpp` | generator rzeki: `RiverGen::startGame(n)`, potem `nextLine(line, shores, obstacle)` — jedna linia ekranu na wywołanie; o obiektach wie tylko, gdzie jest ten, który właśnie wchodzi u góry (`BankObstacle`) |
| `src/objects.h/.cpp` | obiekty: `Objects` trzyma 11 slotów, czołg, jego pocisk i rakietę helikoptera i rozstawia nowe obiekty w miarę napływu rzeki (`afterLine`); klasa na każdy rodzaj zachowania (`Jet`, `Helicopter`, `Balloon`, `Ship`, `Bridge`, `FuelDepot`, `Explosion`) animuje je i porusza |
| `src/tank.h/.cpp` | czołg na drodze przy brzegu, jego pocisk i rakieta helikoptera, z ich ruchem |
| `src/world.h/.cpp` | `World`: rzeka i obiekty razem, linia po linii; `World::State` to to, co zachowują o nich zapisy stanu |
| `src/river.h/.cpp` | rzeka na ekranie: jej linie, brzegi każdej linii (gdzie jest jej brzeg i woda, zapisywane przez generator: na nie patrzą kolizje), ozdoby na jej brzegach, każda osobnym obiektem (`Decoration`: gdzie, która bitmapa, od której linii); `lineBytes()` rysuje linię tak, jak ma ją pamięć ekranu oryginału; `topLineMatchesRam` porównuje górną linię z oryginałem |
| `src/river_draw.h/.cpp` | rysowanie linii tak jak na ekranie: odcienie brzegu, drogi przy mostach, sprite'y obiektów (`drawScreenLine`) |
| `src/plane.h`, `src/bullet.h` | samolot (sterowanie, prędkość, paliwo, stan) i jego pocisk |
| `src/match.h/.cpp` | partia: numer gry, czyja kolej, punkty, mosty i życia obu graczy, rekordy; naliczanie punktów i premiowe samoloty; ich wyświetlanie na panelu |
| `src/players.h`, `src/panel.h` | punkty, mosty i życia drugiego gracza, rekordy z bajtami kontrolnymi; 60 znaków panelu stanu |
| `src/sound.h/.cpp` | dźwięki, o które prosi gra, i sterownik, który je gra (VBI B2A5–B3D8) |
| `src/palette.h/.cpp` | kolory Atari komputerów NTSC i PAL (`atariRgb`): modele Altirra i atari800 |
| `src/game.h`, `src/game*.cpp` | gra: pętla główna i VBI oryginału klatka po klatce — tryb demonstracyjny, klawisze konsoli, samolot, paliwo, kolizje, wybuchy, punkty, życia, gracze, śmierć i restart, koniec gry, rekordy; zawiera części wymienione wyżej |
| `src/console.h/.cpp` | tryby i liczniki konsoli: licznik klatek, tryb demonstracyjny i jego zegar, czas bez wejścia (ekran gaśnie), pauza, powtarzanie SELECT |
| `src/display.cpp` | rzeczna część wyświetlania: każdy obiekt na wysokości swojego slotu, kolizje jako zwykła geometria (bez przerwania listy wyświetlania, zob. [docs/DLI_REMOVAL.pl.md](../docs/DLI_REMOVAL.pl.md)), obraz obszaru rzeki |
| `src/pokey_random.h` | licznik RANDOM układu POKEY |
| `src/pokey_sound.h/.cpp` | dźwięk POKEY: cztery kanały, dzielniki i liczniki szumu, generowane takt po takcie |
| `src/status_bar.h/.cpp` | panel i przewijany pasek: zestawy znaków, panel, krok przewijania, rysowanie |
| `src/os_font.h/.cpp` | czcionka systemu: wbudowana AltirraOS albo wczytana z ROM systemu |
| `src/ram_map.h`, `src/ram_map.cpp`, `src/game_ram.cpp` | adresy RAM oryginału dla bajtów gry: każda klasa wymienia swoje (`mapRam`), `RamMap` je wczytuje, zapisuje i porównuje (do weryfikacji) |
| `game/river_raid.cpp` | gra (SDL3): obraz, dźwięk, klawiatura i gamepady |
| `viewer/river_view.cpp` | przeglądarka rzeki (SDL3), zob. wyżej |
| `sdl/host.h`, `host_sdl3.cpp`, `host_sdl2.cpp` | okno, obraz, dźwięk, klawiatura i gamepady dla gry i przeglądarki, na SDL3 lub SDL2; ukrywanie wskaźnika myszy |
| `tools/river_map.cpp` | generuje rzekę i zapisuje PNG tak, jak pokazuje ją gra: `river_map <rom> <gra 1..8> <linii> out.png [-pal] [-flat]` (`-flat`: tylko bitmapa, stałe kolory) |
| `tools/river_dump.cpp` | zapisuje wygenerowaną rzekę jako tekst (kolor każdego punktu, postawione obiekty) dla `tools/doc_figures.py`, który rysuje obrazki w [docs/HOW_IT_WORKS.pl.md](../docs/HOW_IT_WORKS.pl.md): `python tools/doc_figures.py rom/River_Raid.rom` (wymaga matplotlib) |
| `tools/sound_check.cpp` | porównuje sterownik dźwięku z zapisami oryginału do POKEY (`rr_oracle -vbi`) |
| `tools/sound_render.cpp` | renderuje dziennik zapisów do POKEY do WAV za pomocą POKEY portu, do porównania z dźwiękiem emulatora (`rr_oracle -wav`) |
| `tools/game_check.cpp` | porównuje grę ze śladem RAM oryginału klatka po klatce, z jego wejściem i wartościami RANDOM (i obszar rzeki z jego ekranami) |
| `tools/status_check.cpp` | porównuje panel i przewijany pasek z pełnymi ekranami oryginału (`rr_oracle -screens A:B -ram A:B`) |
| `tools/render_check.cpp` | porównuje rysowanie z ekranem oryginału (`oracle/rr_oracle -ghost -strip 20`) |
| `tools/terrain_check.cpp` | porównanie ze śladem wzorcowym (`oracle/rr_oracle -ram A:B`) |
| `tools/equivalence/` | sprawdzanie refaktoryzacji: starszy commit portu wobec kopii roboczej, klatka po klatce (zob. Kod) |
| `tools/game_trace.cpp`, `tools/trace/` | linia na klatkę o tym, co robi gra, jej własnymi nazwami; `tools/trace/compare.sh` odtwarza 17 przebiegów i porównuje je klatka po klatce z commitem wzorcowym (`-quick`: 5 z nich) — sprawdzenie zmian, które nie powinny zmieniać gry (zob. Kod) |
| `tools/display_bench.cpp` | uruchamia grę na wiele klatek z autopilotem (pomiar czasu, długie przebiegi) |
| `tools/fixed_check.cpp` | sprawdza typy liczbowe z `src/fixed.h` dla każdego wejścia wobec kodu, który zastąpiły |

Generator czyta tablice i grafikę z ROM-u użytkownika (`rom/River_Raid.rom`); w kodzie nie ma danych gry.

## Kod
Port jest napisany tak, by dało się go czytać bez listingu oryginału pod ręką:
- gra składa się z obiektów, które trzymają własny stan i wiedzą, co robią: samolot, jego pocisk, rzeka (`RiverGen`), obiekty na niej (`Objects`, klasa na każdy rodzaj zachowania), czołg, jego pocisk i rakieta, gracze, panel, dźwięki; `World` prowadzi rzekę i jej obiekty linia po linii, `Game` trzyma wszystko i wykonuje klatkę tak jak oryginał ([docs/OOP.pl.md](../docs/OOP.pl.md): jak kod do tego doszedł);
- pola, funkcje i stałe są nazwane według znaczenia (`plane.state`, `shell.timer`, `enteringSlot`, `positionObject`, `kFacingLeft`); komentarz każdego pola podaje jego adres w RAM oryginału, a każdej funkcji — adresy kodu, z którego pochodzi, więc listing (`disasm/`) i ślady nadal łatwo zestawić; każda klasa wymienia też swoje bajty z adresami (`mapRam`), więc stan można porównać z RAM oryginału;
- tablice kartridża są czytane przez nazwane funkcje w `src/rom.h` (`rom.points(type)`, `rom.objectHeight(type)`, `rom.shellRise(t)`...), a nie po adresie;
- wartości pozostają 8-bitowe z zawijaniem tam, gdzie takie są w oryginale (`lo()`), bo pozycje zawijają się wokół ekranu; tam, gdzie oryginał przenosi flagę przeniesienia 6502 z jednej sumy do następnej, mówią to wprost `addWithCarry`/`subtractWithBorrow`; liczniki BCD (`Bcd<N>`, `src/fixed.h`) dodają tak, jak dodaje 6502 w trybie dziesiętnym, a liczb zmiennoprzecinkowych nie ma;
- wyświetlanie nie ma przerwania listy wyświetlania: każdy obiekt stoi na wysokości swojego slotu, a kolizje to zwykła geometria (`display.cpp`); gra różni się od oryginału w 0,01–0,25% klatek — dotknięciem, które oryginał widzi klatkę później albo wcale; wybuch nie jest testowany przeciw samolotowi i pociskom (w oryginale wybuch niżej przepuszczał samolot przez wroga), a krawędź obiektu tylko w klatkach, w których gra ją czyta ([docs/DLI_REMOVAL.pl.md](../docs/DLI_REMOVAL.pl.md)).

Zmiany, które nie powinny zmieniać zachowania, sprawdza `tools/equivalence`: buduje starszy commit (od 06ffc73) obok kopii roboczej i uruchamia obie wersje na 150 000 liniach rzeki każdej gry (NTSC i PAL), na losowej grze od włączenia i od 194 stanów ze śladów oryginału, porównując po każdym kroku cały stan, ekran i rejestry dźwięku. Tak sprawdzono zmianę nazw i przebudowę generatora, gry i wyświetlania (0 różnic), a także wszystkimi sprawdzeniami poniżej.

```
port/tools/equivalence/build.sh 06ffc73
port/build/eq/eq
```

Obiektowe przepisanie (gałąź `oop`) sprawdza `tools/trace/compare.sh`: `game_trace` pisze linię na klatkę o tym, co robi gra (samolot, jego pocisk, czołg, jego pocisk, rakieta, sloty, punkty, życia, rzeka, rejestry dźwięku i skrót obrazu), własnymi nazwami gry, więc można porównać wersje portu, które trzymają stan inaczej. Skrypt odtwarza 17 przebiegów (NTSC i PAL, jeden i dwóch graczy, tryb demonstracyjny, rozbicia i końce gry, autopilot latający nad brzegami) i porównuje je klatka po klatce z commitem wzorcowym z `tools/trace/REFERENCE`; `-quick` odtwarza 5 z nich. Każdy krok przepisywania dał te same przebiegi co `dli_removed`.

```
port/tools/trace/compare.sh -quick rom/River_Raid.rom
```

## Jak działa generator
Każde wywołanie `World::nextLine()` tworzy nową górną linię ekranu:
1. `countLines`: liczenie linii (blok to 32 linie, odcinek 2 bloki, 16 odcinków do mostu), krok LFSR, nowa docelowa szerokość na początku odcinka (`chooseSectionWidth`: wyspy otwierają się i zamykają);
2. `changeIsland`: wyspa i szerokość wody płynnie zmierzają do celu;
3. `moveBank`: losowe błądzenie brzegu, zawracanie na granicach i przed nowym obiektem (`bankWouldHitObject`);
4. `startDecoration`: dom lub góra na brzegu;
5. `drawLine`: brzegi linii (z jej wypełnień i kawałków skraju z tablicy pod `$B800`) i to, który wiersz której ozdoby na niej leży; rzeka robi z każdej ozdoby obiekt (`River::decorations`), a `lineBytes()` składa z nich 48 bajtów linii;
6. potem obiekty (`Objects::afterLine`): sloty przesuwają się o linię w dół, a co 16 linii stawiany jest nowy obiekt (`chooseEnemy`, `positionObject`, `placeTank`). Sam generator wie o obiektach tylko, gdzie jest najnowszy z nich (`BankObstacle`), który omija krok 3.

Generowanie nie zależy ani od gracza, ani od `RANDOM`. Sprawdzono to na przebiegu wzorcowym: różne ziarna POKEY, a także przebieg bota wobec lotu bez wejścia, dają ten sam stan w każdej linii.

## Weryfikacja
Sprawdzenia wobec oryginału poniżej wykonano w dokładnym porcie (tag `dli_exact`, do grudnia 2026 gałąź `main`), którego wyświetlanie wykonuje przerwanie listy wyświetlania oryginału. Ta gałąź gra tak jak `dli_removed` (`tools/trace/compare.sh`), poza kilkoma kolizjami liczonymi tylko tam, gdzie gra je czyta; obie różnią się od oryginału tylko kolizjami ([docs/DLI_REMOVAL.pl.md](../docs/DLI_REMOVAL.pl.md)).

- Od stanu wzorcowego: 119 758 linii całej rzeki (120 000 klatek), 0 różnic w stanie i w liniach bitmapy.
- Od zera (`startGame(1)`, bez emulatora): po 165 liniach wypełniających ekran stan zgadza się z oryginałem, potem 29 757 linii bez różnic.
- Gra bota ze zniszczonymi mostami i efektem błysku: różnice tylko w klatkach odrodzenia. Pochodzą z kodu restartu, jeszcze nieprzeniesionego.
- Sprawdzenie wyłapuje wprowadzone błędy: każde z czterech celowych uszkodzeń (warunek błądzenia, szerokość wody, rysowanie, kolor wypełnienia) dało różnice.

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/ghost_film.txt 30001 out -ghost -ram 0:30000
port/build/terrain_check rom/River_Raid.rom out/ram.bin 0 240 29760 5 -fresh 1 145
```

Rysowanie: w każdej klatce, w której nowa linia wchodzi w linię ekranu 20, linia oryginału jest porównywana z `drawScreenLine()` linii z generatora C++ (uruchomionego od zera).
- Z obiektami tam, gdzie postawił je generator: 96,8% linii identycznych w 29 000 klatek (95,3% w 120 000). Pozostałe różnią się tam, gdzie gra przesunęła obiekt.
- Z pozycjami obiektów wziętymi z działającej gry (`-ram`, x slotu, flagi, rodzaj): 98,1% identycznych; każda pozostała linia różni się tylko wtedy, gdy aktywny jest czołg na drodze (`$38`), którego rysuje logika gry. 0 niewyjaśnionych linii na 29 600.

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/ghost_film.txt 30001 out -ghost -strip 20 -ram 0:30000
port/build/render_check rom/River_Raid.rom out/strip.bin out/frames.csv -ram out/ram.bin
```
Panel i przewijany pasek: zestawy znaków zbudowane z czcionki systemu i kartridża są równe RAM-owi oryginału, stan przewijania ($3FB3/$26/$27) zgadza się w każdej klatce, a narysowane linie 180–239 są identyczne we wszystkich 1299 klatkach, poza skrajnymi kolumnami paska (zob. Przeglądarka rzeki).

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/attract_idle.txt 2300 out -screens 1000:2299 -ram 1000:2299
port/build/status_check rom/River_Raid.rom out/screens.bin out/ram.bin
```
Klatka gry w trybie demonstracyjnym (`game_check`): uruchomiony od stanu po włączeniu (`Game::startAttract`) i z wartościami RANDOM oryginału port przechodzi 19 900 klatek (do mostu 20) bez żadnej różnicy wobec RAM-u oryginału w żadnym porównywanym bajcie: stan generatora, sloty obiektów (pozycja, kierunek, rodzaj, bit kolizji), czołg, jego pocisk, rakieta helikoptera, wyniki kolizji, pamięć player-missile, linie rzeki na ekranie. Narysowany z tego obszar rzeki jest równy ekranom oryginału we wszystkich 1299 porównanych klatkach.

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/attract_idle.txt 20000 out -strip 20
port/build/game_check rom/River_Raid.rom out/ram.bin out/random.log 38 19900 -attract
```

Gra z graczem (`game_check` na przebiegach z wejściem). Od stanu trybu demonstracyjnego port dostaje wejście i wartości RANDOM oryginału i dalej działa sam, nigdy nie jest przeładowywany; w każdej klatce jego RAM jest porównywany z RAM-em oryginału (generator, sloty, samolot, paliwo, pocisk, kolizje, punkty, życia, obaj gracze, rekordy i ich bajty kontrolne, panel, przewijany pasek, pamięć player-missile, linie ekranu):
- gra bota dla jednego gracza (`start_only.txt -bot -seed 3`, 8 950 klatek: tryb demonstracyjny, START, 4 samoloty, mosty, śmierci i restarty, koniec gry, znowu tryb demonstracyjny): identyczna w każdej porównanej klatce;
- gra dla dwóch z SELECT i klawiszem pauzy (`two_players.txt`, do końca gry w klatce 3 007): identyczna do końca gry (jedna klatka, zob. niżej);
- obszar rzeki narysowany przez port (samolot, pocisk, wrogowie, wybuchy, czołg, pociski) jest równy ekranom oryginału we wszystkich 1 565 porównanych klatkach gry bota.

Komputer PAL (`rr_oracle -pal`, `game_check -pal`): te same sprawdzenia na przebiegach oryginału jako Atari PAL: tryb demonstracyjny (2 974 klatki), gra bota do końca gry (5 974), gra dwóch graczy (7 774), obszar rzeki na ekranach (2 546 klatek), sterownik dźwięku (2 991) oraz panel i przewijany wiersz (1 299): brak różnic. Tak też ustalono, co klatka PAL zmienia poza listą wyświetlania: przy 312 liniach procesor ma w klatce więcej czasu, więc włączenie dochodzi do trybu demonstracyjnego w klatce 25 zamiast 38, a sub $B0F1 czyści pamięć w 8 klatek zamiast 13; a ponieważ przerwanie wyświetlania na panelu kończy się 12 linii później, przy końcu gry VBI przychodzi przed sub $B21A.

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/start_only.txt 6000 out -pal -bot
port/build/game_check rom/River_Raid.rom out/ram.bin out/random.log 25 5974 -attract -pal
```

Gdzie wynik oryginału zależy od taktów procesora:
- DLI (`display.cpp` w tagu `dli_exact`) działa z liczeniem taktów tak, jak emulator wzorcowy rozkłada linię skanowania: na początku pobrania player/missile i listy wyświetlania, procesor do taktu 28, potem rysowana jest cała linia (wraz z kolizjami), potem pobrania danych ekranu, WSYNC na takcie 106. Wiadomo więc, czy odczyt rejestru kolizji widzi już bieżącą linię: pocisk dotykający obiektu tylko w linii odczytu liczy się na moście (ta ścieżka czyta po takcie 28), a gdzie indziej nie, jak w oryginale.
- Migawka RAM-u jest robiona na końcu klatki; zwykle pętla główna oryginału czeka wtedy na następną klatkę (AE99–AE9E). Zaraz po starcie gry, gdy rzeka jest wypełniana na nowo po 2 linie na klatkę, czasem wciąż rysuje drugą linię (1 klatka na wypełnienie). `game_check` zgłasza takie klatki osobno i ich nie porównuje; następna klatka jest znowu identyczna.
- Nie zamodelowane: koniec gry. Logika gry w pętli głównej zaczyna się w linii 160 i dzieli procesor z DLI i VBI (linia 248). W klatce końca gry sprawdzenie rekordu i jego bajty kontrolne (sub $B261, $B298) zajmują tysiące taktów, więc `sub_B21A` ustawia licznik klatek na $FF przed VBI, po nim albo (gra dla dwóch) dopiero w następnej klatce, zależnie od taktów wszystkiego przed nim w tej klatce. Port robi to przed VBI; wtedy licznik klatek może różnić się o jeden, co przesuwa następny tryb demonstracyjny o klatkę. Odtworzenie tego wymagałoby liczby taktów całej pętli głównej w tej klatce (wraz z obsługą przerwań systemu).

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/start_only.txt 9000 out -bot -seed 3
port/build/game_check rom/River_Raid.rom out/ram.bin out/random.log 38 8950 -attract
```

Dźwięk. Sterownik dźwięku (VBI B2A5–B3D8, `Game::soundDriver`) uruchomiono na RAM-ie, jaki miał oryginał na początku każdego VBI gry bota (2989 klatek, 2199 z dźwiękiem: silnik, ostrzeżenie o paliwie, wybuchy, strzały, punkty, pocisk czołgu): każda wartość AUDF/AUDC jest równa temu, co zapisał oryginał. Model POKEY (`src/pokey_sound.cpp`) porównano z dźwiękiem atari800 dla tych samych zapisów do rejestrów: ta sama głośność w czasie (korelacja obwiedni 0,95), te same czyste tony na tej samej wysokości, szum o tym samym kształcie widma (kosinus wygładzonych widm 0,94); wzór szumu próbka po próbce się różni, bo zależy od tego, gdzie akurat są liczniki szumu.

```
oracle/rr_oracle rom/River_Raid.rom oracle/scripts/start_only.txt 3000 out -bot -wav -vbi
port/build/sound_check rom/River_Raid.rom out/vbi.bin out/pokey.log out/random.log
port/build/sound_render out/pokey.log port.wav
```

Dwa sposoby rysowania obszaru rzeki (`-render`) porównuje się piksel po pikselu: `river_raid -check_render N[:start@F]` gra N klatek (z `start@F` gra zaczęta w klatce F, z przytrzymanym „w górę” i ogniem), `river_view -check_render N` pokazuje N klatek trybu demonstracyjnego (co 97. to chwila z przeszłości); każda klatka jest rysowana na oba sposoby, różniące się klatki są wypisywane, a kod wyjścia to 1, jeśli takie są. 0 różnic w przebiegach po 3000–15 000 klatek: NTSC i PAL, oba modele kolorów, `-bridge 60`, inne rzeki; programy w Rust tak samo. Porównywany jest cały obraz, razem z panelem, przewijanym napisem i ekranem po włączeniu.

## Jeszcze nie zrobione
- Samo włączenie (A000–A17C: pierwsze 38 klatek przed trybem demonstracyjnym) jest rysowane jako pusty ekran; `Game::powerOn` nie jest jeszcze dokładny.
- Kolory idą za modelami wyjścia GTIA z emulatorów (domyślnie Altirra, atari800 pod V; oba sprawdzone bajt w bajt z kodem palety samych emulatorów przy ich ustawieniach domyślnych, atari800 rozciągnięty z poziomów wideo 16–235 do 0–255), a nie za paletą zmierzoną na prawdziwym telewizorze; to, jak jasno wygląda obraz, zależy od ustawień telewizora w tym samym stopniu co od komputera.
