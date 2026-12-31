class_name LeaderScreen
extends CanvasLayer
## What the Platoon Leader or a Squad Leader reads and decides: the Order, their squads and their Reports.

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
## The same for the leader of a squad.
const SQUAD_MEANINGS: Dictionary[String, String] = {
	"obey": "Obey: you promise to do it, and your squad sets out.",
	"improvise": "Improvise: you will serve the reason for it in your own way.",
	"refuse": "Refuse: you say so openly.",
}
const SQUAD_FACTS := "What counts in the end is what your squad does."
const SQUAD_CLAIMS: Array[String] = ["holding", "need_help", "withdrawing"]
## How far the map of a Squad Leader reaches at first, and how close their squad is to where it should be,
## in metres.
const SQUAD_MAP_REACHES := Vector2(170.0, 120.0)
const SQUAD_AT_ITS_POST := 40.0
## On the Isthmus, the map of a Platoon Leader opens this far around them, in metres.
const MAP_REACHES := Vector2(5000.0, 3500.0)
const MARCHES_WITH: Dictionary[String, String] = {
	"platoon_leader": "Click a place to march there with your whole platoon. ",
	"squad_leader": "Click a place to march there with your squad. ",
	"soldier": "Click a place to march there by yourself. ",
}
## What a Platoon Leader can say in a Report. The last is offered only while the wire is cut.
const CLAIMS: Array[String] = ["holding", "need_help", "withdrawing", "need_supplies", "need_engineers", "need_radio", "need_radio_man", "need_radio_and_man"]
const KEYS_FROM_ABOVE := "WASD  run, X  crouch, R  reload, Z  bandage yourself\nY  take the weapon that lies here, U  only its rounds\nLeft click  shoot, or throw a charge at a tank within 6 m\n1-5, 6  choose a squad, or all\nRight click, or Q  squad goes there, T  attacks there\nF  squad follows you, G  sends two men after a tank\nC  squad keeps down, or opens fire, E  holds its fire\nK  praise the squad leader, L  blame him\nArrow keys, or middle button  look around, V  back to you\nMouse wheel  zoom\nM  open the map, and click it to march there\nN  send a Report, O  read the Order\nP  first person, Tab  next Post"
## Whoever has more breath left than this doesn't think of it.
const SHOWS_BREATH_BELOW := 80
## Whoever is with the Platoon Leader is in no squad.
const NO_SQUAD := -1
const KEYS_IN_PERSON := "WASD  run\nLeft click  shoot, or throw a charge at a tank within 6 m\nRight button  look over the sights\nMouse wheel  set the sights further, or closer\nR  reload, J  throw a grenade\nX  crouch, Z  bandage yourself\nY  take the weapon that lies here, U  only its rounds\nB  binoculars\nQ  squad goes where you look\nT  squad attacks there\nF  squad follows you\nC  squad keeps down, or opens fire\nE  squad holds its fire, or stops holding it\nG  squad sends two men after a tank\nM  map, and click it to march there\nN  send a Report\nO  read the Order\nSpace  pause, which frees the mouse\nTab  switch to the next Post"
const KEYS_OF_A_SOLDIER := "WASD  run\nLeft click  shoot, or throw a charge at a tank within 6 m\nRight button  look over the sights\nMouse wheel  set the sights further, or closer\nR  reload, J  throw a grenade\nX  crouch, Z  bandage yourself\nY  take the weapon that lies here, U  only its rounds\nM  map, and click it to march there\nSpace  pause, which frees the mouse\nTab  switch to the next Post"
const KEYS_OF_A_PLATOON_LEADER := "\n1-5, 6  choose a squad, or all\nK  praise the squad leader, L  blame him\nP  view from above"

var chosen_squads: Array[int] = [0, 1, 2, 3, 4]

var _war: WarSession
var _order: VBoxContainer
var _order_written: Label
var _order_text: Label
var _general: Label
var _answers: Dictionary[String, Label] = {}
var _facts: Label
var _report: VBoxContainer
var _report_note: Label
var _report_buttons: Dictionary[String, Button] = {}
var _losses: Label
## How far the losses in the Report are from the truth.
var _untruth := 0
var _two_runners: Button
var _squads: Label
## What the player has open stays open in every Post.
var _shows_squads := true
var _squads_button: Button
var _keys: VBoxContainer
var _keys_button: Button
var _keys_text: Label
var _report_title: Label
var _map_title: Label
var _map_help: Label
var _link: Label
var _map: SituationMap
## Always there, with north at the top.
var _small_map: SituationMap
var _small_map_shows: Array[Vector2] = []
var _here: Label


func _ready() -> void:
	var squads := Ui.panel(self, Control.PRESET_BOTTOM_LEFT)
	_squads = Ui.label("")
	_link = Ui.label("", &"QuietLabel")
	_squads_button = _opener(show_or_hide_squads)
	squads.add_child(_squads_button)
	squads.add_child(_squads)
	squads.add_child(_link)
	_keys = Ui.panel(self, Control.PRESET_BOTTOM_RIGHT)
	_keys_text = Ui.label("", &"QuietLabel")
	_keys_button = _opener(show_or_hide_keys)
	_keys.add_child(_keys_button)
	_keys.add_child(_keys_text)
	_build_map()
	_build_order()
	_build_report()


func begin(war: WarSession, walk: IsthmusWalk) -> void:
	_war = war
	for map: SituationMap in [_map, _small_map]:
		map.begin(walk)
	var leads_a_squad := _is_in_a_squad()
	chosen_squads = [0, 1, 2, 3, 4]
	if leads_a_squad:
		chosen_squads = [war.own_squad()]
	_report_title.text = "Send a Report to the Platoon Leader" if leads_a_squad else "Send a Report to Headquarters"
	_map_title.text = "Your platoon" if leads_a_squad else "Your company"
	_map_help.text = MARCHES_WITH[war.post()] + "The mouse wheel zooms, and dragging with the right button moves the map."
	_map.own_name = "Your squad" if leads_a_squad else "Your platoon"
	_map.ordered_within = SQUAD_AT_ITS_POST if leads_a_squad else SituationMap.ORDERED_WITHIN
	if not leads_a_squad:
		_map.show_everything()
	for answer in _answers:
		_answers[answer].text = SQUAD_MEANINGS[answer] if leads_a_squad else MEANINGS[answer]
	_facts.text = SQUAD_FACTS if leads_a_squad else FACTS
	_general.visible = not leads_a_squad
	close_report()
	_map_panel().hide()
	_small_map_shows = []
	if war.answer_given().is_empty() and not _is_a_soldier():
		open_order()
	else:
		_panel(_order).hide()


func waits_for_an_answer() -> bool:
	return visible and _panel(_order).visible


## How high up the panel of the squads begins.
func squads_from() -> float:
	return _panel(_squads.get_parent()).position.y


## Whether something is open that takes clicks.
func has_a_panel_open() -> bool:
	return waits_for_an_answer() or _map_panel().visible or _panel(_report).visible


func _leads_a_squad() -> bool:
	return _war.post() == "squad_leader"


func _is_a_soldier() -> bool:
	return _war.post() == "soldier"


## Whether the player is with one squad, as its leader or as one of its soldiers.
func _is_in_a_squad() -> bool:
	return _leads_a_squad() or _is_a_soldier()


## Whether the arrow keys move the target on the map instead of the camera.
func uses_the_arrow_keys() -> bool:
	return visible and _map_panel().visible


func open_order() -> void:
	# A soldier is told what to do, and answers to nobody in writing.
	if _is_a_soldier():
		return
	close_report()
	_map_panel().hide()
	var order := _war.order()
	if _leads_a_squad():
		var way := "shouted" if order.shouted else "brought by a Runner. Given"
		_order_written.text = "Order from the Platoon Leader, %s at %s" % [way, WarText.clock(order.written_at)]
		_order_text.text = WarText.squad_order(order, _war.player_place())
		_panel(_order).show()
		return
	_order_written.text = "Order from %s, written at %s" % [_who_commands(), WarText.clock(order.written_at)]
	_order_text.text = WarText.order(order)
	_general.visible = not WarText.is_the_isthmus
	if _general.visible:
		var generals: Array = WarText.GENERALS[_war.relations().harshness]
		_general.text = "What people say about the Branch General: " + generals[_war.service_record(generals.size())]
	_panel(_order).show()


## The general whose Orders the platoon gets. Those above him command the companies that cover the main line.
func _who_commands() -> String:
	if not WarText.is_the_isthmus:
		return "the " + WarText.general
	var forces := _war.own_forces()
	return WarText.commander(forces.above[0] if _war.covers_the_main_line() else forces.general)


func open_report() -> void:
	if waits_for_an_answer() or _is_a_soldier():
		return
	_untruth = 0
	_two_runners.button_pressed = false
	_map_panel().hide()
	_panel(_report).show()


func close_report() -> void:
	_panel(_report).hide()


func show_or_hide_keys() -> void:
	show_keys(not _keys_text.visible)


func show_keys(shows: bool) -> void:
	_keys_text.visible = shows
	_keys_button.text = "Hide (H)" if shows else "Keys (H)"


## Who is in the squads, how they are and what they have.
func show_or_hide_squads() -> void:
	_shows_squads = not _shows_squads


func show_or_hide_map() -> void:
	close_report()
	_map_panel().visible = not _map_panel().visible and not waits_for_an_answer()
	_map.picks_a_place = _map_panel().visible
	if _map_panel().visible and _is_in_a_squad():
		_map.show_all_of(_places_of_the_platoon(), SQUAD_MAP_REACHES)
	elif _map_panel().visible and WarText.is_the_isthmus:
		_map.show_only_around(_war.leader_place(), MAP_REACHES)


## Chooses one squad, or all of them with -1.
func choose(squad: int) -> void:
	if _is_in_a_squad():
		return
	if squad == -1:
		chosen_squads = [0, 1, 2, 3, 4]
	else:
		chosen_squads = [squad]


## Everyone with a job in this squad, or in none, and how good he is at it.
func _specialists(squad: int) -> String:
	var men: PackedStringArray = []
	for man in _war.specialists():
		if man.get("squad", NO_SQUAD) == squad:
			men.append("%s: %s" % [WarText.TRADES[man.trade], man.seasoning])
	return ", ".join(men)


func _who_is_with_you() -> String:
	var runners := _war.runners_left()
	var men: PackedStringArray = []
	if _war.has_a_sergeant():
		men.append("your sergeant")
	if runners:
		men.append("1 runner" if runners == 1 else "%d runners" % runners)
	return " and ".join(men) if men else "nobody"


func show_war(in_first_person: bool) -> void:
	_keys_text.text = KEYS_FROM_ABOVE
	if in_first_person:
		_keys_text.text = KEYS_IN_PERSON + ("" if _leads_a_squad() else KEYS_OF_A_PLATOON_LEADER)
	if _is_a_soldier():
		_keys_text.text = KEYS_OF_A_SOLDIER
	var lines: PackedStringArray = []
	var strengths := _war.squad_strengths()
	var moods := _war.squad_moods()
	var seasonings := _war.squad_seasonings()
	for squad in strengths.size():
		if _is_in_a_squad() and squad != _war.own_squad():
			continue
		var mark := "▸ " if squad in chosen_squads else "   "
		var its_name := "Reserve" if squad == 4 else "Squad %d" % (squad + 1)
		var keeps_down := ", keeping down" if _war.is_down(squad) else ""
		var holds_fire := ", holding fire" if _war.is_holding_fire(squad) else ""
		var hesitates := ", hesitating" if _war.hesitates(squad) else ""
		var mood := ", %s, %s" % [seasonings[squad], moods[squad]] if moods[squad] else ""
		var ran := ", %s ran" % WarText.men(_war.men_running(squad)) if _war.men_running(squad) else ""
		lines.append("%s%s: %s%s%s%s%s%s" % [mark, its_name, WarText.men(strengths[squad]), mood, ran, keeps_down, holds_fire, hesitates])
		if not _is_in_a_squad() and strengths[squad]:
			lines.append("      Its leader: " + WarText.squad_leader(_war.squad_leader(squad)))
		var specialists := "" if _is_a_soldier() else _specialists(squad)
		if specialists:
			lines.append("      " + specialists)
	if not _is_in_a_squad():
		lines.append("   With you: %s" % _who_is_with_you())
		var others := _specialists(NO_SQUAD)
		if others:
			lines.append("      " + others)
	var you := _war.player_state()
	lines.append("You: %s, %s" % [you.seasoning, you.mood])
	var skills := _war.player_skills()
	lines.append("Your Skills: aim %d, hiding %d, stamina %d of 100" % [skills.aim, skills.hiding, skills.stamina])
	if skills.breath < SHOWS_BREATH_BELOW:
		lines.append("Your breath: %d of 100" % skills.breath)
	var relations := _war.relations()
	if _is_a_soldier():
		var duty := _war.duty()
		lines.append("Your Squad Leader: " + WarText.squad_order(duty, _war.player_place()))
		if "fires_at" in duty:
			lines.append("He says the enemy is %d m away" % duty.fires_at)
		if "job" in duty:
			lines.append("Your job: " + WarText.job(duty, _war.player_place()))
		lines.append("Standing with your Squad Leader: %d of 100" % duty.standing)
	else:
		var superior := "Platoon Leader" if _leads_a_squad() else WarText.general
		lines.append("Trust of your %s: %d of 100" % ["squad" if _leads_a_squad() else "squads", relations.trust])
		lines.append("Standing with the %s: %d of 100" % [superior, relations.standing])
	lines.append("Your charges against tanks: %d" % _war.player_charges())
	if not in_first_person:
		lines.append("You carry %s, %d of %d rounds and %d more" % [WarText.ARMS[_war.arm()], _war.rounds(), _war.magazine(), _war.spare_rounds()])
		if _war.wounds().leg or _war.wounds().arm:
			lines.append("You bleed. Z bandages you.")
	_squads.text = "\n".join(lines)
	_squads.visible = _shows_squads
	_squads_button.text = "Hide (I)" if _shows_squads else ("Your squad (I)" if _is_in_a_squad() else "Your platoon (I)")
	_link.visible = _shows_squads and not _is_in_a_squad()
	# In first person there is no mouse to press it with, and it would only be in the way.
	_panel(_keys).visible = _keys_text.visible or not in_first_person
	_link.text = _links()
	_show_map(in_first_person)
	if not _is_a_soldier():
		_show_report()
	if _war.player_has_fallen() or _war.ending():
		close_report()
		_map_panel().hide()
		_panel(_order).hide()


## The button that opens and closes a panel, in its corner.
func _opener(action: Callable) -> Button:
	var made := Ui.button("", action)
	made.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	return made


func _build_map() -> void:
	var stack := Ui.panel(self, Control.PRESET_CENTER)
	_map_title = Ui.label("", &"TitleLabel")
	stack.add_child(_map_title)
	_map_help = Ui.label("", &"QuietLabel")
	stack.add_child(_map_help)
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


## Only the player's own: the rest of the company for a Platoon Leader and the rest of the platoon for a Squad
## Leader, with the enemies that they reported.
func _show_map(in_first_person: bool) -> void:
	_panel(_small_map.get_parent()).visible = not in_first_person and not _map_panel().visible
	if _is_in_a_squad():
		if _map.is_visible_in_tree():
			_show_the_platoon()
		return
	var place := Vector2(_war.leader_place())
	_here.text = _whereabouts()
	var own := _war.own_platoon()
	var company := SituationMap.company(own.x, _war.units()[own.x])
	var is_left: int = company.labels.find("%d/%d" % [WarText.number_of(own.x), own.y + 1])
	if is_left >= 0:
		company.labels.remove_at(is_left)
		company.platoons.remove_at(is_left)
	var places: Array[Vector2] = [place]
	for platoon: Vector2i in company.platoons:
		places.append(platoon)
	if _have_moved(places):
		_small_map_shows = places
		_small_map.show_all_of(places, SMALL_MAP_REACHES)
	var enemies := _war.enemies_known_here()
	for map: SituationMap in [_map, _small_map]:
		if map.is_visible_in_tree():
			map.show_platoon(place, _war.ordered_to(), _war.marches_to())
			map.show_sector([company], enemies, [], {"missions": []}, _war.unix_time())
			map.show_tank_guns(_war.tank_guns_here())


func _have_moved(places: Array[Vector2]) -> bool:
	if places.size() != _small_map_shows.size():
		return true
	for index in places.size():
		if places[index].distance_to(_small_map_shows[index]) > SMALL_MAP_MOVES:
			return true
	return false


func _places_of_the_platoon() -> Array[Vector2]:
	var places: Array[Vector2] = [_war.player_place(), _war.leader_place()]
	for squad in _war.squad_places():
		places.append(Vector2(squad.at))
	return places


func _show_the_platoon() -> void:
	var now := _war.unix_time()
	var order := _war.duty() if _is_a_soldier() else _war.order()
	var at := Vector2(_war.player_place())
	_map.show_platoon(at, order.get("to", _war.player_place()), _war.marches_to())
	var leader := _one_mark("Platoon Leader", "", _war.leader_place())
	leader.type = "leader"
	var marks: Array[Dictionary] = [leader]
	for squad in _war.squad_places():
		if squad.number != _war.own_squad():
			marks.append(_one_mark("Squad %d" % (squad.number + 1), str(squad.number + 1), squad.at))
	if "job_at" in order:
		marks.append(_one_mark("Your job", "!", order.job_at))
	_map.show_sector(marks, _war.enemies_known_here(), [], {"missions": []}, now)
	_map.show_tank_guns(_war.tank_guns_here())


func _one_mark(its_name: String, label: String, at: Vector2i) -> Dictionary:
	return {
		"name": its_name, "label": label, "size": SituationMap.OWN_SIGN, "labels": [label] as Array[String],
		"platoons": [at] as Array[Vector2i], "written_at": _war.unix_time(),
	}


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
		_answers[answer] = Ui.paragraph("", 640.0)
		_order.add_child(_answers[answer])
	_facts = Ui.paragraph("", 640.0, &"QuietLabel")
	_order.add_child(_facts)
	var answers := HBoxContainer.new()
	for answer in ANSWERS:
		answers.add_child(Ui.button(ANSWERS[answer], _answer.bind(answer)))
	_order.add_child(answers)


func _build_report() -> void:
	_report = Ui.panel(self, Control.PRESET_CENTER)
	_report_title = Ui.label("", &"TitleLabel")
	_report.add_child(_report_title)
	_report_note = Ui.paragraph("", 640.0)
	_report.add_child(_report_note)
	var losses := HBoxContainer.new()
	losses.add_child(Ui.button("Fewer", _change_losses.bind(-1)))
	losses.add_child(Ui.button("More", _change_losses.bind(1)))
	_losses = Ui.label("")
	losses.add_child(_losses)
	_report.add_child(losses)
	_two_runners = Ui.button("Send two Runners", _show_report)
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
		lines.append(WarText.TELEPHONE.none)
	else:
		lines.append(WarText.TELEPHONE.works if _war.wire_cuts().is_empty() else WarText.TELEPHONE.is_cut)
	lines.append("Radio: %s" % ("working" if _war.radio_works() else "lost"))
	var supplies := _war.own_supplies()
	if supplies:
		lines.append(WarText.supplies(supplies))
	var gun := _war.tank_gun_shells()
	if gun:
		lines.append("Anti-tank gun: %d AP and %d HE shells" % [gun.armor_piercing, gun.high_explosive])
	if _war.runners_out() > 0:
		lines.append("Runners out: %d" % _war.runners_out())
	return "\n".join(lines)


func _show_report() -> void:
	_change_losses(0)
	_losses.text = "Losses to write: %d.  The truth: %d." % [_true_losses() + _untruth, _true_losses()]
	if _leads_a_squad():
		var can_send := _war.can_report()
		_report_note.text = "You shout it if the Platoon Leader can hear you. Otherwise a Runner takes it." if can_send else "The Platoon Leader can't hear you, and you have nobody left to run there."
		_two_runners.hide()
		for claim in _report_buttons:
			_report_buttons[claim].visible = claim in SQUAD_CLAIMS
			_report_buttons[claim].disabled = not can_send
		return
	var on_foot := _war.carrier() == "runner"
	var way := "It goes by %s. The Staff needs 5 to 15 minutes to pass it on." % WarText.CARRIERS[_war.carrier()]
	if on_foot:
		var minutes := _war.runner_minutes()
		way = "No link works, so a man from your platoon runs with it. He needs %d minutes, and is presumed dead if he isn't back in %d." % [minutes, 2 * minutes]
	_report_note.text = way + " " + _help() + " If your Reports contradict each other, Headquarters will notice."
	_two_runners.visible = on_foot
	for claim in _report_buttons:
		_report_buttons[claim].show()
		_report_buttons[claim].disabled = on_foot and _war.possible_runners() == 0
	_report_buttons["need_engineers"].visible = not _war.wire_cuts().is_empty()
	for claim: String in WarText.RADIO_HELP:
		_report_buttons[claim].visible = claim == _war.radio_needs()


func _help() -> String:
	var losses := _war.losses_worth_a_reserve()
	if losses == 0:
		return "The %s sends you no more help." % WarText.general
	return "The reserve comes if you ask for help and write %d losses or more." % losses


## Keeps the written losses between nobody and everyone.
func _change_losses(by: int) -> void:
	var men := _war.squad_strengths()[_war.own_squad()] if _leads_a_squad() else _war.finns() - _war.losses()
	_untruth = clampi(_untruth + by, -_true_losses(), men)


func _true_losses() -> int:
	return _war.squad_losses() if _leads_a_squad() else _war.losses()


func _answer(answer: String) -> void:
	_war.answer(answer)
	_panel(_order).hide()
	answered.emit()


func _send_report(claim: String) -> void:
	_war.report(claim, _true_losses() + _untruth, 2 if _two_runners.button_pressed else 1)
	close_report()


func _map_panel() -> PanelContainer:
	return _panel(_map.get_parent())


func _panel(stack: VBoxContainer) -> PanelContainer:
	return stack.get_parent()
