class_name DayEnd
extends CanvasLayer
## Shows how the day ended, and what the Branch General read against what the platoon wrote.

signal another_day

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
	_stack.add_child(Ui.button("Play another day", another_day.emit))
	show()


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
