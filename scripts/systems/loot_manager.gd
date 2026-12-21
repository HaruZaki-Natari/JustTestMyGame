extends RefCounted

class_name LootManager

const GameDataScript = preload("res://scripts/core/game_data.gd")
const MAX_PICKUPS: int = 40

var pickups: Array = []
var rng := RandomNumberGenerator.new()


func _init() -> void:
	rng.randomize()


func spawn_random(pos: Vector2, luck: int = 5, forced_rarity: String = "") -> Dictionary:
	var rolled: Dictionary = GameDataScript.random_loot(rng, luck, forced_rarity)
	return spawn_loot(pos, rolled)


func spawn_loot(pos: Vector2, rolled: Dictionary) -> Dictionary:
	if rolled.is_empty():
		return {}
	if pickups.size() >= MAX_PICKUPS:
		pickups.remove_at(0)
	var pickup := {
		"pos": pos,
		"kind": str(rolled.get("kind", "item")),
		"data": rolled.get("data", {}).duplicate(true),
		"rarity": str(rolled.get("rarity", "Common")),
		"age": 0.0
	}
	pickups.append(pickup)
	return pickup


func spawn_item(pos: Vector2, item_id: String, rarity: String = "") -> Dictionary:
	var item: Dictionary = GameDataScript.item_by_id(item_id)
	if not rarity.is_empty():
		item["rarity"] = rarity
	return spawn_loot(pos, {"kind": "item", "data": item, "rarity": rarity if not rarity.is_empty() else str(item["rarity"])})


func spawn_weapon(pos: Vector2, weapon_id: String, rarity: String = "") -> Dictionary:
	var weapon: Dictionary = GameDataScript.weapon_by_id(weapon_id)
	if not rarity.is_empty():
		weapon["rarity"] = rarity
	return spawn_loot(pos, {"kind": "weapon", "data": weapon, "rarity": rarity if not rarity.is_empty() else str(weapon["rarity"])})


func spawn_money(pos: Vector2, amount: int) -> Dictionary:
	return spawn_loot(pos, {"kind": "money", "data": {"amount": amount}, "rarity": "Uncommon"})


func update_loot(delta: float) -> void:
	for pickup in pickups:
		pickup["age"] = float(pickup["age"]) + delta


func nearest_index(point: Vector2, max_distance: float = 75.0) -> int:
	var best_index := -1
	var best_distance := max_distance
	for i in range(pickups.size()):
		var distance: float = point.distance_to(pickups[i]["pos"])
		if distance < best_distance:
			best_distance = distance
			best_index = i
	return best_index


func remove_at(index: int) -> Dictionary:
	if index < 0 or index >= pickups.size():
		return {}
	var pickup: Dictionary = pickups[index]
	pickups.remove_at(index)
	return pickup


func clear() -> void:
	pickups.clear()


func draw_pickups(canvas: CanvasItem, view_rect: Rect2) -> void:
	for pickup in pickups:
		var pos: Vector2 = pickup["pos"]
		if not view_rect.grow(40.0).has_point(pos):
			continue
		var bob := sin(float(pickup["age"]) * 4.0) * 3.0
		var color := GameDataScript.rarity_color(str(pickup["rarity"]))
		canvas.draw_circle(pos + Vector2(0, 10), 12.0, Color(0.02, 0.03, 0.08, 0.35))
		canvas.draw_rect(Rect2(pos + Vector2(-8, -8 + bob), Vector2(16, 16)), color)
		canvas.draw_rect(Rect2(pos + Vector2(-8, -8 + bob), Vector2(16, 16)), color.lightened(0.35), false, 2.0)
		if str(pickup["kind"]) == "money":
			canvas.draw_circle(pos + Vector2(0, bob), 4.0, Color(1.0, 0.90, 0.30))
