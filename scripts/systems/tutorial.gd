extends RefCounted

class_name TutorialManager

var index: int = 0
var steps: Array = [
	{"title": "MOVE THROUGH THE DISTRICT", "body": "Use the virtual joystick or WASD / arrow keys. Walk close to people, vehicles, and glowing loot."},
	{"title": "ATTACK AND THROW", "body": "Use ATTACK for melee and guns. Use THROW for rocks, Molotovs, grenades, and dynamite when you find them."},
	{"title": "LOOT AND CRAFT", "body": "Use USE near loot to collect it. Open BAG to equip weapons, use items, and craft useful gear."},
	{"title": "CAUSE A LITTLE CHAOS","body": "Destroy props and buildings, start random events, and watch Wanted / Heat. Police react when Heat rises."},
	{"title": "SAVE YOUR PROGRESS", "body": "Pause to save one of three slots. The game also autosaves. Have fun and explore the open district!"}
]


func current_step() -> Dictionary:
	return steps[clampi(index, 0, steps.size() - 1)]


func advance() -> bool:
	index += 1
	return index >= steps.size()


func skip() -> void:
	index = steps.size()


func set_index(value: int) -> void:
	index = clampi(value, 0, steps.size())


func is_complete() -> bool:
	return index >= steps.size()
