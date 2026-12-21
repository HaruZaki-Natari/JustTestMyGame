extends RefCounted

class_name DialogueManager

var active: bool = false
var speaker: String = ""
var text: String = ""
var choices: Array = []
var on_choice: Callable


func start_conversation(npc_name: String, mood: String = "NEUTRAL") -> void:
	active = true
	speaker = npc_name.to_upper()
	match mood:
		"HOSTILE":
			text = "You picked a bad street to cause trouble."
			choices = ["Back away", "Fight"]
		"FLEE":
			text = "Please, I just want to go home!"
			choices = ["Calm down", "Rob them"]
		_:
			text = "What do you need, stranger?"
			choices = ["Ask for work", "Buy something", "Leave"]


func choose(index: int) -> Dictionary:
	if not active or index < 0 or index >= choices.size():
		return {}
	var choice: String = str(choices[index])
	active = false
	match choice:
		"Ask for work":
			return {"text": "Clear the street and bring back scrap.", "reward": "SIDE QUEST", "quest": "SCRAP RUN"}
		"Buy something":
			return {"text": "Prices depend on your Charisma and Wanted level.", "shop": true}
		"Calm down":
			return {"text": "The civilian calms down.", "reputation": 2}
		"Rob them":
			return {"text": "You take a few coins. Word travels fast.", "money": 8, "heat": 1}
		"Fight":
			return {"text": "The conversation ends badly.", "combat": true}
	return {"text": "Goodbye.", "leave": true}


func close() -> void:
	active = false
	choices.clear()
