extends Node2D
## จุดเริ่มพอร์ต Godot — เมือง+ผู้เล่น(rig)+HUD+ระบบใช้ของ/ดรอป/ร้านค้า
## + ANIM_TEST (env): ทดสอบแอนิเมชันอัตโนมัติใน CI

@onready var hint: Label = $UI/Hint

var notice: Label = null
var _notice_token := 0
var _shop_layer: CanvasLayer = null
var _shop_money: Label = null

func _ready() -> void:
    add_to_group("main")
    print("Chaos Block (Godot) ready")
    _build_notice()
    _build_shop()
    _build_post()
    for p in get_tree().get_nodes_in_group("usable"):
        (p as UsableProp).activated.connect(_on_prop)
    if OS.get_environment("ANIM_TEST") == "1":
        _anim_test.call_deferred()

func _process(_delta: float) -> void:
    var player := get_node_or_null("Player") as Node
    var extra := ""
    if player != null:
        var prompt := ""
        var au = player.get("active_usable")
        if au != null:
            prompt = "  [SPACE] " + str(au.get("prompt"))
        extra = "  HP %d  $%d%s" % [int(player.get("hp")), int(player.get("money")), prompt]
    hint.text = "Chaos Block v0.8.4 - arrows move - SPACE use/talk/attack%s  | %d FPS" % [extra, Engine.get_frames_per_second()]


## ---------- Post FX: vignette + grade + grain (ทั้งจอ) ----------
func _build_post() -> void:
    var layer := CanvasLayer.new()
    layer.layer = 5
    add_child(layer)
    var rect := ColorRect.new()
    rect.color = Color(1, 1, 1, 1)
    rect.set_anchors_preset(Control.PRESET_FULL_RECT)
    rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
    var mat := ShaderMaterial.new()
    mat.shader = load("res://shaders/vignette.gdshader")
    rect.material = mat
    layer.add_child(rect)


## ---------- ข้อความแจ้งเตือน ----------
func _build_notice() -> void:
    notice = Label.new()
    notice.position = Vector2(24, 640)
    notice.add_theme_font_size_override("font_size", 22)
    notice.add_theme_color_override("font_color", Color(1, 0.95, 0.7))
    notice.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.9))
    notice.add_theme_constant_override("outline_size", 6)
    $UI.add_child(notice)
    notice.visible = false

func show_notice(text: String) -> void:
    _notice_token += 1
    var tok := _notice_token
    notice.text = text
    notice.visible = true
    get_tree().create_timer(2.2).timeout.connect(func() -> void:
        if tok == _notice_token:
            notice.visible = false)

## ---------- ระบบใช้ของ ----------
func _on_prop(prop: UsableProp) -> void:
    match prop.kind:
        "rest":
            var player := get_node("Player")
            player.set("hp", 100.0)
            show_notice("You rest a while — HP restored")
        "shop":
            _open_shop()
        "loot":
            _spawn_loot(prop)

func _spawn_loot(prop: UsableProp) -> void:
    var roll := randi() % 4
    var d := Drop.new()
    match roll:
        0:
            d.kind = "money"
            d.value = 5 + randi() % 36
        1:
            d.kind = "medkit"
            d.value = 1
        2:
            d.kind = "food"
            d.value = 1
        3:
            d.kind = "ammo"
            d.value = 1
    d.position = prop.global_position + Vector2(randf_range(-30, 30), randf_range(24, 46))
    add_child(d)

## ---------- ร้านค้า (ตู้กด) ----------
func _build_shop() -> void:
    _shop_layer = CanvasLayer.new()
    _shop_layer.visible = false
    add_child(_shop_layer)
    var panel := PanelContainer.new()
    panel.position = Vector2(440, 200)
    panel.custom_minimum_size = Vector2(400, 0)
    _shop_layer.add_child(panel)
    var box := VBoxContainer.new()
    box.add_theme_constant_override("separation", 10)
    panel.add_child(box)
    var title := Label.new()
    title.text = "VENDING MACHINE"
    title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
    title.add_theme_font_size_override("font_size", 24)
    box.add_child(title)
    _shop_money = Label.new()
    _shop_money.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
    box.add_child(_shop_money)
    _shop_btn(box, "Snack  $5  (+HP)", _buy_snack)
    _shop_btn(box, "Water  $3  (+Stamina)", _buy_water)
    var close := Button.new()
    close.text = "Close"
    close.pressed.connect(func() -> void: _shop_layer.visible = false)
    box.add_child(close)

func _shop_btn(box: VBoxContainer, text: String, cb: Callable) -> void:
    var b := Button.new()
    b.text = text
    b.pressed.connect(cb)
    box.add_child(b)

func _open_shop() -> void:
    var player := get_node("Player")
    _shop_money.text = "Your money: $%d" % int(player.get("money"))
    _shop_layer.visible = true

func _buy_snack() -> void:
    var player := get_node("Player")
    if int(player.get("money")) < 5:
        show_notice("Not enough money")
        return
    player.set("money", int(player.get("money")) - 5)
    player.set("hp", minf(float(player.get("hp")) + 25.0, 100.0))
    _shop_money.text = "Your money: $%d" % int(player.get("money"))
    show_notice("Ate a snack (+25 HP)")
    Vfx.spawn(self, (player as Node2D).global_position + Vector2(0, -30), "text", {"text": "+25 HP"})

func _buy_water() -> void:
    var player := get_node("Player")
    if int(player.get("money")) < 3:
        show_notice("Not enough money")
        return
    player.set("money", int(player.get("money")) - 3)
    player.set("stamina", minf(float(player.get("stamina")) + 50.0, 100.0))
    _shop_money.text = "Your money: $%d" % int(player.get("money"))
    show_notice("Drank water (+50 Stamina)")
    Vfx.spawn(self, (player as Node2D).global_position + Vector2(0, -30), "text", {"text": "+50 STA"})


## ---------- ANIM TEST (CI) ----------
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
