# Absolute Command

A historical war game in which one war can be played from any of eight positions, from country leader to individual soldier. The first war is the Winter War, Finland against the Soviet Union, 1939-40. *Chain of Command* is a working name.

The pilot is being built one step at a time. So far you can play the war on the whole border from 30 November 1939, in rough form, in any Finnish division and from six positions: a Soldier or a Squad Leader who fights in first person with a bolt action rifle, a Platoon Leader with 38 men, the general who commands a division on a map of the real ground, through Orders and Reports, or the general of a corps, who moves whole divisions and knows only what their generals write, or the General of the Army of the Isthmus, who splits the front between the corps. New divisions, new men and other generals come on the days when they really did. The Soviets win once they have held all of Helsinki for a day, and Finland wins if no Soviets are in the country on 13 March 1940 or later. Messages can be late, wrong, lost or false, and the truth comes out at the end of the day. Trucks and horse sleds bring ammunition, food and winter equipment from the depots, and a company they can't reach fights worse. Whoever falls goes on as the nearest leader at the same level, from zero, and death is permanent unless you choose free reloading at the start. The next day starts where the last one ended, with the same losses and the same ground held. The Soviet commander attacks where their own scouts and men see the fewest Finns, and a Patrol can find that attack before it comes. What you did changes how much your superior and your men trust you, and men whose Morale breaks run whatever their Orders are, or surrender if they are surrounded.

- [Game design](docs/design.md): what the game is
- [Orders and Reports](docs/orders-and-reports.md): how they travel, and what lies and disobedience cost
- [The Situation Map and the Sector](docs/situation-map.md): the map, the companies and how the battle is won
- [The screens](docs/screens.md): the layout that every Post shares
- [What helps and hurts a unit](docs/effects.md): the plan for a box at the mouse and a tab that explain attack, defense and speed
- [The command levels](docs/command-levels.md): the plan for how each level plays, from country leader to soldier
- [First person](docs/first-person.md): fighting as a Squad Leader, and what is still planned
- [First person, closer to a real shooter](docs/first-person-feel.md): the plan for a weapon with weight, a body and hands
- [The whole front](docs/whole-front.md): the plan for the war beyond Summa, with aircraft and weather
- [The air](docs/air.md): aircraft, Air Missions and anti-aircraft guns
- [Kinds of Air Mission, and enemies on every map](docs/air-and-reconnaissance.md): the plan for interdiction, interception and more, and how every map shows what reconnaissance finds
- [Cut-off Supply, and Supply from the air](docs/cut-off-supply.md): the plan for units behind enemy lines, and for dropping Supply to them, with what really happened in the Winter War
- [Repairs, and guns at airfields](docs/repairs.md): the plan for crews that repair everything by themselves, with real repair times
- [The Leader](docs/leader.md): the plan for running the country
- [Logistics](docs/logistics.md): how trucks, sleds and trains bring Supply, and the plan for the rest
- [Morale](docs/morale.md): when men run, and who is blamed
- [Skill and experience](docs/skill-and-experience.md): how commanders and soldiers get better
- [The ground of the Isthmus](docs/isthmus.md): what it is made from, and how to walk over it
- [The Army General](docs/army.md): splitting the divisions between the corps, and the main effort
- [The Corps General](docs/corps.md): commanding whole divisions, and how their generals report, refuse and lie
- [Sectors side by side](docs/sectors.md): how many battles go on at once
- [The whole border](docs/border.md): who fights north of Lake Ladoga, the lines back to Helsinki, and surrounded Soviets
- [The long war](docs/long-war.md): what changes from day to day
- [The guns](docs/guns.md): where the artillery stands and how far it reaches
- [Weather and daylight](docs/weather.md): what the winter is like, what it does and how the water freezes
- [Winning the war](docs/winning.md): how a war ends, and what it costs to surrender
- [Balance](docs/balance.md): how the war compares with the real one, and how to check that
- [Causes and effects](docs/causes.md): how to see what led to anything in the War, and what came of it
- [A game that runs fast and stays cool](docs/performance.md): what Andrew wants from the game's speed, how it gets there, and what was measured
- [Models and sounds](docs/assets.md): every asset, with its source and license
- [Pilot plan](docs/pilot-plan.md): what gets built first, step by step
- [The full Winter War](docs/winter-war-plan.md): the steps after the pilot, from Summa to the whole war
- [Planned work](docs/planned-work.md): everything that is still to come, in one place
- [Glossary](CONTEXT.md): what each game term means
- Decisions: [engine and simulation](docs/adr/0001-godot-with-separate-rust-simulation.md), [battle detail](docs/adr/0002-full-detail-only-near-the-player.md)

## Controls

| Key | Does |
| --- | --- |
| Enter, or Space from above | Pause or carry on |
| `-`, `=` | Slow down or speed up time, from 1× to 480× |
| F5 | Save |
| F9 | Load, but not an earlier save of a war in which death is permanent |
| F6 | Show everything that has happened, and why |
| F7 | Choose who acts by themselves, and who only does what you tell them |
| F8 | On a General's map: open or close the list of signs |

In a big battle the computer may not keep up with a high speed. The War then goes slower than the speed shown, and the game stays smooth.

The game writes two files next to itself, and every game overwrites them:

- `play-log.txt`: what the player was told and pressed, what went on around them, the frame rate, the sound output and every error.
- `history.txt`: everything that has happened in the war and why, a line for each event. It is written when the war is saved, when a day ends and when the game is closed.

As the Platoon Leader, from above or in first person, and as the Squad Leader:

| Key | Does |
| --- | --- |
| W, A, S, D | Jog. Shift sprints and Ctrl walks. |
| Left click | Shoot, or throw a charge at a tank within 6 m |
| R | Reload |
| X | Crouch or stand up |
| Z | Lie down and crawl, or stand up |
| 7 | Bandage yourself |
| Period | Send the squad where you look or point. The middle button does it in first person, and Q or the right button from above. |
| T | Have it attack there |
| F | Have it follow you |
| C | Have it keep down, or open fire again |
| Comma | Have it hold its fire, or stop holding it. From above, E does too. |
| G | Send two of its men after the nearest tank |
| N | Send a Report |
| O | Read the Order. In first person it first shows the compass, the clock and the Order for 8 seconds. |
| M | Open or close the map |
| H | Show or hide the list of keys |
| I | Show or hide your squads |
| Tab | Take the next Post |

In first person only:

| Key | Does |
| --- | --- |
| Hold Q or E | Lean to the left or right |
| Space | Jump, or climb out of a trench faster. While the game is paused, it goes on. |
| Hold the right button | Look over the sights. Shift holds your breath. |
| B | Binoculars |

As the Platoon Leader only:

| Key | Does |
| --- | --- |
| P | Switch between first person and the view from above |
| 1 to 5 | Choose a squad |
| 6 | Choose every squad |
| Right click, from above | Send the chosen squads there |
| Arrow keys, or drag with the middle button | Move the view from above |
| Mouse wheel | Zoom |
| V | Bring the view back to you |

As the Branch General:

| Key | Does |
| --- | --- |
| 1 to 6, or left click on a platoon | Choose a company |
| D, A, W | Have it defend, attack or withdraw to the place you pick next |
| P | Have it send a Patrol to the place you pick next |
| G | Have the guns fire on the place you pick next |
| F | Have a coastal fort fire on the place you pick next |
| B | Have the village that you pick next burnt |
| K | Have a bunker built in the trench that you pick next |
| T, V, L | Ask the corps for bombers, fighters or reconnaissance over the place you pick next |
| U | Automate air missions, or stop it |
| R | Ask to have your broken division pulled out |
| Left click, or arrow keys and Enter | Pick the place |
| N | Show the next tab on the right |
| Esc | Pick no place after all |

As the Corps General:

| Key | Does |
| --- | --- |
| 1 to 9, or left click on a division | Choose a division |
| H, then 1 to 9 or 0 | Have it hold that line |
| A, R, W | Have it attack, take over a line, or wait in reserve, at the place you click next |
| T, V, L | Send bombers, fighters or reconnaissance to the place you click next |
| U | Automate air missions, or stop it |
| N | Show the next tab on the right |
| Esc | Pick no place after all |

On a walk in Finland:

| Key | Does |
| --- | --- |
| W, A, S, D | Ski |
| M | Open or close the big map. A click on it starts a march there. So do the arrow keys and Enter; Page Up and Page Down zoom. |
| `-`, `=` | Slow down or speed up time, from 1× to 240× |
| Esc | Leave |

Everything else has a button on screen.

## Build and run

You need [Rust](https://rustup.rs), the [Godot 4.8](https://godotengine.org/download/archive/4.8-stable/) standard editor with its export templates, and `mingw-w64` for the Windows build.

- **Play from the editor:** run `cargo build`, then open `game/project.godot` in Godot and press F5.
- **Build both games:** run `GODOT=/path/to/godot ./scripts/build.sh`. They land in `build/`. One check looks at the picture and needs `xvfb-run`, which gives it a screen that nobody sees.
- **Test:** run `cargo test`, and `cargo mutants -p simulation` for mutation testing, which also needs [cargo-nextest](https://nexte.st).
- **Mutation goal:** the tests must kill at least 80% of the mutants, and every mutant of the code for movement, identity and disappearance. The few that no test can kill are listed with a reason in [.cargo/known-survivors.txt](.cargo/known-survivors.txt). The tests that take more than 5 seconds are left out, except a few of those of the men and tanks around the player, so that every machine is done within 5 minutes. A mutant that only makes a test run out of time is not killed. The run writes down its mutants before it tests any, and fails if one of them has no result. It also fails if a test fails without any mutant, because such a test would seem to kill all of them.
- **On a pull request:** the run tests the critical mutants on the changed lines and up to 64 others from those lines. If the pull request changes a test, or a helper that the test uses, everything that this test killed in the last nightly run is tested again and must still be killed. The check also passes if all mutants of the changed lines were tested and none of them compiles. The `mutation-goal` check shows the result.
- **Every night:** the run tests every critical mutant and a random sample of the others, 1,024 in all, and records which test killed each. Another job watches 1,500 wars for anyone who jumps, vanishes or is two people. To run both at once, start **Nightly mutation tests** by hand from the Actions tab. **Full tests** also gives every property test 1,000 cases.
- **On main:** nothing is tested again. The `tested-in-its-pull-request` check fails unless the pull request was tested as exactly the code that came to main.

Every pull request also builds both games, which can be downloaded from its Checks page.

All rights reserved. Art and sound in this repo are CC0 (public domain) only. The ground is made from maps and measurements of others, [named here](docs/isthmus.md#sources).
