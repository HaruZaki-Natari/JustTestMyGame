extends RefCounted

class_name Inventory

const GameDataScript = preload("res://scripts/core/game_data.gd")


static func make_inventory() -> Dictionary:
	return {
		"items": [],
		"weapons": [GameDataScript.weapon_by_id("FISTS")],
		"weight_limit": 30.0,
		"selected_weapon": "FISTS",
		"ammo": 24
	}


static func weight_limit(inventory: Dictionary, hero: Dictionary) -> float:
	var bonus := 0.0
	var counts: Dictionary = hero.get("perk_counts", {})
	if counts.has("PACK_MULE"):
		bonus = int(counts["PACK_MULE"]) * 3.0
	else:
		for perk in hero.get("perks", []):
			if str(perk) == "PACK_MULE":
				bonus += 3.0
	return float(inventory.get("weight_limit", 30.0)) + bonus


static func total_weight(inventory: Dictionary) -> float:
	var total := 0.0
	for item in inventory.get("items", []):
		total += float(item.get("weight", 0.0))
	for weapon in inventory.get("weapons", []):
		total += float(weapon.get("weight", 0.0))
	return total


static func add_item(inventory: Dictionary, item: Dictionary, hero: Dictionary) -> bool:
	var copy := item.duplicate(true)
	if total_weight(inventory) + float(copy.get("weight", 0.0)) > weight_limit(inventory, hero):
		return false
	var items: Array = inventory.get("items", [])
	items.append(copy)
	inventory["items"] = items
	return true


static func add_weapon(inventory: Dictionary, weapon: Dictionary, hero: Dictionary) -> bool:
	var copy := weapon.duplicate(true)
	var weapon_id := str(copy.get("id", "FISTS"))
	var weapon_type := str(copy.get("type", "melee"))
	if weapon_id != "FISTS" and (weapon_type == "throwable" or weapon_type == "explosive"):
		for owned in inventory.get("weapons", []):
			if str(owned.get("id", "")) == weapon_id:
				owned["uses"] = int(owned.get("uses", 1)) + maxi(1, int(copy.get("ammo", 1)))
				return true
	if total_weight(inventory) + float(copy.get("weight", 0.0)) > weight_limit(inventory, hero):
		return false
	if weapon_type == "throwable" or weapon_type == "explosive":
		copy["uses"] = maxi(1, int(copy.get("ammo", 1)))
	var weapons: Array = inventory.get("weapons", [])
	weapons.append(copy)
	inventory["weapons"] = weapons
	return true


static func remove_item(inventory: Dictionary, index: int) -> Dictionary:
	var items: Array = inventory.get("items", [])
	if index < 0 or index >= items.size():
		return {}
	var item: Dictionary = items[index]
	items.remove_at(index)
	inventory["items"] = items
	return item


static func remove_weapon(inventory: Dictionary, weapon_id: String) -> Dictionary:
	var weapons: Array = inventory.get("weapons", [])
	for i in range(weapons.size()):
		if str(weapons[i].get("id", "")) == weapon_id and weapon_id != "FISTS":
			var weapon: Dictionary = weapons[i]
			weapons.remove_at(i)
			inventory["weapons"] = weapons
			return weapon
	return {}


static func equip_weapon(inventory: Dictionary, weapon_id: String) -> bool:
	for weapon in inventory.get("weapons", []):
		if str(weapon.get("id", "")) == weapon_id:
			inventory["selected_weapon"] = weapon_id
			return true
	return false


static func selected_weapon(inventory: Dictionary) -> Dictionary:
	var selected := str(inventory.get("selected_weapon", "FISTS"))
	for weapon in inventory.get("weapons", []):
		if str(weapon.get("id", "")) == selected:
			return weapon
	return GameDataScript.weapon_by_id("FISTS")


static func use_item(inventory: Dictionary, index: int, hero: Dictionary) -> Dictionary:
	var items: Array = inventory.get("items", [])
	if index < 0 or index >= items.size():
		return {"success": false, "message": "Item not found."}
	var item: Dictionary = items[index]
	var item_kind := str(item.get("kind", ""))
	if item_kind != "consumable" and item_kind != "ammo":
		return {"success": false, "message": "Materials are used for crafting, not consumed directly."}
	item = remove_item(inventory, index)
	match str(item.get("id", "")):
		"MEDKIT":
			hero["health"] = minf(float(hero["max_health"]), float(hero["health"]) + 45.0)
			return {"success": true, "message": "Health restored."}
		"FOOD", "BOOK":
			var buff := str(item.get("buff", "Endurance"))
			var buffs: Dictionary = hero.get("buffs", {})
			buffs[buff] = 45.0
			hero["buffs"] = buffs
			return {"success": true, "message": buff + " buff active for 45 seconds."}
		"AMMO":
			inventory["ammo"] = int(inventory.get("ammo", 0)) + 12
			return {"success": true, "message": "12 ammo added."}
	return {"success": true, "message": str(item.get("name", "Item")) + " used."}


static func recipes() -> Array:
	return [
		{"id": "BAT_NAILS", "name": "Nail Bat", "ingredients": {"SCRAP": 1, "NAILS": 1}, "stat": "Intelligence", "required": 3, "kind": "weapon"},
		{"id": "MOLOTOV", "name": "Molotov", "ingredients": {"BOTTLE": 1, "FUEL": 1}, "stat": "Intelligence", "required": 2, "kind": "weapon"},
		{"id": "GRENADE", "name": "Fragment Grenade", "ingredients": {"SCRAP": 1, "FUEL": 1, "NAILS": 1}, "stat": "Intelligence", "required": 4, "kind": "weapon"},
		{"id": "AMMO", "name": "Ammo Box", "ingredients": {"SCRAP": 1, "NAILS": 1}, "stat": "Intelligence", "required": 2, "kind": "ammo"}
	]


static func craft_recipe(inventory: Dictionary, hero: Dictionary, recipe_id: String) -> Dictionary:
	for recipe in recipes():
		if str(recipe["id"]) != recipe_id:
			continue
		var ingredients: Dictionary = recipe["ingredients"]
		for item_id in ingredients.keys():
			if find_item(inventory, str(item_id)) < 0:
				return {"success": false, "message": "Missing " + str(GameDataScript.item_by_id(str(item_id))["name"]) + "."}
		if int(hero["stats"].get(str(recipe["stat"]), 0)) < int(recipe["required"]):
			return {"success": false, "message": "Requires " + str(recipe["stat"]) + " " + str(recipe["required"]) + "."}
		var output_weight := 0.0
		if str(recipe["kind"]) == "weapon":
			output_weight = float(GameDataScript.weapon_by_id(recipe_id).get("weight", 0.0))
		var removed_weight := 0.0
		for item_id in ingredients.keys():
			var index := find_item(inventory, str(item_id))
			removed_weight += float(inventory["items"][index].get("weight", 0.0))
		if total_weight(inventory) - removed_weight + output_weight > weight_limit(inventory, hero):
			return {"success": false, "message": "Not enough carry weight."}
		for item_id in ingredients.keys():
			remove_item(inventory, find_item(inventory, str(item_id)))
		if str(recipe["kind"]) == "ammo":
			inventory["ammo"] = int(inventory.get("ammo", 0)) + 12
			return {"success": true, "message": "Crafted 12 ammo."}
		var result := GameDataScript.weapon_by_id(recipe_id)
		if not add_weapon(inventory, result, hero):
			return {"success": false, "message": "Could not add crafted weapon."}
		return {"success": true, "message": "Crafted " + str(result["name"]) + "."}
	return {"success": false, "message": "Unknown recipe."}


static func craft(inventory: Dictionary, hero: Dictionary) -> Dictionary:
	var result := craft_recipe(inventory, hero, "BAT_NAILS")
	return result.get("result", {}) if result.get("success", false) else {}


static func has_item(inventory: Dictionary, id: String) -> bool:
	return find_item(inventory, id) >= 0


static func find_item(inventory: Dictionary, id: String) -> int:
	var items: Array = inventory.get("items", [])
	for i in range(items.size()):
		if str(items[i].get("id", "")) == id:
			return i
	return -1
