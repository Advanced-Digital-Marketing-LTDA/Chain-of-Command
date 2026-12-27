class_name DayEnd
extends CanvasLayer
## Shows how the day ended, and what the Branch General read against what the platoon wrote.

signal another_day

const WRONG := Color(1.0, 0.66, 0.5)
const TALLEST_TABLE := 480.0
const RESULTS: Dictionary[String, String] = {
	"held": "The line held until dark",
	"overrun": "The Soviets broke through",
	"given_up": "The line was left empty",
}
const LEADER_VERDICTS: Dictionary[String, Dictionary] = {
	"obey": {
		"held": "You promised to hold, and you did.",
		"overrun": "You promised to hold, and the platoon stayed until it was overrun.",
		"given_up": "You promised to hold, but the platoon left the line.",
	},
	"improvise": {
		"held": "You did it your own way, and it worked.",
		"overrun": "You did it your own way, and it wasn't enough.",
		"given_up": "Your own way was to leave the line, and nobody was there to defend it.",
	},
	"refuse": {
		"held": "You refused the Order, yet the platoon held.",
		"overrun": "You refused the Order. The platoon stayed without help and was overrun.",
		"given_up": "You refused the Order, and the platoon left the line.",
	},
}

var _stack: VBoxContainer


func _ready() -> void:
	_stack = Ui.panel(self, Control.PRESET_CENTER)


func show_result(war: WarSession) -> void:
	for old in _stack.get_children():
		_stack.remove_child(old)
		old.queue_free()
	var ending := war.ending()
	_stack.add_child(Ui.label(RESULTS[ending], &"TitleLabel"))
	if war.is_general():
		var order := war.last_order()
		var sent := [WarText.clock(order.written_at), WarText.TASKS[order.task]]
		_stack.add_child(Ui.paragraph("Your last Order, sent at %s: %s." % sent, 820.0))
		for report in war.reports():
			if report.written_claim == "withdrawing":
				var left := [WarText.clock(report.written_at), report.written_losses]
				_stack.add_child(Ui.label("The platoon pulled back at %s, with %d men lost." % left))
	else:
		_stack.add_child(Ui.paragraph(LEADER_VERDICTS[war.answer_given()][ending], 820.0))
	var reserve := war.reserve()
	if reserve:
		var sent := "The reserve squad was sent at %s and " % WarText.clock(reserve.sent_at)
		var then := "arrived at %s." % WarText.clock(reserve.arrives_at) if reserve.has_arrived else "was still on its way."
		_stack.add_child(Ui.label(sent + then))
	_stack.add_child(Ui.label("%d of %d Finns and %d Soviets fell." % [war.losses(), war.finns(), war.soviet_losses()]))
	_add_reports(war.reports())
	_stack.add_child(Ui.button("Play another day", another_day.emit))
	show()


func _add_reports(reports: Array[Dictionary]) -> void:
	if reports.is_empty():
		_stack.add_child(Ui.label("No Report was sent.", &"QuietLabel"))
		return
	var table := GridContainer.new()
	table.columns = 4
	table.add_theme_constant_override("h_separation", 28)
	for heading: String in ["Written", "The platoon wrote", "Arrived", "The General read"]:
		table.add_child(Ui.label(heading, &"QuietLabel"))
	for report in reports:
		var written := WarText.news(report.written_claim, report.written_losses)
		var read := WarText.news(report.read_claim, report.read_losses)
		table.add_child(Ui.label(WarText.clock(report.written_at)))
		table.add_child(Ui.label(written))
		table.add_child(Ui.label(WarText.clock(report.arrives_at) if report.has_arrived else "Too late"))
		var shown := Ui.label(read if report.has_arrived else "Nothing")
		if report.has_arrived and read != written:
			shown.add_theme_color_override("font_color", WRONG)
		table.add_child(shown)
	var scroll := ScrollContainer.new()
	scroll.add_child(table)
	_stack.add_child(scroll)
	# As wide as the table and its scroll bar, but never so tall that the button below leaves the screen.
	var bar := scroll.get_v_scroll_bar().get_combined_minimum_size().x
	var needed := table.get_combined_minimum_size()
	scroll.custom_minimum_size = Vector2(needed.x + bar, minf(needed.y, TALLEST_TABLE))
