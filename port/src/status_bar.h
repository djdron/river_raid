// The part of the screen below the river: the status panel and the scrolling line.
//
// Screen layout (display list at $3F00, NTSC), in rows of the 384 x 240 screen buffer:
//     0..19   blank
//    20..179  river: 160 bitmap lines, the newest at the top (river_draw.h)
//   180..209  status panel on grey ($06): 3 rows of large characters (ANTIC mode 6), with
//             score, game number, fuel gauge, high score, bridge number
//   210..218  the scrolling line (mode 6, fine scrolled), and the rainbow Activision logo
//             made of two sprites; in the attract mode it scrolls the credits and
//             "Press START key", during play it shows the logo
// On a PAL machine the game takes the second variant of the display list's end ($B77A) and
// moves the sprites below the river down (A06A, B135, B14F): 12 more blank lines spread over
// the panel, which then reaches row 219, its rows at 186, 198 and 206 instead of 182, 191 and
// 199, the fuel needle 7 rows lower, the scrolling line and the logo at 223-230.
//
// Character sets: the game builds two 512-byte sets in RAM at power-on (A0FB-A143) from the
// OS font and its own characters: $0800 for the panel (CHBASE 8), $0600 for the scrolling
// line (CHBASE 6).
#pragma once
#include <cstdint>

#include "os_font.h"
#include "ram_map.h"
#include "river_gen.h"

namespace rr {

constexpr int kScreenWidth = 384;
constexpr int kScreenHeight = 240;
constexpr int kRiverTop = 20;
constexpr int kRiverRows = 160;
// Where the game's picture is: the river and the panel take columns 24-359, the scrolling line
// is wider and, as the logo's sprites, reaches columns 4-379 (colour clocks 34-221, the whole
// visible line, a little more than a TV showed); lines 20-217, with a
// line to spare above and below. Shown by default, so the whole scrolling line stays visible,
// with narrow black strips beside the river and panel; the rest of the frame is the black
// border above and below.
constexpr int kPictureLeft = 4, kPictureWidth = 376;
constexpr int kPictureTop = 19;
inline int pictureHeight(bool pal) { return pal ? 213 : 200; }

struct Charsets {
	uint8_t scroller[512];   // $0600
	uint8_t panel[512];      // $0800
};
Charsets buildCharsets(const Rom &rom, const uint8_t osFont[kOsFontBytes]);

// Panel memory $1000-$103B: 3 rows of 20 characters (bits 7-6 select the colour).
constexpr int kPanelBytes = 60;
// Panel as set up at power-on for a one-player game: the table at $BB70 (A0F0) with the
// second player's markers hidden (sub $AF80).
void initialPanel(const Rom &rom, uint8_t panel[kPanelBytes]);
// The bridge counter in the panel: 4 digit characters from kPanelBridges, '0' = kDigitsBridges
// (yellow), leading zeros blank, as B086 prints it during play.
constexpr int kPanelBridges = 0x23;
constexpr uint8_t kDigitsBridges = 0x90;
void showPanelBridge(uint8_t panel[kPanelBytes], int bridge);   // bridge 1..99999

// State of the scrolling line, updated once per frame in the vertical blank (B44B-B47F).
struct Scroller {
	uint8_t textLo = 0x4B;   // $3FB3 low byte of the text address ($B800 + textLo)
	uint8_t fineScroll = 0;  // $26   HSCROL, 7..0
	uint8_t logoX = 0;       // $27   horizontal position of the rainbow logo, 0 = hidden
	void mapRam(RamMap &m) {
		m.byte("scroller.textLo", 0x3FB3, textLo).byte("scroller.fineScroll", 0x26, fineScroll).byte("scroller.logoX", 0x27, logoX);
	}
	// attract: the line scrolls (the game is not running, $2A != 0)
	void step(bool attract);
};

// Where the parts of rows 180..239 are, for drawStatusBar() and the GPU's sprites
// (port/sdl/sprite_render.h): the panel background spans columns kBackFirst..kBackLast,
// characters and sprites kVisFirst..kVisLast.
constexpr int kBackFirst = 24, kBackLast = 359;
constexpr int kVisFirst = 4, kVisLast = 379;
constexpr int kPanelTop = 181;
constexpr int kNormalLeft = 32;   // normal-width playfield (DMACTL $3E): the panel's left column
constexpr uint8_t kPanelColours[4] = {0x1E, 0x8E, 0x1E, 0x00};   // by bits 7-6 of a code
// The panel's colours this frame (DLI B67F-B6AA), from kPanelColours: PF2 $8E for player 2 once a
// plane of the game has been lost (the panel marks the player); and while the plane waits or the
// river refills ($76 $01-$7F, not in the attract mode), the player's colour (PF0, or PF1 for the
// marked player 2) is the panel's grey $06 in the frames whose bits 5-4 of $18 are 0: it blinks.
void panelColours(uint8_t planeState, uint8_t attractFlags, uint8_t frameCount, uint8_t respawned, uint8_t player,
		uint8_t colours[4]);
constexpr uint8_t kScrollerColour = 0x0C;
constexpr int kScrollerChars = 25;   // the scrolling line's characters (wide playfield)
// Rows of the panel and the scrolling line, as the end of the display list ($B77A, NTSC or PAL
// variant) places them; the needle's and the logo's sprite rows move with them (B135, B14F).
struct StatusLayout {
	int panelBottom;      // grey from kPanelTop to here
	int rows[3];          // mode 6 rows
	int needleTop;        // first of the needle's 10 rows
	int scrollerTop;      // the scrolling line, and the logo's 7 rows
};
const StatusLayout &statusLayout(bool pal);
// The fuel needle's horizontal position (colour clock): $5B / 8 + $5C (B527).
inline int needlePosition(uint8_t fuel) { return fuel / 8 + 0x5C; }

// Draws rows 180..239. fuel is $5B (the gauge needle); logoX is the logo position the display
// uses this frame (the value before the frame's step()); pal: the PAL machine's layout; colours:
// the panel's (panelColours()).
void drawStatusBar(const Rom &rom, const Charsets &cs, const uint8_t panel[kPanelBytes], uint8_t fuel,
		const Scroller &scroller, uint8_t logoX, uint8_t screen[kScreenHeight][kScreenWidth], bool pal = false,
		const uint8_t colours[4] = kPanelColours);

}  // namespace rr
