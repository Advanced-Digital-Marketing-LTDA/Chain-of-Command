class_name PlayLog
extends Logger
## Writes down what happens while someone plays, and every error, line by line. What was written stays there
## if the game crashes.

## In seconds of real time.
const LOOKS_EVERY := 10.0

var path := ""
## In milliseconds.
var longest_wait := 0.0

var _file: FileAccess
## Errors can come from other threads.
var _lock := Mutex.new()
var _times: Dictionary[String, int] = {}
var _next_look := 0.0
var _was := ""


## Starts a new file. Nothing is written before that.
func open(at: String) -> Error:
	_file = FileAccess.open(at, FileAccess.WRITE)
	if _file == null:
		return FileAccess.get_open_error()
	path = at
	OS.add_logger(self)
	tell("%s, %s, %s, Godot %s" % [OS.get_distribution_name(), OS.get_processor_name(), RenderingServer.get_video_adapter_name(), Engine.get_version_info().string])
	return OK


func close() -> void:
	if _file == null:
		return
	tell("The game was closed.")
	OS.remove_logger(self)
	_lock.lock()
	_file.close()
	_file = null
	_lock.unlock()


func tell(what: String) -> void:
	_lock.lock()
	if _file != null:
		_file.store_line("%s  %s" % [Time.get_time_string_from_system(), what])
		_file.flush()
	_lock.unlock()


## Notes how the player goes through the war, and every few seconds what it looks like around them.
func follow(war: WarSession, delta: float, sounds: Sounds) -> void:
	if _file == null:
		return
	var now := "%s, %s" % [war.post(), "paused" if war.is_paused() else "%d×" % war.speed()]
	if now != _was:
		_was = now
		tell("[%s] %s" % [_clock(war), now])
	_next_look -= delta
	if _next_look <= 0.0 and not war.is_paused():
		look(war, sounds)


func look(war: WarSession, sounds: Sounds) -> void:
	if _file == null:
		return
	_next_look = LOOKS_EVERY
	tell("[%s] %d fps, sound to %s %.1f s ago, heard so far %s" % [_clock(war), Engine.get_frames_per_second(), AudioServer.output_device, AudioServer.get_time_since_last_mix(), sounds.heard])
	tell("    " + _what_takes_long())
	if war.sectors() > 1:
		tell("    %s. Longest wait for the War in a frame so far: %.1f ms" % [WarText.whole_front(war), longest_wait])
	for line in war.in_words():
		tell("    " + line)


## What a slow frame was spent on: the game itself, or drawing it. A window that nobody sees can be drawn less often.
func _what_takes_long() -> String:
	var screen := (Engine.get_main_loop() as SceneTree).root
	var drawn := screen.get_viewport_rid()
	RenderingServer.viewport_set_measure_render_time(drawn, true)
	return "In a frame the game takes up to %.1f ms, and drawing %.1f ms and %.1f ms on the graphics card. The window is %s" % [Performance.get_monitor(Performance.TIME_PROCESS) * 1000.0, RenderingServer.viewport_get_measured_render_time_cpu(drawn), RenderingServer.viewport_get_measured_render_time_gpu(drawn), "in front" if screen.has_focus() else "not in front"]


func _clock(war: WarSession) -> String:
	var time := Time.get_datetime_dict_from_unix_time(war.unix_time())
	return "%s %02d:%02d:%02d" % [WarText.date(war.unix_time()), time.hour, time.minute, time.second]


## The same error is written the 1st, 2nd, 4th, 8th time and so on, because some come with every frame.
func _log_error(function: String, file: String, line: int, code: String, rationale: String, _editor_notify: bool, error_type: int, script_backtraces: Array[ScriptBacktrace]) -> void:
	var kind := "WARNING" if error_type == ERROR_TYPE_WARNING else "ERROR"
	var what := "%s: %s %s (%s, %s:%d)" % [kind, code, rationale, function, file, line]
	_lock.lock()
	var times: int = _times.get(what, 0) + 1
	_times[what] = times
	_lock.unlock()
	if times & (times - 1) != 0:
		return
	tell("%s, time %d" % [what, times])
	for trace in script_backtraces:
		if not trace.is_empty():
			tell(trace.format(4))
