#!/usr/bin/env bash
# Builds the Windows and Linux games into build/, then starts the Linux one to check that it runs.
# GODOT is the path of the Godot 4.8 editor. Its export templates must be installed.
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
"$GODOT" --headless --path game --export-release Linux
"$GODOT" --headless --path game --export-release Windows

log=$(./build/linux/chain-of-command.x86_64 --headless --quit-after 10 2>&1)
echo "$log"
if grep -q "ERROR" <<<"$log"; then
	echo "The game started with errors." >&2
	exit 1
fi
