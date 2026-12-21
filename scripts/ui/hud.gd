extends Control

signal action_requested(action: String)
signal movement_changed(value: Vector2)
signal menu_requested(action: String, value: Variant)

const GameDataScript = preload("res://scripts/core/game_data.gd")
const InventoryScript = preload("res://scripts/systems/inventory.gd")
const ProgressionScript = preload("res://scripts/systems/progression.gd")
const JoystickScript = preload("res://scripts/ui/touch_joystick.gd")
const CharacterPreviewScript = preload("res://scripts/ui/character_preview.gd")
const MinimapScript = preload("res://scripts/ui/minimap.gd")

var gameplay_ui: Control
var modal_root: Control
var modal_content: VBoxContainer
var joystick: Control
var minimap: Control
var action_grid: GridContainer
var status_panel: PanelContainer
var health_label: Label
var level_label: Label
var money_label: Label
var wanted_label: Label
var location_label: Label
var weapon_label: Label
var weight_label: Label
var toast_label: Label
var health_bar: ProgressBar
var heat_bar: ProgressBar
var toast_timer: float = 0.0
var creation_hero: Dictionary = {}
var creation_controls: Dictionary = {}
var creation_preview: Control
var sound_muted: bool = false
var save_return_action: String = "pause"
var inventory_return_action: String = "resume"
var character_return_action: String = "pause"


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_build_gameplay_ui()
	_build_modal()
	resized.connect(_layout)
	_layout()


func _process(delta: float) -> void:
	if toast_timer > 0.0:
		toast_timer -= delta
		if toast_timer <= 0.0:
			toast_label.visible = false


func _build_gameplay_ui() -> void:
	gameplay_ui = Control.new()
	gameplay_ui.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	gameplay_ui.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(gameplay_ui)

	status_panel = PanelContainer.new()
	status_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	status_panel.add_theme_stylebox_override("panel", _panel_style())
	gameplay_ui.add_child(status_panel)
	var status_box := VBoxContainer.new()
	status_box.add_theme_constant_override("separation", 3)
	status_panel.add_child(status_box)
	health_label = _label("HEALTH 100 / 100", 17)
	level_label = _label("LEVEL 1  |  XP 0 / 100", 15)
	money_label = _label("MONEY $50", 15)
	wanted_label = _label("WANTED 0  |  HEAT 0", 15)
	weapon_label = _label("FISTS", 15)
	weight_label = _label("WEIGHT 0.0 / 30.0", 15)
	health_bar = _progress_bar(Color(0.35, 1.0, 0.50))
	heat_bar = _progress_bar(Color(1.0, 0.35, 0.20))
	for control in [health_label, health_bar, level_label, money_label, wanted_label, heat_bar, weapon_label, weight_label]:
		status_box.add_child(control)
	for label in [health_label, level_label, money_label, wanted_label, weapon_label, weight_label]:
		label.clip_text = true
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL

	location_label = _label("GOLDEN HEIGHTS  |  DAY / CLEAR", 16)
	location_label.clip_text = true
	location_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	gameplay_ui.add_child(location_label)

	minimap = MinimapScript.new()
	gameplay_ui.add_child(minimap)

	joystick = JoystickScript.new()
	joystick.moved.connect(_on_joystick_moved)
	gameplay_ui.add_child(joystick)

	action_grid = GridContainer.new()
	action_grid.columns = 2
	action_grid.add_theme_constant_override("h_separation", 7)
	action_grid.add_theme_constant_override("v_separation", 7)
	gameplay_ui.add_child(action_grid)
	for definition in [
		["ATTACK", "attack"], ["THROW", "throw"], ["USE", "use"],
		["VEHICLE", "vehicle"], ["BAG", "inventory"], ["EVENT", "event"],
		["PAUSE", "pause"]
	]:
		var button := _action_button(str(definition[0]), str(definition[1]))
		action_grid.add_child(button)

	toast_label = _label("", 18)
	toast_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	toast_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	toast_label.visible = false
	gameplay_ui.add_child(toast_label)


func _build_modal() -> void:
	modal_root = Control.new()
	modal_root.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	modal_root.mouse_filter = Control.MOUSE_FILTER_STOP
	modal_root.visible = false
	add_child(modal_root)
	var shade := ColorRect.new()
	shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	shade.color = Color(0.015, 0.025, 0.065, 0.90)
	shade.mouse_filter = Control.MOUSE_FILTER_STOP
	modal_root.add_child(shade)
	var panel := PanelContainer.new()
	panel.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	panel.offset_left = 18.0
	panel.offset_top = 18.0
	panel.offset_right = -18.0
	panel.offset_bottom = -18.0
	panel.add_theme_stylebox_override("panel", _panel_style())
	modal_root.add_child(panel)
	var margin := MarginContainer.new()
	margin.add_theme_constant_override("margin_left", 14)
	margin.add_theme_constant_override("margin_right", 14)
	margin.add_theme_constant_override("margin_top", 14)
	margin.add_theme_constant_override("margin_bottom", 14)
	panel.add_child(margin)
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	margin.add_child(scroll)
	modal_content = VBoxContainer.new()
	modal_content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	modal_content.add_theme_constant_override("separation", 9)
	scroll.add_child(modal_content)


func _layout() -> void:
	if gameplay_ui == null:
		return
	var viewport_size := Vector2(1280, 720) if size.x <= 0.0 or size.y <= 0.0 else size
	var portrait := viewport_size.y > viewport_size.x
	var compact := viewport_size.x < 600.0 or viewport_size.y < 500.0
	var tiny := viewport_size.x < 340.0
	status_panel.position = Vector2(12, 12)
	var status_width := minf(360.0, maxf(180.0, viewport_size.x - 24.0))
	if not compact:
		status_width = minf(360.0, maxf(250.0, viewport_size.x * 0.30))
	var status_height := clampf(viewport_size.y * 0.30, 150.0, 224.0)
	weight_label.visible = not compact
	heat_bar.visible = not compact
	status_panel.size = Vector2(status_width, status_height)
	status_panel.size.y = maxf(status_panel.size.y, status_panel.get_combined_minimum_size().y)
	var show_map := not compact and viewport_size.x >= 760.0 and viewport_size.y >= 500.0
	minimap.visible = show_map
	if show_map:
		minimap.size = Vector2(170, 170)
		minimap.position = Vector2(viewport_size.x - 188, 76)
	var location_x := status_panel.position.x + status_width + 16.0
	var location_y := 12.0
	var location_width := viewport_size.x - location_x - 12.0
	location_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	if viewport_size.x < 700.0:
		location_x = 12.0
		location_y = status_panel.position.y + status_panel.size.y + 10.0
		location_width = viewport_size.x - 24.0
		location_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	elif show_map:
		location_width = minf(location_width, viewport_size.x - 188.0 - location_x - 12.0)
	location_label.position = Vector2(location_x, location_y)
	location_label.size = Vector2(maxf(80.0, location_width), 44)
	var joystick_size := 158.0
	if compact:
		joystick_size = 132.0
	if tiny:
		joystick_size = 96.0
	elif portrait and viewport_size.x < 420.0:
		joystick_size = 112.0
	joystick.custom_minimum_size = Vector2(joystick_size, joystick_size)
	joystick.size = Vector2(joystick_size, joystick_size)
	joystick.position = Vector2(18, viewport_size.y - joystick_size - 18)
	var columns := 2 if portrait or compact else 3
	action_grid.columns = columns
	var button_width := 104.0
	var button_height := 54.0
	if compact:
		button_width = 88.0
		button_height = 48.0
	if portrait and viewport_size.x < 420.0:
		button_width = 82.0
	if tiny:
		button_width = 72.0
		button_height = 44.0
	for button in action_grid.get_children():
		button.custom_minimum_size = Vector2(button_width, button_height)
	var grid_width := button_width * float(columns) + 7.0 * float(columns - 1)
	var rows := int(ceil(float(action_grid.get_child_count()) / float(columns)))
	var grid_height := button_height * float(rows) + 7.0 * float(rows - 1)
	action_grid.size = Vector2(grid_width, grid_height)
	var grid_x := maxf(12.0, viewport_size.x - grid_width - 18.0)
	grid_x = maxf(grid_x, joystick.position.x + joystick_size + 8.0)
	action_grid.position = Vector2(grid_x, viewport_size.y - grid_height - 18.0)
	toast_label.position = Vector2(20, maxf(status_panel.position.y + status_panel.size.y + 58.0, viewport_size.y * 0.24))
	toast_label.size = Vector2(maxf(80.0, viewport_size.x - 40.0), 70)


func show_main_menu(has_save: bool) -> void:
	gameplay_ui.visible = false
	modal_root.visible = true
	_clear_modal()
	_add_title("CHAOS DISTRICT")
	_add_label("v0.1  |  Original open-world chaos sandbox", 16)
	_add_menu_button("New Game", "new_game")
	var continue_button := _add_menu_button("Continue", "continue_game")
	continue_button.disabled = not has_save
	_add_menu_button("Load Game", "load_menu")
	_add_menu_button("Tutorial", "tutorial")
	_add_menu_button("Sound: " + ("Off" if sound_muted else "On"), "sound")
	_add_menu_button("Quit", "quit")


func show_character_creation(hero: Dictionary) -> void:
	gameplay_ui.visible = false
	modal_root.visible = true
	creation_hero = hero.duplicate(true)
	creation_controls.clear()
	_clear_modal()
	_add_title("CREATE YOUR CHARACTER")
	_add_label("Choose %d modular layers. Every choice appears in the live preview and is saved with your character." % GameDataScript.appearance_layers().size(), 15)
	var available_width := maxf(280.0, size.x) if size.x > 0.0 else 1280.0
	var hero_row: Container
	if available_width < 700.0:
		hero_row = VBoxContainer.new()
	else:
		hero_row = HBoxContainer.new()
	hero_row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hero_row.add_theme_constant_override("separation", 18)
	modal_content.add_child(hero_row)
	creation_preview = CharacterPreviewScript.new()
	creation_preview.custom_minimum_size = Vector2(0, 270) if available_width < 700.0 else Vector2(320, 320)
	creation_preview.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	creation_preview.size_flags_vertical = Control.SIZE_EXPAND_FILL
	hero_row.add_child(creation_preview)
	var side := VBoxContainer.new()
	side.custom_minimum_size = Vector2(0, 0) if available_width < 700.0 else Vector2(280, 0)
	side.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	side.add_theme_constant_override("separation", 10)
	hero_row.add_child(side)
	var name_edit := LineEdit.new()
	name_edit.text = str(creation_hero.get("name", "ROOK"))
	name_edit.placeholder_text = "Character name"
	name_edit.custom_minimum_size = Vector2(0, 42)
	name_edit.add_theme_stylebox_override("normal", _button_style(Color(0.07, 0.12, 0.20), Color(0.25, 0.65, 0.80)))
	name_edit.add_theme_color_override("font_color", Color(0.90, 0.98, 1.0))
	name_edit.add_theme_color_override("font_placeholder_color", Color(0.55, 0.68, 0.78))
	name_edit.add_theme_font_size_override("font_size", 16)
	name_edit.text_changed.connect(_on_name_changed)
	side.add_child(name_edit)
	var preview_caption := _label("LIVE PREVIEW  |  ALL LAYERS", 14)
	preview_caption.add_theme_color_override("font_color", Color(0.35, 0.95, 1.0))
	side.add_child(preview_caption)
	var preview_note := _label("Mix colors, hair, face, clothing, gear and scars. Changes appear instantly.", 14)
	preview_note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	preview_note.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	side.add_child(preview_note)
	var random_button := _small_button("Randomize Look", "randomize_look")
	random_button.custom_minimum_size = Vector2(0, 42)
	side.add_child(random_button)
	var start_button := _small_button("Start Game", "start_game", creation_hero)
	start_button.custom_minimum_size = Vector2(0, 46)
	side.add_child(start_button)
	var back_button := _small_button("Back", "main_menu")
	back_button.custom_minimum_size = Vector2(0, 38)
	side.add_child(back_button)
	creation_preview.set_hero(creation_hero)
	var grid := GridContainer.new()
	grid.columns = 4 if available_width >= 1000.0 else (2 if available_width >= 340.0 else 1)
	grid.add_theme_constant_override("h_separation", 10)
	grid.add_theme_constant_override("v_separation", 10)
	grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	modal_content.add_child(grid)
	for layer in GameDataScript.appearance_layers():
		var layer_id := str(layer["id"])
		var card := PanelContainer.new()
		card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		card.add_theme_stylebox_override("panel", _card_style())
		var card_box := VBoxContainer.new()
		card_box.add_theme_constant_override("separation", 5)
		card.add_child(card_box)
		card_box.add_child(_label(str(layer["label"]), 14))
		var option := OptionButton.new()
		option.custom_minimum_size = Vector2(110, 40)
		option.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_style_option(option)
		var options: Array = layer["options"]
		var selected := 0
		for i in range(options.size()):
			option.add_item(str(options[i]["label"]))
			option.set_item_metadata(i, options[i]["value"])
			if options[i]["value"] == _current_appearance_value(creation_hero, layer_id):
				selected = i
		option.select(selected)
		option.item_selected.connect(_on_appearance_selected.bind(layer_id))
		card_box.add_child(option)
		grid.add_child(card)
		creation_controls[layer_id] = option


func show_game_hud() -> void:
	modal_root.visible = false
	gameplay_ui.visible = true


func show_pause() -> void:
	gameplay_ui.visible = true
	modal_root.visible = true
	_clear_modal()
	_add_title("PAUSED")
	_add_menu_button("Resume", "resume")
	_add_menu_button("Inventory & Crafting", "inventory")
	_add_menu_button("Character & Perks", "character")
	_add_menu_button("Save Game", "save_menu")
	_add_menu_button("Load Game", "load_menu")
	_add_menu_button("Tutorial", "tutorial")
	_add_menu_button("Sound: " + ("Off" if sound_muted else "On"), "sound")
	_add_menu_button("Main Menu", "main_menu")


func show_inventory(inventory: Dictionary, hero: Dictionary) -> void:
	gameplay_ui.visible = true
	modal_root.visible = true
	_clear_modal()
	_add_title("INVENTORY & CRAFTING")
	_add_label("Weight %.1f / %.1f  |  Ammo %d  |  Money $%d" % [InventoryScript.total_weight(inventory), InventoryScript.weight_limit(inventory, hero), int(inventory.get("ammo", 0)), int(hero.get("money", 0))], 15)
	_add_label("WEAPONS", 16)
	for weapon in inventory.get("weapons", []):
		var row := HBoxContainer.new()
		var text := "%s  [%s]" % [str(weapon.get("name", "Weapon")), str(weapon.get("rarity", "Common"))]
		if str(weapon.get("type", "")) == "throwable" or str(weapon.get("type", "")) == "explosive":
			text += "  x%d" % int(weapon.get("uses", 1))
		row.add_child(_label(text, 14))
		var equip := _small_button("Equip", "equip_weapon", str(weapon.get("id", "FISTS")))
		equip.disabled = str(inventory.get("selected_weapon", "")) == str(weapon.get("id", ""))
		row.add_child(equip)
		modal_content.add_child(row)
	_add_label("ITEMS", 16)
	var items: Array = inventory.get("items", [])
	if items.is_empty():
		_add_label("No items. Destroy props or collect glowing loot.", 14)
	for i in range(items.size()):
		var item: Dictionary = items[i]
		var row := HBoxContainer.new()
		row.add_child(_label("%s  [%s]" % [str(item.get("name", "Item")), str(item.get("rarity", "Common"))], 14))
		var item_kind := str(item.get("kind", ""))
		if item_kind == "consumable" or item_kind == "ammo":
			row.add_child(_small_button("Use", "use_item", i))
		else:
			row.add_child(_label("Crafting material", 13))
		modal_content.add_child(row)
	_add_label("RECIPES", 16)
	for recipe in InventoryScript.recipes():
		var row := HBoxContainer.new()
		var ingredients: Dictionary = recipe["ingredients"]
		var ingredient_text: Array = []
		for item_id in ingredients.keys():
			ingredient_text.append("%s x%d" % [str(GameDataScript.item_by_id(str(item_id))["name"]), int(ingredients[item_id])])
		row.add_child(_label("%s: %s (Int %d)" % [str(recipe["name"]), ", ".join(ingredient_text), int(recipe["required"])], 13))
		row.add_child(_small_button("Craft", "craft", str(recipe["id"])))
		modal_content.add_child(row)
	_add_menu_button("Close", "close_inventory")


func show_character(hero: Dictionary) -> void:
	gameplay_ui.visible = true
	modal_root.visible = true
	_clear_modal()
	_add_title("CHARACTER & PERKS")
	_add_label("Level %d  |  Skill points %d  |  Perk points %d" % [int(hero.get("level", 1)), int(hero.get("skill_points", 0)), int(hero.get("perk_points", 0))], 15)
	_add_label("STATS - spend skill points; there is no stat cap.", 15)
	var stats: Dictionary = hero.get("stats", {})
	for stat_name in GameDataScript.STAT_NAMES:
		var row := HBoxContainer.new()
		row.add_child(_label("%s: %d" % [str(stat_name), int(stats.get(stat_name, 0))], 14))
		row.add_child(_small_button("Train", "train_stat", str(stat_name)))
		modal_content.add_child(row)
	_add_label("PERKS - ranks can stack without a cap.", 15)
	for perk in ProgressionScript.perks():
		var row := HBoxContainer.new()
		row.add_child(_label("%s (rank %d): %s" % [str(perk["name"]), ProgressionScript.perk_count(hero, str(perk["id"])), str(perk["description"])], 13))
		row.add_child(_small_button("Apply", "apply_perk", str(perk["id"])))
		modal_content.add_child(row)
	_add_menu_button("Back", "close_character")


func show_saves(slots: Array, mode: String) -> void:
	gameplay_ui.visible = true
	modal_root.visible = true
	_clear_modal()
	_add_title("LOAD GAME" if mode == "load" else "SAVE GAME")
	for slot in slots:
		var row := HBoxContainer.new()
		row.add_child(_label("%s: %s" % [str(slot.get("name", "Slot")), "Empty" if not bool(slot.get("exists", false)) else "Saved"], 15))
		var action := "load_slot" if mode == "load" else "save_slot"
		var button := _small_button("Load" if mode == "load" else "Save", action, int(slot.get("slot", 1)))
		button.disabled = mode == "load" and not bool(slot.get("exists", false)) or mode == "save" and int(slot.get("slot", 1)) == 0
		row.add_child(button)
		modal_content.add_child(row)
	_add_menu_button("Back", save_return_action)


func show_dialogue(speaker: String, text: String, choices: Array) -> void:
	gameplay_ui.visible = true
	modal_root.visible = true
	_clear_modal()
	_add_title(speaker)
	var body := _label(text, 17)
	body.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	modal_content.add_child(body)
	for i in range(choices.size()):
		_add_menu_button(str(choices[i]), "dialogue_choice", i)


func show_tutorial(step: Dictionary) -> void:
	gameplay_ui.visible = true
	modal_root.visible = true
	_clear_modal()
	_add_title(str(step.get("title", "TUTORIAL")))
	var body := _label(str(step.get("body", "")), 17)
	body.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	modal_content.add_child(body)
	_add_menu_button("Next", "tutorial_next")
	_add_menu_button("Skip Tutorial", "tutorial_skip")


func show_game_over() -> void:
	gameplay_ui.visible = true
	modal_root.visible = true
	_clear_modal()
	_add_title("KNOCKED OUT")
	_add_label("The district wins this round. Respawn at the central crossing or load a save.", 16)
	_add_menu_button("Respawn", "respawn")
	_add_menu_button("Load Game", "load_menu")
	_add_menu_button("Main Menu", "main_menu")


func update_hud(state: Dictionary) -> void:
	if health_label == null:
		return
	var health := float(state.get("health", 0.0))
	var max_health := maxf(1.0, float(state.get("max_health", 100.0)))
	health_label.text = "HEALTH %d / %d" % [int(health), int(max_health)]
	health_bar.max_value = max_health
	health_bar.value = health
	level_label.text = "LEVEL %d  |  XP %d / %d" % [int(state.get("level", 1)), int(state.get("xp", 0)), int(state.get("xp_needed", 100))]
	money_label.text = "MONEY $%d" % int(state.get("money", 0))
	wanted_label.text = "WANTED %d  |  HEAT %d" % [int(state.get("wanted", 0)), int(state.get("heat", 0.0))]
	heat_bar.value = float(state.get("heat", 0.0))
	weapon_label.text = "%s  |  AMMO %d" % [str(state.get("weapon", "FISTS")), int(state.get("ammo", 0))]
	weight_label.text = "WEIGHT %.1f / %.1f" % [float(state.get("weight", 0.0)), float(state.get("weight_limit", 30.0))]
	location_label.text = "%s  |  %s" % [str(state.get("district", "DISTRICT")), str(state.get("weather", "DAY / CLEAR"))]
	if minimap != null:
		minimap.update_world(state)


func show_toast(text: String) -> void:
	if toast_label == null:
		return
	toast_label.text = text
	toast_label.visible = true
	toast_timer = 3.2


func set_sound_muted(value: bool) -> void:
	sound_muted = value


func _on_joystick_moved(value: Vector2) -> void:
	movement_changed.emit(value)


func _on_menu_button(action: String, value: Variant = null) -> void:
	if action == "randomize_look":
		_randomize_look()
		return
	menu_requested.emit(action, value)


func _on_name_changed(value: String) -> void:
	creation_hero["name"] = value.to_upper()
	_refresh_creation_preview()


func _on_appearance_selected(index: int, layer_id: String) -> void:
	var option: OptionButton = creation_controls[layer_id]
	GameDataScript.apply_appearance(creation_hero, layer_id, option.get_item_metadata(index))
	_refresh_creation_preview()


func _current_appearance_value(hero: Dictionary, layer_id: String) -> Variant:
	match layer_id:
		"skin": return hero.get("skin", Color(0.72, 0.48, 0.32))
		"hair": return hero.get("hair", Color(0.12, 0.10, 0.16))
		"hair_style": return int(hero.get("hair_style", 0))
		"face": return int(hero.get("face", 0))
		"body": return int(hero.get("body", 0))
		"shirt": return hero.get("shirt", Color(0.20, 0.75, 0.90))
		"pants": return hero.get("pants", Color(0.16, 0.20, 0.32))
		"shoes": return hero.get("shoes", Color(0.90, 0.90, 0.95))
		"shirt_style": return str(hero.get("equipment", {}).get("shirt", "TSHIRT"))
		"pants_style": return str(hero.get("equipment", {}).get("pants", "JEANS"))
		"shoe_style": return str(hero.get("equipment", {}).get("shoes", "SNEAKERS"))
	var equipment: Dictionary = hero.get("equipment", {})
	return equipment.get(layer_id, "NONE")


func _randomize_look() -> void:
	for layer in GameDataScript.appearance_layers():
		var layer_id := str(layer["id"])
		var option: OptionButton = creation_controls[layer_id]
		var index := randi() % option.item_count
		option.select(index)
		GameDataScript.apply_appearance(creation_hero, layer_id, option.get_item_metadata(index))
	_refresh_creation_preview()


func _refresh_creation_preview() -> void:
	if creation_preview != null:
		creation_preview.set_hero(creation_hero)


func _clear_modal() -> void:
	creation_preview = null
	for child in modal_content.get_children():
		modal_content.remove_child(child)
		child.queue_free()


func _add_title(text: String) -> void:
	var label := _label(text, 27)
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	label.add_theme_color_override("font_color", Color(0.55, 0.95, 1.0))
	modal_content.add_child(label)


func _add_label(text: String, font_size: int = 15) -> Label:
	var label := _label(text, font_size)
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	modal_content.add_child(label)
	return label


func _add_menu_button(text: String, action: String, value: Variant = null) -> Button:
	var button := Button.new()
	button.text = text
	button.custom_minimum_size = Vector2(0, 44)
	_style_button(button)
	button.pressed.connect(_on_menu_button.bind(action, value))
	modal_content.add_child(button)
	return button


func _small_button(text: String, action: String, value: Variant = null) -> Button:
	var button := Button.new()
	button.text = text
	button.custom_minimum_size = Vector2(82, 36)
	_style_button(button, 14)
	button.pressed.connect(_on_menu_button.bind(action, value))
	return button


func _action_button(text: String, action: String) -> Button:
	var button := Button.new()
	button.text = text
	button.focus_mode = Control.FOCUS_NONE
	_style_button(button, 15, Color(0.20, 0.72, 0.88))
	button.pressed.connect(_on_action_pressed.bind(action))
	return button


func _on_action_pressed(action: String) -> void:
	action_requested.emit(action)


func _label(text: String, font_size: int = 15) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_font_size_override("font_size", font_size)
	label.add_theme_color_override("font_color", Color(0.90, 0.96, 1.0))
	return label


func _progress_bar(color: Color) -> ProgressBar:
	var bar := ProgressBar.new()
	bar.show_percentage = false
	bar.custom_minimum_size = Vector2(0, 10)
	bar.max_value = 100.0
	bar.value = 0.0
	bar.add_theme_stylebox_override("fill", _flat_style(color))
	bar.add_theme_stylebox_override("background", _flat_style(Color(0.08, 0.10, 0.16)))
	return bar


func _button_style(fill: Color, border: Color) -> StyleBoxFlat:
	var style := _flat_style(fill)
	style.border_color = border
	style.set_border_width_all(1)
	style.set_corner_radius_all(4)
	style.content_margin_left = 8.0
	style.content_margin_right = 8.0
	style.content_margin_top = 5.0
	style.content_margin_bottom = 5.0
	return style


func _style_button(button: Button, font_size: int = 16, accent: Color = Color(0.25, 0.75, 0.95)) -> void:
	button.add_theme_stylebox_override("normal", _button_style(Color(0.07, 0.13, 0.22), accent.darkened(0.25)))
	button.add_theme_stylebox_override("hover", _button_style(Color(0.12, 0.25, 0.34), accent))
	button.add_theme_stylebox_override("pressed", _button_style(Color(0.16, 0.38, 0.46), accent.lightened(0.20)))
	button.add_theme_stylebox_override("disabled", _button_style(Color(0.07, 0.09, 0.13), Color(0.20, 0.25, 0.30)))
	button.add_theme_stylebox_override("focus", _button_style(Color(0.0, 0.0, 0.0, 0.0), accent))
	button.add_theme_color_override("font_color", Color(0.88, 0.96, 1.0))
	button.add_theme_color_override("font_hover_color", Color(1, 1, 1))
	button.add_theme_color_override("font_pressed_color", Color(1, 1, 1))
	button.add_theme_color_override("font_disabled_color", Color(0.42, 0.48, 0.55))
	button.add_theme_font_size_override("font_size", font_size)
	button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND


func _card_style() -> StyleBoxFlat:
	var style := _flat_style(Color(0.055, 0.085, 0.15, 0.96))
	style.border_color = Color(0.20, 0.42, 0.55, 0.85)
	style.set_border_width_all(1)
	style.set_corner_radius_all(5)
	style.content_margin_left = 10.0
	style.content_margin_right = 10.0
	style.content_margin_top = 8.0
	style.content_margin_bottom = 8.0
	return style


func _style_option(option: OptionButton) -> void:
	_style_button(option, 14, Color(0.25, 0.65, 0.80))


func _panel_style() -> StyleBoxFlat:
	var style := _flat_style(Color(0.035, 0.055, 0.12, 0.94))
	style.border_color = Color(0.25, 0.75, 0.95, 0.85)
	style.set_border_width_all(2)
	style.set_corner_radius_all(7)
	style.content_margin_left = 10.0
	style.content_margin_right = 10.0
	style.content_margin_top = 8.0
	style.content_margin_bottom = 8.0
	return style


func _flat_style(color: Color) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = color
	return style
