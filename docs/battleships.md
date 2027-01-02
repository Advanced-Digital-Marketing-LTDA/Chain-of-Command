# The battleships and the coastal fort

On 2 January 2027 Andrew asked for the Soviet battleships off Koivisto: their fight with the coastal guns, and Air Missions against them (COC-133). All numbers are in `crates/simulation/sectors/navy.json`. Words in capitals are in the [glossary](../CONTEXT.md).

## What really happened

The sources are older than six months, because nobody has written anything newer about it.

| Day | Ship | What it fired | What came of it |
| --- | --- | --- | --- |
| 10 December 1939 | Oktyabrskaya Revolutsiya | 60 shells | One gun of the fort knocked out |
| 18 December | Oktyabrskaya Revolutsiya | 209 shells in about 2 hours | The fort fired 58 shells back. No ship was hit |
| 19 December | Marat | 136 shells in about 30 minutes | One gun buried. The fort fired 35 shells back |

- The days and shells are from [a Russian study of the fort](https://naval-manual.livejournal.com/58130.html) (2019). Other trips were called off because nobody could see the fort.
- On 19 December [35 bombers with 52 fighters](https://militera.lib.ru/h/shirokorad1/9_09.html) bombed the fort too.
- Near misses [drove the ships off](https://en.wikipedia.org/wiki/Battleships_in_World_War_II), and then the gulf froze.

## The rules

- **Two ships,** the Marat and the Oktyabrskaya Revolutsiya, lie at Kronstadt. From 10 December 1939 on, one of them at a time comes to shell the fort Saarenpää at Koivisto. It leaves in time to be there an hour after the light comes, and the same ship rests for 4 days in between.
- **They stay at home** while any ice is on the sea, in a storm, if the forecast is a sight of less than 10 km, or once the Soviets have the fort.
- **The ship** steams at 14 knots, and fires from 18 km south of the fort for up to 2 hours. It fires 1.8 shells a minute, and one in 200 silences a gun of the fort for 3 days.
- **The fort fires back** with every gun that works, 0.6 shells a minute with all six. One in 100 hits, and one in 10 lands close.
- **The fort has one set of guns.** While it fires at a ship it doesn't fire for the divisions, and the other way round. With fewer guns, a mission for a division takes longer.
- **It keeps 400 of its 815 shells for ships** until the sea freezes or both ships have sunk. The divisions can ask for the others.
- **A ship turns back** after one hit, or after 5 shells and bombs that land close. Otherwise it goes home when its time is up, in the dark, or when it can't see the fort any more.
- **Damage stays.** A shell of the fort counts 225 kg and a bomb 100 kg. A damaged ship fires less. In the harbour 25 kg are repaired each day, and a ship with half of the damage that sinks it doesn't come. At 2,500 kg it sinks, and never comes again.

## Air Missions against ships

- **The Corps General** sends bombers with "Ship attack" (B) and a click on the ship. Fighters can go along as an escort. Everything else is as for [any Air Mission](air.md#the-air-missions).
- **Only ships in sight can be picked.** The lookouts of the fort see them up to 30 km away.
- **The bombers go to where the ship fires from,** and find it within 10 km. If it has left, they report that they found no ship.
- **Each bomb counts for itself** and falls up to 300 m from the middle of the ship, which is 185 m long and 27 m wide. On a clear day about one bomb in 57 hits, and one in 8 lands within 50 m. The planner says what to expect before anyone goes.
- **The ship fires back** with 6 anti-aircraft guns.
- **The AI's Corps General** whose corps has the fort sends every bomber that is free, with up to half of the fighters, in good weather to fly.

## On the screen

- **The maps** of every general show the ship with its name and what it does.
- **The Air tab** has a list, "Soviet battleships": those in sight, and how the last fights ended.
- **Alerts:** the Division General at the fort and every Corps and Army General hear when a ship comes, turns back or sinks.
- **[What led to what](causes.md)** tells each step.

## In IL-2

`CoC_ship_attack_test.mis` is a mission for [IL-2 1946](il-2.md): the player escorts three Blenheims against the Marat and two destroyers off Koivisto. It was written by hand and waits for Andrew to fly it. This game doesn't read results from IL-2 yet: that is COC-128.

## Worked out from the sources

- **The ship's rate of fire and hits:** 405 shells in about 224 minutes silenced two guns.
- **The fort's rate of fire:** 93 shells in about 150 minutes, with one gun of six out.
- **The size of the ships,** and [their 6 anti-aircraft guns](https://en.wikipedia.org/wiki/Russian_battleship_Gangut_(1911)).

## Chosen by Claude

Andrew hasn't confirmed these.

- One in 100 shells of the fort hits and one in 10 lands close. No shell hit in the War
- 5 near misses, 2,500 kg until a ship sinks, and 25 kg of repairs a day. Three bombs didn't sink the Oktyabrskaya Revolutsiya [in September 1941](https://en.wikipedia.org/wiki/Russian_battleship_Gangut_(1911))
- 3 days until a silenced gun fires again, and 4 days of rest for a ship
- 400 shells that the fort keeps for ships
- That the anti-aircraft guns hit as often as those of 40 mm, because no source says how many shots the real ones of 76 mm needed
- That bombers find a ship within 10 km
- That one ship comes at a time, without the destroyers that came along
- That the ships go for Saarenpää only
