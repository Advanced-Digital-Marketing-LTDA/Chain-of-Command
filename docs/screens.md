# The screens

Andrew's decision of 1 January 2027: every command level gets a new screen, because the old ones had "gotten very cluttered". Words in capitals are in the [glossary](../CONTEXT.md).

## One layout for every Post

- **Top bar:** the time and weather, pause and speeds, how the front stands, all seven Posts, each leader's with the military sign of what they lead, and the Menu. The Menu holds Save, Load, Causes, Automation, sound, and colors for color blindness. The frame rate is always next to the clock.
- **Top left:** who the player is, their Order, and what others think of them.
- **Middle:** the map or the battlefield. It gets all the room that is left.
- **Right:** details.
- **Bottom:** what the player can do. Each button shows its key.

Gold marks whoever the next Order goes to, and nothing else on the map or the buttons. Red words are for what can't be undone.

## By Post

- **Supreme Commander:** the same tabs as the generals below. Orders holds the objectives, who goes after the next one, and its days. Air also sends aircraft to another corps, and Overview has every general, who can be removed there. Below the map is the share of new men and Supply that each part of the border gets.
- **Army, Corps and Division General:** the right side has tabs. Orders is about the chosen unit, Reports counts what has come in since the player last looked, Air has the aircraft, and Overview holds the weather, the supplies and who commands. N goes through them.
- **Division General:** Orders shows the commander of the chosen regiment, battalion or company, and under each Order who has passed it on and what they changed.
- **Corps General:** the Air tab also holds the requests for aircraft, when it is good to fly, and what is planned. A click on the map for an Air Mission opens its plan there: how many go, when, and what they do in bad weather. The tab counts requests and reports that have come in since the player last looked.
- **Aircraft:** the maps of all three generals show every flight over the front, with its mission and how many aircraft it has. The Air tab lists the Air Missions underway and how many aircraft are left: of every corps for the Army General, and of the own one for the others. Below them, "Back from Air Missions" tells what each one did in the last day, the newest five first.
- **Platoon Leader:** each squad has a card with its men and Morale. I opens everything about the platoon, and H lists every key. An Order that waits for an answer darkens the rest of the screen.
- **Squad Leader and Soldier:** only the Order, the compass and the weapon are on the screen. While the mouse turns the player's head, the top bar shrinks to the time, the weather and the speed. Pausing brings it back.

## The map

- The Signs button (F8) explains every sign that the map can show. The maps of the Corps General and the Army General have one too.
- A major Strategic Point is a white star on a disc in the color of whoever holds it. A minor one is a small dot on the maps of the Corps General and the Army General, and a flag on the Division General's, where major ones have the flag too and say "major point". The tooltip says which one it is.
- Surrounded Soviets have a blue ring around them with teeth that point inward. Overview says how many they are.
- The lists of divisions are sorted by part of the border, and the map of a general opens on the part where the chosen division is.
- Paved roads are orange with dark edges, and dirt roads are thin and brown. Railways are black and white. Trenches are blue with teeth towards the enemy, and a line that the division can go to has gaps.
- Every line has a name of its own, such as the Summa line, after a place on it or near it. It stands along the line on every map, on the buttons, and in Orders and Reports. Two divisions only share a name where they share the line. The name of a corps's line goes from west to east, or from south to north where it is longer that way, such as "Kuolemajärvi to Oinala", and each part has its own name on the map.
- The maps of the Corps General and the Army General show every line that the chosen unit can hold: a thick one where it stands, and thin ones where it can go.
- Woods are green, open ground is white, swamps are olive, and villages and towns are peach. Water is blue, and paler the more its ice bears. Light and shade show the hills.
- "Red-green color blind" in the Menu gives the ground other colors, which differ in how light and how blue or yellow they are. The game remembers it. Every map takes its colors from `game/map_colors.gd`.
- Stations have the front of an engine, the division's supply depot has three shells, and airfields have an aircraft between two runways. Trucks look like trucks, and a column of sleds is a horse with a loaded sled. Trains have an engine and two wagons, hollow while they wait.
- Bombers, fighters and reconnaissance each have their own aircraft, with bombs, a gunsight or an eye beside it. Forts are walls with a gun and an anchor.
- All maps draw these signs with `game/map_signs.gd`. A new one is a function there and a line in the list.
- From afar a company is one small sign. Its platoons appear when the player chooses it or zooms in.
