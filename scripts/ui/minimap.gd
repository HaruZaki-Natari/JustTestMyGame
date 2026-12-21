extends Control

var world_size: float = 3000.0
var player_pos: Vector2 = Vector2.ZERO
var player_facing: Vector2 = Vector2.RIGHT
var npcs: Array = []
var markers: Array = []
var city_ref = null


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	custom_minimum_size = Vector2(170, 170)


func update_world(data: Dictionary) -> void:
	city_ref = data.get("city", null)
	world_size = float(data.get("world_size", 3000.0))
	player_pos = data.get("player_pos", Vector2.ZERO)
	player_facing = data.get("player_facing", Vector2.RIGHT)
	npcs = data.get("npcs", [])
	markers = data.get("event_markers", [])
	queue_redraw()


func _draw() -> void:
	if size.x < 40.0 or size.y < 40.0:
		return
	var full := Rect2(Vector2.ZERO, size)
	draw_rect(full, Color(0.025, 0.045, 0.085, 0.96))
	var map_rect := Rect2(Vector2(8, 8), size - Vector2(16, 16))
	draw_rect(map_rect, Color(0.10, 0.16, 0.18))
	draw_rect(map_rect, Color(0.25, 0.72, 0.82), false, 2.0)
	if city_ref == null or world_size <= 0.0:
		return
	var scale_value := map_rect.size.x / world_size
	for i in range(6):
		var p := float(i) * 600.0 * scale_value
		draw_line(map_rect.position + Vector2(p, 0), map_rect.position + Vector2(p, map_rect.size.y), Color(0.32, 0.36, 0.38), 3.0)
		draw_line(map_rect.position + Vector2(0, p), map_rect.position + Vector2(map_rect.size.x, p), Color(0.32, 0.36, 0.38), 3.0)
	for b in city_ref.buildings:
		if bool(b["destroyed"]):
			continue
		var rect: Rect2 = b["rect"]
		var color: Color = b["color"]
		var mini_rect := Rect2(map_rect.position + rect.position * scale_value, rect.size * scale_value)
		mini_rect.size = Vector2(maxf(2.0, mini_rect.size.x), maxf(2.0, mini_rect.size.y))
		draw_rect(mini_rect, color.lightened(0.12))
	for npc in npcs:
		if npc.dead:
			continue
		var npc_pos: Vector2 = map_rect.position + npc.pos * scale_value
		var npc_color := Color(0.95, 0.35, 0.30) if npc.team == "gang" or npc.team == "police" else Color(0.75, 0.85, 0.90)
		draw_circle(npc_pos, 2.0, npc_color)
	for marker in markers:
		var marker_pos: Vector2 = map_rect.position + marker["pos"] * scale_value
		draw_arc(marker_pos, 5.0, 0.0, TAU, 12, Color(1.0, 0.72, 0.20), 2.0, false)
	var player_map := map_rect.position + player_pos * scale_value
	draw_circle(player_map, 6.0, Color(0.03, 0.08, 0.12))
	draw_circle(player_map, 4.0, Color(0.30, 0.95, 1.0))
	var aim := player_facing.normalized()
	if aim.length_squared() > 0.01:
		draw_line(player_map, player_map + aim * 10.0, Color(0.90, 1.0, 1.0), 2.0, false)
	# Compass tick and corner accents.
	draw_line(Vector2(size.x * 0.5, 3), Vector2(size.x * 0.5, 9), Color(0.90, 0.95, 1.0), 2.0, false)
	draw_line(Vector2(4, 18), Vector2(4, 4), Color(0.30, 0.90, 1.0), 2.0, false)
	draw_line(Vector2(4, 4), Vector2(18, 4), Color(0.30, 0.90, 1.0), 2.0, false)
