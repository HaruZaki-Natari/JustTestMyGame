extends RefCounted

class_name City

var world_size: float = 3000.0
var buildings: Array = []
var props: Array = []
var vehicles: Array = []
var rng := RandomNumberGenerator.new()
var destroyed_total: int = 0


func generate(seed_value: int = 7331) -> void:
	buildings.clear()
	props.clear()
	vehicles.clear()
	destroyed_total = 0
	rng.seed = seed_value
	var district_colors: Array = [
		Color(0.32, 0.25, 0.16), Color(0.30, 0.16, 0.14), Color(0.12, 0.28, 0.30),
		Color(0.20, 0.22, 0.28), Color(0.14, 0.28, 0.18)
	]
	for row in range(5):
		for col in range(5):
			var center := Vector2(300.0 + float(col) * 600.0, 300.0 + float(row) * 600.0)
			var size := Vector2(rng.randf_range(250.0, 390.0), rng.randf_range(220.0, 350.0))
			var rect := Rect2(center - size * 0.5, size)
			var hp := rng.randf_range(90.0, 170.0)
			buildings.append({
				"rect": rect, "hp": hp, "max_hp": hp, "destroyed": false,
				"color": district_colors[col], "district": col, "kind": "building"
			})
	# Street furniture and destructible props are intentionally limited in number.
	for i in range(42):
		var pos := find_open_point(Vector2(rng.randf_range(100.0, world_size - 100.0), rng.randf_range(100.0, world_size - 100.0)), 20.0)
		var kinds: Array = ["TRASH", "FURNITURE", "BARRIER", "CRATE"]
		var kind: String = str(kinds[rng.randi() % kinds.size()])
		props.append({
			"pos": pos, "kind": kind, "hp": 25.0 if kind != "CRATE" else 45.0,
			"max_hp": 25.0 if kind != "CRATE" else 45.0, "destroyed": false,
			"color": Color(0.45, 0.65, 0.35) if kind == "TRASH" else Color(0.65, 0.45, 0.25)
		})
	for i in range(10):
		var pos := find_open_point(Vector2(rng.randf_range(180.0, world_size - 180.0), rng.randf_range(180.0, world_size - 180.0)), 30.0)
		var hp := rng.randf_range(100.0, 180.0)
		vehicles.append({
			"pos": pos, "hp": hp, "max_hp": hp, "destroyed": false, "occupied": false,
			"color": Color(0.85, 0.25, 0.30) if i % 3 == 0 else Color(0.25, 0.55, 0.85),
			"kind": "CAR" if i % 2 == 0 else "VAN", "angle": rng.randf_range(0.0, TAU)
		})


func find_open_point(around: Vector2, radius: float = 20.0) -> Vector2:
	for attempt in range(24):
		var candidate := around
		if attempt > 0:
			var angle := rng.randf_range(0.0, TAU)
			candidate += Vector2.RIGHT.rotated(angle) * rng.randf_range(40.0, 240.0)
		candidate.x = clampf(candidate.x, 40.0, world_size - 40.0)
		candidate.y = clampf(candidate.y, 40.0, world_size - 40.0)
		if not is_blocked(candidate, radius):
			return candidate
	return Vector2(600.0, 600.0)


func is_blocked(point: Vector2, radius: float = 12.0) -> bool:
	for b in buildings:
		if not bool(b["destroyed"]):
			var rect: Rect2 = b["rect"]
			if rect.grow(radius).has_point(point):
				return true
	for p in props:
		if not bool(p["destroyed"]) and str(p["kind"]) == "CRATE":
			if point.distance_to(p["pos"]) < radius + 14.0:
				return true
	return false


func move_with_collision(from_pos: Vector2, amount: Vector2, radius: float = 12.0) -> Vector2:
	var result := from_pos
	var next_x := Vector2(result.x + amount.x, result.y)
	if not is_blocked(next_x, radius):
		result.x = next_x.x
	var next_y := Vector2(result.x, result.y + amount.y)
	if not is_blocked(next_y, radius):
		result.y = next_y.y
	result.x = clampf(result.x, 30.0, world_size - 30.0)
	result.y = clampf(result.y, 30.0, world_size - 30.0)
	return result


func damage_area(center: Vector2, radius: float, damage: float) -> Array:
	var drops: Array = []
	for i in range(buildings.size() - 1, -1, -1):
		var b: Dictionary = buildings[i]
		if bool(b["destroyed"]):
			continue
		var rect: Rect2 = b["rect"]
		if center.distance_to(rect.get_center()) <= radius + maxf(rect.size.x, rect.size.y) * 0.35:
			b["hp"] = float(b["hp"]) - damage
			if float(b["hp"]) <= 0.0:
				b["destroyed"] = true
				destroyed_total += 1
				drops.append({"pos": rect.get_center(), "kind": "building", "rarity": "Uncommon"})
	for i in range(props.size() - 1, -1, -1):
		var p: Dictionary = props[i]
		if bool(p["destroyed"]):
			continue
		if center.distance_to(p["pos"]) <= radius + 18.0:
			p["hp"] = float(p["hp"]) - damage
			if float(p["hp"]) <= 0.0:
				p["destroyed"] = true
				destroyed_total += 1
				drops.append({"pos": p["pos"], "kind": str(p["kind"]), "rarity": "Common"})
	for i in range(vehicles.size() - 1, -1, -1):
		var v: Dictionary = vehicles[i]
		if bool(v["destroyed"]):
			continue
		if center.distance_to(v["pos"]) <= radius + 24.0:
			v["hp"] = float(v["hp"]) - damage
			if float(v["hp"]) <= 0.0:
				v["destroyed"] = true
				v["occupied"] = false
				destroyed_total += 1
				drops.append({"pos": v["pos"], "kind": "VEHICLE", "rarity": "Rare"})
	return drops


func nearest_vehicle(point: Vector2, max_distance: float = 100.0) -> Dictionary:
	var best: Dictionary = {}
	var best_distance := max_distance
	for v in vehicles:
		if bool(v["destroyed"]) or bool(v["occupied"]):
			continue
		var distance: float = point.distance_to(v["pos"])
		if distance < best_distance:
			best_distance = distance
			best = v
	return best


func enter_vehicle(vehicle: Dictionary) -> void:
	vehicle["occupied"] = true


func exit_vehicle(vehicle: Dictionary) -> void:
	vehicle["occupied"] = false


func damage_vehicle(vehicle: Dictionary, amount: float) -> bool:
	vehicle["hp"] = float(vehicle["hp"]) - amount
	if float(vehicle["hp"]) <= 0.0:
		vehicle["destroyed"] = true
		vehicle["occupied"] = false
		destroyed_total += 1
		return true
	return false


func repair_vehicle(vehicle: Dictionary) -> void:
	vehicle["hp"] = float(vehicle["max_health"]) if vehicle.has("max_health") else float(vehicle["max_hp"])
	vehicle["destroyed"] = false


func random_spawn_point(around: Vector2, min_distance: float = 350.0, max_distance: float = 650.0) -> Vector2:
	var angle := rng.randf_range(0.0, TAU)
	var distance := rng.randf_range(min_distance, max_distance)
	var point := around + Vector2.RIGHT.rotated(angle) * distance
	point.x = clampf(point.x, 50.0, world_size - 50.0)
	point.y = clampf(point.y, 50.0, world_size - 50.0)
	return point


func random_loot_point() -> Vector2:
	return Vector2(rng.randf_range(100.0, world_size - 100.0), rng.randf_range(100.0, world_size - 100.0))


func draw_city(canvas: CanvasItem, view_rect: Rect2) -> void:
	canvas.draw_rect(Rect2(0, 0, world_size, world_size), Color(0.035, 0.045, 0.09))
	for i in range(6):
		var p := float(i) * 600.0
		canvas.draw_line(Vector2(p, 0), Vector2(p, world_size), Color(0.10, 0.12, 0.20), 110.0)
		canvas.draw_line(Vector2(0, p), Vector2(world_size, p), Color(0.10, 0.12, 0.20), 110.0)
	for b in buildings:
		var rect: Rect2 = b["rect"]
		if not view_rect.intersects(rect.grow(40.0)):
			continue
		var color: Color = b["color"]
		if bool(b["destroyed"]):
			canvas.draw_rect(rect, Color(0.16, 0.14, 0.16))
			for j in range(5):
				var rubble := rect.position + Vector2(20.0 + float(j) * 37.0, 25.0 + float(j % 2) * 45.0)
				canvas.draw_rect(Rect2(rubble, Vector2(24, 16)), Color(0.30, 0.27, 0.28))
			continue
		canvas.draw_rect(rect, color)
		canvas.draw_rect(rect, color.lightened(0.25), false, 3.0)
		var ratio := clampf(float(b["hp"]) / float(b["max_hp"]), 0.0, 1.0)
		for wx in range(3):
			for wy in range(2):
				var wp := rect.position + Vector2(22.0 + float(wx) * 58.0, 25.0 + float(wy) * 62.0)
				if wp.x + 22.0 < rect.position.x + rect.size.x and wp.y + 14.0 < rect.position.y + rect.size.y:
					canvas.draw_rect(Rect2(wp, Vector2(22, 14)), Color(1.0, 0.72, 0.35, 0.72))
		if ratio < 0.55:
			canvas.draw_line(rect.position + Vector2(20, 20), rect.position + rect.size * 0.65, Color(0.05, 0.04, 0.08), 4.0)
	for p in props:
		var pos: Vector2 = p["pos"]
		if not view_rect.grow(50.0).has_point(pos):
			continue
		if bool(p["destroyed"]):
			canvas.draw_circle(pos, 10.0, Color(0.25, 0.22, 0.22))
			continue
		var color: Color = p["color"]
		match str(p["kind"]):
			"TRASH":
				canvas.draw_rect(Rect2(pos - Vector2(10, 12), Vector2(20, 24)), color)
				canvas.draw_rect(Rect2(pos - Vector2(12, 15), Vector2(24, 4)), color.lightened(0.25))
			"FURNITURE":
				canvas.draw_rect(Rect2(pos - Vector2(14, 10), Vector2(28, 20)), color)
				canvas.draw_line(pos + Vector2(-12, 8), pos + Vector2(-12, 18), color, 4.0)
				canvas.draw_line(pos + Vector2(12, 8), pos + Vector2(12, 18), color, 4.0)
			"BARRIER":
				canvas.draw_rect(Rect2(pos - Vector2(18, 7), Vector2(36, 14)), Color(1.0, 0.55, 0.20))
				canvas.draw_line(pos + Vector2(-12, -6), pos + Vector2(12, 6), Color(1, 1, 1), 3.0)
			_:
				canvas.draw_rect(Rect2(pos - Vector2(14, 14), Vector2(28, 28)), color)
				canvas.draw_rect(Rect2(pos - Vector2(14, 14), Vector2(28, 28)), color.lightened(0.3), false, 2.0)
	for v in vehicles:
		var pos: Vector2 = v["pos"]
		if not view_rect.grow(70.0).has_point(pos):
			continue
		var color: Color = v["color"]
		if bool(v["destroyed"]):
			canvas.draw_rect(Rect2(pos - Vector2(24, 13), Vector2(48, 26)), Color(0.18, 0.16, 0.18))
			canvas.draw_circle(pos + Vector2(12, -12), 7.0, Color(0.25, 0.25, 0.28, 0.5))
			continue
		canvas.draw_rect(Rect2(pos - Vector2(26, 14), Vector2(52, 28)), Color(0.03, 0.04, 0.08))
		canvas.draw_rect(Rect2(pos - Vector2(23, 11), Vector2(46, 22)), color)
		canvas.draw_rect(Rect2(pos - Vector2(8, 9), Vector2(18, 18)), Color(0.15, 0.25, 0.35))
		canvas.draw_circle(pos + Vector2(-16, 13), 5.0, Color(0.05, 0.05, 0.08))
		canvas.draw_circle(pos + Vector2(16, 13), 5.0, Color(0.05, 0.05, 0.08))
		if float(v["hp"]) / float(v["max_hp"]) < 0.45:
			canvas.draw_circle(pos + Vector2(8, -18), 6.0, Color(0.25, 0.25, 0.28, 0.55))
