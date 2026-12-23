extends CharacterBody2D
## ผู้เล่น — เดิน8ทิศ + แอนิเมชัน CharacterRig (แยกร่าง: ท่าขยับจากโค้ด ไม่มีเฟรมซ้ำ)
## rig: เดิน = ขาสลับด้วย sin ต่อเนื่อง, หยุด = หายใจมุมข้างหน้า, ui_accept = ฟัน

const SPEED := 240.0

var rig: CharacterRig = null
var _last_view_side := true

func _ready() -> void:
    $Sprite2D.visible = false              # ปิด atlas เดิม — ใช้ rig แทน
    # ร่างกายสำหรับชนกำแพง/ผู้เล่นอื่น (เท้า = กล่องล่าง)
    var cs := CollisionShape2D.new()
    var rect := RectangleShape2D.new()
    rect.size = Vector2(26, 34)
    cs.shape = rect
    cs.position = Vector2(0, 17)
    add_child(cs)
    rig = CharacterRig.new()
    rig.female = false
    rig.position = Vector2(0, 34)          # จุดเท้า = กลางตัว (36) ขึ้นมาหน่อย
    add_child(rig)
    rig.set_view(true)
    rig.set_weapon("")

func _physics_process(_delta: float) -> void:
    var dir := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
    velocity = dir * SPEED
    move_and_slide()
    _drive_rig(dir)
    if Input.is_action_just_pressed("ui_accept"):
        if rig != null:
            rig.start_attack()

func _drive_rig(dir: Vector2) -> void:
    """ผูกสถานะ rig กับการเคลื่อนที่: เดิน/หยุด + มุมมองข้าง/หน้า + หันหน้า"""
    if rig == null or dir == Vector2.ZERO:
        if rig != null and rig.state != "idle":
            rig.state = "idle"
            if _last_view_side:
                rig.set_view(false)        # หยุด = มองหน้า เท้าชิด
                _last_view_side = false
        return
    rig.state = "walk"
    # เดินแนวข้าง (|x|>|y|) = มุมมองข้าง, ขึ้น-ลง = มองหน้า
    var side_view := absf(dir.x) > absf(dir.y)
    if side_view != _last_view_side:
        _last_view_side = side_view
        rig.set_view(side_view)
    rig.set_facing(1 if dir.x >= 0.0 else -1)
