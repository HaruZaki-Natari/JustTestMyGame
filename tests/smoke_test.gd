extends Node

const GameDataScript = preload("res://scripts/core/game_data.gd")
const SaveManagerScript = preload("res://scripts/systems/save_manager.gd")


func _ready() -> void:
	call_deferred("_run")


func _run() -> void:
	print("SMOKE_TEST_START")
	var packed: PackedScene = load("res://scenes/Main.tscn")
	if packed == null:
		push_error("SMOKE_TEST: Main scene did not load")
		get_tree().quit(1)
		return
	var main = packed.instantiate()
	get_tree().root.add_child(main)
	await get_tree().process_frame
	await get_tree().process_frame
	if main.player == null or main.hud == null or main.city == null:
		push_error("SMOKE_TEST: Scene systems were not initialized")
		get_tree().quit(1)
		return
	main._start_new_game(GameDataScript.make_hero())
	await get_tree().process_frame
	main._finish_tutorial()
	await get_tree().process_frame
	if not main.gameplay_active or main.modal_open:
		push_error("SMOKE_TEST: New game did not enter gameplay")
		get_tree().quit(1)
		return
	main._player_attack()
	main._force_event()
	await get_tree().process_frame
	var snapshot: Dictionary = main._make_save_data()
	if not SaveManagerScript.save_slot(99, snapshot):
		push_error("SMOKE_TEST: Temporary save failed")
		get_tree().quit(1)
		return
	var loaded: Dictionary = SaveManagerScript.load_slot(99)
	if loaded.is_empty() or not loaded.has("hero") or not loaded.has("player_pos"):
		SaveManagerScript.delete_slot(99)
		push_error("SMOKE_TEST: Temporary save did not round-trip")
		get_tree().quit(1)
		return
	main._load_game(99)
	await get_tree().process_frame
	SaveManagerScript.delete_slot(99)
	if not main.gameplay_active or main.player == null:
		push_error("SMOKE_TEST: Save load did not restore gameplay")
		get_tree().quit(1)
		return
	print("SMOKE_TEST_OK: scene, new game, combat, events, and save/load")
	get_tree().quit(0)
