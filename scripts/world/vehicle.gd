extends RefCounted


var data: Dictionary = {}
var speed: float = 0.0
var heading: float = 0.0
var occupied: bool = false
var armor_level: int = 0
var drifting: bool = false


func _init(vehicle_data: Dictionary = {}) -> void:
	data = vehicle_data
	occupied = bool(data.get("occupied", false))
	heading = float(data.get("angle", 0.0))


func enter() -> void:
	occupied = true
	data["occupied"] = true


func exit_vehicle() -> void:
	occupied = false
	data["occupied"] = false
	speed = 0.0


func drive(delta: float, throttle: float, steering: float, drift: bool = false) -> Vector2:
	if not occupied or bool(data.get("destroyed", false)):
		return Vector2.ZERO
	drifting = drift
	var max_speed := 260.0 + float(armor_level) * 20.0
	speed = move_toward(speed, throttle * max_speed, 180.0 * delta)
	if drift:
		speed = move_toward(speed, 0.0, 32.0 * delta)
	heading += steering * delta * (1.2 + absf(speed) / max_speed) * (1.75 if drift else 1.0)
	var slip := steering * 0.28 if drift else 0.0
	var direction := Vector2.RIGHT.rotated(heading + slip)
	data["wheel_phase"] = float(data.get("wheel_phase", 0.0)) + absf(speed) * delta * 0.12
	return direction * speed * delta


func apply_brake(delta: float) -> void:
	speed = move_toward(speed, 0.0, 420.0 * delta)
	drifting = false


func take_damage(amount: float) -> bool:
	data["hp"] = float(data["hp"]) - amount
	if float(data["hp"]) <= 0.0:
		data["destroyed"] = true
		exit_vehicle()
		return true
	return false


func repair() -> void:
	data["hp"] = float(data["max_hp"])
	data["destroyed"] = false


func upgrade() -> void:
	armor_level += 1
	data["max_hp"] = float(data["max_hp"]) + 35.0
	data["hp"] = float(data["max_hp"])


func draw_vehicle(canvas: CanvasItem) -> void:
	if data.is_empty():
		return
	var pos: Vector2 = data["pos"]
	var color: Color = data["color"]
	if bool(data.get("destroyed", false)):
		canvas.draw_rect(Rect2(pos - Vector2(25, 13), Vector2(50, 26)), Color(0.18, 0.16, 0.18))
		return
	canvas.draw_rect(Rect2(pos - Vector2(25, 13), Vector2(50, 26)), Color(0.03, 0.04, 0.08))
	canvas.draw_rect(Rect2(pos - Vector2(22, 10), Vector2(44, 20)), color)
	canvas.draw_rect(Rect2(pos - Vector2(7, 8), Vector2(16, 16)), Color(0.15, 0.25, 0.35))
