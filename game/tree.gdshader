shader_type spatial;
render_mode cull_disabled, depth_prepass_alpha;
// Trees that art/trees.py makes, with snow on them. The alpha of a corner's color is 0 on trunks and 1 on the cards
// that show branches or whole trees.

#include "res://surfaces.gdshaderinc"

uniform sampler2D leaves : source_color, filter_linear_mipmap_anisotropic, repeat_disable;
uniform sampler2D snow : filter_linear_mipmap, repeat_disable;
// Whether these are pictures of whole trees, which show already what snow one sees from the side.
uniform bool whole;
uniform float bark = 12.0;
uniform vec3 bark_color : source_color;
// Far up, pines are red.
uniform vec3 bark_color_above : source_color;
const vec3 FRESH = vec3(0.8, 0.84, 0.9);

varying flat vec2 own;
varying vec3 up_from;
varying float tall;

void vertex() {
	own = vec2(hash(NODE_POSITION_WORLD.xz + MODEL_MATRIX[3].xz), hash(MODEL_MATRIX[3].zx + 7.0));
	up_from = mat3(MODEL_MATRIX) * NORMAL;
	tall = VERTEX.y;
}

void fragment() {
	if (COLOR.a < 0.5) {
		vec2 at = UV + own;
		vec3 color = mix(bark_color, bark_color_above, smoothstep(0.3, 0.5, tall)) * color_of(bark, at);
		// The wind has blown snow against one side.
		float blown = smoothstep(0.62, 0.9, normalize(up_from).x * 0.5 + 0.5 - 0.25 * shape_of(bark, at).a + 0.2 * own.x - 0.3 * tall);
		ALBEDO = mix(color, FRESH, blown);
		ROUGHNESS = 0.9;
		SPECULAR = 0.25;
	} else {
		vec4 leaf = texture(leaves, UV);
		float lies = texture(snow, UV).r;
		// From below, one sees the twigs and not the snow on them.
		lies *= FRONT_FACING || whole ? 1.0 : 0.3;
		lies = smoothstep(0.25, 0.75, lies * (0.75 + 0.5 * own.x));
		vec3 needles = leaf.rgb * (0.7 + 0.4 * own.y);
		ALBEDO = mix(needles, FRESH, lies) * COLOR.r;
		BACKLIGHT = needles * 0.25 * (1.0 - lies);
		// In smaller copies of the picture the twigs grow thinner, so that trees would be bare from afar.
		float smaller = textureQueryLod(leaves, UV).y;
		ALPHA = clamp(leaf.a * (1.0 + 0.3 * max(smaller, 0.0)), 0.0, 1.0);
		ALPHA_SCISSOR_THRESHOLD = 0.4;
		ROUGHNESS = mix(0.75, 0.9, lies);
		SPECULAR = 0.2;
		NORMAL = FRONT_FACING ? NORMAL : -NORMAL;
	}
}
