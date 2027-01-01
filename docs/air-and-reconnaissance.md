# Kinds of Air Mission, and enemies on every map

**Plan only.** Andrew asked for both on 1 January 2027, for the next phase. They are part of [phase 3](command-levels.md#when-each-level-comes). Tasks: COC-119 for the Air Missions and COC-120 for the maps. Words in capitals are in the [glossary](../CONTEXT.md).

[The air](air.md) has what is built: bombers, fighters and reconnaissance, each sent to a place.

## Kinds of Air Mission

Whoever sends aircraft picks what they are for, and not only which ones fly.

| Air Mission | What the aircraft do | Who sends them |
| --- | --- | --- |
| Close air support | Bomb enemy troops and defenses near the front | The Corps General, when a Division General asks |
| Interdiction | Bomb roads, bridges, railways, depots and columns behind the front, so that men and Supply come late or never | The Corps General close behind the front, and the Army General farther back |
| Strategic bombing | Bomb what keeps the enemy's whole War going: ports, main railway lines, oil stores and factories | The Supreme Commander |
| Interception | Fighters wait on the ground, and take off against enemy aircraft that someone has reported | The Corps General |
| Combat air patrol | Fighters circle over a place for a while and attack enemy aircraft that come near | The Corps General, also when a Division General asks |
| Reconnaissance | Fly over a place or along a road and report who is there | Every general from the Division General up. A Division General asks the corps |

**Rules**

- **One aircraft, one Air Mission.** Aircraft are counted, so fighters that wait for an interception can't patrol elsewhere.
- **Interception and patrol are a real choice.** Waiting fighters save flights but can come too late. A patrol is there at once, but uses its flights even if nobody comes.
- **Hits change real things.** Interdiction destroys the loads, trucks and rails that it hits, and the units that waited for them run short.
- **Strategic bombing starts with targets that the game counts by then,** such as stations and main railway lines. Factories follow once [phase 4](leader.md#the-economy) counts production. Choosing strategic targets and what follows from them on all eight levels stays in [phase 5](phase-5.md#air-command).
- **Both sides** use the same kinds and the same rules. The AI picks among them too, and "Automate air missions" covers all of them.
- **The numbers stay historical.** More kinds of Air Mission don't bring more aircraft.

## Enemies on every map

What reconnaissance finds comes on the map of whoever is told of it, at every level. Each map shows enemies in the size that its commander thinks in:

| Post | Enemies on the map |
| --- | --- |
| Supreme Commander | Armies and corps |
| Army General | Corps and divisions |
| Corps General | Divisions, and their corps if it is known |
| Division General | Regiments, battalions and companies |
| Platoon Leader and Squad Leader | Platoons, squads, guns and tanks |

**Rules**

- **Only what was reported.** An enemy whom nobody has reported isn't on the map, and no map shows the truth. Places and numbers [can be wrong](situation-map.md#the-enemy).
- **Small Sightings add up to a large sign.** Several Sightings in one area become the sign of a division once they show enough men for one. Until then, the map shows a smaller sign or one of unknown size.
- **The name is a fact of its own.** The sign says "a division" until someone finds out which one. A corps is shown once at least two of its divisions are known, and an army once at least two of its corps are.
- **A sign covers an area.** A Corps General learns roughly where a division is, and never the exact place of its units, as Andrew decided for the corps.
- **Each sign tells** who reported it, when, and about how many men. It fades as it gets old. A division moves slower than a company, so its sign lasts longer.
- **It travels as a Report** up the chain of command, and can be late, wrong, a lie or lost. Whoever sent the aircraft or the men is told first.

**One way in for every kind of reconnaissance**

Aircraft, Patrols, platoons in the line, and everything that comes later make the same kind of Sighting. So each new kind shows up on all maps without work on the maps.

| Who finds the enemy | When it is known |
| --- | --- |
| Aircraft | As soon as they report, as [today](air.md) |
| A platoon or squad that sees enemies | When its Report arrives |
| A Patrol | When it is back. One that is caught tells nothing |
| [Special missions](phase-5.md#special-missions) in phase 5, such as watching a road or taking a prisoner | By radio, or when the men are home |

## Steps

Each is a pull request of its own.

1. Sightings from aircraft, Patrols and platoons all go through one list, with who saw it, when, and how sure they are.
2. Sightings add up to signs of every size in the table, from battalions to armies.
3. Every Post's map shows them, in the look of [the new screens](screens.md).
4. Close air support, interdiction, combat air patrol and interception can be chosen, by the player and the AI.
5. Strategic bombing for the Supreme Commander, who comes in [step 12 of phase 2](winter-war-plan.md#12-supreme-commander).

**Done when:** a general at any level can pick the kind of Air Mission, and an enemy division that only a reconnaissance aircraft has found appears on the Corps General's map, in the area that the crew reported, and nowhere before that.

## Chosen by Claude

Andrew hasn't confirmed these.

- That "the next phase" is phase 3
- Who sends which kind
- Which sizes of enemy each map shows
- When Sightings become a division, a corps or an army, and that its name has to be found out
- Two more kinds that could be added: fighters that escort bombers, and attacks on airfields. [Dropping Supply](cut-off-supply.md#supply-from-the-air) to surrounded troops is planned for phase 5
