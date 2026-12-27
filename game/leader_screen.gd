class_name LeaderScreen
extends CanvasLayer
## What the Platoon Leader reads and decides: the Order, their squads and their Reports.

signal answered

const ANSWERS: Dictionary[String, String] = {
	"obey": "Obey",
	"improvise": "Improvise",
	"refuse": "Refuse",
}
const MEANINGS: Dictionary[String, String] = {
	"obey": "Obey: you will stay on the line. The Staff can send a reserve squad if you ask for help.",
	"improvise": "Improvise: you will stop them your own way, from wherever you choose. The Staff can still send help.",
	"refuse": "Refuse: you won't promise to stop them. The Staff will send no help.",
}
## What a Platoon Leader can say in a Report.
const CLAIMS: Array[String] = ["holding", "need_help", "withdrawing"]
const KEYS := "WASD  run\nLeft click  shoot\n1-4, 5  choose a squad, or all\nRight click  send the squad\nF  squad follows you\nR  send a Report\nO  read the Order"

var chosen_squads: Array[int] = [0, 1, 2, 3]

var _war: WarSession
var _order: VBoxContainer
var _report: VBoxContainer
var _report_note: Label
var _report_buttons: Array[Button] = []
var _squads: Label
var _runner: Label


func _ready() -> void:
	var squads := Ui.panel(self, Control.PRESET_BOTTOM_LEFT)
	_squads = Ui.label("")
	_runner = Ui.label("", &"QuietLabel")
	squads.add_child(_squads)
	squads.add_child(_runner)
	Ui.panel(self, Control.PRESET_BOTTOM_RIGHT).add_child(Ui.label(KEYS, &"QuietLabel"))

	_order = Ui.panel(self, Control.PRESET_CENTER)
	_order.add_child(Ui.label("Order from the Branch General, through the Staff", &"QuietLabel"))
	_order.add_child(Ui.label(WarText.TASKS["hold_until_dark"] + ".", &"TitleLabel"))
	for answer in ANSWERS:
		_order.add_child(Ui.paragraph(MEANINGS[answer], 640.0))
	var answers := HBoxContainer.new()
	for answer in ANSWERS:
		answers.add_child(Ui.button(ANSWERS[answer], _answer.bind(answer)))
	_order.add_child(answers)

	_report = Ui.panel(self, Control.PRESET_CENTER)
	_report.add_child(Ui.label("Send a Report to the Branch General", &"TitleLabel"))
	_report_note = Ui.paragraph("", 560.0)
	_report.add_child(_report_note)
	var claims := HBoxContainer.new()
	for claim in CLAIMS:
		var button := Ui.button(WarText.CLAIMS[claim], _send_report.bind(claim))
		_report_buttons.append(button)
		claims.add_child(button)
	_report.add_child(claims)
	_report.add_child(Ui.button("Not now", close_report))


func begin(war: WarSession) -> void:
	_war = war
	chosen_squads = [0, 1, 2, 3]
	close_report()
	_panel(_order).visible = war.answer_given().is_empty()


func waits_for_an_answer() -> bool:
	return visible and _panel(_order).visible


func open_order() -> void:
	close_report()
	_panel(_order).show()


func open_report() -> void:
	if waits_for_an_answer():
		return
	_panel(_report).show()


func close_report() -> void:
	_panel(_report).hide()


## Chooses one squad, or all of them with -1.
func choose(squad: int) -> void:
	if squad == -1:
		chosen_squads = [0, 1, 2, 3]
	else:
		chosen_squads = [squad]


func show_war() -> void:
	var lines: PackedStringArray = []
	var strengths := _war.squad_strengths()
	for squad in strengths.size():
		var mark := "▸ " if squad in chosen_squads else "   "
		var its_name := "Reserve" if squad == 3 else "Squad %d" % (squad + 1)
		lines.append("%s%s: %d men" % [mark, its_name, strengths[squad]])
	_squads.text = "\n".join(lines)
	var out := _war.report_on_its_way()
	_runner.text = "Your Report is on its way" if out else "A runner is ready for a Report"
	for button in _report_buttons:
		button.disabled = out
	var note := "Your losses go with it: %d of %d. It can arrive late, or wrong." % [_war.losses(), _war.finns()]
	_report_note.text = "Your last Report is still on its way. The runner must arrive first." if out else note
	if _war.leader_has_fallen() or _war.ending():
		close_report()
		_panel(_order).hide()


func _answer(answer: String) -> void:
	_war.answer(answer)
	_panel(_order).hide()
	answered.emit()


func _send_report(claim: String) -> void:
	_war.report(claim)
	close_report()


func _panel(stack: VBoxContainer) -> PanelContainer:
	return stack.get_parent()
