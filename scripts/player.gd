extends CharacterBody2D
## ผู้เล่น — เดิน8ทิศ + แอนิเมชัน CharacterRig + ระบบใช้ของ (อยู่ใกล้ = กด SPACE ใช้แทนโจมตี)

const SPEED := 240.0

var rig: CharacterRig = null
var hp := 100.0
var stamina := 100.0
var money := 25
var inventory := {}
var active_usable: UsableProp = null
var wanted := 0            # system4: ดาวต้องการ (0-3) — มีพยานเห็นอาชญากรรม = +1
var _wanted_t := 0.0

var _last_view_side := true
var _zone: Area2D = null
var _step_t := 0.0

func _ready() -> void:
    add_to_group("player")                 # สัตว์/NPC ใช้หาผู้เล่น
    $Sprite2D.visible = false              # ปิด atlas เดิม — ใช้ rig แทน
    # ร่างกายสำหรับชนกำแพง/ผู้เล่นอื่น (เท้า = กล่องล่าง)
    var cs := CollisionShape2D.new()
    var rect := RectangleShape2D.new()
    rect.size = Vector2(26, 34)
    cs.shape = rect
    cs.position = Vector2(0, 17)
    add_child(cs)
    # เขตตรวจวัตถุใช้ได้รอบตัว
    _zone = Area2D.new()
    var zc := CollisionShape2D.new()
    var zr := CircleShape2D.new()
    zr.radius = 58.0
    zc.shape = zr
    _zone.add_child(zc)
    add_child(_zone)
    _zone.area_entered.connect(_on_usable_enter)
    _zone.area_exited.connect(_on_usable_exit)
    # เงานุ่มใต้เท้า (เพิ่มก่อน rig = อยู่ใต้ตัวละคร)
    var sh := Sprite2D.new()
    sh.texture = load("res://gen/parts/shadow.png")
    sh.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    sh.position = Vector2(0, 32)
    sh.scale = Vector2(0.95, 0.42)
    sh.z_index = -1
    add_child(sh)
    rig = CharacterRig.new()
    rig.female = false
    rig.position = Vector2(0, 34)          # จุดเท้า = กลางตัว (36) ขึ้นมาหน่อย
    add_child(rig)
    rig.set_view(true)
    rig.set_weapon("")

func _physics_process(delta: float) -> void:
    # system4: wanted หมดอายุทีละดาวเมื่อเวลาผ่าน (ไม่ก่ออาชญากรรมต่อ)
    if wanted > 0:
        _wanted_t -= delta
        if _wanted_t <= 0.0:
            wanted -= 1
            _wanted_t = 22.0
    var dir := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
    velocity = dir * SPEED
    move_and_slide()
    _drive_rig(dir)
    # ฝุ่นเท้าตอนเดิน
    if velocity.length() > 40.0:
        _step_t -= delta
        if _step_t <= 0.0:
            _step_t = 0.3
            Vfx.spawn(get_tree().current_scene, global_position + Vector2(0, 34), "step")
    if Input.is_action_just_pressed("ui_accept"):
        if active_usable != null:
            active_usable.activated.emit(active_usable)   # ใช้ของก่อน (ไม่ต่อยแทน)
        elif rig != null:
            rig.start_attack()
            # แถบหมัด/ฟันกวาดตามทิศ (สไตล์เกม)
            Vfx.spawn(get_tree().current_scene, global_position + Vector2(0, -4),
                "arc", {"dir": 0.0 if facing_dir() >= 0.0 else PI})
            # system2: เสียงโจมตี/ทำลายของ = NPC พยานแถวนั้นรู้หมด + สัตว์ตกใจ
            get_tree().call_group("npc", "on_attack", global_position)
            get_tree().call_group("animal", "startle", global_position)
            # system4: มีพยาน (NPC ไม่นั่ง/นอน ภายในระยะเห็น) = wanted +1
            for n in get_tree().get_nodes_in_group("npc"):
                var nn := n as Npc
                if nn != null and nn.pose == "" and nn.global_position.distance_to(global_position) < 470.0:
                    add_wanted(1)
                    break


func force_attack() -> void:
    """ปุ่ม ATTACK ใน HUD คลาสสิก — ต่อย/ฟันเสมอ ไม่สน context (เหมือนปุ่ม melee ต้นฉบับ)"""
    if rig == null:
        return
    rig.start_attack()
    Vfx.spawn(get_tree().current_scene, global_position + Vector2(0, -4),
        "arc", {"dir": 0.0 if facing_dir() >= 0.0 else PI})
    get_tree().call_group("npc", "on_attack", global_position)
    get_tree().call_group("animal", "startle", global_position)
    for n in get_tree().get_nodes_in_group("npc"):
        var nn := n as Npc
        if nn != null and nn.pose == "" and nn.global_position.distance_to(global_position) < 470.0:
            add_wanted(1)
            break


func add_wanted(n: int = 1) -> void:
    """เพิ่มดาวต้องการ (cap 3) + ต่อเวลา decay"""
    wanted = clampi(wanted + n, 0, 3)
    _wanted_t = 22.0

func facing_dir() -> float:
    return 1.0 if rig == null or rig.facing >= 0 else -1.0

func _on_usable_enter(area: Area2D) -> void:
    if area is UsableProp:
        active_usable = area as UsableProp

func _on_usable_exit(area: Area2D) -> void:
    if area == active_usable:
        active_usable = null
        # อาจยังมีวัตถุใช้ได้อีกชิ้นในเขต — เช็คซ้ำ
        for a in _zone.get_overlapping_areas():
            if a is UsableProp:
                active_usable = a
                break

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
