extends RefCounted


const MAX_PARTICLES: int = 110
const MAX_FIRES: int = 4
const MAX_POOL: int = 140
const MAX_SHOCKWAVES: int = 12

var particles: Array = []
var particle_pool: Array = []
var fires: Array = []
var shockwaves: Array = []
var shake_amount: float = 0.0
var hitstop: float = 0.0
var rng := RandomNumberGenerator.new()


func _init() -> void:
	rng.randomize()


func spawn_burst(pos: Vector2, color: Color, count: int = 8, force: float = 120.0) -> void:
	var actual_count := maxi(0, mini(count, MAX_PARTICLES - particles.size()))
	for i in range(actual_count):
		var p: Dictionary
		if particle_pool.is_empty():
			p = {}
		else:
			p = particle_pool.pop_back()
		var angle := rng.randf_range(0.0, TAU)
		p["pos"] = pos
		p["vel"] = Vector2.RIGHT.rotated(angle) * rng.randf_range(force * 0.35, force)
		p["life"] = rng.randf_range(0.25, 0.55)
		p["max_life"] = p["life"]
		p["color"] = color
		p["size"] = rng.randf_range(2.0, 5.0)
		particles.append(p)


func add_fire(pos: Vector2, duration: float = 5.0) -> bool:
	if fires.size() >= MAX_FIRES:
		return false
	fires.append({"pos": pos, "life": duration, "max_life": duration, "radius": 28.0})
	return true


func spawn_shockwave(pos: Vector2, color: Color = Color(1.0, 0.55, 0.20), radius: float = 90.0) -> void:
	if shockwaves.size() >= MAX_SHOCKWAVES:
		return
	shockwaves.append({"pos": pos, "color": color, "radius": radius, "life": 0.32, "max_life": 0.32})


func shake(amount: float = 5.0) -> void:
	shake_amount = maxf(shake_amount, amount)


func stop(seconds: float = 0.045) -> void:
	hitstop = maxf(hitstop, seconds)


func update_fx(delta: float) -> void:
	shake_amount = maxf(0.0, shake_amount - delta * 18.0)
	hitstop = maxf(0.0, hitstop - delta)
	for i in range(particles.size() - 1, -1, -1):
		var p: Dictionary = particles[i]
		p["life"] = float(p["life"]) - delta
		p["pos"] = p["pos"] + p["vel"] * delta
		p["vel"] = p["vel"] * 0.93
		if float(p["life"]) <= 0.0:
			if particle_pool.size() < MAX_POOL:
				particle_pool.append(p)
			particles.remove_at(i)
	for i in range(fires.size() - 1, -1, -1):
		fires[i]["life"] = float(fires[i]["life"]) - delta
		if float(fires[i]["life"]) <= 0.0:
			fires.remove_at(i)
	for i in range(shockwaves.size() - 1, -1, -1):
		shockwaves[i]["life"] = float(shockwaves[i]["life"]) - delta
		if float(shockwaves[i]["life"]) <= 0.0:
			shockwaves.remove_at(i)


func shake_offset() -> Vector2:
	if shake_amount <= 0.0:
		return Vector2.ZERO
	return Vector2(rng.randf_range(-shake_amount, shake_amount), rng.randf_range(-shake_amount, shake_amount))


func draw_fx(canvas: CanvasItem, view_rect: Rect2) -> void:
	for p in particles:
		var pos: Vector2 = p["pos"]
		if not view_rect.grow(30.0).has_point(pos):
			continue
		var color: Color = p["color"]
		var alpha := clampf(float(p["life"]) / float(p["max_life"]), 0.0, 1.0)
		color.a = alpha
		canvas.draw_circle(pos, float(p["size"]) * alpha, color)
	for fire in fires:
		var pos: Vector2 = fire["pos"]
		if not view_rect.grow(60.0).has_point(pos):
			continue
		var pulse := 1.0 + sin(float(fire["life"]) * 12.0) * 0.15
		canvas.draw_circle(pos, float(fire["radius"]) * pulse, Color(1.0, 0.30, 0.08, 0.28))
		canvas.draw_circle(pos, 12.0 * pulse, Color(1.0, 0.65, 0.15, 0.85))
		canvas.draw_circle(pos + Vector2(0, -8), 6.0, Color(1.0, 0.90, 0.35, 0.9))
	for wave in shockwaves:
		var pos: Vector2 = wave["pos"]
		if not view_rect.grow(120.0).has_point(pos):
			continue
		var progress := 1.0 - clampf(float(wave["life"]) / float(wave["max_life"]), 0.0, 1.0)
		var radius: float = lerpf(8.0, float(wave["radius"]), progress)
		var color: Color = wave["color"]
		color.a = (1.0 - progress) * 0.70
		canvas.draw_arc(pos, radius, 0.0, TAU, 32, color, 3.0, false)


func clear() -> void:
	particles.clear()
	particle_pool.clear()
	fires.clear()
	shockwaves.clear()
	shake_amount = 0.0
	hitstop = 0.0
