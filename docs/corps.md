# The Corps General

A Corps General commands whole divisions from a map. They know only what the Division Generals write. The player can lead any corps on the front, chosen at the start of a War or at any time in it, with the buttons at the top left of the map. From a Post in a division, they take the corps of that division, or another one if it is straight under the army. What a corps thinks of them is kept for when they come back. Step 9 of [the plan](winter-war-plan.md#9-corps-general-and-army-general) has what comes next: the Army General.

## What they see

- **The map** shows each division where its last Report said it was, the line it said it holds, and the Strategic Points it said it has lost or taken. There is no word about how the front really stands.
- **Reports** come from each division every six hours, and within the hour when something has gone wrong. They take as long as the Staff of the division needs.
- **A Report** has the line, the men who are left, the losses of the day, the enemies, and one word about it all: the division holds, needs help, was broken through, or asks to be pulled out.

A Report can be wrong in three ways:

- **They miscount.** A general with average judgement is up to 30% off when they count the enemy. Skill makes it less.
- **Their Temperament shows.**

| Temperament | Counts the enemy as | Asks for help from | Losses they write |
| --- | --- | --- | --- |
| Cautious | 140% | 0.9 Soviets for each man | 150%, and 2 more |
| Steady | 100% | 1.2 | 100% |
| Stubborn | 70% | 2.4, and hides a breakthrough below 1.2 | 50% |

- **They lie** if they fear the Corps General. Then a division in trouble "holds", with half the losses and half the enemies. The Staff of the corps finds out after one or two days.

## What they can do

| Order to a division | What it means |
| --- | --- |
| Hold a line | Stay there, or go there first |
| Attack a Strategic Point | Also one in the area of another division |
| Take over a line | The other division leaves its line once this one is there, fills up behind the front, and comes back when it has 75% of its men |
| Wait in reserve | Leave the front for the nearest station behind it. The line is open then |

- **Remove a general:** someone else leads the division at once. The others fear the Corps General 15 more, and trust them 10 less if the one removed had done nothing wrong.
- **Ask the army for a division:** the General of the Army lends one that is straight under the army, has almost no enemies and at least 75% of its men. It stays with the corps. They lend nobody to a corps that can hold out, or to a Corps General with a Standing under 35. When the War begins, the 1st Division is the only one under the army.

- **Send aircraft:** all of the corps are theirs to send, and the divisions ask for them. [The air](air.md#who-decides) has the rules.

Only whole divisions move. While the player has the corps, no AI gives its divisions Orders, and no broken division is pulled out by itself. A division that is automatic [from above](command-levels.md#automation) still gets its Orders from the AI.

## What a Division General does about an Order

They have something against an Order if there are too many enemies for each of their own men where they are sent:

| Temperament | Attack, go ahead or take over a line | Stay | Go back |
| --- | --- | --- | --- |
| Cautious | From 1.5 | From 2.5 | Never |
| Steady | From 2.5 | From 4 | Never |
| Stubborn | From 4 | From 8 | Under 1, because they could hold the line |

Nobody minds a rest. Better judgement brings everyone closer to a steady general. The more they have against it and the less they trust the Corps General, the more likely they resist. Then they do one of these:

- **Say that they obey, and don't,** if they fear the Corps General enough to lie.
- **Obey after all,** if they are afraid. Nobody with a Fear of 50 or more refuses.
- **Put it off** for 6 to 12 hours.
- **Refuse,** if what they have against it weighs at least 75%.

What a day does to their Standing and Trust is the same as [for the commander of a company](orders-and-reports.md#how-much-a-day-changes).

## The General of the Army

Every evening at 21:00 the General of the Army writes what the corps has to do: take back a place, or hold a line behind which no division may go. It comes from the same [plans](sectors.md#generals-above-the-divisions) that the AI makes for the divisions, and looks only at those with enemies.

The evening after, they judge the corps by it, if it had at least 12 hours. Obeying changes the Standing by +6 or -6, and something else by +14 or -16. Below 25 the player loses the corps and goes on as the officer who takes over, with no Standing. That one can't be removed before they have earned some.

## Time

The nights pass by themselves. The clock goes back to normal speed for trouble in a division, a division that asks for aircraft, an Order from the army or its answer, and for nothing else. When one division of the corps has given up, the War goes on with the others.

A Corps General whose division is wiped out or surrenders goes on with the others. Once none is left, they are the general of the nearest division elsewhere, whom nobody knows yet.

## Chosen by Claude

Andrew chose that a Corps General moves whole divisions only. The rest was chosen while it was built: every number on this page, the six hours between Reports, who lends a division and when, that the Strategic Points on the map are only as the Reports have them, and that nights pass by themselves.
