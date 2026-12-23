class_name Npc
extends CharacterBody2D
## NPC — เดินเล่นรอบจุด, สลับขาก้าวตามเฟรม2คอลัมน์ (A/B), หันตามทิศ, อีโมเป็นระยะ, มือเปล่าเสมอ
## sheet = gen/base/{sheet}_r{r}c{c}.png (r0=back r1=front r2=side r3=3-4, c=A/B)

const SPEED := 55.0

var sheet := "npc_slum_m"
var wander_radius := 95.0

var _tex := []            # [row][col] Texture2D
var _sprite: Sprite2D = null
var _bubble: Label = null
var _step := 0.0
var _target := Vector2.ZERO
var _wait := 0.0
var _emote_t := 0.0
var _facing_right := true

func _ready() -> void:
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
    # ร่างกายกันชน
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
    _target = position
    _wait = randf_range(1.0, 3.0)
    _emote_t = randf_range(6.0, 14.0)
    _show_frame(1, 0)


func _physics_process(delta: float) -> void:
    if _sprite == null:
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
            # ทิศ+ท่าเดิน
            if absf(velocity.x) > 1.0:
                _facing_right = velocity.x > 0.0
                _step += delta * 5.5
                _show_frame(2, int(_step) % 2)     # side view, A/B สลับขาก้าว
            elif absf(velocity.y) > 1.0:
                _step += delta * 5.5
                _show_frame(0 if velocity.y < 0.0 else 1, int(_step) % 2)
            _sprite.flip_h = not _facing_right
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
