extends Node2D

const GameDataScript = preload("res://scripts/core/game_data.gd")
const ActorScript = preload("res://scripts/actors/actor.gd")
const CityScript = preload("res://scripts/world/city.gd")
const VehicleScript = preload("res://scripts/world/vehicle.gd")
const FxManagerScript = preload("res://scripts/fx/fx_manager.gd")
const EventManagerScript = preload("res://scripts/systems/event_manager.gd")
const WeatherScript = preload("res://scripts/systems/weather.gd")
const DialogueScript = preload("res://scripts/systems/dialogue.gd")
const InventoryScript = preload("res://scripts/systems/inventory.gd")
const ProgressionScript = preload("res://scripts/systems/progression.gd")
const SaveManagerScript = preload("res://scripts/systems/save_manager.gd")
const CombatManagerScript = preload("res://scripts/systems/combat_manager.gd")
const LootManagerScript = preload("res://scripts/systems/loot_manager.gd")
const TutorialScript = preload("res://scripts/systems/tutorial.gd")
const AudioScript = preload("res://scripts/systems/audio_manager.gd")

const INTERACTION_RADIUS: float = 100.0
const AIM_DEADZONE: float = 0.18

var city
var player
var npcs: Array = []
var fx
var events
var weather
var dialogue
var combat
var loot
var tutorial
var audio
var camera: Camera2D
var hud
var hero: Dictionary = {}
var inventory: Dictionary = {}
var gameplay_active: bool = false
var paused: bool = false
var modal_open: bool = true
var current_screen: String = "main_menu"
var touch_move: Vector2 = Vector2.ZERO
var touch_aim: Vector2 = Vector2.ZERO
var aim_active: bool = false
var aim_direction: Vector2 = Vector2.RIGHT
var touch_throttle: bool = false
var touch_brake: bool = false
var touch_drift: bool = false
var current_building_index: int = -1
var context_action: String = ""
var context_label: String = ""
var secondary_context_action: String = ""
var secondary_context_label: String = ""
var autosave_timer: float = 0.0
var hud_timer: float = 0.0
var game_time: float = 0.0
var heat: float = 0.0
var wanted: int = 0
var crime_cooldown: float = 0.0
var reputation: Dictionary = {"Civilians": 0, "Gang": 0, "Police": 0}
var quest_state: Dictionary = {}
var current_vehicle = null
var current_vehicle_index: int = -1
var current_dialogue_npc = null
var tutorial_return_to_menu: bool = false
var inventory_return_action: String = "resume"
var character_return_action: String = "pause"
var world_seed: int = 7331
var rng := RandomNumberGenerator.new()


func _ready() -> void:
	rng.randomize()
	camera = $Camera2D
	hud = $HUDLayer/HUD
	city = CityScript.new()
	city.generate(world_seed)
	fx = FxManagerScript.new()
	events = EventManagerScript.new()
	weather = WeatherScript.new()
	dialogue = DialogueScript.new()
	combat = CombatManagerScript.new()
	loot = LootManagerScript.new()
	tutorial = TutorialScript.new()
	inventory = InventoryScript.make_inventory()
	hero = GameDataScript.make_hero()
	player = ActorScript.new(hero, Vector2(600, 600))
	hero = player.hero
	player.team = "player"
	audio = AudioScript.new()
	add_child(audio)
	hud.action_requested.connect(_on_action_requested)
	hud.movement_changed.connect(_on_movement_changed)
	hud.aim_changed.connect(_on_aim_changed)
	hud.aim_released.connect(_on_aim_released)
	hud.aim_cancelled.connect(_on_aim_cancelled)
	hud.hold_action_requested.connect(_on_hold_action)
	hud.menu_requested.connect(_on_menu_requested)
	camera.limit_left = 0
	camera.limit_top = 0
	camera.limit_right = int(city.world_size)
	camera.limit_bottom = int(city.world_size)
	camera.position = player.pos
	_spawn_ambient_npcs(6)
	_spawn_initial_loot()
	hud.show_main_menu(SaveManagerScript.has_slot(0))
	queue_redraw()


func _process(delta: float) -> void:
	if not gameplay_active or paused or modal_open:
		if hud != null and hud.minimap != null:
			hud.minimap.queue_redraw()
		queue_redraw()
		return
	var dt := minf(delta, 0.05)
	if fx.hitstop > 0.0:
		fx.update_fx(dt)
		_update_camera()
		queue_redraw()
		return
	game_time += dt
	weather.update_weather(dt)
	_update_player(dt)
	_update_ambient_vehicles(dt)
	_update_npcs(dt)
	_update_combat(dt)
	_update_events(dt)
	_update_pickups(dt)
	fx.update_fx(dt)
	_update_heat(dt)
	_update_buffs(dt)
	_update_context()
	autosave_timer += dt
	if autosave_timer >= 30.0:
		autosave_timer = 0.0
		_save_game(0, false)
	hud_timer += dt
	if hud_timer >= 0.10:
		hud_timer = 0.0
		_update_hud()
	_update_camera()
	queue_redraw()


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey:
		var key_event := event as InputEventKey
		if not key_event.pressed or key_event.echo:
			return
		match key_event.keycode:
			KEY_ESCAPE:
				if gameplay_active:
					if paused and current_screen == "pause":
						_resume()
					elif not modal_open:
						_pause()
			KEY_SPACE:
				_on_action_requested("attack")
			KEY_Q:
				_on_action_requested("throw")
			KEY_E:
				_on_action_requested("use")
			KEY_V:
				_on_action_requested("vehicle")
			KEY_I:
				_on_action_requested("inventory")
			KEY_F:
				_on_action_requested("event")
			KEY_R:
				_on_action_requested("reload")
			KEY_X:
				_on_action_requested("switch")
			KEY_SHIFT:
				_on_action_requested("dodge")
			KEY_ENTER:
				_on_action_requested("interact")
	elif event is InputEventMouseMotion and gameplay_active and not modal_open:
		var direction: Vector2 = get_global_mouse_position() - player.pos
		if direction.length_squared() > 1.0:
			player.facing = direction.normalized()
	elif event is InputEventMouseButton:
		var mouse_event := event as InputEventMouseButton
		if mouse_event.pressed and mouse_event.button_index == MOUSE_BUTTON_LEFT and gameplay_active and not modal_open:
			_player_attack()


func _on_movement_changed(value: Vector2) -> void:
	touch_move = value


func _on_aim_changed(value: Vector2) -> void:
	if not gameplay_active or paused or modal_open or current_vehicle != null:
		return
	touch_aim = value
	aim_active = value.length() >= AIM_DEADZONE
	if aim_active:
		aim_direction = value.normalized()
		player.facing = aim_direction
	queue_redraw()


func _on_aim_released(value: Vector2) -> void:
	if value.length() < AIM_DEADZONE:
		_on_aim_cancelled()
		return
	touch_aim = Vector2.ZERO
	aim_active = false
	if gameplay_active and not paused and not modal_open and current_vehicle == null:
		aim_direction = value.normalized()
		player.facing = aim_direction
		_player_attack()
	queue_redraw()
	_update_hud()


func _on_aim_cancelled() -> void:
	touch_aim = Vector2.ZERO
	aim_active = false
	queue_redraw()
	if hud != null:
		_update_hud()


func _on_hold_action(action: String, pressed: bool) -> void:
	match action:
		"throttle": touch_throttle = pressed
		"brake": touch_brake = pressed
		"drift": touch_drift = pressed


func _on_action_requested(action: String) -> void:
	if not gameplay_active or paused or modal_open:
		return
	match action:
		"attack": _player_attack()
		"throw": _throw_selected()
		"use", "interact": _interact()
		"vehicle": _toggle_vehicle()
		"pickup": _pickup_nearest_prop()
		"craft": _open_inventory(false)
		"repair": _repair_nearby_vehicle()
		"building": _enter_nearest_building()
		"exit_building": _exit_building()
		"exit_vehicle": _exit_vehicle()
		"repair_vehicle": _repair_current_vehicle()
		"reload": _reload_weapon()
		"switch": _switch_weapon()
		"dodge": _dodge()
		"inventory": _open_inventory(false)
		"event": _force_event()
		"pause": _pause()


func _on_menu_requested(action: String, value: Variant) -> void:
	match action:
		"new_game": hud.show_character_creation(GameDataScript.make_hero())
		"start_game": _start_new_game(value)
		"continue_game": _load_game(0)
		"load_menu": _show_load_menu()
		"save_menu": _show_save_menu()
		"main_menu": _show_main_menu()
		"resume": _resume()
		"pause": _pause()
		"inventory": _open_inventory(current_screen == "pause")
		"close_inventory": _close_inventory()
		"character": _open_character(current_screen == "pause")
		"close_character": _close_character()
		"train_stat":
			if ProgressionScript.train_with_point(hero, str(value)):
				hud.show_toast(str(value) + " trained.")
				hud.show_character(hero)
			else:
				hud.show_toast("No skill point available.")
		"apply_perk":
			if ProgressionScript.apply_perk(hero, str(value)):
				hud.show_toast(str(value) + " applied.")
				hud.show_character(hero)
			else:
				hud.show_toast("No perk point available.")
		"equip_weapon":
			if InventoryScript.equip_weapon(inventory, str(value)):
				player.equip_weapon(str(value))
				hud.show_inventory(inventory, hero)
		"use_item":
			var result: Dictionary = InventoryScript.use_item(inventory, int(value), hero)
			hud.show_toast(str(result.get("message", "Item used.")))
			hud.show_inventory(inventory, hero)
		"craft":
			var result: Dictionary = InventoryScript.craft_recipe(inventory, hero, str(value))
			hud.show_toast(str(result.get("message", "Crafting failed.")))
			hud.show_inventory(inventory, hero)
		"save_slot":
			_save_game(int(value), true)
			_show_save_menu()
		"load_slot": _load_game(int(value))
		"tutorial": _start_tutorial()
		"tutorial_next": _advance_tutorial()
		"tutorial_skip": _finish_tutorial()
		"dialogue_choice": _handle_dialogue_choice(int(value))
		"respawn": _respawn()
		"sound":
			var muted: bool = audio.toggle_mute()
			hud.set_sound_muted(muted)
			hud.show_toast("Sound " + ("off" if muted else "on") + ".")
			_refresh_sound_menu()
		"quit": get_tree().quit()


func _start_new_game(hero_data: Dictionary) -> void:
	if typeof(hero_data) != TYPE_DICTIONARY:
		hero_data = GameDataScript.make_hero()
	world_seed = rng.randi_range(7000, 9999)
	city.generate(world_seed)
	fx.clear()
	combat.clear()
	loot.clear()
	events.clear()
	npcs.clear()
	weather = WeatherScript.new()
	dialogue = DialogueScript.new()
	tutorial = TutorialScript.new()
	inventory = InventoryScript.make_inventory()
	InventoryScript.add_weapon(inventory, GameDataScript.weapon_by_id("BAT"), hero_data)
	InventoryScript.add_weapon(inventory, GameDataScript.weapon_by_id("PISTOL"), hero_data)
	for item_id in ["SCRAP", "NAILS", "FOOD", "MEDKIT"]:
		InventoryScript.add_item(inventory, GameDataScript.item_by_id(item_id), hero_data)
	InventoryScript.equip_weapon(inventory, "BAT")
	hero = hero_data.duplicate(true)
	var spawn: Vector2 = city.find_open_point(Vector2(600, 600), 20.0)
	player = ActorScript.new(hero, spawn)
	hero = player.hero
	player.team = "player"
	player.equip_weapon("BAT")
	heat = 0.0
	wanted = 0
	crime_cooldown = 0.0
	reputation = {"Civilians": 0, "Gang": 0, "Police": 0}
	quest_state = {}
	game_time = 0.0
	autosave_timer = 0.0
	current_vehicle = null
	current_vehicle_index = -1
	current_building_index = -1
	touch_throttle = false
	touch_brake = false
	touch_drift = false
	_spawn_ambient_npcs(8)
	_spawn_initial_loot()
	gameplay_active = true
	paused = false
	modal_open = true
	current_screen = "tutorial"
	tutorial_return_to_menu = false
	hud.show_game_hud()
	hud.show_tutorial(tutorial.current_step())
	_update_camera()
	_update_hud()


func _show_main_menu() -> void:
	if gameplay_active and not paused:
		_save_game(0, false)
	gameplay_active = false
	paused = false
	modal_open = true
	current_screen = "main_menu"
	touch_move = Vector2.ZERO
	touch_aim = Vector2.ZERO
	aim_active = false
	touch_throttle = false
	touch_brake = false
	touch_drift = false
	if current_vehicle != null:
		_exit_vehicle()
	hud.show_main_menu(SaveManagerScript.has_slot(0))


func _pause() -> void:
	if not gameplay_active:
		return
	paused = true
	modal_open = true
	current_screen = "pause"
	touch_move = Vector2.ZERO
	touch_aim = Vector2.ZERO
	aim_active = false
	touch_throttle = false
	touch_brake = false
	touch_drift = false
	_save_game(0, false)
	hud.show_pause()


func _resume() -> void:
	if not gameplay_active:
		_show_main_menu()
		return
	paused = false
	modal_open = false
	current_screen = "gameplay"
	hud.show_game_hud()
	_update_context()
	_update_hud()


func _open_inventory(from_pause: bool) -> void:
	if not gameplay_active:
		return
	inventory_return_action = "pause" if from_pause else "resume"
	paused = true
	modal_open = true
	current_screen = "inventory"
	hud.show_inventory(inventory, hero)


func _close_inventory() -> void:
	if inventory_return_action == "pause":
		_pause()
	else:
		_resume()


func _open_character(from_pause: bool) -> void:
	if not gameplay_active:
		return
	character_return_action = "pause" if from_pause else "resume"
	paused = true
	modal_open = true
	current_screen = "character"
	hud.show_character(hero)


func _close_character() -> void:
	if character_return_action == "pause":
		_pause()
	else:
		_resume()


func _show_save_menu() -> void:
	if not gameplay_active:
		_show_main_menu()
		return
	hud.save_return_action = "pause"
	current_screen = "save_menu"
	paused = true
	modal_open = true
	hud.show_saves(SaveManagerScript.list_slots(), "save")


func _show_load_menu() -> void:
	hud.save_return_action = "main_menu" if not gameplay_active or current_screen == "main_menu" else "pause"
	current_screen = "load_menu"
	paused = true
	modal_open = true
	hud.show_saves(SaveManagerScript.list_slots(), "load")


func _refresh_sound_menu() -> void:
	match current_screen:
		"main_menu": hud.show_main_menu(SaveManagerScript.has_slot(0))
		"pause": hud.show_pause()
		"inventory": hud.show_inventory(inventory, hero)
		"character": hud.show_character(hero)


func _start_tutorial() -> void:
	tutorial = TutorialScript.new()
	tutorial_return_to_menu = not gameplay_active or current_screen == "main_menu"
	paused = true
	modal_open = true
	current_screen = "tutorial"
	hud.show_tutorial(tutorial.current_step())


func _advance_tutorial() -> void:
	if tutorial.advance():
		_finish_tutorial()
	else:
		hud.show_tutorial(tutorial.current_step())


func _finish_tutorial() -> void:
	tutorial.skip()
	if tutorial_return_to_menu or not gameplay_active:
		_show_main_menu()
	elif paused:
		_pause()
	else:
		_resume()


func _update_player(delta: float) -> void:
	var keyboard := Vector2.ZERO
	if Input.is_key_pressed(KEY_A) or Input.is_key_pressed(KEY_LEFT):
		keyboard.x -= 1.0
	if Input.is_key_pressed(KEY_D) or Input.is_key_pressed(KEY_RIGHT):
		keyboard.x += 1.0
	if Input.is_key_pressed(KEY_W) or Input.is_key_pressed(KEY_UP):
		keyboard.y -= 1.0
	if Input.is_key_pressed(KEY_S) or Input.is_key_pressed(KEY_DOWN):
		keyboard.y += 1.0
	var move := (keyboard + touch_move).limit_length(1.0)
	player.wanted = wanted
	player.reputation = reputation
	player.hero["speed"] = 150.0 * ProgressionScript.speed_multiplier(hero)
	if current_building_index >= 0:
		if current_building_index >= city.buildings.size() or bool(city.buildings[current_building_index].get("destroyed", false)):
			_exit_building()
			return
		var inside_old: Vector2 = player.pos
		player.update_actor(delta, move)
		var inside_motion: Vector2 = player.pos - inside_old
		player.pos = city.move_with_interior_collision(city.buildings[current_building_index], inside_old, inside_motion, 12.0)
		return
	if current_vehicle != null:
		if bool(current_vehicle.data.get("destroyed", false)):
			_exit_vehicle()
			return
		var throttle := -move.y
		var steering := move.x
		if touch_throttle:
			throttle = 1.0
		if touch_brake:
			current_vehicle.apply_brake(delta)
			throttle = 0.0
			steering *= 0.45
		var drifting := touch_drift or Input.is_key_pressed(KEY_SHIFT)
		var motion: Vector2 = current_vehicle.drive(delta, throttle, steering, drifting)
		var old_pos: Vector2 = current_vehicle.data["pos"]
		var desired_pos: Vector2 = old_pos + motion
		var new_pos: Vector2 = city.move_with_collision(old_pos, motion, 24.0)
		var blocked := new_pos.distance_to(desired_pos) > 1.0
		var impact_speed := absf(current_vehicle.speed)
		if blocked and impact_speed >= 170.0:
			var ram: Dictionary = city.ram_wall(old_pos, desired_pos, 24.0, impact_speed)
			if not ram.is_empty():
				current_vehicle.take_damage(clampf(impact_speed * 0.07, 4.0, 22.0))
				current_vehicle.speed *= 0.30
				fx.spawn_burst(new_pos, Color(1.0, 0.65, 0.20), 12, 150.0)
				fx.spawn_shockwave(new_pos, Color(1.0, 0.45, 0.16), 48.0)
				fx.shake(7.0)
				audio.play_sound("explosion")
				_add_heat(0.8)
				if bool(ram.get("destroyed", false)):
					_spawn_drops([{"pos": ram["pos"], "kind": "building", "rarity": "Uncommon"}])
					hud.show_toast("Wall smashed! Vehicle damaged and slowed.")
				else:
					hud.show_toast("Wall damaged! Slow down to repair the vehicle.")
			else:
				current_vehicle.take_damage(8.0 * delta)
				current_vehicle.speed = 0.0
		elif blocked:
			current_vehicle.take_damage(10.0 * delta)
			current_vehicle.speed = 0.0
			fx.spawn_burst(new_pos, Color(1.0, 0.65, 0.20), 3, 60.0)
		current_vehicle.data["pos"] = new_pos
		current_vehicle.data["angle"] = current_vehicle.heading
		current_vehicle.data["speed"] = current_vehicle.speed
		player.pos = new_pos
		player.facing = Vector2.RIGHT.rotated(current_vehicle.heading)
		player.update_actor(delta, Vector2.ZERO)
		player.state = "drive"
	else:
		var old_pos: Vector2 = player.pos
		player.update_actor(delta, move)
		var desired: Vector2 = player.pos - old_pos
		player.pos = city.move_with_collision(old_pos, desired, 12.0)
		player.pos.x = clampf(player.pos.x, 25.0, city.world_size - 25.0)
		player.pos.y = clampf(player.pos.y, 25.0, city.world_size - 25.0)


func _update_ambient_vehicles(_delta: float) -> void:
	city.update_ambient_vehicles(_delta)


func _spawn_ambient_npcs(count: int) -> void:
	for i in range(count):
		if npcs.size() >= EventManagerScript.MAX_ACTIVE_NPCS:
			return
		var roll := rng.randf()
		var role := "civilian"
		var team := "civilian"
		if roll > 0.91:
			role = "guard"
			team = "gang" if rng.randf() < 0.55 else "police"
		elif roll > 0.80:
			role = "rioter"
			team = "gang"
		var pos: Vector2 = city.random_spawn_point(player.pos, 260.0, 700.0)
		pos = city.find_open_point(pos, 18.0)
		_spawn_npc(role, team, pos)


func _spawn_npc(role: String, team: String, pos: Vector2, event_id: String = "") -> void:
	if npcs.size() >= EventManagerScript.MAX_ACTIVE_NPCS:
		return
	var npc = ActorScript.new()
	npc.setup_npc(role, pos, team)
	npc.event_id = event_id
	npc.aggressive = not event_id.is_empty() and role != "civilian"
	npcs.append(npc)


func _update_npcs(delta: float) -> void:
	for i in range(npcs.size() - 1, -1, -1):
		var npc = npcs[i]
		npc.wanted = wanted
		npc.reputation = reputation
		if npc.dead:
			npc.update_actor(delta)
			if npc.dead_time > 5.0:
				npcs.remove_at(i)
			continue
		var to_player: Vector2 = player.pos - npc.pos
		var distance := to_player.length()
		var reaction: String = npc.npc_reaction()
		var move := Vector2.ZERO
		var fight_target = _nearest_opposing_npc(npc, 260.0)
		if fight_target != null and npc.role != "civilian" and (npc.aggressive or not npc.event_id.is_empty()):
			var to_target: Vector2 = fight_target.pos - npc.pos
			if to_target.length() > 48.0:
				move = to_target.normalized()
			elif npc.action_cooldown <= 0.0:
				npc.attack_time = 0.18
				npc.action_cooldown = 0.85
				_damage_npc(fight_target, float(npc.hero.get("damage", 8.0)), npc.pos, false)
		elif reaction == "HOSTILE" and distance < 500.0:
			if distance > 48.0:
				move = to_player.normalized()
			elif npc.action_cooldown <= 0.0:
				npc.attack_time = 0.18
				npc.action_cooldown = 0.85
				_damage_player(float(npc.hero.get("damage", 8.0)), npc.pos)
		elif reaction == "FLEE" and distance < 280.0:
			move = -to_player.normalized()
		else:
			npc.ai_timer -= delta
			if npc.ai_timer <= 0.0:
				npc.ai_timer = rng.randf_range(2.0, 5.0)
				if npc.role == "civilian" and rng.randf() < 0.24:
					var civilian_poses: Array = ["talk", "wave", "sit", "idle"]
					npc.play_pose(str(civilian_poses[rng.randi() % civilian_poses.size()]), rng.randf_range(0.8, 1.8))
				else:
					var wander: Vector2 = npc.pos + Vector2(rng.randf_range(-160.0, 160.0), rng.randf_range(-160.0, 160.0))
					npc.wander_target = city.find_open_point(wander, 16.0)
			if npc.pos.distance_to(npc.wander_target) > 20.0 and npc.pose_timer <= 0.0:
				move = (npc.wander_target - npc.pos).normalized() * 0.45
		var old_pos: Vector2 = npc.pos
		npc.update_actor(delta, move)
		npc.pos = city.move_with_collision(old_pos, npc.pos - old_pos, 12.0)


func _nearest_opposing_npc(npc, max_distance: float):
	var best = null
	var best_distance := max_distance
	for other in npcs:
		if other == npc or other.dead:
			continue
		var opposing: bool = (npc.team == "police" and other.team == "gang") or (npc.team == "gang" and other.team == "police")
		if not opposing:
			continue
		var distance: float = npc.pos.distance_to(other.pos)
		if distance < best_distance:
			best_distance = distance
			best = other
	return best


func _nearest_npc(point: Vector2, max_distance: float):
	var best = null
	var best_distance := max_distance
	for npc in npcs:
		if npc.dead:
			continue
		var distance: float = point.distance_to(npc.pos)
		if distance < best_distance:
			best_distance = distance
			best = npc
	return best


func _player_attack() -> void:
	if current_vehicle != null or player.dead or player.action_cooldown > 0.0:
		return
	var weapon: Dictionary = player.weapon
	if str(weapon.get("type", "melee")) == "gun" and int(inventory.get("ammo", 0)) <= 0:
		hud.show_toast("Out of ammo. Collect ammo boxes or craft more.")
		return
	player.action_cooldown = float(weapon.get("cooldown", 0.4)) * ProgressionScript.cooldown_multiplier(hero)
	player.attack_time = 0.18
	var damage := float(weapon.get("damage", 10.0)) * ProgressionScript.damage_multiplier(hero)
	if float(hero.get("buffs", {}).get("Combat", 0.0)) > 0.0:
		damage *= 1.20
	match str(weapon.get("type", "melee")):
		"melee": _melee_attack(weapon, damage)
		"gun": _fire_gun(weapon, damage)
		"throwable", "explosive": _throw_weapon(weapon)


func _reload_weapon() -> void:
	if current_vehicle != null:
		return
	var selected: Dictionary = InventoryScript.selected_weapon(inventory)
	if str(selected.get("type", "melee")) != "gun":
		hud.show_toast("Equip a gun to reload.")
		return
	player.play_pose("reload", 0.65)
	var ammo_index := InventoryScript.find_item(inventory, "AMMO")
	if ammo_index >= 0:
		InventoryScript.remove_item(inventory, ammo_index)
		inventory["ammo"] = int(inventory.get("ammo", 0)) + 12
		hud.show_toast("Reloaded with an ammo box: +12 ammo.")
	elif int(inventory.get("ammo", 0)) <= 0:
		hud.show_toast("No ammo. Find or craft an ammo box.")
	else:
		hud.show_toast("Weapon ready. Ammo %d." % int(inventory.get("ammo", 0)))
	_update_hud()


func _switch_weapon() -> void:
	if current_vehicle != null:
		return
	var weapons: Array = inventory.get("weapons", [])
	if weapons.size() <= 1:
		hud.show_toast("No other weapon equipped.")
		return
	var current_id := str(inventory.get("selected_weapon", "FISTS"))
	var current_index := 0
	for i in range(weapons.size()):
		if str(weapons[i].get("id", "")) == current_id:
			current_index = i
			break
	var next: Dictionary = weapons[(current_index + 1) % weapons.size()]
	var next_id := str(next.get("id", "FISTS"))
	if InventoryScript.equip_weapon(inventory, next_id):
		player.equip_weapon(next_id)
		player.play_pose("reload", 0.35)
		hud.show_toast("Equipped " + str(next.get("name", next_id)) + ".")
		_update_hud()


func _dodge() -> void:
	if current_vehicle != null or player.dead or player.action_cooldown > 0.0:
		return
	var direction: Vector2 = touch_move if touch_move.length_squared() > 0.01 else player.facing
	player.play_pose("dodge", 0.38, direction)
	player.action_cooldown = 0.65
	hero["stamina"] = maxf(0.0, float(hero.get("stamina", 100.0)) - 15.0)
	audio.play_sound("punch")


func _melee_attack(weapon: Dictionary, damage: float) -> void:
	var reach := float(weapon.get("range", 45.0))
	var hit := false
	for npc in npcs:
		if npc.dead:
			continue
		var to_npc: Vector2 = npc.pos - player.pos
		if to_npc.length() <= reach + 15.0 and (to_npc.length_squared() < 1.0 or player.facing.dot(to_npc.normalized()) > 0.05):
			_damage_npc(npc, damage, player.pos)
			hit = true
	var impact: Vector2 = player.pos + player.facing * reach * 0.55
	var drops: Array = city.damage_area(impact, reach * 0.60, damage * 0.65)
	_spawn_drops(drops)
	if not drops.is_empty():
		hit = true
	if hit:
		_add_heat(0.35)
		fx.spawn_shockwave(impact, Color(1.0, 0.75, 0.30), reach * 0.55)
	fx.spawn_burst(impact, Color(1.0, 0.75, 0.30), 7, 110.0)
	fx.shake(2.5)
	fx.stop(0.025)
	audio.play_sound("punch")


func _fire_gun(_weapon: Dictionary, damage: float) -> void:
	inventory["ammo"] = maxi(0, int(inventory.get("ammo", 0)) - 1)
	combat.fire(player.pos + player.facing * 22.0, player.facing, 850.0, damage, "bullet", "player")
	fx.spawn_burst(player.pos + player.facing * 25.0, Color(1.0, 0.90, 0.35), 4, 80.0)
	fx.shake(1.5)
	audio.play_sound("shot")
	_add_heat(0.40)


func _throw_selected() -> void:
	if current_vehicle != null:
		return
	var selected: Dictionary = InventoryScript.selected_weapon(inventory)
	if str(selected.get("type", "")) == "throwable" or str(selected.get("type", "")) == "explosive":
		_throw_weapon(selected)
		return
	for weapon in inventory.get("weapons", []):
		if str(weapon.get("type", "")) == "throwable" or str(weapon.get("type", "")) == "explosive":
			_throw_weapon(weapon)
			return
	hud.show_toast("No throwable weapon. Find a rock, Molotov, or grenade.")


func _throw_weapon(weapon: Dictionary) -> void:
	var weapon_id := str(weapon.get("id", "ROCK"))
	var damage := float(weapon.get("damage", 20.0)) * ProgressionScript.damage_multiplier(hero)
	combat.fire(player.pos + player.facing * 20.0, player.facing, 430.0, damage, weapon_id.to_lower(), "player")
	weapon["uses"] = int(weapon.get("uses", 1)) - 1
	if int(weapon["uses"]) <= 0:
		InventoryScript.remove_weapon(inventory, weapon_id)
		InventoryScript.equip_weapon(inventory, "FISTS")
		player.equip_weapon("FISTS")
	audio.play_sound("punch")
	_add_heat(0.8)


func _update_combat(delta: float) -> void:
	var expired: Array = combat.update_projectiles(delta)
	for projectile in expired:
		if str(projectile["kind"]) != "bullet":
			_explode(projectile["pos"], float(projectile["damage"]), str(projectile["kind"]), str(projectile["owner"]) == "player")
	for i in range(combat.projectiles.size() - 1, -1, -1):
		var projectile: Dictionary = combat.projectiles[i]
		var pos: Vector2 = projectile["pos"]
		var kind := str(projectile["kind"])
		var remove := false
		if city.is_blocked(pos, 4.0) or pos.x < 0.0 or pos.y < 0.0 or pos.x > city.world_size or pos.y > city.world_size:
			if kind != "bullet":
				_explode(pos, float(projectile["damage"]), kind, str(projectile["owner"]) == "player")
			remove = true
		if not remove:
			for npc in npcs:
				if not npc.dead and pos.distance_to(npc.pos) < 20.0:
					if kind == "bullet":
						if str(projectile["owner"]) == "player":
							_damage_npc(npc, float(projectile["damage"]), pos)
					else:
						_explode(pos, float(projectile["damage"]), kind, str(projectile["owner"]) == "player")
					remove = true
					break
		if not remove and str(projectile["owner"]) != "player" and pos.distance_to(player.pos) < 20.0:
			if kind == "bullet":
				_damage_player(float(projectile["damage"]), pos)
			else:
				_explode(pos, float(projectile["damage"]), kind, false)
			remove = true
		if not remove:
			for vehicle in city.vehicles:
				if not bool(vehicle["destroyed"]) and pos.distance_to(vehicle["pos"]) < 28.0:
					city.damage_vehicle(vehicle, float(projectile["damage"]))
					if kind != "bullet":
						_explode(pos, float(projectile["damage"]), kind, str(projectile["owner"]) == "player")
					remove = true
					break
		if remove:
			combat.remove_at(i)


func _explode(pos: Vector2, damage: float, kind: String, by_player: bool = true) -> void:
	var radius := 145.0 if kind == "grenade" or kind == "dynamite" else 105.0
	fx.spawn_burst(pos, Color(1.0, 0.35, 0.12), 24, 230.0)
	fx.spawn_shockwave(pos, Color(1.0, 0.45, 0.15), radius)
	if kind == "molotov":
		fx.add_fire(pos, 6.0)
	fx.shake(10.0)
	fx.stop(0.07)
	audio.play_sound("explosion")
	var drops: Array = city.damage_area(pos, radius, damage)
	_spawn_drops(drops)
	for npc in npcs:
		if not npc.dead and pos.distance_to(npc.pos) <= radius:
			_damage_npc(npc, damage * 0.65, pos, by_player)
	if pos.distance_to(player.pos) <= radius:
		_damage_player(damage * 0.22, pos)
	if by_player:
		_add_heat(2.5)


func _damage_npc(npc, amount: float, source_pos: Vector2, by_player: bool = true) -> void:
	if npc.dead:
		return
	var died: bool = npc.take_damage(amount, source_pos)
	fx.spawn_burst(npc.pos, Color(1.0, 0.25, 0.25), 5, 90.0)
	if died and by_player:
		var luck := int(hero["stats"].get("Luck", 5)) + ProgressionScript.luck_bonus(hero)
		loot.spawn_random(npc.pos, luck)
		var messages: Array = ProgressionScript.add_xp(hero, 20)
		for message in messages:
			hud.show_toast(str(message))
		match str(npc.team):
			"police":
				reputation["Police"] = int(reputation["Police"]) - 8
				_add_heat(2.0)
			"civilian":
				reputation["Civilians"] = int(reputation["Civilians"]) - 6
				_add_heat(1.0)
			"gang":
				reputation["Gang"] = int(reputation["Gang"]) - 3


func _damage_player(amount: float, source_pos: Vector2) -> void:
	if player.dead:
		return
	if current_vehicle != null:
		var vehicle_pos: Vector2 = current_vehicle.data["pos"]
		var destroyed: bool = current_vehicle.take_damage(amount)
		if destroyed:
			_exit_vehicle()
			_explode(vehicle_pos, 45.0, "grenade", false)
		return
	var died: bool = player.take_damage(amount, source_pos)
	fx.spawn_burst(player.pos, Color(1.0, 0.20, 0.25), 6, 100.0)
	audio.play_sound("hurt")
	if died:
		paused = true
		modal_open = true
		current_screen = "game_over"
		hud.show_game_over()


func _add_heat(amount: float) -> void:
	heat = clampf(heat + amount, 0.0, 100.0)
	crime_cooldown = 8.0
	var new_wanted := clampi(int(floor(heat / 20.0)), 0, 5)
	if new_wanted > wanted:
		_spawn_police_response(new_wanted)
	wanted = new_wanted
	player.wanted = wanted


func _spawn_police_response(level: int) -> void:
	var police_count := 0
	for npc in npcs:
		if npc.team == "police" and not npc.dead:
			police_count += 1
	var spawn_count := mini(level, EventManagerScript.MAX_ACTIVE_NPCS - npcs.size())
	for i in range(spawn_count):
		if police_count >= level + 1:
			break
		var pos: Vector2 = city.random_spawn_point(player.pos, 260.0, 480.0)
		pos = city.find_open_point(pos, 18.0)
		_spawn_npc("guard", "police", pos, "POLICE_RESPONSE")
		police_count += 1


func _update_heat(delta: float) -> void:
	if crime_cooldown > 0.0:
		crime_cooldown -= delta
	else:
		heat = maxf(0.0, heat - delta * 0.65)
	wanted = clampi(int(floor(heat / 20.0)), 0, 5)
	player.wanted = wanted


func _update_buffs(delta: float) -> void:
	var buffs: Dictionary = hero.get("buffs", {})
	for key in buffs.keys():
		buffs[key] = float(buffs[key]) - delta
		if float(buffs[key]) <= 0.0:
			buffs.erase(key)
	hero["buffs"] = buffs


func _update_events(delta: float) -> void:
	var context := {
		"player_pos": player.pos,
		"npc_count": npcs.size(),
		"particle_count": fx.particles.size(),
		"fire_count": fx.fires.size(),
		"is_night": weather.is_night
	}
	_handle_event_instructions(events.update_events(delta, context))


func _force_event() -> void:
	var context := {
		"player_pos": player.pos,
		"npc_count": npcs.size(),
		"particle_count": fx.particles.size(),
		"fire_count": fx.fires.size(),
		"is_night": weather.is_night
	}
	var instructions: Array = events.force_random_event(context)
	if instructions.is_empty():
		hud.show_toast("No event capacity right now. Finish the active event first.")
	else:
		_handle_event_instructions(instructions)


func _handle_event_instructions(instructions: Array) -> void:
	for instruction in instructions:
		match str(instruction.get("type", "")):
			"notice": hud.show_toast(str(instruction.get("text", "Random event")))
			"spawn_npc":
				var pos: Vector2 = city.find_open_point(instruction["pos"], 18.0)
				_spawn_npc(str(instruction["role"]), str(instruction["team"]), pos, str(instruction.get("event_id", "")))
			"fire": fx.add_fire(instruction["pos"], 6.0)
			"spawn_vehicle":
				if city.vehicles.size() < 16:
					var pos: Vector2 = city.find_open_point(instruction["pos"], 30.0)
					var event_vehicle := {"pos": pos, "hp": 160.0, "max_hp": 160.0, "destroyed": false, "occupied": false, "color": Color(0.85, 0.55, 0.20), "kind": str(instruction.get("kind", "VAN")), "angle": 0.0, "autonomous": false, "driver": "", "speed": 95.0, "wheel_phase": 0.0, "route": [], "route_index": 0}
					event_vehicle["route"] = city._make_vehicle_route(event_vehicle)
					city.vehicles.append(event_vehicle)
			"spawn_pickup":
				var item_id := str(instruction.get("item", "SCRAP"))
				var rarity := str(instruction.get("rarity", ""))
				if _is_weapon_id(item_id):
					loot.spawn_weapon(instruction["pos"], item_id, rarity)
				else:
					loot.spawn_item(instruction["pos"], item_id, rarity)
			"event_end":
				hero["money"] = int(hero.get("money", 0)) + 15
				var messages: Array = ProgressionScript.add_xp(hero, 35)
				for message in messages:
					hud.show_toast(str(message))
				hud.show_toast("Event complete: $15 and 35 XP.")


func _is_weapon_id(id: String) -> bool:
	for weapon in GameDataScript.make_weapons():
		if str(weapon["id"]) == id:
			return true
	return false


func _spawn_initial_loot() -> void:
	for i in range(7):
		var pos: Vector2 = city.random_loot_point()
		pos = city.find_open_point(pos, 16.0)
		loot.spawn_random(pos, int(hero["stats"].get("Luck", 5)))


func _spawn_drops(drops: Array) -> void:
	for drop in drops:
		var pos: Vector2 = drop["pos"]
		loot.spawn_random(pos, int(hero["stats"].get("Luck", 5)) + ProgressionScript.luck_bonus(hero), str(drop.get("rarity", "")))
		if str(drop.get("kind", "")) == "building":
			loot.spawn_money(pos + Vector2(20, 0), 8)


func _update_pickups(delta: float) -> void:
	loot.update_loot(delta)
	var index: int = loot.nearest_index(player.pos, 27.0)
	if index >= 0:
		_collect_pickup(index)


func _update_context() -> void:
	if hud == null or player == null:
		return
	var action := ""
	var label := ""
	var secondary := ""
	var secondary_label := ""
	if current_building_index >= 0:
		action = "exit_building"
		label = "Exit Building"
	elif current_vehicle == null and gameplay_active and not paused and not modal_open:
		# One radius and one priority order for every contextual interaction.
		var vehicle: Dictionary = city.nearest_vehicle(player.pos, INTERACTION_RADIUS, true)
		var pickup_index: int = loot.nearest_index(player.pos, INTERACTION_RADIUS)
		var prop: Dictionary = city.nearest_prop(player.pos, INTERACTION_RADIUS)
		var npc = _nearest_npc(player.pos, INTERACTION_RADIUS)
		if not vehicle.is_empty():
			action = "vehicle"
			label = "Steal Vehicle" if bool(vehicle.get("occupied", false)) else "Enter Vehicle"
			if float(vehicle.get("hp", 0.0)) < float(vehicle.get("max_hp", 1.0)) and InventoryScript.has_item(inventory, "SCRAP"):
				secondary = "repair"
				secondary_label = "Repair Kit"
		elif pickup_index >= 0:
			action = "interact"
			label = "Loot"
		elif not prop.is_empty():
			if str(prop.get("kind", "")) == "TRASH" or str(prop.get("kind", "")) == "DUMPSTER":
				action = "interact"
				label = "Loot Trash"
			else:
				action = "pickup"
				label = "Pickup Prop"
		elif npc != null:
			action = "interact"
			label = "Talk / Robbery" if npc.npc_reaction() == "FLEE" else "Talk"
		else:
			var building_index: int = city.nearest_building_door(player.pos, INTERACTION_RADIUS)
			if building_index >= 0:
				action = "building"
				label = "Enter Building"
				var style := str(city.buildings[building_index].get("style", "RESIDENCE"))
				if style == "COMMERCIAL" or style == "INDUSTRIAL":
					secondary = "craft"
					secondary_label = "Craft / Mod"
			else:
				var craft_index: int = city.nearest_craft_station(player.pos, INTERACTION_RADIUS)
				if craft_index >= 0:
					action = "craft"
					label = "Craft / Mod"
	if action != context_action or label != context_label or secondary != secondary_context_action or secondary_label != secondary_context_label:
		context_action = action
		context_label = label
		secondary_context_action = secondary
		secondary_context_label = secondary_label
		hud.set_context(action, label, secondary, secondary_label)


func _interact() -> void:
	if current_vehicle != null:
		_exit_vehicle()
		return
	if current_building_index >= 0:
		_exit_building()
		return
	# Keep this order identical to _update_context: vehicle > item/trash > NPC.
	var vehicle: Dictionary = city.nearest_vehicle(player.pos, INTERACTION_RADIUS, true)
	if not vehicle.is_empty():
		_toggle_vehicle()
		return
	var pickup_index: int = loot.nearest_index(player.pos, INTERACTION_RADIUS)
	if pickup_index >= 0:
		_collect_pickup(pickup_index)
		return
	var prop: Dictionary = city.nearest_prop(player.pos, INTERACTION_RADIUS)
	if not prop.is_empty():
		_pickup_prop(prop)
		return
	var npc = _nearest_npc(player.pos, INTERACTION_RADIUS)
	if npc != null:
		_start_dialogue(npc)
		return
	var building_index: int = city.nearest_building_door(player.pos, INTERACTION_RADIUS)
	if building_index >= 0:
		_enter_building(building_index)
		return
	if city.nearest_craft_station(player.pos, INTERACTION_RADIUS) >= 0:
		_open_inventory(false)
		return
	hud.show_toast("Nothing to use here.")


func _pickup_nearest_prop() -> void:
	var prop: Dictionary = city.nearest_prop(player.pos, INTERACTION_RADIUS)
	if prop.is_empty():
		hud.show_toast("No prop nearby.")
	else:
		_pickup_prop(prop)


func _pickup_prop(prop: Dictionary) -> void:
	if prop.is_empty() or bool(prop.get("destroyed", false)):
		return
	var pos: Vector2 = prop["pos"]
	var kind := str(prop.get("kind", "PROP"))
	city.destroy_prop(prop)
	if kind == "CRATE" or kind == "FURNITURE":
		loot.spawn_item(pos, "SCRAP")
	else:
		loot.spawn_random(pos, int(hero["stats"].get("Luck", 5)))
	audio.play_sound("pickup")
	hud.show_toast("Collected " + kind.to_lower().replace("_", " ") + ".")
	_update_context()


func _enter_nearest_building() -> void:
	var index: int = city.nearest_building_door(player.pos, INTERACTION_RADIUS)
	if index >= 0:
		_enter_building(index)
	else:
		hud.show_toast("Stand at a building door to enter.")


func _enter_building(index: int) -> void:
	if current_vehicle != null or index < 0 or index >= city.buildings.size():
		return
	var building: Dictionary = city.buildings[index]
	if bool(building.get("destroyed", false)):
		hud.show_toast("That building is ruined.")
		return
	current_building_index = index
	combat.clear()
	player.pos = city.building_inside_point(building)
	player.facing = Vector2.UP
	player.pose_timer = 0.0
	touch_move = Vector2.ZERO
	touch_aim = Vector2.ZERO
	aim_active = false
	hud.show_toast("Entered a decorated " + str(building.get("style", "building")).to_lower() + ".")
	_update_context()
	_update_hud()


func _exit_building() -> void:
	if current_building_index < 0:
		return
	var building: Dictionary = {}
	if current_building_index < city.buildings.size():
		building = city.buildings[current_building_index]
	current_building_index = -1
	if building.is_empty():
		player.pos = city.find_open_point(player.pos, 18.0)
	else:
		player.pos = city.find_open_point(city.building_exit_point(building), 16.0)
	player.pose_timer = 0.0
	touch_move = Vector2.ZERO
	hud.show_toast("Left the building.")
	_update_context()
	_update_hud()


func _repair_nearby_vehicle() -> void:
	var vehicle: Dictionary = city.nearest_vehicle(player.pos, INTERACTION_RADIUS, true)
	if vehicle.is_empty():
		hud.show_toast("No vehicle nearby to repair.")
	else:
		_repair_vehicle_data(vehicle)


func _repair_current_vehicle() -> void:
	if current_vehicle == null:
		hud.show_toast("Enter a vehicle before using a repair kit.")
	else:
		_repair_vehicle_data(current_vehicle.data)


func _repair_vehicle_data(vehicle: Dictionary) -> void:
	if bool(vehicle.get("destroyed", false)):
		hud.show_toast("A wreck needs to be recovered, not repaired on the spot.")
		return
	if float(vehicle.get("hp", 0.0)) >= float(vehicle.get("max_hp", 1.0)):
		hud.show_toast("Vehicle is already at full health.")
		return
	var scrap_index := InventoryScript.find_item(inventory, "SCRAP")
	if scrap_index < 0:
		hud.show_toast("Repair Kit needs one Scrap Metal.")
		return
	InventoryScript.remove_item(inventory, scrap_index)
	vehicle["hp"] = minf(float(vehicle["max_hp"]), float(vehicle.get("hp", 0.0)) + 60.0)
	audio.play_sound("pickup")
	hud.show_toast("Repaired vehicle with scrap: +60 HP.")
	_update_hud()


func _collect_pickup(index: int) -> void:
	if index < 0 or index >= loot.pickups.size():
		return
	var pickup: Dictionary = loot.pickups[index]
	var success := false
	var message := "Collected."
	match str(pickup["kind"]):
		"weapon":
			success = InventoryScript.add_weapon(inventory, pickup["data"], hero)
			message = "Weapon collected: " + str(pickup["data"].get("name", "weapon"))
		"item":
			success = InventoryScript.add_item(inventory, pickup["data"], hero)
			message = "Item collected: " + str(pickup["data"].get("name", "item"))
			if str(pickup["data"].get("id", "")) == "SCRAP" and str(quest_state.get("id", "")) == "SCRAP_RUN":
				quest_state["progress"] = int(quest_state.get("progress", 0)) + 1
				if int(quest_state["progress"]) >= 3:
					hero["money"] = int(hero.get("money", 0)) + 25
					ProgressionScript.add_xp(hero, 50)
					quest_state = {}
					message = "Scrap run complete: $25 and 50 XP."
		"money":
			hero["money"] = int(hero.get("money", 0)) + int(pickup["data"].get("amount", 0))
			success = true
			message = "Found $" + str(pickup["data"].get("amount", 0)) + "."
	if success:
		loot.remove_at(index)
		audio.play_sound("pickup")
		hud.show_toast(message)
	else:
		hud.show_toast("Inventory is too heavy. Use or craft something first.")


func _start_dialogue(npc) -> void:
	current_dialogue_npc = npc
	dialogue.start_conversation(str(npc.hero.get("name", "STRANGER")), npc.npc_reaction())
	paused = true
	modal_open = true
	current_screen = "dialogue"
	hud.show_dialogue(dialogue.speaker, dialogue.text, dialogue.choices)


func _handle_dialogue_choice(index: int) -> void:
	var result: Dictionary = dialogue.choose(index)
	if result.is_empty():
		_resume()
		return
	if result.has("money"):
		hero["money"] = int(hero.get("money", 0)) + int(result["money"])
	if result.has("heat"):
		_add_heat(float(result["heat"]))
	if result.has("reputation"):
		reputation["Civilians"] = int(reputation["Civilians"]) + int(result["reputation"])
	if result.has("quest"):
		quest_state = {"id": str(result["quest"]), "progress": 0, "target": 3}
	if result.has("shop"):
		if int(hero.get("money", 0)) >= 8 and InventoryScript.add_item(inventory, GameDataScript.item_by_id("MEDKIT"), hero):
			hero["money"] = int(hero["money"]) - 8
			result["text"] = "Bought a Med Kit for $8."
		else:
			result["text"] = "You need $8 and enough carry weight for a Med Kit."
	if result.has("combat") and current_dialogue_npc != null:
		current_dialogue_npc.aggressive = true
		current_dialogue_npc.team = "gang"
	current_dialogue_npc = null
	dialogue.close()
	_resume()
	hud.show_toast(str(result.get("text", "Goodbye.")))


func _toggle_vehicle() -> void:
	if current_vehicle != null:
		_exit_vehicle()
		return
	if current_building_index >= 0:
		hud.show_toast("Leave the building before entering a vehicle.")
		return
	var vehicle_data: Dictionary = city.nearest_vehicle(player.pos, INTERACTION_RADIUS, true)
	if vehicle_data.is_empty():
		hud.show_toast("No vehicle nearby.")
		return
	var stealing := bool(vehicle_data.get("occupied", false)) and str(vehicle_data.get("driver", "")) != "PLAYER"
	current_vehicle = VehicleScript.new(vehicle_data)
	current_vehicle.enter()
	city.enter_vehicle(vehicle_data)
	current_vehicle_index = city.vehicles.find(vehicle_data)
	player.pos = vehicle_data["pos"]
	player.pose_timer = 0.0
	touch_throttle = false
	touch_brake = false
	touch_drift = false
	audio.play_sound("vehicle")
	if stealing:
		_add_heat(1.0)
		hud.show_toast("Vehicle stolen! Throttle with the left stick; DRIFT / RAM at speed.")
	else:
		hud.show_toast("Vehicle entered. Left stick drives; DRIFT / RAM smashes walls at speed.")
	_update_context()
	_update_hud()


func _exit_vehicle() -> void:
	if current_vehicle == null:
		return
	var vehicle_data: Dictionary = current_vehicle.data
	current_vehicle.exit_vehicle()
	city.exit_vehicle(vehicle_data)
	player.pos = city.find_open_point(vehicle_data["pos"] + Vector2(0, 45), 16.0)
	current_vehicle = null
	current_vehicle_index = -1
	touch_throttle = false
	touch_brake = false
	touch_drift = false
	touch_move = Vector2.ZERO
	touch_aim = Vector2.ZERO
	aim_active = false
	_update_context()
	_update_hud()


func _update_camera() -> void:
	if camera != null and player != null:
		camera.position = player.pos + fx.shake_offset()


func _update_hud() -> void:
	if hud == null or player == null:
		return
	var district: Dictionary = GameDataScript.make_district_at(player.pos, city.world_size)
	var aim_text := ""
	if aim_active and current_vehicle == null:
		var aimed_weapon: Dictionary = player.weapon
		aim_text = "%s  |  RANGE %d" % [str(aimed_weapon.get("name", "FISTS")).to_upper(), int(aimed_weapon.get("range", 45.0))]
	hud.update_hud({
		"health": float(hero.get("health", 0.0)),
		"max_health": float(hero.get("max_health", 100.0)),
		"level": int(hero.get("level", 1)),
		"xp": int(hero.get("xp", 0)),
		"xp_needed": int(hero.get("xp_needed", 100)),
		"money": int(hero.get("money", 0)),
		"wanted": wanted,
		"heat": heat,
		"weapon": str(player.weapon.get("name", "FISTS")),
		"ammo": int(inventory.get("ammo", 0)),
		"weight": InventoryScript.total_weight(inventory),
		"weight_limit": InventoryScript.weight_limit(inventory, hero),
		"district": str(district.get("name", "DISTRICT")).to_upper(),
		"weather": weather.label(),
		"city": city,
		"world_size": city.world_size,
		"player_pos": player.pos,
		"player_facing": player.facing,
		"npcs": npcs,
		"event_markers": events.active_markers(),
		"driving": current_vehicle != null,
		"vehicle_hp": float(current_vehicle.data.get("hp", 0.0)) if current_vehicle != null else 0.0,
		"vehicle_max_hp": float(current_vehicle.data.get("max_hp", 1.0)) if current_vehicle != null else 1.0,
		"speed": int(absf(current_vehicle.speed)) if current_vehicle != null else 0,
		"inside_building": current_building_index >= 0,
		"context_action": context_action,
		"context_label": context_label,
		"secondary_context_action": secondary_context_action,
		"secondary_context_label": secondary_context_label,
		"aim_active": aim_active and current_vehicle == null,
		"aim_text": aim_text
	})


func _draw() -> void:
	if city == null or player == null:
		return
	var viewport_size := get_viewport_rect().size
	var view_size := Vector2(viewport_size.x / camera.zoom.x, viewport_size.y / camera.zoom.y)
	var view_rect := Rect2(camera.position - view_size * 0.5, view_size)
	if current_building_index >= 0 and current_building_index < city.buildings.size():
		city.draw_interior(self, city.buildings[current_building_index], view_rect)
		if view_rect.grow(80.0).has_point(player.pos):
			player.draw_pixel(self, false)
		fx.draw_fx(self, view_rect)
		draw_rect(view_rect, weather.sky_tint())
		_draw_aim_guide()
		return
	city.draw_city(self, view_rect)
	loot.draw_pickups(self, view_rect)
	for marker in events.active_markers():
		var pos: Vector2 = marker["pos"]
		if view_rect.grow(60.0).has_point(pos):
			draw_circle(pos, 24.0, Color(1.0, 0.75, 0.20, 0.20))
			draw_arc(pos, 25.0, 0.0, TAU, 24, Color(1.0, 0.80, 0.25, 0.85), 3.0, true)
	for npc in npcs:
		if view_rect.grow(80.0).has_point(npc.pos):
			npc.draw_pixel(self, true)
	if view_rect.grow(80.0).has_point(player.pos):
		player.draw_pixel(self, false)
	for projectile in combat.projectiles:
		var pos: Vector2 = projectile["pos"]
		if view_rect.grow(30.0).has_point(pos):
			var color: Color = projectile["color"]
			draw_line(pos, pos - projectile["vel"].normalized() * 12.0, color, 3.0, true)
			draw_circle(pos, 3.0, color)
	fx.draw_fx(self, view_rect)
	draw_rect(view_rect, weather.sky_tint())
	_draw_aim_guide()
	if weather.rain > 0.0:
		for i in range(36):
			var x := view_rect.position.x + fmod(float(i) * 97.0 + game_time * 130.0, view_rect.size.x)
			var y := view_rect.position.y + fmod(float(i) * 53.0 + game_time * 240.0, view_rect.size.y)
			draw_line(Vector2(x, y), Vector2(x - 7.0, y + 17.0), Color(0.45, 0.70, 1.0, 0.35 * weather.rain), 1.0, true)


func _draw_aim_guide() -> void:
	if not aim_active or current_vehicle != null or player == null:
		return
	var weapon: Dictionary = player.weapon
	var kind := str(weapon.get("type", "melee"))
	var direction := aim_direction.normalized()
	if direction.length_squared() < 0.01:
		direction = Vector2.RIGHT
	var color := Color(0.35, 0.95, 1.0, 0.85)
	var reach := float(weapon.get("range", 45.0))
	if kind == "melee":
		var angle := direction.angle()
		draw_arc(player.pos, reach, angle - 0.72, angle + 0.72, 24, color, 3.0, true)
		draw_line(player.pos, player.pos + direction * reach, Color(color.r, color.g, color.b, 0.35), 2.0, true)
		draw_circle(player.pos + direction * reach, 5.0, color)
	elif kind == "gun":
		var start: Vector2 = player.pos + direction * 22.0
		var end: Vector2 = player.pos + direction * reach
		for i in range(14):
			if i % 2 == 0:
				var a: Vector2 = start.lerp(end, float(i) / 14.0)
				var b: Vector2 = start.lerp(end, float(i + 1) / 14.0)
				draw_line(a, b, color, 2.0, true)
		draw_arc(end, 10.0, 0.0, TAU, 20, color, 2.0, true)
	else:
		var start: Vector2 = player.pos + direction * 20.0
		var end: Vector2 = player.pos + direction * reach
		for i in range(13):
			var t := float(i) / 12.0
			var point: Vector2 = start.lerp(end, t) + Vector2(0, -sin(t * PI) * 18.0)
			draw_circle(point, 3.0, color)
		draw_arc(end, 18.0, 0.0, TAU, 24, color, 2.0, true)
		draw_line(end + Vector2(-8, 0), end + Vector2(8, 0), color, 2.0, true)
		draw_line(end + Vector2(0, -8), end + Vector2(0, 8), color, 2.0, true)


func _make_save_data() -> Dictionary:
	var npc_data: Array = []
	for npc in npcs:
		npc_data.append({
			"hero": npc.hero, "pos": npc.pos, "team": npc.team, "role": npc.role,
			"weapon": str(npc.weapon.get("id", "FISTS")), "dead": npc.dead,
			"aggressive": npc.aggressive, "event_id": npc.event_id
		})
	return {
		"version": 1,
		"hero": hero,
		"inventory": inventory,
		"player_pos": player.pos,
		"player_facing": player.facing,
		"city_seed": world_seed,
		"buildings": city.buildings,
		"props": city.props,
		"vehicles": city.vehicles,
		"npcs": npc_data,
		"pickups": loot.pickups,
		"heat": heat,
		"wanted": wanted,
		"reputation": reputation,
		"weather": {"elapsed": weather.elapsed, "weather_name": weather.weather_name, "rain": weather.rain},
		"tutorial_index": tutorial.index,
		"quest": quest_state,
		"game_time": game_time,
		"vehicle_index": current_vehicle_index,
		"building_index": current_building_index
	}


func _save_game(slot: int, show_message: bool = true) -> bool:
	if player == null:
		return false
	var success: bool = SaveManagerScript.save_slot(slot, _make_save_data())
	if show_message:
		hud.show_toast("Game saved to " + ("autosave" if slot == 0 else "slot %d" % slot) + ("." if success else " failed."))
	return success


func _load_game(slot: int) -> void:
	var data: Dictionary = SaveManagerScript.load_slot(slot)
	if data.is_empty():
		hud.show_toast("That save slot is empty.")
		return
	world_seed = int(data.get("city_seed", 7331))
	city.generate(world_seed)
	if data.has("buildings"):
		city.buildings = data["buildings"]
	if data.has("props"):
		city.props = data["props"]
	if data.has("vehicles"):
		city.vehicles = data["vehicles"]
	city.normalize_loaded()
	hero = data.get("hero", GameDataScript.make_hero())
	inventory = data.get("inventory", InventoryScript.make_inventory())
	var defaults: Dictionary = InventoryScript.make_inventory()
	for key in defaults.keys():
		if not inventory.has(key):
			inventory[key] = defaults[key]
	player = ActorScript.new(hero, data.get("player_pos", Vector2(600, 600)))
	hero = player.hero
	player.facing = data.get("player_facing", Vector2.RIGHT)
	player.team = "player"
	if float(hero.get("health", 0.0)) <= 0.0:
		hero["health"] = float(hero.get("max_health", 100.0))
		player.dead = false
	npcs.clear()
	for snapshot in data.get("npcs", []):
		var npc = ActorScript.new(snapshot.get("hero", {}), snapshot.get("pos", Vector2(600, 600)))
		npc.team = str(snapshot.get("team", "civilian"))
		npc.role = str(snapshot.get("role", "civilian"))
		npc.dead = bool(snapshot.get("dead", false))
		npc.aggressive = bool(snapshot.get("aggressive", false))
		npc.event_id = str(snapshot.get("event_id", ""))
		npc.equip_weapon(str(snapshot.get("weapon", "FISTS")))
		npcs.append(npc)
	loot.pickups = data.get("pickups", [])
	heat = float(data.get("heat", 0.0))
	wanted = int(data.get("wanted", 0))
	reputation = data.get("reputation", {"Civilians": 0, "Gang": 0, "Police": 0})
	quest_state = data.get("quest", {})
	game_time = float(data.get("game_time", 0.0))
	var weather_data: Dictionary = data.get("weather", {})
	weather.elapsed = float(weather_data.get("elapsed", 0.0))
	weather.weather_name = str(weather_data.get("weather_name", "CLEAR"))
	weather.rain = float(weather_data.get("rain", 0.0))
	weather.update_weather(0.0)
	tutorial = TutorialScript.new()
	tutorial.set_index(int(data.get("tutorial_index", tutorial.steps.size())))
	events.clear()
	combat.clear()
	fx.clear()
	current_vehicle = null
	current_building_index = int(data.get("building_index", -1))
	if current_building_index < 0 or current_building_index >= city.buildings.size() or bool(city.buildings[current_building_index].get("destroyed", false)):
		current_building_index = -1
	current_vehicle_index = int(data.get("vehicle_index", -1))
	if current_vehicle_index >= 0 and current_vehicle_index < city.vehicles.size():
		current_building_index = -1
		current_vehicle = VehicleScript.new(city.vehicles[current_vehicle_index])
		current_vehicle.enter()
		city.enter_vehicle(city.vehicles[current_vehicle_index])
		player.pos = current_vehicle.data["pos"]
	elif current_building_index >= 0:
		player.pos = city.building_inside_point(city.buildings[current_building_index])
	gameplay_active = true
	paused = false
	modal_open = false
	current_screen = "gameplay"
	touch_move = Vector2.ZERO
	touch_aim = Vector2.ZERO
	aim_active = false
	touch_throttle = false
	touch_brake = false
	touch_drift = false
	hud.show_game_hud()
	hud.show_toast("Save loaded.")
	_update_camera()
	_update_hud()


func _respawn() -> void:
	hero["health"] = float(hero.get("max_health", 100.0))
	player.dead = false
	player.hitstun = 0.0
	if current_vehicle != null:
		_exit_vehicle()
	if current_building_index >= 0:
		current_building_index = -1
	player.pos = city.find_open_point(Vector2(600, 600), 20.0)
	touch_move = Vector2.ZERO
	touch_aim = Vector2.ZERO
	aim_active = false
	touch_throttle = false
	touch_brake = false
	touch_drift = false
	heat = 0.0
	wanted = 0
	crime_cooldown = 0.0
	_resume()
	hud.show_toast("Respawned at the central crossing.")
