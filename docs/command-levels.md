# The command levels

Andrew's plan of 27 and 28 December 2026 for how each level of the chain of command should play. Nothing here is built because of this page, and the [pilot plan](pilot-plan.md) says what the pilot has. Terms are in the [glossary](../CONTEXT.md).

## The eight levels

| Level | Commands | Plays like |
| --- | --- | --- |
| 1. Leader | The country | Hearts of Iron 4, without the military decisions |
| 2. Supreme Commander | All the armed forces | The military side of Hearts of Iron 4 |
| 3. Army General | One large sector of the war | A map and Reports |
| 4. Corps General | One part of that sector | A map and Reports |
| 5. Division General | One area inside that part | A map and Reports, as in the pilot |
| 6. Platoon Leader | A platoon | Men of War: real-time strategy from above, or first person |
| 7. Squad Leader | A squad | Arma: a first-person shooter with a squad to command |
| 8. Soldier | Themselves | Arma: a first-person shooter |

## When each level comes

| Phase | Levels | With them |
| --- | --- | --- |
| 1. The pilot | Division General, Platoon Leader, Squad Leader | Only Summa |
| 2. After the pilot | Soldier, then Corps General, Army General and Supreme Commander | [The whole front](whole-front.md), the air force, weather and daylight |
| 3. The commanders in between | No new ones | Commanders of regiments, battalions and companies who are simulated one by one. Only the AI plays them, and they have Temperaments, Standing, Trust and Fear like company commanders today |
| 4. The country | [Leader](leader.md) | The economy, peace talks, and men and equipment that can run out |
| 5. Larger Wars | All eight | [Stealth, special missions, air command and their consequences](phase-5.md), Germany's invasion of the Soviet Union in 1941, then all of Europe, then Asia and the rest of the world |

The player's side in the Winter War is always Finland.

In phases 1 and 2, regiments and battalions are only a way for the Division General to select many companies at once.

## What each level sees

Every level has its own view of the map and its own list of units. In the end, each one plays in a way of its own.

- **Supreme Commander:** the Army Generals.
- **Army General:** the Corps Generals.
- **Corps General:** the Division Generals.
- **Division General:** everything below: regiments, battalions, companies and platoons.

## What each level does

- **Leader:** runs everything about the country except the military decisions, which belong to the Supreme Commander.
- **Supreme Commander:** makes the high-level strategic decisions, commands the troops and gives Army Generals their objectives.
- **Army General:** splits the sector and its divisions between the Corps Generals and gives each of them objectives. In the German invasion of the Soviet Union, this is the general of the north, center or south.
- **Corps General:** decides where the corps' divisions go and which objectives they take, then sends the Orders.
- **Division General:** commands the regiments, battalions, companies and platoons in one area from a Situation Map. The game still calls this level Branch General.
- **Platoon Leader:** directs squads in real time from above, and can switch to first person and back.
- **Squad Leader:** fights in first person and commands the squad.
- **Soldier:** fights in first person. The player can become any Finnish soldier.

Platoon Leaders and Squad Leaders carry binoculars. [First person](first-person.md) has the rules for fighting in first person.

Orders go down one level at a time, and Reports come back up. The unseen Staff fills the layers that nobody plays: regiments and battalions, between the Division General and the companies. It also places each company's platoons, as in the pilot.

## The sector of each level

Each level gets a smaller piece of the same map, and commands only the units one step below. For Finland in the Winter War:

| Level | Sector | Commands |
| --- | --- | --- |
| Supreme Commander | The whole border, [1,340 km](https://en.wikipedia.org/wiki/Winter_War) | The Army of the Isthmus, and IV Corps directly |
| Army General | The Karelian Isthmus | [II Corps and III Corps](https://en.wikipedia.org/wiki/Army_of_the_Isthmus) |
| Corps General | II Corps: [the right half of the Isthmus front](https://en.wikipedia.org/wiki/Winter_War), with Summa and Viipuri | [Its divisions](https://en.wikipedia.org/wiki/II_Corps_(Winter_War)), among them the 4th and 5th |
| Division General | 5th Division: [the line between Lake Muolaanjärvi and Kuolemajärvi](https://en.wikipedia.org/wiki/5th_Division_(Winter_War)) | Its companies. The pilot has nine, one of its three regiments, on a map of 7 by 6 km |
| Platoon Leader | One trench and its strongpoint | Four squads and a reserve |
| Squad Leader | The ground the squad can see | One squad |

- III Corps holds [the line north of the Vuoksi](https://en.wikipedia.org/wiki/III_Corps_(Winter_War)), the other half of the Isthmus.
- IV Corps fights [north of Lake Ladoga](https://en.wikipedia.org/wiki/IV_Corps_(Winter_War)) with two divisions. It has no army above it, so it answers to the Supreme Commander.
- Every other country and War gets its own table like this one before it is built.

## Logistics

Logistics has to be modeled very well, at every level. [Logistics](logistics.md) has the rules.

## Air force and navy

- **Air force:** comes in phase 2. It has no generals of its own at first. It is a tool for the army's generals, who request [Air Missions](../CONTEXT.md). [Air and weather](#air-and-weather) has the rules. In phase 5, each general picks [targets of their own](phase-5.md#air-command).
- **Navy:** not in the game yet, so it has no generals either.

## Air and weather

These come in phase 2. [The whole front](whole-front.md#aircraft) has the rules.

## Time

The clock can be sped up at every level, in first person too. Everyone then runs and shoots faster. When something important happens, it goes back to normal speed. For a Platoon Leader or Squad Leader that includes Soviets whom any Finn sees within 300 metres of them, and again when another group comes that close more than two minutes later. For the Branch General it does not.

In [the war on the Isthmus](winter-war-plan.md#6-the-war-on-the-isthmus), the clock also goes back to normal speed when either side loses a Strategic Point, wherever that is.

## Changing level

The player can change the level they play at any time during a War. It stays the same War: the clock, the battles, the losses and the Orders carry on from where they are.

- The player can take over anyone on their side, at any level.
- One character at each level is always the player's own.
- Standing, Trust and skills belong to each character. Whoever takes over a character takes on theirs.
- When the player's character dies, or is removed or executed, the player is at once in the nearest living character at the same level. For a general, that is the successor in the same Post. That character starts with no Skills, experience, Standing or Trust. This is a punishment, not realism. A player whose general is replaced because the real one was on that date isn't punished: they become the new general, with his real starting skill.
- What the player saw at another level doesn't matter. Nothing is hidden or reset because of it.

## Automation

Andrew's decision of 29 December 2026, for phase 2. A button decides whether the generals above the divisions keep planning on their own. A player in a low Post can then keep the plan as it is, so that no AI general spoils it. It is built for the Corps Generals and the General of the Army of the Isthmus.

- **Whom it covers:** the Corps Generals, Army Generals and Supreme Commander on the player's side. The enemy's generals always plan.
- **On,** as every War starts: they plan and change their plans as the War goes.
- **Off:** what is already planned still happens, such as an attack or a move to a new part of the line. After that they change nothing.
- **When:** the player can switch it at any time, from any level, with "Generals plan" at the top of the screen.
- **By hand:** a player who takes over one of these generals can still change the plan. With the button off, it then stays as the player left it.
- **Always automated:** Division Generals, Platoon Leaders and Squad Leaders whom the player isn't playing. They go on fighting for the last objectives they were given.

The Leader has [switches of their own](leader.md#automation) in phase 4.

## Real people

All major figures are real people: the Leader, the Supreme Commander, the Army Generals, the Corps Generals and the Division Generals. For Finland in the Winter War, that includes:

- **Army of the Isthmus:** [Hugo Österman, then Erik Heinrichs](https://en.wikipedia.org/wiki/Army_of_the_Isthmus) from 19 February 1940.
- **II Corps:** [Harald Öhquist](https://en.wikipedia.org/wiki/II_Corps_(Winter_War)).
- **5th Division:** [Selim Isakson](https://en.wikipedia.org/wiki/5th_Division_(Winter_War)).

Everyone from Platoon Leader down is fictional.

## Graphics

Until phase 4 is done, the first-person levels stay basic: simple models and few textures. After it come [better graphics](pilot-plan.md#later-better-graphics-and-battle-effects) and [a more detailed map](pilot-plan.md#later-a-more-detailed-map).

## The right names

| Level | Invasion of the Soviet Union, 1941 | Winter War, Finland |
| --- | --- | --- |
| Army General | [Army Group North, Center or South](https://www.newworldencyclopedia.org/entry/Operation_Barbarossa) | [Army of the Isthmus](https://en.wikipedia.org/wiki/Army_of_the_Isthmus) |
| Corps General | A corps | [II Corps](https://en.wikipedia.org/wiki/II_Corps_(Winter_War)), which fought around Summa |
| Division General | A division | [5th Division](https://en.wikipedia.org/wiki/5th_Division_(Winter_War)), on the Mannerheim Line |

- The full order, from large to small, is army group, army, corps, division, regiment, battalion, company, platoon, squad.
- The pilot's nine companies are one regiment, a third of a division. A full Division General would command more of them, over a wider area.

## What this changes in the current design

- **Six Posts become eight.** Branch General splits into Army General, Corps General and Division General. The game says "Branch General" until its texts are changed.
- **Squad Leader and Soldier become first person.** The [game design](design.md) had isometric 3D for every Post that fights in person. The Platoon Leader has both views.
- **The player is no longer tied to one Post per War.** The pilot builds this for the Division General, the Platoon Leader and the Squad Leader.
- **Battles have to change detail while they run.** [Only the ground around the player simulates every soldier](adr/0002-full-detail-only-near-the-player.md), so a battle the player joins has to go from whole units to single soldiers, and back when they leave.
- **The generals become real people.** The pilot's Division General has no name yet.
