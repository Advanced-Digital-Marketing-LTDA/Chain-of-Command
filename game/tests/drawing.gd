extends SceneTree
## Checks that the real game draws everyone and every tree. Prints PASSED at the end only if every
## check held. Headless Godot doesn't keep the positions of what it draws, so this counts them.

const SAVE := "user://test-drawing.json"
const CROWDS: Dictionary[String, int] = {"Leader": 1, "Finns": 39, "Soviets": 0, "Bunkers": 2, "Ruins": 0, "Tanks": 0, "Wrecks": 0}

var _battlefield: Node3D
var _failed := false


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	var game: Node3D = (load("res://main.tscn") as PackedScene).instantiate()
	game.save_path = SAVE
	game.war = WarSession.start(7, false)
	root.add_child(game)
	_battlefield = game.get_node("Battlefield")
	await process_frame

	for crowd in CROWDS:
		var copies := (_battlefield.get_node(crowd) as MultiMeshInstance3D).multimesh
		_check(copies.instance_count == CROWDS[crowd], "%s: %d are drawn" % [crowd, CROWDS[crowd]])
	_check(_trees_drawn() == game.war.tree_transforms().size(), "every tree is drawn once")
	_check(_battlefield.get_node("Trees").get_child_count() > 1, "trees are split into chunks")

	var corners := WarSession.barbed_wire()
	var whole := WorksMesh.posts(corners, []).size()
	_check(WorksMesh.posts(corners, [0.0]).size() < whole, "flattened barbed wire has fewer posts")
	_check(WorksMesh.strands(corners, [0.0]).size() < WorksMesh.strands(corners, []).size(), "and fewer strands")

	game.save_war()
	var trees_here := _trees_drawn()
	game.war.march(Vector2i(3300, 3300))
	for _step in 2000:
		game.war.set_speed(60)
		game.war.advance(0.25)
	_check(Vector2(game.war.leader_place()).distance_to(Vector2(3300, 3300)) < 10.0, "the platoon marches to a place")
	_battlefield.show_moving(game.war, [] as Array[int])
	_check(_trees_drawn() == game.war.tree_transforms().size() and _trees_drawn() != trees_here, "the trees around it are drawn")
	_check(not (_battlefield._strongpoint as Node3D).visible, "the trench is out of sight")
	game.load_war()
	DirAccess.remove_absolute(SAVE)
	_check(_trees_drawn() == trees_here, "loading brings back the ground of the saved war")

	if not _failed:
		print("PASSED")
	quit(1 if _failed else 0)


func _trees_drawn() -> int:
	var count := 0
	for chunk: MultiMeshInstance3D in _battlefield.get_node("Trees").get_children():
		count += chunk.multimesh.instance_count
	return count


func _check(held: bool, what: String) -> void:
	print("ok: " if held else "FAILED: ", what)
	_failed = _failed or not held
