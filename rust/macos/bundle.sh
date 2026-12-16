#!/bin/sh
# The game as a macOS app bundle, as the C++ build makes it (port/macos/macos.cmake): builds
# river_raid and puts it into target/release/river_raid.app with the C++ game's Info.plist
# (port/macos/Info.plist.in, NSHighResolutionCapable), its icon and, if there is one, your ROM
# (Contents/Resources/rom/River_Raid.rom, where the game looks first). A bundle with the ROM is
# yours alone: do not share it.
#
# usage: rust/macos/bundle.sh [rom, default rom/River_Raid.rom of the repository] [cargo options...]
set -e
here=$(cd "$(dirname "$0")" && pwd)
rust=$(cd "$here/.." && pwd)
root=$(cd "$rust/.." && pwd)
rom=${1:-$root/rom/River_Raid.rom}
[ $# -gt 0 ] && shift
cargo build --release --manifest-path "$rust/Cargo.toml" -p river-raid "$@"
app=$rust/target/release/river_raid.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$rust/target/release/river_raid" "$app/Contents/MacOS/river_raid"
cp "$root/port/macos/river_raid.icns" "$app/Contents/Resources/"
# the values macos.cmake gives CMake for the template
sed -e 's/${MACOSX_BUNDLE_EXECUTABLE_NAME}/river_raid/' \
	-e 's/${MACOSX_BUNDLE_ICON_FILE}/river_raid.icns/' \
	-e 's/${MACOSX_BUNDLE_GUI_IDENTIFIER}/io.github.djdron.riverraid/' \
	-e 's/${MACOSX_BUNDLE_BUNDLE_NAME}/River Raid/' \
	-e 's/${MACOSX_BUNDLE_SHORT_VERSION_STRING}/1.0/' \
	-e 's/${MACOSX_BUNDLE_BUNDLE_VERSION}/1.0/' \
	"$root/port/macos/Info.plist.in" > "$app/Contents/Info.plist"
if [ -f "$rom" ]; then
	mkdir -p "$app/Contents/Resources/rom"
	cp "$rom" "$app/Contents/Resources/rom/River_Raid.rom"
	echo "$app (with the ROM: yours alone, do not share it)"
else
	echo "$app (no ROM at $rom: the game will look for it next to the bundle)"
fi
