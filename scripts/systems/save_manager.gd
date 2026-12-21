extends RefCounted

class_name SaveManager

const SAVE_DIR := "user://saves"


static func ensure_directory() -> void:
	var dir := DirAccess.open("user://")
	if dir != null and not dir.dir_exists("saves"):
		dir.make_dir_recursive("saves")


static func encode_value(value: Variant) -> Variant:
	match typeof(value):
		TYPE_COLOR:
			return {"__chaos_type": "Color", "value": [value.r, value.g, value.b, value.a]}
		TYPE_VECTOR2:
			return {"__chaos_type": "Vector2", "value": [value.x, value.y]}
		TYPE_RECT2:
			return {"__chaos_type": "Rect2", "value": [value.position.x, value.position.y, value.size.x, value.size.y]}
		TYPE_DICTIONARY:
			var encoded: Dictionary = {}
			for key in value.keys():
				encoded[str(key)] = encode_value(value[key])
			return encoded
		TYPE_ARRAY:
			var encoded_array: Array = []
			for entry in value:
				encoded_array.append(encode_value(entry))
			return encoded_array
	return value


static func decode_value(value: Variant) -> Variant:
	if typeof(value) == TYPE_DICTIONARY:
		if value.has("__chaos_type"):
			var values: Array = value.get("value", [])
			match str(value["__chaos_type"]):
				"Color":
					return Color(float(values[0]), float(values[1]), float(values[2]), float(values[3]))
				"Vector2":
					return Vector2(float(values[0]), float(values[1]))
				"Rect2":
					return Rect2(Vector2(float(values[0]), float(values[1])), Vector2(float(values[2]), float(values[3])))
		var decoded: Dictionary = {}
		for key in value.keys():
			decoded[str(key)] = decode_value(value[key])
		return decoded
	if typeof(value) == TYPE_ARRAY:
		var decoded_array: Array = []
		for entry in value:
			decoded_array.append(decode_value(entry))
		return decoded_array
	return value


static func save_slot(slot: int, data: Dictionary) -> bool:
	ensure_directory()
	var file := FileAccess.open(SAVE_DIR.path_join("slot_%d.json" % slot), FileAccess.WRITE)
	if file == null:
		return false
	file.store_string(JSON.stringify(encode_value(data)))
	file.close()
	return true


static func load_slot(slot: int) -> Dictionary:
	var path := SAVE_DIR.path_join("slot_%d.json" % slot)
	if not FileAccess.file_exists(path):
		return {}
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return {}
	var parsed = JSON.parse_string(file.get_as_text())
	file.close()
	if parsed is Dictionary:
		return decode_value(parsed)
	return {}


static func autosave(data: Dictionary) -> bool:
	return save_slot(0, data)


static func has_slot(slot: int) -> bool:
	return FileAccess.file_exists(SAVE_DIR.path_join("slot_%d.json" % slot))


static func list_slots() -> Array:
	ensure_directory()
	var result: Array = []
	for i in range(0, 4):
		result.append({"slot": i, "exists": has_slot(i), "name": "Autosave" if i == 0 else "Slot %d" % i})
	return result


static func delete_slot(slot: int) -> bool:
	var path := SAVE_DIR.path_join("slot_%d.json" % slot)
	if not FileAccess.file_exists(path):
		return false
	return DirAccess.remove_absolute(path) == OK
