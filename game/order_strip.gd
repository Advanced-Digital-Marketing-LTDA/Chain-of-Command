class_name OrderStrip
extends RefCounted
## What stands at the top of the screen of a Corps General or a General of the Army: who they are, what they
## were ordered, and what whoever is above them thinks of them.

var _leader := Ui.label("", &"SmallLabel")
var _order_from := Ui.label("", &"SmallLabel")
var _order := Ui.paragraph("", 0.0)
var _standing := Ui.label("")


## Above the name of who it is stands what they lead.
func _init(top: HBoxContainer, what_they_lead: Control) -> void:
	top.add_child(_stacked([what_they_lead, _leader]))
	var order := _stacked([_order_from, _order])
	order.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(order)
	_standing.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	top.add_child(_standing)


static func _stacked(parts: Array[Control]) -> VBoxContainer:
	var made := VBoxContainer.new()
	made.add_theme_constant_override("separation", 2)
	for part in parts:
		made.add_child(part)
	return made


## What `WarSession.corps()` or `WarSession.army()` says, and who is above them.
func show_who_commands(known: Dictionary, above: Dictionary, loses: String) -> void:
	_leader.text = known.general.name
	_standing.text = "Standing %d" % known.standing
	_standing.tooltip_text = "With %s. Below 25 you lose the %s." % [above.name, loses]
	_order_from.visible = not known.order.is_empty()
	_order_from.text = "Order from %s" % above.name
	_order.text = WarText.with_its_reason(known.order) if known.order else "%s writes the first Order this evening." % above.name
	if known.judged:
		_order.text += "\nThe last one. " + WarText.judged(known.judged)
