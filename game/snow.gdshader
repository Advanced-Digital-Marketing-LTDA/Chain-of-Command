shader_type spatial;
// The ground close by: snow that the wind has shaped, trodden snow, bare earth and ice, as `LandMesh.GROUNDS` says.

#include "res://surfaces.gdshaderinc"

uniform sampler2D ground : filter_linear, repeat_disable;

// Where something is dug into it, which then has to show.
uniform sampler2D holes : filter_linear, repeat_disable, hint_default_black;
// Craters, as a picture from this corner that is this wide. It is white where the ground is open, and less bright
// where earth has been thrown on it, as `Craters.DIRT` says.
global uniform sampler2D craters : filter_linear, repeat_disable, hint_default_black;
global uniform vec3 craters_from;

const vec3 FRESH = vec3(0.8, 0.83, 0.88);
const vec3 TRAMPLED = vec3(0.7, 0.72, 0.76);
const vec3 SOIL = vec3(0.085, 0.066, 0.05);
const vec3 GROWTH = vec3(0.4, 0.37, 0.31);
const vec3 ICE = vec3(0.16, 0.24, 0.3);

varying vec2 at;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xz;
}

void fragment() {
	vec2 on_craters = (at - craters_from.xy) / craters_from.z;
	bool is_near = on_craters == clamp(on_craters, 0.0, 1.0);
	float shelled = is_near ? texture(craters, on_craters).r : 0.0;
	if (texture(holes, UV).r > 0.5 || shelled > 0.9) {
		discard;
	}
	vec3 lies = texture(ground, UV).rgb;
	lies.r = max(lies.r, min(shelled / 0.8, 1.0));
	float far = length(VERTEX);
	// Across the wind, so that the same photograph isn't seen to repeat.
	vec2 turned = vec2(at.x * 0.6 + at.y * 0.8, at.y * 0.6 - at.x * 0.8);
	float wide = bumps(turned * vec2(0.045, 0.13)) * 0.6 + bumps(turned * vec2(0.16, 0.42)) * 0.4;
	float small = bumps(at * 0.9) * 0.6 + bumps(at * 2.7) * 0.4;

	vec4 shape = shape_of(SNOW, turned / 9.0);
	vec3 color = FRESH * mix(vec3(1.0), color_of(SNOW, turned / 9.0), 0.55);
	vec2 slope = vec2(0.6 * shape.x + 0.8 * shape.y, 0.6 * shape.y - 0.8 * shape.x) * 1.2;
	float rough = 0.75;
	if (fine_detail) {
		float closeness = 1.0 - smoothstep(12.0, 60.0, far);
		vec4 close = shape_of(SNOW, at / 2.3);
		color *= mix(vec3(1.0), color_of(SNOW, at / 2.3), 0.7 * closeness);
		slope += close.xy * 0.9 * closeness;
	}
	color *= 0.9 + 0.16 * wide;

	// Where the photograph is high, what lies below reaches through first.
	float through = smoothstep(0.35, 0.75, lies.b * 0.75 + (small - 0.5) * 0.9);
	if (through > 0.0) {
		vec4 growth = shape_of(ROUGH, at / 2.1);
		color = mix(color, GROWTH * color_of(ROUGH, at / 2.1), through);
		slope = mix(slope, growth.xy * 1.3, through);
		rough = mix(rough, 0.95, through);
	}
	float trodden = smoothstep(0.08, 0.35, lies.r + (small - 0.5) * 0.25);
	if (trodden > 0.0) {
		vec4 steps = shape_of(TRODDEN, at / 1.7);
		vec4 soil = shape_of(EARTH, at / 2.0);
		float bare = smoothstep(0.55, 0.75, lies.r + (small - 0.5) * 0.5 + (soil.a - 0.5) * 0.35);
		vec3 walked = mix(TRAMPLED * mix(vec3(1.0), color_of(TRODDEN, at / 1.7), 0.5), SOIL * color_of(EARTH, at / 2.0), bare);
		color = mix(color, walked, trodden);
		slope = mix(slope, mix(steps.xy * 1.4, soil.xy * 1.4, bare), trodden);
		rough = mix(rough, mix(0.85, soil.z, bare), trodden);
	}
	// The wind sweeps ice bare in places.
	float icy = lies.g * smoothstep(0.5, 0.62, wide * 0.7 + small * 0.3 + 0.08);
	color = mix(color, ICE * (0.8 + 0.5 * small), icy);
	slope *= 1.0 - 0.9 * icy;
	rough = mix(rough, 0.12, icy);

	vec3 up = normalize((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz + vec3(slope.x, 0.0, -slope.y) * 0.5);
	NORMAL = normalize((VIEW_MATRIX * vec4(up, 0.0)).xyz);
	ALBEDO = color;
	ROUGHNESS = rough;
	SPECULAR = mix(0.3, 0.5, icy);
}
