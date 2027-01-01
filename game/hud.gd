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
## How far the Automation button is from the bottom, above the line that tells how the front stands.
const ABOVE_THE_FRONT := 28
## And how far to the left, where the general's Reports are not.
const LEFT_OF_THE_MIDDLE := 90.0
const SWITCHES: Dictionary[String, String] = {
	"general": "General",
	"platoon_leader": "Platoon Leader",
	"squad_leader": "Squad Leader",
	"soldier": "Soldier",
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
var _switches: Dictionary[String, Button] = {}
var _causes := Ui.button("Causes", causes_pressed.emit)
var _automation := Ui.button("Automation", automation_pressed.emit)

@onready var _date: Label = %Date
@onready var _time: Label = %Time
@onready var _weather: Label = %Weather
@onready var _frame_rate: Label = %FrameRate
@onready var _pause: Button = %Pause
@onready var _speeds: HBoxContainer = %Speeds
@onready var _sectors: Label = %Sectors
@onready var _message: Label = %Message
@onready var _message_panel: Control = %MessagePanel
@onready var _message_timer: Timer = %MessageTimer


func _ready() -> void:
	_pause.pressed.connect(pause_pressed.emit)
	(%Save as Button).pressed.connect(save_pressed.emit)
	(%Load as Button).pressed.connect(load_pressed.emit)
	(%Sound as Button).toggled.connect(func(on: bool) -> void: AudioServer.set_bus_mute(0, not on))
	_causes.tooltip_text = "What has happened, and why. Key F6."
	(%Sound as Button).add_sibling(_causes)
	_automation.tooltip_text = "Who acts by themselves, and who only does what you tell them. Key F7."
	add_child(_automation)
	_automation.hide()
	var before: Button = %Load
	for post in SWITCHES:
		var button := Ui.button(SWITCHES[post], post_pressed.emit.bind(post))
		button.tooltip_text = "Take over this Post. Tab goes through them."
		button.hide()
		before.add_sibling(button)
		before = button
		_switches[post] = button
	_message_timer.timeout.connect(_message_panel.hide)
	_message_panel.hide()
	for speed in WarSession.speeds():
		_add_speed_button(speed)


func _process(_delta: float) -> void:
	_frames += 1
	var now := Time.get_ticks_usec()
	var seconds := (now - _second_began) / 1_000_000.0
	if seconds < 1.0:
		return
	_frame_rates.append(roundi(_frames / seconds))
	if _frame_rates.size() > FRAME_RATE_SECONDS:
		_frame_rates.pop_front()
	_frame_rate.text = "%d / %d fps" % [_frame_rates.back(), _frame_rates.min()]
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
	_sectors.text = "%s. Longest wait for the War in a frame: %.1f ms" % [told, longest]


## Messages and the Automation button stay clear of the Branch General's Orders, which are on the right.
func keep_messages_left(left: bool) -> void:
	_automation.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM, Control.PRESET_MODE_MINSIZE, ABOVE_THE_FRONT)
	if left:
		_automation.position.x -= LEFT_OF_THE_MIDDLE
	_message_panel.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN if left else Control.SIZE_SHRINK_CENTER


func has_a_front(there_are: bool) -> void:
	_sectors.visible = there_are


func show_clock(unix_time: int, speed: int, paused: bool) -> void:
	var now := Time.get_datetime_dict_from_unix_time(unix_time)
	_date.text = "%d %s %d" % [now.day, MONTHS[now.month - 1], now.year]
	_time.text = "%02d:%02d" % [now.hour, now.minute]
	_pause.set_pressed_no_signal(paused)
	for button_speed in _speed_buttons:
		_speed_buttons[button_speed].set_pressed_no_signal(button_speed == speed and not paused)


## Snowstorms and the like stand out.
func show_weather(weather: Dictionary) -> void:
	_weather.text = WarText.weather_in_short(weather)
	_weather.tooltip_text = WarText.weather(weather)
	_weather.modulate = SituationMap.CHOSEN if weather.is_a_storm else Color.WHITE


## Without a war there is nothing to save, to explain or to take over.
func show_a_war(there_is_one: bool) -> void:
	(%Save as Button).visible = there_is_one
	_causes.visible = there_is_one
	_automation.visible = there_is_one
	if not there_is_one:
		for post in _switches:
			_switches[post].hide()


## The buttons that take over another Post in the same battle. Only those in `open` can be taken now.
func offer_the_other_posts(post: String, open: Array[String]) -> void:
	for other in _switches:
		_switches[other].visible = other != post
		_switches[other].disabled = other not in open


func announce(message: String) -> void:
	_message.text = message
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
