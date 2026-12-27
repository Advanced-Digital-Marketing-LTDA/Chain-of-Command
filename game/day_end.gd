class_name DayEnd
extends CanvasLayer
## Shows how the day ended, and what the Branch General read against what the platoon wrote.

signal next_day
signal new_war

const WRONG := Color(1.0, 0.66, 0.5)
const TALLEST_TABLE := 400.0
const WIDTH := 980.0
const RESULTS: Dictionary[String, String] = {
	"held": "The line held until dark",
	"overrun": "The Soviets broke through",
	"given_up": "The line was left empty",
}
## What the platoon did, and then whether the reason for its Order was served.
const DEEDS: Dictionary[String, String] = {
	"obeyed": "The platoon did what the Order said",
	"improvised": "The platoon did it its own way, as it had said it would",
	"refused_openly": "The platoon refused the Order, and said so",
	"disobeyed_in_secret": "The platoon disobeyed the Order, and told nobody",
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
	var ending := war.ending()
	_stack.add_child(Ui.label(RESULTS[ending], &"TitleLabel"))
	var order := war.order()
	_stack.add_child(Ui.paragraph("The last Order to reach the platoon, written at %s: %s" % [WarText.clock(order.written_at), WarText.order(order.task)], WIDTH))
	var roll_call := war.roll_call()
	_stack.add_child(Ui.paragraph(DEEDS[roll_call.deed] + (SERVED if roll_call.reason_served else NOT_SERVED), WIDTH))
	if war.is_general():
		_stack.add_child(Ui.label("Its Platoon Leader was %s." % war.temperament()))
		for report in war.reports():
			if report.written_claim == "withdrawing":
				var left := [WarText.clock(report.written_at), WarText.men(report.true_losses)]
				_stack.add_child(Ui.label("The platoon pulled back at %s, with %s lost." % left))
	if roll_call.lies > 0:
		var whose := "the Platoon Leader's" if war.is_general() else "your"
		_stack.add_child(Ui.label("The Roll Call exposed %s lies. False Reports: %d." % [whose, roll_call.lies]))
	if roll_call.ignored_demands > 0:
		var who := "the platoon" if war.is_general() else "you"
		_stack.add_child(Ui.label("Demands for a Report that %s left unanswered: %d." % [who, roll_call.ignored_demands]))
	var reserve := war.reserve()
	if reserve:
		var sent := "The reserve squad was sent at %s and " % WarText.clock(reserve.sent_at)
		var then := "arrived at %s." % WarText.clock(reserve.arrives_at) if reserve.has_arrived else "was still on its way."
		_stack.add_child(Ui.label(sent + then))
	_stack.add_child(Ui.label("%d of %d Finns and %d Soviets fell. Soviet tanks destroyed: %d." % [war.losses(), war.finns(), war.soviet_losses(), war.tanks_destroyed()]))
	_add_reports(war.reports())
	_add_relations(war)
	var buttons := HBoxContainer.new()
	if war.is_general() and war.leader_can_be_punished():
		buttons.add_child(Ui.button("Remove the Platoon Leader", _punish.bind(war, war.remove_leader)))
		buttons.add_child(Ui.button("Have them executed", _punish.bind(war, war.execute_leader)))
	if war.is_last_day():
		_stack.add_child(Ui.label("The first attack on Summa ends here."))
	else:
		buttons.add_child(Ui.button("On to %s" % WarText.date(war.unix_time() + 86400), next_day.emit))
	buttons.add_child(Ui.button("Start a new war", new_war.emit))
	_stack.add_child(buttons)
	show()


func _punish(war: WarSession, punishment: Callable) -> void:
	punishment.call()
	show_result(war)


## What the day has done to what others think of the player.
func _add_relations(war: WarSession) -> void:
	var relations := war.relations()
	var verdict := war.verdict()
	if war.is_general():
		_stack.add_child(Ui.label("Standing with the Supreme Commander: %s.  Trust of the Platoon Leader: %s.  Fear: %d." % [_changed(relations.standing, verdict.standing), _changed(relations.trust, verdict.trust), relations.fear]))
		if verdict.punishment:
			_stack.add_child(Ui.label("The Supreme Commander has removed you. You carry on as your Replacement."))
		if war.leader_has_fallen():
			_stack.add_child(Ui.label("The Platoon Leader fell. A Replacement takes over."))
		elif not war.leader_can_be_punished():
			_stack.add_child(Ui.label("A Replacement takes over from the Platoon Leader."))
		return
	if war.leader_has_fallen():
		_stack.add_child(Ui.label("You fell. You carry on as your Replacement."))
		return
	_stack.add_child(Ui.label("Standing with the Branch General: %s.  Trust of your squads: %s." % [_changed(relations.standing, verdict.standing), _changed(relations.trust, verdict.trust)]))
	if verdict.punishment:
		var replaced: bool = verdict.punishment in ["removal", "execution"]
		_stack.add_child(Ui.label(PUNISHMENTS[verdict.punishment] + (" You carry on as your Replacement." if replaced else "")))


func _changed(from: int, by: int) -> String:
	var now := clampi(from + by, 0, 100)
	return str(now) if now == from else "%d, was %d" % [now, from]


func _add_reports(reports: Array[Dictionary]) -> void:
	if reports.is_empty():
		_stack.add_child(Ui.label("No Report was sent.", &"QuietLabel"))
		return
	var table := GridContainer.new()
	table.columns = 5
	table.add_theme_constant_override("h_separation", 24)
	for heading: String in ["Written", "The platoon wrote", "Arrived", "The General read", "What went wrong"]:
		table.add_child(Ui.label(heading, &"QuietLabel"))
	for report in reports:
		var written := WarText.news(report.written_claim, report.written_losses)
		var read := WarText.news(report.read_claim, report.read_losses)
		table.add_child(Ui.label(WarText.clock(report.written_at)))
		if report.written_losses != report.true_losses:
			written += " Really %d." % report.true_losses
		table.add_child(Ui.label(written))
		table.add_child(Ui.label(_arrival(report)))
		var shown := Ui.label(read if report.has_arrived else "Nothing")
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
	scroll.custom_minimum_size = Vector2(needed.x + bar, minf(needed.y, TALLEST_TABLE))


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
