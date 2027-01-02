class_name AutomationScreen
extends CanvasLayer
## Who acts by themselves, and who only does what the player tells them. A choice for someone counts for
## everyone below them too, and never for anyone above.

const LEVELS: Dictionary[String, String] = {
	"supreme": "Supreme Commander",
	"army": "Army Generals",
	"corps": "Corps Generals",
	"division": "Division Generals",
	"company": "Companies",
	"platoon": "Platoon Leaders",
	"squad": "Squad Leaders",
}
const STATES: Dictionary[String, String] = {
	"automatic": "Automatic",
	"manual": "Manual",
	"mixed": "Mixed",
	"you": "You",
}
const HOW_IT_WORKS := "Automatic: they act by themselves. Manual: they only do what you tell them. A choice also counts for everyone below them, and never for anyone above. Mixed: some of them are automatic and some are manual."
const STATE_WIDTH := 170
const LEVELS_WIDTH := 480.0

var _war: WarSession
var _was_paused := false
## For each level, its three buttons by what they stand for.
var _levels: Dictionary[String, Dictionary] = {}
var _rows: Dictionary[String, Control] = {}
var _tree := Tree.new()
## In the order of `WarSession.leaders()`.
var _items: Array[TreeItem] = []
var _leaders: Array[Dictionary] = []
var _chosen := Ui.paragraph("", LEVELS_WIDTH)


func _ready() -> void:
	layer = 10
	hide()
	Ui.background(self)
	var margin := MarginContainer.new()
	for side: String in ["left", "top", "right", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 16)
	add_child(margin)
	margin.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var stack := VBoxContainer.new()
	margin.add_child(stack)
	var heading := HBoxContainer.new()
	stack.add_child(heading)
	var title := Ui.label("Automatic or manual", &"TitleLabel")
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	heading.add_child(title)
	heading.add_child(Ui.button("Close", close))
	var sides := HBoxContainer.new()
	sides.size_flags_vertical = Control.SIZE_EXPAND_FILL
	sides.add_theme_constant_override("separation", 32)
	stack.add_child(sides)
	var left := VBoxContainer.new()
	sides.add_child(left)
	var table := GridContainer.new()
	table.columns = 2
	table.add_theme_constant_override("h_separation", 24)
	left.add_child(table)
	left.add_child(Ui.paragraph(HOW_IT_WORKS, LEVELS_WIDTH, &"QuietLabel"))
	left.add_child(_chosen)
	for level in LEVELS:
		_add_level(table, level)
	_tree.columns = 2
	_tree.hide_root = true
	_tree.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_tree.set_column_expand(1, false)
	_tree.set_column_custom_minimum_width(1, STATE_WIDTH)
	_tree.item_edited.connect(_on_checked)
	_tree.item_selected.connect(_describe_the_chosen)
	_tree.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sides.add_child(_tree)


func open(war: WarSession) -> void:
	_war = war
	_was_paused = war.is_paused()
	war.set_paused(true)
	_list_everyone()
	_show_states()
	show()


func close() -> void:
	hide()
	_war.set_paused(_was_paused)


func _add_level(table: GridContainer, level: String) -> void:
	var its_name := Ui.label(LEVELS[level])
	table.add_child(its_name)
	var row := HBoxContainer.new()
	table.add_child(row)
	var buttons := {
		"automatic": Ui.button("All automatic", _automate_all.bind(level, true)),
		"mixed": Ui.button("Mixed", _show_states),
		"manual": Ui.button("All manual", _automate_all.bind(level, false)),
	}
	for state: String in buttons:
		var button: Button = buttons[state]
		button.toggle_mode = true
		row.add_child(button)
	(buttons.mixed as Button).tooltip_text = "Some of them or of those below them are automatic, and some are manual."
	_levels[level] = buttons
	_rows[level] = its_name


func _list_everyone() -> void:
	_leaders = _war.leaders()
	_items.clear()
	_tree.clear()
	var root := _tree.create_item()
	for number in _leaders.size():
		var leader := _leaders[number]
		var item := _tree.create_item(root if leader.above < 0 else _items[leader.above])
		item.set_text(0, "%s, %s" % [leader.leads, leader.name] if leader.name else leader.leads)
		item.set_cell_mode(1, TreeItem.CELL_MODE_CHECK)
		item.set_editable(1, true)
		item.set_metadata(0, number)
		item.collapsed = leader.level not in ["supreme", "army", "corps"]
		_items.append(item)


func _show_states() -> void:
	var states := _war.who_is_automatic()
	for number in _items.size():
		var state := states[number]
		_items[number].set_text(1, STATES[state])
		_items[number].set_checked(1, state == "automatic")
		_items[number].set_indeterminate(1, state == "mixed")
	var levels := _war.levels()
	for level in LEVELS:
		var is_there := level in levels
		_rows[level].visible = is_there
		var buttons := _levels[level]
		(buttons.mixed as Button).get_parent_control().visible = is_there
		(buttons.mixed as Button).visible = is_there and levels[level] == "mixed"
		for state: String in buttons:
			(buttons[state] as Button).set_pressed_no_signal(is_there and levels[level] == state)
	_describe_the_chosen()


func _automate_all(level: String, is_automatic: bool) -> void:
	_war.automate_all(level, is_automatic)
	_show_states()


## Whoever is mixed becomes automatic first, with everyone below them.
func _on_checked() -> void:
	var item := _tree.get_edited()
	_war.automate(item.get_metadata(0), item.is_checked(1))
	_show_states()


func _describe_the_chosen() -> void:
	var item := _tree.get_selected()
	_chosen.text = ""
	if item == null:
		return
	var acts := _war.how_a_leader_acts(item.get_metadata(0))
	var own := "led by you" if acts.is_the_player else ("automatic" if acts.is_automatic else "manual")
	var below := "" if item.get_text(1) != STATES.mixed else ". Below that, some are automatic and some are manual"
	_chosen.text = "%s: %s%s." % [item.get_text(0), own, below]
