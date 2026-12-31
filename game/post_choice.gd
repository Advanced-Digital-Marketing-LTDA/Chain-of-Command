class_name PostChoice
extends CanvasLayer

signal chosen(post: String, reloads: bool, copies: int)
signal walks

## How many copies of Summa there are when the whole front is tried out: as many as the front of December
## 1939 will have Sectors.
const COPIES := 61
const TEXT_WIDTH := 1200.0

var _reloads := CheckBox.new()
var _many := CheckBox.new()


func _ready() -> void:
	Ui.background(self)
	var stack := Ui.panel(self, Control.PRESET_CENTER)
	stack.add_child(Ui.label("Summa, 17 December 1939", &"TitleLabel"))
	stack.add_child(Ui.paragraph("The Soviet attack on the Finnish line begins today and lasts six days. Choose your Post.", TEXT_WIDTH))
	stack.add_child(Ui.button("Soldier", _choose.bind("soldier")))
	stack.add_child(Ui.paragraph("Fight in first person as one man of a squad. Your Squad Leader gives you Orders and jobs. Run from the enemy alone, and your own side shouts, then shoots.", TEXT_WIDTH, &"QuietLabel"))
	stack.add_child(Ui.button("Squad Leader", _choose.bind("squad_leader")))
	stack.add_child(Ui.paragraph("Fight in first person with a Finnish M/27 rifle, and lead one squad of that platoon. The Platoon Leader shouts your Orders, or sends a Runner.", TEXT_WIDTH, &"QuietLabel"))
	stack.add_child(Ui.button("Platoon Leader", _choose.bind("platoon_leader")))
	stack.add_child(Ui.paragraph("Lead 38 men, from the tree line to anywhere on the map. Obey the Order you were given, improvise, or refuse. You can switch between the four Posts at any time.", TEXT_WIDTH, &"QuietLabel"))
	stack.add_child(Ui.button("Branch General", _choose.bind("general")))
	stack.add_child(Ui.paragraph("Command the sector around that platoon from the map: six companies, their reserves and the guns. You see only Reports, which can be late, wrong or lost.", TEXT_WIDTH, &"QuietLabel"))
	stack.add_child(Ui.button("Walk the Isthmus", walks.emit))
	stack.add_child(Ui.paragraph("Ski over the whole Karelian Isthmus of 1939, from the Gulf of Finland to Lake Ladoga, without a war.", TEXT_WIDTH, &"QuietLabel"))
	_reloads.text = "Allow free reloading"
	_reloads.focus_mode = Control.FOCUS_NONE
	stack.add_child(_reloads)
	stack.add_child(Ui.paragraph("Without it, death is permanent: when you fall or lose your Post, you go on as the nearest leader at your level, from zero, and you can't go back to an earlier save.", TEXT_WIDTH, &"QuietLabel"))
	_many.text = "Fight 61 copies of Summa at once"
	_many.focus_mode = Control.FOCUS_NONE
	stack.add_child(_many)
	stack.add_child(Ui.paragraph("A test of the whole front. The copies lie side by side, and you play in the middle one. The bottom of the screen shows how the others stand and how long your computer takes.", TEXT_WIDTH, &"QuietLabel"))


func _choose(post: String) -> void:
	chosen.emit(post, _reloads.button_pressed, COPIES if _many.button_pressed else 1)
