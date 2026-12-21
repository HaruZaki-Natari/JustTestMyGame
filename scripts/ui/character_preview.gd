extends Control

const ActorScript = preload("res://scripts/actors/actor.gd")
const GameDataScript = preload("res://scripts/core/game_data.gd")

var hero: Dictionary = {}
var actor = null
var accent: Color = Color(0.25, 0.90, 1.0)
var pose: String = "idle"


static func poses() -> Array:
	return ["idle", "wave", "run", "attack", "throw", "reload", "dodge", "talk", "sit", "victory"]


static func pose_label(pose_id: String) -> String:
	match pose_id:
		"idle": return "นิ่ง"
		"wave": return "โบกมือ"
		"run": return "วิ่ง"
		"attack": return "โจมตี"
		"throw": return "ขว้าง"
		"reload": return "เปลี่ยนกระสุน"
		"dodge": return "หลบ"
		"talk": return "พูดคุย"
		"sit": return "นั่ง"
		"victory": return "ฉลองชัย"
	return pose_id


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	if hero.is_empty():
		hero = GameDataScript.make_hero()
	actor = ActorScript.new(hero, Vector2.ZERO)
	hero = actor.hero.duplicate(true)
	actor.weapon = {}
	actor.facing = Vector2.DOWN
	pose = str(hero.get("preview_pose", "idle"))
	actor.state = pose


func set_hero(value: Dictionary) -> void:
	var old_time := 0.0
	if actor != null:
		old_time = actor.anim_time
	hero = value.duplicate(true)
	actor = ActorScript.new(hero, Vector2.ZERO)
	hero = actor.hero.duplicate(true)
	actor.anim_time = old_time
	actor.weapon = {}
	actor.facing = Vector2.DOWN
	pose = str(hero.get("preview_pose", pose))
	actor.state = pose
	queue_redraw()


func set_pose(value: String) -> void:
	pose = value if poses().has(value) else "idle"
	hero["preview_pose"] = pose
	if actor != null:
		actor.state = pose
	queue_redraw()


func _process(delta: float) -> void:
	if actor != null:
		actor.anim_time += minf(delta, 0.05)
		actor.state = pose
		if pose == "attack":
			actor.attack_time = 0.09 + sin(actor.anim_time * 5.0) * 0.06
		else:
			actor.attack_time = 0.0
		queue_redraw()


func _draw() -> void:
	if size.x < 20.0 or size.y < 20.0:
		return
	var full := Rect2(Vector2.ZERO, size)
	draw_rect(full, Color(0.025, 0.045, 0.095, 1.0))
	for x in range(0, int(size.x), 24):
		draw_line(Vector2(float(x), 0), Vector2(float(x), size.y), Color(0.12, 0.24, 0.34, 0.22), 1.0)
	for y in range(0, int(size.y), 24):
		draw_line(Vector2(0, float(y)), Vector2(size.x, float(y)), Color(0.12, 0.24, 0.34, 0.22), 1.0)
	draw_circle(Vector2(size.x * 0.50, size.y * 0.42), minf(size.x, size.y) * 0.34, Color(0.10, 0.30, 0.42, 0.24))
	draw_circle(Vector2(size.x * 0.50, size.y * 0.42), minf(size.x, size.y) * 0.23, Color(0.16, 0.48, 0.58, 0.16))
	var floor_y := size.y * 0.82
	draw_rect(Rect2(Vector2(size.x * 0.16, floor_y), Vector2(size.x * 0.68, 10)), Color(0.02, 0.03, 0.07, 0.70))
	draw_line(Vector2(size.x * 0.20, floor_y), Vector2(size.x * 0.80, floor_y), accent.darkened(0.25), 2.0)
	for i in range(6):
		var x := size.x * 0.22 + float(i) * size.x * 0.11
		draw_line(Vector2(x, floor_y + 14), Vector2(x + 18, floor_y + 14), Color(0.20, 0.42, 0.52, 0.45), 2.0)
	# Corner brackets make the preview feel like an in-game inspection screen.
	var corner := 18.0
	draw_line(Vector2(12, 12 + corner), Vector2(12, 12), accent, 2.0)
	draw_line(Vector2(12, 12), Vector2(12 + corner, 12), accent, 2.0)
	draw_line(Vector2(size.x - 12 - corner, 12), Vector2(size.x - 12, 12), accent, 2.0)
	draw_line(Vector2(size.x - 12, 12), Vector2(size.x - 12, 12 + corner), accent, 2.0)
	draw_line(Vector2(12, size.y - 12 - corner), Vector2(12, size.y - 12), accent, 2.0)
	draw_line(Vector2(12, size.y - 12), Vector2(12 + corner, size.y - 12), accent, 2.0)
	draw_line(Vector2(size.x - 12 - corner, size.y - 12), Vector2(size.x - 12, size.y - 12), accent, 2.0)
	draw_line(Vector2(size.x - 12, size.y - 12 - corner), Vector2(size.x - 12, size.y - 12), accent, 2.0)
	if actor == null:
		return
	var preview_scale := clampf(minf(size.x / 100.0, size.y / 100.0), 1.4, 4.0)
	var origin := Vector2(size.x * 0.50, floor_y - 23.0 * preview_scale)
	actor.pos = Vector2.ZERO
	draw_set_transform(origin, 0.0, Vector2(preview_scale, preview_scale))
	actor.draw_pixel(self, false, true)
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
	# A compact palette strip makes every cosmetic choice visibly connected to the preview.
	var colors: Array = [hero.get("skin", Color.WHITE), hero.get("hair", Color.WHITE), hero.get("shirt", Color.WHITE), hero.get("pants", Color.WHITE), hero.get("shoes", Color.WHITE)]
	for i in range(colors.size()):
		var color: Color = colors[i]
		draw_rect(Rect2(Vector2(size.x * 0.30 + float(i) * 24.0, size.y - 18.0), Vector2(18, 6)), color)
