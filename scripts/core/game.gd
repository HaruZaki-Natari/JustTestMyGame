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
	_update_npcs(dt)
	_update_combat(dt)
	_update_events(dt)
	_update_pickups(dt)
	fx.update_fx(dt)
	_update_heat(dt)
	_update_buffs(dt)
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


func _on_action_requested(action: String) -> void:
	if not gameplay_active or paused or modal_open:
		return
	match action:
		"attack": _player_attack()
		"throw": _throw_selected()
		"use": _interact()
		"vehicle": _toggle_vehicle()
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
	if current_vehicle != null:
		if bool(current_vehicle.data.get("destroyed", false)):
			_exit_vehicle()
			return
		var motion: Vector2 = current_vehicle.drive(delta, -move.y, move.x)
		var old_pos: Vector2 = current_vehicle.data["pos"]
		var new_pos: Vector2 = city.move_with_collision(old_pos, motion, 24.0)
		if new_pos.distance_to(old_pos + motion) > 2.0 and motion.length() > 30.0:
			current_vehicle.take_damage(18.0 * delta)
			fx.spawn_burst(new_pos, Color(1.0, 0.65, 0.20), 3, 60.0)
		current_vehicle.data["pos"] = new_pos
		current_vehicle.data["angle"] = current_vehicle.heading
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


func _spawn_ambient_npcs(count: int) -> void:
	for i in range(count):
		if npcs.size() >= EventManagerScript.MAX_ACTIVE_NPCS:
			return
		var roll := rng.randf()
		var role := "civilian"
		var team := "civilian"
		if roll > 0.72:
			role = "guard"
			team = "gang" if rng.randf() < 0.55 else "police"
		elif roll > 0.50:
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
		if fight_target != null and (npc.aggressive or not npc.event_id.is_empty()):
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
				var wander: Vector2 = npc.pos + Vector2(rng.randf_range(-160.0, 160.0), rng.randf_range(-160.0, 160.0))
				npc.wander_target = city.find_open_point(wander, 16.0)
			if npc.pos.distance_to(npc.wander_target) > 20.0:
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
	if player.dead or player.action_cooldown > 0.0:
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
					city.vehicles.append({"pos": pos, "hp": 160.0, "max_hp": 160.0, "destroyed": false, "occupied": false, "color": Color(0.85, 0.55, 0.20), "kind": str(instruction.get("kind", "VAN")), "angle": 0.0})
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


func _interact() -> void:
	var pickup_index: int = loot.nearest_index(player.pos, 75.0)
	if pickup_index >= 0:
		_collect_pickup(pickup_index)
		return
	var npc = _nearest_npc(player.pos, 75.0)
	if npc != null:
		_start_dialogue(npc)
		return
	if current_vehicle != null:
		_exit_vehicle()
		return
	if not city.nearest_vehicle(player.pos, 110.0).is_empty():
		_toggle_vehicle()
		return
	hud.show_toast("Nothing to use here.")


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
	var vehicle_data: Dictionary = city.nearest_vehicle(player.pos, 110.0)
	if vehicle_data.is_empty():
		hud.show_toast("No vehicle nearby.")
		return
	current_vehicle = VehicleScript.new(vehicle_data)
	current_vehicle.enter()
	city.enter_vehicle(vehicle_data)
	current_vehicle_index = city.vehicles.find(vehicle_data)
	player.pos = vehicle_data["pos"]
	audio.play_sound("vehicle")
	hud.show_toast("Vehicle entered. Use the joystick to drive; USE to exit.")


func _exit_vehicle() -> void:
	if current_vehicle == null:
		return
	var vehicle_data: Dictionary = current_vehicle.data
	current_vehicle.exit_vehicle()
	city.exit_vehicle(vehicle_data)
	player.pos = city.find_open_point(vehicle_data["pos"] + Vector2(0, 45), 16.0)
	current_vehicle = null
	current_vehicle_index = -1


func _update_camera() -> void:
	if camera != null and player != null:
		camera.position = player.pos + fx.shake_offset()


func _update_hud() -> void:
	if hud == null or player == null:
		return
	var district: Dictionary = GameDataScript.make_district_at(player.pos, city.world_size)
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
		"event_markers": events.active_markers()
	})


func _draw() -> void:
	if city == null or player == null:
		return
	var viewport_size := get_viewport_rect().size
	var view_size := Vector2(viewport_size.x / camera.zoom.x, viewport_size.y / camera.zoom.y)
	var view_rect := Rect2(camera.position - view_size * 0.5, view_size)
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
	if weather.rain > 0.0:
		for i in range(36):
			var x := view_rect.position.x + fmod(float(i) * 97.0 + game_time * 130.0, view_rect.size.x)
			var y := view_rect.position.y + fmod(float(i) * 53.0 + game_time * 240.0, view_rect.size.y)
			draw_line(Vector2(x, y), Vector2(x - 7.0, y + 17.0), Color(0.45, 0.70, 1.0, 0.35 * weather.rain), 1.0, true)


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
		"vehicle_index": current_vehicle_index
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
	current_vehicle_index = int(data.get("vehicle_index", -1))
	if current_vehicle_index >= 0 and current_vehicle_index < city.vehicles.size():
		current_vehicle = VehicleScript.new(city.vehicles[current_vehicle_index])
		current_vehicle.enter()
		city.enter_vehicle(city.vehicles[current_vehicle_index])
		player.pos = current_vehicle.data["pos"]
	gameplay_active = true
	paused = false
	modal_open = false
	current_screen = "gameplay"
	touch_move = Vector2.ZERO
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
	player.pos = city.find_open_point(Vector2(600, 600), 20.0)
	heat = 0.0
	wanted = 0
	crime_cooldown = 0.0
	_resume()
	hud.show_toast("Respawned at the central crossing.")
