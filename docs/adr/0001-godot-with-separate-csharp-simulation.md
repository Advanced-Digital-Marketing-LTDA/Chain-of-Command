# Godot 4.8 with the simulation as a separate C# module

Decided 27 December 2026.

We build in Godot 4.8, and the war simulation is its own C# library that never references Godot. Godot draws the game and passes on the player's input. The library decides everything that happens in the War. This is hard to reverse, because every rule in the game is written on one side of that line.

Godot is free under the MIT license with no royalties, and suits both a small pilot and a larger game. The separate library lets us add Theaters and multiplayer without rewriting rules, test battles without opening the engine, and rewrite slow parts in C++ if they need it.

## Considered options

- **Stride:** also C#, and the place to move if Godot stops fitting. Its Linux editor is new in the 4.5 beta.
- **O3DE:** no major commercial game had shipped on it as of September 2026.
- **Bevy:** each minor release breaks existing code.
- **Recoil:** built for huge strategy battles, but its GPL license complicates a closed-source release.

## Consequences

- Godot 4.8 [requires the .NET 10 SDK](https://hwbusters.com/news/godot-4-8-brings-texture-streaming-to-rein-in-vram-and-makes-net-10-mandatory-for-c-projects/), so the library targets .NET 10.
- The library runs in fixed time steps from a stored random seed, so the same inputs always give the same battle.
