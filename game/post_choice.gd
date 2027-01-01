class_name PostChoice
extends CanvasLayer
## Where a new war begins: in which division, in its main line or before it, and in which Post.

signal chosen(post: String, reloads: bool, division: int, in_the_main_line: bool)
signal walks

const TEXT_WIDTH := 1200.0
const GAP := 24
const POSTS: Array[Array] = [
	["soldier", "Soldier", "Fight in first person as one man of a squad. Your Squad Leader gives you Orders and jobs. Run from the enemy alone, and your own side shouts, then shoots."],
	["squad_leader", "Squad Leader", "Fight in first person with a Finnish M/27 rifle, and lead one squad. The Platoon Leader shouts your Orders, or sends a Runner."],
	["platoon_leader", "Platoon Leader", "Lead 38 men anywhere on the Isthmus. Obey the Order you were given, improvise, or refuse. You can switch between the Posts at any time."],
	["corps_general", "Corps General", "Command the divisions of a corps from the map, and see only what their generals write. They can be wrong, refuse or lie. The General of the Army commands you."],
	["general", "Division General", "Command three regiments and their guns from the map. You see only Reports, which can be late, wrong or lost. You can take over any other division at any time."],
]

var _divisions := WarSession.divisions()
var _division := 0
var _in_the_main_line := false
var _choices: Array[Button] = []
var _generals: Label
var _covers: Button
var _holds: Button
## What only a division under a corps has.
var _corps: Button
var _places := HBoxContainer.new()
var _reloads := CheckBox.new()


func _ready() -> void:
	Ui.background(self)
	var stack := Ui.panel(self, Control.PRESET_CENTER)
	stack.add_child(Ui.label("The Karelian Isthmus, 30 November 1939", &"TitleLabel"))
	stack.add_child(Ui.paragraph("The Soviets cross the border this morning. Between it and the main line, covering groups delay them. Choose your division, and then your Post.", TEXT_WIDTH))
	var row := HBoxContainer.new()
	for number in _divisions.size():
		var button := Ui.button(_divisions[number].name, choose_division.bind(number))
		button.toggle_mode = true
		_choices.append(button)
		row.add_child(button)
	stack.add_child(row)
	_generals = Ui.paragraph("", TEXT_WIDTH, &"QuietLabel")
	stack.add_child(_generals)
	_covers = Ui.button("", _stand_in_the_main_line.bind(false))
	_holds = Ui.button("In the main line", _stand_in_the_main_line.bind(true))
	for button: Button in [_covers, _holds]:
		button.toggle_mode = true
		_places.add_child(button)
	stack.add_child(_places)
	var posts := GridContainer.new()
	posts.columns = 2
	posts.add_theme_constant_override("h_separation", GAP)
	for post in POSTS:
		var one := VBoxContainer.new()
		var button := Ui.button(post[1], _choose.bind(post[0]))
		if post[0] == "corps_general":
			_corps = button
		one.add_child(button)
		one.add_child(Ui.paragraph(post[2], (TEXT_WIDTH - GAP) / 2.0, &"QuietLabel"))
		posts.add_child(one)
	stack.add_child(posts)
	stack.add_child(Ui.button("Walk the Isthmus", walks.emit))
	stack.add_child(Ui.paragraph("Ski over the whole Karelian Isthmus of 1939, from the Gulf of Finland to Lake Ladoga, without a war.", TEXT_WIDTH, &"QuietLabel"))
	_reloads.text = "Allow free reloading"
	_reloads.focus_mode = Control.FOCUS_NONE
	stack.add_child(_reloads)
	stack.add_child(Ui.paragraph("Without it, death is permanent: when you fall or lose your Post, you go on as the nearest leader at your level, from zero, and you can't go back to an earlier save.", TEXT_WIDTH, &"QuietLabel"))
	choose_division(0)


func choose_division(number: int) -> void:
	_division = number
	var division := _divisions[number]
	for choice in _choices.size():
		_choices[choice].set_pressed_no_signal(choice == number)
	var against: Array = division.soviets.map(WarText.commander)
	_generals.text = "Led by %s." % WarText.commander(division.general)
	_generals.text += "\nAgainst it: %s." % "; ".join(against) if against else "\nIt is behind the others, in reserve."
	_corps.disabled = division.above.size() < 2
	_corps.tooltip_text = "This division is straight under the General of the Army." if _corps.disabled else "You lead the %s." % division.above[0].leads
	_covers.text = "Before it, in %s" % division.covering_group
	_covers.visible = division.covering_group != ""
	_stand_in_the_main_line(division.covering_group == "")


## Generals command their division from behind it either way.
func _stand_in_the_main_line(stands: bool) -> void:
	_in_the_main_line = stands
	_covers.set_pressed_no_signal(not stands)
	_holds.set_pressed_no_signal(stands)


func _choose(post: String) -> void:
	chosen.emit(post, _reloads.button_pressed, _division, _in_the_main_line)
