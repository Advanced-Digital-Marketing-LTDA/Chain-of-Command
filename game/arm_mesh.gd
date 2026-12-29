class_name ArmMesh
## The weapons of the Winter War as low-poly meshes with the hands that hold them. They point along -z, and
## the origin is the notch of the rear sight. In metres.

const BIRCH := Color(0.55, 0.34, 0.17)
const DARK_BIRCH := Color(0.43, 0.26, 0.13)
const STEEL := Color(0.13, 0.14, 0.16)
const BRIGHT_STEEL := Color(0.36, 0.38, 0.41)
const MITTEN := Color(0.42, 0.4, 0.36)
## Where the flash is, by weapon.
const MUZZLES: Dictionary[String, float] = {
	"m27": -0.72,
	"mosin": -0.84,
	"svt38": -0.8,
	"suomi": -0.42,
	"lahti_saloranta": -0.76,
	"degtyarev": -0.8,
}


static func build(arm: String) -> ArrayMesh:
	var surface := LowPoly.begin()
	match arm:
		"m27":
			_build_a_bolt_action(surface, -0.62)
			for side: float in [-1.0, 1.0]:
				# The upright ears beside the front sight, which gave the rifle its name: the spitz.
				LowPoly.add_box(surface, Vector3(0.0105 * side, -0.014, -0.62), Vector3(0.003, 0.034, 0.016), STEEL)
				LowPoly.add_box(surface, Vector3(0.0125 * side, 0.007, -0.62), Vector3(0.003, 0.012, 0.012), STEEL)
		"mosin":
			_build_a_bolt_action(surface, -0.74)
			_build_a_hood(surface, -0.74)
		"svt38":
			_build_the_svt(surface)
		"suomi":
			_build_the_suomi(surface)
		"lahti_saloranta":
			_build_the_lahti_saloranta(surface)
		"degtyarev":
			_build_the_degtyarev(surface)
	_build_the_hands(surface)
	return LowPoly.finish(surface)


static func _build_a_bolt_action(surface: SurfaceTool, front: float) -> void:
	_build_a_butt(surface)
	# The receiver with the magazine and the trigger under it.
	LowPoly.add_box(surface, Vector3(0.0, -0.075, 0.08), Vector3(0.044, 0.042, 0.24), BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.046, 0.05), Vector3(0.032, 0.022, 0.16), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.125, 0.02), Vector3(0.022, 0.07, 0.075), STEEL)
	_build_a_trigger(surface)
	# The stock in two parts under the barrel, the guard on top, and the hinged cap at their end.
	LowPoly.add_box(surface, Vector3(0.0, -0.072, -0.16), Vector3(0.042, 0.04, 0.26), BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.07, -0.38), Vector3(0.037, 0.035, 0.18), DARK_BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.045, -0.26), Vector3(0.032, 0.02, 0.38), BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.06, -0.33), Vector3(0.044, 0.056, 0.014), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.06, -0.485), Vector3(0.042, 0.054, 0.035), STEEL)
	_build_a_barrel(surface, -0.44, front - 0.06)
	_build_the_sights(surface, front)


static func _build_the_svt(surface: SurfaceTool) -> void:
	_build_a_butt(surface)
	LowPoly.add_box(surface, Vector3(0.0, -0.075, 0.06), Vector3(0.044, 0.042, 0.28), BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.043, 0.05), Vector3(0.034, 0.028, 0.24), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.15, 0.0), Vector3(0.024, 0.12, 0.075), STEEL)
	_build_a_trigger(surface)
	LowPoly.add_box(surface, Vector3(0.0, -0.068, -0.2), Vector3(0.042, 0.044, 0.28), BIRCH)
	# The guard of sheet steel with its holes, in front of the wood.
	LowPoly.add_box(surface, Vector3(0.0, -0.055, -0.42), Vector3(0.036, 0.038, 0.16), STEEL)
	for hole in 4:
		LowPoly.add_box(surface, Vector3(0.0, -0.05, -0.365 - hole * 0.037), Vector3(0.0365, 0.012, 0.018), BRIGHT_STEEL)
	_build_a_barrel(surface, -0.48, -0.78)
	LowPoly.add_box(surface, Vector3(0.0, -0.045, -0.74), Vector3(0.026, 0.026, 0.07), STEEL)
	_build_the_sights(surface, -0.62)
	_build_a_hood(surface, -0.62)


static func _build_the_suomi(surface: SurfaceTool) -> void:
	_build_a_butt(surface)
	LowPoly.add_box(surface, Vector3(0.0, -0.085, 0.04), Vector3(0.046, 0.045, 0.34), BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.045, 0.06), Vector3(0.036, 0.036, 0.32), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.045, 0.235), Vector3(0.03, 0.03, 0.04), BRIGHT_STEEL)
	_build_a_trigger(surface)
	# The barrel in its jacket, with the slots that cool it.
	LowPoly.add_box(surface, Vector3(0.0, -0.045, -0.25), Vector3(0.036, 0.036, 0.3), STEEL)
	for slot in 4:
		LowPoly.add_box(surface, Vector3(0.0, -0.045, -0.15 - slot * 0.065), Vector3(0.0365, 0.012, 0.04), BRIGHT_STEEL)
	_add_a_drum(surface, Vector3(0.0, -0.165, -0.08), 0.07, 0.05, Vector3.BACK)
	_build_the_sights(surface, -0.38)


static func _build_the_lahti_saloranta(surface: SurfaceTool) -> void:
	_build_a_butt(surface)
	LowPoly.add_box(surface, Vector3(0.0, -0.055, 0.03), Vector3(0.046, 0.06, 0.34), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.15, -0.03), Vector3(0.026, 0.14, 0.08), STEEL)
	_build_a_trigger(surface)
	LowPoly.add_box(surface, Vector3(0.0, -0.055, -0.32), Vector3(0.042, 0.042, 0.38), STEEL)
	for ring in 5:
		LowPoly.add_box(surface, Vector3(0.0, -0.055, -0.2 - ring * 0.065), Vector3(0.046, 0.046, 0.008), BRIGHT_STEEL)
	_build_a_barrel(surface, -0.48, -0.72)
	_build_two_legs(surface, -0.5)
	_build_the_sights(surface, -0.64)


static func _build_the_degtyarev(surface: SurfaceTool) -> void:
	_build_a_butt(surface)
	LowPoly.add_box(surface, Vector3(0.0, -0.075, 0.04), Vector3(0.05, 0.045, 0.32), STEEL)
	_build_a_trigger(surface)
	# The pan lies flat on top of it, below the line of sight.
	_add_a_drum(surface, Vector3(0.0, -0.035, -0.12), 0.13, 0.028, Vector3.UP)
	LowPoly.add_box(surface, Vector3(0.0, -0.08, -0.36), Vector3(0.044, 0.044, 0.34), STEEL)
	for slot in 3:
		LowPoly.add_box(surface, Vector3(0.0, -0.075, -0.27 - slot * 0.09), Vector3(0.0445, 0.014, 0.06), BRIGHT_STEEL)
	_build_a_barrel(surface, -0.52, -0.72)
	LowPoly.add_box(surface, Vector3(0.0, -0.045, -0.75), Vector3(0.034, 0.034, 0.06), STEEL)
	_build_two_legs(surface, -0.54)
	_build_the_sights(surface, -0.66)


## It drops away from the line of sight, and has a steel plate at its end.
static func _build_a_butt(surface: SurfaceTool) -> void:
	for part in 6:
		var back := 0.2 + part * 0.05
		LowPoly.add_box(surface, Vector3(0.0, -0.085 - part * 0.009, back), Vector3(0.04, 0.06 + part * 0.011, 0.052), BIRCH if part else DARK_BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.135, 0.485), Vector3(0.042, 0.125, 0.012), STEEL)


static func _build_a_trigger(surface: SurfaceTool) -> void:
	LowPoly.add_box(surface, Vector3(0.0, -0.13, 0.11), Vector3(0.012, 0.006, 0.07), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.112, 0.1), Vector3(0.006, 0.03, 0.006), BRIGHT_STEEL)


static func _build_a_barrel(surface: SurfaceTool, from: float, to: float) -> void:
	LowPoly.add_box(surface, Vector3(0.0, -0.045, (from + to) / 2.0), Vector3(0.017, 0.017, from - to), STEEL)


## A notch on a ramp behind, and a post in front.
static func _build_the_sights(surface: SurfaceTool, front: float) -> void:
	LowPoly.add_box(surface, Vector3(0.0, -0.026, -0.03), Vector3(0.022, 0.014, 0.09), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.013, 0.0), Vector3(0.0164, 0.014, 0.004), STEEL)
	for side: float in [-1.0, 1.0]:
		LowPoly.add_box(surface, Vector3(0.0064 * side, -0.003, 0.0), Vector3(0.0036, 0.008, 0.004), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.033, front), Vector3(0.024, 0.008, 0.02), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.015, front), Vector3(0.0028, 0.03, 0.008), STEEL)


## A round hood over the front sight.
static func _build_a_hood(surface: SurfaceTool, front: float) -> void:
	for side: float in [-1.0, 1.0]:
		LowPoly.add_box(surface, Vector3(0.0115 * side, -0.002, front), Vector3(0.002, 0.018, 0.02), STEEL)
		LowPoly.add_box(surface, Vector3(0.0085 * side, 0.0095, front), Vector3(0.006, 0.004, 0.02), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, 0.0125, front), Vector3(0.013, 0.002, 0.02), STEEL)


static func _build_two_legs(surface: SurfaceTool, at: float) -> void:
	for side: float in [-1.0, 1.0]:
		for part in 5:
			LowPoly.add_box(surface, Vector3((0.015 + part * 0.018) * side, -0.09 - part * 0.045, at), Vector3(0.018, 0.05, 0.01), STEEL)


## A flat round box of this radius around this axis.
static func _add_a_drum(surface: SurfaceTool, center: Vector3, radius: float, high: float, axis: Vector3) -> void:
	const SIDES := 12
	var stands := Basis(Quaternion(Vector3.UP, axis))
	surface.set_color(STEEL)
	for side in SIDES:
		var low := LowPoly.rim(side, SIDES, -high / 2.0, radius)
		var next := LowPoly.rim(side + 1, SIDES, -high / 2.0, radius)
		var up := Vector3.UP * high
		var middle := Vector3.UP * high / 2.0
		for corner: Vector3 in [low, low + up, next, next, low + up, next + up, low + up, middle, next + up, low, next, -middle]:
			surface.add_vertex(center + stands * corner)


## In their mittens, with the sleeves of the snowsuit.
static func _build_the_hands(surface: SurfaceTool) -> void:
	LowPoly.add_box(surface, Vector3(-0.012, -0.105, -0.2), Vector3(0.075, 0.05, 0.1), MITTEN)
	LowPoly.add_box(surface, Vector3(-0.075, -0.17, -0.09), Vector3(0.1, 0.1, 0.2), ManMesh.SNOWSUIT)
	LowPoly.add_box(surface, Vector3(0.012, -0.115, 0.2), Vector3(0.07, 0.07, 0.09), MITTEN)
	LowPoly.add_box(surface, Vector3(0.05, -0.19, 0.31), Vector3(0.1, 0.11, 0.18), ManMesh.SNOWSUIT)
