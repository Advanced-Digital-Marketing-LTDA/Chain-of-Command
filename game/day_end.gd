class_name DayEnd
extends CanvasLayer
## Shows how the day ended, and what the Branch General read against what the platoon wrote.

signal next_day
signal new_war
signal switched

const WRONG := Color(1.0, 0.66, 0.5)
## How much of the screen stays free around the panel.
const MARGIN := 16.0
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
	"city": "They have held all of Helsinki for 24 hours.",
	"freed": "No Soviets are left in Finland.",
}
const WAR_WINNERS: Dictionary[String, String] = {
	"finns": "Finland has won the war",
	"soviets": "The Soviet Union has won the war",
}
## What the platoon did, and then whether the reason for its Order was served.
const DEEDS: Dictionary[String, String] = {
	"obeyed": "The platoon did what the Order said",
	"men_ran": "Your men ran, against the Order",
	"improvised": "The platoon did it its own way, as it had said it would",
	"refused_openly": "The platoon refused the Order, and said so",
	"disobeyed_in_secret": "The platoon disobeyed the Order, and told nobody",
	"murdered": "You murdered one of your own men",
}
const WINNERS: Dictionary[String, String] = {
	"finns": "The Finns have won the battle for Summa and Lähde",
	"soviets": "The Soviets have won the battle for Summa and Lähde",
}
const PUNISHMENTS: Dictionary[String, String] = {
	"warning": "The %s warns you in writing.",
	"worse_support": "The %s punishes you with worse support: no reserve and no engineers.",
	"removal": "The %s has removed you.",
	"execution": "The %s has you executed.",
}
## The same for the leader of a squad.
const SQUAD_DEEDS: Dictionary[String, String] = {
	"obeyed": "Your squad did what the Order said",
	"men_ran": "Your men ran, against the Order",
	"improvised": "Your squad did it its own way, as you had said it would",
	"refused_openly": "You refused the Order, and said so",
	"disobeyed_in_secret": "Your squad disobeyed the Order, and you told nobody",
	"murdered": "You murdered one of your own men",
}
const SQUAD_PUNISHMENTS: Dictionary[String, String] = {
	"warning": "The %s warns you.",
	"worse_support": "The %s punishes you with worse support: no more men.",
	"removal": "The %s has removed you.",
	"execution": "The %s has you executed.",
}
const SOLDIER_DEEDS: Dictionary[String, String] = {
	"obeyed": "You did what your Squad Leader told you.",
	"wandered": "You left your squad, or let a job be.",
	"ran": "You ran from the enemy.",
	"murdered": "You murdered one of your own men.",
}
const SOLDIER_PUNISHMENTS: Dictionary[String, String] = {
	"warning": "Your Squad Leader warns you.",
	"execution": "You are executed for running from the enemy.",
}
const SOLDIER_GOES_ON := "You go on as the nearest soldier, from zero."
const GOES_ON := "You go on as the nearest leader at your level, from zero."
const SERVED := ", and the reason for it was served."
const NOT_SERVED := ", and the reason for it was not served."

## Everything but the choices scrolls, so that those never leave the screen.
var _scroll := ScrollContainer.new()
var _panel: PanelContainer
var _stack := VBoxContainer.new()
var _choices := HBoxContainer.new()


func _ready() -> void:
	Ui.scrim(self).offset_top = Ui.BAR
	var panel := Ui.panel(self, Control.PRESET_CENTER)
	_panel = panel.get_parent()
	_panel.offset_top = Ui.BAR / 2.0
	_panel.offset_bottom = Ui.BAR / 2.0
	panel.add_child(_scroll)
	panel.add_child(_choices)
	_scroll.add_child(_stack)
	_stack.minimum_size_changed.connect(_fit)
	get_viewport().size_changed.connect(_fit)


## Makes the panel as big as what is in it, but never bigger than the screen.
func _fit() -> void:
	var frame := _panel.get_theme_stylebox("panel").get_minimum_size()
	var gap := (_choices.get_parent() as VBoxContainer).get_theme_constant("separation")
	var room := get_viewport().get_visible_rect().size - frame - Vector2.ONE * 2.0 * MARGIN
	room.y -= Ui.BAR + _choices.get_combined_minimum_size().y + gap
	var needed := _stack.get_combined_minimum_size()
	needed.x += _scroll.get_v_scroll_bar().get_combined_minimum_size().x
	_scroll.custom_minimum_size = needed.min(room)


func show_result(war: WarSession) -> void:
	for old in _stack.get_children() + _choices.get_children():
		old.get_parent().remove_child(old)
		old.queue_free()
	if war.winner():
		var winners := WAR_WINNERS if war.division() >= 0 else WINNERS
		_stack.add_child(Ui.label(winners[war.winner()], &"TitleLabel"))
		# Only the player can surrender for the Finns, and that is told below.
		if war.victory() != "surrender" or war.winner() == "finns":
			_stack.add_child(Ui.label(VICTORIES[war.victory()], &"QuietLabel"))
		if war.division() >= 0:
			var cost := war.cost_of_the_war()
			_stack.add_child(Ui.label("On the whole border the Finns lost %d men, and the Soviets %d men and %d tanks." % [cost.finns, cost.soviets, cost.tanks]))
	if war.is_general():
		_show_sector(war)
	elif war.post() not in ["corps_general", "army_general", "supreme_commander"]:
		_show_platoon(war)
	if not war.winner():
		_choices.add_child(Ui.button("On to %s" % WarText.date(WarText.next_midnight(war.unix_time())), next_day.emit))
	if war.can_take("general", war.own_platoon(), 0):
		_choices.add_child(Ui.button("Go on as the General", switched.emit))
	_choices.add_child(Ui.button("Start a new war", new_war.emit))
	_fit()
	show()


func _show_platoon(war: WarSession) -> void:
	_stack.add_child(Ui.label(RESULTS[war.ending()], &"TitleLabel"))
	if war.post() == "soldier":
		_show_soldier(war)
		return
	var order := war.order()
	var leads_a_squad := war.post() == "squad_leader"
	var told := WarText.squad_order(order, war.player_place()) if leads_a_squad else WarText.order(order)
	var whom := "you, given" if leads_a_squad else "the platoon, written"
	_stack.add_child(Ui.paragraph("The last Order to reach %s at %s: %s" % [whom, WarText.clock(order.written_at), told], WIDTH))
	var roll_call := war.roll_call()
	var deeds := SQUAD_DEEDS if leads_a_squad else DEEDS
	var served := SERVED if roll_call.reason_served else NOT_SERVED
	_stack.add_child(Ui.paragraph(deeds[roll_call.deed] + ("." if roll_call.deed == "murdered" else served), WIDTH))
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
	_add_reports(war.reports())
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
	var relations := war.relations()
	var verdict := war.verdict()
	for order in war.judged_from_above():
		_stack.add_child(Ui.paragraph("Order from above. " + WarText.judged(order), WIDTH))
	_stack.add_child(Ui.label("Standing with %s: %s.  Trust of the commanders: %s.  Fear: %d." % [WarText.superior(), _changed(relations.standing, verdict.standing), _changed(relations.trust, verdict.trust), relations.fear]))
	if verdict.punishment:
		_stack.add_child(Ui.label("You have been removed by %s. You carry on as your Replacement." % WarText.superior()))
	_add_units(war)
	_add_superiors(war)
	var reports: Array[Dictionary] = []
	for unit in war.units().size():
		for report in war.unit_reports(unit):
			report.unit = unit
			reports.append(report)
	reports.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.written_at < b.written_at)
	var sent := reports.size()
	reports = reports.filter(func(report: Dictionary) -> bool: return report.is_lie or report.is_lost or report.mistake != "" or _is_changed(report))
	_stack.add_child(Ui.label("Reports that were wrong or never came: %d of %d." % [reports.size(), sent]))
	if reports:
		_add_reports(reports)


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
		var its_majors := majors[side[1]]
		var which := "%d of them major: %s" % [its_majors.size(), ", ".join(its_majors)] if its_majors else "none of them major"
		lines.append("%s hold %d Strategic Point%s, %s." % [side[0], held[side[1]], "" if held[side[1]] == 1 else "s", which])
	return "\n".join(lines)


## The truth about every unit, next to the last thing the Branch General read about it.
func _add_units(war: WarSession) -> void:
	var table := _table(["Unit", "Its commander", "Today", "Last Report read", "What the Roll Call found", ""])
	var truths := war.unit_truths()
	var known := war.units()
	for unit in truths.size():
		var truth := truths[unit]
		table.add_child(Ui.label(WarText.units[unit]))
		table.add_child(Ui.label("%s, %s" % [war.unit_commander(unit), war.unit_temperament(unit)]))
		table.add_child(Ui.label("%d lost, %d left" % [truth.losses, truth.standing]))
		table.add_child(Ui.label(_last_read(war.unit_reports(unit))))
		table.add_child(Ui.label(_found(truth)))
		_offer_to_punish(table, war, known[unit], war.remove_commander.bind(unit), war.execute_commander.bind(unit))
	_stack.add_child(table)


## Those who pass on every Order and Report between the general and the companies, and what they did to them.
func _add_superiors(war: WarSession) -> void:
	var superiors := war.superiors()
	var changed: Array[Dictionary] = []
	for superior in superiors:
		changed.append({})
	for unit in war.units().size():
		for order in war.unit_orders(unit):
			_note_changes(changed, order, "Order to the %s" % WarText.units[unit])
		for report in war.unit_reports(unit):
			_note_changes(changed, report, "Report from the %s" % WarText.units[unit])
	var table := _table(["Regiments and battalions", "Its commander", "What they changed", "Kept quiet", ""])
	for number in superiors.size():
		var superior := superiors[number]
		table.add_child(Ui.label(WarText.led_by(superior)))
		table.add_child(Ui.label("%s, %s" % [superior.name, superior.temperament]))
		table.add_child(Ui.paragraph(_what_changed(changed[number]), WIDEST_WORDS))
		table.add_child(Ui.label(str(superior.lies)))
		_offer_to_punish(table, war, superior, war.remove_superior.bind(number), war.execute_superior.bind(number))
	for cell: Control in table.get_children():
		cell.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	_stack.add_child(table)


## Keeps when an officer made each change, under what they changed and how.
func _note_changes(changed: Array[Dictionary], message: Dictionary, what: String) -> void:
	for officer in message.passed_on:
		if officer.change:
			changed[officer.by].get_or_add("%s: %s" % [what, WarText.CHANGES[officer.change]], []).append(officer.at)


## The same change to the same unit takes one line, however often it was made.
func _what_changed(changes: Dictionary) -> String:
	if changes.is_empty():
		return "Nothing"
	var lines: PackedStringArray = []
	for change: String in changes:
		var times: Array = changes[change]
		var often := ", %d times" % times.size() if times.size() > 1 else ""
		lines.append("%s %s%s." % [WarText.clock(times.min()), change, often])
	return "\n".join(lines)


func _offer_to_punish(table: GridContainer, war: WarSession, officer: Dictionary, remove: Callable, execute: Callable) -> void:
	if officer.awaits_a_replacement:
		table.add_child(Ui.label("A new commander comes", &"QuietLabel"))
		return
	var punish := HBoxContainer.new()
	punish.add_child(Ui.button("Remove", _punish.bind(war, remove), &"DangerButton"))
	punish.add_child(Ui.button("Execute", _punish.bind(war, execute), &"DangerButton"))
	table.add_child(punish)


func _is_changed(report: Dictionary) -> bool:
	return report.passed_on.any(func(officer: Dictionary) -> bool: return officer.change != "")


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
## What a soldier did today, and what their Squad Leader thinks of it.
func _show_soldier(war: WarSession) -> void:
	var roll_call := war.roll_call()
	_stack.add_child(Ui.paragraph(SOLDIER_DEEDS[roll_call.deed], WIDTH))
	_stack.add_child(Ui.label("Jobs done: %d.  Jobs you let be: %d." % [roll_call.jobs_done, roll_call.jobs_missed]))
	_stack.add_child(Ui.label("%d of %d Finns and %d Soviets fell." % [war.losses(), war.finns(), war.soviet_losses()]))
	if war.player_has_fallen():
		_stack.add_child(Ui.label("You fell. " + SOLDIER_GOES_ON))
		return
	var verdict := war.verdict()
	_stack.add_child(Ui.label("Standing with your Squad Leader: %s." % _changed(war.relations().standing, verdict.standing)))
	if verdict.punishment:
		var goes_on := " " + SOLDIER_GOES_ON if verdict.punishment == "execution" else ""
		_stack.add_child(Ui.label(SOLDIER_PUNISHMENTS[verdict.punishment] + goes_on))


func _add_relations_of_a_leader(war: WarSession) -> void:
	if war.player_has_fallen():
		_stack.add_child(Ui.label("You fell. " + GOES_ON))
		return
	var relations := war.relations()
	var verdict := war.verdict()
	var leads_a_squad := war.post() == "squad_leader"
	var superior := "Platoon Leader" if leads_a_squad else WarText.general
	var regard := "Standing with the %s: %s.  Trust of your %s: %s."
	_stack.add_child(Ui.label(regard % [superior, _changed(relations.standing, verdict.standing), "squad" if leads_a_squad else "squads", _changed(relations.trust, verdict.trust)]))
	if verdict.punishment:
		var replaced: bool = verdict.punishment in ["removal", "execution"]
		var punishments := SQUAD_PUNISHMENTS if leads_a_squad else PUNISHMENTS
		_stack.add_child(Ui.label(punishments[verdict.punishment] % superior + (" " + GOES_ON if replaced else "")))


func _changed(from: int, by: int) -> String:
	var now := clampi(from + by, 0, 100)
	return str(now) if now == from else "%d, was %d" % [now, from]


## Several units need a column for their names.
func _add_reports(reports: Array[Dictionary]) -> void:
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
			table.add_child(Ui.label(WarText.units[report.unit]))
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
	_stack.add_child(table)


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
	for officer in report.passed_on:
		if officer.change:
			troubles.append("%s %s" % [officer.name, WarText.CHANGES[officer.change]])
	return ". ".join(troubles)


func _table(headings: Array[String]) -> GridContainer:
	var made := GridContainer.new()
	made.columns = headings.size()
	made.add_theme_constant_override("h_separation", 24)
	for heading in headings:
		made.add_child(Ui.label(heading, &"QuietLabel"))
	return made
