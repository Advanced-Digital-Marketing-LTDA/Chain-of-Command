shader_type spatial;
render_mode cull_disabled;
// Men who move. Every corner of the mesh has a place for each pose, one row of these pictures each.
// INSTANCE_CUSTOM holds the pose, the speed in metres a second and a number that is different for everyone.

#include "res://surfaces.gdshaderinc"

uniform sampler2D places : filter_nearest, repeat_disable;
uniform sampler2D normals : filter_nearest, repeat_disable;
// How long the war has gone on, so that nobody moves while it is paused.
uniform float seconds = 0.0;

// Where a corner is on a man who stands, and which way it faces then.
varying vec3 worn;
varying vec3 faces;

const int WALKS = 9;
const int RUNS = 17;
const int DIGS = 25;
const float CYCLE = 8.0;
const float STANDS_BELOW = 0.15;
const float RUNS_FROM = 2.1;

void vertex() {
	worn = VERTEX;
	faces = NORMAL;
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
	NORMAL = FRONT_FACING ? NORMAL : -NORMAL;
	vec2 at = (abs(faces.x) > abs(faces.z) ? worn.zy : worn.xy) * 1.8;
	vec3 woven = color_of(CLOTH, at);
	// Creases, and dirt on the legs.
	float creased = bumps(worn.xy * vec2(9.0, 15.0) + worn.z * 7.0);
	float dirt = 1.0 - smoothstep(0.1, 0.75, worn.y + 0.3 * creased);
	ALBEDO = COLOR.rgb * woven * (0.78 + 0.34 * creased) * mix(vec3(1.0), vec3(0.72, 0.67, 0.6), dirt);
	if (fine_detail) {
		vec4 shape = shape_of(CLOTH, at);
		NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(shape.x, shape.y, 0.0, 0.0)).xyz * 0.5);
	}
	ROUGHNESS = 0.92;
	SPECULAR = 0.25;
}
