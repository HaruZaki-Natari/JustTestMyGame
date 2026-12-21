extends RefCounted

class_name WeatherSystem

var elapsed: float = 0.0
var day_length: float = 180.0
var is_night: bool = false
var rain: float = 0.0
var weather_name: String = "CLEAR"
var rng := RandomNumberGenerator.new()


func _init() -> void:
	rng.randomize()


func update_weather(delta: float) -> void:
	elapsed += delta
	var phase := fmod(elapsed, day_length) / day_length
	is_night = phase >= 0.72 or phase < 0.18
	if rng.randf() < delta * 0.015:
		weather_name = "RAIN" if rng.randf() < 0.65 else "CLEAR"
		rain = 1.0 if weather_name == "RAIN" else 0.0
	if weather_name == "RAIN":
		rain = minf(1.0, rain + delta * 0.15)
	else:
		rain = maxf(0.0, rain - delta * 0.15)


func sky_tint() -> Color:
	if is_night:
		return Color(0.10, 0.12, 0.28, 0.28)
	return Color(1.0, 0.75, 0.45, 0.05)


func label() -> String:
	var phase := "NIGHT" if is_night else "DAY"
	return phase + " / " + weather_name
