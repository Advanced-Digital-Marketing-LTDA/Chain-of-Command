class_name NoiseShapes
## Random shapes that are made when the game starts, for snow, clouds and smoke.


## `coarse` is how many bumps there are from one side of it to the other.
static func texture(size: int, coarse: float, as_slopes: bool) -> NoiseTexture2D:
	var noise := FastNoiseLite.new()
	noise.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	noise.frequency = coarse / size
	noise.fractal_octaves = 4
	var texture_ := NoiseTexture2D.new()
	texture_.width = size
	texture_.height = size
	texture_.seamless = true
	texture_.generate_mipmaps = true
	texture_.as_normal_map = as_slopes
	texture_.bump_strength = 6.0
	texture_.noise = noise
	return texture_
