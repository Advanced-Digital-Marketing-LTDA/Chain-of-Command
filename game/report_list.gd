class_name ReportList
extends VBoxContainer
## The Reports that have arrived, the newest first. It shows some of them, and more with each press of its button.

## How many it shows at first, and how many more with each press. A division gets hundreds of Reports a day, and
## it takes long to write them all out again with each new one.
const STEP := 20

## The newest first.
var _arrived: Array[Dictionary] = []
var _listed := STEP
var _width := 0.0
## Keeps one Report apart from the next.
var _above := StyleBoxEmpty.new()


func _init(width: float) -> void:
	_width = width
	_above.content_margin_top = 8.0
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 4)


## Shows only the newest again, for another War.
func start_over() -> void:
	_listed = STEP


func show_reports(supply: Dictionary, arrived: Array[Dictionary]) -> void:
	_arrived = arrived.duplicate()
	_arrived.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.arrives_at > b.arrives_at)
	for old in get_children():
		_take_off(old)
	if supply:
		add_child(Ui.paragraph("Supply Report of the Staff at %s" % WarText.clock(supply.written_at), _width, &"SmallLabel"))
		add_child(Ui.paragraph(WarText.supply_report(supply), _width))
	if _arrived.is_empty():
		add_child(Ui.label("None yet.", &"QuietLabel"))
	_add(0)


## Adds the Reports from this one on, and the button for what is still left.
func _add(first: int) -> void:
	for report in _arrived.slice(first, _listed):
		var facts := [WarText.units[report.unit], WarText.clock(report.written_at), WarText.CARRIERS[report.carrier], WarText.clock(report.arrives_at)]
		var heading := Ui.paragraph("%s at %s, by %s, here at %s" % facts, _width, &"SmallLabel")
		heading.add_theme_stylebox_override("normal", _above)
		add_child(heading)
		add_child(Ui.paragraph(WarText.unit_news(report.read_claim, report.read_losses, report.read_enemies), _width))
		if report.contradicts:
			add_child(Ui.label("An earlier Report gave higher losses.", &"QuietLabel"))
	var older := _arrived.size() - _listed
	if older > 0:
		add_child(Ui.button("Show older Reports (%d)" % older, _show_more))


func _show_more() -> void:
	_take_off(get_child(-1))
	var first := _listed
	_listed += STEP
	_add(first)


func _take_off(old: Node) -> void:
	remove_child(old)
	old.queue_free()
