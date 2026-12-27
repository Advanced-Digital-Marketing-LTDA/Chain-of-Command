class_name Hud
extends CanvasLayer

signal pause_pressed
signal speed_pressed(speed: int)
signal save_pressed
signal load_pressed

const MESSAGE_SECONDS := 6.0
const MONTHS: PackedStringArray = [
	"January", "February", "March", "April", "May", "June",
	"July", "August", "September", "October", "November", "December",
]

var _speed_buttons: Dictionary[int, Button] = {}

@onready var _date: Label = %Date
@onready var _time: Label = %Time
@onready var _pause: Button = %Pause
@onready var _speeds: HBoxContainer = %Speeds
@onready var _message: Label = %Message
@onready var _message_panel: Control = %MessagePanel
@onready var _message_timer: Timer = %MessageTimer


func _ready() -> void:
	_pause.pressed.connect(pause_pressed.emit)
	(%Save as Button).pressed.connect(save_pressed.emit)
	(%Load as Button).pressed.connect(load_pressed.emit)
	_message_timer.timeout.connect(_message_panel.hide)
	_message_panel.hide()
	for speed in WarSession.speeds():
		_add_speed_button(speed)


func show_clock(unix_time: int, speed: int, paused: bool) -> void:
	var now := Time.get_datetime_dict_from_unix_time(unix_time)
	_date.text = "%d %s %d" % [now.day, MONTHS[now.month - 1], now.year]
	_time.text = "%02d:%02d" % [now.hour, now.minute]
	_pause.set_pressed_no_signal(paused)
	for button_speed in _speed_buttons:
		_speed_buttons[button_speed].set_pressed_no_signal(button_speed == speed and not paused)


func announce(message: String) -> void:
	_message.text = message
	_message_panel.show()
	_message_timer.start(MESSAGE_SECONDS)


func _add_speed_button(speed: int) -> void:
	var button := Button.new()
	button.text = "%d×" % speed
	button.toggle_mode = true
	button.focus_mode = Control.FOCUS_NONE
	button.tooltip_text = "Key %d" % (_speed_buttons.size() + 1)
	button.pressed.connect(speed_pressed.emit.bind(speed))
	_speeds.add_child(button)
	_speed_buttons[speed] = button
