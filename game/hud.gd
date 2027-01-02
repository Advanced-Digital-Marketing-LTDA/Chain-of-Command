class_name Hud
extends CanvasLayer

signal pause_pressed
signal speed_pressed(speed: int)
signal save_pressed
signal load_pressed
signal causes_pressed
signal automation_pressed
signal post_pressed(post: String)
signal announced(message: String)

const MESSAGE_SECONDS := 6.0
## Longer messages wrap.
const WIDEST_MESSAGE := 620.0
const BELOW_THE_BAR := 12.0
## The levels of command from the top down, each with its name and the military sign of what it leads.
const POSTS: Dictionary[String, Array] = {
	"army_general": ["Army", "XXXX"],
	"corps_general": ["Corps", "XXX"],
	"general": ["Division", "XX"],
	"platoon_leader": ["Platoon", "•••"],
	"squad_leader": ["Squad", "•"],
	"soldier": ["Soldier", ""],
}
const FRAME_RATE_SECONDS := 10
const MONTHS: PackedStringArray = [
	"January", "February", "March", "April", "May", "June",
	"July", "August", "September", "October", "November", "December",
]

## The frame rates of the latest seconds, oldest first.
var _frame_rates: Array[int] = []
var _frames := 0
## The longest wait of each of these seconds, and of this one.
var _waits: Array[float] = []
var _wait := 0.0
var _second_began := Time.get_ticks_usec()
var _speed_buttons: Dictionary[int, Button] = {}
var _posts: Dictionary[String, Button] = {}
var _has_a_war := false
var _has_a_front := false
## Whether only the clock is shown, or nothing if that has to be laid out again.
var _only_the_clock: Variant = null
## The Post that the player has now.
var _post := ""
var _save := Ui.tagged("Save", "F5", save_pressed.emit)
var _load := Ui.tagged("Load", "F9", load_pressed.emit)
var _causes := Ui.tagged("Causes", "F6", causes_pressed.emit)
var _automation := Ui.tagged("Automation", "F7", automation_pressed.emit)
var _sound := CheckBox.new()
var _color_blind := CheckBox.new()
var _longest_wait := Ui.label("", &"SmallLabel")
var _drop_down: DropDown

@onready var _bar: PanelContainer = %Bar
@onready var _clock: HBoxContainer = %Clock
@onready var _date: Label = %Date
@onready var _time: Label = %Time
@onready var _weather: Label = %Weather
@onready var _pace: Label = %Pace
@onready var _frame_rate: Label = %FrameRate
@onready var _pause: Button = %Pause
@onready var _speeds: HBoxContainer = %Speeds
@onready var _front: Label = %Front
@onready var _levels: HBoxContainer = %Posts
@onready var _menu: Button = %Menu
@onready var _messages: VBoxContainer = %Messages
@onready var _message: Label = %Message
@onready var _message_panel: Control = %MessagePanel
@onready var _message_timer: Timer = %MessageTimer


func _ready() -> void:
	_pause.pressed.connect(pause_pressed.emit)
	for post in POSTS:
		var button := Ui.tagged(POSTS[post][0], POSTS[post][1], _press_post.bind(post))
		if POSTS[post][1].is_empty():
			button.theme_type_variation = &""
		button.toggle_mode = true
		button.tooltip_text = "Take over this Post. Tab goes through them."
		_levels.add_child(button)
		_posts[post] = button
	_build_the_menu()
	show_a_war(false)
	_message_timer.timeout.connect(_message_panel.hide)
	_message_panel.hide()
	for speed in WarSession.speeds():
		_add_speed_button(speed)


func _build_the_menu() -> void:
	_drop_down = DropDown.new(_menu)
	add_child(_drop_down)
	_causes.tooltip_text = "What has happened, and why"
	_automation.tooltip_text = "Who acts by themselves, and who only does what you tell them"
	for button: Button in [_save, _load, _causes, _automation]:
		_drop_down.offer(button)
	_sound.text = "Sound"
	_sound.button_pressed = true
	_sound.focus_mode = Control.FOCUS_NONE
	_sound.toggled.connect(func(on: bool) -> void: AudioServer.set_bus_mute(0, not on))
	MapColors.remember()
	_color_blind.text = "Red-green color blind"
	_color_blind.tooltip_text = "Gives the maps colors that don't need red and green to be told apart"
	_color_blind.button_pressed = MapColors.is_for_color_blind
	_color_blind.focus_mode = Control.FOCUS_NONE
	_color_blind.toggled.connect(func(on: bool) -> void: MapColors.choose(on, get_tree()))
	var rest := MarginContainer.new()
	rest.add_theme_constant_override("margin_left", 12)
	rest.add_theme_constant_override("margin_right", 12)
	var stack := VBoxContainer.new()
	rest.add_child(stack)
	stack.add_child(_sound)
	stack.add_child(_color_blind)
	stack.add_child(_longest_wait)
	_drop_down.stack.add_child(rest)


func has_the_menu_open() -> bool:
	return _drop_down.visible


func _process(_delta: float) -> void:
	_frames += 1
	var now := Time.get_ticks_usec()
	var seconds := (now - _second_began) / 1_000_000.0
	if seconds < 1.0:
		return
	_frame_rates.append(roundi(_frames / seconds))
	if _frame_rates.size() > FRAME_RATE_SECONDS:
		_frame_rates.pop_front()
	_frame_rate.text = "%d fps" % _frame_rates.back()
	_frame_rate.tooltip_text = "Frames per second. The lowest in the last %d seconds was %d." % [_frame_rates.size(), _frame_rates.min()]
	_waits.append(_wait)
	if _waits.size() > FRAME_RATE_SECONDS:
		_waits.pop_front()
	_wait = 0.0
	_frames = 0
	_second_began = now


## In a whole front, how it stands and how long the player had to wait for the war, in
## milliseconds.
func show_the_front(told: String, waited: float) -> void:
	_wait = maxf(_wait, waited)
	var longest := maxf(_wait, _waits.max()) if _waits else _wait
	if _has_a_front:
		_front.text = told
	_longest_wait.text = "Longest wait for the War: %.1f ms" % longest


## Messages stand in the middle of what is left of the screen, below what the player always sees at the top.
func place_messages(below: float, left_of: float) -> void:
	_messages.offset_top = Ui.BAR + BELOW_THE_BAR + below
	_messages.offset_right = -left_of


func has_a_front(there_are: bool) -> void:
	_has_a_front = there_are
	_front.text = ""
	_longest_wait.visible = there_are


## While the mouse turns the player's head, there is nothing to press with it. Only the clock stays.
func show_only_the_clock(only: bool) -> void:
	if only == _only_the_clock:
		return
	_only_the_clock = only
	_bar.theme_type_variation = &"GlassPanel" if only else &"BarPanel"
	_bar.anchor_right = 0.0 if only else 1.0
	_bar.offset_left = Ui.GAP if only else 0
	_bar.offset_right = 0.0
	_bar.offset_bottom = Ui.BAR
	_pace.visible = only
	_menu.visible = not only
	for other: Control in [_speeds, _levels]:
		other.visible = _has_a_war and not only
	_front.visible = not only


func show_the_bar(shows: bool) -> void:
	_bar.visible = shows


func show_clock(unix_time: int, speed: int, paused: bool) -> void:
	_date.text = WarText.short_date(unix_time)
	_time.text = WarText.clock(unix_time)
	_pause.set_pressed_no_signal(paused)
	_pace.text = "%d×" % speed
	for button_speed in _speed_buttons:
		_speed_buttons[button_speed].set_pressed_no_signal(button_speed == speed and not paused)


## Snowstorms and the like stand out.
func show_weather(weather: Dictionary) -> void:
	_weather.text = WarText.weather_in_short(weather)
	_weather.tooltip_text = WarText.weather(weather)
	_weather.modulate = SituationMap.CHOSEN if weather.is_a_storm else Color.WHITE


## Without a war there is nothing to save, to explain or to take over.
func show_a_war(there_is_one: bool) -> void:
	_has_a_war = there_is_one
	_only_the_clock = null
	for button: Button in [_save, _causes, _automation]:
		button.visible = there_is_one
	for other: Control in [_speeds, _levels, _clock]:
		other.visible = there_is_one
	_bar.self_modulate.a = 1.0 if there_is_one else 0.0
	_front.text = ""


## On a walk time passes at the player's speed, though no war goes on.
func show_a_walk() -> void:
	show_a_war(false)
	for other: Control in [_speeds, _clock]:
		other.show()
	_bar.self_modulate.a = 1.0
	_weather.text = ""
	_weather.tooltip_text = ""


## The Posts in the same battle, with the player's own pressed. Only those in `open` can be taken now.
func offer_the_posts(post: String, open: Array[String]) -> void:
	_post = post
	for other in _posts:
		_posts[other].set_pressed_no_signal(other == post)
		_posts[other].disabled = other != post and other not in open


func _press_post(post: String) -> void:
	_posts[post].set_pressed_no_signal(post == _post)
	if post != _post:
		post_pressed.emit(post)


func announce(message: String) -> void:
	_message.text = message
	var wide := _message.get_theme_font("font").get_multiline_string_size(message, HORIZONTAL_ALIGNMENT_LEFT, -1, _message.get_theme_font_size("font_size")).x
	_message.custom_minimum_size.x = minf(ceilf(wide) + 2.0, WIDEST_MESSAGE)
	_message_panel.show()
	_message_timer.start(MESSAGE_SECONDS)
	announced.emit(message)


func _add_speed_button(speed: int) -> void:
	var button := Button.new()
	button.text = "%d×" % speed
	button.toggle_mode = true
	button.focus_mode = Control.FOCUS_NONE
	button.tooltip_text = "Keys - and ="
	button.pressed.connect(speed_pressed.emit.bind(speed))
	_speeds.add_child(button)
	_speed_buttons[speed] = button
