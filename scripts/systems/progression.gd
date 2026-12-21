extends RefCounted

class_name Progression


static func add_xp(hero: Dictionary, amount: int) -> Array:
	var messages: Array = []
	hero["xp"] = int(hero.get("xp", 0)) + amount
	while int(hero["xp"]) >= int(hero["xp_needed"]):
		hero["xp"] = int(hero["xp"]) - int(hero["xp_needed"])
		hero["level"] = int(hero.get("level", 1)) + 1
		hero["xp_needed"] = int(hero["xp_needed"]) + 75
		hero["max_health"] = float(hero["max_health"]) + 8.0
		hero["health"] = float(hero["max_health"])
		hero["skill_points"] = int(hero.get("skill_points", 0)) + 1
		hero["perk_points"] = int(hero.get("perk_points", 0)) + 1
		var stats: Dictionary = hero["stats"]
		var keys: Array = stats.keys()
		var key: String = str(keys[randi() % keys.size()])
		stats[key] = int(stats[key]) + 1
		hero["stats"] = stats
		messages.append("LEVEL UP! " + str(hero["level"]) + " - " + key.to_upper() + " +1")
	return messages


static func train(hero: Dictionary, stat_name: String, amount: int = 1) -> void:
	if not hero["stats"].has(stat_name):
		return
	var stats: Dictionary = hero["stats"]
	stats[stat_name] = int(stats[stat_name]) + amount
	hero["stats"] = stats


static func train_with_point(hero: Dictionary, stat_name: String) -> bool:
	if int(hero.get("skill_points", 0)) <= 0 or not hero["stats"].has(stat_name):
		return false
	hero["skill_points"] = int(hero["skill_points"]) - 1
	train(hero, stat_name)
	return true


static func perks() -> Array:
	return [
		{"id": "QUICK_HANDS", "name": "Quick Hands", "description": "Attack cooldown -8% per rank."},
		{"id": "CITY_RUNNER", "name": "City Runner", "description": "Movement speed +5% per rank."},
		{"id": "STREET_LEGEND", "name": "Street Legend", "description": "Damage +8% per rank."},
		{"id": "PACK_MULE", "name": "Pack Mule", "description": "Carry weight +3 per rank."},
		{"id": "LUCKY_STREAK", "name": "Lucky Streak", "description": "Better loot odds per rank."},
		{"id": "IRON_SKIN", "name": "Iron Skin", "description": "Maximum health +10 per rank."}
	]


static func apply_perk(hero: Dictionary, perk_id: String) -> bool:
	if int(hero.get("perk_points", 0)) <= 0:
		return false
	for perk in perks():
		if str(perk["id"]) == perk_id:
			hero["perk_points"] = int(hero["perk_points"]) - 1
			var perks_owned: Array = hero.get("perks", [])
			perks_owned.append(perk_id)
			hero["perks"] = perks_owned
			var counts: Dictionary = hero.get("perk_counts", {})
			counts[perk_id] = int(counts.get(perk_id, 0)) + 1
			hero["perk_counts"] = counts
			if perk_id == "IRON_SKIN":
				hero["max_health"] = float(hero["max_health"]) + 10.0
				hero["health"] = float(hero["max_health"])
			return true
	return false


static func perk_count(hero: Dictionary, perk_id: String) -> int:
	var counts: Dictionary = hero.get("perk_counts", {})
	if counts.has(perk_id):
		return int(counts[perk_id])
	var count := 0
	for owned in hero.get("perks", []):
		if str(owned) == perk_id:
			count += 1
	return count


static func damage_multiplier(hero: Dictionary) -> float:
	return 1.0 + float(perk_count(hero, "STREET_LEGEND")) * 0.08


static func cooldown_multiplier(hero: Dictionary) -> float:
	return maxf(0.45, 1.0 - float(perk_count(hero, "QUICK_HANDS")) * 0.08)


static func speed_multiplier(hero: Dictionary) -> float:
	return 1.0 + float(perk_count(hero, "CITY_RUNNER")) * 0.05


static func luck_bonus(hero: Dictionary) -> int:
	return perk_count(hero, "LUCKY_STREAK") * 2


static func perk_for_level(level: int) -> String:
	if level >= 5:
		return "Street Legend"
	if level >= 3:
		return "Quick Hands"
	if level >= 2:
		return "City Runner"
	return "Rookie"
