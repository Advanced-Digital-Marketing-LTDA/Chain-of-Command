class_name UnderFire
extends CanvasLayer
## What bullets and shells do to the player's eyes: the view blurs and darkens at its edges, snow that a shell
## has thrown up gets into it, and a hit reddens it.

const SHADER := "
shader_type canvas_item;
uniform sampler2D screen : hint_screen_texture, repeat_disable, filter_linear_mipmap;
uniform float startled;
uniform float snow;
uniform float pain;
uniform vec2 size;
uniform float seed;
float chance(vec2 at) {
	return fract(sin(dot(at, vec2(12.9898, 78.233)) + seed) * 43758.5453);
}
// Clumps of snow of any shape, so many across the height, where this share of places stays clear.
float flakes(vec2 at, float many, float clear) {
	float covered = 0.0;
	vec2 place = at * many;
	for (int near = 0; near < 9; near++) {
		vec2 tile = floor(place) + vec2(float(near % 3), float(near / 3)) - 1.0;
		float turned = chance(tile + 7.0) * 6.28;
		vec2 off = place - tile - vec2(chance(tile + 31.0), chance(tile + 57.0));
		off = mat2(vec2(cos(turned), sin(turned)), vec2(-sin(turned), cos(turned))) * off;
		off.y *= 1.0 + chance(tile + 83.0);
		float wide = 0.2 + 0.4 * chance(tile + 101.0);
		float heading = atan(off.y, off.x);
		float rough = 0.16 * sin(heading * 2.0 + turned * 9.0) + 0.1 * sin(heading * 3.0 + turned * 5.0);
		float one = smoothstep(wide, wide * 0.2, length(off) * (1.0 + rough));
		covered = max(covered, one * step(clear, chance(tile)));
	}
	return covered;
}
void fragment() {
	float edge = length(UV - 0.5) * 1.41;
	// The middle stays clearer than the edges.
	float blurs = startled * mix(2.0, 4.5, edge);
	vec2 off = vec2(exp2(blurs) * 0.6) / size;
	vec3 seen = textureLod(screen, SCREEN_UV, blurs).rgb * 0.4;
	for (int corner = 0; corner < 4; corner++) {
		vec2 side = vec2(corner % 2 == 0 ? -1.0 : 1.0, corner < 2 ? -1.0 : 1.0);
		seen += textureLod(screen, SCREEN_UV + side * off, blurs).rgb * 0.15;
	}
	seen *= 1.0 - startled * 0.75 * smoothstep(0.35, 1.0, edge);
	float grey = dot(seen, vec3(0.3, 0.55, 0.15));
	seen = mix(seen, vec3(0.5 * grey + 0.28, 0.01, 0.01), pain * mix(0.3, 0.95, smoothstep(0.1, 0.9, edge)));
	vec2 at = UV * size / size.y;
	float lies = max(max(flakes(at, 7.0, 0.85), flakes(at, 19.0, 0.8)), 0.7 * flakes(at, 50.0, 0.8));
	COLOR = vec4(mix(seen, vec3(0.93, 0.95, 0.98), lies * snow), 1.0);
}
"
## How long thrown snow stays in the eyes, in seconds.
const SNOW_LASTS := 2.5
## Even a little of it is seen and felt at once, and the more there is, the less the rest adds.
const FELT := 0.6
## How long the view stays red after a hit, in seconds.
const PAIN_LASTS := 1.6

var _view := ColorRect.new()
var _looks := ShaderMaterial.new()
var _snow := 0.0
var _pain := 0.0


func _init() -> void:
	# Over the world, and under everything there is to read.
	layer = -1
	_looks.shader = Shader.new()
	_looks.shader.code = SHADER
	_view.material = _looks
	_view.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_view)
	_view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	hide()


## A shell has burst beside the player, where 1 is right next to them.
func throws_snow(near: float) -> void:
	_snow = maxf(_snow, near)
	_looks.set_shader_parameter("seed", randf() * 10.0)


## The player has been hit.
func reddens() -> void:
	_pain = 1.0


func show_war(war: WarSession, delta: float) -> void:
	_snow = move_toward(_snow, 0.0, delta / SNOW_LASTS)
	var startled := 0.0 if war.player_has_fallen() else pow(war.startled(), FELT)
	_pain = move_toward(_pain, 0.0, delta / PAIN_LASTS)
	visible = startled > 0.0 or _snow > 0.0 or _pain > 0.0
	_looks.set_shader_parameter("pain", _pain)
	_looks.set_shader_parameter("startled", startled)
	_looks.set_shader_parameter("snow", _snow)
	_looks.set_shader_parameter("size", _view.size)
