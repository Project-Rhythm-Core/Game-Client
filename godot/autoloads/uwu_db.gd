extends Node

func _ready() -> void:
	var uwu_db := UwuDb.new()
	
	var game_path := _get_game_path()
	
	uwu_db.init_db(game_path.path_join("uwu.db"))
	uwu_db.check_integrity(game_path)

func _get_game_path() -> String:
	if OS.has_feature("editor"):
		return "/home/manolo/github/Project-Rhythm-Core/Game-Client/dev_data/"
	return OS.get_executable_path().get_base_dir()
