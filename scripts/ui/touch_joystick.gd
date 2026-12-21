extends Control

signal moved(value: Vector2)
signal released(value: Vector2)
signal cancelled

var active: bool = false
var finger_index: int = -1
var knob: Vector2 = Vector2.ZERO
var deadzone: float = 0.18
var base_texture: Texture2D


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	focus_mode = Control.FOCUS_NONE
	custom_minimum_size = Vector2(140, 140)


func _notification(what: int) -> void:
	if what == NOTIFICATION_VISIBILITY_CHANGED and not is_visible_in_tree():
		_reset(false)


func _gui_input(event: InputEvent) -> void:
	if event is InputEventScreenTouch:
		var touch_event := event as InputEventScreenTouch
		if touch_event.pressed and not active:
			_begin(touch_event.index, touch_event.position)
			accept_event()
		elif not touch_event.pressed and touch_event.index == finger_index:
			_finish()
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
				_begin(-2, mouse_event.position)
				accept_event()
			elif not mouse_event.pressed and active and finger_index == -2:
				_finish()
				accept_event()
	elif event is InputEventMouseMotion:
		var motion_event := event as InputEventMouseMotion
		if active and finger_index == -2:
			_update_knob(motion_event.position)
			accept_event()


func _input(event: InputEvent) -> void:
	# A finger can leave the small joystick before it is released. Keep tracking
	# that finger so release-to-attack works even outside the control's rect.
	if not active:
		return
	if event is InputEventScreenTouch:
		var touch_event := event as InputEventScreenTouch
		if touch_event.index == finger_index and not touch_event.pressed:
			_finish()
			get_viewport().set_input_as_handled()
	elif event is InputEventScreenDrag:
		var drag_event := event as InputEventScreenDrag
		if drag_event.index == finger_index:
			_update_knob(_local_point(drag_event.position))
			get_viewport().set_input_as_handled()
	elif event is InputEventMouseButton:
		var mouse_event := event as InputEventMouseButton
		if mouse_event.button_index == MOUSE_BUTTON_LEFT and finger_index == -2 and not mouse_event.pressed:
			_finish()
			get_viewport().set_input_as_handled()
	elif event is InputEventMouseMotion:
		var motion_event := event as InputEventMouseMotion
		if finger_index == -2:
			_update_knob(_local_point(motion_event.position))
			get_viewport().set_input_as_handled()


func _local_point(global_point: Vector2) -> Vector2:
	return get_global_transform_with_canvas().affine_inverse() * global_point


func _begin(index: int, point: Vector2) -> void:
	active = true
	finger_index = index
	_update_knob(point)


func _update_knob(point: Vector2) -> void:
	var center := size * 0.5
	var radius := minf(size.x, size.y) * 0.35
	knob = (point - center).limit_length(radius)
	var value := knob / maxf(radius, 1.0)
	moved.emit(value)
	queue_redraw()


func _finish() -> void:
	var value := knob / maxf(minf(size.x, size.y) * 0.35, 1.0)
	var was_active := active
	active = false
	finger_index = -1
	knob = Vector2.ZERO
	moved.emit(Vector2.ZERO)
	if was_active:
		if value.length() >= deadzone:
			released.emit(value)
		else:
			cancelled.emit()
	queue_redraw()


func reset() -> void:
	_reset(true)


func _reset(emit_moved: bool = true) -> void:
	active = false
	finger_index = -1
	knob = Vector2.ZERO
	if emit_moved:
		moved.emit(Vector2.ZERO)
	queue_redraw()


func _draw() -> void:
	var center := size * 0.5
	var radius := minf(size.x, size.y) * 0.45
	if base_texture != null:
		draw_texture_rect(base_texture, Rect2(Vector2.ZERO, size), false, Color(1, 1, 1, 0.92))
	else:
		draw_circle(center, radius + 4.0, Color(0.02, 0.05, 0.10, 0.30))
		draw_circle(center, radius, Color(0.04, 0.06, 0.12, 0.82))
		draw_arc(center, radius, 0.0, TAU, 48, Color(0.35, 0.85, 1.0, 0.90), 3.0, true)
		for i in range(4):
			var direction := Vector2.RIGHT.rotated(float(i) * PI * 0.5)
			draw_line(center + direction * radius * 0.76, center + direction * radius * 0.91, Color(0.65, 0.95, 1.0, 0.75), 2.0, true)
	draw_circle(center, 4.0, Color(0.35, 0.85, 1.0, 0.55))
	var knob_color := Color(0.25, 0.75, 0.95, 0.95) if active else Color(0.20, 0.55, 0.75, 0.85)
	draw_circle(center + knob, radius * 0.38 + 3.0, Color(0.02, 0.05, 0.10, 0.45))
	draw_circle(center + knob, radius * 0.38, knob_color)
	draw_arc(center + knob, radius * 0.38, 0.0, TAU, 32, Color(0.85, 0.98, 1.0, 0.95), 2.0, true)
