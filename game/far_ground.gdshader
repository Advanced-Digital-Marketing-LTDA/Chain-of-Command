shader_type spatial;
// The ground far away. Close by it sinks below the ground that has every tree, so that only one of them shows.

uniform sampler2D ground : source_color, filter_linear_mipmap_anisotropic, repeat_disable;
uniform sampler2D drifts : filter_linear_mipmap_anisotropic, repeat_enable;
// In metres from the eye: up to where it lies this deep, and from where it lies where it belongs.
uniform float sinks_within;
uniform float rises_beyond;
uniform float sinks_by;

varying vec2 at;

void vertex() {
	vec3 there = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	at = there.xz;
	VERTEX.y -= sinks_by * (1.0 - smoothstep(sinks_within, rises_beyond, distance(at, CAMERA_POSITION_WORLD.xz)));
}

void fragment() {
	vec3 color = texture(ground, UV).rgb;
	// The woods are darker than everything else, and no wood is dark evenly.
	float woods = 1.0 - smoothstep(0.08, 0.3, color.g);
	float patches = texture(drifts, at * 0.0014).x + texture(drifts, at * 0.0062).y - 1.0;
	ALBEDO = color * (1.0 + patches * mix(0.08, 0.7, woods));
	ROUGHNESS = 0.95;
	SPECULAR = 0.2;
}
