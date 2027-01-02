# Orders and Reports

How Orders travel down and Reports travel up, and what happens when someone disobeys or lies. This is the core of the game. Capitalized terms are defined in the [glossary](../CONTEXT.md).

## How messages travel

A platoon uses the first Link that works where it is:

1. **Telephone**, where there is something to run a wire to: trenches, towns and supply points. Out in the field there is none. Battle can cut the wires. The Platoon Leader can ask Headquarters for Engineers in a Report, which has to go by radio or Runner. Two arrive the way the reserve does, and repair the wire under fire. That takes five minutes at the cut. Then they walk back to Headquarters, and the player can ask for them again.
2. **Radio**, if the Radio Man is alive and the radio works. It never breaks by itself, only in a fight. Half the time, whatever kills the Radio Man breaks the radio too. The platoon or company then asks Headquarters for a radio, a Radio Man or both, whichever it lacks, by telephone or Runner. Whoever asked by Runner asks again after 3 hours without help, because the Runner may never have got there. Help arrives 20 to 35 minutes after Headquarters sends it.
3. **Runner**. The player [sees Runners](first-person.md#runners-you-can-see) cross the Sector. One who carries a Report comes from the platoon and costs it a rifle, and two can carry the same Report. Headquarters sends its Orders with its own.

All of this holds at every level of command. The Division General's companies follow the same rules, worked out in the background.

Every platoon starts with one Radio Man. A company uses the one in the platoon that its commander is with, so he is in danger only when that platoon loses men. When he falls, the nearest one from another platoon walks over and takes the radio. The company asks for a new one only when it has none left.

A company's Runner takes as long as the way to Headquarters is, at 2 metres a second. He dies on the way 15% of the time, or 40% while the company fights. His message is lost then, and he counts as lost once he should have been back. The Division General sees how messages reach each company, how long a Runner takes, and how many men the company has left by its last Report.

Every location has its own wires and its own distance to Headquarters.

| | Time |
|---|---|
| Telephone or radio to Headquarters | At once |
| The Staff passes a message on | 5-15 minutes. Orders to companies go faster under a skilled Division General, 4-12 minutes at 70%, and under regiment and battalion commanders who lead well |
| Runner | Depends on the distance, 30 minutes at Summa |

A Runner can be killed, and then the message is lost. The sender isn't told, but presumes him dead after twice the normal trip, which is an hour at Summa.

Between a platoon and its squads, Orders are [shouted or carried by a Runner](first-person.md#orders-to-a-squad).

## Orders

- An Order has a task, a time limit and a one-line reason, such as "so the guns behind you can get away".
- Every Order shows when it was written, and the newest one counts. A Platoon Leader isn't blamed for an Order that never arrived.
- The platoon sends a Confirmation for each Order it receives. It travels like any other Report.

## Obeying, improvising and refusing

What a Platoon Leader does counts, not what they promised.

| What they do | Effect on Standing |
|---|---|
| Obey | The baseline |
| Improvise and serve the Order's reason | Rises more than obeying would have earned |
| Improvise and fail the reason | Falls more than obeying and failing would have cost |
| Refuse openly, before acting | Falls |
| Disobey in secret | Falls more than open refusal, once found out |

## Reports

- **Wrong by accident:** a panicked writer, a wire cut in the middle of a call, a bad radio signal, a Runner under shelling, or plain human error at random.
- **Wrong on purpose:** the player can lie at any time, about losses too. AI Platoon Leaders lie only under high Fear. A lie can win help: an AI Division General sends the reserve to a platoon that asks for help and reports enough losses: 5 for a platoon with high Standing, 8 normally, 12 with low Standing. It sends no more help once it catches a lie or hears a refusal.
- **Demanded:** the Division General can demand a Report, which takes time both ways. After an hour of silence they may assume the worst. An AI Division General demands a Report after 90 minutes of silence.
- **The truth:** the Roll Call after the battle always exposes lies, hidden disobedience, and a demand that the platoon could have answered but didn't. A later message that contradicts a lie can expose it sooner. The player sees the full truth only at the end of a battle.

## Temperament

Each AI Platoon Leader has one Temperament. A one-line service record hints at it before the battle, without naming it.

| Temperament | What they do | What they write |
|---|---|---|
| Cautious | Fall back early | Overstate danger |
| Steady | Obey | Write accurately |
| Stubborn | Hold too long | Understate losses and ask for help late |

| Temperament | Pull back at | Ask for help after an attack that cost | Losses they write |
|---|---|---|---|
| Cautious | 40% losses | 10% | 150%, and 2 more |
| Steady | 60% | 25% | 100% |
| Stubborn | 80%, and 40 minutes later | 50% | 50% |

The better their judgement is, the closer all of them come to a steady one.

## Fear and punishment

- Removals and Executions raise Fear. High Fear means fewer refusals and more lies.
- Fear never falls during a battle. It fades in small steps over months. A new Division General starts with none.
- A Division General can execute a Platoon Leader at any time. If the Platoon Leader had done nothing wrong, it also lowers Trust in every unit and the Division General's own Standing.
- An AI Division General punishes in steps: a warning, worse support, Removal, then Execution. Each has their own harshness, and only harsh ones execute.
- Every lie, abandoned line or disobedience they find out about makes the next step more likely. Good conduct reverses the steps one at a time, over months.
- A player who is removed or executed goes on as the nearest leader at the same level, [from zero](skill-and-experience.md#starting-from-zero).
- Removing or executing an AI Platoon Leader takes effect at once. Until a Replacement comes, the squads follow the Order without one. The Replacement arrives 20 to 35 minutes later.

## How much a day changes

In percent of the full 100. Three lies or ignored demands a day count at most.

| Standing of the player as Platoon Leader | Change |
|---|---|
| Obeyed, and the reason was served or not | +6 or -6 |
| Improvised, and the reason was served or not | +14 or -16 |
| The men ran | -6 |
| Refused openly | -12 |
| Disobeyed in secret | -22 |
| Each lie | -8 |
| Each ignored demand | -4 |

| Standing of others | Change |
|---|---|
| General at Summa: held, gave up or lost the line | +6, -8 or -14 |
| Division General: each Order from above | [+6, -6, +14 or -16](#orders-to-a-division-general) |
| Division General who executes someone innocent | -20 |
| Company commander: a good day, disobedience, each lie | +5, -15, -8 |

| Trust and Fear | Trust | Fear |
|---|---|---|
| Losses under 25%, under 50%, under 75%, more | +10, 0, -12, -24 | 0 |
| A company hit by its own guns | -10 | 0 |
| A fair punishment, an unfair one | 0, -10 | +15 |
| A fair Execution, an unfair one | -5, -30 | +35 |

Each lie or disobedience adds 40% to the chance of a punishment.

## Orders to a Division General

[The generals above](sectors.md#generals-above-the-divisions) order a division to hold a line or to take a place. At midnight they judge its general by every Order that is at least 12 hours old, each once.

- **Obeyed:** the division's front is the line that it was told to hold, or the place that it was told to take is Finnish, or at least three companies were sent to attack it.
- **It ended well:** the division held out that day and lost fewer than 25% of its men. An attack that was ordered has to take the place.
- **A general who ignores an Order is right** if it ended well, or if a newer Order asks for what they did anyway. A general who goes further back than ordered is never right because of a quiet day.
- **Standing:** the same as for a Platoon Leader who obeys or improvises. Obeying is +6 or -6, and something else +14 or -16.
- **Removal:** a general whose Standing falls below 25 loses the Post. The player goes on as the officer who takes over, who has little skill and no Standing. That one can't be removed before they have earned some.

The generals above also pull a [broken division](long-war.md#broken-divisions) out and send another one to its line. Both are judged by where most of their companies are.

These rules hold for AI generals too. What they do about the Orders of a player who is their Corps General, and what they write to them, is in [The Corps General](corps.md).

## Units under a Division General

The rules above hold for the nine companies of a Sector too, with a few differences. [The Situation Map and the Sector](situation-map.md) has the rules for the map.

- **Orders:** defend a place, withdraw to a place, attack or counterattack a place, send a Patrol to a place, or report now. The Staff turns each into Orders for the company's six platoons.
- **Runners** take longer the farther they go, about 30 minutes to the front.
- **Where a company is:** the Situation Map shows where its platoons last reported, with the time. While Finns of another company or division can see a platoon, its place stays up to date without a Report. How many men and goods a company has still comes only from its Reports. Markers fade as the news of them gets old.
- **Commanders** each have their own Temperament, Standing, Trust and Fear, and can be removed or executed one by one. The 54 platoon leaders stay under them.
- **Sightings** can be wrong by accident or on purpose. A frightened commander may report too many enemies to get help, or hide that enemies got through.
- **Skill and experience** reduce the errors in a commander's Reports.
- **Trouble slows time:** a company that needs help, was broken through, pulls back, has men who ran or surrendered, failed in an attack, or refuses an Order. The same company does so once an hour at most. All other Reports arrive quietly, in the list and on the map.

## Regiment and battalion commanders

An Order to a company goes through the commander of its regiment, then the one of its battalion. A company of the group that covers the main line only has the commander of that group. Reports go up the same way, the lowest officer first.

- **Time:** they share the time that the Staff takes. Whoever leads better needs less of it.
- **Cautious:** lets an attack end 400 meters before the place, and writes of more losses.
- **Stubborn:** holds an Order to withdraw back for 40 minutes, and writes of fewer losses.
- **Steady:** passes everything on as it is.
- **How often:** at no Trust, half of all Orders and Reports that their Temperament would change. At the 50 that everyone starts with, a quarter. At 100, none. Good Judgement brings it down as well.
- **Out of Fear,** any of them leaves trouble out of a Report, writes of a third of the new losses and sees three times as many enemies. Whoever is afraid that day also keeps quiet about the Orders they change.
- **Companies that the player leads by hand** ([manual](command-levels.md#automation)) get their Orders as the player gave them.
- **What the player sees:** each Order on the Division General's screen lists who has passed it on, when, and what they changed. What they kept quiet about, and what they did to Reports, comes out in the table at the end of the day.
- **Standing:** it falls for what they did out of Fear, like that of a company commander who lies. What their Temperament does costs nothing. An AI general removes whoever falls below 25.
- **Removing or executing one** spreads Fear among all other commanders, as with a company's. Until the Replacement arrives, 20 to 35 minutes later, everything goes through unchanged.
