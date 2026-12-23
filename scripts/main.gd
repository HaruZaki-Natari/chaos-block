extends Node2D
## จุดเริ่มพอร์ต Godot — หน้าหลักชั่วคราว: floor + ผู้เล่น(rig) + kamera + HUD
## + ANIM_TEST (user arg): ทดสอบแอนิเมชันอัตโนมัติใน CI — ขาสลับจริง/ฟันทำงาน

@onready var hint: Label = $UI/Hint

func _ready() -> void:
    print("Chaos Block (Godot) ready")
    if OS.get_environment("ANIM_TEST") == "1":
        _anim_test.call_deferred()

func _process(_delta: float) -> void:
    hint.text = "Godot skeleton - arrows move - SPACE attack - %d FPS" % Engine.get_frames_per_second()


func _fail(msg: String) -> void:
    print("ANIM_TEST_FAIL: " + msg)
    push_error("ANIM_TEST_FAIL: " + msg)   # แสดงเป็น annotation ใน CI ด้วย
    get_tree().quit(1)


func _anim_test() -> void:
    """พิสูจน์ว่าแอนิเมชันถูก: (1) ขาA/B สวนทางกันจริงตอนเดิน (2) ท่าฟันขยับจริง"""
    await get_tree().process_frame
    var player := get_node_or_null("Player") as Node
    if player == null:
        _fail("no Player node")
        return
    var rig = player.get("rig")
    if rig == null:
        _fail("player has no rig")
        return
    if rig._sprites.is_empty() or not rig._sprites.has("leg_a"):
        _fail("rig has no leg sprites")
        return

    # ปิด physics ของ player ชั่วคราว — ไม่งั้น input=0 จะตั้ง rig เป็น idle ทับ test
    player.set_physics_process(false)

    # --- เดิน75เฟรม: ขาต้องสลับทาง (ค่าสัมประสิทธิ์ผลคูณติดลบ + มีแอมพลิจูด) ---
    rig.state = "walk"
    rig.set_view(true)
    rig.set_facing(1)
    var la: Array[float] = []
    var lb: Array[float] = []
    for i in 75:
        await get_tree().process_frame
        la.append((rig._sprites["leg_a"] as Node2D).rotation)
        lb.append((rig._sprites["leg_b"] as Node2D).rotation)
    var n := la.size()
    var prod := 0.0
    var amp := 0.0
    for i in n:
        prod += la[i] * lb[i]
        amp += absf(la[i])
    prod /= maxf(n, 1.0)
    amp /= maxf(n, 1.0)
    if amp < 0.05:
        _fail("walk amplitude too small: amp=%.3f" % amp)
        return
    if prod > -0.002:
        _fail("legs not alternating: mean(a*b)=%.4f (must be negative)" % prod)
        return

    # --- ฟัน: แขนขยับไกลกว่าท่า idle ---
    var arm := rig._sprites["arm_a"] as Node2D
    var before := arm.rotation
    rig.start_attack()
    var max_diff := 0.0
    for i in 12:
        await get_tree().process_frame
        max_diff = maxf(max_diff, absf(arm.rotation - before))
    if max_diff < 0.3:
        _fail("attack did not swing arm: max_diff=%.3f" % max_diff)
        return

    print("ANIM_TEST_PASS legs_amp=%.2f legs_prod=%.3f attack swing=%.2f" % [amp, prod, max_diff])
    get_tree().quit(0)
