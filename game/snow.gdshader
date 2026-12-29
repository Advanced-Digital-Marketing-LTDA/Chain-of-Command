shader_type spatial;
// The ground: the colors of the map, with snow that the wind has shaped.

uniform sampler2D ground : source_color, filter_linear, repeat_disable;
uniform sampler2D drifts : filter_linear_mipmap_anisotropic, repeat_enable;

varying vec2 at;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xz;
}

void fragment() {
	vec3 color = texture(ground, UV).rgb;
	float snow = smoothstep(0.25, 0.6, min(color.r, color.b));
	// Long drifts across the wind, ripples on them, and grains close by.
	vec2 wide = vec2(at.x * 0.6 + at.y * 0.8, at.y * 0.6 - at.x * 0.8) * vec2(0.021, 0.055);
	vec3 drift = texture(drifts, wide).xyz * 2.0 - 1.0;
	vec3 ripple = texture(drifts, at * 0.23).xyz * 2.0 - 1.0;
	vec3 grain = texture(drifts, at * 1.7).xyz * 2.0 - 1.0;
	float closeness = 1.0 - smoothstep(4.0, 30.0, length(VERTEX));
	vec2 slope = drift.xy * 0.24 + ripple.xy * 0.2 + grain.xy * 0.3 * closeness;
	vec3 up = normalize((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz + vec3(slope.x, 0.0, slope.y));
	NORMAL = normalize((VIEW_MATRIX * vec4(up, 0.0)).xyz);
	ALBEDO = color * mix(0.85 + 0.3 * abs(ripple.x), 0.98 + 0.06 * drift.x, snow);
	ROUGHNESS = mix(0.95, 0.72, snow);
	SPECULAR = 0.3;
}
