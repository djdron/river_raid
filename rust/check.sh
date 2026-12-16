#!/bin/sh
# Plays the runs of port/tools/trace/runs.txt with the Rust game_trace and compares each with
# the C++ port: with golden.txt (the hash of each run's lines from the C++ game_trace), and on a
# difference, if a C++ build directory is given, with the C++ game_trace itself, printing the
# first frame that differs. The C++ port is checked against the original the same way
# (port/tools/trace/compare.sh, and oracle/ against atari800).
#
# usage: rust/check.sh [-quick] <rom> [C++ build dir] [run names...]
# -quick: only the runs marked quick (5 of them).
set -e
here=$(cd "$(dirname "$0")" && pwd)
trace_dir=$here/../port/tools/trace
quick=0
if [ "$1" = "-quick" ]; then quick=1; shift; fi
rom=$1; shift || true
[ -n "$rom" ] || { echo "usage: $0 [-quick] <rom> [C++ build dir] [runs...]"; exit 2; }
cpp=""
if [ $# -gt 0 ] && [ -d "$1" ]; then cpp=$1; shift; fi
only="$*"
cargo build -q --release --manifest-path "$here/Cargo.toml" -p rr-trace
trace=$here/target/release/game_trace
out=$(mktemp -d)
grep -v '^#' "$trace_dir/runs.txt" | while read -r name frames args; do
	[ -n "$name" ] || continue
	case "$args" in *quick*) ;; *) [ $quick = 1 ] && continue ;; esac
	args=$(echo "$args" | sed 's/ *quick//')
	if [ -n "$only" ] && ! echo " $only " | grep -q " $name "; then continue; fi
	"$trace" "$rom" "$frames" $args > "$out/$name.txt"
	sum=$(sha256sum < "$out/$name.txt" | cut -c1-64)
	want=$(awk -v n="$name" '$1 == n { print $2 }' "$trace_dir/golden.txt")
	if [ "$sum" = "$want" ]; then echo "$name: same as C++ ($frames frames)"; continue; fi
	echo "$name: DIFFERENT"
	echo "$name" >> "$out/failed"
	if [ -n "$cpp" ]; then
		"$cpp/game_trace" "$rom" "$frames" $args > "$out/$name.cpp.txt"
		diff "$out/$name.cpp.txt" "$out/$name.txt" | head -4 | cut -c1-2000
	fi
done
if [ -f "$out/failed" ]; then echo "differs: $(tr '\n' ' ' < "$out/failed")"; rm -rf "$out"; exit 1; fi
rm -rf "$out"
