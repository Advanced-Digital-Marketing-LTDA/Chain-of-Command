shader_type spatial;
render_mode cull_disabled;
// Men who move. Every corner of the mesh has a place for each pose, one row of these pictures each.
// INSTANCE_CUSTOM holds the pose, the speed in metres a second and a number that is different for everyone.

uniform sampler2D places : filter_nearest, repeat_disable;
uniform sampler2D normals : filter_nearest, repeat_disable;
// How long the war has gone on, so that nobody moves while it is paused.
uniform float seconds = 0.0;

const int WALKS = 9;
const int RUNS = 17;
const int DIGS = 25;
const float CYCLE = 8.0;
const float STANDS_BELOW = 0.15;
const float RUNS_FROM = 2.1;

void vertex() {
	int row = int(INSTANCE_CUSTOM.x + 0.5);
	float speed = INSTANCE_CUSTOM.y;
	float who = INSTANCE_CUSTOM.z;
	int next = row;
	float part = 0.0;
	if (row == DIGS) {
		// A spadeful takes three and a half seconds, and everyone digs in his own time.
		float at = fract(seconds * (0.26 + 0.06 * who) + who) * CYCLE;
		row = DIGS + int(at);
		next = DIGS + (int(at) + 1) % int(CYCLE);
		part = smoothstep(0.0, 1.0, fract(at));
	} else if (speed > STANDS_BELOW) {
		bool runs = speed > RUNS_FROM;
		float strides = seconds * (runs ? 1.45 : 0.95) + who;
		float at = fract(strides) * CYCLE;
		int first = runs ? RUNS : WALKS;
		row = first + int(at);
		next = first + (int(at) + 1) % int(CYCLE);
		part = fract(at);
	}
	vec3 place = mix(texelFetch(places, ivec2(VERTEX_ID, row), 0).xyz, texelFetch(places, ivec2(VERTEX_ID, next), 0).xyz, part);
	// Nobody is exactly as tall as the next man, or as clean.
	VERTEX = place * (0.96 + 0.07 * fract(who * 7.31));
	NORMAL = normalize(mix(texelFetch(normals, ivec2(VERTEX_ID, row), 0).xyz, texelFetch(normals, ivec2(VERTEX_ID, next), 0).xyz, part));
	COLOR.rgb *= 0.9 + 0.16 * fract(who * 3.77);
}

void fragment() {
	ALBEDO = COLOR.rgb;
	ROUGHNESS = 0.95;
	SPECULAR = 0.25;
	NORMAL = FRONT_FACING ? NORMAL : -NORMAL;
}
