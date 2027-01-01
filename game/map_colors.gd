class_name MapColors
## The colors of the ground on every map. Players who can't tell red from green can choose others, which
## differ in how light and how blue or yellow they are.

const CHOICES := "user://settings.cfg"
## In the order in which the pictures of the Isthmus take them. Railways and the edges of paved roads have a
## dark and a light part, and there is nothing beyond the Isthmus.
const USUAL: Dictionary[String, Color] = {
	"woods": Color(0.66, 0.74, 0.67), "open": Color(0.93, 0.93, 0.89), "swamp": Color(0.76, 0.75, 0.62),
	"village": Color(0.9, 0.78, 0.66), "nothing": Color(0.12, 0.155, 0.215), "road": Color(0.55, 0.4, 0.27),
	"paved": Color(0.98, 0.6, 0.2), "dark": Color(0.16, 0.15, 0.16), "light": Color(1.0, 1.0, 1.0),
	"river": Color(0.42, 0.63, 0.8), "trench": Color(0.08, 0.22, 0.5), "border": Color(0.72, 0.16, 0.2),
}
const FOR_COLOR_BLIND: Dictionary[String, Color] = {
	"woods": Color(0.55, 0.66, 0.62), "swamp": Color(0.9, 0.81, 0.45), "village": Color(0.62, 0.42, 0.36),
	"road": Color(0.3, 0.21, 0.16), "border": Color(0.78, 0.1, 0.45),
}
## Water that is open, that bears men and that bears tanks.
const WATERS: Array[Color] = [Color(0.3, 0.5, 0.72), Color(0.5, 0.71, 0.89), Color(0.72, 0.86, 0.97)]
## The group of every map that uses these colors.
const MAPS := &"maps"

static var is_for_color_blind := false


static func of(what: String) -> Color:
	return FOR_COLOR_BLIND[what] if is_for_color_blind and what in FOR_COLOR_BLIND else USUAL[what]


static func all() -> PackedColorArray:
	return PackedColorArray(USUAL.keys().map(of))


## What the player chose, also in an earlier game.
static func remember() -> void:
	var choices := ConfigFile.new()
	if choices.load(CHOICES) == OK:
		is_for_color_blind = choices.get_value("maps", "for_color_blind")


static func choose(for_color_blind: bool, tree: SceneTree) -> void:
	is_for_color_blind = for_color_blind
	var choices := ConfigFile.new()
	choices.set_value("maps", "for_color_blind", for_color_blind)
	choices.save(CHOICES)
	tree.call_group(MAPS, "queue_redraw")
