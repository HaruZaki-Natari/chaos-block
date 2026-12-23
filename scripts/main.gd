extends Node2D
## จุดเริ่มพอร์ต Godot — หน้าหลักชั่วคราว (โครงกระดูก): floor + ผู้เล่น + kamera + HUD ง่ายๆ

@onready var hint: Label = $UI/Hint

func _ready() -> void:
	print("Chaos Block (Godot) ready")

func _process(_delta: float) -> void:
	hint.text = "Godot skeleton - arrow keys to move - %d FPS" % Engine.get_frames_per_second()
