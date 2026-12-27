# The command levels

Andrew's plan of 27 December 2026 for how each level of the chain of command should play. Nothing here is built because of this page, and the pilot stays as the [pilot plan](pilot-plan.md) describes it. Terms are in the [glossary](../CONTEXT.md).

## The seven levels

| Level | Commands | Plays like |
| --- | --- | --- |
| 1. Leader | The country | Hearts of Iron 4, without the military decisions |
| 2. Supreme Commander | All the armed forces | The military side of Hearts of Iron 4 |
| 3. Army General | One large sector of the war | A map and Reports |
| 4. Division General | One area inside that sector | A map and Reports, as in the pilot |
| 5. Platoon Leader | A platoon | Men of War: real-time strategy with direct control |
| 6. Squad Leader | A squad | Arma: a first-person shooter with a squad to command |
| 7. Soldier | Themselves | Arma: a first-person shooter |

## What each level does

- **Leader:** runs everything about the country except the military decisions, which belong to the Supreme Commander.
- **Supreme Commander:** makes the high-level strategic decisions, commands the troops and gives Army Generals their objectives.
- **Army General:** decides where the divisions in the sector go and which objectives they take, then sends the Orders. In the German invasion of the Soviet Union, this is the general of the north, center or south.
- **Division General:** commands the companies in one area from a Situation Map. This is what the pilot's Branch General does now.
- **Platoon Leader:** directs squads in real time, and can take direct control.
- **Squad Leader:** fights in first person and commands the squad.
- **Soldier:** fights in first person under a Squad Leader.

Orders go down one level at a time, and Reports come back up. The unseen Staff fills the layers in between: corps between Army General and Division General, and regiments and battalions between the Division General and the companies. It also places each company's platoons, as in the pilot.

## Air force and navy

- **Air force:** for now it has no generals of its own. It is a tool for the army's generals, who request [Air Missions](../CONTEXT.md).
- **Navy:** not in the game yet, so it has no generals either.

## Changing level

The player can change the level they play at any time during a War. It stays the same War: the clock, the battles, the losses and the Orders carry on from where they are.

- The player can take over anyone on their side, at any level.
- One character at each level is always the player's own.
- Standing, Trust and skills belong to each character. Whoever takes over a character takes on theirs.
- What the player saw at another level doesn't matter. Nothing is hidden or reset because of it.

## Real people

All major figures are real people: the Leader, the Supreme Commander, the Army Generals and the Division Generals. For Finland in the Winter War, that includes:

- **Army of the Isthmus:** [Hugo Österman, then Erik Heinrichs](https://en.wikipedia.org/wiki/Army_of_the_Isthmus) from 19 February 1940.
- **5th Division:** [Selim Isakson](https://en.wikipedia.org/wiki/5th_Division_(Winter_War)).

Everyone from Platoon Leader down is fictional.

## Graphics

The first-person levels stay basic: simple models and few textures, well below a modern first-person shooter.

## The right names

| Level | Invasion of the Soviet Union, 1941 | Winter War, Finland |
| --- | --- | --- |
| Army General | [Army Group North, Center or South](https://www.newworldencyclopedia.org/entry/Operation_Barbarossa) | [Army of the Isthmus](https://en.wikipedia.org/wiki/Army_of_the_Isthmus) |
| Division General | A division | [5th Division](https://en.wikipedia.org/wiki/5th_Division_(Winter_War)), on the Mannerheim Line |

- The full order, from large to small, is army group, army, corps, division, regiment, battalion, company, platoon, squad.
- In Finland, corps stood between the army and its divisions. [II Corps](https://en.wikipedia.org/wiki/II_Corps_(Winter_War)) fought around Summa.
- The pilot's six companies are far fewer than a division. A full Division General would command more of them, over a wider area.

## What this changes in the current design

- **Six Posts become seven.** Branch General splits into Army General and Division General. The glossary and the game keep "Branch General" until this is built.
- **Squad Leader and Soldier become first person.** The [game design](design.md) has isometric 3D for every Post that fights in person. The Platoon Leader keeps the view from above.
- **The player is no longer tied to one Post per War.** The glossary keeps that rule until changing level is built.
- **Battles have to change detail while they run.** [Only the player's Battlefield simulates every soldier](adr/0002-full-detail-only-near-the-player.md), so a battle the player joins has to go from whole units to single soldiers, and back when they leave.
- **The generals become real people.** The pilot's Branch General has no name yet.
