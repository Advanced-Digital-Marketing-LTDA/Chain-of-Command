// Everything that art/models.py makes. The alpha of a corner's color says which surface it is, and its place on the
// photograph is given in metres.

#include "res://surfaces.gdshaderinc"

varying flat float surface;
varying vec3 stands;

// How many metres each photograph shows.
float shows(float kind) {
	if (kind == BRICK) return 1.6;
	if (kind == CLOTH) return 0.5;
	if (kind == SNOW) return 2.5;
	if (kind == STEEL || kind == RUST) return 1.4;
	return 1.1;
}

void vertex() {
	surface = floor(COLOR.a * 15.0 + 0.5);
	stands = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 at = UV / shows(surface);
	vec3 color = COLOR.rgb * color_of(surface, at);
	vec4 shape = shape_of(surface, at);
	vec3 bump = normalize(vec3(shape.xy * 1.3, 1.0));
	vec3 normal = normalize(TANGENT * bump.x + BINORMAL * bump.y + NORMAL * bump.z);
	float up = (INV_VIEW_MATRIX * vec4(normal, 0.0)).y;
	float rough = shape.z;
	float metal = 0.0;
	if (surface == STEEL) {
		rough = mix(0.45, 0.75, rough);
		// Mud and frost have dulled it in spots.
		float dull = bumps(stands.xz * 2.3 + stands.y * 3.1);
		color *= 0.75 + 0.4 * dull;
		rough = mix(rough, 0.95, dull * 0.5);
	}
	if (surface != SNOW) {
		// A dusting that lies deepest in what is low.
		float dusted = smoothstep(0.55, 1.0, up + 0.35 * bumps(stands.xz * 5.0) - 0.45 * shape.a);
		// Men who walk or dig there tread it into the earth.
		dusted *= surface == EARTH ? 0.3 : 0.75;
		color = mix(color, vec3(0.8, 0.84, 0.9), dusted);
		rough = mix(rough, 0.9, dusted);
	}
	ALBEDO = color;
	NORMAL = normal;
	ROUGHNESS = rough;
	METALLIC = metal;
	SPECULAR = surface == SNOW ? 0.3 : 0.4;
}
