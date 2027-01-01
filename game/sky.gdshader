shader_type sky;
render_mode use_quarter_res_pass;
// A winter sky: pale at the horizon, with thin clouds, the low sun by day and stars by night.

uniform vec3 above : source_color;
uniform vec3 horizon : source_color;
uniform vec3 glow : source_color;
// 1 in daylight and 0 at night.
uniform float day = 1.0;
// How much of the sky is covered, from 0 to 1.
uniform float cover = 0.3;
uniform sampler2D clouds : filter_linear_mipmap, repeat_enable;

float star(vec3 way) {
	vec3 cell = floor(way * 160.0);
	float chance = fract(sin(dot(cell, vec3(12.99, 78.23, 37.72))) * 43758.55);
	float away = length(fract(way * 160.0) - 0.5);
	return step(0.9965, chance) * smoothstep(0.45, 0.05, away) * (0.3 + 0.7 * fract(chance * 917.0));
}

void sky() {
	float high = max(EYEDIR.y, 0.0);
	// Under a whole cover of clouds it is the same everywhere.
	float open = 1.0 - cover * cover;
	vec3 color = mix(horizon, above, pow(high, 0.45) * open);
	float to_light = max(dot(EYEDIR, LIGHT0_DIRECTION), 0.0);
	color += glow * (pow(to_light, 6.0) * 0.28 + pow(to_light, 60.0) * 0.4) * (1.0 - 0.6 * high) * open;
	if (AT_QUARTER_RES_PASS) {
		vec2 at = EYEDIR.xz / (high + 0.12) * 0.09;
		float thick = texture(clouds, at).r * 0.6 + texture(clouds, at * 2.7 + 0.3).r * 0.4;
		COLOR = vec3(thick);
	} else {
		// A clear sky has hardly any clouds, and a covered one has no gaps.
		float from = mix(0.62, -0.1, cover);
		float thick = smoothstep(from, from + 0.36, QUARTER_RES_COLOR.r) * smoothstep(0.02, 0.22, high) * mix(0.7, 0.97, cover);
		color += vec3(star(EYEDIR)) * (1.0 - day) * (1.0 - thick) * smoothstep(0.05, 0.3, high);
		float disc = smoothstep(0.99975, 0.9999, to_light);
		color = mix(color, glow * 3.0, disc * (1.0 - 0.8 * thick) * open);
		vec3 cloud = mix(horizon, glow, (0.25 + 0.4 * pow(to_light, 3.0) * day) * open);
		COLOR = mix(color, cloud, thick);
	}
}
