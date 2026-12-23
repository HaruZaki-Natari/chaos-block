class_name Npc
extends CharacterBody2D
## NPC — เดินเล่นรอบจุด, สลับขาก้าวตามเฟรม2คอลัมน์ (A/B), หันตามทิศ, อีโมเป็นระยะ, มือเปล่าเสมอ
## + ระบบพยาน (system2): เห็นผู้เล่นโจมตี/ทำลายของ → ไอคอน ! ? 💬 + ปฏิกิริยาตามเขต
##   ตื่นตระหนก (panic=หนี), สงสัย (?=จ้อง+เม้าท์), ตำรวจ (chase=วิ่งเข้า — มือเปล่า ยังไม่เอาอาวุธ)
## sheet = gen/base/{sheet}_r{r}c{c}.png (r0=back r1=front r2=side r3=3-4, c=A/B)

const SPEED := 55.0
const PANIC_SPEED := 108.0
const CHASE_SPEED := 96.0

var sheet := "npc_slum_m"
var wander_radius := 95.0

var _tex := []            # [row][col] Texture2D
var _sprite: Sprite2D = null
var _bubble: Label = null
var _icon: Label = null   # ไอคอนปฏิกิริยา ! ? 💬
var _step := 0.0
var _target := Vector2.ZERO
var _wait := 0.0
var _emote_t := 0.0
var _facing_right := true
var _react := ""          # "" | panic | suspicious | gossip | chase
var _react_t := 0.0
var _react_pos := Vector2.ZERO
var _react_said := false
var pose := ""            # "" | sit_bench | sit_floor | sleep (ท่านั่ง/นอน — ไม่เดินเล่น)
var scale_k := 1.0        # ปรับส่วนสูง (เด็ก/ผู้ใหญ่/คนสูง — ให้ตัวไม่เท่ากัน)
var _pose_sprite: Sprite2D = null
var _pose_base := Vector2.ONE
var _breathe_t := 0.0
var _armed := false       # system4: ตำรวจชักอาวุธเมื่อ wanted ≥ 2 (มือเปล่าเสมอเมื่อไม่มีดาว)
var _hit_t := 0.0         # คูลดาวน์โจมตีของตำรวจติดอาวุธ

func _ready() -> void:
    add_to_group("npc")                   # ระบบพยานเรียกผ่าน group
    for r in range(4):
        var row := []
        for c in range(2):
            var p := "res://gen/base/%s_r%dc%d.png" % [sheet, r, c]
            row.append(load(p) if ResourceLoader.exists(p) else null)
        _tex.append(row)
    _sprite = Sprite2D.new()
    _sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    _sprite.centered = false
    var t0: Texture2D = _tex[1][0]
    if t0 != null:
        var k := 62.0 / t0.get_height()
        _sprite.scale = Vector2(k, k)
        _sprite.offset = Vector2(-t0.get_width() / 2.0, -t0.get_height())
    # เงานุ่มใต้เท้า (วาดก่อน sprite = อยู่ใต้)
    var sh := Sprite2D.new()
    sh.texture = load("res://gen/parts/shadow.png")
    sh.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    sh.position = Vector2(0, -2)
    sh.scale = Vector2(0.75, 0.36)
    sh.z_index = -1
    add_child(sh)
    add_child(_sprite)
    # ร่างกายกันชน (ท่านั่ง/นอน = ไม่มีกันชน เดินผ่านได้ ไม่กีดขวางทาง)
    if pose == "":
        var cs := CollisionShape2D.new()
        var rs := RectangleShape2D.new()
        rs.size = Vector2(24, 32)
        cs.shape = rs
        cs.position = Vector2(0, 16)
        add_child(cs)
    # ฟองคำพูด
    _bubble = Label.new()
    _bubble.position = Vector2(-60, -96)
    _bubble.custom_minimum_size = Vector2(120, 0)
    _bubble.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
    _bubble.add_theme_font_size_override("font_size", 14)
    _bubble.add_theme_color_override("font_color", Color(1, 1, 0.85))
    _bubble.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.9))
    _bubble.add_theme_constant_override("outline_size", 5)
    add_child(_bubble)
    _bubble.visible = false
    # ไอคอนปฏิกิริยา ! ? 💬 (ฟอนต์ระบบ = มีอีโมจิบนมือถือ/เดสก์ท็อป)
    _icon = Label.new()
    _icon.position = Vector2(-16, -144)
    _icon.custom_minimum_size = Vector2(44, 0)
    _icon.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
    _icon.add_theme_font_size_override("font_size", 34)
    _icon.add_theme_color_override("font_color", Color(1, 1, 1))
    _icon.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.95))
    _icon.add_theme_constant_override("outline_size", 7)
    var emoji := SystemFont.new()
    emoji.font_names = PackedStringArray(["Noto Color Emoji", "Segoe UI Emoji", "Apple Color Emoji", "sans-serif"])
    _icon.add_theme_font_override("font", emoji)
    add_child(_icon)
    _icon.visible = false
    _target = position
    _wait = randf_range(1.0, 3.0)
    _emote_t = randf_range(6.0, 14.0)
    if scale_k != 1.0:
        scale = Vector2(scale_k, scale_k)     # ส่วนสูงต่างกัน = ตัวไม่ซ้ำกัน
    if pose == "":
        _show_frame(1, 0)
    else:
        _setup_pose()


func _physics_process(delta: float) -> void:
    if _sprite == null:
        return
    # --- system4: wanted — ตำรวจไล่ผู้เล่นตลอด + ชักอาวุธเมื่อ ★≥2 (มือเปล่าเมื่อไม่มีดาว) ---
    if sheet == "npc_cop" and pose == "":
        _hit_t -= delta
        var pl := get_tree().get_first_node_in_group("player")
        var wl := int(pl.get("wanted")) if pl != null else 0
        if wl > 0:
            if _react != "chase":
                _set_react("chase", 2.0, "!", Color(1, 0.32, 0.26))
                _react_said = false
                _say(["Freeze!", "Stop right there!", "You're not getting away!"][randi() % 3])
            _react_pos = (pl as Node2D).global_position
            _react_t = maxf(_react_t, 1.2)       # ต่อเวลาไล่จนกว่า wanted จะหมด
            set_armed(wl >= 2)
        elif _armed:
            set_armed(false)
    # --- ปฏิกิริยาพยาน (system2) มาก่อนการเดินเล่นปกติ ---
    if _react != "":
        _react_step(delta)
        return
    # --- ท่านั่ง/นอน: อยู่นิ่ง หายใจเบาๆ (ไม่เดิน) ---
    if pose != "":
        _pose_step(delta)
        return
    # เดินไปเป้า
    if _wait <= 0.0:
        var to := _target - position
        if to.length() < 6.0:
            _wait = randf_range(2.0, 5.0)
            _target = _pick_spot()
            velocity = Vector2.ZERO
        else:
            velocity = to.normalized() * SPEED
            move_and_slide()
            _walk_frames(delta)
    else:
        _wait -= delta
        velocity = Vector2.ZERO
        # ยืน: มองหน้า A
        if _sprite.texture != _tex[1][0]:
            _show_frame(1, 0)

    # อีโมเป็นระยะ = ดูมีชีวิต
    _emote_t -= delta
    if _emote_t <= 0.0:
        _emote_t = randf_range(8.0, 16.0)
        _say(["...", "*yawn*", "*stretch*", "hmph", "*look around*"][randi() % 5])


## ---------- ระบบพยาน: เห็นผู้เล่นโจมตี/ทำลายของ ----------
func on_attack(pos: Vector2) -> void:
    """เรียกเมื่อผู้เล่นฟัน/ทำลายของ — ปฏิกิริยาตามระยะ + ตามเขต (มือเปล่าเสมอ)"""
    if pose != "":
        return                              # ท่านั่ง/นอน = ชิล ไม่รับรู้ (หลับก็หลับต่อ)
    if _react == "panic" or _react == "chase":
        return                              # กำลังหนี/ไล่อยู่ = ไม่ขัดจังหวะ
    var d := global_position.distance_to(pos)
    _react_pos = pos
    if sheet == "npc_cop":
        # ตำรวจ: วิ่งเข้าไปหาจุดเกิดเหตุ (มือเปล่า — อาวุธมีตอนระบบ wanted เท่านั้น)
        if d < 470.0:
            _react_said = false
            _set_react("chase", 3.2, "!", Color(1, 0.32, 0.26))
            _say(["Stop right there!", "Hey!! Hold it!", "Police! Freeze!"][randi() % 3])
        return
    if d < 215.0:
        # ใกล้ = ตื่นตระหนก หนีตาย
        _react_said = false
        _set_react("panic", 3.4, "!", Color(1, 0.32, 0.26))
        _say(_panic_line())
    elif d < 405.0:
        # ไกลขึ้น = สงสัย หยุดจ้อง แล้วเม้าท์ต่อ (💬)
        _react_said = false
        _set_react("suspicious", 3.0, "?", Color(1, 0.85, 0.3))
        _say(["Huh? What was that?", "Someone's fighting...", "What's going on?"][randi() % 3])


func _panic_line() -> String:
    """คำแตกตื่นตามเขต (สลัม/ร้าน/คนเมือง/ตำรวจ)"""
    var opts: Array = []
    match sheet:
        "npc_slum_m", "npc_slum_f", "npc_punk":
            opts = ["Not my problem!", "Screw this!", "Run!!", "The hell?!"]
        "npc_kid_m", "npc_kid_f":
            opts = ["Mom!!", "Hey!", "Run!"]
        "npc_shop":
            opts = ["Hey!! Stop that!", "Call the cops!", "Whoa!!"]
        "npc_cop":
            opts = ["Freeze!", "Stop right there!"]
        _:
            opts = ["Whoa!!", "Someone's crazy!", "Run!"]
    return opts[randi() % opts.size()]


func _set_react(state: String, dur: float, icon: String, col: Color) -> void:
    _react = state
    _react_t = dur
    _icon.text = icon
    _icon.add_theme_color_override("font_color", col)
    _icon.visible = true


func _end_react() -> void:
    _react = ""
    _react_t = 0.0
    if _icon != null:
        _icon.visible = false
    velocity = Vector2.ZERO
    _wait = randf_range(0.6, 2.0)          # ตั้งสติแป๊บแล้วค่อยเดินต่อ


func _react_step(delta: float) -> void:
    """เคลื่อนที่/แสดงผลระหว่างปฏิกิริยา + นับเวลาจบ"""
    _react_t -= delta
    match _react:
        "panic":
            var away := global_position - _react_pos
            if away.length() < 1.0:
                away = Vector2(1, 0)
            velocity = away.normalized() * PANIC_SPEED
            move_and_slide()
            _walk_frames(delta)
        "chase":
            var to := _react_pos - global_position
            if to.length() > 46.0:
                var spd := CHASE_SPEED
                var pl2 := get_tree().get_first_node_in_group("player")
                if pl2 != null and int(pl2.get("wanted")) > 0:
                    # ยิ่งมีดาวมากยิ่งไล่เร็ว (system4)
                    spd = CHASE_SPEED * (1.0 + int(pl2.get("wanted")) * 0.3)
                velocity = to.normalized() * spd
                move_and_slide()
                _walk_frames(delta)
            else:
                velocity = Vector2.ZERO    # ถึงจุดเกิดเหตุ = ยืนขวาง
                _show_frame(1, 0)
                _face_toward(_react_pos)
                # ตำรวจติดอาวุธ (wanted≥2) โจมตีผู้เล่นเมื่ออยู่ใกล้
                if _armed and _hit_t <= 0.0:
                    var pl3 := get_tree().get_first_node_in_group("player")
                    if pl3 != null and global_position.distance_to((pl3 as Node2D).global_position) < 48.0:
                        _hit_t = 0.9
                        var hp := float(pl3.get("hp"))
                        pl3.set("hp", maxf(hp - 9.0, 1.0))
                        Vfx.spawn(get_tree().current_scene, (pl3 as Node2D).global_position + Vector2(0, -34), "text", {"text": "-9 HP"})
        _:                                  # suspicious / gossip = ยืนจ้อง
            velocity = Vector2.ZERO
            if _sprite.texture != _tex[1][0]:
                _show_frame(1, 0)
            _face_toward(_react_pos)
    if _react_t <= 0.0:
        if _react == "suspicious" and not _react_said:
            # เลิกสงสัย → เม้าท์ต่ออีกนิด (💬)
            _react_said = true
            _set_react("gossip", 1.7, "💬", Color(0.65, 0.95, 1.0))
            _say(["Did you see that?", "Crazy...", "Someone's fighting!"][randi() % 3])
        else:
            _end_react()


func _face_toward(p: Vector2) -> void:
    if absf(p.x - global_position.x) > 4.0:
        _facing_right = p.x > global_position.x
        _sprite.flip_h = not _facing_right


## ---------- system4: สลับชีตตำรวจติดอาวุธ (มีปืน) — โหลดใหม่ + ปรับสัดส่วนตามสูงชีต ----------
func set_armed(a: bool) -> void:
    if _armed == a:
        return
    var target := "npc_cop_armed" if a else "npc_cop"
    if a and not ResourceLoader.exists("res://gen/base/%s_r1c0.png" % target):
        return                                # ไม่มีชีตติดอาวุธ = อยู่มือเปล่าต่อ (ปลอดภัย)
    _armed = a
    _tex.clear()
    for r in range(4):
        var row := []
        for c in range(2):
            var p := "res://gen/base/%s_r%dc%d.png" % [target, r, c]
            row.append(load(p) if ResourceLoader.exists(p) else null)
        _tex.append(row)
    var t0: Texture2D = _tex[1][0]
    if t0 != null:
        var k := 62.0 / t0.get_height()
        _sprite.scale = Vector2(k, k)
        _sprite.offset = Vector2(-t0.get_width() / 2.0, -t0.get_height())
    _show_frame(1, 0)


func _walk_frames(delta: float) -> void:
    """แสดงท่าเดินตาม velocity (A/B สลับขาก้าว) — ใช้ทั้งเดินเล่นและตอนตื่นตระหนก"""
    if absf(velocity.x) > 1.0:
        _facing_right = velocity.x > 0.0
        _step += delta * 5.5
        _show_frame(2, int(_step) % 2)      # side view, A/B สลับขาก้าว
    elif absf(velocity.y) > 1.0:
        _step += delta * 5.5
        _show_frame(0 if velocity.y < 0.0 else 1, int(_step) % 2)
    _sprite.flip_h = not _facing_right


## ---------- ท่านั่ง/นอน (v0.8.6): sprite นิ่ง + หายใจเบา + อีโมเป็นระยะ ----------
func _setup_pose() -> void:
    var path := "res://gen/parts/pose_%s.png" % pose
    if not ResourceLoader.exists(path):
        push_warning("missing pose: " + path)
        return
    var t := load(path) as Texture2D
    _pose_sprite = Sprite2D.new()
    _pose_sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    _pose_sprite.centered = false
    # fit ตามประเภทท่า: ยืน = สูงเท่าคนเดิน / นั่ง-คุกเข่า-นอนพื้น = เตี้ยกว่า / นอน = กว้างพอดีเตียง
    var k: float
    if pose == "sleep":
        k = 80.0 / t.get_width()
    elif pose == "lean" or pose == "stand_wait":
        k = 62.0 / t.get_height()
    else:
        k = 50.0 / t.get_height()
    _pose_sprite.scale = Vector2(k, k)
    _pose_sprite.offset = Vector2(-t.get_width() / 2.0, -t.get_height())
    _pose_base = _pose_sprite.scale
    add_child(_pose_sprite)


func _pose_step(delta: float) -> void:
    """ท่านั่ง/นอน: อยู่นิ่งสนิท + หายใจเบาๆ + อีโมเป็นระยะ"""
    _breathe_t += delta
    if _pose_sprite != null:
        var b := 1.0 + sin(_breathe_t * 2.2) * 0.015
        _pose_sprite.scale = _pose_base * Vector2(b, b)
    _emote_t -= delta
    if _emote_t <= 0.0:
        _emote_t = randf_range(9.0, 16.0)
        if pose == "sleep":
            _say(["*zzz*", "*Zzzz*", "*soft snore*"][randi() % 3])
        else:
            _say(["*sigh*", "*looks around*", "*hums*"][randi() % 3])


func _pick_spot() -> Vector2:
    var a := randf() * TAU
    var r := randf() * wander_radius
    return position + Vector2(cos(a), sin(a)) * r


func _show_frame(row: int, col: int) -> void:
    if row < _tex.size() and col < _tex[row].size() and _tex[row][col] != null:
        _sprite.texture = _tex[row][col]


func _say(text: String) -> void:
    _bubble.text = text
    _bubble.visible = true
    get_tree().create_timer(1.8).timeout.connect(func() -> void:
        if _bubble != null:
            _bubble.visible = false)
