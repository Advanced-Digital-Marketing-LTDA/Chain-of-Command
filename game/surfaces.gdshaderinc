// What everything is covered with: photographs that art/textures.py has packed into two pictures. They change the
// color that something has from its model, so that one photograph of steel does for every paint.

global uniform sampler2DArray surfaces_color : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
global uniform sampler2DArray surfaces_shape : filter_linear_mipmap_anisotropic, repeat_enable;
// Off on modest computers, which then take fewer samples for each pixel.
global uniform bool fine_detail;

// In the order of art/textures.py.
const float CLOTH = 0.0;
const float STEEL = 1.0;
const float RUST = 2.0;
const float WOOD = 3.0;
const float PLANKS = 4.0;
const float CONCRETE = 5.0;
const float BRICK = 6.0;
const float SNOW = 7.0;
const float TRODDEN = 8.0;
const float EARTH = 9.0;
const float ROUGH = 10.0;
const float PINE_BARK = 11.0;
const float SPRUCE_BARK = 12.0;
const float PLAIN = 13.0;
// The brightest point of a photograph is so many times as light as its middle.
const float LIGHTEST = 2.5;

// How much lighter or darker a surface is here.
vec3 color_of(float surface, vec2 at) {
	return texture(surfaces_color, vec3(at, surface)).rgb * LIGHTEST;
}

// Its slopes to the right and up, how rough it is and how high.
vec4 shape_of(float surface, vec2 at) {
	vec4 shape = texture(surfaces_shape, vec3(at, surface));
	return vec4(shape.rg * 2.0 - 1.0, shape.ba);
}

float hash(vec2 at) {
	vec3 mixed = fract(vec3(at.xyx) * 0.1031);
	mixed += dot(mixed, mixed.yzx + 33.33);
	return fract((mixed.x + mixed.y) * mixed.z);
}

// Random bumps, one for each unit.
float bumps(vec2 at) {
	vec2 cell = floor(at);
	vec2 part = fract(at);
	part = part * part * (3.0 - 2.0 * part);
	return mix(mix(hash(cell), hash(cell + vec2(1.0, 0.0)), part.x), mix(hash(cell + vec2(0.0, 1.0)), hash(cell + vec2(1.0, 1.0)), part.x), part.y);
}
