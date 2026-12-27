class_name WarText
## The words for everything the simulation names.

const TASKS: Dictionary[String, String] = {
	"hold_until_dark": "Hold the tree line until dark, at 16:00",
	"hold_until_noon": "Hold the tree line until noon, then withdraw",
	"withdraw": "Withdraw from the tree line now",
	"send_report": "Send a Report at once",
}
const UNITS: Array[String] = ["1st Company", "2nd Company", "3rd Company", "4th Company", "5th Company", "6th Company"]
## The parts of the front in the sector, from left to right. The platoon that a Platoon Leader
## commands is at the tree line.
const STRETCHES: Array[String] = ["Lakeshore", "Tree line", "Road", "Ridge"]
const UNIT_TASKS: Dictionary[String, String] = {
	"hold_until_dark": "Hold until dark",
	"hold_until_noon": "Hold until noon",
	"withdraw": "Go into reserve",
	"send_report": "Send a Report",
}
## What the Staff writes to the platoons of a unit, with the stretch filled in.
const PLATOON_ORDERS: Dictionary[String, String] = {
	"hold_until_dark": "Hold the %s until dark, at 16:00, so the next line behind you can be finished.",
	"hold_until_noon": "Hold the %s until noon, then withdraw, so the guns behind you can get away.",
	"withdraw": "Withdraw from the %s now, so your men can fight tomorrow.",
	"take_over": "Take over the trenches at the %s and hold them until dark, so the line stays closed.",
}
const WAIT := "Wait at Headquarters, so there are men to send where they are needed."
const REASONS: Dictionary[String, String] = {
	"hold_until_dark": "so the next line behind you can be finished",
	"hold_until_noon": "so the guns behind you can get away",
	"withdraw": "so your men can fight tomorrow",
	"send_report": "so Headquarters knows where you stand",
}
const CLAIMS: Dictionary[String, String] = {
	"holding": "We are holding",
	"need_help": "We need help",
	"withdrawing": "We are pulling back",
	"need_engineers": "The wire is cut. Send engineers",
	"reserve_arrived": "The reserve is here",
	"will_obey": "We will obey the Order",
	"will_improvise": "We will do it our own way",
	"refuses": "We refuse the Order",
}
## The same, short enough for the Situation Map.
const SHORT_CLAIMS: Dictionary[String, String] = {
	"holding": "Holding",
	"need_help": "Needs help",
	"withdrawing": "Pulling back",
	"need_engineers": "Wire cut",
	"took_over": "Took over the line",
	"will_obey": "Will obey",
	"refuses": "Refuses",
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


static func men(number: int) -> String:
	return "%d %s" % [number, "man" if number == 1 else "men"]


static func news(claim: String, losses: int) -> String:
	return "%s. %s lost." % [CLAIMS[claim], men(losses)]


static func order(task: String) -> String:
	return "%s, %s." % [TASKS[task], REASONS[task]]


## What a unit writes. Only one that has taken over names the stretch.
static func unit_news(claim: String, losses: int, stretch: int) -> String:
	if claim == "took_over":
		return "We have taken over the %s. %s lost." % [STRETCHES[stretch].to_lower(), men(losses)]
	return news(claim, losses)


static func unit_order(order: Dictionary) -> String:
	if order.task == "take_over":
		return "Take over the %s" % STRETCHES[order.stretch].to_lower()
	return UNIT_TASKS[order.task]


## A unit that isn't at any stretch waits in reserve.
static func platoon_order(task: String, stretch: int) -> String:
	if stretch < 0:
		return WAIT
	return PLATOON_ORDERS[task] % STRETCHES[stretch].to_lower()
