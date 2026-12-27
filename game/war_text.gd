class_name WarText
## The words for everything the simulation names.

const TASKS: Dictionary[String, String] = {
	"hold_until_dark": "Hold the tree line until dark, at 16:00",
	"hold_until_noon": "Hold the tree line until noon, then withdraw",
	"withdraw": "Withdraw from the tree line now",
	"send_report": "Send a Report at once",
}
const SHORT_TASKS: Dictionary[String, String] = {
	"hold_until_dark": "Hold until dark",
	"hold_until_noon": "Hold until noon",
	"withdraw": "Withdraw",
	"send_report": "Send a Report",
}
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
