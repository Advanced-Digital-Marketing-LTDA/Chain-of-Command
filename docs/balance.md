# Balance

How a War on the whole border that nobody plays compares with the real one, and how to check that. It is only for one's own machine, never for GitHub. The rules for the end of a War are in [Winning the war](winning.md).

## The goal

- **Who wins:** the Soviets take Helsinki in 3 of 4 Wars, and are held in the others. Of 30 Wars that is 23. Fewer than 20 or more than 27 is too far off. [Step 13](winter-war-plan.md#13-balance-and-playtest) tunes that, and every value below was tuned while holding Viipuri was enough to win.
- **Like the real war:** the same things happen at about the same time, and cost about as much.

| What happened | The real war |
| --- | --- |
| The covering groups are back at the main line | [By 6 December](https://en.wikipedia.org/wiki/Winter_War) |
| The Soviets break through the main line | [About 13 February, two days after the great attack began](https://warontherocks.com/2023/02/breaking-the-mannerheim-line-soviet-strategic-and-tactical-adaptation-in-the-finnish-soviet-winter-war/) |
| They reach the suburbs of Viipuri | [5 March, and they hadn't taken the city on 13 March](https://en.wikipedia.org/wiki/Winter_War) |
| Finns lost on all fronts | [About 70,000 dead, missing and wounded](https://en.wikipedia.org/wiki/Winter_War) |
| Soviets lost on all fronts | [321,000 to 381,000](https://en.wikipedia.org/wiki/Winter_War) |

That is about one Finn for every five Soviets.

## What may change

Skill, tactics, Morale and other modifiers. **Never the numbers of men or material**, which are those of [the real forces](real-forces.md). What one shot does may not change either, because fights that are calculated as a whole have to go like those that are calculated man by man.

## How to check

`cargo build --release --example balance` first. Then:

- **After a change, about ten minutes:** `balance check <folder>` goes on for five days from each of four saved Wars: the border, the first attack on the main line, the day before the great attack of February, and the fight for Viipuri. Compare its RESULT lines with those from before the change. Skill is saved with a War, so a change of Skill only shows in a new one.
- **At night:** `balance war <seed> <folder>` plays a whole War up to 31 March 1940 and saves it at these four points. Run as many as fit into eight hours, at most 30, and only if something changed that day that matters for the balance.

## What was changed

Played with the same seeds before and after, from 1 to 2 January 2027:

| What | Before | Now | Why |
| --- | --- | --- | --- |
| Skill of the Finnish leaders | 60% | 75% | The Finns lost one man for two Soviets |
| Skill of the Soviet leaders | 30% | 20% | The same. Everyone gains 1% a day, so by February they are far better |
| A Finnish division goes back to the next line | After two evenings with Soviets behind its line | After four, without those of days when they rest | The main line was left in December in 2 of 3 Wars. The real order came [four days after the breakthrough of 11 February](https://fi.wikipedia.org/wiki/Mannerheim-linja) |
| A Finnish division takes back what it has lost | Under 1.2 Soviets for each Finn | Under 0.6 | One day of such attacks cost a division 1,350 men |
| A Finnish division goes ahead to the line before | Under 0.5 Soviets for each Finn | Under 0.2 | Divisions left the main line in December |
| Soviet attacks that take nothing | Went on every day | Are called off for ten days under the worst leaders and two under the best, and then twice as long each further time | One division lost 5,000 Soviets in a day. The real Soviets prepared from late December to February |
| When they are called off | Never | After losing 3% of their men with the worst leaders, 23% with the best | So that the attack of February goes on for longer than those of December |
| Soviets that come at a division at once | 6,000 | 6,000 under bad leaders, 13,500 under the best | Divisions with tens of thousands of men attacked with 6,000 in February too, and never took Viipuri |
| Pace on mined roads before the main line | 35% | 15% | The covering groups were gone by 4 December |
| An enemy close to a truck stops it, each minute | 30% | 10% | One division had 2 of 36 trucks left on 18 December, and up to 650 of its men fell sick in a day |
| Lost trucks that are replaced each night | One | A twelfth of all trucks, so three of 36 | The same |
| Trucks keep away from where others were lost | Never | For a day | The same |
| Fuel for each truck and day | 100 kg | 350 kg | Trucks stood still on the long roads |

## Results

Three Wars from 29 January 1940 on, with everything in the table, on 1 January 2027. Until 29 January they were played with up to 6,000 Soviets at a time under any leaders.

| Seed | Soviets had held Viipuri for 24 hours | Finns lost | Soviets lost |
| --- | --- | --- | --- |
| 1 | 5 March | 48,200 | 245,100 |
| 2 | 20 March | 58,900 | 284,200 |
| 3 | 14 March | 48,200 | 232,000 |

A whole War with seed 4, from 30 November on with everything in the table: the Soviets had held Viipuri for 24 hours on 27 February.
