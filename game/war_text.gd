class_name WarText
## The words for everything the simulation names.

const SECTOR := "Sector %s\n"
const TASKS: Dictionary[String, String] = {
	"hold_until_dark": "Hold the tree line until dark, at 16:00",
	"hold_until_noon": "Hold the tree line until noon, then withdraw",
	"hold": "Hold the tree line until another Order comes",
	"withdraw": "Withdraw from the tree line now",
	"send_report": "Send a Report at once",
	"defend": "Hold the ground %s",
	"attack": "Attack the Soviets %s and take that ground",
	"withdraw_to": "Pull back to the ground %s and hold it",
	"squad_hold": "Hold the line %s",
	"squad_withdraw": "Pull back to the place %s and hold it",
	"squad_follow": "Follow me",
}
const ARMS: Dictionary[String, String] = {
	"m27": "an M/27 rifle",
	"mosin": "a Mosin-Nagant rifle",
	"svt38": "an SVT-38 self-loading rifle",
	"suomi": "a Suomi submachine gun",
	"lahti_saloranta": "a Lahti-Saloranta light machine gun",
	"degtyarev": "a Degtyarev light machine gun",
}
const UNITS: Array[String] = ["1st Company", "2nd Company", "3rd Company", "4th Company", "5th Company", "6th Company", "7th Company", "8th Company", "9th Company"]
const BATTALIONS: Array[String] = ["1st Battalion", "2nd Battalion", "3rd Battalion"]
const PLATOONS: Array[String] = ["1st Platoon", "2nd Platoon", "3rd Platoon", "4th Platoon", "5th Platoon", "6th Platoon"]
const REGIMENT := "Infantry Regiment 15"
const REGIMENT_NUMBER := "15"
const ROMAN: Array[String] = ["I", "II", "III"]
const UNIT_TASKS: Dictionary[String, String] = {
	"defend": "Defend",
	"attack": "Attack",
	"withdraw_to": "Withdraw to",
	"patrol": "Send a Patrol",
	"send_report": "Send a Report",
	"hold": "Hold",
	"send_platoon": "Send to",
	"platoon_attacks": "Attack",
}
const DIRECTIONS: Array[String] = ["east", "north-east", "north", "north-west", "west", "south-west", "south", "south-east"]
## Whoever is this close to a place is at it.
const AT_WITHIN := 250.0
static var _names: Array = WarSession.terrain().names
const REASONS: Dictionary[String, String] = {
	"hold_until_dark": "so the next line behind you can be finished",
	"hold_until_noon": "so the guns behind you can get away",
	"hold": "so the companies beside you aren't cut off",
	"withdraw": "so your men can fight tomorrow",
	"send_report": "so Headquarters knows where you stand",
	"defend": "so your company's line has no gap",
	"attack": "so your company can throw the Soviets back",
	"withdraw_to": "so your company isn't cut off",
	"squad_hold": "so the platoon's line has no gap",
	"squad_withdraw": "so your squad isn't cut off",
	"squad_follow": "so the platoon stays together",
}
const CLAIMS: Dictionary[String, String] = {
	"holding": "We are holding",
	"need_help": "We need help",
	"withdrawing": "We are pulling back",
	"need_engineers": "The wire is cut. Send engineers",
	"need_supplies": "We need supplies. Send us ours first",
	"need_radio": "Our radio is broken. Send another",
	"need_radio_man": "We have no Radio Man. Send one",
	"need_radio_and_man": "We have no radio and no Radio Man. Send both",
	"reserve_arrived": "The reserve is here",
	"will_obey": "We will obey the Order",
	"will_improvise": "We will do it our own way",
	"refuses": "We refuse the Order",
	"in_position": "We are in position",
	"broken_through": "The Soviets have broken through us",
	"men_ran": "Our men have run",
	"attack_failed": "Our attack was beaten back",
	"surrendered": "The Soviets surrounded some of our men, who have surrendered",
	"patrol_saw_nobody": "Our Patrol is back and saw nobody",
	"patrol_raided": "Our Patrol is back and raided a Soviet camp",
	"patrol_missing": "Our Patrol hasn't come back",
	"no_men_for_a_patrol": "We have no men to spare for a Patrol",
	"refuses_a_patrol": "We refuse to send a Patrol",
	"all_quiet": "Nothing new here",
}
## The same, short enough for a table.
const SHORT_CLAIMS: Dictionary[String, String] = {
	"holding": "Holding",
	"need_help": "Needs help",
	"withdrawing": "Pulling back",
	"need_engineers": "Wire cut",
	"need_supplies": "Needs supplies",
	"need_radio": "Radio broken",
	"need_radio_man": "No Radio Man",
	"need_radio_and_man": "No radio and no man",
	"in_position": "In position",
	"broken_through": "Broken through",
	"men_ran": "Men ran",
	"attack_failed": "Beaten back",
	"all_quiet": "Nothing new",
	"surrendered": "Men surrendered",
	"patrol_saw": "Patrol saw enemies",
	"patrol_saw_nobody": "Patrol saw nobody",
	"patrol_raided": "Patrol raided a camp",
	"patrol_missing": "Patrol missing",
	"no_men_for_a_patrol": "No men for a Patrol",
	"refuses_a_patrol": "Refuses a Patrol",
	"spotted": "Saw enemies",
	"will_obey": "Will obey",
	"refuses": "Refuses",
}
## Whatever trucks carry.
const GOODS: Dictionary[String, String] = {
	"ammunition": "ammunition",
	"food": "food",
	"winter": "winter equipment",
	"fuel": "fuel",
	"shells": "shells",
}
## The roads of the map, as they are numbered.
const ROADS: Array[String] = ["the Summa road", "the Lähde road", "the road behind the line", "the road along the Soviet guns"]
const PRIORITIES: Dictionary[String, String] = {
	"high": "Supplies first",
	"normal": "As usual",
	"low": "Supplies last",
}
## The same while they are on their way.
const RADIO_HELP_COMES: Dictionary[String, String] = {
	"need_radio": "A radio is",
	"need_radio_man": "A Radio Man is",
	"need_radio_and_man": "A radio and a Radio Man are",
}
## What the Branch General sends to get a radio working.
const RADIO_HELP: Dictionary[String, String] = {
	"need_radio": "Send a radio",
	"need_radio_man": "Send a Radio Man",
	"need_radio_and_man": "Send a radio and a man",
}
const CARRIERS: Dictionary[String, String] = {
	"telephone": "telephone",
	"radio": "radio",
	"runner": "Runner",
}
const MISTAKES: Dictionary[String, String] = {
	"panic": "Panic under attack",
	"cut_wire": "Wire cut during the call",
	"bad_signal": "Bad radio signal",
	"shaken_runner": "A shaken Runner",
	"human_error": "Human error",
}
## What an officer does best.
const STRENGTHS: Dictionary[String, String] = {
	"leading": "Good at keeping men calm.",
	"judgement": "Good at knowing when to hold and when to go.",
	"reporting": "Good at counting and writing it down.",
}
## Lines from a Platoon Leader's service record. They hint at a Temperament without naming it.
const SERVICE_RECORDS: Dictionary[String, Array] = {
	"cautious": [
		"Asked for more ammunition three times during the autumn exercises.",
		"Has never lost a man, or been first to arrive.",
		"Moved the camp twice in one night after hearing engines.",
	],
	"steady": [
		"Weekly returns have never needed correcting.",
		"Taught arithmetic in Viipuri before the war.",
		"Commended for a river crossing that went exactly to plan.",
	],
	"stubborn": [
		"Finished the autumn march on a broken foot and told nobody.",
		"Reprimanded for carrying on an exercise after it was called off.",
		"Turned down a transfer to the rear, twice.",
	],
}

## Lines about an AI Branch General. They hint at their harshness without naming it.
const GENERALS: Dictionary[String, Array] = {
	"patient": [
		"Has kept the same staff officers for seven years.",
		"Answers a mistake with a visit, not a letter.",
		"Is known to ask twice before deciding.",
	],
	"strict": [
		"Relieved two company commanders during the autumn exercises.",
		"Returns untidy Reports unread.",
		"Keeps a list of everyone who has ever been late.",
	],
	"harsh": [
		"Sat on the court martial in 1918 and signed every sentence.",
		"Keeps a loaded pistol on the map table during briefings.",
		"Lost a regiment to a retreat once, and swore it would be the last.",
	],
}


static func clock(unix_time: int) -> String:
	var time := Time.get_datetime_dict_from_unix_time(unix_time)
	return "%02d:%02d" % [time.hour, time.minute]


static func date(unix_time: int) -> String:
	return "%d December" % Time.get_datetime_dict_from_unix_time(unix_time).day


## The midnight that ends the day this time is part of. Midnight itself is the end of a day.
static func next_midnight(unix_time: int) -> int:
	return ceili(unix_time / 86400.0) * 86400


static func grenades(number: int) -> String:
	return "%d %s" % [number, "grenade" if number == 1 else "grenades"]


static func men(number: int) -> String:
	return "%d %s" % [number, "man" if number == 1 else "men"]


static func news(claim: String, losses: int) -> String:
	return "%s. %s lost." % [CLAIMS[claim], men(losses)]


## An Order to a platoon, as `WarSession.order()` describes it.
static func order(given: Dictionary) -> String:
	var task: String = TASKS[given.task]
	if "%s" in task:
		task %= where(given.to)
	return "%s, %s." % [task, REASONS[given.task]]


## An Order to the player's squad, with the way there from where they are.
static func squad_order(given: Dictionary, from: Vector2i) -> String:
	var task: String = TASKS[given.task]
	if "to" in given:
		task %= a_short_way(given.to - from)
	return "%s, %s." % [task, REASONS[given.task]]


const TRADES: Dictionary[String, String] = {
	"machine_gunner": "Gunner",
	"assistant": "Assistant",
	"radio_man": "Radio man",
	"engineer": "Engineer",
}
## A job that a Squad Leader gives one soldier.
const JOBS: Dictionary[String, String] = {
	"carry_word": "Carry word to the Platoon Leader",
	"fetch_rounds": "Fetch rounds for the squad",
	"hunt_tank": "Go after the tank",
}


## The job that a soldier has been sent on, with where it is and when it has to be done.
static func job(duty: Dictionary, from: Vector2i) -> String:
	var task: String = "Go back to your squad" if duty.job_is_there else JOBS[duty.job]
	return "%s, %s, by %s." % [task, a_short_way(duty.job_at - from), clock(duty.job_due_at)]


## What a Squad Leader calls out to his men, with the distance as he judges it.
static func told_to_fire(duty: Dictionary) -> String:
	return "Your Squad Leader: “Enemy at %d metres. Fire!”" % duty.fires_at


## A few metres in words, such as "40 m north of you".
static func a_short_way(way: Vector2i) -> String:
	var metres := roundi(way.length() / 10.0) * 10
	return "%d m %s of you" % [metres, direction(way)] if metres else "where you are"


## What a unit writes. The enemies are those it writes about, if there are any.
static func unit_news(claim: String, losses: int, enemies: Dictionary) -> String:
	if claim == "patrol_saw":
		return "At %s our Patrol saw about %s %s. %s lost." % [clock(enemies.seen_at), enemies_in_short(enemies), where(enemies.at), men(losses)]
	if enemies:
		return "We see about %s %s. %s lost." % [enemies_in_short(enemies), where(enemies.at), men(losses)]
	return news(claim, losses)


## How much of their men and supplies reaches both sides, from the points each held at midnight.
static func supply(points: Dictionary) -> String:
	var held: Vector2i = points.finns
	var theirs: Vector2i = points.soviets
	return "You hold %d of %d supply points and get %d%% of your men and supplies. The Soviets hold %d of %d and get %d%%." % [
		held.x, held.y, roundi(100.0 * held.x / held.y), theirs.x, theirs.y, roundi(100.0 * theirs.x / theirs.y),
	]


## The newest Supply Report, one fact a line.
static func supply_report(report: Dictionary) -> String:
	var lines: PackedStringArray = ["Arrived: %s." % _load(report.came, report.men_came)]
	if report.trucks_lost:
		lines.append("Lost on the way: %s, with %s." % [_trucks(report.trucks_lost), _load(report.lost, report.men_lost)])
	lines.append("At the depots: %s. We have %s." % [_load(report.depots, report.men_waiting), _trucks(report.trucks)])
	for unit: int in report.short:
		lines.append("The %s runs short of %s." % [UNITS[unit], goods(report.short[unit])])
	for unit: int in report.cut_off:
		lines.append("No truck can reach the %s." % UNITS[unit])
	for road: int in report.cut_roads:
		lines.append("Soviets on %s." % ROADS[road])
	for road: int in report.full_roads:
		lines.append("Too much traffic on %s." % ROADS[road])
	return "\n".join(lines)


## Names of goods in a row, such as "food and fuel".
static func goods(names: PackedStringArray) -> String:
	var words: PackedStringArray = []
	for its_name in names:
		words.append(GOODS[its_name])
	return _in_a_row(words)


static func _load(kg: Dictionary, its_men: int) -> String:
	var parts: PackedStringArray = []
	for good: String in kg:
		var amount := "%d kg" % kg[good] if kg[good] < 100 else "%.1f t" % (kg[good] / 1000.0)
		parts.append("%s of %s" % [amount, GOODS[good]])
	if its_men:
		parts.append(men(its_men))
	return _in_a_row(parts) if parts else "nothing"


static func _trucks(number: int) -> String:
	return "%d %s" % [number, "truck" if number == 1 else "trucks"]


static func _in_a_row(words: PackedStringArray) -> String:
	if words.size() < 2:
		return "".join(words)
	return ", ".join(words.slice(0, -1)) + " and " + words[-1]


## What a company has with it, for the leader of one of its platoons.
static func supplies(own: Dictionary) -> String:
	var told := "Supplies of your company: %d rounds a man, food for %.1f days" % [own.rounds, own.days_of_food]
	return told + ("\nIt runs short of %s." % goods(own.short) if own.short else "")


## How close the Soviets are to calling the attack off.
static func nights(held: Vector2i) -> String:
	return "Nights held: %d of %d." % [held.x, held.y]


## What is left of a unit, how messages reach it, and the radio on its way there.
static func strength(unit: Dictionary) -> String:
	var way := "Messages go by %s" % CARRIERS[unit.carrier]
	if unit.carrier == "runner":
		way += ", %d minutes each way" % unit.runner_minutes
	var told := "%s left, %d lost.  %s." % [men(unit.men), unit.losses, way]
	if unit.short:
		told += "  Short of %s." % goods(unit.short)
	if unit.radio_coming:
		told += "  %s on the way, there by %s." % [RADIO_HELP_COMES[unit.radio_coming], clock(unit.radio_due)]
	return told


static func enemies_in_short(enemies: Dictionary) -> String:
	if enemies.tanks == 0:
		return men(enemies.men)
	var tanks := "%d %s" % [enemies.tanks, "tank" if enemies.tanks == 1 else "tanks"]
	return tanks if enemies.men == 0 else "%s, %s" % [men(enemies.men), tanks]


## An event as `WarSession.event()` describes it, such as "16:23  5th Company: gets supplies".
static func event(told: Dictionary) -> String:
	var what: String = told.what
	if "place" in told:
		what = what.replace("{place}", where(told.place))
	if "claim" in told:
		var claim: String = told.claim
		what = what.replace("{claim}", CLAIMS[claim] if claim in CLAIMS else SHORT_CLAIMS[claim])
	if "good" in told:
		what = what.replace("{good}", GOODS[told.good])
	var when := clock(told.began)
	if clock(told.ended) != when:
		when += " to " + clock(told.ended)
	var who: String = told.who + " (you)" if told.by_the_player else told.who
	return "%s, %s  %s: %s" % [date(told.began), when, who, what]


## Everything that has happened in a war, a line for each event, such as
## "#214  1 December, 16:23  5th Company: gets supplies  because of #198". A whole front is told Sector by
## Sector, and only its last day is known.
static func history(war: WarSession) -> String:
	var lines := PackedStringArray()
	for number in range(war.first_event(), war.event_count()):
		var told := war.event_and_causes(number)
		var line := "#%d  %s" % [number, event(told)]
		var causes: PackedInt32Array = told.causes
		if causes:
			line += "  because of " + ", ".join(Array(causes).map(func(cause: int) -> String: return "#%d" % cause))
		lines.append(line)
	var all := "\n".join(lines) + "\n"
	if war.sectors() == 1:
		return all
	var sectors := PackedStringArray([SECTOR % "of the player", all])
	for sector in war.sectors():
		var events := war.history_of(sector)
		if events:
			sectors.append(SECTOR % str(sector + 1))
			sectors.append(events)
	return "".join(sectors)


## How the other Sectors stand, such as "60 other Sectors: 54 fought over, 2 held, 4 lost".
static func other_sectors(war: WarSession) -> String:
	var tally := war.other_sectors()
	return "%d other Sectors: %d fought over, %d held, %d lost" % [war.sectors() - 1, tally.x, tally.y, tally.z]


## A place in words, such as "0.8 km north of Summa".
static func where(place: Vector2i) -> String:
	var nearest: Dictionary = _names[0]
	for named: Dictionary in _names:
		if Vector2(place).distance_to(named.at) < Vector2(place).distance_to(nearest.at):
			nearest = named
	var from_there := Vector2(place - nearest.at)
	if from_there.length() <= AT_WITHIN:
		return "at %s" % nearest.name
	return "%.1f km %s of %s" % [from_there.length() / 1000.0, direction(from_there), nearest.name]


static func direction(way: Vector2) -> String:
	return DIRECTIONS[posmod(roundi(way.angle() / (PI / 4.0)), DIRECTIONS.size())]


## What the Platoon Leader knows about whoever leads a squad.
static func squad_leader(leader: Dictionary) -> String:
	var good: PackedStringArray = []
	if leader.spreads_out:
		good.append("spreads his men out")
	if leader.takes_turns:
		good.append("has them take turns")
	if leader.places_the_gun:
		good.append("places the gun well")
	var does := ", ".join(good) if good else "bunches his men up"
	return "%d of 100, %s" % [leader.standing, does]
