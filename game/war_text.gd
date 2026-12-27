class_name WarText
## The words for everything the simulation names.

const TASKS: Dictionary[String, String] = {
	"hold_until_dark": "Hold the tree line until dark, at 16:00",
	"hold_until_noon": "Hold the tree line until noon, then withdraw",
	"withdraw": "Withdraw from the tree line now",
}
const CLAIMS: Dictionary[String, String] = {
	"holding": "We are holding",
	"need_help": "We need help",
	"withdrawing": "We are pulling back",
	"reserve_arrived": "The reserve is here",
}


static func clock(unix_time: int) -> String:
	var time := Time.get_datetime_dict_from_unix_time(unix_time)
	return "%02d:%02d" % [time.hour, time.minute]


static func news(claim: String, losses: int) -> String:
	return "%s. %d %s lost." % [CLAIMS[claim], losses, "man" if losses == 1 else "men"]
