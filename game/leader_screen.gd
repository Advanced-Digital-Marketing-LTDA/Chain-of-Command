class_name LeaderScreen
extends CanvasLayer
## What the Platoon Leader or a Squad Leader reads and decides: the Order, their squads and their Reports.

signal answered
signal marched(to: Vector2i)
## A button that does the same as this key.
signal pressed(key: Key)

const ANSWERS: Dictionary[String, String] = {
	"obey": "Obey",
	"improvise": "Improvise",
	"refuse": "Refuse",
}
const MEANINGS: Dictionary[String, String] = {
	"obey": "You promise to do it.",
	"improvise": "You will serve the reason for it in your own way.",
	"refuse": "You say so openly. Headquarters will send no help.",
}
## How far the small map reaches from the platoon to each side, in metres, and how far the platoon goes
## before it moves on.
const SMALL_MAP_REACHES := Vector2(700.0, 700.0)
const SMALL_MAP_MOVES := 60.0
const SMALL_MAP_SIZE := Vector2(264.0, 200.0)
const STRIP_WIDTH := 400.0
const MODAL_WIDTH := 560.0
const CARD := Vector2(132.0, 84.0)
## Messages have room between the bar and a panel that opens on top of everything.
const MAP_MARGIN := 16.0
## What the chosen squads can be told with a button. Going and attacking need a place, so they have none.
const COMMANDS: Dictionary[Key, String] = {
	KEY_F: "Follow me", KEY_C: "Keep down", KEY_COMMA: "Hold fire",
	KEY_G: "Hunt a tank", KEY_K: "Praise", KEY_L: "Blame",
}
const OWN_ACTIONS: Dictionary[Key, String] = {
	KEY_N: "Report", KEY_O: "Order", KEY_M: "Map", KEY_P: "First person",
}
const FACTS := "Your answer goes back as a Confirmation. What counts in the end is what you do."
## The same for the leader of a squad.
const SQUAD_MEANINGS: Dictionary[String, String] = {
	"obey": "You promise to do it, and your squad sets out.",
	"improvise": "You will serve the reason for it in your own way.",
	"refuse": "You say so openly.",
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
const KEYS_FROM_ABOVE := "WASD  jog, Shift  sprint, Ctrl  walk\nX  crouch, Z  lie down, R  reload, 7  bandage yourself\nY  take the weapon that lies here, U  only its rounds\nLeft click  shoot, or throw a charge at a tank within 6 m\n1-5, 6  choose a squad, or all\nRight click, or Q  squad goes there, T  attacks there\nF  squad follows you, G  sends two men after a tank\nC  squad keeps down, or opens fire, E  holds its fire\nK  praise the squad leader, L  blame him\nArrow keys, or middle button  look around, V  back to you\nMouse wheel  zoom\nM  open the map, and click it to march there\nN  send a Report, O  read the Order\nP  first person, Tab  next Post"
## Whoever has more breath left than this doesn't think of it.
const SHOWS_BREATH_BELOW := 80
## Whoever is with the Platoon Leader is in no squad.
const NO_SQUAD := -1
const KEYS_IN_PERSON := "WASD  jog, Shift  sprint, Ctrl  walk\nQ, E  lean, Space  jump, or climb out faster\nLeft click  shoot, or throw a charge at a tank within 6 m\nRight button  look over the sights, and Shift holds your breath\nV  rest the weapon on a trench, a bunker or a tree\nMouse wheel  set the sights further, or closer\nR  reload, J  throw a grenade\nX  crouch, Z  lie down, 7  bandage yourself\nY  take the weapon that lies here, U  only its rounds\nB  binoculars\nPeriod  squad goes where you look\nT  squad attacks there\nF  squad follows you\nC  squad keeps down, or opens fire\nComma  squad holds its fire, or stops holding it\nG  squad sends two men after a tank\nM  map, and click it to march there\nN  send a Report\nO  compass, clock and Order, and again to answer it\nEnter  pause, which frees the mouse\nTab  switch to the next Post"
const KEYS_OF_A_SOLDIER := "WASD  jog, Shift  sprint, Ctrl  walk\nQ, E  lean, Space  jump, or climb out faster\nLeft click  shoot, or throw a charge at a tank within 6 m\nRight button  look over the sights, and Shift holds your breath\nV  rest the weapon on a trench, a bunker or a tree\nMouse wheel  set the sights further, or closer\nR  reload, J  throw a grenade\nX  crouch, Z  lie down, 7  bandage yourself\nY  take the weapon that lies here, U  only its rounds\nM  map, and click it to march there\nO  compass, clock and Order\nEnter  pause, which frees the mouse\nTab  switch to the next Post"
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
var _shows_squads := false
var _squads_button: Button
var _keys: VBoxContainer
var _keys_button: Button
var _keys_text: Label
var _shows_keys := false
## Who the player leads, what they were ordered, and what others think of them.
var _who: Label
var _ordered: Label
var _regard: Label
## Whoever bleeds reads it here, whatever else is closed.
var _wound: Label
var _bottom: VBoxContainer
var _cards: Array[SquadCard] = []
var _scrim: ColorRect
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
	_build_the_left()
	_build_the_right()
	_build_the_bottom()
	_scrim = Ui.scrim(self)
	_build_map()
	_build_order()
	_build_report()


## The same corner tells everyone who they are and what they were ordered.
func _build_the_left() -> void:
	var column := _column(Control.PRESET_TOP_LEFT)
	var strip := Ui.stack_in(column)
	strip.add_theme_constant_override("separation", 4)
	_who = Ui.label("", &"TitleLabel")
	strip.add_child(_who)
	_ordered = Ui.paragraph("", STRIP_WIDTH)
	strip.add_child(_ordered)
	_regard = Ui.label("", &"SmallLabel")
	strip.add_child(_regard)
	_wound = Ui.label("You bleed. 7 bandages you.", &"SmallLabel")
	_wound.add_theme_color_override("font_color", SituationMap.CHOSEN)
	strip.add_child(_wound)
	_squads_button = Ui.button("", show_or_hide_squads)
	_squads_button.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	strip.add_child(_squads_button)
	_panel(strip).size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	var squads := Ui.stack_in(column)
	_panel(squads).size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_squads = Ui.label("", &"SmallLabel")
	_link = Ui.label("", &"SmallLabel")
	squads.add_child(_squads)
	squads.add_child(_link)


func _build_the_right() -> void:
	var column := _column(Control.PRESET_TOP_RIGHT)
	column.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	var small := Ui.stack_in(column)
	_small_map = SituationMap.new()
	_small_map.is_small = true
	_small_map.custom_minimum_size = SMALL_MAP_SIZE
	small.add_child(_small_map)
	_here = Ui.paragraph("", SMALL_MAP_SIZE.x, &"SmallLabel")
	small.add_child(_here)
	_panel(small).size_flags_horizontal = Control.SIZE_SHRINK_END
	_keys = Ui.stack_in(column)
	_panel(_keys).size_flags_horizontal = Control.SIZE_SHRINK_END
	_keys_text = Ui.label("", &"SmallLabel")
	_keys.add_child(_keys_text)


## The squads, what they can be told, and what the Platoon Leader does alone.
func _build_the_bottom() -> void:
	_bottom = Ui.panel(self, Control.PRESET_CENTER_BOTTOM)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 24)
	_bottom.add_child(row)
	var cards := HBoxContainer.new()
	cards.add_theme_constant_override("separation", 4)
	for squad in 5:
		var card := SquadCard.new(squad, choose.bind(squad))
		card.custom_minimum_size = CARD
		_cards.append(card)
		cards.add_child(card)
	row.add_child(cards)
	row.add_child(_grid(COMMANDS, 3))
	row.add_child(_grid(OWN_ACTIONS, 2))
	var below := HBoxContainer.new()
	_bottom.add_child(below)
	var help := Ui.label("Right click sends them there. T attacks there. 6 chooses all.", &"SmallLabel")
	help.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	below.add_child(help)
	_keys_button = Ui.button("", show_or_hide_keys, &"FlatButton")
	below.add_child(_keys_button)


func _grid(keys: Dictionary[Key, String], columns: int) -> GridContainer:
	var made := GridContainer.new()
	made.columns = columns
	for key in keys:
		made.add_child(Ui.tagged(keys[key], OS.get_keycode_string(key), pressed.emit.bind(key)))
	Ui.share(made)
	return made


## Panels below one another in a corner, which let clicks through between them.
func _column(preset: Control.LayoutPreset) -> VBoxContainer:
	var made := VBoxContainer.new()
	made.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(made)
	made.set_anchors_and_offsets_preset(preset, Control.PRESET_MODE_MINSIZE, Ui.GAP)
	made.offset_top = Ui.BAR + Ui.GAP
	return made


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


## The general whose Orders the platoon gets.
func _who_commands() -> String:
	if not WarText.is_the_isthmus:
		return "the " + WarText.general
	return WarText.commander(_war.own_forces().general)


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
	_shows_keys = not _shows_keys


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


## In first person the Order is only there while the player `looks_it_up`.
func show_war(in_first_person: bool, looks_it_up: bool) -> void:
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
	lines.append("")
	var you := _war.player_state()
	lines.append("You: %s, %s" % [you.seasoning, you.mood])
	var skills := _war.player_skills()
	lines.append("Your Skills: aim %d, hiding %d, stamina %d of 100" % [skills.aim, skills.hiding, skills.stamina])
	if skills.breath < SHOWS_BREATH_BELOW:
		lines.append("Your breath: %d of 100" % skills.breath)
	var relations := _war.relations()
	if _is_a_soldier():
		var duty := _war.duty()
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
	_squads.text = "\n".join(lines)
	_panel(_squads.get_parent()).visible = _shows_squads
	_link.visible = not _is_in_a_squad()
	_squads_button.text = "Hide (I)" if _shows_squads else ("Your squad (I)" if _is_in_a_squad() else "Your platoon (I)")
	_panel(_keys).visible = _shows_keys
	_keys_button.text = "Hide the keys (H)" if _shows_keys else "All keys (H)"
	# In first person there is no mouse to press anything with.
	_squads_button.visible = not in_first_person
	_bottom.get_parent().visible = not in_first_person
	_show_the_strip(in_first_person)
	_panel(_who.get_parent()).visible = looks_it_up or not in_first_person
	if not in_first_person:
		for card in _cards:
			card.show_war(_war, card.number in chosen_squads)
	_link.text = _links()
	_show_map(in_first_person)
	if not _is_a_soldier():
		_show_report()
	if _war.player_has_fallen() or _war.ending():
		close_report()
		_map_panel().hide()
		_panel(_order).hide()
	_scrim.visible = has_a_panel_open()


func _show_the_strip(in_first_person: bool) -> void:
	_panel(_who.get_parent()).theme_type_variation = &"GlassPanel" if in_first_person else &""
	_who.text = _name_of_the_player()
	var wounds := _war.wounds()
	# In first person it stands next to the rifle.
	_wound.visible = not in_first_person and (wounds.leg or wounds.arm)
	if _is_a_soldier():
		var duty := _war.duty()
		_ordered.text = WarText.squad_order(duty, _war.player_place())
		_regard.text = "Standing %d" % duty.standing
		return
	_ordered.text = WarText.squad_order(_war.order(), _war.player_place()) if _leads_a_squad() else WarText.order(_war.order())
	var relations := _war.relations()
	_regard.text = "Standing %d    Trust %d" % [relations.standing, relations.trust]
	if in_first_person and not _leads_a_squad():
		_regard.text += "    Orders go to %s" % _who_is_chosen()


func _name_of_the_player() -> String:
	if _is_a_soldier():
		return "Soldier, Squad %d" % (_war.own_squad() + 1)
	if _leads_a_squad():
		return "Squad %d" % (_war.own_squad() + 1)
	var own := _war.own_platoon()
	return "%s, %s" % [WarText.PLATOONS[own.y], WarText.units[own.x]]


func _who_is_chosen() -> String:
	if chosen_squads.size() > 1:
		return "all squads"
	return SquadCard.name_of(chosen_squads[0])


func _build_map() -> void:
	var stack := Ui.panel(self, Control.PRESET_FULL_RECT)
	var panel := _panel(stack)
	panel.offset_top = Ui.BAR + MAP_MARGIN
	var top := HBoxContainer.new()
	_map_title = Ui.label("", &"TitleLabel")
	top.add_child(_map_title)
	_map_help = Ui.label("", &"QuietLabel")
	_map_help.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(_map_help)
	top.add_child(Ui.tagged("Close", "M", show_or_hide_map))
	stack.add_child(top)
	_map = SituationMap.new()
	_map.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_map.place_pressed.connect(_march)
	stack.add_child(_map)
	_map_panel().hide()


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
		company.located_at.remove_at(is_left)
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
			map.show_sector([company], enemies, [], {"missions": [], "positions": []}, _war.unix_time())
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
	_map.show_sector(marks, _war.enemies_known_here(), [], {"missions": [], "positions": []}, now)
	_map.show_tank_guns(_war.tank_guns_here())


func _one_mark(its_name: String, label: String, at: Vector2i) -> Dictionary:
	return {
		"name": its_name, "label": label, "size": SituationMap.OWN_SIGN, "labels": [label] as Array[String],
		"platoons": [at] as Array[Vector2i], "written_at": _war.unix_time(), "located_at": PackedInt64Array([_war.unix_time()]),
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
	_order.add_theme_constant_override("separation", 12)
	_order_written = Ui.paragraph("", MODAL_WIDTH, &"QuietLabel")
	_order.add_child(_order_written)
	_order_text = Ui.paragraph("", MODAL_WIDTH, &"TitleLabel")
	_order.add_child(_order_text)
	_general = Ui.paragraph("", MODAL_WIDTH, &"QuietLabel")
	_order.add_child(_general)
	var answers := GridContainer.new()
	answers.columns = 2
	answers.add_theme_constant_override("h_separation", 16)
	for answer in ANSWERS:
		var button := Ui.button(ANSWERS[answer], _answer.bind(answer))
		button.size_flags_horizontal = Control.SIZE_FILL
		answers.add_child(button)
		_answers[answer] = Ui.label("")
		answers.add_child(_answers[answer])
	_order.add_child(answers)
	_facts = Ui.paragraph("", MODAL_WIDTH, &"SmallLabel")
	_order.add_child(_facts)


func _build_report() -> void:
	_report = Ui.panel(self, Control.PRESET_CENTER)
	_report.add_theme_constant_override("separation", 12)
	_report_title = Ui.label("", &"TitleLabel")
	_report.add_child(_report_title)
	_report_note = Ui.paragraph("", MODAL_WIDTH, &"QuietLabel")
	_report.add_child(_report_note)
	var losses := HBoxContainer.new()
	losses.add_child(Ui.button("Fewer", _change_losses.bind(-1)))
	losses.add_child(Ui.button("More", _change_losses.bind(1)))
	_losses = Ui.label("")
	losses.add_child(_losses)
	_report.add_child(losses)
	_two_runners = Ui.button("Send two Runners", _show_report)
	_two_runners.toggle_mode = true
	_two_runners.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_report.add_child(_two_runners)
	var claims := VBoxContainer.new()
	claims.add_theme_constant_override("separation", 4)
	for claim in CLAIMS:
		var button := Ui.button(WarText.CLAIMS[claim], _send_report.bind(claim))
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		_report_buttons[claim] = button
		claims.add_child(button)
	_report.add_child(claims)
	_report.add_child(Ui.button("Not now", close_report, &"FlatButton"))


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
