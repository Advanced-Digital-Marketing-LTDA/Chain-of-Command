class_name WarText
## The words for everything the simulation names.

## What the player reads about their telephone.
const TELEPHONE: Dictionary[String, String] = {
	"none": "Telephone: no wires here",
	"works": "Telephone: working",
	"is_cut": "Telephone: wire cut",
}
const SECTOR := "Sector %s\n"
## What a Division General writes to the corps, or its Staff about them.
const WORDS: Dictionary[String, String] = {
	"holds": "The division holds.",
	"needs_help": "The division needs help.",
	"broken_through": "The enemy has broken through.",
	"asks_for_relief": "The division has lost too many men and asks to be pulled out.",
	"obeys": "Your Order is being carried out.",
	"puts_off": "Your Order has to wait for some hours.",
	"refuses": "I refuse your Order.",
	"nowhere_to_go": "No station behind the front is left where the division could wait.",
	"takes_over": "I have taken over the division.",
	"has_lied": "Your Staff has found out that the general lied to you.",
}
## What a Corps General writes to the army instead, where it is something else.
const CORPS_WORDS: Dictionary[String, String] = {
	"holds": "The corps holds.",
	"needs_help": "The corps needs help.",
	"asks_for_relief": "A division has lost too many men and asks to be pulled out.",
	"takes_over": "I have taken over the corps.",
}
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
const BATTALIONS: Array[String] = ["1st Battalion", "2nd Battalion", "3rd Battalion"]
const PLATOONS: Array[String] = ["1st Platoon", "2nd Platoon", "3rd Platoon", "4th Platoon", "5th Platoon", "6th Platoon"]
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
## So many places are kept in words, because the same ones are told in every frame.
const KEEPS_PLACES := 2000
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
## What a corps can send aircraft for.
const AIR_MISSIONS: Dictionary[String, String] = {
	"close_support": "Close air support",
	"interdiction": "Interdiction",
	"airfield_attack": "Airfield attack",
	"ship_attack": "Ship attack",
	"air_patrol": "Fighter patrol",
	"interception": "Interception",
	"reconnaissance": "Reconnaissance",
	"supply_drop": "Supply drop",
}
## What a division can ask its corps for.
const ASKED_FOR: Array[String] = ["close_support", "air_patrol", "reconnaissance", "supply_drop"]
## Why it sends nobody.
const NO_AIRCRAFT: Dictionary[String, String] = {
	"weather": "the weather there is too bad",
	"none_left": "all of them have flown as often as they can today",
	"others_first": "the last ones today are kept for generals with a higher Standing",
	"lost": "the corps has none",
	"in_the_air": "all of them are in the air",
	"corps_refuses": "the Corps General didn't allow it",
	"on_the_move": "all of them are moving to another airfield",
	"elsewhere": "they wait at another airfield until theirs is open",
	"no_airfield": "the airfield where they stand is closed, or has no fuel and bombs",
}
const AIRCRAFT: Dictionary[String, String] = {
	"bombers": "bomber",
	"fighters": "fighter",
	"scouts": "aircraft",
	"transports": "transport",
}
## The aircraft that fly each Air Mission.
const FLOWN_BY: Dictionary[String, String] = {
	"close_support": "bombers",
	"interdiction": "bombers",
	"airfield_attack": "bombers",
	"ship_attack": "bombers",
	"air_patrol": "fighters",
	"interception": "fighters",
	"reconnaissance": "scouts",
	"supply_drop": "transports",
}
## What aircraft do if the weather is bad when they should fly.
const IN_BAD_WEATHER: Dictionary[String, String] = {
	"waits": "Keep waiting: look again each day at that time",
	"stays_home": "Call it off",
	"flies": "Fly anyway, unless nobody can",
}
## The same in a list of what is planned.
const IF_IT_IS_BAD: Dictionary[String, String] = {
	"waits": "In bad weather they look again the next day.",
	"stays_home": "In bad weather they stay at home.",
	"flies": "They go in bad weather too.",
}
## What bombs go for, as `WarSession.air_outlook()` names it.
const TARGETS: Dictionary[String, String] = {"depot": "the supplies", "railway": "the railway", "houses": "the houses", "airfield": "the airfield", "ship": "the battleship"}
## What a flight is doing.
const PHASES: Dictionary[String, String] = {
	"gets_ready": "getting ready, there at %s",
	"flies_there": "on the way, there at %s",
	"is_there": "over the target",
	"flies_back": "on the way home",
}
## A Corps General has this long to answer a division, in seconds.
const ANSWERS_WITHIN := 900
## Whatever trucks and sleds carry.
const GOODS: Dictionary[String, String] = {
	"ammunition": "ammunition",
	"food": "food",
	"winter": "winter equipment",
	"fuel": "fuel",
	"shells": "shells",
}
## The roads of Summa, as they are numbered. The Isthmus has too many to name.
const ROADS_OF_SUMMA: Array[String] = ["the Summa road", "the Lähde road", "the road behind the line", "the road along the Soviet guns"]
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
## What an officer between the general and a company has done to an Order or a Report that they passed on.
const CHANGES: Dictionary[String, String] = {
	"": "passed it on",
	"stops_short": "lets the attack end before the place",
	"later": "held it back before passing it on",
	"more_losses": "wrote of more losses",
	"fewer_losses": "wrote of fewer losses",
	"more_enemies": "wrote of more enemies",
	"hides_trouble": "left out the trouble",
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


## Who fights in the war that is told about: what each company is called, its regiments, and the group that
## covers the main line, if there is one. Its companies come after the others.
## Beyond this nobody asks how far one sees, in metres.
const CLEAR := 2000.0

static var units: PackedStringArray = []
static var regiments: Array[String] = []
static var covering_group := ""
## So many companies belong to the regiments.
static var commanded := 0
## The Post of whoever commands the player's platoon, or of the player.
static var general := "Branch General"
static var is_the_isthmus := false
static var _airfields := []
static var _names: Array[Dictionary] = []
static var _places: Dictionary[Vector2i, String] = {}


## From now on, everything is told as in this war.
static func begin(war: WarSession) -> void:
	var forces := war.own_forces()
	is_the_isthmus = war.division() >= 0
	units = war.company_names()
	regiments = forces.regiments
	covering_group = forces.covering_group
	commanded = forces.companies
	general = "Division General" if is_the_isthmus else "Branch General"
	_places.clear()
	if is_the_isthmus:
		_names = IsthmusWalk.names().filter(func(named: Dictionary) -> bool: return named.kind == "place")
	else:
		_names = WarSession.terrain().names


static func companies_in_a_regiment() -> int:
	return commanded / regiments.size()


## The regiment of a company, or the number after the last regiment for the group that covers the main line.
static func group_of(unit: int) -> int:
	return mini(unit / companies_in_a_regiment(), regiments.size())


## A battalion by its number in the division, such as "2nd Battalion of Infantry Regiment 11".
static func battalion(number: int) -> String:
	var its_name := BATTALIONS[number % BATTALIONS.size()]
	if regiments.size() == 1:
		return its_name
	return "%s of %s" % [its_name, regiments[number / BATTALIONS.size()]]


## What an officer between the general and the companies leads.
static func led_by(superior: Dictionary) -> String:
	match superior.leads:
		"regiment":
			return regiments[superior.number]
		"battalion":
			return battalion(superior.number)
	return covering_group


## What each officer on its way has done to an Order or a Report, one line for each.
static func passed_on(officers: Array[Dictionary], superiors: Array[Dictionary]) -> PackedStringArray:
	var lines: PackedStringArray = []
	for officer in officers:
		var what := CHANGES[officer.change]
		lines.append("%s  %s (%s) %s." % [clock(officer.at), officer.name, led_by(superiors[officer.by]), what])
	return lines


## The regiments, and the group that covers the main line.
static func groups() -> Array[String]:
	var all := regiments.duplicate()
	if covering_group:
		all.append(covering_group)
	return all


## The companies of a regiment, or of the group that covers the main line.
static func companies_of(group: int) -> Array:
	if group == regiments.size():
		return range(commanded, units.size())
	return range(group * companies_in_a_regiment(), (group + 1) * companies_in_a_regiment())


## The number of a company in its regiment, or in the group that covers the main line.
static func number_of(unit: int) -> int:
	return unit - companies_of(group_of(unit))[0] + 1


## A general with his skill, such as "Selim Isakson, 5th Division, skill 70%".
## Who judges the general that the player is.
static func superior() -> String:
	return "the generals above you" if is_the_isthmus else "the Supreme Commander"


static func commander(who: Dictionary) -> String:
	return "%s, %s, skill %d%%" % [who.name, who.leads, who.skill]


static func road(number: int) -> String:
	return "one of your roads" if is_the_isthmus else ROADS_OF_SUMMA[number]


## What the corps has answered, as `WarSession.air_answers()` describes it.
static func air_answer(answer: Dictionary) -> String:
	return _air_decision(answer, where(answer.at))


## What a corps has decided last, and for whom, as `WarSession.corps_air()` describes it.
static func air_order(order: Dictionary, points: Array) -> String:
	var who := "You" if order.is_from_the_corps else "For the %s" % order.name
	return "%s. %s" % [who, _air_decision(order, near(order.at, points))]


static func _air_decision(answer: Dictionary, place: String) -> String:
	var about := "%s, %s" % [AIR_MISSIONS[answer.mission], place]
	if answer.refusal:
		return "%s: refused at %s, because %s." % [about, clock(answer.answered_at), NO_AIRCRAFT[answer.refusal]]
	return "%s: there at %s." % [about, clock(answer.arrives_at)]


## What a division wants, and how long the player has to answer.
static func air_request(request: Dictionary, points: Array) -> String:
	var waits := " They would wait for good weather." if request.plan.in_bad_weather == "waits" else ""
	return "%s: %s, %s.%s Answer by %s." % [request.name, AIR_MISSIONS[request.mission], near(request.at, points), waits, clock(request.asked_at + ANSWERS_WITHIN)]


## What the player hears when divisions have just asked.
static func air_requests(requests: Array, points: Array) -> String:
	return " ".join(requests.map(func(request: Dictionary) -> String: return air_request(request, points)))


## One Air Mission that is underway.
static func air_mission(flight: Dictionary, points: Array) -> String:
	var phase := PHASES[flight.phase]
	if "%s" in phase:
		phase %= clock(flight.arrives_at)
	elif flight.phase == "flies_back":
		phase += ", lands at %s" % clock(flight.lands_at)
	return "%s, %s. %s: %s." % [AIR_MISSIONS[flight.mission], near(flight.at, points), _first_up(who_flies(flight.mission, flight.aircraft, flight.escort)), phase]


static func _first_up(text: String) -> String:
	return text[0].to_upper() + text.substr(1)


## Such as "12 bombers with 4 fighters".
static func who_flies(mission: String, aircraft: int, escort: int) -> String:
	var text := count_aircraft(FLOWN_BY[mission], aircraft)
	return "%s with %s" % [text, count_aircraft("fighters", escort)] if escort else text


static func count_aircraft(kind: String, number: int) -> String:
	return "%d %s%s" % [number, AIRCRAFT[kind], "" if number == 1 or kind == "scouts" else "s"]


## An Air Mission that is still to come, as `WarSession.corps_air()` describes it.
static func planned_mission(planned: Dictionary, points: Array) -> String:
	var who := who_flies(planned.mission, planned.aircraft, planned.escort)
	var when := "%s at %s" % [date(planned.over_at), clock(planned.over_at)]
	if planned.mission == "interception":
		return "Interception, %s. %s on the ground for 12 hours from %s, until Soviet bombers come." % [near(planned.at, points), _first_up(who), when]
	var text := "%s, %s. %s, there on %s. %s" % [AIR_MISSIONS[planned.mission], near(planned.at, points), _first_up(who), when, IF_IT_IS_BAD[planned.in_bad_weather]]
	if planned.put_off:
		text += " Put off for %s by the weather." % days(planned.put_off)
	return text


## Where the aircraft of a division stand, as `WarSession.air_stations()` describes them.
static func air_station(station: Dictionary) -> String:
	var kind := "reconnaissance aircraft" if station.aircraft == "scouts" else AIRCRAFT[station.aircraft] + ("" if station.many == 1 else "s")
	var text := "%d %s of the %s, at %s." % [station.many, kind, station.name, station.at]
	if station.has("to"):
		text += " Moving to %s, ready at %s, %s." % [station.to, clock(station.ready_at), date(station.ready_at)]
	return text


## What the map writes at an airfield with fighters, as `WarSession.air_covers()` describes it.
static func cover(its: Dictionary) -> String:
	return "%s: in time inside this line" % its.name if its.edge else "%s: never in time" % its.name


## A time in seconds, in words.
static func how_long(seconds: int) -> String:
	var minutes := ceili(seconds / 60.0)
	if minutes < 120:
		return "%d %s" % [minutes, "minute" if minutes == 1 else "minutes"]
	return "%d h %d min" % [minutes / 60, minutes % 60] if minutes % 60 else "%d h" % (minutes / 60)


## Whether fighters that wait on the ground are at a place before bombers.
static func race(outlook: Dictionary) -> String:
	var ours := "The fighters need %s from %s" % [how_long(outlook.fighters_need), outlook.from]
	if not outlook.has("bombers_need"):
		return ours + ". Every Soviet airfield is closed."
	var theirs := ", bombers %s from their closest airfield. " % how_long(outlook.bombers_need)
	if outlook.fighters_need <= outlook.bombers_need:
		return ours + theirs + "They get there in time."
	return ours + theirs + "That is too late, so they would stay on the ground. Guard a place closer to them, or move them to a closer airfield."


## What Headquarters expects of an Air Mission, as `WarSession.air_outlook()` describes it.
static func air_outlook(mission: String, outlook: Dictionary) -> String:
	var lines: PackedStringArray = []
	var bombs := FLOWN_BY[mission] == "bombers"
	if outlook.has("fighters_need"):
		lines.append(race(outlook))
	else:
		lines.append("They start from %s." % outlook.from)
	if bombs and outlook.target in TARGETS:
		var text := "They go for %s there." % TARGETS[outlook.target]
		if outlook.has("destroys"):
			text += " If all of them get through, they %s" % ("level everything" if outlook.destroys >= 1.0 else "destroy about %s" % percent(outlook.destroys))
			text += " of the aircraft, fuel and bombs there." if outlook.target == "airfield" else "."
		if outlook.has("craters"):
			text += " About %d %s should hit the runway. One is enough to close it until it is repaired." % [roundi(outlook.craters), "bomb" if roundi(outlook.craters) == 1 else "bombs"]
		if outlook.has("ship_hits"):
			text += " About %s of their bombs should hit it and %s land close. One hit or %d close ones drive it off." % [_few(outlook.ship_hits), _few(outlook.ship_near), WarSession.near_misses_drive_off()]
		lines.append(text)
	elif bombs:
		lines.append("Their bombs fall up to 300 m from there and hit anyone.")
	if bombs and outlook.can_fly:
		lines.append("About %d %s should land where they are aimed." % [outlook.bombs, "bomb" if outlook.bombs == 1 else "bombs"])
	if not outlook.can_fly:
		lines.append("Forecast: a storm or deep cold, in which nobody can fly.")
	else:
		lines.append("Forecast: %s weather to fly%s." % ["good" if outlook.is_good else "bad", ", in the dark" if outlook.is_dark else ""])
		var less: PackedStringArray = []
		if outlook.is_dark:
			less.append("the dark takes half")
		if outlook.clear < 0.995:
			less.append("clouds and poor sight take %s" % percent(1.0 - outlook.clear))
		if FLOWN_BY[mission] != "transports":
			lines.append("Chance to %s: %s of a clear day's%s." % ["hit" if bombs else "find anyone", percent(outlook.chance), ", because " + " and ".join(less) if less else ""])
	return "\n".join(lines)


static func percent(part: float) -> String:
	return "%d%%" % roundi(100.0 * part)


## When one can fly, as `WarSession.flying_weather()` describes it.
static func flying_weather(told: Dictionary, now: int) -> String:
	if told.is_good:
		return "It is good to fly now%s." % (", until about %s" % _soon(told.until, now) if told.has("until") and told.from <= now else "")
	var why := "It is dark." if told.is_dark else "The weather is bad for flying."
	if not told.has("from"):
		return why + " No good hours are expected in the next 3 days."
	return "%s It should be good from about %s to %s." % [why, _soon(told.from, now), _soon(told.until, now)]


## The time, and the day too if it isn't today.
static func _soon(time: int, now: int) -> String:
	return clock(time) if date(time) == date(now) else "%s at %s" % [date(time), clock(time)]


## Which Air Mission a report is about.
static func air_report_title(report: Dictionary, points: Array) -> String:
	return "%s, %s, by %s, over at %s" % [AIR_MISSIONS[report.mission], near(report.at, points), who_flies(report.mission, report.sent, report.escort_sent), clock(report.ended_at)]


## What came of an Air Mission, as `WarSession.air_reports()` describes it.
static func air_report(report: Dictionary) -> String:
	if report.came_back + report.escort_came_back == 0:
		return "Nobody came back, so what they did is unknown."
	var told: Dictionary = report.told
	var lines: Array[String] = []
	if FLOWN_BY[report.mission] == "bombers":
		lines.append(_bombs_on_a_ship(told) if report.mission == "ship_attack" else _bombs_did(told))
	if told.dropped >= 1.0:
		lines.append("They dropped %s of supplies. %s reached our men and %s fell to the enemy." % [_weight(told.dropped), _weight(told.reached), _weight(told.taken)])
	elif report.mission == "supply_drop":
		lines.append("They dropped nothing.")
	if told.has_fought:
		lines.append("They met Soviet aircraft and shot down %s." % (str(told.shot_down) if told.shot_down else "none"))
	elif FLOWN_BY[report.mission] == "fighters":
		lines.append("They met no Soviet aircraft.")
	if told.places:
		var tanks := " and %d tanks" % told.tanks if told.tanks else ""
		lines.append("They saw about %d Soviets%s in %d %s." % [told.men, tanks, told.places, "place" if told.places == 1 else "places"])
	elif report.mission == "reconnaissance":
		lines.append("They saw no Soviets.")
	var lost: int = report.sent - report.came_back
	if report.escort_sent:
		var escort: int = report.escort_sent - report.escort_came_back
		lines.append("%s and %d of %d fighters shot down." % ["%d of %s" % [lost, count_aircraft(FLOWN_BY[report.mission], report.sent)], escort, report.escort_sent] if lost + escort else "All came back.")
	else:
		lines.append("%d of %d shot down." % [lost, report.sent] if lost else "All came back.")
	return " ".join(lines)


## A small number that is an average.
static func _few(number: float) -> String:
	return "%.1f" % number if number < 10.0 else "%d" % roundi(number)


static func _bombs_on_a_ship(told: Dictionary) -> String:
	var lines: Array[String] = ["They found no ship."]
	if told.has("ship"):
		var ship: Dictionary = told.ship
		lines = ["They found the %s: %s, and %s close to it." % [ship.name, _count(ship.hits, "bomb hit it", "bombs hit it"), _count(ship.near, "landed", "landed")]]
		if ship.sank:
			lines.append("It sank.")
	if _toll(told.soviets, "Soviets") or _toll(told.finns, "Finns"):
		lines.append(_bombs_did(told))
	return " ".join(lines)


static func _count(number: int, one: String, more: String) -> String:
	return "%s %s" % [number if number else "no", one if number == 1 else more]


## What is written below the sign of a battleship.
static func ship_on_the_map(ship: Dictionary) -> String:
	return "%s, %s" % [ship.name, "turns back" if ship.turns_back else "firing" if ship.is_firing else "on its way"]


## A coastal fort, as `WarSession.forts()` describes it.
static func fort(its: Dictionary) -> String:
	var works := "All of them work." if its.working == its.all else "%d of %d work." % [its.working, its.all]
	var keeps := " It keeps %d more shells for battleships until the sea freezes." % its.for_ships if its.for_ships else ""
	return "The coastal fort %s has naval guns: %s, which reach %d km. %s%s" % [its.name, its.guns, roundi(its.reach / 1000.0), works, keeps]


## A battleship that the lookouts see, as `WarSession.ships_in_sight()` describes it.
static func ship_in_sight(ship: Dictionary) -> String:
	var does := "is on its way home" if ship.turns_back else "fires at the coastal fort" if ship.is_firing else "is on its way to the coastal fort"
	return "The %s %s, with %s of its strength. %s" % [ship.name, does, percent(ship.left), _sea_fight_so_far(ship)]


## What one battleship did, as `WarSession.sea_fights()` describes it.
static func sea_fight(fight: Dictionary) -> String:
	const ENDS: Dictionary[String, String] = {"goes_home": "went home", "is_driven_off": "was driven off", "sinks": "sank"}
	return "%s, %s: %s at %s. %s" % [date(fight.ended_at), fight.name, ENDS[fight.ended], clock(fight.ended_at), _sea_fight_so_far(fight)]


static func _sea_fight_so_far(fight: Dictionary) -> String:
	var lines: Array[String] = []
	if fight.shells:
		lines.append("It fired %d %s and silenced %s." % [fight.shells, "shell" if fight.shells == 1 else "shells", _count(fight.silenced, "gun", "guns")])
	else:
		lines.append("It fired no shells." if fight.has("ended") else "It has fired no shells yet.")
	if fight.fort_shells:
		lines.append("The fort fired %d back: %s, %d close." % [fight.fort_shells, _count(fight.fort_hits, "hit", "hits"), fight.fort_near])
	if fight.bomb_hits + fight.bombs_near:
		lines.append("Our bombers: %s, %d close." % [_count(fight.bomb_hits, "hit", "hits"), fight.bombs_near])
	return " ".join(lines)


static func _bombs_did(told: Dictionary) -> String:
	var hit := _toll(told.soviets, "Soviets")
	if told.burns:
		hit.append("houses set on fire")
	var own := _toll(told.finns, "Finns")
	if hit.is_empty() and own.is_empty():
		return "Their bombs hit nothing."
	if told.get("destroyed", 0.0) > 0.0:
		hit.append("the target leveled" if told.destroyed >= 1.0 else "%s of the target destroyed" % percent(told.destroyed))
	var text := "Bombs: %s." % ", ".join(hit) if hit else "Their bombs hit no Soviets."
	return text + (" On our own side: %s." % ", ".join(own) if own else "")


static func _toll(toll: Dictionary, who: String) -> Array[String]:
	var all: Array[String] = []
	if toll.men:
		all.append("%d %s hit" % [toll.men, who])
	if toll.goods >= 1.0:
		all.append("%s of supplies destroyed" % _weight(toll.goods))
	if toll.trucks:
		all.append("%d %s destroyed" % [toll.trucks, "truck or sled column" if toll.trucks == 1 else "trucks or sled columns"])
	if toll.cuts:
		all.append("railway cut" if toll.cuts == 1 else "railway cut in %d places" % toll.cuts)
	if toll.aircraft:
		all.append("%d aircraft destroyed on the ground" % toll.aircraft)
	if toll.craters:
		all.append("%d %s in the runway" % [toll.craters, "crater" if toll.craters == 1 else "craters"])
	return all


static func _weight(kg: float) -> String:
	return "%d kg" % kg if kg < 100 else "%.1f t" % (kg / 1000.0)


## The words on the button of an Air Mission.
static func aircraft_left(mission: String, fleet: Dictionary) -> String:
	return "%s, %s" % [AIR_MISSIONS[mission], count_aircraft(FLOWN_BY[mission], fleet.left)]


## Whether any of these aircraft can set out now.
static func can_set_out(fleet: Dictionary) -> bool:
	return fleet.can_fly > 0 and fleet.left > fleet.in_the_air + fleet.elsewhere


static func fleet(of: Dictionary) -> String:
	var text := "Your corps has %d left and has lost %d. %d are in the air, %d are set aside for what is planned, and there are %d more flights today." % [of.left, of.lost, of.in_the_air, of.planned, of.can_fly]
	return text + (" %d wait at another airfield until theirs is open." % of.elsewhere if of.elsewhere else "")


static func clock(unix_time: int) -> String:
	var time := Time.get_datetime_dict_from_unix_time(unix_time)
	return "%02d:%02d" % [time.hour, time.minute]


## The time, with the date if it isn't today.
static func moment(unix_time: int, now: int) -> String:
	return clock(unix_time) if date(unix_time) == date(now) else "%s, %s" % [clock(unix_time), date(unix_time)]


static func date(unix_time: int) -> String:
	var day := Time.get_datetime_dict_from_unix_time(unix_time)
	return "%d %s" % [day.day, Hud.MONTHS[day.month - 1]]


## The date in the bar at the top, where there is little room.
static func short_date(unix_time: int) -> String:
	var day := Time.get_datetime_dict_from_unix_time(unix_time)
	return "%d %s %d" % [day.day, Hud.MONTHS[day.month - 1].left(3), day.year]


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


## Who cut a railway, as the Supply Report says it.
const CUT_BY: Dictionary[String, String] = {
	"shells": "Shells hit the track.",
	"bombs": "Bombs hit the track.",
	"raiders": "Soviets blew up the track.",
	"retreat": "It was blown up when men went back there.",
	"taken": "The Soviets hold a station on it.",
}


## What can be repaired.
const BROKEN: Dictionary[String, String] = {
	"damaged_bunker": "Damaged bunker",
	"destroyed_bunker": "Destroyed bunker, a new one of logs",
	"wire": "Telephone wire",
	"railway": "Railway",
	"road": "Road",
	"runway": "Runway",
}
## What the repair crews do about it.
const REPAIRS: Dictionary[String, String] = {
	"goes": "%d men on the way",
	"works": "%d men at work",
	"waits_for_a_crew": "waits for a free crew",
	"waits_for_enemies": "waits, because enemies are too close",
	"waits_for_darkness": "%d men wait there for the dark",
	"waits_for_an_order": "waits for your Order",
}


## One thing that is broken, as `WarSession.repairs()` describes it.
static func repair(of: Dictionary, points: Array, now: int) -> String:
	var what := BROKEN[of.what]
	if of.what == "runway":
		what = "%s of %s airfield, %d %s" % [what, of.airfield, of.craters, "crater" if of.craters == 1 else "craters"]
	else:
		what = "%s %s" % [what, near(of.at, points)] if points else what
	if of.division:
		what += ", %s" % of.division
	var who := REPAIRS[of.progress]
	if "%d" in who:
		who %= of.men
	var text := "%s\nSince %s: %s" % [what, moment(of.since, now), who]
	return text + (", done by %s." % moment(of.done_at, now) if of.men else ".")


## An airfield, as `WarSession.airfields()` describes it.
static func airfield(field: Dictionary) -> String:
	var state := "open"
	if field.is_under_threat:
		state = "closed, because enemies are too close"
	elif field.craters:
		state = "closed, with %d %s in the runway" % [field.craters, "crater" if field.craters == 1 else "craters"]
	elif not field.has_ice:
		state = "closed until the ice bears aircraft"
	var guns: Array = field.guns.map(func(its: Dictionary) -> String:
		return air_guns(its) + ("" if its.is_there else " from %s, %s" % [clock(its.comes_at), date(its.comes_at)]))
	return "%s: %s. %s aircraft there, %d%% of its fuel and bombs left. Guns: %s." % [field.name, state, field.aircraft if field.aircraft else "No", roundi(100.0 * field.stores), ", ".join(guns) if guns else "none"]


## So many anti-aircraft guns of a kind. The smallest are machine guns.
static func air_guns(guns: Dictionary) -> String:
	return "%d machine guns" % guns.guns if guns.mm < 20 else "%d × %d mm" % [guns.guns, guns.mm]


## The newest Supply Report, one fact a line.
static func supply_report(report: Dictionary) -> String:
	var lines: PackedStringArray = ["Brought by our trucks and horse sleds: %s." % _load(report.came, report.men_came)]
	if is_the_isthmus:
		lines.append_array(_railway(report.rail))
	if report.trucks_lost or report.sleds_lost:
		lines.append("Lost on the way: %s, with %s." % [_trucks_and_sleds(report.trucks_lost, report.sleds_lost), _load(report.lost, report.men_lost)])
	lines.append("At the depots: %s. We have %s." % [_load(report.depots, report.men_waiting), _trucks_and_sleds(report.trucks, report.sleds)])
	for unit: int in report.short:
		lines.append("The %s runs short of %s." % [units[unit], goods(report.short[unit])])
	for unit: int in report.cut_off:
		var held: Array[Vector2i] = report.cut_off[unit]
		if held:
			lines.append("The Soviets cut off the %s %s. Neither trucks nor sleds can reach it." % [units[unit], where(held[0])])
		else:
			lines.append("Neither trucks nor sleds can reach the %s." % units[unit])
	for number: int in report.cut_roads:
		lines.append("No way through on %s." % road(number))
	for number: int in report.full_roads:
		lines.append("Too much traffic on %s." % road(number))
	return "\n".join(lines)


## What the trains of a division have brought, and what keeps the others.
static func _railway(rail: Dictionary) -> PackedStringArray:
	var lines: PackedStringArray = ["Trains that came: %d." % rail.came]
	if rail.lost:
		lines.append("Trains that were lost: %d, with %s." % [rail.lost, _load(rail.goods_lost, rail.men_lost)])
	if rail.on_the_way or rail.men_on_the_way:
		lines.append("On the way by rail: %s." % _load(rail.on_the_way, rail.men_on_the_way))
	if rail.cut:
		lines.append("The railway was cut %s at %s. %s" % [where(rail.cut.at), clock(rail.cut.since), CUT_BY[rail.cut.by]])
		if "mended_at" in rail.cut:
			lines.append("A repair crew should be done by %s." % clock(rail.cut.mended_at))
		else:
			lines.append("No repair crew can get to it yet.")
	if rail.waiting:
		lines.append("Trains that wait before the cut: %d." % rail.waiting)
	if rail.is_full:
		lines.append("The railway is full, and some of our supplies wait for room on it.")
	return lines


## Names of goods in a row, such as "food and fuel".
static func goods(names: PackedStringArray) -> String:
	var words: PackedStringArray = []
	for its_name in names:
		words.append(GOODS[its_name])
	return _in_a_row(words)


static func _load(kg: Dictionary, its_men: int) -> String:
	var parts: PackedStringArray = []
	for good: String in kg:
		var amount := _weight(kg[good])
		parts.append("%s of %s" % [amount, GOODS[good]])
	if its_men:
		parts.append(men(its_men))
	return _in_a_row(parts) if parts else "nothing"


static func _trucks_and_sleds(trucks: int, sleds: int) -> String:
	var parts: PackedStringArray = []
	if trucks or not sleds:
		parts.append("%d %s" % [trucks, "truck" if trucks == 1 else "trucks"])
	if sleds:
		parts.append("%d %s of horse sleds" % [sleds, "column" if sleds == 1 else "columns"])
	return _in_a_row(parts)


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


## Everything that is known of an enemy unit as `WarSession.enemies_as()` describes it. Only the Division General
## hears which companies found it.
static func enemy_unit(unit: Dictionary, names_companies := false) -> String:
	var title := "A Soviet %s" % unit.size
	if unit.size in ["division", "corps", "army"] and unit.name:
		title = "The Soviet %s" % unit.name
	elif unit.name:
		title += " of the %s" % unit.name
	if unit.under:
		title += ", under the %s" % unit.under
	if unit.parts:
		title += ", with the " + _in_a_row(unit.parts)
	var strength := "About %s, give or take %d%%" % [enemies_in_short(unit), unit.off_by]
	return "%s. %s. Last seen at %s, and found by %s." % [title, strength, clock(unit.seen_at), _finders(unit, names_companies)]


static func _finders(unit: Dictionary, names_companies: bool) -> String:
	var finders: PackedStringArray = []
	if unit.by_aircraft:
		finders.append("aircraft")
	for its: Dictionary in unit.found_by:
		if names_companies:
			for company: int in its.companies:
				finders.append("the %s" % units[company])
			for company: int in its.patrols:
				finders.append("a Patrol of the %s" % units[company])
			continue
		var who: PackedStringArray = []
		if its.companies:
			who.append("a company" if its.companies.size() == 1 else "%d companies" % its.companies.size())
		if its.patrols:
			who.append("a Patrol" if its.patrols.size() == 1 else "%d Patrols" % its.patrols.size())
		finders.append("%s of the %s" % [_in_a_row(who), its.division])
	return _in_a_row(finders)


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


## How the whole front stands, such as "The Finns hold 58 of 60 Strategic Points", and when the Soviets win if
## they have all of Helsinki.
static func whole_front(war: WarSession) -> String:
	var points := war.strategic_points()
	var held := points.filter(func(point: Dictionary) -> bool: return point.held_by == "finns").size()
	var stands := "The Finns hold %d of %d Strategic Points" % [held, points.size()]
	var falls_at: Variant = war.viipuri_falls_at()
	if falls_at == null:
		return stands
	return "%s. The Soviets hold all of Helsinki and win at %s on %s" % [stands, clock(falls_at), date(falls_at)]


## Such as "−12 °C, snow".
static func weather_in_short(weather: Dictionary) -> String:
	var sky := "clear"
	if weather.is_a_storm:
		sky = "snowstorm"
	elif weather.snowfall > 0.0:
		sky = "snow"
	elif weather.rain > 0.0:
		sky = "rain"
	elif weather.is_foggy:
		sky = "fog"
	elif weather.clouds > 0.5:
		sky = "clouds"
	return "%s, %s" % [degrees(weather.temperature), sky]


static func weather(now: Dictionary) -> String:
	var text := "Wind %d m/s, %d cm of snow on the ground." % [roundi(now.wind), roundi(now.snow)]
	if now.visibility < CLEAR:
		text += " You see no further than %d m through the air." % snappedi(now.visibility, 10)
	if now.is_a_storm:
		text += " Nobody starts an attack, and trucks wait until the storm is over. Horse sleds go on."
	return text


## With a real minus sign.
static func degrees(celsius: float) -> String:
	return ("%d °C" % roundi(celsius)).replace("-", "−")


static func forecast(expected: Dictionary) -> String:
	var text := "Forecast for the next 24 hours: %s to %s" % [degrees(expected.lowest), degrees(expected.highest)]
	if expected.has("falls_at") and not expected.has("storm_from"):
		text += ", %s from %s" % ["rain" if expected.lowest > 0.0 else "snow", clock(expected.falls_at)]
	if expected.fog:
		text += ", fog"
	text += "."
	if expected.has("storm_from"):
		text += " A snowstorm from %s to %s stops attacks and trucks." % [clock(expected.storm_from), clock(expected.storm_until)]
	return text


## Whom the ice bears, as `WarSession.ice()` describes it, such as "Ice: the lakes 23 cm, tanks in 12 days."
static func ice(waters: Array[Dictionary]) -> String:
	var parts: PackedStringArray = []
	for water in waters:
		var part := "%s %s" % [water.name, "open" if water.bears == 0 else "%d cm, %s" % [roundi(water.centimetres), water.in_words]]
		if water.has("days"):
			part += ", %s in %s" % ["men" if water.bears == 0 else "tanks", days(water.days)]
		parts.append(part)
	return "Ice, if it stays as cold: %s." % "; ".join(parts)


static func days(number: int) -> String:
	return "%d %s" % [number, "day" if number == 1 else "days"]


## What the division was told from above, such as "Hold the Summa line, because the line can be held."
static func from_above(order: Dictionary) -> String:
	return "%s, because %s." % [goal(order), order.reason]


## Such as "Hold the Summa line".
static func goal(order: Dictionary) -> String:
	var told: String = order.goal
	if "to" in order:
		told = told.format({"place": where(order.to)})
	return told[0].to_upper() + told.substr(1)


## What a corps or an army has to do. To hold a line means that no division goes further back.
static func with_its_reason(order: Dictionary) -> String:
	return "%s, because %s." % [goal(order), order.reason]


## Which of the lines one is, such as "The main line".
static func which_line(line: Dictionary) -> String:
	return line.kind[0].to_upper() + line.kind.substr(1)


static func is_trouble(report: Dictionary) -> bool:
	return report.word not in ["holds", "obeys", "takes_over"]


## What a Division General has written, such as "The line holds. It is at the Summa line with 8208 men, ..."
static func of_a_division(report: Dictionary) -> String:
	return WORDS[report.word] + " It is at the %s line with %d men, lost %d today, and counts %d enemies." % [report.line, report.men, report.losses, report.enemies] + _of_points(report)


## What a Corps General has written. It names the line of its division furthest back.
static func of_a_corps(report: Dictionary) -> String:
	return corps_word(report.word) + " It holds the %s line with %d men, lost %d today, and counts %d enemies." % [report.line, report.men, report.losses, report.enemies] + _of_points(report)


static func corps_word(word: String) -> String:
	return CORPS_WORDS.get(word, WORDS[word])


static func _of_points(report: Dictionary) -> String:
	var told := ""
	if report.surrounded:
		told += " %s of them are surrounded." % report.surrounded
	if report.lost:
		told += " Strategic Points lost: %d." % report.lost.size()
	if report.taken:
		told += " Strategic Points taken: %d." % report.taken.size()
	return told


## Everything that has gone wrong in the corps in the last minute, such as "The 4th Division: The enemy has broken through."
static func corps_troubles(corps: Dictionary, now: int) -> String:
	var lines: PackedStringArray = []
	for division: Dictionary in corps.divisions:
		for report: Dictionary in division.reports:
			if is_trouble(report) and now - report.arrived_at < 60:
				lines.append("The %s: %s" % [division.name, WORDS[report.word]])
	return " ".join(lines)


## What the General of the Army said to the last request for a division, or nothing.
static func army_answer(corps: Dictionary) -> String:
	match corps.answer:
		"lends":
			return "%s lends you the %s." % [corps.army.name, corps.lends]
		"nobody_is_free":
			return "%s has no division to lend. All of them have enemies before them, or too few men." % corps.army.name
		"is_not_needed":
			return "%s lends you nobody, because your divisions can hold out." % corps.army.name
		"has_no_confidence":
			return "%s lends you nobody. Your Standing has to be 35 at least." % corps.army.name
	return ""


## The same for the corps of an army.
static func army_troubles(army: Dictionary, now: int) -> String:
	var lines: PackedStringArray = []
	for corps: Dictionary in army.corps:
		for report: Dictionary in corps.reports:
			if is_trouble(report) and now - report.arrived_at < 60:
				lines.append("The %s: %s" % [corps.name, corps_word(report.word)])
	return " ".join(lines)


## How an Order from above turned out, and what that did to the Standing of the general.
static func judged(order: Dictionary) -> String:
	var did := "you obeyed" if order.was_obeyed else "you did something else"
	return "%s: %s, and it went %s. Standing %+d." % [goal(order), did, "well" if order.went_well else "badly", order.standing]


## Who has come since, for a player in this division, such as "The 6th Division has come to the front."
## Nothing if only the Soviets have changed their commanders.
static func who_commands_now(before: Array[Dictionary], now: Array[Dictionary], own: int, is_the_general: bool) -> String:
	var lines: PackedStringArray = []
	for number in range(before.size(), now.size()):
		lines.append("The %s has come to the front." % now[number].name)
	var was := before[own]
	var forces := now[own]
	if forces.name != was.name:
		lines.append("The %s is called the %s now." % [was.name, forces.name])
	if forces.general.name != was.general.name:
		if is_the_general:
			lines.append("You are %s now, who takes over from %s." % [commander(forces.general), was.general.name])
		else:
			lines.append("%s commands your division now, and no longer %s." % [forces.general.name, was.general.name])
	for general: Dictionary in forces.above:
		if general not in was.above:
			lines.append("%s leads the %s above you now." % [general.name, general.leads])
	return " ".join(lines)


## What is wrong at which companies, as their Reports have just told.
static func troubles(told: Array[Dictionary]) -> String:
	var lines: PackedStringArray = []
	for trouble in told:
		lines.append("The %s: %s." % [units[trouble.unit], CLAIMS[trouble.claim]])
	return " ".join(lines)


## What the Soviets have just taken, such as "The Soviets have taken Terijoki from the 4th Division."
static func points_lost(lost: Array[Dictionary]) -> String:
	var points: PackedStringArray = []
	for point in lost:
		points.append("%s from the %s" % [point.name, point.division])
	return "The Soviets have taken %s." % _in_a_row(points)


## A place in words, such as "0.8 km north of Summa".
static func where(place: Vector2i) -> String:
	if place not in _places:
		if _places.size() >= KEEPS_PLACES:
			_places.clear()
		_places[place] = _from_the_nearest_name(place)
	return _places[place]


## The same for a Corps General, whose map has the Strategic Points of all their divisions, and airfields.
static func near(place: Vector2i, points: Array) -> String:
	if _airfields.is_empty():
		_airfields = IsthmusWalk.landmarks().filter(func(landmark: Dictionary) -> bool: return landmark.kind == "airfield")
	for airfield: Dictionary in _airfields:
		if Vector2(place).distance_to(airfield.at) <= AT_WITHIN:
			return "at the airfield %s" % airfield.name
	return _from_the_nearest(place, points)


static func _from_the_nearest_name(place: Vector2i) -> String:
	return _from_the_nearest(place, _names)


static func _from_the_nearest(place: Vector2i, names: Array) -> String:
	var nearest: Dictionary = names[0]
	for named: Dictionary in names:
		if Vector2(place).distance_to(named.at) < Vector2(place).distance_to(nearest.at):
			nearest = named
	var from_there := Vector2(place) - Vector2(nearest.at)
	# "The road to Hartonen" goes on in the middle of a sentence here.
	var name: String = ("the " + nearest.name.trim_prefix("The ")) if nearest.name.begins_with("The ") else nearest.name
	if from_there.length() <= AT_WITHIN:
		return "at %s" % name
	return "%.1f km %s of %s" % [from_there.length() / 1000.0, direction(from_there), name]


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
