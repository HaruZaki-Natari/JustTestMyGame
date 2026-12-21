extends RefCounted

const GameDataScript = preload("res://scripts/core/game_data.gd")


static func draw(actor, canvas: CanvasItem, show_health: bool, preview_mode: bool) -> void:
	if actor.hero.is_empty():
		return
	var hero: Dictionary = actor.hero
	var outline := Color(0.025, 0.035, 0.075)
	var skin: Color = hero.get("skin", Color(0.72, 0.48, 0.32))
	var shirt: Color = hero.get("shirt", Color(0.20, 0.75, 0.90))
	var pants: Color = hero.get("pants", Color(0.16, 0.20, 0.32))
	var shoes: Color = hero.get("shoes", Color(0.90, 0.90, 0.95))
	if float(actor.flash) > 0.0 and not preview_mode:
		skin = Color(1, 1, 1)
		shirt = Color(1, 1, 1)
		pants = Color(1, 1, 1)
	var pose := str(actor.state)
	var bob := 0.0
	if preview_mode:
		bob = sin(float(actor.anim_time) * 2.5) * 1.2
	else:
		if pose == "walk":
			bob = sin(float(actor.anim_time) * 10.0) * 1.8
		elif pose == "run":
			bob = sin(float(actor.anim_time) * 15.0) * 3.0
		elif pose == "idle" or pose == "talk":
			bob = sin(float(actor.anim_time) * 3.0) * 0.8
	if pose == "run" or pose == "attack" or pose == "throw":
		bob += sin(float(actor.anim_time) * 12.0) * 1.2
	var pose_offset := Vector2.ZERO
	if pose == "sit":
		pose_offset = Vector2(0, 9)
	elif pose == "dodge":
		pose_offset = Vector2(5, 3)
	elif pose == "victory":
		pose_offset = Vector2(0, -2)
	var base: Vector2 = actor.pos + Vector2(0, bob) + pose_offset
	if actor.dead and not preview_mode:
		_draw_dead(actor, canvas, base, outline)
		return
	var equipment: Dictionary = hero.get("equipment", {})
	var body_width := 28.0 + float(hero.get("body", 0)) * 4.0
	# Ground shadow and a subtle rim-light pool keep the character readable on dark roads.
	canvas.draw_circle(base + Vector2(0, 23), 21.0, Color(0.01, 0.02, 0.045, 0.42))
	canvas.draw_circle(base + Vector2(-5, -18), 18.0, Color(0.35, 0.85, 1.0, 0.055))
	if str(equipment.get("backpack", "NONE")) != "NONE":
		_draw_backpack(canvas, base, body_width, equipment)
	var stride := 0.0
	if pose == "walk":
		stride = sin(float(actor.anim_time) * 10.0) * 3.0
	elif pose == "run":
		stride = sin(float(actor.anim_time) * 15.0) * 5.0
	elif pose == "dodge":
		stride = sin(float(actor.anim_time) * 18.0) * 6.0
	elif pose == "sit":
		stride = 4.0
	_draw_leg(canvas, base + Vector2(-8, 7 + stride), pants, shoes, skin, outline, equipment)
	_draw_leg(canvas, base + Vector2(3, 7 - stride), pants, shoes, skin, outline, equipment)
	# Torso, belt and modular clothing layers.
	_box(canvas, Rect2(base + Vector2(-body_width * 0.5, -4), Vector2(body_width, 25)), outline, outline, 0.0)
	_box(canvas, Rect2(base + Vector2(-body_width * 0.5 + 3, -2), Vector2(body_width - 6, 20)), shirt, outline, 2.0)
	canvas.draw_rect(Rect2(base + Vector2(-body_width * 0.5 + 4, 13), Vector2(body_width - 8, 4)), Color(0.10, 0.12, 0.18))
	canvas.draw_rect(Rect2(base + Vector2(-3, 13), Vector2(6, 4)), Color(0.95, 0.72, 0.25))
	canvas.draw_line(base + Vector2(-body_width * 0.5 + 5, 0), base + Vector2(-body_width * 0.5 + 5, 16), shirt.lightened(0.28), 2.0)
	_draw_clothing(canvas, base, body_width, shirt, equipment)
	# Arms and hands are separate layers so weapons and gloves follow the aim direction.
	var aim: Vector2 = Vector2.DOWN if preview_mode else actor.facing.normalized()
	if aim.length_squared() < 0.01:
		aim = Vector2.RIGHT
	var hand_a: Vector2
	var hand_b: Vector2
	if preview_mode:
		hand_a = base + Vector2(-body_width * 0.5 - 8, 12)
		hand_b = base + Vector2(body_width * 0.5 + 8, 12)
	else:
		hand_a = base + aim * 22.0 + Vector2(-5, 3)
		hand_b = base + aim * 17.0 + Vector2(5, 5)
	# Pose targets are independent of equipment layers, so the same modular
	# avatar can wave, throw, reload, dodge, sit and celebrate convincingly.
	match pose:
		"wave":
			hand_b = base + Vector2(body_width * 0.5 + 13, -24 + sin(float(actor.anim_time) * 8.0) * 4.0)
		"victory":
			hand_a = base + Vector2(-body_width * 0.5 - 10, -25)
			hand_b = base + Vector2(body_width * 0.5 + 10, -25)
		"attack":
			hand_b = base + aim * 34.0 + Vector2(0, 2)
			hand_a = base + aim * 20.0 + Vector2(-4, 4)
		"throw":
			hand_b = base - aim * 8.0 + Vector2(0, -16 + sin(float(actor.anim_time) * 8.0) * 4.0)
			hand_a = base + aim * 12.0 + Vector2(-5, 4)
		"reload":
			hand_a = base + Vector2(-7, 5)
			hand_b = base + Vector2(8, 2 + sin(float(actor.anim_time) * 9.0) * 2.0)
		"dodge":
			hand_a = base + Vector2(-body_width * 0.5 - 13, 2)
			hand_b = base + Vector2(body_width * 0.5 + 13, 2)
		"talk":
			hand_b = base + Vector2(body_width * 0.5 + 12, 4 + sin(float(actor.anim_time) * 5.0) * 5.0)
		"sit":
			hand_a = base + Vector2(-body_width * 0.5 - 5, 15)
			hand_b = base + Vector2(body_width * 0.5 + 5, 15)
		"run":
			hand_a = base + Vector2(-body_width * 0.5 - 10, 8 + stride)
			hand_b = base + Vector2(body_width * 0.5 + 10, 8 - stride)
	_draw_arm(canvas, base + Vector2(-body_width * 0.34, 2), hand_a, skin, shirt, equipment, outline)
	_draw_arm(canvas, base + Vector2(body_width * 0.34, 2), hand_b, skin, shirt, equipment, outline)
	_draw_head(canvas, base, hero, equipment, outline, preview_mode)
	if not preview_mode and not actor.weapon.is_empty():
		_draw_attack_arc(canvas, base, aim, actor.weapon, float(actor.attack_time))
		_draw_weapon(actor, canvas, hand_b, aim, outline)
	_draw_visual_state(canvas, base, hero)
	if preview_mode:
		_draw_pose_effect(canvas, base, pose, float(actor.anim_time), accent_color(hero))
	if show_health and not actor.dead:
		_draw_health(actor, canvas, base)


static func accent_color(hero: Dictionary) -> Color:
	return GameDataScript.rarity_color(str(hero.get("rarity", "Common")))


static func _draw_pose_effect(canvas: CanvasItem, base: Vector2, pose: String, time: float, accent: Color) -> void:
	match pose:
		"wave":
			var sparkle := base + Vector2(25, -28 + sin(time * 8.0) * 4.0)
			canvas.draw_circle(sparkle, 3.0, Color(accent.r, accent.g, accent.b, 0.65))
			canvas.draw_line(sparkle + Vector2(-6, 0), sparkle + Vector2(6, 0), Color(accent.r, accent.g, accent.b, 0.45), 1.0, true)
		"victory":
			canvas.draw_arc(base + Vector2(0, -4), 34.0 + sin(time * 4.0) * 2.0, 0.0, TAU, 28, Color(accent.r, accent.g, accent.b, 0.45), 2.0, true)
		"dodge":
			for i in range(3):
				canvas.draw_circle(base + Vector2(-18.0 - float(i) * 7.0, 20), 4.0 - float(i), Color(0.65, 0.75, 0.80, 0.25))
		"talk":
			canvas.draw_circle(base + Vector2(25, -18 + sin(time * 5.0) * 4.0), 2.0, Color(accent.r, accent.g, accent.b, 0.55))


static func _box(canvas: CanvasItem, rect: Rect2, fill: Color, outline: Color, width: float = 2.0) -> void:
	if width > 0.0:
		canvas.draw_rect(rect.grow(width), outline)
	canvas.draw_rect(rect, fill)


static func _disc(canvas: CanvasItem, center: Vector2, radius: float, color: Color, pixel: float = 2.0) -> void:
	# Horizontal pixel strips keep the avatar crisp when scaled in the creator.
	var y := -radius
	while y < radius:
		var dy := y + pixel * 0.5
		var half_width := sqrt(maxf(0.0, radius * radius - dy * dy))
		var left: float = round((center.x - half_width) / pixel) * pixel
		var right: float = round((center.x + half_width) / pixel) * pixel
		if right > left:
			canvas.draw_rect(Rect2(Vector2(left, center.y + y), Vector2(right - left, pixel)), color)
		y += pixel


static func _hair_cap(canvas: CanvasItem, head: Vector2, hair: Color, outline: Color) -> void:
	canvas.draw_rect(Rect2(head + Vector2(-12, -15), Vector2(24, 5)), outline)
	canvas.draw_rect(Rect2(head + Vector2(-14, -11), Vector2(28, 5)), outline)
	canvas.draw_rect(Rect2(head + Vector2(-10, -14), Vector2(20, 4)), hair)
	canvas.draw_rect(Rect2(head + Vector2(-12, -10), Vector2(5, 6)), hair)
	canvas.draw_rect(Rect2(head + Vector2(7, -10), Vector2(5, 6)), hair)
	canvas.draw_line(head + Vector2(-8, -12), head + Vector2(6, -12), hair.lightened(0.25), 1.0, false)


static func _draw_leg(canvas: CanvasItem, origin: Vector2, pants: Color, shoes: Color, skin: Color, outline: Color, equipment: Dictionary) -> void:
	var pants_style := str(equipment.get("pants", "JEANS"))
	var shoe_style := str(equipment.get("shoes", "SNEAKERS"))
	_box(canvas, Rect2(origin, Vector2(9, 17)), outline, outline, 0.0)
	if pants_style == "SHORTS":
		_box(canvas, Rect2(origin + Vector2(2, 1), Vector2(5, 8)), pants, outline, 1.0)
		canvas.draw_rect(Rect2(origin + Vector2(2, 9), Vector2(5, 6)), skin)
	else:
		_box(canvas, Rect2(origin + Vector2(2, 1), Vector2(5, 13)), pants, outline, 1.0)
		if pants_style == "CARGO":
			canvas.draw_rect(Rect2(origin + Vector2(1, 6), Vector2(7, 5)), pants.lightened(0.18))
			canvas.draw_line(origin + Vector2(2, 7), origin + Vector2(7, 7), pants.darkened(0.25), 1.0)
		elif pants_style == "TACTICAL":
			canvas.draw_line(origin + Vector2(2, 5), origin + Vector2(7, 10), Color(0.12, 0.16, 0.20), 2.0, false)
			canvas.draw_rect(Rect2(origin + Vector2(3, 8), Vector2(3, 3)), Color(0.55, 0.65, 0.68))
	var shoe_height := 7.0 if shoe_style == "BOOTS" else 5.0
	_box(canvas, Rect2(origin + Vector2(0, 17 - shoe_height), Vector2(11, shoe_height)), shoes, outline, 1.0)
	if shoe_style == "SNEAKERS":
		canvas.draw_line(origin + Vector2(2, 16), origin + Vector2(8, 16), Color(0.95, 0.95, 0.90), 1.0, false)
	elif shoe_style == "SANDALS":
		canvas.draw_line(origin + Vector2(2, 15), origin + Vector2(8, 15), shoes.darkened(0.35), 2.0, false)
	if str(equipment.get("knees", "NONE")) == "PADS":
		canvas.draw_rect(Rect2(origin + Vector2(1, 7), Vector2(7, 5)), Color(0.24, 0.30, 0.38))
		canvas.draw_line(origin + Vector2(2, 8), origin + Vector2(7, 8), Color(0.55, 0.70, 0.78), 1.0)


static func _draw_arm(canvas: CanvasItem, shoulder: Vector2, hand: Vector2, skin: Color, shirt: Color, equipment: Dictionary, outline: Color) -> void:
	canvas.draw_line(shoulder, hand, outline, 9.0, false)
	var shirt_style := str(equipment.get("shirt", "TSHIRT"))
	var sleeve := shirt if shirt_style != "ARMOR" else Color(0.28, 0.34, 0.42)
	canvas.draw_line(shoulder, shoulder.lerp(hand, 0.48), sleeve, 6.0, false)
	canvas.draw_line(shoulder.lerp(hand, 0.48), hand, skin, 5.0, false)
	if shirt_style == "HOODIE":
		canvas.draw_line(shoulder, shoulder.lerp(hand, 0.38), shirt.lightened(0.18), 2.0, false)
	var hand_color := skin
	var glove := str(equipment.get("gloves", "NONE"))
	if glove == "LEATHER":
		hand_color = Color(0.28, 0.16, 0.12)
	elif glove == "WRAPS":
		hand_color = Color(0.78, 0.82, 0.80)
	canvas.draw_circle(hand, 4.0, outline)
	canvas.draw_circle(hand, 2.8, hand_color)
	if glove == "WRAPS":
		canvas.draw_line(hand + Vector2(-3, -1), hand + Vector2(3, 1), Color(0.98, 0.98, 0.92), 1.0, false)


static func _draw_backpack(canvas: CanvasItem, base: Vector2, body_width: float, equipment: Dictionary) -> void:
	var pack := str(equipment.get("backpack", "NONE"))
	var pack_color := Color(0.38, 0.25, 0.16) if pack == "SATCHEL" else Color(0.24, 0.31, 0.40)
	_box(canvas, Rect2(base + Vector2(-body_width * 0.5 - 10, -2), Vector2(10, 23)), pack_color, Color(0.025, 0.035, 0.075), 2.0)
	canvas.draw_rect(Rect2(base + Vector2(-body_width * 0.5 - 8, 3), Vector2(6, 5)), pack_color.lightened(0.25))
	if pack == "ARMOR":
		canvas.draw_rect(Rect2(base + Vector2(-body_width * 0.5 - 9, 10), Vector2(8, 8)), Color(0.48, 0.58, 0.66))
		canvas.draw_line(base + Vector2(-body_width * 0.5 - 8, 12), base + Vector2(-body_width * 0.5 - 2, 12), Color(0.75, 0.85, 0.90), 1.0, false)
	else:
		canvas.draw_line(base + Vector2(-body_width * 0.5 - 8, 13), base + Vector2(-body_width * 0.5 - 2, 13), pack_color.darkened(0.30), 2.0, false)
	canvas.draw_line(base + Vector2(-body_width * 0.5 + 2, -1), base + Vector2(-body_width * 0.5 + 7, 17), Color(0.12, 0.15, 0.20), 2.0)


static func _draw_clothing(canvas: CanvasItem, base: Vector2, body_width: float, shirt: Color, equipment: Dictionary) -> void:
	var jacket := str(equipment.get("jacket", "NONE"))
	if jacket == "DENIM":
		var denim := Color(0.18, 0.38, 0.62)
		canvas.draw_rect(Rect2(base + Vector2(-body_width * 0.5 + 2, -1), Vector2(6, 19)), denim)
		canvas.draw_rect(Rect2(base + Vector2(body_width * 0.5 - 8, -1), Vector2(6, 19)), denim)
		canvas.draw_line(base + Vector2(-body_width * 0.5 + 5, 2), base + Vector2(-body_width * 0.5 + 5, 16), denim.lightened(0.35), 1.0)
	elif jacket == "LEATHER":
		canvas.draw_rect(Rect2(base + Vector2(-body_width * 0.5 + 2, -1), Vector2(6, 19)), Color(0.24, 0.12, 0.10))
		canvas.draw_rect(Rect2(base + Vector2(body_width * 0.5 - 8, -1), Vector2(6, 19)), Color(0.24, 0.12, 0.10))
	elif jacket == "ARMOR":
		_box(canvas, Rect2(base + Vector2(-body_width * 0.5 + 3, -1), Vector2(body_width - 6, 10)), Color(0.28, 0.34, 0.42), Color(0.08, 0.10, 0.15), 1.0)
		for i in range(3):
			canvas.draw_rect(Rect2(base + Vector2(-8 + float(i) * 8, 2), Vector2(5, 4)), Color(0.52, 0.65, 0.72))
	if str(equipment.get("shirt", "TSHIRT")) == "ARMOR":
		_box(canvas, Rect2(base + Vector2(-10, 3), Vector2(20, 9)), Color(0.24, 0.30, 0.38), Color(0.08, 0.10, 0.15), 1.0)
		canvas.draw_line(base + Vector2(-7, 5), base + Vector2(7, 5), Color(0.55, 0.70, 0.78), 1.0, false)
	elif str(equipment.get("shirt", "TSHIRT")) == "HOODIE":
		canvas.draw_arc(base + Vector2(0, -5), 14.0, PI, TAU, 16, shirt.darkened(0.18), 5.0, false)
		canvas.draw_rect(Rect2(base + Vector2(-8, 8), Vector2(16, 6)), shirt.darkened(0.12))
		canvas.draw_line(base + Vector2(-5, 4), base + Vector2(-5, 13), shirt.lightened(0.35), 1.0)
		canvas.draw_line(base + Vector2(5, 4), base + Vector2(5, 13), shirt.lightened(0.35), 1.0)


static func _draw_head(canvas: CanvasItem, base: Vector2, hero: Dictionary, equipment: Dictionary, outline: Color, preview_mode: bool) -> void:
	var head := base + Vector2(0, -13)
	var skin: Color = hero.get("skin", Color(0.72, 0.48, 0.32))
	var hair: Color = hero.get("hair", Color(0.12, 0.10, 0.16))
	_disc(canvas, head, 16.0, outline, 2.0)
	_disc(canvas, head, 13.0, skin, 2.0)
	_disc(canvas, head + Vector2(-12, 1), 3.0, outline, 1.0)
	_disc(canvas, head + Vector2(12, 1), 3.0, outline, 1.0)
	_disc(canvas, head + Vector2(-12, 1), 2.0, skin.darkened(0.08), 1.0)
	_disc(canvas, head + Vector2(12, 1), 2.0, skin.darkened(0.08), 1.0)
	canvas.draw_rect(Rect2(head + Vector2(-9, -10), Vector2(12, 3)), skin.lightened(0.12))
	var hair_style := int(hero.get("hair_style", 0))
	if hair_style != 3 and hair_style != 6:
		_hair_cap(canvas, head, hair, outline)
	else:
		canvas.draw_rect(Rect2(head + Vector2(-10, -12), Vector2(20, 2)), skin.darkened(0.12))
	if hair_style == 1:
		canvas.draw_line(head + Vector2(-10, -10), head + Vector2(-15, 7), hair, 5.0, false)
		canvas.draw_line(head + Vector2(8, -11), head + Vector2(14, -2), hair.lightened(0.15), 3.0, false)
	elif hair_style == 2:
		_disc(canvas, head + Vector2(0, -17), 6.0, outline, 1.0)
		_disc(canvas, head + Vector2(0, -17), 4.0, hair, 1.0)
	elif hair_style == 4:
		canvas.draw_line(head + Vector2(10, -5), head + Vector2(16, 15), hair, 5.0, false)
		canvas.draw_circle(head + Vector2(16, 16), 3.0, hair)
	elif hair_style == 5:
		canvas.draw_line(head + Vector2(-12, -5), head + Vector2(-15, 8), hair, 4.0, false)
		canvas.draw_line(head + Vector2(12, -5), head + Vector2(15, 8), hair, 4.0, false)
		canvas.draw_circle(head + Vector2(-14, 10), 2.0, hair.lightened(0.18))
		canvas.draw_circle(head + Vector2(14, 10), 2.0, hair.lightened(0.18))
	elif hair_style == 6:
		canvas.draw_rect(Rect2(head + Vector2(-3, -22), Vector2(6, 12)), outline)
		canvas.draw_rect(Rect2(head + Vector2(-2, -21), Vector2(4, 10)), hair)
		canvas.draw_line(head + Vector2(-1, -20), head + Vector2(-1, -13), hair.lightened(0.28), 1.0, false)
	var face := int(hero.get("face", 0))
	var glasses := str(equipment.get("glasses", "NONE"))
	if glasses != "NONE" or face == 2:
		var lens := Color(0.035, 0.07, 0.12) if glasses != "VISOR" else Color(0.15, 0.80, 1.0)
		canvas.draw_rect(Rect2(head + Vector2(-11, -3), Vector2(9, 6)), outline)
		canvas.draw_rect(Rect2(head + Vector2(2, -3), Vector2(9, 6)), outline)
		canvas.draw_rect(Rect2(head + Vector2(-9, -2), Vector2(6, 4)), lens)
		canvas.draw_rect(Rect2(head + Vector2(3, -2), Vector2(6, 4)), lens)
		canvas.draw_line(head + Vector2(-2, -1), head + Vector2(2, -1), outline, 2.0, false)
	else:
		canvas.draw_rect(Rect2(head + Vector2(-7, -3), Vector2(3, 3)), outline)
		canvas.draw_rect(Rect2(head + Vector2(4, -3), Vector2(3, 3)), outline)
		if face == 3:
			canvas.draw_line(head + Vector2(-8, -6), head + Vector2(-3, -4), outline, 2.0, false)
			canvas.draw_line(head + Vector2(3, -4), head + Vector2(8, -6), outline, 2.0, false)
	canvas.draw_line(head + Vector2(0, 0), head + Vector2(-1, 4), skin.darkened(0.25), 1.0, false)
	if face == 1:
		canvas.draw_line(head + Vector2(-4, 7), head + Vector2(5, 5), outline, 2.0, false)
	elif face == 4:
		canvas.draw_line(head + Vector2(-4, 7), head + Vector2(4, 7), outline, 2.0, false)
		canvas.draw_line(head + Vector2(4, 7), head + Vector2(7, 4), outline, 2.0, false)
	else:
		canvas.draw_line(head + Vector2(-3, 7), head + Vector2(4, 7), outline, 1.0, false)
	var beard := str(equipment.get("beard", "NONE"))
	if beard == "STUBBLE":
		canvas.draw_arc(head + Vector2(0, 5), 10.0, 0.0, PI, 12, hair.darkened(0.10), 3.0, false)
	elif beard == "FULL":
		canvas.draw_arc(head + Vector2(0, 5), 12.0, 0.0, PI, 14, hair, 6.0, false)
		canvas.draw_rect(Rect2(head + Vector2(-7, 7), Vector2(14, 5)), hair)
	elif beard == "GOATEE":
		canvas.draw_rect(Rect2(head + Vector2(-3, 8), Vector2(6, 6)), hair)
	var scars := str(equipment.get("scars", "NONE"))
	if scars == "CHEEK":
		canvas.draw_line(head + Vector2(7, 1), head + Vector2(10, 7), Color(0.95, 0.65, 0.52), 1.0, false)
	elif scars == "BROW":
		canvas.draw_line(head + Vector2(-9, -7), head + Vector2(-4, -9), Color(0.95, 0.65, 0.52), 1.0, false)
	var tattoo := str(equipment.get("tattoo", "NONE"))
	if tattoo == "STAR":
		canvas.draw_circle(base + Vector2(-body_width_safe(hero) * 0.5 - 2, 4), 3.0, Color(0.95, 0.75, 0.25))
	elif tattoo == "BOLT":
		canvas.draw_line(base + Vector2(-body_width_safe(hero) * 0.5 - 5, 0), base + Vector2(-body_width_safe(hero) * 0.5, 9), Color(0.95, 0.75, 0.25), 2.0, false)
	var hat := str(equipment.get("hat", "NONE"))
	if hat != "NONE":
		_draw_hat(canvas, head, hat, outline)
	if glasses == "VISOR":
		canvas.draw_line(head + Vector2(-13, -4), head + Vector2(13, -4), Color(0.35, 0.95, 1.0), 2.0, false)
	var mask := str(equipment.get("mask", "NONE"))
	if mask == "BANDANA":
		canvas.draw_rect(Rect2(head + Vector2(-11, 5), Vector2(22, 7)), Color(0.82, 0.18, 0.25))
		canvas.draw_line(head + Vector2(-10, 7), head + Vector2(10, 7), Color(1.0, 0.45, 0.40), 1.0, false)
	elif mask == "RESPIRATOR":
		_box(canvas, Rect2(head + Vector2(-9, 4), Vector2(18, 9)), Color(0.78, 0.84, 0.86), outline, 1.0)
		canvas.draw_circle(head + Vector2(0, 8), 3.0, Color(0.20, 0.27, 0.32))
	elif mask == "GAS":
		canvas.draw_circle(head + Vector2(0, 7), 10.0, Color(0.20, 0.28, 0.25))
		canvas.draw_circle(head + Vector2(-5, 5), 3.0, Color(0.55, 0.75, 0.55))
		canvas.draw_circle(head + Vector2(5, 5), 3.0, Color(0.55, 0.75, 0.55))
	if preview_mode:
		canvas.draw_arc(head + Vector2(-2, -3), 15.0, PI * 1.05, PI * 1.55, 10, Color(0.65, 0.95, 1.0, 0.65), 2.0, false)


static func body_width_safe(hero: Dictionary) -> float:
	return 28.0 + float(hero.get("body", 0)) * 4.0


static func _draw_hat(canvas: CanvasItem, head: Vector2, hat: String, outline: Color) -> void:
	var color := Color(0.95, 0.55, 0.20)
	if hat == "BEANIE":
		color = Color(0.72, 0.25, 0.42)
	elif hat == "POLICE":
		color = Color(0.20, 0.34, 0.72)
	elif hat == "HELMET":
		color = Color(0.28, 0.32, 0.36)
	_box(canvas, Rect2(head + Vector2(-14, -17), Vector2(28, 7)), color, outline, 2.0)
	if hat == "CAP" or hat == "POLICE":
		canvas.draw_rect(Rect2(head + Vector2(-10, -23), Vector2(20, 8)), color)
		canvas.draw_rect(Rect2(head + Vector2(4, -12), Vector2(17, 4)), color.darkened(0.18))
	elif hat == "HELMET":
		canvas.draw_arc(head + Vector2(0, -5), 16.0, PI, TAU, 16, color, 7.0, false)
		canvas.draw_line(head + Vector2(-12, -4), head + Vector2(12, -4), Color(0.65, 0.85, 0.90), 2.0, false)
	else:
		canvas.draw_rect(Rect2(head + Vector2(-10, -23), Vector2(20, 8)), color)
		canvas.draw_circle(head + Vector2(0, -23), 3.0, color.lightened(0.30))


static func _draw_attack_arc(canvas: CanvasItem, base: Vector2, aim: Vector2, weapon: Dictionary, attack_time: float) -> void:
	if attack_time <= 0.0 or str(weapon.get("type", "melee")) != "melee":
		return
	var progress := clampf(1.0 - attack_time / 0.18, 0.0, 1.0)
	var radius := 22.0 + float(weapon.get("range", 45.0)) * 0.22 + progress * 8.0
	var color: Color = GameDataScript.rarity_color(str(weapon.get("rarity", "Common")))
	color.a = 0.75 * (1.0 - progress * 0.55)
	var center := base + aim * 12.0
	var angle := aim.angle()
	canvas.draw_arc(center, radius, angle - 0.72, angle + 0.72, 14, color, 3.0, false)


static func _draw_weapon(actor, canvas: CanvasItem, hand: Vector2, aim: Vector2, outline: Color) -> void:
	var weapon: Dictionary = actor.weapon
	var kind := str(weapon.get("type", "melee"))
	var color: Color = GameDataScript.rarity_color(str(weapon.get("rarity", "Common")))
	var length := 26.0 if kind == "melee" else 20.0
	var end := hand + aim * length
	if kind == "gun":
		canvas.draw_line(hand, end, outline, 8.0, false)
		canvas.draw_line(hand, end, color.darkened(0.25), 5.0, false)
		canvas.draw_line(hand + aim * 8.0, hand + aim * 15.0 + Vector2(0, 5), outline, 5.0, false)
		canvas.draw_circle(end, 3.0, color.lightened(0.35))
	elif kind == "throwable" or kind == "explosive":
		canvas.draw_circle(hand, 7.0, outline)
		canvas.draw_circle(hand, 5.0, color)
		canvas.draw_line(hand + Vector2(0, -6), hand + Vector2(4, -11), Color(0.95, 0.75, 0.25), 2.0, false)
	else:
		canvas.draw_line(hand, end, outline, 8.0, false)
		canvas.draw_line(hand, end, color, 5.0, false)
		canvas.draw_line(hand + aim * 5.0, end - aim * 3.0, color.lightened(0.40), 1.0, false)


static func _draw_visual_state(canvas: CanvasItem, base: Vector2, hero: Dictionary) -> void:
	var visual: Dictionary = hero.get("visual_state", {})
	if float(visual.get("blood", 0.0)) > 0.0:
		canvas.draw_circle(base + Vector2(8, 5), 4.0, Color(0.80, 0.10, 0.16, float(visual["blood"])))
	if float(visual.get("dust", 0.0)) > 0.0:
		canvas.draw_circle(base + Vector2(-10, 18), 5.0, Color(0.55, 0.42, 0.28, float(visual["dust"]) * 0.65))
	if float(visual.get("soot", 0.0)) > 0.0:
		canvas.draw_circle(base + Vector2(-5, -2), 5.0, Color(0.06, 0.07, 0.09, float(visual["soot"])))
	if float(visual.get("rain", 0.0)) > 0.0:
		canvas.draw_line(base + Vector2(-12, -18), base + Vector2(-15, -7), Color(0.45, 0.75, 1.0, float(visual["rain"])), 1.0, false)
	var buffs: Dictionary = hero.get("buffs", {})
	if not buffs.is_empty():
		canvas.draw_arc(base + Vector2(0, 3), 31.0, 0.0, TAU, 24, Color(0.30, 0.95, 1.0, 0.35), 2.0, false)


static func _draw_health(actor, canvas: CanvasItem, base: Vector2) -> void:
	var ratio := clampf(float(actor.hero.get("health", 0.0)) / maxf(1.0, float(actor.hero.get("max_health", 100.0))), 0.0, 1.0)
	var bar := Rect2(base + Vector2(-22, -43), Vector2(44, 6))
	canvas.draw_rect(bar.grow(2), Color(0.025, 0.035, 0.075))
	canvas.draw_rect(bar, Color(0.12, 0.16, 0.20))
	canvas.draw_rect(Rect2(bar.position, Vector2(bar.size.x * ratio, bar.size.y)), Color(0.35, 1.0, 0.55) if ratio > 0.30 else Color(1.0, 0.35, 0.25))


static func _draw_dead(actor, canvas: CanvasItem, base: Vector2, outline: Color) -> void:
	canvas.draw_circle(base + Vector2(0, 12), 24.0, Color(0.35, 0.06, 0.10, 0.35))
	canvas.draw_line(base + Vector2(-16, -2), base + Vector2(16, 20), outline, 8.0, false)
	canvas.draw_line(base + Vector2(16, -2), base + Vector2(-16, 20), outline, 8.0, false)
	canvas.draw_circle(base + Vector2(0, -10), 12.0, outline)
	canvas.draw_circle(base + Vector2(0, -10), 9.0, actor.hero.get("skin", Color(0.72, 0.48, 0.32)).darkened(0.20))
