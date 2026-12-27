# Chain of Command

A historical war game in which one war can be played from any of six positions, from country leader to individual soldier. The first war is the Winter War, Finland against the Soviet Union, 1939-40. *Chain of Command* is a working name.

The pilot is being built one step at a time. So far you can watch 40 Finns, 150 Soviets and 5 tanks move over a snowy, wooded field under shelling, pause or speed up time, and save and load the war.

- [Game design](docs/design.md): what the game is
- [Pilot plan](docs/pilot-plan.md): what gets built first, step by step
- [Glossary](CONTEXT.md): what each game term means
- Decisions: [engine and simulation](docs/adr/0001-godot-with-separate-rust-simulation.md), [battle detail](docs/adr/0002-full-detail-only-near-the-player.md)

## Controls

| Key | Does |
| --- | --- |
| Space | Pause or carry on |
| 1, 2, 3, 4 | Play at 1×, 10×, 60× or 240× speed |
| F5 | Save |
| F9 | Load |

## Build and run

You need [Rust](https://rustup.rs), the [Godot 4.8](https://godotengine.org/download/archive/4.8-stable/) standard editor with its export templates, and `mingw-w64` for the Windows build.

- **Play from the editor:** run `cargo build`, then open `game/project.godot` in Godot and press F5.
- **Build both games:** run `GODOT=/path/to/godot ./scripts/build.sh`. They land in `build/`.
- **Test:** run `cargo test`, and `cargo mutants -p simulation` for mutation testing.

Every pull request also builds both games, which can be downloaded from its Checks page.

All rights reserved. Art and sound in this repo are CC0 (public domain) only.
