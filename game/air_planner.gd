class_name AirPlanner
extends VBoxContainer
## How a Corps General wants one Air Mission flown: with how many aircraft, when, and what they do in bad weather.
## It says what Headquarters expects of it, and sends it or plans it for later.

signal decided(plan: Dictionary)
## The player has sent them, or nobody.
signal closed

const DAY := 86400
const HALF_AN_HOUR := 1800
## No Air Mission is planned further ahead, in days.
const FURTHEST := 30
const SIZE_OF_A_STEP := Vector2(36.0, 0.0)
## How wide the number of aircraft gets.
const NUMBER := 96.0

var plan := {}

var _war: WarSession
var _points := []
var _title := Ui.paragraph("", Desk.TEXT_WIDTH, &"TitleLabel")
var _aircraft: Dictionary
var _escort: Dictionary
var _aims := HBoxContainer.new()
var _supplies: Button
var _houses: Button
var _now: Button
var _later: Button
var _day := Ui.label("")
var _time := Ui.label("")
var _when := HBoxContainer.new()
var _good: Button
var _weather_title: Label
var _in_bad_weather: Dictionary[String, Button] = {}
var _outlook := Ui.paragraph("", Desk.TEXT_WIDTH, &"QuietLabel")
var _go: Button
## The minute that the outlook is of.
var _minute := 0


func _init() -> void:
	add_child(HSeparator.new())
	add_child(_title)
	_aircraft = _add_a_number("Aircraft", "aircraft")
	_escort = _add_a_number("Escort of fighters", "escort")
	_supplies = _choice("The supplies", func() -> void: _change("houses", false))
	_houses = _choice("The houses", func() -> void: _change("houses", true))
	_aims.add_child(_supplies)
	_aims.add_child(_houses)
	Ui.share(_aims)
	add_child(_aims)
	var times := HBoxContainer.new()
	_now = _choice("Now", go_now)
	_later = _choice("Later", func() -> void: go_at(plan.get("over_at", _next_half_hour())))
	_good = _choice("Next good weather", go_in_good_weather)
	_good.toggle_mode = false
	for button: Button in [_now, _later, _good]:
		times.add_child(button)
	Ui.share(times)
	add_child(times)
	_add_steps(_day, DAY)
	_add_steps(_time, HALF_AN_HOUR)
	Ui.share(_when)
	add_child(_when)
	_weather_title = Ui.label("If the weather is bad then", &"SmallLabel")
	add_child(_weather_title)
	for choice in WarText.IN_BAD_WEATHER:
		_in_bad_weather[choice] = _choice(WarText.IN_BAD_WEATHER[choice], _change.bind("in_bad_weather", choice))
		add_child(_in_bad_weather[choice])
	var answers := HBoxContainer.new()
	_go = Ui.button("", func() -> void:
		var what := plan
		close()
		decided.emit(what))
	answers.add_child(_go)
	answers.add_child(Ui.button("Cancel", close))
	Ui.share(answers)
	add_child(answers)
	# What it says can be long, and the buttons shouldn't move with it.
	add_child(_outlook)
	add_child(HSeparator.new())
	hide()


func _choice(text: String, action: Callable) -> Button:
	var button := Ui.button(text, action, &"ChoiceButton")
	button.toggle_mode = true
	return button


## A slider with the number beside it, and a button that takes all.
func _add_a_number(title: String, key: String) -> Dictionary:
	var row := HBoxContainer.new()
	var slider := HSlider.new()
	slider.focus_mode = Control.FOCUS_NONE
	slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	slider.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	slider.value_changed.connect(func(value: float) -> void: _change(key, int(value)))
	var number := Ui.label("")
	number.custom_minimum_size.x = NUMBER
	row.add_child(number)
	row.add_child(slider)
	row.add_child(Ui.button("All", func() -> void: slider.value = slider.max_value))
	var all := VBoxContainer.new()
	all.add_child(Ui.label(title, &"SmallLabel"))
	all.add_child(row)
	add_child(all)
	return {"all": all, "slider": slider, "number": number}


func _add_steps(shown: Label, seconds: int) -> void:
	var row := HBoxContainer.new()
	shown.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	shown.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var earlier := Ui.button("−", func() -> void: go_at(plan.over_at - seconds))
	var later := Ui.button("+", func() -> void: go_at(plan.over_at + seconds))
	for button: Button in [earlier, later]:
		button.custom_minimum_size = SIZE_OF_A_STEP
	row.add_child(earlier)
	row.add_child(shown)
	row.add_child(later)
	_when.add_child(row)


## Opens with this plan. `is_for` is the division that has asked for it, if one has.
func open(war: WarSession, its: Dictionary, points: Array, is_for := "") -> void:
	_war = war
	_points = points
	plan = its.duplicate()
	_title.text = "%s, %s" % [WarText.AIR_MISSIONS[plan.mission], WarText.near(plan.at, points)]
	if is_for:
		_title.text += ", for the %s" % is_for
	_weather_title.visible = plan.mission != "interception"
	for choice in _in_bad_weather:
		_in_bad_weather[choice].visible = plan.mission != "interception"
	show()
	_refresh()


func close() -> void:
	hide()
	closed.emit()


## Time goes on, and with it the forecast and who is free.
func show_war() -> void:
	if visible and WarText.minute(_war.unix_time()) != _minute:
		_refresh()


func go_now() -> void:
	plan.erase("over_at")
	_refresh()


## Nobody can be there before now, or so late that nobody thinks of it yet.
func go_at(time: int) -> void:
	plan.over_at = clampi(time, _next_half_hour(), _next_half_hour() + FURTHEST * DAY)
	_refresh()


func go_in_good_weather() -> void:
	var expected := _war.flying_weather()
	if expected.has("from"):
		# Half an hour later, in case the weather is late.
		go_at(ceili(float(expected.from) / HALF_AN_HOUR) * HALF_AN_HOUR + (HALF_AN_HOUR if expected.until - expected.from > DAY / 24 else 0))


func _next_half_hour() -> int:
	return ceili(float(_war.unix_time() + 1) / HALF_AN_HOUR) * HALF_AN_HOUR


func _change(key: String, value: Variant) -> void:
	if plan.is_empty() or plan[key] == value:
		_press_what_is_chosen()
		return
	plan[key] = value
	_refresh()


func _refresh() -> void:
	_minute = WarText.minute(_war.unix_time())
	var outlook := _war.air_outlook(plan)
	_offer(_aircraft, "aircraft", outlook.free, 1)
	_offer(_escort, "escort", outlook.free_escort, 0)
	outlook = _war.air_outlook(plan)
	(_escort.all as Control).visible = outlook.can_have_an_escort
	_aims.visible = WarText.FLOWN_BY[plan.mission] == "bombers" and outlook.has_houses and (plan.houses or outlook.target != "houses")
	_when.visible = plan.has("over_at")
	if plan.has("over_at"):
		_day.text = WarText.date(plan.over_at)
		_time.text = WarText.clock(plan.over_at)
	_good.disabled = not _war.flying_weather().has("from")
	_outlook.text = WarText.air_outlook(plan.mission, outlook)
	if not plan.has("over_at"):
		_outlook.text = ("They wait on the ground for 12 hours. Once Soviet bombers set out for a place within 30 km of it, they take off to be there just before them." if plan.mission == "interception" else "There at about %s." % WarText.clock(outlook.arrives_at)) + "\n" + _outlook.text
	_go.text = "Plan it" if plan.has("over_at") else "Send them"
	_go.disabled = outlook.free == 0
	if outlook.free == 0:
		_outlook.text += "\nNo aircraft are free then."
	_press_what_is_chosen()


func _press_what_is_chosen() -> void:
	if plan.is_empty():
		return
	_supplies.set_pressed_no_signal(not plan.houses)
	_houses.set_pressed_no_signal(plan.houses)
	_now.set_pressed_no_signal(not plan.has("over_at"))
	_later.set_pressed_no_signal(plan.has("over_at"))
	for choice in _in_bad_weather:
		_in_bad_weather[choice].set_pressed_no_signal(plan.in_bad_weather == choice)


## Nobody can send more than are free at that time.
func _offer(number: Dictionary, key: String, free: int, least: int) -> void:
	var slider: HSlider = number.slider
	plan[key] = clampi(plan[key], mini(least, free), free)
	slider.set_block_signals(true)
	slider.min_value = mini(least, free)
	slider.max_value = free
	slider.editable = free > least
	slider.value = plan[key]
	slider.set_block_signals(false)
	(number.number as Label).text = "%d of %d" % [plan[key], free]
