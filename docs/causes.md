# Causes and effects

Everything that happens in the War remembers what led to it. Any result can be followed back to where it began and forward to all that came of it, through every level of command. Terms are in the [glossary](../CONTEXT.md).

## In the game

F6 or Causes in the Menu shows everything that has happened, newest first, from any Post. Time stands still meanwhile. The buttons at the top choose whose events and which kind are listed. A click on an event shows what led to it and what came of it, three steps each way, and every one of those can be clicked in turn.

The game also writes all of it to `history.txt` next to itself, whenever the war is saved, a day ends or the game is closed. It is always the same file, so it never piles up, and it is there to be sent to whoever checks the game.

It is a tool for checking the game. It shows the truth, not what the player's Post knows. The numbers are those that the battle uses.

An example from a battle: Soviet tanks shell a platoon of the 5th Company, it loses men and Morale, and at midnight the company's commander trusts the Branch General less. The shelling goes back to the plan of the Soviet commander on the first morning.

## Every expected link

[The list](expected-links.md) says what should lead to what, between which levels, and whether it does. The rules are in `crates/simulation/src/expected.rs`. Each link is

- **working** when something came of the cause at least once,
- **without effect** when the cause happened and nothing came of it, or
- **never happened** when there was no cause.

"Every link" in the game's Causes screen shows the same for the War that is played.

The list grows with the game. Tests play battles and fail as soon as something happens for a reason that isn't on it, so whoever adds something to the game either finds a mistake or adds the link. The list in the docs comes from 30 battles, in which nobody, a Branch General, a Platoon Leader or a Squad Leader is the player, on one Sector or three.

## What is noted

| Level | Events |
| --- | --- |
| Branch General | Orders, shells, engineers, radios, priorities, punishments, Reports read, lies caught, Standing |
| Regiments and battalions | What their commanders change in Orders and Reports, Trust, Fear and Standing, Replacements |
| Companies | Orders that arrive or are lost, Runners, Reports, refusals, withdrawals, Patrols, wires, radios, Trust and Fear, Supply |
| Platoons | Attacks and how they end, men and Morale lost or regained, men who run or surrender, bunkers, anti-tank guns, who leads it |
| Squads of the platoon that is fought man by man | What they are told and whether they do it, men and Morale, running, Orders and Reports of the player's squad |
| Soviets | Plans, moves, arrivals, going over to another Sector, losses, Morale, shells, Supply |

The levels that aren't built yet join when they are.

## Rules

- Only the beginning of the battle and the player's own decisions have no cause. Tests play battles and fail if anything else has none.
- Everything that a platoon or a Soviet group gains and loses adds up to what is left of it. A loss that nobody has explained would be an event without a cause.
- Whatever is new in the game is found by itself. Tests go through everything that the game stores and fail until [the list](monitored.md) says how each value is monitored, and whenever something that matters changes without an event.
- The trace only watches. It uses no random numbers, and nothing in the battle depends on it.
- Losses and shelling that go on for the same reason are one event until something comes of them.
- The trace is part of the save.
- A [whole front](sectors.md) keeps every event of the last day or two in every Sector, and forgets what is older. Its saves hold only the history of the player's own Sector. `history.txt` tells each Sector in turn.

## Still to come

The trace shows that one thing led to another, not how much a whole system matters. So the same battles are played again with one system switched off, such as Morale or Supply, and compared at every level of command.

- Each soldier and each kind of roll gets random numbers of its own. Otherwise, switching one thing off would shift every roll after it.
- A round has about 30 battles.

It starts when Andrew says so.
