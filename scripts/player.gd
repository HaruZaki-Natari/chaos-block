extends CharacterBody2D
## ผู้เล่น — เดิน8ทิศด้วย input vector (อนาล็อก/คีย์บอร์ดใช้โค้ดเดียวกัน)
## ตอนนี้ = skeleton: ขยับได้+หันหน้า; ระบบอาวุธ/แอนิเมชันเดินสลับขาตามมาในเฟสถัดไป

const SPEED := 240.0

func _physics_process(_delta: float) -> void:
	var dir := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
	velocity = dir * SPEED
	move_and_slide()
	if dir.x != 0.0:
		$Sprite2D.flip_h = dir.x < 0.0
