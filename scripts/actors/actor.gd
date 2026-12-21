extends RefCounted

class_name Actor

const GameDataScript = preload("res://scripts/core/game_data.gd")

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


func _init(data: Dictionary = {}, start_pos: Vector2 = Vector2.ZERO) -> void:
	hero = data.duplicate(true) if not data.is_empty() else GameDataScript.make_hero()
	_normalize_hero()
	pos = start_pos
	wander_target = start_pos
	weapon = GameDataScript.weapon_by_id(str(hero.get("weapon", "FISTS")))


func _normalize_hero() -> void:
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
	hero = GameDataScript.make_hero()
	hero["name"] = npc_role.to_upper()
	hero["max_health"] = 55.0 if npc_role != "guard" else 90.0
	hero["health"] = hero["max_health"]
	hero["speed"] = 105.0 if npc_role != "guard" else 125.0
	hero["damage"] = 8.0 if npc_role != "guard" else 14.0
	hero["shirt"] = Color(0.85, 0.35, 0.35) if npc_team == "gang" else Color(0.35, 0.65, 0.85)
	if npc_team == "police":
		hero["shirt"] = Color(0.20, 0.35, 0.85)
		hero["hat"] = "POLICE"
		var equipment: Dictionary = hero["equipment"]
		equipment["hat"] = "POLICE"
		hero["equipment"] = equipment
	if npc_role == "wild":
		hero["shirt"] = Color(0.75, 0.35, 0.85)
	weapon = GameDataScript.weapon_by_id("BAT" if npc_role == "guard" else "FISTS")


func update_actor(delta: float, move_direction: Vector2 = Vector2.ZERO) -> void:
	anim_time += delta
	flash = maxf(0.0, flash - delta)
	attack_time = maxf(0.0, attack_time - delta)
	action_cooldown = maxf(0.0, action_cooldown - delta)
	hitstun = maxf(0.0, hitstun - delta)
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


func draw_pixel(canvas: CanvasItem, show_health: bool = false) -> void:
	if hero.is_empty():
		return
	var bob := 0.0
	if state == "walk":
		bob = sin(anim_time * 10.0) * 1.5
	elif state == "run":
		bob = sin(anim_time * 15.0) * 2.5
	elif state == "idle":
		bob = sin(anim_time * 3.0) * 0.7
	var base := pos + Vector2(0, bob)
	var outline := Color(0.035, 0.04, 0.08)
	var skin: Color = hero["skin"]
	var shirt: Color = hero["shirt"]
	var pants: Color = hero["pants"]
	if flash > 0.0:
		skin = Color(1, 1, 1)
		shirt = Color(1, 1, 1)
	if dead:
		canvas.draw_circle(pos + Vector2(0, 10), 18.0, Color(0.12, 0.10, 0.14, 0.65))
		canvas.draw_line(pos + Vector2(-12, -2), pos + Vector2(12, 20), outline, 6.0, true)
		canvas.draw_line(pos + Vector2(12, -2), pos + Vector2(-12, 20), outline, 6.0, true)
		return
	canvas.draw_circle(pos + Vector2(0, 15), 17.0, Color(0.01, 0.015, 0.03, 0.35))
	var equipment: Dictionary = hero["equipment"]
	var body_width := 24.0 + float(hero.get("body", 0)) * 3.0
	# Backpack is a separate modular layer drawn behind the torso.
	if str(equipment.get("backpack", "NONE")) != "NONE":
		var pack_color := Color(0.35, 0.25, 0.18) if str(equipment["backpack"]) == "SATCHEL" else Color(0.25, 0.30, 0.38)
		canvas.draw_rect(Rect2(base + Vector2(-body_width * 0.5 - 5, -2), Vector2(8, 19)), pack_color)
	canvas.draw_circle(base + Vector2(0, -10), 13.0, outline)
	canvas.draw_circle(base + Vector2(0, -10), 10.0, skin)
	var stride := sin(anim_time * 13.0) * 4.0 if state == "run" else 0.0
	canvas.draw_rect(Rect2(base + Vector2(-9, 5 + stride), Vector2(7, 15)), outline)
	canvas.draw_rect(Rect2(base + Vector2(2, 5 - stride), Vector2(7, 15)), outline)
	canvas.draw_rect(Rect2(base + Vector2(-8, 6 + stride), Vector2(5, 12)), pants)
	canvas.draw_rect(Rect2(base + Vector2(3, 6 - stride), Vector2(5, 12)), pants)
	canvas.draw_rect(Rect2(base + Vector2(-10, 17 + stride), Vector2(8, 4)), hero["shoes"])
	canvas.draw_rect(Rect2(base + Vector2(2, 17 - stride), Vector2(8, 4)), hero["shoes"])
	canvas.draw_rect(Rect2(base + Vector2(-body_width * 0.5, -3), Vector2(body_width, 22)), outline)
	canvas.draw_rect(Rect2(base + Vector2(-body_width * 0.5 + 3, -1), Vector2(body_width - 6, 17)), shirt)
	if str(equipment.get("shirt", "TSHIRT")) == "ARMOR":
		canvas.draw_rect(Rect2(base + Vector2(-10, 1), Vector2(20, 10)), Color(0.25, 0.30, 0.38))
	if str(equipment.get("jacket", "NONE")) == "DENIM":
		canvas.draw_rect(Rect2(base + Vector2(-body_width * 0.5 + 2, 0), Vector2(5, 16)), Color(0.20, 0.40, 0.65))
		canvas.draw_rect(Rect2(base + Vector2(body_width * 0.5 - 7, 0), Vector2(5, 16)), Color(0.20, 0.40, 0.65))
	elif str(equipment.get("jacket", "NONE")) == "ARMOR":
		canvas.draw_rect(Rect2(base + Vector2(-body_width * 0.5 + 2, 0), Vector2(body_width - 4, 7)), Color(0.30, 0.34, 0.40))
	if str(equipment.get("shirt", "TSHIRT")) == "HOODIE":
		canvas.draw_arc(base + Vector2(0, -5), 12.0, PI, TAU, 16, shirt, 4.0, true)
	var aim := facing.normalized()
	if aim.length_squared() == 0.0:
		aim = Vector2.RIGHT
	var hand := base + aim * 18.0 + Vector2(0, 3)
	canvas.draw_line(base + Vector2(-8, 2), hand, outline, 7.0, true)
	canvas.draw_line(base + Vector2(-8, 2), hand, skin, 4.0, true)
	canvas.draw_line(base + Vector2(8, 2), base + aim * 12.0 + Vector2(0, 5), outline, 7.0, true)
	canvas.draw_line(base + Vector2(8, 2), base + aim * 12.0 + Vector2(0, 5), skin, 4.0, true)
	if str(equipment.get("tattoo", "NONE")) == "STAR":
		canvas.draw_circle(base + Vector2(-10, 4), 2.5, Color(0.95, 0.75, 0.25))
	elif str(equipment.get("tattoo", "NONE")) == "BOLT":
		canvas.draw_line(base + Vector2(-12, 0), base + Vector2(-8, 8), Color(0.95, 0.75, 0.25), 2.0, true)
	if not weapon.is_empty():
		var weapon_color := GameDataScript.rarity_color(str(weapon["rarity"]))
		canvas.draw_line(hand, hand + aim * (22.0 if str(weapon["type"]) == "melee" else 16.0), outline, 6.0, true)
		canvas.draw_line(hand, hand + aim * (20.0 if str(weapon["type"]) == "melee" else 14.0), weapon_color, 3.0, true)
	var hair: Color = hero["hair"]
	var hair_style := int(hero.get("hair_style", 0))
	if hair_style != 3:
		canvas.draw_arc(base + Vector2(0, -12), 10.0, PI, TAU, 18, hair, 5.0, true)
	if hair_style == 1:
		canvas.draw_line(base + Vector2(-8, -18), base + Vector2(-12, -4), hair, 4.0, true)
	elif hair_style == 2:
		canvas.draw_circle(base + Vector2(0, -20), 5.0, hair)
	var hat := str(equipment.get("hat", "NONE"))
	if hat != "NONE":
		var hat_color := Color(0.25, 0.35, 0.65) if hat == "POLICE" else Color(0.95, 0.55, 0.20)
		if hat == "BEANIE":
			hat_color = Color(0.75, 0.25, 0.40)
		canvas.draw_rect(Rect2(base + Vector2(-12, -22), Vector2(24, 6)), hat_color)
		canvas.draw_rect(Rect2(base + Vector2(-8, -28), Vector2(16, 7)), hat_color)
	var glasses := str(equipment.get("glasses", "NONE"))
	var face := int(hero.get("face", 0))
	if glasses != "NONE" or face == 2:
		var lens_color := Color(0.05, 0.08, 0.12) if glasses != "VISOR" else Color(0.20, 0.85, 1.0)
		canvas.draw_rect(Rect2(base + Vector2(-9, -13), Vector2(18, 4)), lens_color)
		canvas.draw_line(base + Vector2(-7, -12), base + Vector2(7, -12), Color(0.40, 0.90, 1.0), 1.0)
	else:
		canvas.draw_circle(base + Vector2(-4, -11), 1.3, outline)
		canvas.draw_circle(base + Vector2(4, -11), 1.3, outline)
		if face == 1:
			canvas.draw_line(base + Vector2(-3, -6), base + Vector2(4, -7), outline, 1.0, true)
	var mask := str(equipment.get("mask", "NONE"))
	if mask == "BANDANA":
		canvas.draw_rect(Rect2(base + Vector2(-9, -7), Vector2(18, 6)), Color(0.85, 0.20, 0.25))
	elif mask == "RESPIRATOR":
		canvas.draw_rect(Rect2(base + Vector2(-8, -7), Vector2(16, 7)), Color(0.85, 0.88, 0.92))
		canvas.draw_circle(base + Vector2(0, -4), 3.0, Color(0.25, 0.30, 0.35))
	var visual: Dictionary = hero["visual_state"]
	if float(visual.get("blood", 0.0)) > 0.0:
		canvas.draw_circle(base + Vector2(7, 4), 3.0, Color(0.75, 0.10, 0.15, float(visual["blood"])))
	if float(visual.get("soot", 0.0)) > 0.0:
		canvas.draw_circle(base + Vector2(-5, -2), 4.0, Color(0.08, 0.08, 0.10, float(visual.get("soot", 0.0))))
	if show_health and not dead:
		var ratio := clampf(float(hero["health"]) / float(hero["max_health"]), 0.0, 1.0)
		canvas.draw_rect(Rect2(pos + Vector2(-18, -38), Vector2(36, 4)), Color(0.08, 0.08, 0.12))
		canvas.draw_rect(Rect2(pos + Vector2(-18, -38), Vector2(36 * ratio, 4)), Color(0.40, 1.0, 0.55))
