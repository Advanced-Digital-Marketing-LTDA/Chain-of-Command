shader_type spatial;
// What is in the player's hands: seen from so close that its photographs are smaller, and without snow on it.
#include "res://surfaces.gdshaderinc"

// How many metres each photograph shows.
const float SHOWS = 0.9;
const float CLOTH_SHOWS = 0.26;

varying flat float surface;

void vertex() {
	surface = floor(COLOR.a * 15.0 + 0.5);
}

void fragment() {
	bool is_cloth = surface == CLOTH;
	vec2 at = UV / (is_cloth ? CLOTH_SHOWS : SHOWS);
	vec4 shape = shape_of(surface, at);
	// Wool hides half of its weave under its fluff.
	vec3 color = mix(vec3(1.0), color_of(surface, at), is_cloth ? 0.5 : 1.0);
	vec3 bump = normalize(vec3(shape.xy * (is_cloth ? 0.8 : 0.6), 1.0));
	ALBEDO = COLOR.rgb * color;
	NORMAL = normalize(TANGENT * bump.x + BINORMAL * bump.y + NORMAL * bump.z);
	// Steel is oiled, and wood is varnished.
	ROUGHNESS = surface == STEEL ? mix(0.3, 0.6, shape.z) : is_cloth ? 0.95 : 0.55;
	SPECULAR = 0.4;
}
