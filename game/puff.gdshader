shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, shadows_disabled, fog_disabled;
// Smoke, earth and fire that always turn towards the camera. INSTANCE_CUSTOM.x is a number that is different
// for each puff, and .y is how much it glows by itself. What doesn't glow is as light as the day.

uniform sampler2D shapes : filter_linear_mipmap, repeat_enable;
uniform vec3 light : source_color = vec3(1.0);
// The haze hides smoke from the first distance to the second one, but not fire.
uniform vec2 haze = vec2(1.0e6, 2.0e6);

varying flat vec2 kind;

void vertex() {
	float turned = INSTANCE_CUSTOM.x * 6.28;
	mat2 turns = mat2(vec2(cos(turned), sin(turned)), vec2(-sin(turned), cos(turned)));
	VERTEX.xy = turns * VERTEX.xy;
	vec3 size = vec3(length(MODEL_MATRIX[0].xyz), length(MODEL_MATRIX[1].xyz), 1.0);
	MODELVIEW_MATRIX = VIEW_MATRIX * mat4(INV_VIEW_MATRIX[0] * size.x, INV_VIEW_MATRIX[1] * size.y, INV_VIEW_MATRIX[2], MODEL_MATRIX[3]);
	kind = INSTANCE_CUSTOM.xy;
}

void fragment() {
	float away = length(UV - 0.5) * 2.0;
	float ragged = texture(shapes, UV * 0.55 + kind.x * 7.3).r;
	float thick = smoothstep(1.0, 0.25, away + (ragged - 0.5) * 0.9);
	float shade = 0.72 + 0.5 * ragged - 0.25 * UV.y;
	ALBEDO = COLOR.rgb * mix(light * shade, vec3(1.0 + 2.5 * kind.y), clamp(kind.y, 0.0, 1.0));
	float hidden = smoothstep(haze.x, haze.y, length(VERTEX)) * (1.0 - clamp(kind.y, 0.0, 1.0));
	ALPHA = clamp(COLOR.a * thick * (1.0 - hidden), 0.0, 1.0);
}
