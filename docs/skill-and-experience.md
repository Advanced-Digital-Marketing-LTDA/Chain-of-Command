# Skill and experience

Andrew settled these rules on 27 December 2026. [CONTEXT.md](../CONTEXT.md) defines the terms.

## What they are

- A Skill is how good someone is at one thing. It starts different for everyone.
- Experience is what someone has lived through. It makes their Skills grow.
- Every man in the platoon that the player leads has them, and so do every officer and the player's own character. Every other platoon, and every group of Soviets, has one number for the experience of its men, as with [Morale](morale.md).

## Skills

- Soldiers have three: shooting, fieldcraft (staying hidden and using cover) and nerve (Morale falls more slowly).
- Officers have three more: leading (keeps up their men's Morale), judgement (when to hold, fall back or ask for help) and reporting (fewer wrong numbers and places).
- Jobs have their own. Radio men garble less, engineers repair faster and machine gunners hit more. They get better by doing the job, and a machine gunner's assistant learns half as fast as he does. A veteran is twice as good at his job as whoever replaces him. Andrew decided this on 30 December 2026.
- The Finns start a little better in fieldcraft and nerve, because they know the woods and the cold. They also [shoot better](#shooting).

## Shooting

- **Every soldier has a skill** at shooting, on both sides. It decides how often they hit, for the player's character too.
- **Finns** hit 20% more often than average, and **Soviets** 20% less often. That makes a Finn half again as good.
- **Every day** makes each soldier 1% better, on top of what fights teach.

The sources support the direction, and the 20% is the game's own number:

- Finns were [better marksmen on average](https://content.e-bookshelf.de/media/reading/L-7703991-779c58a0ee.pdf).
- The Soviet artillery chief Voronov noted [how thoroughly the Finns trained to shoot](https://www.americanrifleman.org/content/snipers-below-freezing-an-assessment-of-finnish-soviet-sniping-in-the-winter-war/).
- The Red Army's own Order 113 of December 1938 complained that [its men were badly trained to shoot](https://en.topwar.ru/140772-odnim-mahom-vermaht-pobivahom-ili-rkka-v-1938-godu.html).

## Tactics of a soldier

Every AI soldier on both sides fights as well as their shooting, fieldcraft and experience allow. Someone average and new is 100%, compared with their own side.

| | Poor, below 95% | Usual | Very good, from 125% |
| --- | --- | --- | --- |
| Opens fire with a rifle | from 149 metres | from 110 metres | from 77 metres, and only at what they see |
| Cover | stays in the open and on their feet | uses it | uses it |
| After a shot | stays | stays | moves 1.5 metres aside for 3 seconds, and is hit 40% less often meanwhile |
| Going for a tank | straight at it | straight at it | around its side and up from behind |

A tank's crew sees nobody more than 120 degrees from where its gun points.

## Experience

- It comes from surviving attacks, bombardments and Patrols. Hard fights teach more than quiet ones, and killing alone teaches nothing.
- The first few fights teach the most. A veteran is about half again as good as a new man.
- New men bring little, so a platoon that is filled up with them gets worse until they have fought. They learn faster next to veterans.

## Commanders

- The generals of both sides have a skill that starts from who really commanded. It grows by 1% per day in the pilot, and by 1% per battle in the wider game.
- An AI general uses good tactics more often with it. For the player, both count: their decisions and their character's skill, which speeds up the Staff and steadies the men.
- [The Situation Map and the Sector](situation-map.md) lists the tactics and their effects.
- Soldiers get tactics of their own [later](pilot-plan.md#later-tactics-by-skill-on-the-ground).

### Squad leaders

- Each does three things right or wrong: he keeps his men spread out, lets half of them fire while the others move, and picks a good place for the machine gun.
- A trained Finnish one does each of them right 60% of the time and a Soviet one 30%. Experience adds up to 30%, and his Standing with his men up to 20%.
- Men stand 2.6 metres apart in a squad that is led well, and 1.3 metres in one that isn't.
- Whoever runs while the other half fires is hit 25% less often.
- A machine gun in a good place reaches 80 metres with its bursts, and 50 metres from any other.
- The next man takes over when a leader falls. He knows half as much.

## The player's own character

- Their Skills and experience change what they do themselves: how well they shoot, how hard they are to see and hit, and their own nerve.
- Their leading steadies their men, and squads follow them faster.
- **Aim** decides how far their shots go astray, **hiding** how often they are hit, and **stamina** how long they can run. All three grow with experience.
- A Replacement starts [from zero](#starting-from-zero). The men keep their own experience.

### Stamina

- Everyone on both sides loses their breath when they run faster than 2 metres a second. Someone new can run for a minute, a veteran for a minute and a half, and someone who starts from zero for half a minute.
- Out of breath, they slow down to about 2 metres a second. It takes 90 seconds without running to get all of it back.
- Nobody loses their breath on the march.

### Starting from zero

When the player's character falls, the player is at once the nearest living leader at the same level: another Platoon Leader, or another Squad Leader, usually in the same platoon. The War pauses until they are ready. After a Removal or an Execution, the same happens at midnight.

- **Skills:** they start at half of what a new Finn has, and catch up with experience. Their nerve is as weak as anyone's.
- **Standing and Trust** start at 0. Squads take up to 20 seconds to do what they are told, and refuse half of it. A day with few losses brings 10 Trust, so they stop refusing after about three.
- **Punishment:** until they have earned a Standing of 40 once, only lies and disobedience are punished.
- **What it costs:** in 60 test attacks by 110 Soviets with three tanks on a platoon whose leader stands still, a veteran whom his squads trust beats 40, a new leader 33 and one who starts from zero 21.
- **The dead stay dead:** a War in which death is permanent can't go back to an earlier save. Its save is written over when the player falls, loses their Post or closes the game. Saves of other Wars are left alone. Free reloading is a choice at the start of a War.

## What the player sees

- A Platoon Leader sees a word for each squad: green, seasoned or veteran.
- Platoon Leaders and Squad Leaders see their own aim, hiding and stamina from 0 to 100. Someone new has 50 and a veteran 100.
- A Division General sees the officers' service records, and how many fights a company has been through.

## When it comes

- Part 2 of the Division General's sector has the experience that steadies Morale.
- Part 3 has the Skills, together with the company commanders' own Standing, Trust and Fear.
- The jobs' own Skills come later.

## What part 3 uses

- Everyone starts within 20% of average in each Skill. The Finns are 10% better at fieldcraft.
- An attack teaches a new man 12% of what there is to learn, and up to 42% if it costs many of his comrades. A lost attack teaches as much, to the player's own character too. A Patrol teaches its company 15%, and a fight teaches an officer 15%.
- Shells teach a little too: half a percent for every one that lands close to a man in the player's platoon.
- Someone is seasoned from 25% on and a veteran from 60%.
