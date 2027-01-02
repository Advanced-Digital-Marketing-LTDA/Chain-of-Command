class_name Graphics
extends Node
## How finely the game is drawn. A short test on the first start picks the level for this graphics card, and it
## stays until another card is in the computer. Men, smoke and cover are the same on every level.

## It says what it is doing.
signal told(message: String)

const KEPT := "user://graphics.cfg"
## From the finest to the simplest. Shadows get simpler first. Every level draws fewer pixels than the screen has, by
## this much in each direction, and sharpens the picture. `detail` is what the ground looks like from up close, and
## `corners` the shade in them.
const LEVELS: Array[Dictionary] = [
	{"shadows": 4096, "splits": DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS, "pixels": 0.77, "edges": Viewport.MSAA_4X, "detail": true, "corners": true},
	{"shadows": 2048, "splits": DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS, "pixels": 0.77, "edges": Viewport.MSAA_4X, "detail": true, "corners": true},
	{"shadows": 2048, "splits": DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS, "pixels": 0.67, "edges": Viewport.MSAA_2X, "detail": true, "corners": false},
	{"shadows": 1024, "splits": DirectionalLight3D.SHADOW_ORTHOGONAL, "pixels": 0.5, "edges": Viewport.MSAA_2X, "detail": false, "corners": false},
]
## A frame of 60 a second has 16.7 ms. The test scene may take the graphics card this long, in milliseconds, so that
## the largest battles have room too.
const MAY_TAKE := 9.0
## The test draws at least this many pixels, even in a small window.
const DRAWS_AT_LEAST := Vector2i(2560, 1440)
## Frames that aren't counted, because the card is still getting ready, and those that are.
const WARMS_UP_FOR := 20
const MEASURES_FOR := 30

var level := 0
var _daylight: Daylight


func _init(daylight: Daylight) -> void:
	_daylight = daylight


## Draws like this from now on.
func use(number: int, on: Viewport) -> void:
	level = number
	var its := LEVELS[number]
	RenderingServer.directional_shadow_atlas_set_size(its.shadows, true)
	_daylight.split_shadows(its.splits)
	_daylight.fine_light = its.corners
	RenderingServer.global_shader_parameter_set("fine_detail", its.detail)
	on.scaling_3d_mode = Viewport.SCALING_3D_MODE_FSR
	on.scaling_3d_scale = its.pixels
	on.msaa_3d = its.edges


## Uses what the test picked for this card before.
func remember(card: String) -> bool:
	var kept := ConfigFile.new()
	if kept.load(KEPT) != OK or kept.get_value("graphics", "card") != card:
		return false
	use(kept.get_value("graphics", "level"), get_viewport())
	return true


## Draws what `eyes` see on every level, until one is fast enough, and keeps that one.
func test(card: String, eyes: Camera3D) -> void:
	told.emit("Testing your graphics card. This takes a few seconds and happens only once.")
	var picture := SubViewport.new()
	picture.size = get_window().size.max(DRAWS_AT_LEAST)
	picture.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(picture)
	var eye := Camera3D.new()
	picture.add_child(eye)
	eye.global_transform = eyes.global_transform
	eye.fov = eyes.fov
	eye.near = eyes.near
	eye.far = eyes.far
	RenderingServer.viewport_set_measure_render_time(picture.get_viewport_rid(), true)
	var frames := Engine.max_fps
	# A card that rests between frames runs slower, and would seem weaker than it is.
	Engine.max_fps = 0
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	var takes: Array[float] = []
	while takes.size() < LEVELS.size() and (takes.is_empty() or takes.back() > MAY_TAKE):
		use(takes.size(), picture)
		takes.append(await _measure(picture))
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED)
	Engine.max_fps = frames
	picture.queue_free()
	use(fastest_enough(takes), get_viewport())
	var kept := ConfigFile.new()
	kept.set_value("graphics", "card", card)
	kept.set_value("graphics", "level", level)
	kept.set_value("graphics", "milliseconds", takes)
	kept.save(KEPT)


## The finest level that takes no longer than it may, or the simplest one, from what the first levels took.
static func fastest_enough(takes: Array[float]) -> int:
	var enough := takes.find_custom(func(time: float) -> bool: return time <= MAY_TAKE)
	return enough if enough >= 0 else takes.size() - 1


## The middle one of the times that the card took, in milliseconds.
func _measure(picture: SubViewport) -> float:
	var times: Array[float] = []
	for frame in WARMS_UP_FOR + MEASURES_FOR:
		await get_tree().process_frame
		if frame >= WARMS_UP_FOR:
			times.append(RenderingServer.viewport_get_measured_render_time_gpu(picture.get_viewport_rid()))
	times.sort()
	return times[times.size() / 2]
