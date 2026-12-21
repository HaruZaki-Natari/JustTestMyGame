extends RefCounted


const GameDataScript = preload("res://scripts/core/game_data.gd")
const PixelRendererScript = preload("res://scripts/actors/pixel_renderer.gd")

var hero: Dictionary = {}
var pos: Vector2 = Vector2.ZERO
var velocity: Vector2 = Vector2.ZERO
var facing: Vector2 = Vector2.RIGHT
var state: String = "idle"
var anim_time: float = 0.0
var hitstun: float = 0.0
var flash: float = 0.0
var dead: bool = false
var dead_time: float = 0.0
var loot_dropped: bool = false
var team: String = "player"
var role: String = "player"
var weapon: Dictionary = {}
var attack_time: float = 0.0
var action_cooldown: float = 0.0
var knockback: Vector2 = Vector2.ZERO
var wanted: int = 0
var reputation: Dictionary = {"Civilians": 0, "Gang": 0, "Police": 0}
var aggressive: bool = false
var event_id: String = ""
var ai_timer: float = 0.0
var wander_target: Vector2 = Vector2.ZERO
var pose_override: String = ""
var pose_timer: float = 0.0
var dodge_direction: Vector2 = Vector2.ZERO


func _init(data: Dictionary = {}, start_pos: Vector2 = Vector2.ZERO) -> void:
	hero = data.duplicate(true) if not data.is_empty() else GameDataScript.make_hero()
	_normalize_hero()
	pos = start_pos
	wander_target = start_pos
	weapon = GameDataScript.weapon_by_id(str(hero.get("weapon", "FISTS")))


func _normalize_hero() -> void:
	GameDataScript.normalize_equipment(hero)
	var defaults: Dictionary = GameDataScript.make_hero()
	for key in defaults.keys():
		if not hero.has(key):
			hero[key] = defaults[key]
	for section in ["stats", "equipment", "visual_state"]:
		var values: Dictionary = defaults[section]
		if not hero.has(section) or typeof(hero[section]) != TYPE_DICTIONARY:
			hero[section] = values
		else:
			var current: Dictionary = hero[section]
			for key in values.keys():
				if not current.has(key):
					current[key] = values[key]
			hero[section] = current


func setup_npc(npc_role: String, start_pos: Vector2, npc_team: String = "civilian") -> void:
	role = npc_role
	team = npc_team
	pos = start_pos
	wander_target = start_pos
	dead = false
	dead_time = 0.0
	loot_dropped = false
	state = "idle"
	aggressive = false
	pose_timer = 0.0
	hero = GameDataScript.make_hero()
	# Civilians get individual faces, hair, builds and everyday clothes. Only
	# guards/rioters receive a weapon; a civilian is never born holding a bat.
	var names: Array = ["MAYA", "JOSE", "LIN", "AMARA", "NOAH", "SORA", "ELENA", "KAI", "NORA", "OMAR"]
	var skins: Array = [Color(0.72, 0.48, 0.32), Color(0.55, 0.30, 0.20), Color(0.90, 0.65, 0.43), Color(0.32, 0.20, 0.16)]
	var hairs: Array = [Color(0.12, 0.10, 0.16), Color(0.65, 0.30, 0.12), Color(0.90, 0.90, 0.82), Color(0.45, 0.20, 0.65)]
	var shirts: Array = [Color(0.20, 0.75, 0.90), Color(0.95, 0.35, 0.35), Color(0.45, 0.85, 0.30), Color(0.95, 0.70, 0.20), Color(0.75, 0.45, 0.90)]
	hero["name"] = str(names[randi() % names.size()])
	hero["skin"] = skins[randi() % skins.size()]
	hero["hair"] = hairs[randi() % hairs.size()]
	hero["shirt"] = shirts[randi() % shirts.size()]
	hero["hair_style"] = randi() % 7
	hero["face"] = randi() % 5
	hero["body"] = randi() % 3
	var equipment: Dictionary = hero["equipment"]
	equipment["shirt"] = ["TSHIRT", "HOODIE", "TSHIRT"][randi() % 3]
	equipment["pants"] = ["JEANS", "CARGO", "SHORTS"][randi() % 3]
	equipment["shoes"] = ["SNEAKERS", "BOOTS", "SANDALS"][randi() % 3]
	equipment["jacket"] = ["NONE", "DENIM", "LEATHER"][randi() % 3]
	hero["equipment"] = equipment
	hero["max_health"] = 55.0 if npc_role != "guard" else 90.0
	hero["health"] = hero["max_health"]
	hero["speed"] = 105.0 if npc_role != "guard" else 125.0
	hero["damage"] = 0.0 if npc_role == "civilian" else (14.0 if npc_role == "guard" else 10.0)
	if npc_team == "gang" and npc_role != "civilian":
		hero["shirt"] = Color(0.85, 0.35, 0.35)
	if npc_team == "police":
		hero["shirt"] = Color(0.20, 0.35, 0.85)
		hero["hat"] = "POLICE"
		equipment["hat"] = "POLICE"
		equipment["jacket"] = "ARMOR"
		hero["equipment"] = equipment
	if npc_role == "wild":
		hero["shirt"] = Color(0.75, 0.35, 0.85)
	if npc_role == "guard":
		weapon = GameDataScript.weapon_by_id("BAT")
	elif npc_role == "rioter":
		weapon = GameDataScript.weapon_by_id("PIPE")
	else:
		weapon = GameDataScript.weapon_by_id("FISTS")


func play_pose(pose_name: String, duration: float = 0.45, direction: Vector2 = Vector2.ZERO) -> void:
	pose_override = pose_name
	pose_timer = maxf(0.0, duration)
	state = pose_name
	dodge_direction = direction.normalized() if direction.length_squared() > 0.01 else Vector2.ZERO


func update_actor(delta: float, move_direction: Vector2 = Vector2.ZERO) -> void:
	anim_time += delta
	flash = maxf(0.0, flash - delta)
	attack_time = maxf(0.0, attack_time - delta)
	action_cooldown = maxf(0.0, action_cooldown - delta)
	hitstun = maxf(0.0, hitstun - delta)
	var posed := pose_timer > 0.0
	pose_timer = maxf(0.0, pose_timer - delta)
	if dead:
		dead_time += delta
		state = "dead"
		return
	if hitstun > 0.0:
		state = "hit"
		pos += knockback * delta
		knockback = knockback.move_toward(Vector2.ZERO, 240.0 * delta)
		return
	if move_direction.length() > 0.08:
		facing = move_direction.normalized()
		velocity = move_direction.normalized() * float(hero.get("speed", 150.0))
		state = "run" if move_direction.length() > 0.85 else "walk"
		pos += velocity * delta
	else:
		velocity = Vector2.ZERO
		state = "idle"
	if attack_time > 0.0:
		state = "attack"
	if posed and pose_timer > 0.0:
		state = pose_override
		if pose_override == "dodge":
			pos += dodge_direction * 230.0 * delta


func take_damage(amount: float, source_pos: Vector2, force: float = 150.0) -> bool:
	if dead:
		return false
	hero["health"] = maxf(0.0, float(hero["health"]) - amount)
	flash = 0.14
	hitstun = 0.18
	state = "hit"
	var away := (pos - source_pos).normalized()
	if away.length_squared() == 0.0:
		away = Vector2.RIGHT
	knockback = away * force
	if float(hero["health"]) <= 0.0:
		dead = true
		state = "dead"
		dead_time = 0.0
		return true
	return false


func heal(amount: float) -> void:
	hero["health"] = minf(float(hero["max_health"]), float(hero["health"]) + amount)


func equip_weapon(id: String) -> void:
	weapon = GameDataScript.weapon_by_id(id)
	hero["weapon"] = id


func add_visual_state(kind: String, amount: float = 1.0) -> void:
	if not hero["visual_state"].has(kind):
		return
	var visual: Dictionary = hero["visual_state"]
	visual[kind] = clampf(float(visual[kind]) + amount, 0.0, 1.0)
	hero["visual_state"] = visual


func npc_reaction() -> String:
	if aggressive and team != "civilian":
		return "HOSTILE"
	if team == "police" and wanted > 0:
		return "HOSTILE"
	if team == "gang" and (aggressive or reputation.get("Gang", 0) < 0):
		return "HOSTILE"
	if team == "civilian" and (wanted > 0 or reputation.get("Civilians", 0) < -10):
		return "FLEE"
	if int(hero["stats"].get("Charisma", 5)) >= 8:
		return "FRIENDLY"
	return "NEUTRAL"


func draw_pixel(canvas: CanvasItem, show_health: bool = false, preview_mode: bool = false) -> void:
	PixelRendererScript.draw(self, canvas, show_health, preview_mode)
