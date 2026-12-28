class_name DayEnd
extends CanvasLayer
## Shows how the day ended, and what the Branch General read against what the platoon wrote.

signal next_day
signal new_war
signal switched

const WRONG := Color(1.0, 0.66, 0.5)
const TALLEST_TABLE := 400.0
const TALLEST_SECTOR_TABLE := 210.0
## How wide the words of a Report get before they wrap.
const WIDEST_WORDS := 420.0
const WIDTH := 980.0
const RESULTS: Dictionary[String, String] = {
	"held": "The platoon held",
	"overrun": "The platoon is lost",
	"given_up": "The platoon wasn't where it was needed",
}
const SECTOR_RESULTS: Dictionary[String, String] = {
	"held": "The sector held",
	"overrun": "The Soviets have taken a major Strategic Point",
	"given_up": "You have surrendered",
}
const VICTORIES: Dictionary[String, String] = {
	"points": "The other side has lost every major Strategic Point of its own.",
	"wiped_out": "The other side has nobody left.",
	"surrender": "The other side has surrendered.",
	"called_off": "Five nights of attacks gained nothing, so the Soviets call the attack off.",
}
## What the platoon did, and then whether the reason for its Order was served.
const DEEDS: Dictionary[String, String] = {
	"obeyed": "The platoon did what the Order said",
	"men_ran": "Your men ran, against the Order",
	"improvised": "The platoon did it its own way, as it had said it would",
	"refused_openly": "The platoon refused the Order, and said so",
	"disobeyed_in_secret": "The platoon disobeyed the Order, and told nobody",
}
const WINNERS: Dictionary[String, String] = {
	"finns": "The Finns have won the battle for Summa and Lähde",
	"soviets": "The Soviets have won the battle for Summa and Lähde",
}
const PUNISHMENTS: Dictionary[String, String] = {
	"warning": "The Branch General warns you in writing.",
	"worse_support": "The Branch General punishes you with worse support: no reserve and no engineers.",
	"removal": "The Branch General has removed you.",
	"execution": "The Branch General has you executed.",
}
const SERVED := ", and the reason for it was served."
const NOT_SERVED := ", and the reason for it was not served."

var _stack: VBoxContainer


func _ready() -> void:
	_stack = Ui.panel(self, Control.PRESET_CENTER)


func show_result(war: WarSession) -> void:
	for old in _stack.get_children():
		_stack.remove_child(old)
		old.queue_free()
	if war.winner():
		_stack.add_child(Ui.label(WINNERS[war.winner()], &"TitleLabel"))
		# Only the player can surrender for the Finns, and that is told below.
		if war.victory() != "surrender" or war.winner() == "finns":
			_stack.add_child(Ui.label(VICTORIES[war.victory()], &"QuietLabel"))
	if war.is_general():
		_show_sector(war)
	else:
		_show_platoon(war)
	var buttons := HBoxContainer.new()
	if not war.winner():
		buttons.add_child(Ui.button("On to %s" % WarText.date(WarText.next_midnight(war.unix_time())), next_day.emit))
	if war.can_switch():
		buttons.add_child(Ui.button("Go on as the General", switched.emit))
	buttons.add_child(Ui.button("Start a new war", new_war.emit))
	_stack.add_child(buttons)
	show()


func _show_platoon(war: WarSession) -> void:
	_stack.add_child(Ui.label(RESULTS[war.ending()], &"TitleLabel"))
	var order := war.order()
	_stack.add_child(Ui.paragraph("The last Order to reach the platoon, written at %s: %s" % [WarText.clock(order.written_at), WarText.order(order)], WIDTH))
	var roll_call := war.roll_call()
	_stack.add_child(Ui.paragraph(DEEDS[roll_call.deed] + (SERVED if roll_call.reason_served else NOT_SERVED), WIDTH))
	if roll_call.lies > 0:
		_stack.add_child(Ui.label("The Roll Call exposed your lies. False Reports: %d." % roll_call.lies))
	if roll_call.ignored_demands > 0:
		_stack.add_child(Ui.label("Demands for a Report that you left unanswered: %d." % roll_call.ignored_demands))
	var reserve := war.reserve()
	if reserve:
		var sent := "The reserve squad was sent at %s and " % WarText.clock(reserve.sent_at)
		var then := "arrived at %s." % WarText.clock(reserve.arrives_at) if reserve.has_arrived else "was still on its way."
		_stack.add_child(Ui.label(sent + then))
	_stack.add_child(Ui.label("%d of %d Finns and %d Soviets fell. Soviet tanks destroyed: %d." % [war.losses(), war.finns(), war.soviet_losses(), war.tanks_destroyed()]))
	_add_reports(war.reports(), TALLEST_TABLE)
	_add_relations_of_a_leader(war)


func _show_sector(war: WarSession) -> void:
	_stack.add_child(Ui.label(SECTOR_RESULTS[war.ending()], &"TitleLabel"))
	var truth := war.sector_truth()
	_stack.add_child(Ui.paragraph(_changed_hands(truth.points), WIDTH))
	_stack.add_child(Ui.label("Today the Finns lost %d men and the Soviets %d. Soviet tanks destroyed: %d." % [truth.losses, truth.soviet_losses, truth.tanks_destroyed]))
	_stack.add_child(Ui.label("In the whole battle the Finns lost %d men and the Soviets %d. Soviet tanks destroyed: %d." % [truth.all_losses, truth.all_soviet_losses, truth.all_tanks_destroyed], &"QuietLabel"))
	if truth.prisoners + truth.soviet_prisoners > 0:
		_stack.add_child(Ui.label("Among them, %d Finns and %d Soviets surrendered today." % [truth.prisoners, truth.soviet_prisoners]))
	if truth.hit_by_our_guns > 0:
		_stack.add_child(Ui.label("Finns killed by your own guns: %d." % truth.hit_by_our_guns))
	_add_units(war)
	var reports: Array[Dictionary] = []
	for unit in war.units().size():
		for report in war.unit_reports(unit):
			report.unit = unit
			reports.append(report)
	reports.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.written_at < b.written_at)
	var sent := reports.size()
	reports = reports.filter(func(report: Dictionary) -> bool: return report.is_lie or report.is_lost or report.mistake != "")
	_stack.add_child(Ui.label("Reports that were wrong or never came: %d of %d." % [reports.size(), sent]))
	if reports:
		_add_reports(reports, TALLEST_SECTOR_TABLE)
	var relations := war.relations()
	var verdict := war.verdict()
	_stack.add_child(Ui.label("Standing with the Supreme Commander: %s.  Trust of the commanders: %s.  Fear: %d." % [_changed(relations.standing, verdict.standing), _changed(relations.trust, verdict.trust), relations.fear]))
	if verdict.punishment:
		_stack.add_child(Ui.label("The Supreme Commander has removed you. You carry on as your Replacement."))


## The Strategic Points of each side that the other one holds.
func _changed_hands(points: Array[Dictionary]) -> String:
	var held := {"finns": 0, "soviets": 0}
	var majors: Dictionary[String, PackedStringArray] = {"finns": [], "soviets": []}
	for point in points:
		held[point.held_by] += 1
		if point.is_major:
			majors[point.held_by].append(point.name)
	var lines: PackedStringArray = []
	for side: Array in [["The Finns", "finns"], ["The Soviets", "soviets"]]:
		var its_majors := ", ".join(majors[side[1]]) if majors[side[1]] else "none"
		lines.append("%s hold %d Strategic Points. Major ones: %s." % [side[0], held[side[1]], its_majors])
	return "\n".join(lines)


## The truth about every unit, next to the last thing the Branch General read about it.
func _add_units(war: WarSession) -> void:
	var table := _table(["Unit", "Its commander", "Today", "Last Report read", "What the Roll Call found", ""])
	var truths := war.unit_truths()
	var known := war.units()
	for unit in truths.size():
		var truth := truths[unit]
		table.add_child(Ui.label(WarText.UNITS[unit]))
		table.add_child(Ui.label(war.unit_temperament(unit).capitalize()))
		table.add_child(Ui.label("%d lost, %d left" % [truth.losses, truth.standing]))
		table.add_child(Ui.label(_last_read(war.unit_reports(unit))))
		table.add_child(Ui.label(_found(truth)))
		if known[unit].awaits_a_replacement:
			table.add_child(Ui.label("A new commander comes", &"QuietLabel"))
			continue
		var punish := HBoxContainer.new()
		punish.add_child(Ui.button("Remove", _punish.bind(war, war.remove_commander.bind(unit))))
		punish.add_child(Ui.button("Execute", _punish.bind(war, war.execute_commander.bind(unit))))
		table.add_child(punish)
	_stack.add_child(table)


func _last_read(reports: Array[Dictionary]) -> String:
	var newest := {}
	for report in reports:
		if report.has_arrived and (newest.is_empty() or report.written_at > newest.written_at):
			newest = report
	if newest.is_empty():
		return "None"
	return "%s, %d lost" % [WarText.SHORT_CLAIMS[newest.read_claim], newest.read_losses]


func _found(truth: Dictionary) -> String:
	var found: PackedStringArray = []
	if truth.disobeyed:
		found.append("Disobeyed")
	if truth.lies > 0:
		found.append("Lied %d times" % truth.lies if truth.lies > 1 else "Lied once")
	return ". ".join(found) if found else "Nothing wrong"


func _punish(war: WarSession, punishment: Callable) -> void:
	punishment.call()
	show_result(war)


## What the day has done to what others think of the player.
func _add_relations_of_a_leader(war: WarSession) -> void:
	if war.leader_has_fallen():
		_stack.add_child(Ui.label("You fell. You carry on as your Replacement."))
		return
	var relations := war.relations()
	var verdict := war.verdict()
	_stack.add_child(Ui.label("Standing with the Branch General: %s.  Trust of your squads: %s." % [_changed(relations.standing, verdict.standing), _changed(relations.trust, verdict.trust)]))
	if verdict.punishment:
		var replaced: bool = verdict.punishment in ["removal", "execution"]
		_stack.add_child(Ui.label(PUNISHMENTS[verdict.punishment] + (" You carry on as your Replacement." if replaced else "")))


func _changed(from: int, by: int) -> String:
	var now := clampi(from + by, 0, 100)
	return str(now) if now == from else "%d, was %d" % [now, from]


## Several units need a column for their names.
func _add_reports(reports: Array[Dictionary], tallest: float) -> void:
	if reports.is_empty():
		_stack.add_child(Ui.label("No Report was sent.", &"QuietLabel"))
		return
	var by_unit: bool = "unit" in reports[0]
	var headings: Array[String] = ["Written", "The platoon wrote", "Arrived", "The General read", "What went wrong"]
	if by_unit:
		headings = ["Unit", "Written", "The unit wrote", "Arrived", "You read", "What went wrong"]
	var table := _table(headings)
	for report in reports:
		if by_unit:
			table.add_child(Ui.label(WarText.UNITS[report.unit]))
		var written := WarText.unit_news(report.written_claim, report.written_losses, report.written_enemies)
		var read := WarText.unit_news(report.read_claim, report.read_losses, report.read_enemies)
		table.add_child(Ui.label(WarText.clock(report.written_at)))
		if report.written_losses != report.true_losses:
			written += " Really %d." % report.true_losses
		table.add_child(Ui.paragraph(written, WIDEST_WORDS) if by_unit else Ui.label(written))
		table.add_child(Ui.label(_arrival(report)))
		var shown := Ui.paragraph(read if report.has_arrived else "Nothing", WIDEST_WORDS if by_unit else 0.0)
		if not by_unit:
			shown.autowrap_mode = TextServer.AUTOWRAP_OFF
		if report.has_arrived and report.mistake:
			shown.add_theme_color_override("font_color", WRONG)
		table.add_child(shown)
		table.add_child(Ui.label(_trouble(report)))
	var scroll := ScrollContainer.new()
	scroll.add_child(table)
	_stack.add_child(scroll)
	# As wide as the table and its scroll bar, but never so tall that the button below leaves the screen.
	var bar := scroll.get_v_scroll_bar().get_combined_minimum_size().x
	var needed := table.get_combined_minimum_size()
	scroll.custom_minimum_size = Vector2(needed.x + bar, minf(needed.y, tallest))


func _arrival(report: Dictionary) -> String:
	if report.is_lost:
		return "Never"
	return WarText.clock(report.arrives_at) if report.has_arrived else "Too late"


func _trouble(report: Dictionary) -> String:
	var troubles: PackedStringArray = []
	if report.is_lie:
		troubles.append("A lie")
	if report.is_lost:
		troubles.append("The Runner was killed")
	elif report.mistake:
		troubles.append(WarText.MISTAKES[report.mistake])
	return ". ".join(troubles)


func _table(headings: Array[String]) -> GridContainer:
	var made := GridContainer.new()
	made.columns = headings.size()
	made.add_theme_constant_override("h_separation", 24)
	for heading in headings:
		made.add_child(Ui.label(heading, &"QuietLabel"))
	return made
