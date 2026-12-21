extends RefCounted

const PROP_LIMIT: int = 42
const VEHICLE_LIMIT: int = 10
const TREE_LIMIT: int = 64
const DECAL_LIMIT: int = 48


var world_size: float = 3000.0
var buildings: Array = []
var props: Array = []
var vehicles: Array = []
var blocks: Array = []
var trees: Array = []
var lights: Array = []
var decals: Array = []
var rng := RandomNumberGenerator.new()
var destroyed_total: int = 0


func generate(seed_value: int = 7331) -> void:
	buildings.clear()
	props.clear()
	vehicles.clear()
	blocks.clear()
	trees.clear()
	lights.clear()
	decals.clear()
	destroyed_total = 0
	rng.seed = seed_value
	var grounds: Array = [
		Color(0.30, 0.27, 0.20), Color(0.25, 0.19, 0.17), Color(0.16, 0.29, 0.30),
		Color(0.20, 0.22, 0.27), Color(0.18, 0.32, 0.20)
	]
	var roof_colors: Array = [
		Color(0.56, 0.43, 0.25), Color(0.43, 0.25, 0.22), Color(0.20, 0.43, 0.45),
		Color(0.30, 0.34, 0.42), Color(0.25, 0.43, 0.27)
	]
	for row in range(5):
		for col in range(5):
			var district_index := posmod(col + row * 2, 5)
			var cell_origin := Vector2(float(col) * 600.0, float(row) * 600.0)
			var block_rect := Rect2(cell_origin + Vector2(74, 74), Vector2(452, 452))
			var roll := rng.randf()
			var is_park := roll < 0.14 or (district_index == 4 and roll < 0.28)
			var is_lot := roll > 0.91
			var block_kind := "PARK" if is_park else ("LOT" if is_lot else "BUILT")
			blocks.append({
				"rect": block_rect, "color": grounds[district_index],
				"district": district_index, "kind": block_kind
			})
			if not is_park and not is_lot:
				var style := "RESIDENCE"
				if district_index == 0:
					style = "LUXURY" if roll > 0.42 else "RESIDENCE"
				elif district_index == 1:
					style = "RESIDENCE"
				elif district_index == 2:
					style = "COMMERCIAL"
				elif district_index == 3:
					style = "INDUSTRIAL"
				else:
					style = "PARK_SIDE"
				var size := Vector2(rng.randf_range(190.0, 340.0), rng.randf_range(175.0, 320.0))
				if style == "INDUSTRIAL":
					size = Vector2(rng.randf_range(260.0, 370.0), rng.randf_range(220.0, 340.0))
				elif style == "COMMERCIAL":
					size = Vector2(rng.randf_range(230.0, 350.0), rng.randf_range(200.0, 310.0))
				var center := cell_origin + Vector2(300, 300) + Vector2(rng.randf_range(-35.0, 35.0), rng.randf_range(-35.0, 35.0))
				center.x = clampf(center.x, block_rect.position.x + size.x * 0.5 + 8.0, block_rect.position.x + block_rect.size.x - size.x * 0.5 - 8.0)
				center.y = clampf(center.y, block_rect.position.y + size.y * 0.5 + 8.0, block_rect.position.y + block_rect.size.y - size.y * 0.5 - 8.0)
				var rect := Rect2(center - size * 0.5, size)
				var hp := rng.randf_range(90.0, 180.0)
				var base_color: Color = roof_colors[district_index]
				var shade := rng.randf_range(-0.08, 0.12)
				base_color = base_color.lightened(shade) if shade >= 0.0 else base_color.darkened(-shade)
				var building := {
					"rect": rect, "hp": hp, "max_hp": hp, "destroyed": false,
					"color": base_color, "roof_color": base_color.lightened(0.12),
					"district": district_index, "kind": "building", "style": style
				}
				building["interior"] = _make_interior(building)
				buildings.append(building)
	for i in range(PROP_LIMIT):
		var pos := find_open_point(Vector2(rng.randf_range(100.0, world_size - 100.0), rng.randf_range(100.0, world_size - 100.0)), 20.0)
		var kinds: Array = ["TRASH", "FURNITURE", "BARRIER", "CRATE", "BENCH", "PLANT", "DUMPSTER", "SIGN"]
		var kind := str(kinds[rng.randi() % kinds.size()])
		var hp := 25.0
		if kind == "CRATE" or kind == "DUMPSTER":
			hp = 45.0
		props.append({
			"pos": pos, "kind": kind, "hp": hp, "max_hp": hp, "destroyed": false,
			"color": _prop_color(kind), "angle": rng.randf_range(-0.25, 0.25)
		})
	for i in range(VEHICLE_LIMIT):
		# Ambient cars use road intersections as waypoints, so they move without
		# adding a physics system or changing the base vehicle count.
		var intersection := Vector2(float(1 + i % 4) * 600.0, float(1 + (i * 3) % 4) * 600.0)
		var axis := "H" if i % 3 == 0 else "V"
		var direction := 1.0 if i % 2 == 0 else -1.0
		var pos := intersection + (Vector2(0, -22.0 * direction) if axis == "H" else Vector2(22.0 * direction, 0))
		var hp := rng.randf_range(100.0, 180.0)
		var colors: Array = [Color(0.85, 0.25, 0.30), Color(0.25, 0.55, 0.85), Color(0.90, 0.62, 0.20), Color(0.35, 0.70, 0.48)]
		var autonomous := i % 4 != 0
		var vehicle := {
			"pos": pos, "hp": hp, "max_hp": hp, "destroyed": false, "occupied": autonomous,
			"color": colors[i % colors.size()], "kind": "CAR" if i % 3 != 0 else "VAN",
			"angle": 0.0 if axis == "H" else PI * 0.5,
			"autonomous": autonomous, "driver": "CIVILIAN" if autonomous else "",
			"speed": rng.randf_range(75.0, 125.0), "wheel_phase": float(i) * 0.7,
			"route": [], "route_index": 0
		}
		vehicle["route"] = _make_vehicle_route(vehicle)
		vehicles.append(vehicle)
	_generate_decor()


func _generate_decor() -> void:
	for row in range(6):
		for col in range(6):
			if (row + col) % 2 == 0:
				lights.append({"pos": Vector2(float(col) * 600.0 + 56.0, float(row) * 600.0 + 56.0), "phase": float(row * 6 + col)})
	for block in blocks:
		if trees.size() >= TREE_LIMIT:
			break
		var rect: Rect2 = block["rect"]
		var count := 5 if str(block["kind"]) == "PARK" else (2 if str(block["kind"]) == "LOT" else 1)
		for i in range(count):
			if trees.size() >= TREE_LIMIT:
				break
			var pos := Vector2(rng.randf_range(rect.position.x + 24.0, rect.position.x + rect.size.x - 24.0), rng.randf_range(rect.position.y + 24.0, rect.position.y + rect.size.y - 24.0))
			if not is_blocked(pos, 14.0):
				trees.append({"pos": pos, "size": rng.randf_range(0.75, 1.35), "tone": rng.randi() % 3})
	for i in range(DECAL_LIMIT):
		var vertical := i % 2 == 0
		var road_index: int = int(i / 2) % 6
		var along := rng.randf_range(40.0, world_size - 40.0)
		var road_pos := float(road_index) * 600.0 + (68.0 if i % 4 == 0 else -68.0)
		var pos := Vector2(road_pos, along) if vertical else Vector2(along, road_pos)
		decals.append({"pos": pos, "kind": "MANHOLE" if i % 9 == 0 else "CRACK", "size": rng.randf_range(0.7, 1.4), "angle": rng.randf_range(0.0, TAU)})


func normalize_loaded() -> void:
	# Fill fields introduced by the visual overhaul without changing saved collision data.
	for b in buildings:
		if not b.has("roof_color"):
			b["roof_color"] = b.get("color", Color(0.35, 0.35, 0.35)).lightened(0.12)
		if not b.has("style"):
			b["style"] = "RESIDENCE"
		if not b.has("district"):
			b["district"] = 0
		if not b.has("interior") or typeof(b["interior"]) != TYPE_DICTIONARY:
			b["interior"] = _make_interior(b)
	for p in props:
		if not p.has("color"):
			p["color"] = _prop_color(str(p.get("kind", "CRATE")))
		if not p.has("angle"):
			p["angle"] = 0.0
	for v in vehicles:
		if not v.has("angle"):
			v["angle"] = 0.0
		if not v.has("max_hp"):
			v["max_hp"] = v.get("hp", 100.0)
		if not v.has("autonomous"):
			v["autonomous"] = false
		if not v.has("driver"):
			v["driver"] = "CIVILIAN" if bool(v.get("occupied", false)) else ""
		if not v.has("speed"):
			v["speed"] = 95.0
		if not v.has("wheel_phase"):
			v["wheel_phase"] = 0.0
		if not v.has("route") or typeof(v["route"]) != TYPE_ARRAY or v["route"].is_empty():
			v["route"] = _make_vehicle_route(v)
		if not v.has("route_index"):
			v["route_index"] = 0
	for block in blocks:
		var rect: Rect2 = block["rect"]
		for b in buildings:
			if rect.intersects(b["rect"]) and str(block["kind"]) != "BUILT":
				block["kind"] = "BUILT"
				break
	trees.clear()
	lights.clear()
	decals.clear()
	_generate_decor()
	destroyed_total = 0
	for b in buildings:
		if bool(b.get("destroyed", false)):
			destroyed_total += 1
	for p in props:
		if bool(p.get("destroyed", false)):
			destroyed_total += 1
	for v in vehicles:
		if bool(v.get("destroyed", false)):
			destroyed_total += 1


func _prop_color(kind: String) -> Color:
	match kind:
		"TRASH", "DUMPSTER":
			return Color(0.28, 0.48, 0.32)
		"BARRIER", "SIGN":
			return Color(0.95, 0.52, 0.18)
		"PLANT":
			return Color(0.25, 0.58, 0.28)
		"BENCH":
			return Color(0.48, 0.30, 0.18)
		_:
			return Color(0.58, 0.40, 0.24)


func _make_interior(building: Dictionary) -> Dictionary:
	var rect: Rect2 = building.get("rect", Rect2())
	var style := str(building.get("style", "RESIDENCE"))
	var variant := posmod(int(absf(rect.position.x)) + int(absf(rect.position.y)), 4)
	var floors: Array = [Color(0.48, 0.36, 0.25), Color(0.40, 0.45, 0.48), Color(0.52, 0.42, 0.32), Color(0.36, 0.42, 0.38)]
	var walls: Array = [Color(0.72, 0.66, 0.54), Color(0.62, 0.70, 0.72), Color(0.76, 0.62, 0.48), Color(0.58, 0.66, 0.60)]
	var rugs: Array = [Color(0.55, 0.20, 0.24), Color(0.20, 0.42, 0.55), Color(0.62, 0.45, 0.20), Color(0.32, 0.50, 0.35)]
	var inner := rect.grow(-18.0)
	var furniture: Array = []
	if style == "LUXURY" or style == "RESIDENCE" or style == "PARK_SIDE":
		furniture.append({"kind": "BED", "rect": Rect2(inner.position + Vector2(8, 8), Vector2(60, 42))})
		furniture.append({"kind": "SOFA", "rect": Rect2(Vector2(inner.end.x - 78, inner.end.y - 48), Vector2(70, 34))})
	else:
		furniture.append({"kind": "COUNTER", "rect": Rect2(Vector2(inner.end.x - 74, inner.position.y + 8), Vector2(66, 30))})
		furniture.append({"kind": "CRATE", "rect": Rect2(inner.position + Vector2(10, inner.size.y - 44), Vector2(34, 30))})
	furniture.append({"kind": "TABLE", "rect": Rect2(inner.get_center() - Vector2(28, 18), Vector2(56, 36))})
	furniture.append({"kind": "PLANT", "rect": Rect2(inner.position + Vector2(10, inner.size.y - 42), Vector2(24, 24))})
	return {
		"floor": floors[variant], "wall": walls[variant], "rug": rugs[variant],
		"furniture": furniture, "style": style
	}


func _road_neighbors(col: int, row: int) -> Array:
	var options: Array = []
	for delta_value in [Vector2i(1, 0), Vector2i(-1, 0), Vector2i(0, 1), Vector2i(0, -1)]:
		var delta: Vector2i = delta_value
		var next_col: int = col + delta.x
		var next_row: int = row + delta.y
		if next_col >= 1 and next_col <= 4 and next_row >= 1 and next_row <= 4:
			options.append(Vector2i(next_col, next_row))
	return options


func _make_vehicle_route(vehicle: Dictionary) -> Array:
	var pos: Vector2 = vehicle.get("pos", Vector2(600, 600))
	var col := clampi(int(round(pos.x / 600.0)), 1, 4)
	var row := clampi(int(round(pos.y / 600.0)), 1, 4)
	var options := _road_neighbors(col, row)
	if options.is_empty():
		return [pos]
	var next: Vector2i = options[rng.randi() % options.size()]
	return [Vector2(float(next.x) * 600.0, float(next.y) * 600.0)]


func _advance_vehicle_route(vehicle: Dictionary) -> void:
	var target: Vector2 = vehicle.get("pos", Vector2(600, 600))
	if not vehicle.get("route", []).is_empty():
		var route_index := clampi(int(vehicle.get("route_index", 0)), 0, vehicle["route"].size() - 1)
		vehicle["route_index"] = route_index
		target = vehicle["route"][route_index]
	var col := clampi(int(round(target.x / 600.0)), 1, 4)
	var row := clampi(int(round(target.y / 600.0)), 1, 4)
	var options := _road_neighbors(col, row)
	if options.is_empty():
		vehicle["route"] = [target]
		vehicle["route_index"] = 0
		return
	var next: Vector2i = options[rng.randi() % options.size()]
	vehicle["route"] = [Vector2(float(next.x) * 600.0, float(next.y) * 600.0)]
	vehicle["route_index"] = 0


func update_ambient_vehicles(delta: float) -> void:
	for vehicle in vehicles:
		if bool(vehicle.get("destroyed", false)) or not bool(vehicle.get("autonomous", false)) or str(vehicle.get("driver", "")) == "PLAYER":
			continue
		if vehicle.get("route", []).is_empty():
			vehicle["route"] = _make_vehicle_route(vehicle)
			vehicle["route_index"] = 0
		var route_index := clampi(int(vehicle.get("route_index", 0)), 0, vehicle["route"].size() - 1)
		vehicle["route_index"] = route_index
		var target: Vector2 = vehicle["route"][route_index]
		var to_target: Vector2 = target - vehicle["pos"]
		if to_target.length() < 16.0:
			_advance_vehicle_route(vehicle)
			continue
		var desired := to_target.normalized()
		vehicle["angle"] = lerp_angle(float(vehicle.get("angle", 0.0)), desired.angle(), minf(1.0, delta * 4.0))
		var speed := float(vehicle.get("speed", 95.0))
		var motion := desired * speed * delta
		var old_pos: Vector2 = vehicle["pos"]
		var next_pos := move_with_collision(old_pos, motion, 18.0)
		if next_pos.distance_to(old_pos + motion) > 1.0:
			_advance_vehicle_route(vehicle)
			vehicle["speed"] = speed * 0.35
		else:
			vehicle["pos"] = next_pos
		vehicle["wheel_phase"] = float(vehicle.get("wheel_phase", 0.0)) + speed * delta * 0.12


func nearest_prop(point: Vector2, max_distance: float = 100.0) -> Dictionary:
	var best: Dictionary = {}
	var best_distance := max_distance
	for prop in props:
		if bool(prop.get("destroyed", false)):
			continue
		var distance: float = point.distance_to(prop["pos"])
		if distance < best_distance:
			best_distance = distance
			best = prop
	return best


func destroy_prop(prop: Dictionary) -> bool:
	if prop.is_empty() or bool(prop.get("destroyed", false)):
		return false
	prop["destroyed"] = true
	destroyed_total += 1
	return true


func building_door(building: Dictionary) -> Vector2:
	var rect: Rect2 = building["rect"]
	return Vector2(rect.get_center().x, rect.end.y - 14.0)


func building_inside_point(building: Dictionary) -> Vector2:
	var rect: Rect2 = building["rect"]
	return Vector2(rect.get_center().x, rect.end.y - 44.0)


func building_exit_point(building: Dictionary) -> Vector2:
	var rect: Rect2 = building["rect"]
	return Vector2(rect.get_center().x, rect.end.y + 34.0)


func nearest_building_door(point: Vector2, max_distance: float = 100.0) -> int:
	var best := -1
	var best_distance := max_distance
	for i in range(buildings.size()):
		var building: Dictionary = buildings[i]
		if bool(building.get("destroyed", false)):
			continue
		var distance: float = point.distance_to(building_door(building))
		if distance < best_distance:
			best_distance = distance
			best = i
	return best


func nearest_craft_station(point: Vector2, max_distance: float = 100.0) -> int:
	var index := nearest_building_door(point, max_distance)
	if index < 0:
		return -1
	var style := str(buildings[index].get("style", "RESIDENCE"))
	return index if style == "COMMERCIAL" or style == "INDUSTRIAL" else -1


func move_with_interior_collision(building: Dictionary, from_pos: Vector2, amount: Vector2, radius: float = 12.0) -> Vector2:
	var rect: Rect2 = building["rect"]
	var inner := rect.grow(-18.0 - radius)
	var result := from_pos + amount
	result.x = clampf(result.x, inner.position.x, inner.end.x)
	result.y = clampf(result.y, inner.position.y, inner.end.y)
	return result


func ram_wall(from_pos: Vector2, desired_pos: Vector2, radius: float, impact_speed: float) -> Dictionary:
	for building in buildings:
		if bool(building.get("destroyed", false)):
			continue
		var rect: Rect2 = building["rect"]
		var expanded := rect.grow(radius)
		if not expanded.has_point(desired_pos) and not expanded.has_point(from_pos):
			continue
		var damage := clampf((impact_speed - 100.0) * 0.55, 10.0, 120.0)
		building["hp"] = float(building.get("hp", 100.0)) - damage
		var destroyed := float(building["hp"]) <= 0.0
		if destroyed:
			building["destroyed"] = true
			destroyed_total += 1
		return {
			"hit": true, "destroyed": destroyed, "building": building,
			"pos": desired_pos, "damage": damage
		}
	return {}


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


func nearest_vehicle(point: Vector2, max_distance: float = 100.0, include_occupied: bool = false) -> Dictionary:
	var best: Dictionary = {}
	var best_distance := max_distance
	for v in vehicles:
		if bool(v["destroyed"]) or (bool(v["occupied"]) and not include_occupied):
			continue
		var distance: float = point.distance_to(v["pos"])
		if distance < best_distance:
			best_distance = distance
			best = v
	return best


func enter_vehicle(vehicle: Dictionary) -> void:
	vehicle["occupied"] = true
	vehicle["driver"] = "PLAYER"
	vehicle["autonomous"] = false


func exit_vehicle(vehicle: Dictionary) -> void:
	vehicle["occupied"] = false
	vehicle["driver"] = ""
	vehicle["autonomous"] = false


func damage_vehicle(vehicle: Dictionary, amount: float) -> bool:
	vehicle["hp"] = float(vehicle["hp"]) - amount
	if float(vehicle["hp"]) <= 0.0:
		vehicle["destroyed"] = true
		vehicle["occupied"] = false
		destroyed_total += 1
		return true
	return false


func repair_vehicle(vehicle: Dictionary) -> void:
	vehicle["hp"] = float(vehicle["max_hp"])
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
	canvas.draw_rect(Rect2(0, 0, world_size, world_size), Color(0.12, 0.19, 0.15))
	_draw_roads(canvas, view_rect)
	for block in blocks:
		var rect: Rect2 = block["rect"]
		if view_rect.intersects(rect.grow(30.0)):
			_draw_block(canvas, block)
	for decal in decals:
		var pos: Vector2 = decal["pos"]
		if view_rect.grow(30.0).has_point(pos):
			_draw_decal(canvas, decal)
	for b in buildings:
		var rect: Rect2 = b["rect"]
		if view_rect.intersects(rect.grow(50.0)):
			_draw_building(canvas, b)
	for tree in trees:
		var pos: Vector2 = tree["pos"]
		if view_rect.grow(60.0).has_point(pos):
			_draw_tree(canvas, tree)
	for light in lights:
		var pos: Vector2 = light["pos"]
		if view_rect.grow(60.0).has_point(pos):
			_draw_light(canvas, light)
	for p in props:
		var pos: Vector2 = p["pos"]
		if view_rect.grow(50.0).has_point(pos):
			_draw_prop(canvas, p)
	for v in vehicles:
		var pos: Vector2 = v["pos"]
		if view_rect.grow(70.0).has_point(pos):
			_draw_vehicle(canvas, v)


func draw_interior(canvas: CanvasItem, building: Dictionary, _view_rect: Rect2) -> void:
	var rect: Rect2 = building["rect"]
	var interior: Dictionary = building.get("interior", {})
	if interior.is_empty():
		interior = _make_interior(building)
	var wall: Color = interior.get("wall", Color(0.70, 0.66, 0.56))
	var floor_color: Color = interior.get("floor", Color(0.48, 0.36, 0.25))
	canvas.draw_rect(rect.grow(18), Color(0.025, 0.035, 0.065, 0.65))
	canvas.draw_rect(rect, wall.darkened(0.28))
	var inner := rect.grow(-14.0)
	canvas.draw_rect(inner, floor_color)
	# Floorboards and a central rug make the interior readable from the top-down camera.
	for x in range(int(inner.position.x) + 24, int(inner.end.x), 32):
		canvas.draw_line(Vector2(float(x), inner.position.y), Vector2(float(x), inner.end.y), floor_color.darkened(0.16), 1.0, false)
	for y in range(int(inner.position.y) + 24, int(inner.end.y), 32):
		canvas.draw_line(Vector2(inner.position.x, float(y)), Vector2(inner.end.x, float(y)), floor_color.lightened(0.08), 1.0, false)
	var rug := Rect2(inner.get_center() - Vector2(inner.size.x * 0.22, inner.size.y * 0.18), Vector2(inner.size.x * 0.44, inner.size.y * 0.36))
	canvas.draw_rect(rug.grow(4), interior.get("rug", Color(0.55, 0.20, 0.24)).darkened(0.35))
	canvas.draw_rect(rug, interior.get("rug", Color(0.55, 0.20, 0.24)))
	canvas.draw_rect(rug.grow(-7), interior.get("rug", Color(0.55, 0.20, 0.24)).lightened(0.18), false, 2.0)
	for furniture in interior.get("furniture", []):
		_draw_interior_furniture(canvas, furniture)
	# Wall art, a lamp and an open doorway give each house its own lived-in detail.
	var art := Rect2(rect.get_center() + Vector2(-24, rect.position.y - rect.get_center().y + 22), Vector2(48, 24))
	canvas.draw_rect(art.grow(3), Color(0.16, 0.12, 0.10))
	canvas.draw_rect(art, Color(0.30, 0.65, 0.72))
	canvas.draw_circle(art.get_center() + Vector2(-10, 2), 6.0, Color(0.95, 0.72, 0.30))
	var lamp := inner.position + Vector2(inner.size.x * 0.5, 22)
	canvas.draw_circle(lamp, 24.0, Color(1.0, 0.78, 0.35, 0.10))
	canvas.draw_circle(lamp, 7.0, Color(1.0, 0.86, 0.48))
	var door := Rect2(Vector2(rect.get_center().x - 18, rect.end.y - 18), Vector2(36, 18))
	canvas.draw_rect(door, Color(0.10, 0.08, 0.08))
	canvas.draw_rect(Rect2(door.position + Vector2(4, 0), Vector2(28, 18)), floor_color.lightened(0.20))
	canvas.draw_line(Vector2(rect.position.x + 8, rect.end.y - 8), Vector2(rect.end.x - 8, rect.end.y - 8), wall.lightened(0.20), 3.0, false)


func _draw_interior_furniture(canvas: CanvasItem, furniture: Dictionary) -> void:
	var rect: Rect2 = furniture["rect"]
	var kind := str(furniture.get("kind", "TABLE"))
	match kind:
		"BED":
			_box(canvas, rect, Color(0.30, 0.20, 0.16), Color(0.10, 0.08, 0.08), 2.0)
			canvas.draw_rect(rect.grow(-5), Color(0.82, 0.82, 0.76))
			canvas.draw_rect(Rect2(rect.position + Vector2(5, 5), Vector2(rect.size.x - 10, 12)), Color(0.95, 0.92, 0.82))
			canvas.draw_rect(Rect2(rect.position + Vector2(5, 20), Vector2(rect.size.x - 10, rect.size.y - 25)), Color(0.30, 0.48, 0.65))
		"SOFA":
			_box(canvas, rect, Color(0.28, 0.38, 0.48), Color(0.10, 0.12, 0.16), 2.0)
			canvas.draw_rect(Rect2(rect.position + Vector2(4, 4), Vector2(rect.size.x - 8, 9)), Color(0.40, 0.55, 0.66))
			canvas.draw_line(rect.position + Vector2(rect.size.x * 0.5, 14), rect.position + Vector2(rect.size.x * 0.5, rect.size.y - 4), Color(0.16, 0.22, 0.30), 2.0, false)
		"COUNTER":
			_box(canvas, rect, Color(0.42, 0.32, 0.24), Color(0.12, 0.10, 0.08), 2.0)
			canvas.draw_rect(Rect2(rect.position + Vector2(3, 3), Vector2(rect.size.x - 6, 7)), Color(0.68, 0.72, 0.70))
			canvas.draw_circle(rect.get_center() + Vector2(12, 2), 6.0, Color(0.20, 0.28, 0.32))
		"CRATE":
			_box(canvas, rect, Color(0.52, 0.36, 0.20), Color(0.18, 0.12, 0.08), 2.0)
			canvas.draw_line(rect.position, rect.end, Color(0.72, 0.52, 0.28), 2.0, false)
		"PLANT":
			canvas.draw_rect(Rect2(rect.position + Vector2(5, 12), Vector2(rect.size.x - 10, rect.size.y - 12)), Color(0.48, 0.28, 0.16))
			canvas.draw_circle(rect.get_center() + Vector2(0, -5), 13.0, Color(0.25, 0.58, 0.28))
			canvas.draw_circle(rect.get_center() + Vector2(-7, -10), 7.0, Color(0.38, 0.72, 0.34))
		_:
			_box(canvas, rect, Color(0.48, 0.32, 0.20), Color(0.14, 0.10, 0.08), 2.0)
			canvas.draw_rect(Rect2(rect.position + Vector2(4, 4), Vector2(rect.size.x - 8, 5)), Color(0.68, 0.50, 0.30))
			canvas.draw_circle(rect.get_center(), 5.0, Color(0.90, 0.78, 0.42))


func _draw_roads(canvas: CanvasItem, view_rect: Rect2) -> void:
	var asphalt := Color(0.16, 0.18, 0.22)
	var sidewalk := Color(0.43, 0.43, 0.39)
	for i in range(6):
		var p := float(i) * 600.0
		var width := 122.0 + float(i % 3) * 8.0
		if view_rect.intersects(Rect2(p - width * 0.5, 0, width, world_size)):
			canvas.draw_rect(Rect2(p - width * 0.5, 0, width, world_size), asphalt)
			canvas.draw_line(Vector2(p - width * 0.5 - 7, 0), Vector2(p - width * 0.5 - 7, world_size), sidewalk, 14.0)
			canvas.draw_line(Vector2(p + width * 0.5 + 7, 0), Vector2(p + width * 0.5 + 7, world_size), sidewalk, 14.0)
			var y := 0.0
			while y < world_size:
				if view_rect.intersects(Rect2(p - 3, y, 6, 42)):
					canvas.draw_line(Vector2(p, y), Vector2(p, y + 38), Color(0.90, 0.72, 0.30, 0.72), 3.0)
				y += 82.0
		if view_rect.intersects(Rect2(0, p - width * 0.5, world_size, width)):
			canvas.draw_rect(Rect2(0, p - width * 0.5, world_size, width), asphalt)
			canvas.draw_line(Vector2(0, p - width * 0.5 - 7), Vector2(world_size, p - width * 0.5 - 7), sidewalk, 14.0)
			canvas.draw_line(Vector2(0, p + width * 0.5 + 7), Vector2(world_size, p + width * 0.5 + 7), sidewalk, 14.0)
			var x := 0.0
			while x < world_size:
				if view_rect.intersects(Rect2(x, p - 3, 42, 6)):
					canvas.draw_line(Vector2(x, p), Vector2(x + 38, p), Color(0.90, 0.72, 0.30, 0.72), 3.0)
				x += 82.0
	for row in range(6):
		for col in range(6):
			var center := Vector2(float(col) * 600.0, float(row) * 600.0)
			if view_rect.grow(100.0).has_point(center):
				_draw_crosswalk(canvas, center)


func _draw_crosswalk(canvas: CanvasItem, center: Vector2) -> void:
	for i in range(5):
		var offset := -42.0 + float(i) * 21.0
		canvas.draw_rect(Rect2(center + Vector2(offset, -72), Vector2(11, 28)), Color(0.80, 0.82, 0.76, 0.75))
		canvas.draw_rect(Rect2(center + Vector2(offset, 44), Vector2(11, 28)), Color(0.80, 0.82, 0.76, 0.75))
		canvas.draw_rect(Rect2(center + Vector2(-72, offset), Vector2(28, 11)), Color(0.80, 0.82, 0.76, 0.75))
		canvas.draw_rect(Rect2(center + Vector2(44, offset), Vector2(28, 11)), Color(0.80, 0.82, 0.76, 0.75))


func _draw_block(canvas: CanvasItem, block: Dictionary) -> void:
	var rect: Rect2 = block["rect"]
	var ground: Color = block["color"]
	var kind := str(block["kind"])
	canvas.draw_rect(rect.grow(15), Color(0.40, 0.40, 0.35))
	canvas.draw_rect(rect, ground)
	if kind == "PARK":
		ground = Color(0.20, 0.43, 0.23)
		canvas.draw_rect(rect, ground)
		canvas.draw_line(rect.position + Vector2(20, rect.size.y * 0.5), rect.position + Vector2(rect.size.x - 20, rect.size.y * 0.5), Color(0.52, 0.48, 0.34), 18.0)
		canvas.draw_line(rect.position + Vector2(rect.size.x * 0.5, 20), rect.position + Vector2(rect.size.x * 0.5, rect.size.y - 20), Color(0.52, 0.48, 0.34), 18.0)
		var pond := rect.position + Vector2(rect.size.x * 0.72, rect.size.y * 0.28)
		canvas.draw_circle(pond, 42.0, Color(0.12, 0.30, 0.32))
		canvas.draw_circle(pond, 36.0, Color(0.20, 0.48, 0.52))
		canvas.draw_arc(pond + Vector2(-8, -8), 18.0, PI, TAU, 12, Color(0.45, 0.75, 0.72, 0.55), 2.0, false)
		for i in range(12):
			var angle := float(i) * TAU / 12.0
			var flower := rect.position + Vector2(rect.size.x * 0.25, rect.size.y * 0.72) + Vector2.RIGHT.rotated(angle) * (30.0 + float(i % 3) * 9.0)
			canvas.draw_circle(flower, 3.0, Color(0.95, 0.65, 0.25) if i % 2 == 0 else Color(0.85, 0.35, 0.55))
	elif kind == "LOT":
		canvas.draw_rect(rect, Color(0.25, 0.24, 0.23))
		for i in range(4):
			var y := rect.position.y + 55.0 + float(i) * 92.0
			canvas.draw_line(Vector2(rect.position.x + 25, y), Vector2(rect.position.x + rect.size.x - 25, y), Color(0.65, 0.62, 0.48, 0.55), 3.0)
		for i in range(5):
			var x := rect.position.x + 55.0 + float(i) * 82.0
			canvas.draw_line(Vector2(x, rect.position.y + 28), Vector2(x, rect.position.y + rect.size.y - 28), Color(0.65, 0.62, 0.48, 0.38), 2.0)
		canvas.draw_rect(Rect2(rect.position + Vector2(18, 18), Vector2(rect.size.x - 36, 5)), Color(0.48, 0.47, 0.40))
	else:
		for x in range(int(rect.position.x) + 24, int(rect.position.x + rect.size.x), 48):
			canvas.draw_line(Vector2(float(x), rect.position.y), Vector2(float(x), rect.position.y + rect.size.y), Color(0.30, 0.31, 0.28, 0.25), 1.0)
		for y in range(int(rect.position.y) + 24, int(rect.position.y + rect.size.y), 48):
			canvas.draw_line(Vector2(rect.position.x, float(y)), Vector2(rect.position.x + rect.size.x, float(y)), Color(0.30, 0.31, 0.28, 0.25), 1.0)


func _draw_decal(canvas: CanvasItem, decal: Dictionary) -> void:
	var pos: Vector2 = decal["pos"]
	if str(decal["kind"]) == "MANHOLE":
		canvas.draw_circle(pos, 10.0 * float(decal["size"]), Color(0.08, 0.10, 0.13))
		canvas.draw_arc(pos, 8.0 * float(decal["size"]), 0.0, TAU, 16, Color(0.32, 0.34, 0.35), 2.0, false)
	else:
		var angle := float(decal["angle"])
		canvas.draw_line(pos, pos + Vector2.RIGHT.rotated(angle) * 18.0 * float(decal["size"]), Color(0.08, 0.10, 0.13, 0.65), 2.0, false)
		canvas.draw_line(pos + Vector2(5, 4), pos + Vector2(14, 10), Color(0.08, 0.10, 0.13, 0.45), 1.0, false)


func _draw_building(canvas: CanvasItem, b: Dictionary) -> void:
	var rect: Rect2 = b["rect"]
	if bool(b["destroyed"]):
		canvas.draw_rect(Rect2(rect.position + Vector2(8, 10), rect.size), Color(0.08, 0.09, 0.11, 0.45))
		canvas.draw_rect(rect, Color(0.20, 0.19, 0.20))
		for j in range(8):
			var piece := rect.position + Vector2(18.0 + float(j % 4) * 48.0, 22.0 + float(j / 4) * 62.0)
			canvas.draw_rect(Rect2(piece, Vector2(26, 17)), Color(0.34, 0.31, 0.30))
			canvas.draw_line(piece, piece + Vector2(20, 12), Color(0.12, 0.12, 0.14), 2.0, false)
		return
	var color: Color = b["color"]
	var roof_color: Color = b.get("roof_color", color.lightened(0.12))
	var style := str(b.get("style", "RESIDENCE"))
	canvas.draw_rect(Rect2(rect.position + Vector2(11, 13), rect.size), Color(0.025, 0.035, 0.065, 0.48))
	canvas.draw_rect(Rect2(rect.position + Vector2(9, 11), rect.size), color.darkened(0.38))
	canvas.draw_rect(rect, color.darkened(0.15))
	canvas.draw_rect(rect.grow(-7), roof_color)
	canvas.draw_rect(rect, Color(0.06, 0.08, 0.12), false, 3.0)
	var cols := maxi(2, int(rect.size.x / 72.0))
	var rows := maxi(2, int(rect.size.y / 68.0))
	for wx in range(cols):
		for wy in range(rows):
			var wp := rect.position + Vector2(22.0 + float(wx) * (rect.size.x - 44.0) / float(cols), 24.0 + float(wy) * (rect.size.y - 48.0) / float(rows))
			if wp.x + 24.0 > rect.position.x + rect.size.x - 12.0 or wp.y + 17.0 > rect.position.y + rect.size.y - 12.0:
				continue
			var lit := posmod(wx * 3 + wy + int(rect.position.x), 5) == 0
			var glass := Color(1.0, 0.72, 0.32) if lit else Color(0.12, 0.25, 0.34)
			canvas.draw_rect(Rect2(wp, Vector2(25, 17)), Color(0.06, 0.09, 0.13))
			canvas.draw_rect(Rect2(wp + Vector2(3, 3), Vector2(19, 11)), glass)
			canvas.draw_line(wp + Vector2(4, 4), wp + Vector2(20, 4), glass.lightened(0.35), 1.0, false)
	_draw_roof_details(canvas, rect, roof_color, style)
	var door := Rect2(rect.position + Vector2(rect.size.x * 0.5 - 15, rect.size.y - 28), Vector2(30, 28))
	canvas.draw_rect(door, Color(0.06, 0.08, 0.12))
	canvas.draw_rect(Rect2(door.position + Vector2(4, 4), Vector2(22, 24)), Color(0.24, 0.18, 0.15))
	var sign_color := Color(0.25, 0.90, 1.0) if style == "COMMERCIAL" else Color(1.0, 0.55, 0.20)
	canvas.draw_rect(Rect2(rect.position + Vector2(18, rect.size.y - 43), Vector2(rect.size.x - 36, 7)), sign_color)
	var ratio := clampf(float(b["hp"]) / float(b["max_hp"]), 0.0, 1.0)
	if ratio < 0.60:
		canvas.draw_line(rect.position + Vector2(24, 24), rect.position + rect.size * 0.62, Color(0.04, 0.05, 0.08), 4.0, false)
		canvas.draw_line(rect.position + rect.size * 0.62, rect.position + Vector2(rect.size.x - 25, rect.size.y - 30), Color(0.04, 0.05, 0.08), 3.0, false)


func _draw_roof_details(canvas: CanvasItem, rect: Rect2, roof_color: Color, style: String) -> void:
	if style == "INDUSTRIAL":
		for i in range(3):
			var p := rect.position + Vector2(30.0 + float(i) * 62.0, 30.0)
			canvas.draw_rect(Rect2(p, Vector2(34, 22)), Color(0.20, 0.24, 0.28))
			canvas.draw_line(p + Vector2(5, 5), p + Vector2(28, 5), Color(0.55, 0.62, 0.65), 2.0, false)
		canvas.draw_line(rect.position + Vector2(20, rect.size.y - 55), rect.position + Vector2(rect.size.x - 20, rect.size.y - 55), Color(0.18, 0.20, 0.22), 8.0, false)
	elif style == "LUXURY":
		canvas.draw_rect(Rect2(rect.position + Vector2(28, 28), Vector2(70, 42)), Color(0.20, 0.65, 0.78))
		canvas.draw_rect(Rect2(rect.position + Vector2(32, 32), Vector2(62, 34)), Color(0.35, 0.85, 0.92))
		for i in range(3):
			canvas.draw_circle(rect.position + Vector2(rect.size.x - 45.0 - float(i) * 28.0, 42), 12.0, Color(0.20, 0.48, 0.24))
	elif style == "COMMERCIAL":
		canvas.draw_rect(Rect2(rect.position + Vector2(24, 24), Vector2(54, 30)), roof_color.darkened(0.20))
		canvas.draw_line(rect.position + Vector2(30, 30), rect.position + Vector2(70, 30), Color(0.65, 0.85, 0.90), 2.0, false)
	else:
		canvas.draw_circle(rect.position + Vector2(rect.size.x - 42, 40), 15.0, Color(0.20, 0.24, 0.28))
		canvas.draw_circle(rect.position + Vector2(rect.size.x - 42, 40), 11.0, roof_color.lightened(0.20))
		canvas.draw_line(rect.position + Vector2(35, 35), rect.position + Vector2(35, 75), Color(0.15, 0.18, 0.22), 3.0, false)
		canvas.draw_line(rect.position + Vector2(25, 45), rect.position + Vector2(45, 45), Color(0.15, 0.18, 0.22), 2.0, false)


func _draw_tree(canvas: CanvasItem, tree: Dictionary) -> void:
	var pos: Vector2 = tree["pos"]
	var scale_value := float(tree["size"])
	var tone := int(tree["tone"])
	var greens: Array = [Color(0.20, 0.52, 0.25), Color(0.28, 0.62, 0.28), Color(0.16, 0.43, 0.25)]
	var green: Color = greens[tone % greens.size()]
	canvas.draw_circle(pos + Vector2(7, 13), 20.0 * scale_value, Color(0.02, 0.05, 0.04, 0.30))
	canvas.draw_rect(Rect2(pos + Vector2(-4, 2), Vector2(8, 22) * scale_value), Color(0.30, 0.20, 0.12))
	canvas.draw_circle(pos + Vector2(0, -8) * scale_value, 22.0 * scale_value, green.darkened(0.20))
	canvas.draw_circle(pos + Vector2(-9, -12) * scale_value, 15.0 * scale_value, green)
	canvas.draw_circle(pos + Vector2(10, -10) * scale_value, 14.0 * scale_value, green.lightened(0.10))
	canvas.draw_circle(pos + Vector2(-5, -19) * scale_value, 8.0 * scale_value, green.lightened(0.25))


func _draw_light(canvas: CanvasItem, light: Dictionary) -> void:
	var pos: Vector2 = light["pos"]
	canvas.draw_line(pos, pos + Vector2(0, -42), Color(0.12, 0.15, 0.20), 5.0, false)
	canvas.draw_line(pos + Vector2(0, -42), pos + Vector2(15, -42), Color(0.12, 0.15, 0.20), 4.0, false)
	canvas.draw_circle(pos + Vector2(16, -42), 18.0, Color(1.0, 0.72, 0.28, 0.08))
	canvas.draw_circle(pos + Vector2(16, -42), 6.0, Color(1.0, 0.82, 0.40, 0.90))


func _draw_prop(canvas: CanvasItem, p: Dictionary) -> void:
	var pos: Vector2 = p["pos"]
	if bool(p["destroyed"]):
		canvas.draw_circle(pos, 11.0, Color(0.25, 0.22, 0.22))
		canvas.draw_line(pos + Vector2(-8, 5), pos + Vector2(8, -5), Color(0.12, 0.12, 0.14), 2.0, false)
		return
	var color: Color = p["color"]
	match str(p["kind"]):
		"TRASH":
			_box(canvas, Rect2(pos - Vector2(10, 12), Vector2(20, 24)), color, Color(0.08, 0.12, 0.10), 2.0)
			canvas.draw_rect(Rect2(pos - Vector2(12, 15), Vector2(24, 4)), color.lightened(0.25))
		"DUMPSTER":
			_box(canvas, Rect2(pos - Vector2(18, 13), Vector2(36, 26)), color, Color(0.06, 0.10, 0.09), 2.0)
			canvas.draw_line(pos + Vector2(-15, -5), pos + Vector2(15, -5), color.lightened(0.25), 2.0, false)
		"FURNITURE":
			_box(canvas, Rect2(pos - Vector2(14, 10), Vector2(28, 20)), color, Color(0.16, 0.10, 0.08), 2.0)
			canvas.draw_line(pos + Vector2(-12, 8), pos + Vector2(-12, 18), color, 4.0, false)
			canvas.draw_line(pos + Vector2(12, 8), pos + Vector2(12, 18), color, 4.0, false)
		"BENCH":
			canvas.draw_rect(Rect2(pos - Vector2(18, 7), Vector2(36, 8)), color)
			canvas.draw_line(pos + Vector2(-13, 1), pos + Vector2(-13, 14), Color(0.18, 0.18, 0.20), 3.0, false)
			canvas.draw_line(pos + Vector2(13, 1), pos + Vector2(13, 14), Color(0.18, 0.18, 0.20), 3.0, false)
		"BARRIER", "SIGN":
			canvas.draw_rect(Rect2(pos - Vector2(18, 7), Vector2(36, 14)), color)
			canvas.draw_line(pos + Vector2(-12, -6), pos + Vector2(12, 6), Color(1, 1, 1), 3.0, false)
		"PLANT":
			canvas.draw_rect(Rect2(pos - Vector2(9, 5), Vector2(18, 15)), Color(0.42, 0.25, 0.16))
			canvas.draw_circle(pos + Vector2(0, -10), 13.0, color)
			canvas.draw_circle(pos + Vector2(-7, -14), 7.0, color.lightened(0.20))
		_:
			_box(canvas, Rect2(pos - Vector2(14, 14), Vector2(28, 28)), color, Color(0.18, 0.12, 0.08), 2.0)
			canvas.draw_line(pos + Vector2(-10, -10), pos + Vector2(10, 10), color.lightened(0.30), 2.0, false)


func _draw_vehicle(canvas: CanvasItem, v: Dictionary) -> void:
	var pos: Vector2 = v["pos"]
	var phase := float(v.get("wheel_phase", 0.0))
	if bool(v["destroyed"]):
		canvas.draw_rect(Rect2(pos - Vector2(24, 13), Vector2(48, 26)), Color(0.18, 0.16, 0.18))
		canvas.draw_circle(pos + Vector2(12, -12) + Vector2(sin(phase) * 3.0, -4.0), 7.0, Color(0.25, 0.25, 0.28, 0.5))
		return
	var moving := bool(v.get("autonomous", false)) or str(v.get("driver", "")) == "PLAYER"
	var bob := sin(phase * 2.0) * 0.8 if moving else 0.0
	canvas.draw_set_transform(pos + Vector2(0, bob), float(v.get("angle", 0.0)), Vector2.ONE)
	var color: Color = v["color"]
	var is_van := str(v.get("kind", "CAR")) == "VAN"
	var body_length := 58.0 if is_van else 52.0
	canvas.draw_rect(Rect2(Vector2(-body_length * 0.5, -11), Vector2(body_length + 4, 30)), Color(0.02, 0.03, 0.06, 0.45))
	# Four wheels with rotating spokes make motion visible even at low speed.
	for wheel_x in [-body_length * 0.30, body_length * 0.30]:
		for wheel_y in [-14.0, 14.0]:
			canvas.draw_circle(Vector2(wheel_x, wheel_y), 6.0, Color(0.035, 0.045, 0.075))
			canvas.draw_circle(Vector2(wheel_x, wheel_y), 3.0, Color(0.32, 0.36, 0.40))
			var spoke := Vector2.RIGHT.rotated(phase + wheel_x) * 3.0
			canvas.draw_line(Vector2(wheel_x, wheel_y) - spoke, Vector2(wheel_x, wheel_y) + spoke, Color(0.75, 0.80, 0.82), 1.0, false)
	_box(canvas, Rect2(Vector2(-body_length * 0.5, -13), Vector2(body_length, 26)), color, Color(0.025, 0.035, 0.075), 2.0)
	canvas.draw_rect(Rect2(Vector2(-body_length * 0.5 + 5, -10), Vector2(body_length - 10, 4)), color.lightened(0.25))
	canvas.draw_rect(Rect2(Vector2(-8, -11), Vector2(20 if is_van else 17, 22)), Color(0.12, 0.24, 0.34))
	canvas.draw_rect(Rect2(Vector2(-5, -8), Vector2(13 if is_van else 11, 7)), Color(0.35, 0.65, 0.78))
	canvas.draw_line(Vector2(-4, -8), Vector2(-4, 10), Color(0.10, 0.18, 0.26), 2.0, false)
	if bool(v.get("occupied", false)):
		canvas.draw_circle(Vector2(1, 1), 4.0, Color(0.72, 0.48, 0.32))
		canvas.draw_rect(Rect2(Vector2(-2, 4), Vector2(7, 6)), Color(0.20, 0.30, 0.40))
	canvas.draw_rect(Rect2(Vector2(body_length * 0.5 - 5, -9), Vector2(5, 5)), Color(1.0, 0.85, 0.40))
	canvas.draw_rect(Rect2(Vector2(-body_length * 0.5, -9), Vector2(4, 5)), Color(0.90, 0.20, 0.20))
	if float(v["hp"]) / float(v["max_hp"]) < 0.45:
		canvas.draw_circle(Vector2(8, -18) + Vector2(sin(phase) * 2.0, 0), 6.0, Color(0.25, 0.25, 0.28, 0.55))
	canvas.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _box(canvas: CanvasItem, rect: Rect2, fill: Color, outline: Color, width: float = 2.0) -> void:
	canvas.draw_rect(rect.grow(width), outline)
	canvas.draw_rect(rect, fill)
