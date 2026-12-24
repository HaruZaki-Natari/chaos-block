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
    _build_minimap()
    _build_classic_ui()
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
        var wl := int(player.get("wanted"))
        var stars := ""
        if wl > 0:
            stars = "  WANTED " + ["", "★", "★★", "★★★"][clampi(wl, 0, 3)]
        extra = "  HP %d  $%d%s%s" % [int(player.get("hp")), int(player.get("money")), prompt, stars]
    hint.text = "Chaos Block v1.0.3 - arrows move - SPACE use/talk/attack - M map%s  | %d FPS" % [extra, Engine.get_frames_per_second()]


## ---------- มินิแมพ (P2): มุมขวาบน, คลิก/กด M ขยาย ----------
func _build_minimap() -> void:
    var mm := Minimap.new()
    mm.name = "Minimap"                      # ตั้งชื่อชัดเจน — อย่าพึ่งชื่อจาก class_name
    $UI.add_child(mm)


## ---------- Post FX: vignette + grade + grain (ทั้งจอ) ----------
func _build_post() -> void:
    var layer := CanvasLayer.new()
    layer.layer = 1                      # v1.0.1: ใต้ UI (layer2) — HUD ไม่โดนทับ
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
func _build_classic_ui() -> void:
    # v1.0.3: HUD + ปุ่มสไตล์ต้นฉบับ (พอร์ตจาก src/ui.rs ยุค v0.7) — แสดงทุกอุป (เมาส์=เดสก์ท็อป)
    var ui := ClassicUI.new()
    ui.name = "ClassicUI"
    $UI.add_child(ui)
    # ย้าย hint ใต้แถบ info (HUD คลาสสิกครองพื้นที่บนซ้ายแบบต้นฉบับ) — เนื้อหาไม่เปลี่ยน (gate13 ★)
    hint.offset_left = 20.0
    hint.offset_top = 170.0
    hint.offset_right = 960.0
    hint.offset_bottom = 198.0
    hint.add_theme_font_size_override("font_size", 16)
    hint.add_theme_color_override("font_color", Color(0.78, 0.88, 0.96, 0.92))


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
        "jack":
            var car := prop.traffic as TrafficCar
            var pl := get_node("Player") as Node2D
            if car != null and car.jack(pl):
                show_notice("Carjacked! Arrows = drive · SPACE = exit")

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
    _shop_layer.layer = 2                # เหนือ post FX — ร้านค้าไม่โดนม่านขาว
    _shop_layer.visible = false
    _shop_layer.add_to_group("modal")   # ClassicUI หยุดรับ input ตอนร้านเปิด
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
    """พิสูจน์ว่าแอนิเมชัน/ระบบทุกอย่างขยับจริง: rigผู้เล่น(เดิน/ฟัน/หายใจ) · NPC A/B ·
    ระบบพยาน ! ? 💬 · สัตว์(bob/หนี/เห่า/ผีเสื้อ) · ดรอปเด้ง · VFXทุกชนิด · มินิแมพ"""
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
    var n_legs := la.size()
    var prod := 0.0
    var amp := 0.0
    for i in n_legs:
        prod += la[i] * lb[i]
        amp += absf(la[i])
    prod /= maxf(n_legs, 1.0)
    amp /= maxf(n_legs, 1.0)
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

    # --- 3) ท่า idle: แขนหายใจเบาๆ ตลอด (ไม่แข็งค้าง) — เร่งเวลาเอง = ไม่ขึ้นกับ fps ---
    rig.state = "idle"
    rig.attack_t = -1.0
    var amin := arm.rotation
    var amax := arm.rotation
    for i in 120:                                # phase +2.0s → arg ครอบ > π = รับประกันแกว่ง
        rig._process(1.0 / 60.0)
        var rr := arm.rotation
        amin = minf(amin, rr)
        amax = maxf(amax, rr)
    if amax - amin < 0.01:
        _fail("idle breathing not animating: range=%.4f" % (amax - amin))
        return

    # --- 4) ชีต NPC ทุกเขต: ครบ 4×2 เฟรม + A/B สวนทางจริง (IoU-diff ≥ 0.18 ทุกแถวเดิน) ---
    # cop_armed ไม่อยู่ในลิสต์: ใช้เป็น stance ตอน ★≥2 (ท่า front/back นิ่ง — side เดินได้ 0.19+)
    for sname in ["npc_slum_m", "npc_slum_f", "npc_shop", "npc_cop", "npc_city", "npc_kid_m",
            "npc_kid_f", "npc_old_m", "npc_tall"]:
        for r in 3:                              # แถว 0-2 = back/front/side
            var p0 := "res://gen/base/%s_r%dc0.png" % [sname, r]
            var p1 := "res://gen/base/%s_r%dc1.png" % [sname, r]
            if not ResourceLoader.exists(p0) or not ResourceLoader.exists(p1):
                _fail("missing NPC cell: %s r%d" % [sname, r])
                return
            var dd := _ink_iou_diff(load(p0) as Texture2D, load(p1) as Texture2D)
            if dd < 0.18:
                _fail("%s r%d A/B stride diff too small: %.3f (need >=0.18)" % [sname, r, dd])
                return

    # --- 5) NPC สลับขาก้าว A/B จริงตอนเดิน (สลับไปมา >=4 ครั้ง ด้วย tick เอง120 ครั้ง) ---
    var npcs := get_tree().get_nodes_in_group("npc")
    if npcs.is_empty():
        _fail("no NPC in group")
        return
    var walker := npcs[0] as Npc
    if walker == null:
        _fail("npcs[0] is not Npc")
        return
    walker._wait = 0.0
    walker._emote_t = 9999.0
    walker.wander_radius = 99999.0
    walker._target = walker.position + Vector2(1000, 0)
    var seen := {}
    var switches := 0
    var last_tex: Texture2D = null
    for i in 120:                                # เร่งเวลาเอง (delta 0.05 ≈ ×3) = deterministic ทุก fps
        walker._physics_process(0.05)
        var tex: Texture2D = walker._sprite.texture
        if tex != last_tex:
            if last_tex != null:
                switches += 1
            seen[tex] = true
            last_tex = tex
    if seen.size() < 2:
        _fail("NPC never toggled A/B frames while walking")
        return
    if switches < 4:
        _fail("NPC stride toggled too few times: %d" % switches)
        return

    # --- 6) ระบบพยาน: หมัดเดียว = ! (ใกล้) + ? (กลาง) + ตำรวจวิ่งไล่ ! + 💬 เม้าท์ต่อ ---
    # จัดตำแหน่งให้คงที่ก่อน (กันการเดินเล่นรบกวนระยะพยาน)
    var cop_placed := false
    for n in get_tree().get_nodes_in_group("npc"):
        var nn := n as Npc
        if nn == null or nn.pose != "":
            continue                           # ข้ามท่านั่ง/นอน (ห้ามขยับจากเตียง/ม้านั่ง)
        match nn.sheet:
            "npc_shop":
                nn.position = Vector2(878, 458)
                nn._wait = 9999.0
                nn.velocity = Vector2.ZERO
            "npc_city":
                nn.position = Vector2(620, 456)
                nn._wait = 9999.0
                nn.velocity = Vector2.ZERO
            "npc_cop":
                if not cop_placed:
                    cop_placed = true
                    nn.position = Vector2(1352, 470)
                    nn._wait = 9999.0
                    nn.velocity = Vector2.ZERO
    get_tree().call_group("npc", "on_attack", Vector2(900, 460))
    var panic_npc: Npc = null
    var susp_npc: Npc = null
    var chase_npc: Npc = null
    for n in get_tree().get_nodes_in_group("npc"):
        var nn := n as Npc
        if nn.pose != "":
            continue                           # ท่านั่ง/นอนไม่ใช่พยาน
        if nn.sheet == "npc_shop":
            panic_npc = nn
        elif nn.sheet == "npc_city":
            susp_npc = nn
        elif nn.sheet == "npc_cop" and chase_npc == null:
            chase_npc = nn
    if panic_npc == null or susp_npc == null or chase_npc == null:
        _fail("witness NPCs missing (shop/city/cop)")
        return
    if panic_npc._react != "panic" or panic_npc._icon.text != "!":
        _fail("near NPC should panic with !: react=%s icon=%s" % [panic_npc._react, panic_npc._icon.text])
        return
    if chase_npc._react != "chase" or chase_npc._icon.text != "!":
        _fail("cop should chase with !: react=%s icon=%s" % [chase_npc._react, chase_npc._icon.text])
        return
    if susp_npc._react != "suspicious" or susp_npc._icon.text != "?":
        _fail("far NPC should be suspicious with ?: react=%s icon=%s" % [susp_npc._react, susp_npc._icon.text])
        return
    # เร่งเวลา: สงสัยหมด → ต้องเปลี่ยนเป็น 💬 เม้าท์ต่อ (tick เอง = sync)
    susp_npc._react_t = 0.01
    susp_npc._physics_process(1.0 / 60.0)
    susp_npc._physics_process(1.0 / 60.0)
    if susp_npc._react != "gossip" or susp_npc._icon.text != "💬":
        _fail("suspicious should end in gossip: react=%s icon=%s" % [susp_npc._react, susp_npc._icon.text])
        return

    # --- 7) สัตว์: ขยับตลอด (bob) + ตกใจหนี / สุนัขเห่า / ผีเสื้อไม่ตื่นตระหนก ---
    var pig := Animal.new()
    pig.species = "pigeon"
    pig.position = Vector2(9000, 9000)
    add_child(pig)
    var y0: float = pig._sprite.position.y
    var ydev := 0.0
    for i in 40:                                 # 40 tick = 0.67s > 1 คาบกระพือ (0.45s)
        pig._physics_process(1.0 / 60.0)
        ydev = maxf(ydev, absf(pig._sprite.position.y - y0))
    if ydev < 0.3:
        _fail("pigeon bob not animating: dev=%.3f" % ydev)
        pig.queue_free()
        return
    pig.startle(pig.global_position)
    if pig._state != "flee":
        _fail("pigeon should flee on startle: state=%s" % pig._state)
        pig.queue_free()
        return
    pig.queue_free()
    var dog := Animal.new()
    dog.species = "dog"
    dog.position = Vector2(9100, 9000)
    add_child(dog)
    dog.startle(dog.global_position)
    if dog._state != "excited" or not dog._bubble.visible:
        _fail("dog should bark (excited), not flee: state=%s" % dog._state)
        dog.queue_free()
        return
    dog.queue_free()
    var flit := Animal.new()
    flit.species = "butterfly"
    flit.position = Vector2(9200, 9000)
    add_child(flit)
    flit.startle(flit.global_position)
    if flit._state == "flee":
        _fail("butterfly should never panic")
        flit.queue_free()
        return
    flit.queue_free()

    # --- 8) ของดรอป: เด้งเบาๆ ตลอด (ของมีชีวิต) ---
    var drop := Drop.new()
    drop.position = Vector2(9300, 9000)
    add_child(drop)
    if drop._sprite == null:
        _fail("drop has no sprite")
        drop.queue_free()
        return
    var dy0: float = drop._sprite.position.y
    var dydev := 0.0
    for i in 40:                                 # 0.67s จาก t=0 → ถึงยอด sin เต็มๆ
        drop._physics_process(1.0 / 60.0)
        dydev = maxf(dydev, absf(drop._sprite.position.y - dy0))
    if dydev < 0.5:
        _fail("drop not bobbing: dev=%.3f" % dydev)
        drop.queue_free()
        return
    drop.queue_free()

    # --- 9) VFX ทุกชนิด spawn ได้ (poof/sparkle/arc/text/step) — _ready สร้าง sync ---
    for k in ["poof", "sparkle", "arc", "text", "step"]:
        Vfx.spawn(self, Vector2(9400, 9000), k, {"text": "T", "dir": 0.0})
    var nv := 0
    for c in get_children():
        if c is Vfx:
            nv += 1
    if nv < 5:
        _fail("vfx kinds missing: %d/5" % nv)
        return

    # --- 10) มินิแมพ: ติด UI, มีจุดผู้เล่น, ขยาย-หุบได้ ---
    var mm := get_node_or_null("UI/Minimap") as Minimap
    if mm == null:
        for c in $UI.get_children():         # เผื่อชื่อ node เพี้ยน — หาตามชนิด
            if c is Minimap:
                mm = c
                break
    if mm == null:
        _fail("no Minimap under UI")
        return
    if mm._player == null:
        _fail("minimap lost player ref")
        return
    mm.toggle()
    if not mm.expanded:
        _fail("minimap toggle to expand failed")
        return
    mm.toggle()
    if mm.expanded:
        _fail("minimap toggle back failed")
        return

    # --- 11) ท่านั่ง/นอน3ท่า: sprite แสดงจริง + อยู่นิ่งไม่เดิน + หายใจขยับ ---
    var posed: Array = []
    for n in get_tree().get_nodes_in_group("npc"):
        var pn := n as Npc
        if pn != null and pn.pose != "":
            posed.append(pn)
    if posed.size() < 9:
        _fail("expected 9 posed NPCs (3 เดิม + 6 ใหม่), got %d" % posed.size())
        return
    for pn2 in posed:
        if pn2._pose_sprite == null or not pn2._pose_sprite.visible:
            _fail("posed NPC missing pose sprite: " + pn2.sheet)
            return
    var still: Npc = posed[0]
    var p0pos: Vector2 = still.position
    var bmin: float = still._pose_sprite.scale.x
    var bmax := bmin
    for i in 60:                                # 1 วิ — ห้ามขยับ + หายใจต้องแกว่ง (min/max)
        still._physics_process(1.0 / 60.0)
        var sx: float = still._pose_sprite.scale.x
        bmin = minf(bmin, sx)
        bmax = maxf(bmax, sx)
    if still.position.distance_to(p0pos) > 0.5:
        _fail("posed NPC should not wander")
        return
    if bmax - bmin < 0.0005:
        _fail("posed NPC not breathing: range=%.5f" % (bmax - bmin))
        return

    # --- 12) การจราจร (system3): รถวิ่งจริงบนถนน + เคลื่อนที่ + อยู่ในเลน ---
    var tcars := get_tree().get_nodes_in_group("traffic_car")
    if tcars.size() < 4:
        _fail("traffic cars missing: %d" % tcars.size())
        return
    var tc := tcars[0] as TrafficCar
    var tx0: float = tc.position.x
    for i in 30:
        tc._physics_process(1.0 / 60.0)
    if absf(tc.position.x - tx0) < 5.0:
        _fail("traffic car not moving: dx=%.1f" % absf(tc.position.x - tx0))
        return
    if tc.position.y < 480.0 or tc.position.y > 760.0:
        _fail("traffic car off road: y=%.0f" % tc.position.y)
        return

    # --- 13) wanted (system4): ★ขึ้น → ดาวใน HUD + ตำรวจชักอาวุธที่ ★2 → หมดอายุลดดาว ---
    var w0 := int(player.get("wanted"))
    player.call("add_wanted", 2)
    await get_tree().process_frame
    await get_tree().process_frame
    if int(player.get("wanted")) < 2:
        _fail("add_wanted did not raise stars: %d" % int(player.get("wanted")))
        return
    if hint.text.find("★") < 0:
        _fail("HUD missing wanted star: " + hint.text)
        return
    var cop_n: Npc = null
    for n in get_tree().get_nodes_in_group("npc"):
        var cn := n as Npc
        if cn != null and cn.sheet == "npc_cop" and cn.pose == "":
            cop_n = cn
            break
    if cop_n == null:
        _fail("no cop for armed test")
        return
    cop_n._physics_process(1.0 / 60.0)
    if not cop_n._armed:
        _fail("cop should draw weapon at wanted>=2")
        return
    if String(cop_n._sprite.texture.resource_path).find("npc_cop_armed") < 0:
        _fail("cop armed sheet not loaded: %s" % String(cop_n._sprite.texture.resource_path))
        return
    player.set("wanted", w0)
    cop_n._physics_process(1.0 / 60.0)
    if cop_n._armed:
        _fail("cop should holster weapon when wanted=0")
        return
    # decay: เวลาหมด → ดาวลดเอง
    player.set("wanted", 1)
    player.set("_wanted_t", 0.01)
    player._physics_process(1.0 / 60.0)
    if int(player.get("wanted")) != 0:
        _fail("wanted should decay: %d" % int(player.get("wanted")))
        return

    # --- 14) บรรยากาศ (system5): ใบไม้ลอย + ฝูงนกบินผ่าน ---
    var amb := get_tree().get_first_node_in_group("ambience") as Ambience
    if amb == null:
        _fail("no Ambience node")
        return
    if amb._leaves.size() < 30:
        _fail("too few ambience leaves: %d" % amb._leaves.size())
        return
    var lx0: float = float(amb._leaves[0]["x"])
    amb._process(1.0 / 60.0)
    if is_equal_approx(float(amb._leaves[0]["x"]), lx0):
        _fail("ambience leaves not drifting")
        return
    amb._bird_t = 0.01
    amb._process(1.0 / 60.0)
    if amb._birds.is_empty():
        _fail("bird flock did not spawn")
        return

    # --- 15) แยกรถ (system3): คนขับหนี + wanted+1 + ขับได้ → ลงรถคืนสภาพ ---
    var npc_before := get_tree().get_nodes_in_group("npc").size()
    if not tc.jack(player as Node2D):
        _fail("jack refused")
        return
    if not tc.driving:
        _fail("car not in driving state")
        return
    if (player as Node).is_physics_processing():
        _fail("player physics should be off while driving")
        return
    if get_tree().get_nodes_in_group("npc").size() != npc_before + 1:
        _fail("driver did not flee the car")
        return
    if int(player.get("wanted")) < 1:
        _fail("carjack should raise wanted")
        return
    tc.exit_car()
    if tc.driving:
        _fail("car should release player on exit")
        return
    if not (player as Node).is_physics_processing() or not (player as Node2D).visible:
        _fail("player not restored after exit")
        return
    player.set("wanted", w0)

    var summary := "ANIM_TEST_PASS legs_amp=%.2f legs_prod=%.3f attack=%.2f idle=%.3f stride_sw=%d witness=ok animals=ok vfx=%d minimap=ok poses=3 breathing=ok traffic=%d wanted=ok ambience=%d jack=ok" % [amp, prod, max_diff, amax - amin, switches, nv, tcars.size(), amb._leaves.size()]
    print(summary)
    get_tree().quit(0)


func _ink_iou_diff(a: Texture2D, b: Texture2D) -> float:
    """ความต่าง A/B = 1 - IoU ของมาสก์หมึก (alpha>40) หลัง pad ให้เท่ากัน — ตรงกับ tools/slice_walk2"""
    var ia := a.get_image()
    var ib := b.get_image()
    if ia == null or ib == null:
        return 0.0
    if ia.is_compressed():
        ia.decompress()
    if ib.is_compressed():
        ib.decompress()
    if ia.get_format() != Image.FORMAT_RGBA8:
        ia.convert(Image.FORMAT_RGBA8)
    if ib.get_format() != Image.FORMAT_RGBA8:
        ib.convert(Image.FORMAT_RGBA8)
    var wa := ia.get_width()
    var wb := ib.get_width()
    var ha := ia.get_height()
    var hb := ib.get_height()
    var da := ia.get_data()
    var db := ib.get_data()
    var inter := 0
    var union := 0
    for y in maxi(ha, hb):
        var rowa := y * wa
        var rowb := y * wb
        for x in maxi(wa, wb):
            var va := x < wa and y < ha and da[(rowa + x) * 4 + 3] > 40
            var vb := x < wb and y < hb and db[(rowb + x) * 4 + 3] > 40
            if va and vb:
                inter += 1
            if va or vb:
                union += 1
    if union == 0:
        return 0.0
    return 1.0 - float(inter) / float(union)
