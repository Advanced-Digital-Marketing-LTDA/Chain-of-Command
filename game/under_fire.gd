class_name UnderFire
extends CanvasLayer
## What bullets and shells close by do to the player's eyes: the view blurs, darkens at its edges, and snow
## that a shell has thrown up gets into it.

const SHADER := "
shader_type canvas_item;
uniform sampler2D screen : hint_screen_texture, repeat_disable, filter_linear_mipmap;
uniform float startled;
uniform float snow;
uniform vec2 size;
uniform float seed;
float chance(vec2 at) {
	return fract(sin(dot(at, vec2(12.9898, 78.233)) + seed) * 43758.5453);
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
	vec2 flakes = UV * size / size.y * 26.0;
	vec2 inside = fract(flakes) - 0.5;
	float big = chance(floor(flakes));
	float flake = step(0.72, big) * smoothstep(0.45, 0.1, length(inside) / (big * 1.1));
	COLOR = vec4(mix(seen, vec3(0.93, 0.95, 0.98), flake * snow), 1.0);
}
"
## How long thrown snow stays in the eyes, in seconds.
const SNOW_LASTS := 2.5

var _view := ColorRect.new()
var _looks := ShaderMaterial.new()
var _snow := 0.0


func _init() -> void:
	layer = 0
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


func show_war(war: WarSession, delta: float) -> void:
	_snow = move_toward(_snow, 0.0, delta / SNOW_LASTS)
	var startled := 0.0 if war.player_has_fallen() else war.startled()
	visible = startled > 0.0 or _snow > 0.0
	_looks.set_shader_parameter("startled", startled)
	_looks.set_shader_parameter("snow", _snow)
	_looks.set_shader_parameter("size", _view.size)
