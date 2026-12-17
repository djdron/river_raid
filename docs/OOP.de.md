# Die objektorientierte Neufassung (Branch `oop`)

[English](OOP.md) | [Русский](OOP.ru.md) | [Українська](OOP.uk.md) | Deutsch | [Polski](OOP.pl.md) | [Italiano](OOP.it.md) | [Español](OOP.es.md) | [中文](OOP.zh.md) | [日本語](OOP.ja.md)

Branch `oop`, von `dli_removed`. Das Ziel: das Spiel der Portierung als Objekte mit Namen (der
Fluss, das Flugzeug, sein Geschoss, der Panzer und seine Granate, die Rakete des Hubschraubers,
die Schiffe, Hubschrauber, Jets, Ballons, Tanklager, Brücken und Explosionen in ihren Slots, die
Spieler und die Statusleiste, der Ton) statt des nach Adressen angelegten RAM des Originals,
wobei das Spiel so spielt wie in `dli_removed`, Bild für Bild und Bit für Bit, bis auf einige
Kollisionen, die nur dort gerechnet werden, wo das Spiel sie liest (Schritt 31). Die ZX
Spectrum-Portierungen folgen `main` (darin `oop` gemergt) und werden dagegen geprüft; `oop` ist eine Neufassung
desselben Spiels, kein neues.

## Die Regeln

- **Dasselbe Spiel.** In jedem Bild derselbe Zustand, dieselben Soundregister, dasselbe Bild wie
  beim Commit aus `REFERENCE` (bis Schritt 31 `dli_removed`). Kein float: Positionen,
  Geschwindigkeiten, Treibstoff und Zeitgeber bleiben Bytes mit Überlauf, mit ihren
  Bruchteil-Bytes; Punkte, Brücken und Highscores bleiben BCD. Die Eigenheiten bleiben auch: die
  Reihenfolge der Dinge in einem Bild, die Slots und ihre Reihenfolge, ein Objekt, das sich in
  ein anderes verwandelt, wie oft und wann RANDOM gelesen wird, die Reset-Bilder, der Wechsel
  der zwei Spieler.
- **Nach jedem Schritt geprüft** mit `tools/trace/compare.sh` (unten): alle Läufe gleich, sonst
  ist der Schritt nicht fertig.
- **Eins nach dem anderen**, jedes ein eigener Commit: Ein neuer Typ oder eine neue Klasse
  umhüllt zuerst den Zustand, wie er ist, dann zieht der Code hinein, dann geht der alte Zustand.
- **Das RAM des Originals bleibt erreichbar**: `saveToRam` / `loadFromRam` / `diffWithRam`
  (`ram_map.h`, `game_ram.cpp`) behalten das Layout des Originals, für `game_check` und für die
  Prüfungen der ZX-Portierungen (`nxcheck`, `tscheck`, `pncheck`), was auch immer die Klassen innen halten.

## Die Prüfungen

`port/tools/game_trace` schreibt pro Bild eine Zeile darüber, was das Spiel tut, mit Namen: das
Flugzeug, das Geschoss, der Panzer, die Granate, die Rakete, jeder Slot, Punkte, Leben, der
andere Spieler, Highscores, der Flussgenerator, die Soundregister, die Kollisionsergebnisse und
ein Hash des Bilds (Fluss und Statusleiste). Es spielt mit dem Autopiloten von `display_bench`;
ohne `-ghost` stürzt das Flugzeug ab und geht ihm der Treibstoff aus, sodass Leben,
Wiedereinstiege und Spielenden in den Läufen vorkommen.

`port/tools/trace/runs.txt` listet 17 Läufe auf, 700 000 Bilder: den Demo-Modus, die Spiele 1–8
auf NTSC und PAL, zwei Spieler, `-wild` (zufällig gesteuert, auch über die Ufer), lange
`-ghost`-Läufe ab den Brücken 60 und 100. `golden.txt` enthält den Hash der Zeilen jedes Laufs,
wie der Commit aus `REFERENCE` ihn spielt (`3369475`, Schritt 31; bis dahin der von
`dli_removed`, `73f661d`).

```
port/tools/trace/compare.sh <rom> [build dir] [runs...]
```

spielt sie (~2 Minuten) und vergleicht. Bei einem Unterschied baut es den Commit aus `REFERENCE`
in einem temporären Worktree, spielt den Lauf auch dort und gibt das erste abweichende Bild aus,
beide Zeilen. `tools/fixed_check` prüft die Zahlentypen (unten) für jede Eingabe gegen den Code,
den sie ersetzen.

## Erledigt

1. `game_trace`, die Läufe, die Referenz.
2. `PokeyRandom` ohne seine ~1 MB Tabellen: Ein Sprung des Zählers um n Takte ist linear über
   GF(2), also wird er aus 17 Abbildungen zusammengesetzt (2^k Schritte, 1,2 KB), und die
   Längen, die das Spiel benutzt, werden als Abbildungen gehalten, die 4 Bits auf einmal lesen,
   wie in den ZX-Spectrum-Portierungen (5 Tabellenzugriffe pro Lesen). Gegen die alte Klasse an
   6 Millionen Lesevorgängen geprüft.
3. Die Anzeige nur als Geometrie: Die Modelle des DLI (`displayBeam`, `displaySimple`, die
   `RR_DISPLAY`-Modi, `RR_GEOMCHECK`, die Klasse `Beam`, die Schalter der Experimente) sind aus
   diesem Branch entfernt; sie bleiben in `dli_removal`. `display.cpp`: 276 Zeilen statt 1331.
4. `src/fixed.h`: `Fixed8` (ein Byte und sein Bruchteil-Byte, Addieren / Subtrahieren mit
   Übertrag), `Bcd<N>` (BCD-Zähler: Addieren mit Übertrag nach oben, der Vergleich des
   Originals), `addBcd`.
5. Das Geschoss (`bullet.h`) und das Flugzeug (`plane.h`: Steuerung, Tempo, Treibstoff) als
   eigene Typen.
6. Kein Player-Missile-Speicher: Die Zeilen der Sprites kommen aus ihrem Zustand
   (`Game::spriteRow`: jede Form aus dem ROM in ihrer Zeile, die Rakete eine Zeile, das Geschoss
   8), gezeigt ab dem Anfang jedes Bilds, bis ein Reset sie löscht. Dass sich im Original Teile
   dieses Speichers überschneiden (die Zeilen des Geschosses löschen die der Rakete), macht die
   Kopie im nächsten Bild rückgängig, bevor jemand sie liest, also ist das Spiel dasselbe.
   `saveToRam` schreibt den Speicher weiterhin so, wie das Original ihn hat.
7. Der Panzer, seine Granate und die Rakete des Hubschraubers (`tank.h`, `tank.cpp`): je eine
   Struktur, gehalten vom Fluss (sie scrollen mit ihm; ab Schritt 13 von `Objects`), mit ihren
   Bewegungen (`Tank::drive`, `Shell::move`, `Missile::move`).
8. Die Objekte in den Slots (`objects.h`, `objects.cpp`): eine Klasse je Art von Verhalten
   (`Explosion`, `Jet`, `Helicopter`, `Balloon`, `Ship`, `Bridge`, `FuelDepot`). Ein Slot hält
   die Bytes des Originals; seine Art ist zugleich sein Animationsbild und ändert sich bei einem
   Treffer, also liefert `objectKind(kind)` in jedem Bild das Objekt der Klasse, die weiß, was
   diese Art tut: ihre Animation, ihre Bewegung (der Jet über den Bildschirm; Hubschrauber,
   Ballons und Schiffe hin und her, sobald sie geweckt sind, mit Umkehr am Rand), ob die Anzeige
   sie gegen den Rand prüft.
9. Die Spieler (`players.h`): `PlayerData` (der andere Spieler) mit `Bcd<2>`-Brücken und
   `Bcd<3>`-Punkten, dieselben Typen für den aktiven Spieler, `HighScores` (die Tabelle und ihre
   Prüfbytes); die Statusleiste (`panel.h`): ihre 60 Zeichen mit `print` (BCD-Ziffern),
   `showLives`, `markPlayers`, `showGameNumber`.
10. Der Ton (`sound.h`, `sound.cpp`): `Sounds` hält, was das Spiel anfordert (den Startpiep, den
    Ereignis-Ton und seine Dauer, Explosion, Schuss, Bonus, Rakete, die fallende Tonhöhe nach
    einem Absturz), und sein `drive()` ist der Treiber (B2A5–B3D8), dem das Flugzeug, die Pause,
    der Demo-Modus und die Granate über einen `SoundContext` gegeben werden; `PokeyRegs` ist auch
    dorthin gezogen.
11. Der Fluss auf dem Bildschirm (`river.h`, `river.cpp`): seine Zeilen, dieselben ohne
    Verzierung, ihre Abschnitte, die Adresse der obersten Zeile im Bildschirmspeicher des
    Originals und die Zustände des Generators für kleine Spielstände; `push()` fügt die nächste
    Zeile des Generators hinzu, `rebuild()` erzeugt sie neu, wenn ein Zustand geladen wird. (Ab
    Schritt 29: eine Zeile ist ihre Ufer, die Verzierungen sind eigene Objekte, und einen
    Bildschirmspeicher gibt es nicht.)
12. Kein `GameState`: Seine Felder sind die eigenen Member von `Game` (`eachState()` zählt sie
    zum Speichern, Laden und Zurücksetzen auf).
13. Der Fluss getrennt von den Objekten (`world.h`, `world.cpp`): `RiverGen` erzeugt nur den
    Fluss (`RiverState`: Ufer, Inseln, Abschnitte, das LFSR); die Slots, der Panzer, seine
    Granate und die Rakete sind `Objects`, das nach jeder Zeile die neuen Objekte setzt
    (`afterLine`, $ABE1–$AE93) und dem Generator sagt, wo das gerade hereinkommende Objekt ist
    (`BankObstacle`), damit das Ufer ihm ausweicht. `World` hält beides und lässt es Zeile für
    Zeile laufen; sein `State` ist, was die Spielstände und die Zeilenzustände des Flusses
    behalten.
14. Der RAM-Export aus den Klassen (`ram_map.h`, `ram_map.cpp`): Jede Klasse listet ihre Bytes
    mit ihren Adressen in ihrem `mapRam(RamMap &)` auf (das Flugzeug, das Geschoss, die Töne,
    die Kollisionen, die Spieler, die Highscores, die Statusleiste, die Laufschrift, der Fluss,
    die Slots, der Panzer, seine Granate und die Rakete, die oberste Bildschirmzeile); `World`
    und `Game` fügen die Listen zusammen, und `RamMap` lädt, schreibt und vergleicht sie. Was
    berechnet statt gehalten wird (der Player-Missile-Speicher, die Bildschirmzeilen aus der
    Display-List), bleibt in `game_ram.cpp` und `River`. Ab Schritt 29 wird die oberste Zeile
    des Bildschirms nicht exportiert: `topLineMatchesRam` vergleicht sie, gezeichnet, mit der
    des Originals.
15. Die Dokumente: die Dateitabellen der READMEs und ihre Teile zu Code, Generator und
    Überprüfung, HANDOFF (der Branch), NOTES (Spielstände), HOW_IT_WORKS (die Kollisionen), in
    allen Sprachen; die Kommentare im Quelltext, die noch vom DLI sprachen oder davon, dass der
    Fluss die Objekte hält.
16. Der Abschluss: alle 17 Läufe gleich (700 000 Bilder), auch auf einem Build mit
    AddressSanitizer, UndefinedBehaviorSanitizer und den Prüfungen der Standardbibliothek, ohne
    eine Meldung; dieses Dokument in jeder Sprache.
17. `game.cpp` nach Themen in Dateien geteilt, die Klasse unberührt: `game.cpp` (das Bild in der
    Reihenfolge des Originals), `game_plane.cpp` (das Flugzeug, Explosionen, Punkte),
    `game_players.cpp` (Spiele und Spieler, die Statusleiste), `game_reset.cpp` (Einschalten,
    Demo-Modus, neues Spiel, Reset, das nächste Flugzeug), `game_state.cpp` (Spielstände); was
    sie gemeinsam haben, steht in `game_internal.h`.
18. Die Partie (`match.h`, `match.cpp`): `Match` hält die Spielnummer, wer dran ist, Brücken,
    Punkte und Leben beider Spieler, `respawned` und die Highscores, mit `setUp` (sub $AF80),
    `selectNext`, `swapPlayers` (bekommt den Zustand des Flusses: Level und Neustartpunkt
    wechseln auch den Spieler), `updateHighScore`, `addPoints` (A547: Punkte, das Bonusflugzeug,
    das Ende nach 999 999) und den Zahlen in der Statusleiste (im Demo-Modus nicht gezeigt, was
    `Game` ihm sagt). Seine Bytes kommen in der Reihenfolge der früheren Felder, also bleiben
    Spielstände gleich. Unterwegs gefunden: `World::State` hatte zwei Füllbytes, gespeichert mit
    dem, was gerade im Speicher stand; jetzt sind es ausdrückliche Nullbytes, und derselbe
    Zustand wird immer als dieselben Bytes gespeichert.
19. Die Felder von `Game` privat (`name_`). Außen konstante Getter (`world()`, `plane()`,
    `match()`, `pokey()`...), `output()` (was ein Bild zeigt und spielt: die Statusleiste, der
    Treibstoff, die Laufschrift, das Logo, Bildschirm aus, die Soundregister) und ein paar
    benannte Aktionen statt Schreibzugriffen auf die Felder: `setRiver`, `keepLineStates`,
    `skipState` / `setSkipState` (die Anker des Flussbetrachters), `playSound` und `stayAwake`
    (der Betrachter), `ghost` (der Geistermodus der Werkzeuge), `setPokey` (`sound_check`).
    `sound_check` lädt die Bytes, die der Treiber liest, über `mapRam`, dieselben Bytes wie
    zuvor.
20. Die Konsole (`console.h`, `console.cpp`): `Console` hält den Bildzähler, die Flags und den
    Zeitgeber des Demo-Modus, die Leerlaufzeit, die Pause, die Verzögerung von SELECT,
    `powerOnDone` und `screenOn`, mit `keys` (A19E-A1F5: Aktivität, Pause, Bildschirm aus),
    `attractTimerTick` (A2F5), `countFrame` (die Zähler des VBI, auch für `skipFrame`) und
    `selectRepeat` (A699). Wo die Reihenfolge des Bilds sie mit dem Rest mischt (ein neues
    Spiel, die Spielwahl, Spielende, der PAL-VBI vor dem Spielende), setzt `Game` die Felder
    weiter selbst. Dieselben Bytes in derselben Reihenfolge, also bleiben Spielstände gleich;
    Pause, SELECT, OPTION, START und das Ausgehen des Bildschirms wurden auf 390 000 Bildern mit
    solchen Tasten gegen den Commit davor geprüft.
21. Die Hauptschleife als benannte Schritte, in der Reihenfolge des Originals und ohne
    Umstellung: `mainLoop` ist `console_.keys` (A19E-A1F5), `wakeObject` (A1FF), `driveTank`
    (A21B), `moveObjects` (A26C), `attractTimerRunsOut` (A2F5), `readStick` (A312),
    `updatePlane` (A33F); `mainLoopEnd`, wo ein Wiedereinstieg weitergeht, ist `moveMissile`
    (A5B7), `moveShell` (A607), `consoleKeys` (A673), `scroll` (A6DE). Ein Schritt, der einen
    Reset beginnt, gibt true zurück, und die Schleife endet dort wie zuvor. Am Ende alle 17
    Läufe gleich, auch auf dem Sanitizer-Build.
22. Kleine Aufräumarbeiten. In `game.h` steht, was nur der Flussbetrachter und die Werkzeuge
    benutzen (die Teile von `frame()`, `skipFrame` und `SkipState`, `attractSound`, `playSound`,
    `stayAwake`, `ghost`, das RAM-Abbild, `setPokey`), in einem Block nach der eigenen
    Schnittstelle des Spiels; `resetState` und `eachState` sind privat. Die Toneinstellungen des
    Demo-Modus für den Betrachter sind ein `AttractSound` (sound.h). `game_internal.h` ist
    `namespace rr::game_detail` mit `inline constexpr` statt eines anonymen Namensraums in einem
    Header. Die Zahlen der Partie in der Statusleiste sind `Scoreboard` (match.h), dem Partie,
    Statusleiste und Demo-Modus einmal gegeben werden; aus `showOtherScore` wurde
    `player2Score`, mit der Erklärung, warum es die Punkte dessen druckt, der dran ist
    ($63-$65), wie sub $B068.
23. Tempo: Die Zeilen eines Objekts auf dem Bildschirm (`DrawnObject`) sind Felder fester Größe
    (höchstens $80 Zeilen) in einem Vektor, der seine Kapazität behält, statt zwei
    Byte-Vektoren, die jedes Bild für jedes Objekt neu angelegt wurden. Ein Bild reserviert
    jetzt keinen Speicher: 44 % weniger Befehle, und `display_bench` (1 000 000 Bilder) ist 8–17
    % schneller als `dli_removed`, wo es vorher 25 % langsamer war.
24. Die Zeilen des Flusses in Ringpuffern (`Recent`, river.h): die Zeilen, dieselben ohne
    Verzierung, ihre Abschnitte und die Zustände davor (je 256) nehmen eine neue Zeile auf, ohne
    die anderen zu verschieben, wo ein Vektor bei jeder Zeile alle verschob. Kein Kopieren mehr
    pro Zeile: 0,54 Mrd. Befehle für 20 000 Bilder (1,17 Mrd. vor Schritt 23), und
    `display_bench` (1 000 000 Bilder) ist 25–40 % schneller als `dli_removed`.
25. RANDOM ab dem Anfang des Bilds: `PokeyRandom` hält den Zustand des Zählers am Anfang des
    Bilds; `nextFrame()` springt ihn ein ganzes Bild weiter, und ein Lesen springt von dort an
    seine Stelle im Bild. Das sind immer dieselben drei oder vier Längen, also werden ihre
    Abbildungen (Schritt 2) einmal erstellt; vorher sprang ein Lesen vom letzten Lesen aus, das
    Spiel traf etwa 20 Längen, ein Cache für 4 Abbildungen verfehlte 11 % der Lesevorgänge, und
    jeder Fehlgriff kostete etwa 100 000 Befehle. Jetzt etwa 9 ns pro Bild (die 1-MB-Tabelle: 4
    ns), dieselben Werte wie die Tabelle bei 3,4 Millionen Lesevorgängen, und `display_bench` (1
    000 000 Bilder) braucht 2,2–2,5 s gegen 5,1–5,4 s bei `dli_removed`. Der Sprung des
    Flussbetrachters um 100 Brücken (102 000 Bilder) wird um 0,6 ms länger, bei 30 ms.
26. POKEYs Ton von Impuls zu Impuls (`pokey_sound.cpp`): Zwischen zwei Impulsen zählen die
    64-kHz-Takte die Kanäle nur herunter, und der Pegel bleibt, also springt `run` zum nächsten
    Impuls, und `count` addiert eine Strecke von Takten auf einem Pegel auf einmal statt Takt
    für Takt (die Portierung für den ZX Spectrum Next springt genauso von Impuls zu Impuls).
    Dieselben Samples wie zuvor bei 207 Millionen (die Register des Spiels und zufällige
    Schreibzugriffe bei ungewöhnlichen Abtastraten, NTSC und PAL); etwa 30 µs pro Bild statt
    85–95, vorher der größte Teil der Arbeit eines Bilds.
27. Die Kollisionsrahmen in der Breite: Der Rahmen jedes Sprites und jedes Objekts über alle
    seine Zeilen (`XBox`, die Takte vom linkesten bis zum rechtesten gesetzten Punkt) wird
    einmal pro Bild erstellt, und zwei, deren Rahmen sich nicht treffen, werden nicht Zeile für
    Zeile geprüft (die Rahmen in der Höhe gab es schon). Erster und letzter Punkt einer Zeile
    kommen aus einer Tabelle des höchsten und niedrigsten gesetzten Bits eines Bytes statt aus
    einer Schleife; die Abschnitte einer Flusszeile werden 4 Pixel auf einmal gebildet, wo ein
    Byte ganz die Farbe des Abschnitts hat, und eine Zeile gegen die Abschnitte hört hinter
    ihrem rechten Ende auf. Alle 17 Läufe gleich; `display_bench` (1 000 000 Bilder) 1,84–1,88 s
    statt 2,5–2,7. Ein Rahmen in der Breite entsteht aus den mit OR verknüpften Bits der Zeilen
    (sie haben eine Position und Breite), ein OR pro Zeile statt einer Spanne pro Zeile: Die
    erste Fassung kostete mehr, als sie sparte (0,394 Mrd. Befehle gegen 0,380 Mrd. ganz ohne
    Rahmen), jetzt 0,356 Mrd.; 1,64–1,69 s.
28. Die Ufer des Flusses direkt vom Generator: eine Zeile ist, wo ihr Ufer und ihr Wasser sind
    (`Shores`: bis zu 3 Strecken Ufer, 2 Wasser), die `drawLine` aus seinen Kantenstücken
    festhält (ein linkes Stück: Ufer bis zu seinem x, Wasser ab x + 4; ein rechtes umgekehrt;
    eine blinkende Zeile und eine kleine Insel haben kein Ufer). Die Zeilen werden nicht mehr
    ohne ihre Verzierung neu gezeichnet und Pixel für Pixel in Läufe einer Farbe zerlegt
    (`bankLines`, `Runs`, `makeRuns` entfernt). `spanTouches`: das Ufer, wenn die Spanne einer
    Zeile eine Uferstrecke überlappt, die Kante, wenn sie weder in einer Wasserstrecke noch in
    einer Uferstrecke liegt. Die ZX-Ports machen es ebenso (river_raid_zx: 4 Zahlen pro Zeile,
    8 mit einer Insel; über 27 000 Zeilen dasselbe wie die Läufe). Alle 17 Läufe gleich;
    `display_bench` etwa so schnell (1,5-1,7 s).
29. Kein Bildschirmspeicher, die Verzierungen als Objekte (`river_gen.h`, `river.h`):
    `drawLine` schreibt die 48 Bytes des Originals nicht mehr; eine Zeile ist ihre Ufer und
    welche Zeile welcher Verzierung auf ihr liegt (`Line`: `Shores`, `Decoration`, `row`), und
    der Fluss hält jede Verzierung als eigenes Objekt (`River::decorations`: ihr Byte, ihre
    Breite, Zeilen, Bitmap und die Zeile, auf der ihre erste Zeile liegt, aus dem Platz der
    Zeile in der Bitmap ausgerechnet, so dass ein aus einem Spielstand neu gemachter oder aus
    dem RAM des Originals geladener Fluss die schon begonnenen Verzierungen hat). `lineBytes()`
    zeichnet eine Zeile, wie der Bildschirmspeicher des Originals sie hat, die Zeile der
    Verzierung über ihren Ufern; das Display und die Werkzeuge zeichnen daraus. `River::top`
    und `screenTop` sind weg, und `Game::afterLine` ist eine `std::function<void()>`. Aus dem RAM des
    Originals wird nur der Zustand geladen (`loadFromRam`: die Zeilen folgen aus dem
    Generator); `diffWithRam` vergleicht nur die oberste Zeile, gezeichnet, mit der des
    Originals bei $3F04 (`topLineMatchesRam`): weicht sie ab, weicht der Zustand ab.
    `Game::drawn()` (die Zeilen jedes Objekts, wie gezeichnet) ist für die Prüfungen der
    ZX-Ports öffentlich. Dieselben Bytes auf 300 000 Zeilen, alle 17 Läufe gleich, `game_check`
    unverändert. Die ZX-Ports machen es genauso (river_raid_zx: kein Bildschirmspeicher, eine
    Zeile aus ihren Zahlen gezeichnet, die Verzierungen als Sprites).
30. Die Anzeige wie bei den ZX-Ports (`display.cpp`): ein Sprite auf der leeren Form
    (`Rom::emptyShape`, $B900: keine Granate, kein Panzer, kein Flugzeug) hat keine Zeilen, ein
    leeres Objekt (Arten 0 und 1) keine Kollisionen, also berührt keins von beiden etwas. Eine
    Zeile gegen ihre Flusszeile ist `rowTouches`, der Test von `dh_pf` und `ln_edge` der
    ZX-Ports: die Takte ihres ersten und letzten Punkts (8 Bit, nicht aufs Playfield
    beschnitten) gegen die Lücken der Zeile (`gapsOf`: die zwei des Wassers und die zwei des
    Ufers, + 32): die Kante, wenn in keiner Wasserlücke und über einer Uferlücke, das Ufer, wenn
    in keiner Uferlücke, beides (`Touch::under`), wenn in keiner Wasserlücke. Die Zeilen zweier
    Sprites treffen sich überall: nichts wird mehr aufs Playfield (Takte 32–223) beschnitten.
    Nur das Flugzeug im Geistmodus konnte es verlassen; `Game::ghost` hält es jetzt darüber (X
    33–215). Alle 17 Läufe und `game_check` gleich, außer `ghost_wild_b60` (dort flog das
    Flugzeug über das Playfield hinaus); `REFERENCE` ist jetzt dieser Commit allein.
31. Nur dort gerechnet, wo das Spiel es liest (`display.cpp`;
    [DLI_REMOVAL.de.md](DLI_REMOVAL.de.md), „Nur dort gerechnet, wo das Spiel es liest“): die
    Berührung des Rands durch den Panzer nur für den Panzer auf der Uferstraße (a8f8564); die
    Berührung eines Objekts nie über einem höherrangigen (a72ba0e); keine Kollisionen mit einer
    Explosion (a2e028b); der Rand eines Objekts nur in den Bildern, in denen `moveObjects` ihn
    liest (3369475). Die Läufe unterscheiden sich nur in diesen Bytes, bis auf einen Fall im
    Spiel: eine Explosion weiter unten auf dem Bildschirm als ein Gegner, den das Flugzeug im
    selben Bild berührte, lässt das Flugzeug nicht mehr durch ihn hindurch. `REFERENCE` ist
    jetzt 3369475, `golden.txt` seine Läufe.
32. Das Display in zwei Schritten (`display.cpp`): `collide()` (war `display()`) setzt nur die
    Objekte an das y ihrer Slots und ermittelt die Kollisionen; `drawRiver()` zeichnet den
    Flussbereich aus dem, was es hinterlässt, `objRows()` (war `drawn()`: die Zeilen jedes
    Objekts, `ObjectRows`, war `DrawnObject`). Die Zeilen jedes Objekts werden nach dem Typ
    seines eigenen Slots gefärbt (`ObjectRows::top`), beim Zeichnen geholt; die Farbe des Ufers
    für jede Rasterzeile (`scan_`, nie gelesen) ist weg. Die ZX-Ports machen es genauso
    (river_raid_zx: `collide` in beiden Frames eines Bilds, `display` nur im ersten). Die
    Bilder Frame für Frame gleich (Spiele 1 und 7 `-wild`, PAL ab Brücke 50: 180 000 Frames).
33. Die gewollten Überläufe eines Bytes so geschrieben (`lo()` in `fixed.h`, einmal statt vier
    Kopien: `game_internal.h`, `objects.cpp`, `river_gen.cpp`, `lo8` in `sound.cpp`): ein Build mit
    clangs `-fsanitize=implicit-integer-truncation,implicit-integer-sign-change` fand über alle 17
    Läufe 9 ungeschriebene Überläufe, alle gewollt: das y der Objekte über $FF beim Scrollen,
    `frameCount`, `selectDelay` 0 -> $FF, das Flag des Korridors (0 -> $FF im Abschnitt vor einer
    Brücke, Bit 7 zieht das Ufer heran), der Timer der Granate $FF -> 0 (Schuss). Jeder ist jetzt
    `x = lo(x ± 1)`, und der Build meldet nichts: von hier an zeigt ein solcher Build nur einen
    ungewollten Überlauf. Die
    ausdrücklichen `uint8_t()` einer Summe, einer Differenz oder einer Verschiebung, die Bits
    verliert, wurden ebenfalls `lo()` (30 Stellen: die Lage von Panzer, Granate und Rakete, die
    Takte der Sprites, die Reihen der Objekte, `Fixed8`, die Verschiebungen im Ton); `uint8_t()`
    bleibt, wo sich nur der Typ ändert. Alle 17 Läufe gleich.
34. Die C++-Portierung nach Rust übertragen, zum Lernen ([rust/README.de.md](../rust/README.de.md)): `rust/`, ein Cargo-Workspace mit `rr-core` (das Spiel: ein Modul je C++-Datei, unter denselben Namen), `rr-trace` (`game_trace`, dieselbe Zeile je Frame) und `river-raid` (das Desktop-Spiel auf SDL3). Die C++-Portierung bleibt die Hauptversion; `rust/check.sh` spielt die 17 Läufe mit dem Rust-`game_trace` und vergleicht sie mit `golden.txt`: alle 17 gleich wie bei der C++-Portierung, Frame für Frame. Die Farben (`palette.rs`) sind dieselben wie die von `palette.cpp` für alle 256 Codes, beide Modelle, NTSC und PAL. CI: `.github/workflows/rust.yml` (Bauen, Clippy, die Tests ohne ROM).

## Als Nächstes

Nichts geplant. `Game` ist der Dirigent des Bilds; was es hält, hat eigene Klassen (`World`,
`Match`, `Console`, `Plane`, `Sounds`...). Eine Änderung von hier an wird genauso geprüft:
`compare.sh -quick` nach jedem Schritt, alle 17 Läufe am Ende.
