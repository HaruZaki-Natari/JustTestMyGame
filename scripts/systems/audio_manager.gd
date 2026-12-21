extends Node

class_name GameAudio

const SAMPLE_RATE: int = 22050
const PLAYER_COUNT: int = 6

var players: Array = []
var streams: Dictionary = {}
var next_player: int = 0
var muted: bool = false


func _ready() -> void:
	for i in range(PLAYER_COUNT):
		var player := AudioStreamPlayer.new()
		player.volume_db = -8.0
		add_child(player)
		players.append(player)


func play_sound(sound_name: String) -> void:
	if muted or players.is_empty():
		return
	if not streams.has(sound_name):
		streams[sound_name] = _make_sound(sound_name)
	var player: AudioStreamPlayer = players[next_player % players.size()]
	next_player += 1
	player.stream = streams[sound_name]
	player.play()


func toggle_mute() -> bool:
	muted = not muted
	if muted:
		for player in players:
			player.stop()
	return muted


func _make_sound(sound_name: String) -> AudioStreamWAV:
	var duration := 0.12
	var frequency := 240.0
	var noisy := false
	match sound_name:
		"punch":
			duration = 0.10
			frequency = 150.0
		"shot":
			duration = 0.09
			frequency = 900.0
			noisy = true
		"explosion":
			duration = 0.38
			frequency = 75.0
			noisy = true
		"pickup", "ui", "craft":
			duration = 0.10
			frequency = 660.0 if sound_name != "craft" else 440.0
		"hurt":
			duration = 0.18
			frequency = 110.0
		"vehicle":
			duration = 0.16
			frequency = 180.0
	var frame_count := int(SAMPLE_RATE * duration)
	var bytes := PackedByteArray()
	bytes.resize(frame_count * 2)
	for i in range(frame_count):
		var t := float(i) / float(SAMPLE_RATE)
		var envelope := pow(1.0 - float(i) / float(frame_count), 1.7)
		var sample := sin(TAU * frequency * t) * envelope * 0.55
		if noisy:
			sample = (randf() * 2.0 - 1.0) * envelope * 0.65 + sample * 0.35
		var value := int(clampf(sample, -1.0, 1.0) * 32767.0)
		bytes.encode_s16(i * 2, value)
	var stream := AudioStreamWAV.new()
	stream.format = AudioStreamWAV.FORMAT_16_BITS
	stream.mix_rate = SAMPLE_RATE
	stream.stereo = false
	stream.data = bytes
	return stream
