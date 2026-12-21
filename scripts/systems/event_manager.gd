extends RefCounted

class_name EventManager

const MAX_ACTIVE_NPCS: int = 24
const MAX_PARTICLES: int = 110
const MAX_FIRES: int = 4
const MAX_ACTIVE_EVENTS: int = 3

var events: Array = []
var timer: float = 10.0
var rng := RandomNumberGenerator.new()


func _init() -> void:
	rng.randomize()


func definitions() -> Array:
	return [
		{"id": "TURF_WAR", "title": "TURF WAR NEARBY", "heavy": true, "npcs": 4, "fires": 1, "duration": 28.0, "night_only": false, "reward": "GANG LOOT"},
		{"id": "ARMORED_VAN", "title": "ARMORED VAN STRANDED", "heavy": true, "npcs": 2, "fires": 0, "duration": 32.0, "night_only": false, "reward": "RARE CASH"},
		{"id": "RIOT", "title": "SMALL RIOT IN PROGRESS", "heavy": true, "npcs": 5, "fires": 1, "duration": 30.0, "night_only": false, "reward": "CROWD LOOT"},
		{"id": "WILD_WEAPON", "title": "WILD WEAPON ON THE LOOSE", "heavy": false, "npcs": 1, "fires": 0, "duration": 22.0, "night_only": false, "reward": "EPIC DROP"},
		{"id": "UNDERGROUND_PARTY", "title": "UNDERGROUND PARTY OPEN", "heavy": false, "npcs": 3, "fires": 0, "duration": 26.0, "night_only": true, "reward": "OUTFIT REWARD"},
		{"id": "FOOD_TRUCK", "title": "FOOD TRUCK CRASHED", "heavy": false, "npcs": 2, "fires": 0, "duration": 20.0, "night_only": false, "reward": "FOOD BUFFS"},
		{"id": "AIR_DROP", "title": "MYSTERY AIR-DROP LANDED", "heavy": false, "npcs": 2, "fires": 0, "duration": 35.0, "night_only": false, "reward": "RARE TO LEGENDARY"},
		{"id": "BUILDING_FIRE", "title": "BUILDING FIRE - MOVE!", "heavy": true, "npcs": 2, "fires": 1, "duration": 24.0, "night_only": false, "reward": "SAFE LOOT"}
	]


func update_events(delta: float, context: Dictionary) -> Array:
	var instructions: Array = []
	timer -= delta
	for i in range(events.size() - 1, -1, -1):
		var active: Dictionary = events[i]
		active["time_left"] = float(active["time_left"]) - delta
		if float(active["time_left"]) <= 0.0:
			instructions.append({"type": "event_end", "id": active["id"], "reward": active["reward"]})
			events.remove_at(i)
	if timer > 0.0:
		return instructions
	timer = rng.randf_range(9.0, 16.0)
	var candidates: Array = []
	for definition in definitions():
		if can_start(definition, context):
			candidates.append(definition)
	if candidates.is_empty():
		return instructions
	var chosen: Dictionary = candidates[rng.randi() % candidates.size()]
	var pos: Vector2 = context.get("player_pos", Vector2(1500, 1500))
	var spawn_pos := random_event_position(pos)
	events.append({
		"id": chosen["id"], "title": chosen["title"], "pos": spawn_pos,
		"time_left": float(chosen["duration"]), "duration": float(chosen["duration"]),
		"heavy": bool(chosen["heavy"]), "reward": chosen["reward"]
	})
	instructions.append({"type": "notice", "text": str(chosen["title"]), "pos": spawn_pos})
	instructions.append_array(spawn_event(chosen, spawn_pos))
	return instructions


func can_start(definition: Dictionary, context: Dictionary) -> bool:
	if events.size() >= MAX_ACTIVE_EVENTS:
		return false
	if bool(definition["night_only"]) and not bool(context.get("is_night", false)):
		return false
	var heavy_active := false
	for active in events:
		if bool(active["heavy"]):
			heavy_active = true
	if bool(definition["heavy"]) and heavy_active:
		return false
	var npc_count := int(context.get("npc_count", 0))
	var particle_count := int(context.get("particle_count", 0))
	var fire_count := int(context.get("fire_count", 0))
	if npc_count + int(definition["npcs"]) > MAX_ACTIVE_NPCS:
		return false
	if particle_count > int(MAX_PARTICLES * 0.75) and bool(definition["heavy"]):
		return false
	if fire_count + int(definition["fires"]) > MAX_FIRES:
		return false
	return true


func spawn_event(definition: Dictionary, pos: Vector2) -> Array:
	var result: Array = []
	var npc_count := int(definition["npcs"])
	for i in range(npc_count):
		var role := "rioter"
		var team := "gang"
		match str(definition["id"]):
			"ARMORED_VAN":
				role = "guard"
				team = "gang"
			"RIOT":
				role = "guard" if i >= npc_count - 2 else "rioter"
				team = "police" if i >= npc_count - 2 else "gang"
			"WILD_WEAPON":
				role = "wild"
				team = "neutral"
			"UNDERGROUND_PARTY":
				role = "civilian"
				team = "civilian"
			"FOOD_TRUCK":
				role = "civilian"
				team = "civilian"
			"AIR_DROP":
				role = "guard"
				team = "gang"
			"BUILDING_FIRE":
				role = "civilian"
				team = "civilian"
		result.append({
			"type": "spawn_npc", "role": role, "team": team, "event_id": str(definition["id"]),
			"pos": pos + Vector2(float(i) * 28.0 - 40.0, float(i % 2) * 24.0)
		})
	match str(definition["id"]):
		"TURF_WAR", "RIOT", "BUILDING_FIRE":
			result.append({"type": "fire", "pos": pos + Vector2(45, 20)})
		"ARMORED_VAN":
			result.append({"type": "spawn_vehicle", "pos": pos, "kind": "VAN"})
			result.append({"type": "spawn_pickup", "pos": pos, "item": "AMMO", "rarity": "Rare"})
		"WILD_WEAPON":
			result.append({"type": "spawn_pickup", "pos": pos, "item": "JUNK_CANNON", "rarity": "Legendary"})
		"UNDERGROUND_PARTY":
			result.append({"type": "spawn_pickup", "pos": pos, "item": "BOOK", "rarity": "Epic"})
		"FOOD_TRUCK":
			for i in range(4):
				result.append({"type": "spawn_pickup", "pos": pos + Vector2(float(i) * 22.0, 30.0), "item": "FOOD", "rarity": "Common"})
		"AIR_DROP":
			result.append({"type": "spawn_pickup", "pos": pos, "item": "SMG", "rarity": "Epic"})
			result.append({"type": "spawn_pickup", "pos": pos + Vector2(30, 0), "item": "MEDKIT", "rarity": "Rare"})
	return result


func random_event_position(player_pos: Vector2) -> Vector2:
	var angle := rng.randf_range(0.0, TAU)
	var distance := rng.randf_range(420.0, 720.0)
	return player_pos + Vector2.RIGHT.rotated(angle) * distance


func force_random_event(context: Dictionary) -> Array:
	timer = 0.0
	return update_events(0.0, context)


func active_markers() -> Array:
	var result: Array = []
	for event in events:
		result.append({"pos": event["pos"], "title": event["title"]})
	return result


func clear() -> void:
	events.clear()
	timer = 10.0
