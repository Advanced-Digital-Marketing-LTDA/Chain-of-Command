#!/usr/bin/env bash
# Tests the game, builds it for Windows and Linux into build/, then starts the Linux one to check that it runs.
# GODOT is the path of the Godot 4.8 editor. Its export templates must be installed.
# --no-checks leaves out the game's checks, which every pull request has already run.
set -euo pipefail
: "${GODOT:?Set GODOT to the path of the Godot 4.8 editor}"
cd "$(dirname "$0")/.."

cargo build --locked --release -p godot-bridge
cargo build --locked --release -p godot-bridge --target x86_64-pc-windows-gnu
# The editor loads the debug library while it exports.
cargo build --locked -p godot-bridge

rm -rf build
mkdir -p build/linux build/windows
# Godot 4.8 crashes on exit if it first discovers an extension while running, so list ours beforehand.
mkdir -p game/.godot
echo "res://simulation.gdextension" >game/.godot/extension_list.cfg
"$GODOT" --headless --path game --import
# Every check of the game. playtest.gd is what they are built on.
checks=(clock_and_saves drawing camera platoon_leader report_list branch_general corps_general army_general supreme_commander changing_command squad_leader soldier death causes many_sectors ending isthmus resting)
# These look at the picture, so they need a screen. xvfb-run gives them one that nobody sees.
seen=(far_ground)
for file in game/tests/*.gd; do
	name=$(basename "$file" .gd)
	if [[ "$name" != playtest && " ${checks[*]} ${seen[*]} " != *" $name "* ]]; then
		echo "The $name check is not on the list of checks." >&2
		exit 1
	fi
done
if [[ "${1-}" != --no-checks ]]; then
	for test in "${checks[@]}" "${seen[@]}"; do
		screen=("$GODOT" --headless)
		if [[ " ${seen[*]} " == *" $test "* ]]; then
			screen=(xvfb-run -a "$GODOT" --rendering-method gl_compatibility --audio-driver Dummy)
		fi
		# A failed check exits with an error, and what it said has to be shown first.
		failed=
		log=$("${screen[@]}" --path game --fixed-fps 60 --script "res://tests/$test.gd" 2>&1) || failed=yes
		echo "$log"
		if [[ "$failed" ]] || ! grep -qx "PASSED" <<<"$log" || grep -q "SCRIPT ERROR" <<<"$log"; then
			echo "The $test test failed." >&2
			exit 1
		fi
	done
fi
"$GODOT" --headless --path game --export-release Linux
"$GODOT" --headless --path game --export-release Windows

log=$(./build/linux/chain-of-command.x86_64 --headless --quit-after 10 2>&1)
echo "$log"
if grep -q "ERROR" <<<"$log"; then
	echo "The game started with errors." >&2
	exit 1
fi
