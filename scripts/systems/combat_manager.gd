extends RefCounted

class_name CombatManager

const MAX_PROJECTILES: int = 32
const MAX_POOL: int = 40

var projectiles: Array = []
var projectile_pool: Array = []
var rng := RandomNumberGenerator.new()


func _init() -> void:
	rng.randomize()


func fire(origin: Vector2, direction: Vector2, speed: float, damage: float, kind: String, owner_team: String = "player") -> bool:
	if projectiles.size() >= MAX_PROJECTILES or direction.length_squared() < 0.001:
		return false
	var projectile: Dictionary
	if projectile_pool.is_empty():
		projectile = {}
	else:
		projectile = projectile_pool.pop_back()
	var life := 1.1
	if kind == "bullet":
		life = 0.85
	elif kind == "rock":
		life = 0.65
	elif kind == "molotov":
		life = 0.8
	else:
		life = 0.9
	projectile["pos"] = origin
	projectile["vel"] = direction.normalized() * speed
	projectile["life"] = life
	projectile["damage"] = damage
	projectile["kind"] = kind
	projectile["owner"] = owner_team
	projectile["color"] = Color(1.0, 0.85, 0.30) if kind == "bullet" else Color(0.95, 0.35, 0.20)
	projectiles.append(projectile)
	return true


func update_projectiles(delta: float) -> Array:
	var expired: Array = []
	for i in range(projectiles.size() - 1, -1, -1):
		var projectile: Dictionary = projectiles[i]
		projectile["pos"] = projectile["pos"] + projectile["vel"] * delta
		projectile["life"] = float(projectile["life"]) - delta
		if float(projectile["life"]) <= 0.0:
			expired.append(projectile)
			remove_at(i)
	return expired


func remove_at(index: int) -> Dictionary:
	if index < 0 or index >= projectiles.size():
		return {}
	var projectile: Dictionary = projectiles[index]
	projectiles.remove_at(index)
	if projectile_pool.size() < MAX_POOL:
		projectile_pool.append(projectile)
	return projectile


func clear() -> void:
	projectiles.clear()
	projectile_pool.clear()
