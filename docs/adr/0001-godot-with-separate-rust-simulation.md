# Godot 4.8 with the simulation as a separate Rust library

Decided 27 December 2026.

We build in Godot 4.8, and the war simulation is its own Rust library that never references Godot. The library decides everything that happens in the War. Godot draws the game and passes on the player's input, using GDScript, Godot's own language. A thin Rust connector built with [godot-rust](https://github.com/godot-rust/gdext) joins the two. This is hard to reverse, because every rule in the game is written in the library.

Godot is free under the MIT license with no royalties, and suits both a small pilot and a larger game. Rust compiles to native code, so the simulation has room to grow well past the pilot's battle size. Keeping the library separate lets us add Theaters and multiplayer without rewriting rules, and test battles without opening the engine.

## Considered options

- **C# for the simulation:** built into Godot and simpler to set up. We chose Rust now because switching later would mean rewriting the simulation.
- **C# for screens and input:** godot-rust [does not support use alongside C# bindings](https://godot-rust.github.io/book/toolchain/compatibility.html). GDScript also removes the need for .NET.
- **Bevy:** a Rust engine, and the place to move the library if Godot stops fitting. Each minor release breaks existing code.
- **Stride:** a C# engine. Its Linux editor is new in the 4.5 beta.
- **O3DE:** no major commercial game had shipped on it as of September 2026.
- **Recoil:** built for huge strategy battles, but its GPL license complicates a closed-source release.

## Consequences

- godot-rust makes occasional breaking changes. We pin one exact version, and only the connector has to change when we upgrade.
- We start on the published release, [godot-rust 0.5.6](https://crates.io/crates/godot), built for Godot 4.7. A library built for one Godot version [also runs in later ones](https://godot-rust.github.io/book/toolchain/compatibility.html), so it runs in 4.8. Its own 4.8 features [were merged on 20 December](https://github.com/godot-rust/gdext/pull/1743) and arrive with a later release.
- The library is compiled separately for Windows and Linux.
- The library runs in fixed time steps from a stored random seed, so the same inputs always give the same battle.
