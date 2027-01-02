# First person

Andrew's decisions of 28 December 2026 for the Squad Leader, and for the Platoon Leader in first person. Step 11 of the [pilot plan](pilot-plan.md) builds them. Terms are in the [glossary](../CONTEXT.md). [First person, closer to a real shooter](first-person-feel.md) has the plan for phase 4.5.

## What is built

**The rifle**

- It looks like the [M/27 "Pystykorva"](https://www.jaegerplatoon.net/RIFLES2.htm), the most common rifle of the Finnish front-line infantry, with the two ears beside its front sight that gave it its name, Finnish for "spitz".
- The right mouse button looks over its iron sights.
- It is a bolt action rifle. The bolt takes 2 seconds, or 5 rounds fired take about 10 seconds. The magazine holds [5 rounds](https://en.wikipedia.org/wiki/Mosin%E2%80%93Nagant).
- An empty magazine takes a clip of 5 rounds in 5 seconds. One that is partly full takes single rounds, 1.5 seconds each.
- Every soldier with a rifle, on both sides, works the bolt and reloads in the same way. A Soviet manual expects [10 aimed rounds a minute](https://royallib.com/read/ministerstvo_oboroni_soyuza_ssr/nastavlenie_po_strelkovomu_delu_vintovka_obr_189130_g_i_karabini_obr_1938_g_i_obr_1944_g.html).

**Who hits**

- The bullet goes where the barrel points, within the 5 cm at 100 metres that no rifle is exact to. So whatever makes the player miss can be seen.
- The barrel sways, and the character's skill and nerves decide how far. Someone average sways by up to 0.8 metres at 100 metres on their feet, and by 40% less when they crouch.
- Running makes it three times worse, having no breath left twice, and not using the sights twice.
- **Resting:** V puts the weapon on the edge of a trench, the loophole of a bunker or a trunk within 1.2 metres, which leaves 30% of the sway. It ends when the player moves.
- **Breath:** Shift holds it over the sights for up to 6 seconds, which leaves a quarter of the sway. Afterwards the barrel sways up to 90% more until the player has caught it again, which takes 9 seconds.
- **Weight:** the barrel stays behind when the player turns and then swings back. The heavier the weapon, the longer that takes.
- **Recoil** follows from the [bullet](#bullet-drop) and the weight of the weapon. Half of the kick comes back by itself. The player pulls the other half down. Crouching and resting the weapon make it smaller.
- There is no crosshair.
- A bullet hits whatever is in its way first: a man, a tank, a tree or the ground.
- Soviets who attack other platoons can be shot too, in first person and from above. They [shoot back](#how-far-every-man-is-real).
- [Skill and experience](skill-and-experience.md#shooting) has the numbers for every soldier.

**The squad**

- The player can take over any of the 54 platoons and any squad in them.
- A platoon has 38 men: the Platoon Leader, a sergeant, two Runners and [four squads](#the-real-squad). The reserve is a fifth squad.
- The sergeant and the Runners stay close to the Platoon Leader. The sergeant takes over first when the leader falls.
- The platoon's Runners carry its Orders and Reports. Other men go only when both are away.
- The Platoon Leader's Orders are shouted or carried by a Runner. The Squad Leader answers, reports and can lie. Lies and a squad that leaves its line show up in the roll call at the end of the day.
- Whoever falls is the nearest living leader at the same level at once, [from zero](skill-and-experience.md#starting-from-zero). Nobody can take the same Post again on that day.

**The maps**

- The Squad Leader's map shows where the rest of the platoon is: the Platoon Leader, the other squads and the own one.
- The Platoon Leader's map shows where the rest of the company is, as last reported.
- Each map opens wide enough to have the whole platoon or company on it.
- **Enemies:** the Squad Leader's map shows those the platoon has seen in the last hour. The Platoon Leader's map adds those in their company's Reports, once these arrive.
- Both show the Order too. Flags, guns, other companies and what they report are only on the General's map.

**The weight of the weapons,** with rounds in them: [M/27 4.1 kg](https://www.jaegerplatoon.net/RIFLES2.htm), [Mosin-Nagant 4.0 kg](https://en.wikipedia.org/wiki/Mosin%E2%80%93Nagant), SVT-38 3.9 kg (from the [SVT-40](https://en.wikipedia.org/wiki/SVT-40)), [Suomi 6.2 kg with its drum](https://www.jaegerplatoon.net/MACHINEPISTOLS1.htm), [Lahti-Saloranta 9.8 kg and Degtyarev 11.9 kg](https://jaegerplatoon.net/LMG1.htm).

## Bullet drop

Built. Bullets fly, slow down and fall.

| | Finnish rifles (M/27, M/28-30) | Soviet Mosin-Nagant 1891/30 |
| --- | --- | --- |
| Bullet | [D166, 13.0 g](https://lapua.com/product/762-cal-d166-fmjbt-bullet-130-g-200-gr), used since 1936 | [Light ball L, 9.6 g](https://en.wikipedia.org/wiki/7.62%C3%9754mmR) |
| Speed at the muzzle | [about 700 m/s](https://forum.cartridgecollectors.org/t/patruunan-jva-0221-7-62-kiv-d166-suorituskyky/30743) | [865 m/s](https://en.wikipedia.org/wiki/7.62%C3%9754mmR) |
| Drag (G7 ballistic coefficient) | [0.224](https://lapua.com/product/762-cal-d166-fmjbt-bullet-130-g-200-gr) | 0.185 |

How far a bullet falls below the line of the barrel, and how long it flies:

| Distance | Finnish D166 | Soviet light ball |
| --- | --- | --- |
| 100 m | 11 cm, 0.15 s | 7 cm, 0.12 s |
| 200 m | 46 cm, 0.32 s | 31 cm, 0.26 s |
| 300 m | 1.1 m, 0.50 s | 75 cm, 0.41 s |
| 400 m | 2.2 m, 0.71 s | 1.5 m, 0.59 s |
| 500 m | 3.7 m, 0.95 s | 2.5 m, 0.79 s |

The table is calculated for -20 °C at sea level with the G7 drag curve. The heavy Finnish bullet starts slower and falls more, but keeps its speed better.

- **Flight:** a bullet moves through the air in every step, slows down and falls. It hits what is in its way then, so a running man has to be led.
- **Sights:** the rear sight gets a range, which the player sets with the mouse wheel, 100 metres at a time. Each bullet throws up snow where it lands, so the player sees how far off it was. The game never says how far away a target is, so the player judges it. Andrew decided this on 30 December 2026.
- **Everyone:** the AI on both sides aims with the same bullets, and their skill includes judging the distance.
- **Every weapon** that men carry follows this rule, not only the rifles.
- **Friends:** a stray bullet can hit whoever is in its way, on both sides. One in 20 does, because everyone uses folds in the ground that the game doesn't draw. AI soldiers hold their fire while a friend is in the way.

- **Hitting your own men** costs some Trust if it looks like an accident. Doing it again, or from close by, counts as murder. It depends on what others saw, and holds for AI soldiers too.
- **Help for a private:** an AI Squad Leader calls out the distance with the Order to open fire. How close he gets depends on his skill, so he can be wrong.

Andrew decided the last four on 30 December 2026.

## The real squad

- **Squad Leader:** a corporal with the weapon a real one had. A Finnish one carried [a rifle](https://www.jaegerplatoon.net/FORMATIONS3.htm). A Soviet one had [a self-loading SVT rifle](https://www.opoccuu.com/shtaty-strelkovyh-podrazdelenij-rkka.htm) by the table of April 1941.
- **Finnish platoon of 1939:** [a lieutenant, a sergeant, two messengers and four squads](https://www.jaegerplatoon.net/FORMATIONS3.htm). Two are rifle squads of 10 men with one submachine gun, and two are squads of 7 men with a light machine gun.
- The Squad Leader also has grenades and binoculars.

## Weapons

- The player can pick up any weapon from the dead of both sides, and their rounds, grenades and charges with it. It takes 3 seconds, and they leave their own weapon there. **Y** takes the weapon too, and **U** only the rest.
- Each side has its own: the Finns the M/27, the [Suomi M/31](https://en.wikipedia.org/wiki/Suomi_KP/-31) and the [M/26 light machine gun](https://en.wikipedia.org/wiki/Lahti-Saloranta_M/26). The Soviets have the Mosin-Nagant, the [DP-27](https://en.wikipedia.org/wiki/DP27), and a quarter of their squad leaders the [SVT-38](https://en.wikipedia.org/wiki/SVT-40).
- Someone with a rifle carries 55 rounds besides the 5 in it, about [one Finnish ration](https://www.oocities.org/finnmilpge/fmp_tuliannokset.html). An automatic weapon has 160 to 180 more.
- Everyone can run out of rounds. Once a man's pockets are empty, others bring him more, as long as his company has any. Between attacks, the whole platoon fills its pockets. [Logistics](logistics.md#what-the-pilot-uses) has the rules.
- A bunker on the line has a cache: a Suomi with its magazines, two grenades and two charges against tanks. It is gone when the bunker is destroyed.
- Each machine gunner has an assistant, one of the men the squad already has. He stays close, learns half as fast and takes over first. Andrew decided this on 30 December 2026.
- When both fall, the nearest man of the squad within 6 metres takes over the gun.

**Grenades**

- Squad Leaders have two. **J** throws one: the higher the player looks, the farther it flies, up to 37 metres.
- It bursts after 5 seconds and hits friend and foe. In the open and among trees it kills most men within 4 metres, and hardly anyone beyond 10. Trenches stop most of its splinters: there it only kills within about a metre. [Finnish stick grenades](https://www.jaegerplatoon.net/GRENADES2.htm) are the model.
- AI squad leaders throw theirs at enemies between 10 and 30 metres away, but not where their own men are.

## Wounds

- A hit to the head or chest kills 85% of the time. Otherwise it counts as one to the arm.
- A hit to the leg halves their pace, and one to the arm leaves 60% of their aim, until they are bandaged. **7** puts on a bandage. That takes 10 seconds of standing still.
- Health doesn't come back by itself. A third hit is too many for anyone.
- The same goes for every man on both sides. The AI puts on a bandage once no enemy is within 60 metres.

## Commanding the squad

The player looks at a place and presses a key. The keys match the Platoon Leader's. The commands are:

- Go there
- Attack
- Follow me
- Keep down
- Open fire
- Hold fire

## Orders to a squad

- **Shouting:** the Platoon Leader shouts to squads that can hear them. The more noise there is, the shorter the distance. In a silent wood it is about 130 metres, and next to gunfire only a few.
- **Runner:** as soon as there is shooting or shelling, or when the squad is too far away, a Runner carries the Order.
- **Both ways:** Reports go back up the same way.
- The Squad Leader can obey, improvise or refuse, with the same effect on Standing as at [other levels](orders-and-reports.md#obeying-improvising-and-refusing).

The distances are worked out from a [table of voice levels](https://engineeringtoolbox.com/voice-level-d_938.html): a shout is 60 dB at 7.3 metres and loses 6 dB each time the distance doubles. Silence is taken as 35 dB.

## The Soldier

The player can be any living man of any squad, except its leader and the radio man. Tab goes on to the Soldier after the Squad Leader, in the same squad. A soldier commands nobody and sends no Reports, so the keys for that do nothing. Whoever falls is another soldier at once.

**Orders and jobs**

- The Squad Leader's Order is the squad's: hold here, go there, attack, follow, keep down or hold fire. The screen shows it and says so when it changes.
- The Squad Leader also sends single men off: with a message to the Platoon Leader, for rounds 25 metres behind the Platoon Leader, or after a tank within 150 metres. The rounds fill the pockets of the whole squad.
- In a fight, the Squad Leader looks for someone every 3 to 8 minutes. In quiet hours it is every 1 to 3 hours.
- The worse the player's Standing, the more often the job is theirs: always at 0, and one time in ten at 100. In a fight, only someone below 40 is sent with messages or for rounds.
- A job has to be done in the time it takes at 1.5 metres a second there and back, plus 2 minutes.

**Standing**

| What the soldier did | Standing |
| --- | --- |
| Did a job | +5 |
| Didn't do a job in time | -10 |
| Was more than 40 metres from the squad for a minute, without a job | -5 |
| Ran from the enemy | -20, once a day |
| A day without any of these three faults | +5 |

At night, a day with a fault is punished if Standing is below 40. The punishment is a warning. Whoever ran can be executed instead, and the lower the Standing, the likelier it is.

A player who becomes someone else and then this soldier again on the same day still has his job and all that he has done. At night he is judged for that day, whoever the player is by then.

**Running away**

- During an attack, a man runs alone once he is 20 metres farther back than the rest of his squad, without a job.
- Whoever sees him shouts. He has 5 seconds to turn back. After that, his own squad and everyone else close enough to see him shoot at him, until he turns back.
- The same goes for the AI's men, on the Finnish side. The better a man's Morale, the likelier the shout stops him.
- When the whole squad has run, nobody shoots at them.

## Runners you can see

Runners are real men who run across the Sector: from Headquarters to the platoons, from a platoon to its squads, and back. The player sees them come and go, and sees when one is killed.

- One from Headquarters comes into sight 60 metres behind the Platoon Leader. Farther back, his way is [calculated](orders-and-reports.md).
- One who has brought an Order waits 30 seconds for a Report to take back.
- One who is killed never hands over his message. The Platoon Leader sends another a minute later.

## What is on the screen

- Enemies are never marked.
- [The screens](screens.md) has the rest of the layout.
- The player has a compass, binoculars and a paper map of their own platoon or company, with the enemies it reported.

## How far every man is real

Within 1 km of the player, every soldier of both sides fights as a single man. Farther away, battles are [calculated](adr/0002-full-detail-only-near-the-player.md).

- A fight becomes real when it is within 1,000 metres of the player, and stays real until it is 1,200 metres away.
- Men shoot from one fight into the next when they see an enemy there. So Soviets who attack others shoot at the player, and the squad shoots at them.
- Soviets and Finns whom nobody fights are real too, as soon as they come within 250 metres of one of the player's men, until they are 350 metres away. Anyone can shoot at anyone they see, wherever both are.
- Nobody jumps or vanishes. Whoever takes a group over, in a fight or out of it, begins with its men where they are, and from there they walk, or run at up to 4 metres a second. Soviets who have been beaten back or have got past the trench stay in sight and walk on.
- Nobody moves in a block. Each squad keeps together and apart from the others, and every man goes his own way and at his own moment.
- With enemies within 300 metres, a squad runs while two others lie or kneel, and then the next one runs. A few men in each are always late.
- Shots at the player, or at a man of their squad within 100 metres of them, bring the clock back to normal speed with a warning.
- Soviets who only march stay on their feet until someone shoots at them. Then they take cover for two minutes.
- Men run for shell craters, trunks and the corners of houses within 4 metres of their way, and get down there. They go around trees and houses instead of through them. How often the AI hits them stays the same, but a bullet from the player's rifle passes over whoever is low enough.
- Attackers in a fight weave up to 3.5 metres to either side, and kneel or lie down where they stop to shoot.
- Behind a barrage, attackers come up to about 100 metres from the trench in time, and set out from there.
- Soviets who see an enemy need 2 to 8 seconds before they shoot. They go after him for up to 150 metres from where their group is. Half of them move while the others shoot, if their leader is good enough.
- They look for a minute where shots have come from, if they can't see who fired. The shots have to be within 110 metres of them, and not from a trench.
- From 16:00 to 08:15 it is dark, and men, tanks and bunkers see others within 44 metres instead of 110, as far as the player does. Whoever has just fired is seen by his flash for 3 seconds, as far as by day.
- Soviets go for whoever their tank fires at. A platoon on the march that they shoot at from up to 250 metres is told of Soviets ahead, and fights them there.
- Men who keep down and are quiet are only seen within 25 metres. When an enemy is that close, they shoot without an order.
- A squad that follows the player stops in turns to shoot at whoever it sees.
- Tanks and anti-tank guns fire into other fights too, at whoever they see within 1 km. Charges work only against the tanks of the player's own fight. The two men whom **G** sends after a tank wait in cover until it is within 45 m, and the game says so, or why nobody can go.
- A Finnish platoon that attacks shoots from 55 metres first. It goes in once fewer than 0.45 Soviets are left for each of its men, or after 5 minutes.
- An attack that gets nowhere in 30 minutes is called off.

## Look and sound

Both views use one set of simple low-poly models. The dead stay on the ground, with a little blood and no gore. Men and trees far away have fewer corners, so that the battle runs at 60 frames a second.

- Snow falls, the low winter sun throws long shadows, and shells throw up earth and smoke.
- From 16:00 to 08:15 men fade into the dark at 44 metres, 40% of how far their rifles reach. From above, living Soviets are only drawn within 44 metres of a Finn then. Muzzle flashes, tracers and explosions are seen from farther off.
- Shots and shells sound from where they are, and later the farther off they are: sound travels 320 metres a second. From far away only the deep notes and the echo are left.
- A bullet that passes within 4 metres is heard.
- The fight can be heard at normal speed only.
- An Order to the Platoon Leader rings the field telephone, unless a shell has cut the wire. Reports arrive without a sound.
- **Sound** in the Menu turns all sound on or off.

[Models and sounds](assets.md) lists every one of them, with its source and license.
