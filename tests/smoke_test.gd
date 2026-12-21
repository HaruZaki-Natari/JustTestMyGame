extends SceneTree

const GameDataScript = preload("res://scripts/core/game_data.gd")
const SaveManagerScript = preload("res://scripts/systems/save_manager.gd")


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var packed: PackedScene = load("res://scenes/Main.tscn")
	if packed == null:
		push_error("SMOKE_TEST: Main scene did not load")
		quit(1)
		return
	var main = packed.instantiate()
	root.add_child(main)
	await process_frame
	await process_frame
	if main.player == null or main.hud == null or main.city == null:
		push_error("SMOKE_TEST: Scene systems were not initialized")
		quit(1)
		return
	main._start_new_game(GameDataScript.make_hero())
	await process_frame
	main._finish_tutorial()
	await process_frame
	if not main.gameplay_active or main.modal_open:
		push_error("SMOKE_TEST: New game did not enter gameplay")
		quit(1)
		return
	main._player_attack()
	main._force_event()
	await process_frame
	var snapshot: Dictionary = main._make_save_data()
	if not SaveManagerScript.save_slot(99, snapshot):
		push_error("SMOKE_TEST: Temporary save failed")
		quit(1)
		return
	var loaded: Dictionary = SaveManagerScript.load_slot(99)
	if loaded.is_empty() or not loaded.has("hero") or not loaded.has("player_pos"):
		SaveManagerScript.delete_slot(99)
		push_error("SMOKE_TEST: Temporary save did not round-trip")
		quit(1)
		return
	main._load_game(99)
	await process_frame
	SaveManagerScript.delete_slot(99)
	if not main.gameplay_active or main.player == null:
		push_error("SMOKE_TEST: Save load did not restore gameplay")
		quit(1)
		return
	print("SMOKE_TEST_OK: scene, new game, combat, events, and save/load")
	quit(0)
