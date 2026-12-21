extends Node

const GameDataScript = preload("res://scripts/core/game_data.gd")
const SaveManagerScript = preload("res://scripts/systems/save_manager.gd")
const CityScript = preload("res://scripts/world/city.gd")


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
	var layers: Array = GameDataScript.appearance_layers()
	if layers.size() < 14:
		push_error("SMOKE_TEST: Character creation needs at least 14 layers")
		get_tree().quit(1)
		return
	var test_hero: Dictionary = GameDataScript.make_hero()
	for layer in layers:
		for option in layer["options"]:
			GameDataScript.apply_appearance(test_hero, str(layer["id"]), option["value"])
	main.hud.show_character_creation(test_hero)
	await get_tree().process_frame
	if main.hud.creation_preview == null or main.hud.creation_controls.size() != layers.size():
		push_error("SMOKE_TEST: Live character preview was not connected")
		get_tree().quit(1)
		return
	var hat_option: OptionButton = main.hud.creation_controls["hat"]
	hat_option.select(1)
	main.hud._on_appearance_selected(1, "hat")
	await get_tree().process_frame
	if str(main.hud.creation_hero.get("equipment", {}).get("hat", "")) != "CAP":
		push_error("SMOKE_TEST: Appearance selection did not update equipment")
		get_tree().quit(1)
		return
	main._start_new_game(main.hud.creation_hero.duplicate(true))
	await get_tree().process_frame
	if main.city.buildings.size() > 25 or main.city.props.size() != CityScript.PROP_LIMIT or main.city.vehicles.size() != CityScript.VEHICLE_LIMIT:
		push_error("SMOKE_TEST: City generation exceeded its performance limits")
		get_tree().quit(1)
		return
	if main.city.blocks.size() != 25 or main.city.trees.size() > CityScript.TREE_LIMIT:
		push_error("SMOKE_TEST: City visual layers were not generated")
		get_tree().quit(1)
		return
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
	if not main.hero.get("equipment", {}).has("knees") or str(main.hero.get("equipment", {}).get("hat", "")) != "CAP":
		push_error("SMOKE_TEST: Save load did not preserve modular appearance")
		get_tree().quit(1)
		return
	print("SMOKE_TEST_OK: scene, creator preview, appearance, city, combat, events, and save/load")
	get_tree().quit(0)
