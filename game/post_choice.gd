class_name PostChoice
extends CanvasLayer
## Where a new war begins: in which division, in its main line or before it, and in which Post.

signal chosen(post: String, reloads: bool, division: int, in_the_main_line: bool)
signal walks

const DIVISION_WIDTH := 480.0
const POST_WIDTH := 200.0
const TEXT_WIDTH := 560.0
const GAP := 48
## From the top down, as the chain of command goes: the Post, its name, its military sign and what it is like.
const POSTS: Array[Array] = [
	["supreme_commander", "Supreme Commander", "XXXXX", "Command the whole border from the map. You mark objectives for the corps, and decide where new men, Supply and aircraft go."],
	["army_general", "Army General", "XXXX", "Command the whole Isthmus from the map. You share the divisions among the corps, and know only what the Corps Generals write."],
	["corps_general", "Corps General", "XXX", "Command every division of a corps from the map. You know only what their generals write, and they can be wrong, refuse or lie."],
	["general", "Division General", "XX", "Command a division or a single battalion and its guns from the map. Reports can be late, wrong or lost."],
	["platoon_leader", "Platoon Leader", "•••", "Lead 38 men anywhere on the border. Obey your Order, improvise, or refuse."],
	["squad_leader", "Squad Leader", "•", "Fight in first person with an M/27 rifle, and lead one squad."],
	["soldier", "Soldier", "", "Fight in first person as one man of a squad. Run from the enemy alone, and your own side shouts, then shoots."],
]

var _divisions := WarSession.divisions()
var _division := 0
var _in_the_main_line := false
var _choices: Array[Button] = []
var _generals: Label
var _covers: Button
var _holds: Button
var _reloads := CheckBox.new()


func _ready() -> void:
	Ui.background(self)
	var middle := CenterContainer.new()
	add_child(middle)
	middle.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	middle.offset_top = Ui.BAR
	var stack := VBoxContainer.new()
	stack.add_theme_constant_override("separation", 32)
	middle.add_child(stack)
	var heading := VBoxContainer.new()
	heading.add_child(Ui.label("The Winter War, 30 November 1939", &"BigLabel"))
	heading.add_child(Ui.label("The Soviets cross the whole border this morning, from the Gulf of Finland to the Arctic Ocean. They win if they take Helsinki.", &"QuietLabel"))
	stack.add_child(heading)
	var columns := HBoxContainer.new()
	columns.add_theme_constant_override("separation", GAP)
	stack.add_child(columns)
	columns.add_child(_build_the_divisions())
	columns.add_child(_build_the_posts())
	choose_division(0)


func _build_the_divisions() -> VBoxContainer:
	var made := VBoxContainer.new()
	made.custom_minimum_size.x = DIVISION_WIDTH
	made.add_child(Ui.label("Your division", &"TitleLabel"))
	Ui.by_front(made, _divisions, func(number: int) -> Button:
		var button := Ui.button(_divisions[number].name, choose_division.bind(number), &"ChoiceButton")
		button.toggle_mode = true
		_choices.append(button)
		return button)
	_generals = Ui.paragraph("", DIVISION_WIDTH, &"QuietLabel")
	# The longest text, so that nothing jumps when another division is chosen.
	_generals.custom_minimum_size.y = 110.0
	made.add_child(_generals)
	var place := Ui.section(made, "Where you stand")
	_covers = Ui.button("", _stand_in_the_main_line.bind(false), &"ChoiceButton")
	_holds = Ui.button("", _stand_in_the_main_line.bind(true), &"ChoiceButton")
	for button: Button in [_covers, _holds]:
		button.toggle_mode = true
		place.add_child(button)
	return made


func _build_the_posts() -> VBoxContainer:
	var made := VBoxContainer.new()
	made.add_child(Ui.label("Take a Post to begin", &"TitleLabel"))
	var posts := GridContainer.new()
	posts.columns = 2
	posts.add_theme_constant_override("h_separation", 16)
	posts.add_theme_constant_override("v_separation", 12)
	for post in POSTS:
		if post[0] == "corps_general":
			posts.add_child(_build_every_corps(post))
		else:
			var button := Ui.tagged(post[1], post[2], _lead_the_army if post[0] == "army_general" else _choose.bind(post[0]))
			button.custom_minimum_size.x = POST_WIDTH
			posts.add_child(button)
		posts.add_child(Ui.paragraph(post[3], TEXT_WIDTH, &"QuietLabel"))
	made.add_child(posts)
	made.add_child(Ui.label("You can change to any other Post at any time.", &"SmallLabel"))
	var rest := Ui.section(made, "Death is permanent: whoever falls goes on as the nearest leader at their level, from zero.")
	_reloads.text = "Allow free reloading instead"
	_reloads.focus_mode = Control.FOCUS_NONE
	rest.add_child(_reloads)
	var walk := Ui.section(made, "Or ski over Finland of 1939, without a war.")
	var button := Ui.button("Walk in Finland", walks.emit)
	button.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	walk.add_child(button)
	return made


## One button for every corps, whichever division is chosen.
func _build_every_corps(post: Array) -> VBoxContainer:
	var made := VBoxContainer.new()
	var first := {}
	for number in _divisions.size():
		var above: Array = _divisions[number].above
		if above.size() > 1 and not above[0].leads in first:
			first[above[0].leads] = number
	for corps: String in first:
		var button := Ui.tagged("%s General" % corps, post[2], _lead_the_corps_of.bind(first[corps]))
		button.custom_minimum_size.x = POST_WIDTH
		button.tooltip_text = "Take over from %s." % WarText.commander(_divisions[first[corps]].above[0])
		made.add_child(button)
	return made


func _lead_the_corps_of(division: int) -> void:
	choose_division(division)
	_choose("corps_general")


## The divisions in the north are under no army.
func _lead_the_army() -> void:
	if not _divisions[_division].is_in_an_army:
		choose_division(_divisions.find_custom(func(division: Dictionary) -> bool: return division.is_in_an_army))
	_choose("army_general")


func choose_division(number: int) -> void:
	_division = number
	var division := _divisions[number]
	for choice in _choices.size():
		_choices[choice].set_pressed_no_signal(choice == number)
	var against: Array = division.soviets.map(WarText.commander)
	_generals.text = "Led by %s." % WarText.commander(division.general)
	_generals.text += "\nAgainst it: %s." % "; ".join(against) if against else "\nIt is behind the others, in reserve."
	_holds.text = "In the %s line" % division.line
	_covers.text = "Before the %s line, in %s" % [division.line, division.covering_group]
	_covers.visible = division.covering_group != ""
	_stand_in_the_main_line(division.covering_group == "")


## Generals command their division from behind it either way.
func _stand_in_the_main_line(stands: bool) -> void:
	_in_the_main_line = stands
	_covers.set_pressed_no_signal(not stands)
	_holds.set_pressed_no_signal(stands)


func _choose(post: String) -> void:
	chosen.emit(post, _reloads.button_pressed, _division, _in_the_main_line)
