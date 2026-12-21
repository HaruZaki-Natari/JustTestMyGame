extends Control

signal moved(value: Vector2)

var active: bool = false
var finger_index: int = -1
var knob: Vector2 = Vector2.ZERO


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	focus_mode = Control.FOCUS_NONE
	custom_minimum_size = Vector2(140, 140)


func _gui_input(event: InputEvent) -> void:
	if event is InputEventScreenTouch:
		var touch_event := event as InputEventScreenTouch
		if touch_event.pressed and not active:
			active = true
			finger_index = touch_event.index
			_update_knob(touch_event.position)
			accept_event()
		elif not touch_event.pressed and touch_event.index == finger_index:
			_reset()
			accept_event()
	elif event is InputEventScreenDrag:
		var drag_event := event as InputEventScreenDrag
		if drag_event.index == finger_index:
			_update_knob(drag_event.position)
			accept_event()
	elif event is InputEventMouseButton:
		var mouse_event := event as InputEventMouseButton
		if mouse_event.button_index == MOUSE_BUTTON_LEFT:
			if mouse_event.pressed and not active:
				active = true
				finger_index = -2
				_update_knob(mouse_event.position)
				accept_event()
			elif not mouse_event.pressed and active and finger_index == -2:
				_reset()
				accept_event()
	elif event is InputEventMouseMotion:
		var motion_event := event as InputEventMouseMotion
		if active and finger_index == -2:
			_update_knob(motion_event.position)
			accept_event()


func _update_knob(point: Vector2) -> void:
	var center := size * 0.5
	var radius := minf(size.x, size.y) * 0.35
	knob = (point - center).limit_length(radius)
	moved.emit(knob / radius)
	queue_redraw()


func _reset() -> void:
	active = false
	finger_index = -1
	knob = Vector2.ZERO
	moved.emit(Vector2.ZERO)
	queue_redraw()


func _draw() -> void:
	var center := size * 0.5
	var radius := minf(size.x, size.y) * 0.45
	draw_circle(center, radius, Color(0.04, 0.06, 0.12, 0.72))
	draw_arc(center, radius, 0.0, TAU, 48, Color(0.35, 0.85, 1.0, 0.85), 3.0, true)
	draw_circle(center + knob, radius * 0.38, Color(0.25, 0.75, 0.95, 0.90))
	draw_arc(center + knob, radius * 0.38, 0.0, TAU, 32, Color(0.85, 0.98, 1.0, 0.95), 2.0, true)
