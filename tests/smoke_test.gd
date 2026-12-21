extends Node

const GameDataScript = preload("res://scripts/core/game_data.gd")
const SaveManagerScript = preload("res://scripts/systems/save_manager.gd")
const CityScript = preload("res://scripts/world/city.gd")
const VehicleScript = preload("res://scripts/world/vehicle.gd")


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
	if main.hud.right_joystick == null or main.hud.context_buttons.size() < 5:
		push_error("SMOKE_TEST: Mobile aim/context controls were not created")
		get_tree().quit(1)
		return
	main.hud.set_context("")
	for button in main.hud.context_buttons.values():
		if button.visible or button.modulate.a != 0.0:
			push_error("SMOKE_TEST: Context buttons must start hidden")
			get_tree().quit(1)
			return
	var ammo_before := int(main.inventory.get("ammo", 0))
	main.player.equip_weapon("PISTOL")
	main.inventory["selected_weapon"] = "PISTOL"
	main.player.action_cooldown = 0.0
	main._on_aim_changed(Vector2(0.5, 0.0))
	await get_tree().process_frame
	main._on_aim_cancelled()
	if int(main.inventory.get("ammo", 0)) != ammo_before:
		push_error("SMOKE_TEST: Deadzone cancellation consumed ammo")
		get_tree().quit(1)
		return
	main.player.action_cooldown = 0.0
	main._on_aim_released(Vector2(1.0, 0.0))
	if int(main.inventory.get("ammo", 0)) != ammo_before - 1:
		push_error("SMOKE_TEST: Right-stick release did not fire exactly once")
		get_tree().quit(1)
		return
	# Exercise the actual joystick signal path, not only the game callbacks.
	var touch_ammo := int(main.inventory.get("ammo", 0))
	var stick = main.hud.right_joystick
	var center: Vector2 = stick.size * 0.5
	var press := InputEventScreenTouch.new()
	press.index = 42
	press.pressed = true
	press.position = center
	stick._gui_input(press)
	var release := InputEventScreenTouch.new()
	release.index = 42
	release.pressed = false
	release.position = center
	stick._gui_input(release)
	if int(main.inventory.get("ammo", 0)) != touch_ammo:
		push_error("SMOKE_TEST: Joystick deadzone touch consumed ammo")
		get_tree().quit(1)
		return
	main.player.action_cooldown = 0.0
	stick._gui_input(press)
	var drag := InputEventScreenDrag.new()
	drag.index = 42
	drag.position = center + Vector2(stick.size.x * 0.30, 0.0)
	stick._gui_input(drag)
	release.position = drag.position
	stick._gui_input(release)
	if int(main.inventory.get("ammo", 0)) != touch_ammo - 1:
		push_error("SMOKE_TEST: Joystick drag/release did not fire")
		get_tree().quit(1)
		return
	for npc in main.npcs:
		if npc.role == "civilian" and (str(npc.weapon.get("id", "")) != "FISTS" or npc.aggressive):
			push_error("SMOKE_TEST: Civilian NPCs must be unarmed and non-aggressive")
			get_tree().quit(1)
			return
	if main.city.buildings.is_empty():
		push_error("SMOKE_TEST: No enterable buildings were generated")
		get_tree().quit(1)
		return
	main._enter_building(0)
	await get_tree().process_frame
	if main.current_building_index != 0 or not main.city.buildings[0]["rect"].has_point(main.player.pos):
		push_error("SMOKE_TEST: Building interior entry failed")
		get_tree().quit(1)
		return
	main._exit_building()
	if main.current_building_index != -1:
		push_error("SMOKE_TEST: Building interior exit failed")
		get_tree().quit(1)
		return
	var ram_building: Dictionary = main.city.buildings[0]
	var old_hp := float(ram_building.get("hp", 100.0))
	var old_destroyed := bool(ram_building.get("destroyed", false))
	ram_building["destroyed"] = false
	ram_building["hp"] = 10.0
	var ram_rect: Rect2 = ram_building["rect"]
	var ram: Dictionary = main.city.ram_wall(Vector2(ram_rect.position.x - 40.0, ram_rect.get_center().y), Vector2(ram_rect.position.x + 10.0, ram_rect.get_center().y), 24.0, 220.0)
	if not bool(ram.get("hit", false)) or not bool(ram.get("destroyed", false)):
		push_error("SMOKE_TEST: Fast ram did not destroy the wall")
		get_tree().quit(1)
		return
	ram_building["hp"] = old_hp
	ram_building["destroyed"] = old_destroyed
	var test_vehicle_data := {"pos": Vector2(600, 600), "hp": 100.0, "max_hp": 100.0, "destroyed": false, "occupied": true, "angle": 0.0}
	var test_vehicle = VehicleScript.new(test_vehicle_data)
	test_vehicle.enter()
	test_vehicle.speed = 220.0
	test_vehicle.drive(0.05, 1.0, 0.0, true)
	test_vehicle.take_damage(10.0)
	if float(test_vehicle_data["hp"]) != 90.0:
		push_error("SMOKE_TEST: Ram vehicle damage was not applied")
		get_tree().quit(1)
		return
	# Drive the real player/vehicle update into a wall and verify the collision
	# remains solid while the ram damages both the wall and the vehicle.
	if main.city.buildings.size() < 2 or main.city.vehicles.is_empty():
		push_error("SMOKE_TEST: Driving ram test needs a building and vehicle")
		get_tree().quit(1)
		return
	var driven_building: Dictionary = main.city.buildings[1]
	driven_building["destroyed"] = false
	driven_building["hp"] = 10.0
	var driven_rect: Rect2 = driven_building["rect"]
	var from_pos := Vector2(driven_rect.position.x - 30.0, driven_rect.get_center().y)
	var driven_data: Dictionary = main.city.vehicles[0]
	driven_data["pos"] = from_pos
	driven_data["angle"] = 0.0
	driven_data["hp"] = 100.0
	driven_data["max_hp"] = 100.0
	driven_data["destroyed"] = false
	driven_data["occupied"] = false
	driven_data["driver"] = ""
	driven_data["autonomous"] = false
	main.current_building_index = -1
	main.current_vehicle = VehicleScript.new(driven_data)
	main.current_vehicle.enter()
	main.city.enter_vehicle(driven_data)
	main.current_vehicle_index = 0
	main.player.pos = from_pos
	main.current_vehicle.speed = 220.0
	main.touch_move = Vector2(0, -1)
	main._update_player(0.05)
	main.touch_move = Vector2.ZERO
	var final_vehicle_pos: Vector2 = driven_data["pos"]
	if final_vehicle_pos.distance_to(from_pos) > 0.1 or not bool(driven_building.get("destroyed", false)):
		push_error("SMOKE_TEST: Driving ram bypassed collision or missed wall damage")
		get_tree().quit(1)
		return
	if float(driven_data["hp"]) >= 100.0 or absf(main.current_vehicle.speed) >= 220.0:
		push_error("SMOKE_TEST: Driving ram did not damage and slow the vehicle")
		get_tree().quit(1)
		return
	main._exit_vehicle()
	main.player.action_cooldown = 0.0
	main._player_attack()
	main._force_event()
	if main.city.vehicles.size() > 16:
		push_error("SMOKE_TEST: Event vehicle cap was exceeded")
		get_tree().quit(1)
		return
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
