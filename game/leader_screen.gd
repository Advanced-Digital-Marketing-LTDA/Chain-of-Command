class_name LeaderScreen
extends CanvasLayer
## What the Platoon Leader reads and decides: the Order, their squads and their Reports.

signal answered
signal marched(to: Vector2i)

const ANSWERS: Dictionary[String, String] = {
	"obey": "Obey",
	"improvise": "Improvise",
	"refuse": "Refuse",
}
const MEANINGS: Dictionary[String, String] = {
	"obey": "Obey: you promise to do it.",
	"improvise": "Improvise: you will serve the reason for it in your own way.",
	"refuse": "Refuse: you say so openly. Headquarters will send no help.",
}
const MAP_SIZE := Vector2(980.0, 690.0)
## How far the small map reaches from the platoon to each side, in metres, and how far the platoon goes
## before it moves on.
const SMALL_MAP_REACHES := Vector2(700.0, 700.0)
const SMALL_MAP_MOVES := 60.0
const BELOW_THE_BAR := 72.0
const SMALL_MAP_SIZE := Vector2(260.0, 260.0)
const FACTS := "Your answer goes back as a Confirmation. What counts in the end is what you do."
## What a Platoon Leader can say in a Report. The last is offered only while the wire is cut.
const CLAIMS: Array[String] = ["holding", "need_help", "withdrawing", "need_engineers", "need_radio", "need_radio_man", "need_radio_and_man"]
const KEYS := "WASD  run\nLeft click  shoot\n1-4, 5  choose a squad, or all\nRight click  send the squad there\nArrow keys, or drag with the middle button  look around\nMouse wheel  zoom\nV  camera back to you\nF  squad follows you\nC  squad keeps down, or opens fire\nG  squad sends two men after a tank\nLeft click a tank within 6 m  throw a charge\nM  open the map, and click it to march there\nR  send a Report\nO  read the Order\nTab  switch to the General\nH  hide or show this list"

var chosen_squads: Array[int] = [0, 1, 2, 3]

var _war: WarSession
var _order: VBoxContainer
var _order_written: Label
var _order_text: Label
var _general: Label
var _report: VBoxContainer
var _report_note: Label
var _report_buttons: Dictionary[String, Button] = {}
var _losses: Label
## How far the losses in the Report are from the truth.
var _untruth := 0
var _two_runners: Button
var _squads: Label
var _keys: VBoxContainer
var _link: Label
var _map: SituationMap
## Always there, with north at the top.
var _small_map: SituationMap
var _small_map_shows := Vector2.INF
var _here: Label


func _ready() -> void:
	var squads := Ui.panel(self, Control.PRESET_BOTTOM_LEFT)
	_squads = Ui.label("")
	_link = Ui.label("", &"QuietLabel")
	squads.add_child(_squads)
	squads.add_child(_link)
	_keys = Ui.panel(self, Control.PRESET_BOTTOM_RIGHT)
	_keys.add_child(Ui.label(KEYS, &"QuietLabel"))
	_build_map()
	_build_order()
	_build_report()


func begin(war: WarSession) -> void:
	_war = war
	chosen_squads = [0, 1, 2, 3]
	close_report()
	_map_panel().hide()
	_small_map_shows = Vector2.INF
	if war.answer_given().is_empty():
		open_order()
	else:
		_panel(_order).hide()


func waits_for_an_answer() -> bool:
	return visible and _panel(_order).visible


## Whether the arrow keys move the target on the map instead of the camera.
func uses_the_arrow_keys() -> bool:
	return visible and _map_panel().visible


func open_order() -> void:
	close_report()
	_map_panel().hide()
	var order := _war.order()
	_order_written.text = "Order from the Branch General, written at %s" % WarText.clock(order.written_at)
	_order_text.text = WarText.order(order)
	var generals: Array = WarText.GENERALS[_war.relations().harshness]
	_general.text = "What people say about the Branch General: " + generals[_war.service_record(generals.size())]
	_panel(_order).show()


func open_report() -> void:
	if waits_for_an_answer():
		return
	_untruth = 0
	_two_runners.button_pressed = false
	_map_panel().hide()
	_panel(_report).show()


func close_report() -> void:
	_panel(_report).hide()


func show_or_hide_keys() -> void:
	_panel(_keys).visible = not _panel(_keys).visible


func show_or_hide_map() -> void:
	close_report()
	_map_panel().visible = not _map_panel().visible and not waits_for_an_answer()
	_map.picks_a_place = _map_panel().visible


## Chooses one squad, or all of them with -1.
func choose(squad: int) -> void:
	if squad == -1:
		chosen_squads = [0, 1, 2, 3]
	else:
		chosen_squads = [squad]


func show_war() -> void:
	var lines: PackedStringArray = []
	var strengths := _war.squad_strengths()
	var moods := _war.squad_moods()
	var seasonings := _war.squad_seasonings()
	for squad in strengths.size():
		var mark := "▸ " if squad in chosen_squads else "   "
		var its_name := "Reserve" if squad == 3 else "Squad %d" % (squad + 1)
		var keeps_down := ", keeping down" if _war.is_down(squad) else ""
		var hesitates := ", hesitating" if _war.hesitates(squad) else ""
		var mood := ", %s, %s" % [seasonings[squad], moods[squad]] if moods[squad] else ""
		var ran := ", %s ran" % WarText.men(_war.men_running(squad)) if _war.men_running(squad) else ""
		lines.append("%s%s: %s%s%s%s%s" % [mark, its_name, WarText.men(strengths[squad]), mood, ran, keeps_down, hesitates])
	var you := _war.leader_state()
	lines.append("You: %s, %s" % [you.seasoning, you.mood])
	var relations := _war.relations()
	lines.append("Trust of your squads: %d of 100" % relations.trust)
	lines.append("Standing with the Branch General: %d of 100" % relations.standing)
	lines.append("Your charges against tanks: %d" % _war.leader_charges())
	_squads.text = "\n".join(lines)
	_link.text = _links()
	_show_map()
	_show_report()
	if _war.leader_has_fallen() or _war.ending():
		close_report()
		_map_panel().hide()
		_panel(_order).hide()


func _build_map() -> void:
	var stack := Ui.panel(self, Control.PRESET_CENTER)
	stack.add_child(Ui.label("What Headquarters has told you", &"TitleLabel"))
	stack.add_child(Ui.label("Click a place to march there with your whole platoon. The mouse wheel zooms, and dragging with the right button moves the map.", &"QuietLabel"))
	_map = SituationMap.new()
	_map.custom_minimum_size = MAP_SIZE
	_map.place_pressed.connect(_march)
	stack.add_child(_map)
	_map_panel().hide()
	var small := Ui.panel(self, Control.PRESET_TOP_RIGHT)
	_panel(small).offset_top = BELOW_THE_BAR
	_small_map = SituationMap.new()
	_small_map.is_small = true
	_small_map.custom_minimum_size = SMALL_MAP_SIZE
	small.add_child(_small_map)
	_here = Ui.label("", &"QuietLabel")
	small.add_child(_here)


func _march(to: Vector2i) -> void:
	_map_panel().hide()
	marched.emit(to)


## Neighbors and enemies as Headquarters knows them.
func _show_map() -> void:
	var place := Vector2(_war.leader_place())
	if place.distance_to(_small_map_shows) > SMALL_MAP_MOVES:
		_small_map_shows = place
		_small_map.show_only_around(place, SMALL_MAP_REACHES)
	_here.text = _whereabouts()
	_panel(_small_map.get_parent()).visible = not _map_panel().visible
	var marks: Array[Dictionary] = []
	var units := _war.units()
	for unit in units.size():
		marks.append(SituationMap.company(unit, units[unit]))
	for map: SituationMap in [_map, _small_map]:
		if map.is_visible_in_tree():
			map.show_platoon(place, _war.ordered_to(), _war.marches_to())
			map.show_sector(marks, _war.known_enemies(), _war.strategic_points(), _war.guns(), _war.unix_time())


## Where the platoon is in words, and how far it still has to go.
func _whereabouts() -> String:
	var here := Vector2(_war.leader_place())
	var lines: PackedStringArray = ["You are %s." % WarText.where(_war.leader_place())]
	var far := here.distance_to(_war.ordered_to())
	if far > SituationMap.ORDERED_WITHIN:
		lines.append("Your Order: %.1f km %s." % [far / 1000.0, WarText.direction(Vector2(_war.ordered_to()) - here)])
	for to in _war.marches_to():
		lines.append("On the march, %.1f km to go." % (here.distance_to(to) / 1000.0))
	return "\n".join(lines)


func _build_order() -> void:
	_order = Ui.panel(self, Control.PRESET_CENTER)
	_order_written = Ui.label("", &"QuietLabel")
	_order.add_child(_order_written)
	_order_text = Ui.paragraph("", 640.0, &"TitleLabel")
	_order.add_child(_order_text)
	_general = Ui.paragraph("", 640.0, &"QuietLabel")
	_order.add_child(_general)
	for answer in ANSWERS:
		_order.add_child(Ui.paragraph(MEANINGS[answer], 640.0))
	_order.add_child(Ui.paragraph(FACTS, 640.0, &"QuietLabel"))
	var answers := HBoxContainer.new()
	for answer in ANSWERS:
		answers.add_child(Ui.button(ANSWERS[answer], _answer.bind(answer)))
	_order.add_child(answers)


func _build_report() -> void:
	_report = Ui.panel(self, Control.PRESET_CENTER)
	_report.add_child(Ui.label("Send a Report to Headquarters", &"TitleLabel"))
	_report_note = Ui.paragraph("", 640.0)
	_report.add_child(_report_note)
	var losses := HBoxContainer.new()
	losses.add_child(Ui.button("Fewer", _change_losses.bind(-1)))
	losses.add_child(Ui.button("More", _change_losses.bind(1)))
	_losses = Ui.label("")
	losses.add_child(_losses)
	_report.add_child(losses)
	_two_runners = Ui.button("Send two Runners", show_war)
	_two_runners.toggle_mode = true
	_report.add_child(_two_runners)
	var claims := HFlowContainer.new()
	for claim in CLAIMS:
		var button := Ui.button(WarText.CLAIMS[claim], _send_report.bind(claim))
		_report_buttons[claim] = button
		claims.add_child(button)
	_report.add_child(claims)
	_report.add_child(Ui.button("Not now", close_report))


func _links() -> String:
	var lines: PackedStringArray = []
	if _war.wire().is_empty():
		lines.append("Telephone: no wires here")
	else:
		lines.append("Telephone: %s" % ("working" if _war.wire_cuts().is_empty() else "wire cut"))
	lines.append("Radio: %s" % ("working" if _war.radio_works() else "lost"))
	if _war.runners_out() > 0:
		lines.append("Runners out: %d" % _war.runners_out())
	return "\n".join(lines)


func _show_report() -> void:
	var on_foot := _war.carrier() == "runner"
	var way := "It goes by %s. The Staff needs 5 to 15 minutes to pass it on." % WarText.CARRIERS[_war.carrier()]
	if on_foot:
		var minutes := _war.runner_minutes()
		way = "No link works, so a man from your platoon runs with it. He needs %d minutes, and is presumed dead if he isn't back in %d." % [minutes, 2 * minutes]
	_report_note.text = way + " " + _help() + " If your Reports contradict each other, Headquarters will notice."
	_two_runners.visible = on_foot
	_change_losses(0)
	_losses.text = "Losses to write: %d.  The truth: %d." % [_war.losses() + _untruth, _war.losses()]
	for claim in _report_buttons:
		_report_buttons[claim].disabled = on_foot and _war.possible_runners() == 0
	_report_buttons["need_engineers"].visible = not _war.wire_cuts().is_empty()
	for claim: String in WarText.RADIO_HELP:
		_report_buttons[claim].visible = claim == _war.radio_needs()


func _help() -> String:
	var losses := _war.losses_worth_a_reserve()
	if losses == 0:
		return "The Branch General sends you no more help."
	return "The reserve comes if you ask for help and write %d losses or more." % losses


## Keeps the written losses between nobody and the whole platoon.
func _change_losses(by: int) -> void:
	_untruth = clampi(_untruth + by, -_war.losses(), _war.finns() - _war.losses())


func _answer(answer: String) -> void:
	_war.answer(answer)
	_panel(_order).hide()
	answered.emit()


func _send_report(claim: String) -> void:
	_war.report(claim, _war.losses() + _untruth, 2 if _two_runners.button_pressed else 1)
	close_report()


func _map_panel() -> PanelContainer:
	return _panel(_map.get_parent())


func _panel(stack: VBoxContainer) -> PanelContainer:
	return stack.get_parent()
