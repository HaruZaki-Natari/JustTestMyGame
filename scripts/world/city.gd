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
				buildings.append({
					"rect": rect, "hp": hp, "max_hp": hp, "destroyed": false,
					"color": base_color, "roof_color": base_color.lightened(0.12),
					"district": district_index, "kind": "building", "style": style
				})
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
		var pos := find_open_point(Vector2(rng.randf_range(180.0, world_size - 180.0), rng.randf_range(180.0, world_size - 180.0)), 30.0)
		var hp := rng.randf_range(100.0, 180.0)
		var colors: Array = [Color(0.85, 0.25, 0.30), Color(0.25, 0.55, 0.85), Color(0.90, 0.62, 0.20), Color(0.35, 0.70, 0.48)]
		vehicles.append({
			"pos": pos, "hp": hp, "max_hp": hp, "destroyed": false, "occupied": false,
			"color": colors[i % colors.size()], "kind": "CAR" if i % 3 != 0 else "VAN",
			"angle": 0.0 if i % 2 == 0 else PI * 0.5
		})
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
	if bool(v["destroyed"]):
		canvas.draw_rect(Rect2(pos - Vector2(24, 13), Vector2(48, 26)), Color(0.18, 0.16, 0.18))
		canvas.draw_circle(pos + Vector2(12, -12), 7.0, Color(0.25, 0.25, 0.28, 0.5))
		return
	canvas.draw_set_transform(pos, float(v.get("angle", 0.0)), Vector2.ONE)
	var color: Color = v["color"]
	canvas.draw_rect(Rect2(Vector2(-25, -11), Vector2(54, 30)), Color(0.02, 0.03, 0.06, 0.45))
	_box(canvas, Rect2(Vector2(-26, -14), Vector2(52, 28)), color, Color(0.025, 0.035, 0.075), 2.0)
	canvas.draw_rect(Rect2(Vector2(-8, -11), Vector2(19, 22)), Color(0.12, 0.24, 0.34))
	canvas.draw_rect(Rect2(Vector2(-5, -8), Vector2(13, 7)), Color(0.35, 0.65, 0.78))
	canvas.draw_circle(Vector2(-16, 14), 5.0, Color(0.04, 0.05, 0.08))
	canvas.draw_circle(Vector2(16, 14), 5.0, Color(0.04, 0.05, 0.08))
	canvas.draw_rect(Rect2(Vector2(20, -9), Vector2(5, 5)), Color(1.0, 0.85, 0.40))
	canvas.draw_rect(Rect2(Vector2(-26, -9), Vector2(4, 5)), Color(0.90, 0.20, 0.20))
	if float(v["hp"]) / float(v["max_hp"]) < 0.45:
		canvas.draw_circle(Vector2(8, -18), 6.0, Color(0.25, 0.25, 0.28, 0.55))
	canvas.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _box(canvas: CanvasItem, rect: Rect2, fill: Color, outline: Color, width: float = 2.0) -> void:
	canvas.draw_rect(rect.grow(width), outline)
	canvas.draw_rect(rect, fill)
