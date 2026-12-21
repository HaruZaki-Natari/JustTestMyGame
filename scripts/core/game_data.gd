extends RefCounted


const RARITIES: Array = ["Junk", "Common", "Uncommon", "Rare", "Epic", "Legendary"]
const RARITY_COLORS: Array = [
	Color(0.55, 0.58, 0.65), Color(0.75, 0.85, 0.95), Color(0.40, 1.0, 0.65),
	Color(0.33, 0.90, 1.0), Color(0.75, 0.45, 1.0), Color(1.0, 0.72, 0.25)
]
const STAT_NAMES: Array = [
	"Strength", "Agility", "Endurance", "Intelligence", "Charisma",
	"Luck", "Combat", "Stealth", "Driving"
]
const DISTRICTS: Array = [
	{"name": "Golden Heights", "color": Color(0.95, 0.78, 0.35)},
	{"name": "Rust Row", "color": Color(0.75, 0.38, 0.28)},
	{"name": "Market Mile", "color": Color(0.35, 0.90, 0.85)},
	{"name": "Ironworks", "color": Color(0.55, 0.60, 0.72)},
	{"name": "Green Square", "color": Color(0.40, 0.85, 0.45)}
]


static func make_hero() -> Dictionary:
	return {
		"name": "ROOK",
		"skin": Color(0.72, 0.48, 0.32),
		"hair": Color(0.12, 0.10, 0.16),
		"shirt": Color(0.20, 0.75, 0.90),
		"pants": Color(0.16, 0.20, 0.32),
		"shoes": Color(0.90, 0.90, 0.95),
		"hat": "NONE", "mask": "NONE", "glasses": "NONE",
		"hair_style": 0, "face": 0, "body": 0,
		"health": 100.0, "max_health": 100.0, "stamina": 100.0,
		"level": 1, "xp": 0, "xp_needed": 100, "money": 50,
		"skill_points": 0, "perk_points": 0, "weapon": "FISTS",
		"stats": {"Strength": 5, "Agility": 5, "Endurance": 5, "Intelligence": 5, "Charisma": 5, "Luck": 5, "Combat": 5, "Stealth": 5, "Driving": 5},
		"perks": [], "perk_counts": {}, "buffs": {},
		"equipment": {
			"hat": "NONE", "mask": "NONE", "glasses": "NONE", "shirt": "TSHIRT",
			"pants": "JEANS", "shoes": "SNEAKERS", "backpack": "NONE",
			"jacket": "NONE", "tattoo": "NONE", "beard": "NONE",
			"scars": "NONE", "gloves": "NONE", "knees": "NONE"
		},
		"visual_state": {"blood": 0.0, "dust": 0.0, "soot": 0.0, "rain": 0.0}
	}


static func appearance_layers() -> Array:
	# Twenty-one independent color, body, and equipment layers are exposed.
	return [
		{"id": "skin", "label": "Skin", "options": [
			{"label": "Sand", "value": Color(0.72, 0.48, 0.32)},
			{"label": "Copper", "value": Color(0.55, 0.30, 0.20)},
			{"label": "Honey", "value": Color(0.90, 0.65, 0.43)},
			{"label": "Umber", "value": Color(0.32, 0.20, 0.16)}
		]},
		{"id": "hair", "label": "Hair color", "options": [
			{"label": "Ink", "value": Color(0.12, 0.10, 0.16)},
			{"label": "Bronze", "value": Color(0.65, 0.30, 0.12)},
			{"label": "Platinum", "value": Color(0.90, 0.90, 0.82)},
			{"label": "Violet", "value": Color(0.45, 0.20, 0.65)}
		]},
		{"id": "hair_style", "label": "Hair style", "options": [
			{"label": "Cropped", "value": 0}, {"label": "Side sweep", "value": 1},
			{"label": "Top knot", "value": 2}, {"label": "Shaved", "value": 3},
			{"label": "Long", "value": 4}, {"label": "Braids", "value": 5},
			{"label": "Mohawk", "value": 6}
		]},
		{"id": "face", "label": "Face", "options": [
			{"label": "Focused", "value": 0}, {"label": "Smirk", "value": 1},
			{"label": "Shades", "value": 2}, {"label": "Stern", "value": 3},
			{"label": "Worried", "value": 4}
		]},
		{"id": "body", "label": "Build", "options": [
			{"label": "Lean", "value": 0}, {"label": "Broad", "value": 1}, {"label": "Stocky", "value": 2}
		]},
		{"id": "shirt", "label": "Shirt color", "options": [
			{"label": "Cyan", "value": Color(0.20, 0.75, 0.90)},
			{"label": "Coral", "value": Color(0.95, 0.35, 0.35)},
			{"label": "Lime", "value": Color(0.45, 0.85, 0.30)},
			{"label": "Gold", "value": Color(0.95, 0.70, 0.20)}
		]},
		{"id": "pants", "label": "Pants color", "options": [
			{"label": "Midnight", "value": Color(0.16, 0.20, 0.32)},
			{"label": "Denim", "value": Color(0.20, 0.40, 0.65)},
			{"label": "Charcoal", "value": Color(0.20, 0.20, 0.22)},
			{"label": "Sand", "value": Color(0.65, 0.55, 0.35)}
		]},
		{"id": "shoes", "label": "Shoes color", "options": [
			{"label": "White", "value": Color(0.90, 0.90, 0.95)},
			{"label": "Black", "value": Color(0.10, 0.10, 0.14)},
			{"label": "Red", "value": Color(0.85, 0.20, 0.25)}
		]},
		{"id": "shirt_style", "label": "Shirt style", "options": [
			{"label": "T-shirt", "value": "TSHIRT"}, {"label": "Hoodie", "value": "HOODIE"},
			{"label": "Armor shirt", "value": "ARMOR"}
		]},
		{"id": "pants_style", "label": "Pants style", "options": [
			{"label": "Jeans", "value": "JEANS"}, {"label": "Cargo", "value": "CARGO"},
			{"label": "Shorts", "value": "SHORTS"}, {"label": "Tactical", "value": "TACTICAL"}
		]},
		{"id": "shoe_style", "label": "Shoe style", "options": [
			{"label": "Sneakers", "value": "SNEAKERS"}, {"label": "Boots", "value": "BOOTS"},
			{"label": "Sandals", "value": "SANDALS"}
		]},
		{"id": "hat", "label": "Hat", "options": [
			{"label": "None", "value": "NONE"}, {"label": "Cap", "value": "CAP"},
			{"label": "Beanie", "value": "BEANIE"}, {"label": "Police cap", "value": "POLICE"},
			{"label": "Helmet", "value": "HELMET"}
		]},
		{"id": "glasses", "label": "Glasses", "options": [
			{"label": "None", "value": "NONE"}, {"label": "Shades", "value": "SHADES"},
			{"label": "Visor", "value": "VISOR"}
		]},
		{"id": "mask", "label": "Mask", "options": [
			{"label": "None", "value": "NONE"}, {"label": "Bandana", "value": "BANDANA"},
			{"label": "Respirator", "value": "RESPIRATOR"}, {"label": "Gas mask", "value": "GAS"}
		]},
		{"id": "backpack", "label": "Backpack", "options": [
			{"label": "None", "value": "NONE"}, {"label": "Satchel", "value": "SATCHEL"},
			{"label": "Armor pack", "value": "ARMOR"}
		]},
		{"id": "jacket", "label": "Jacket", "options": [
			{"label": "None", "value": "NONE"}, {"label": "Denim", "value": "DENIM"},
			{"label": "Leather", "value": "LEATHER"}, {"label": "Armor", "value": "ARMOR"}
		]},
		{"id": "tattoo", "label": "Tattoo", "options": [
			{"label": "None", "value": "NONE"}, {"label": "Star", "value": "STAR"},
			{"label": "Bolt", "value": "BOLT"}
		]},
		{"id": "beard", "label": "Beard", "options": [
			{"label": "None", "value": "NONE"}, {"label": "Stubble", "value": "STUBBLE"},
			{"label": "Full beard", "value": "FULL"}, {"label": "Goatee", "value": "GOATEE"}
		]},
		{"id": "scars", "label": "Scars", "options": [
			{"label": "None", "value": "NONE"}, {"label": "Cheek", "value": "CHEEK"},
			{"label": "Brow", "value": "BROW"}
		]},
		{"id": "gloves", "label": "Hands", "options": [
			{"label": "Bare", "value": "NONE"}, {"label": "Leather", "value": "LEATHER"},
			{"label": "Wraps", "value": "WRAPS"}
		]},
		{"id": "knees", "label": "Knee pads", "options": [
			{"label": "None", "value": "NONE"}, {"label": "Street pads", "value": "PADS"}
		]}
	]


static func apply_appearance(hero: Dictionary, layer_id: String, value: Variant) -> void:
	normalize_equipment(hero)
	var equipment: Dictionary = hero["equipment"]
	match layer_id:
		"skin": hero["skin"] = value
		"hair": hero["hair"] = value
		"hair_style": hero["hair_style"] = int(value)
		"face": hero["face"] = int(value)
		"body": hero["body"] = int(value)
		"shirt": hero["shirt"] = value
		"pants": hero["pants"] = value
		"shoes": hero["shoes"] = value
		"shirt_style":
			equipment["shirt"] = str(value)
			hero["equipment"] = equipment
		"pants_style":
			equipment["pants"] = str(value)
			hero["equipment"] = equipment
		"shoe_style":
			equipment["shoes"] = str(value)
			hero["equipment"] = equipment
		"hat", "glasses", "mask":
			hero[layer_id] = str(value)
			equipment[layer_id] = str(value)
			hero["equipment"] = equipment
		"backpack", "jacket", "tattoo", "beard", "scars", "gloves", "knees":
			equipment[layer_id] = str(value)
			hero["equipment"] = equipment


static func normalize_equipment(hero: Dictionary) -> void:
	var current: Dictionary = {}
	if typeof(hero.get("equipment", null)) == TYPE_DICTIONARY:
		current = hero["equipment"]
	# Older saves stored hat/mask/glasses at the top level. Preserve those values
	# only when the equipment dictionary does not already contain the key.
	for key in ["hat", "mask", "glasses"]:
		if not current.has(key) and hero.has(key):
			current[key] = str(hero[key])
	var defaults: Dictionary = make_hero()["equipment"]
	for key in defaults.keys():
		if not current.has(key):
			current[key] = defaults[key]
	hero["equipment"] = current
	for key in ["hat", "mask", "glasses"]:
		hero[key] = str(current.get(key, "NONE"))


static func make_weapons() -> Array:
	return [
		{"id": "FISTS", "name": "Bare Fists", "type": "melee", "rarity": "Common", "damage": 12.0, "range": 42.0, "cooldown": 0.32, "ammo": -1, "weight": 0.0, "source": "Starting gear"},
		{"id": "BAT", "name": "Wood Bat", "type": "melee", "rarity": "Common", "damage": 20.0, "range": 58.0, "cooldown": 0.48, "ammo": -1, "weight": 1.5, "source": "Sports shop / home raid"},
		{"id": "PIPE", "name": "Steel Pipe", "type": "melee", "rarity": "Uncommon", "damage": 25.0, "range": 62.0, "cooldown": 0.55, "ammo": -1, "weight": 2.0, "source": "Hardware shop / dumpster"},
		{"id": "KNIFE", "name": "Folding Knife", "type": "melee", "rarity": "Uncommon", "damage": 18.0, "range": 38.0, "cooldown": 0.25, "ammo": -1, "weight": 0.8, "source": "Convenience store / alley"},
		{"id": "BAT_NAILS", "name": "Nail Bat", "type": "melee", "rarity": "Rare", "damage": 34.0, "range": 60.0, "cooldown": 0.52, "ammo": -1, "weight": 2.2, "source": "Craft: scrap + nails"},
		{"id": "PISTOL", "name": "9mm Pistol", "type": "gun", "rarity": "Uncommon", "damage": 24.0, "range": 520.0, "cooldown": 0.28, "ammo": 12, "weight": 1.8, "source": "Black market / police drop"},
		{"id": "SHOTGUN", "name": "Pump Shotgun", "type": "gun", "rarity": "Rare", "damage": 48.0, "range": 360.0, "cooldown": 0.75, "ammo": 6, "weight": 3.5, "source": "Hunting shop / armored van"},
		{"id": "SMG", "name": "Compact SMG", "type": "gun", "rarity": "Epic", "damage": 18.0, "range": 460.0, "cooldown": 0.10, "ammo": 30, "weight": 2.8, "source": "Rare loot / security drop"},
		{"id": "MOLOTOV", "name": "Molotov", "type": "throwable", "rarity": "Rare", "damage": 55.0, "range": 300.0, "cooldown": 1.0, "ammo": 1, "weight": 0.7, "source": "Craft: bottle + fuel"},
		{"id": "ROCK", "name": "Rock", "type": "throwable", "rarity": "Junk", "damage": 10.0, "range": 260.0, "cooldown": 0.5, "ammo": 3, "weight": 0.5, "source": "Ground / dumpster"},
		{"id": "GRENADE", "name": "Fragment Grenade", "type": "explosive", "rarity": "Rare", "damage": 85.0, "range": 340.0, "cooldown": 1.2, "ammo": 1, "weight": 0.8, "source": "Craft: scrap + fuel + nails"},
		{"id": "DYNAMITE", "name": "Dynamite Bundle", "type": "explosive", "rarity": "Epic", "damage": 130.0, "range": 380.0, "cooldown": 1.5, "ammo": 1, "weight": 1.2, "source": "Rare loot / demolition drop"},
		{"id": "JUNK_CANNON", "name": "Junk Cannon", "type": "gun", "rarity": "Legendary", "damage": 65.0, "range": 420.0, "cooldown": 0.65, "ammo": 8, "weight": 4.0, "source": "Craft: wreck parts + scrap"}
	]


static func make_items() -> Array:
	return [
		{"id": "SCRAP", "name": "Scrap Metal", "kind": "material", "rarity": "Common", "weight": 0.4, "value": 2},
		{"id": "NAILS", "name": "Nails", "kind": "material", "rarity": "Common", "weight": 0.2, "value": 1},
		{"id": "BOTTLE", "name": "Glass Bottle", "kind": "material", "rarity": "Common", "weight": 0.3, "value": 1},
		{"id": "FUEL", "name": "Fuel", "kind": "material", "rarity": "Uncommon", "weight": 0.8, "value": 4},
		{"id": "FOOD", "name": "Street Food", "kind": "consumable", "rarity": "Common", "weight": 0.5, "value": 3, "buff": "Endurance"},
		{"id": "BOOK", "name": "Pocket Book", "kind": "consumable", "rarity": "Uncommon", "weight": 0.4, "value": 5, "buff": "Intelligence"},
		{"id": "MEDKIT", "name": "Med Kit", "kind": "consumable", "rarity": "Uncommon", "weight": 0.7, "value": 8, "buff": "Health"},
		{"id": "AMMO", "name": "Ammo Box", "kind": "ammo", "rarity": "Common", "weight": 0.6, "value": 4},
		{"id": "ARMOR_PLATE", "name": "Armor Plate", "kind": "material", "rarity": "Rare", "weight": 1.2, "value": 8}
	]


static func make_district_at(point: Vector2, _world_size: float) -> Dictionary:
	var cell := 600.0
	var col := int(clampf(floor(point.x / cell), 0.0, 4.0))
	var row := int(clampf(floor(point.y / cell), 0.0, 4.0))
	var index := posmod(col + row * 2, DISTRICTS.size())
	return DISTRICTS[index]


static func rarity_color(rarity: String) -> Color:
	var index := RARITIES.find(rarity)
	if index < 0:
		index = 1
	return RARITY_COLORS[index]


static func weapon_by_id(id: String) -> Dictionary:
	for weapon in make_weapons():
		if str(weapon["id"]) == id:
			return weapon.duplicate(true)
	return make_weapons()[0].duplicate(true)


static func item_by_id(id: String) -> Dictionary:
	for item in make_items():
		if str(item["id"]) == id:
			return item.duplicate(true)
	return make_items()[0].duplicate(true)


static func random_loot(rng: RandomNumberGenerator, luck: int = 5, forced_rarity: String = "") -> Dictionary:
	var rarity := forced_rarity
	if rarity.is_empty():
		var roll := rng.randf()
		var luck_bonus := clampf(float(luck) * 0.012, 0.0, 0.20)
		if roll < 0.025 + luck_bonus:
			rarity = "Legendary"
		elif roll < 0.10 + luck_bonus * 2.0:
			rarity = "Epic"
		elif roll < 0.24 + luck_bonus * 3.0:
			rarity = "Rare"
		elif roll < 0.48:
			rarity = "Uncommon"
		else:
			rarity = "Common"
	var weapons: Array = []
	var items: Array = []
	for weapon in make_weapons():
		if str(weapon["id"]) != "FISTS" and str(weapon["rarity"]) == rarity:
			weapons.append(weapon)
	for item in make_items():
		if str(item["rarity"]) == rarity:
			items.append(item)
	if not weapons.is_empty() and (items.is_empty() or rng.randf() < 0.42):
		return {"kind": "weapon", "data": weapons[rng.randi() % weapons.size()].duplicate(true), "rarity": rarity}
	if not items.is_empty():
		return {"kind": "item", "data": items[rng.randi() % items.size()].duplicate(true), "rarity": rarity}
	if not weapons.is_empty():
		return {"kind": "weapon", "data": weapons[rng.randi() % weapons.size()].duplicate(true), "rarity": rarity}
	return {"kind": "item", "data": item_by_id("SCRAP"), "rarity": "Common"}
