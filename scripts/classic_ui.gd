class_name ClassicUI
extends Control
## HUD + ปุ่มสไตล์ต้นฉบับ — พอร์ตจาก src/ui.rs ยุค v0.7 (Rust เดิม) แบบ immediate-mode
## แท่ง HP/STAMINA, ดาว wanted5ดวง, แถบ info (แตะสลับ FPS), จอยซ้ายแบบเกิดที่จุดสัมผัส,
## ปุ่ม ACT (บริบท) / ATTACK / EXIT — ทุก rect+สี+ระยะตามต้นฉบับเป๊ะ (สเกล min(w,h)/720)

const C_HP := Color8(0xd0, 0x48, 0x48)
const C_ST := Color8(0x3c, 0x9f, 0xd0)
const C_GOLD := Color8(0xf0, 0xc0, 0x30)
const C_STAR_OFF := Color(0.2, 0.2, 0.25, 0.8)
const C_FPS := Color8(0x9f, 0xc0, 0xd8)
const C_LABEL := Color(1, 1, 1, 0.95)
const C_SHADOW := Color(0, 0, 0, 0.85)
const HELD := Color8(0xff, 0xf0, 0xa0)

const R_STICK := 90.0          # รัศมีจอย (×s) — ตามต้นฉบับ radius = 90*s
const D_BTN := 92.0            # ปุ่มกลม (×s)
const ON_T := 0.30             # deadzone กด (hysteresis กันสั่น)
const OFF_T := 0.15

var _tex := {}
var _player: Node = null
var _stick_owner := -1         # index นิ้วที่ถือจอย (-1 = ไม่มี)
var _stick_at := Vector2.ZERO  # จุดเกิดจอย (ตามต้นฉบับ: ศูนย์กลาง = จุดสัมผัสแรก)
var _held_btn := ""
var _held_owner := -1
var _show_fps := false
var _move := {"ui_left": false, "ui_right": false, "ui_up": false, "ui_down": false}


func _ready() -> void:
    mouse_filter = Control.MOUSE_FILTER_IGNORE
    set_anchors_preset(Control.PRESET_FULL_RECT)
    _tex = {
        "base": load("res://assets/ui/joysticks/stick_base.png"),
        "knob": load("res://assets/ui/joysticks/stick_knob.png"),
        "interact": load("res://assets/ui/world/interact.png"),
        "vehicle": load("res://assets/ui/world/vehicle.png"),
        "pickup": load("res://assets/ui/world/pickup.png"),
        "melee": load("res://assets/ui/combat/melee.png"),
        "exit": load("res://assets/ui/vehicle/exit.png"),
    }
    _player = get_tree().get_first_node_in_group("player")


func _process(_d: float) -> void:
    queue_redraw()


## ---------- เลย์เอาต์ (ทุกคูณ s เหมือนต้นฉบับ) ----------
func _sc() -> float:
    var vs := get_viewport_rect().size
    return maxf(minf(vs.x, vs.y) / 720.0, 0.4)


func _hp_bar(s: float) -> Rect2:
    return Rect2(20.0 * s, 18.0 * s, 230.0 * s, 24.0 * s)


func _st_bar(s: float) -> Rect2:
    return Rect2(20.0 * s, 48.0 * s, 230.0 * s, 24.0 * s)


func _info_rect(s: float) -> Rect2:
    return Rect2(20.0 * s, 128.0 * s, 440.0 * s, 30.0 * s)


func _left_home(s: float) -> Vector2:
    var vs := get_viewport_rect().size
    return Vector2(150.0 * s, vs.y - 170.0 * s)


func _right_home(s: float) -> Vector2:
    var vs := get_viewport_rect().size
    return Vector2(vs.x - 170.0 * s, vs.y - 180.0 * s)


func _act_c(s: float) -> Vector2:
    return _left_home(s) + Vector2(175.0 * s, -55.0 * s)


func _atk_c(s: float) -> Vector2:
    return _right_home(s) + Vector2(40.0 * s, -160.0 * s)


func _exit_c(s: float) -> Vector2:
    return _right_home(s) + Vector2(40.0 * s, -170.0 * s)


func _sq(c: Vector2, d: float) -> Rect2:
    return Rect2(c - Vector2(d, d) * 0.5, Vector2(d, d))


## ---------- สภาพเกม ----------
func _driving() -> bool:
    for n in get_tree().get_nodes_in_group("car"):
        if n.get("driving") == true:
            return true
    return false


func _usable() -> Node:
    if _player == null:
        return null
    return _player.get("active_usable")


func _modal() -> bool:
    # ร้านค้าเปิด หรือ มินิแมพขยาย = ปล่อย input ให้ UI นั้น
    for n in get_tree().get_nodes_in_group("modal"):
        if (n as CanvasLayer) != null and (n as CanvasLayer).visible:
            return true
    var mm := get_node_or_null("../Minimap")
    if mm != null and mm.get("expanded") == true:
        return true
    return false


## ---------- วาด ----------
func _draw() -> void:
    if _player == null:
        _player = get_tree().get_first_node_in_group("player")
        if _player == null:
            return
    var s := _sc()
    var vs := get_viewport_rect().size
    var font := get_theme_default_font()

    # แท่งสถานะ (สไตล์ต้นฉบับ: พื้นดำ60% + แถบสี + ตัวอักษรขาวในแท่ง)
    _bar(s, _hp_bar(s), clampf(float(_player.get("hp")) / 100.0, 0.0, 1.0), C_HP,
            "HP %d" % int(maxf(float(_player.get("hp")), 0.0)))
    _bar(s, _st_bar(s), clampf(float(_player.get("stamina")) / 100.0, 0.0, 1.0), C_ST, "STAMINA")

    # ดาว wanted — 5 ดวงpentagon เหมือนต้นฉบับ (gold เมื่อติด)
    var w := int(_player.get("wanted"))
    for i in 5:
        var c := Vector2(34.0 * s + i * 34.0 * s, 94.0 * s)
        var col := C_GOLD if i < w else C_STAR_OFF
        var pts := PackedVector2Array()
        for k in 5:
            pts.append(c + Vector2.from_angle(deg_to_rad(-90.0 + k * 72.0)) * 14.0 * s)
        draw_colored_polygon(pts, col)

    # แถบ info (shadow 1px ดำเหมือนต้นฉบับ) — แตะเพื่อสลับ FPS
    var info := "$ %d" % int(_player.get("money"))
    var fs := int(24.0 * s)
    draw_string(font, Vector2(20.0 * s + 1.0, 133.0 * s + 1.0), info,
            HORIZONTAL_ALIGNMENT_LEFT, -1, fs, C_SHADOW)
    draw_string(font, Vector2(20.0 * s, 133.0 * s), info,
            HORIZONTAL_ALIGNMENT_LEFT, -1, fs, Color.WHITE)

    if _show_fps:
        draw_string(font, Vector2(vs.x - 150.0 * s, 244.0 * s), "%3d FPS" % Engine.get_frames_per_second(),
                HORIZONTAL_ALIGNMENT_LEFT, -1, int(24.0 * s), C_FPS)

    # ปุ่ม — ขับรถ = EXIT, เดิน = ATTACK + ACT (เมื่อมีบริบท)
    var driving := _driving()
    if driving:
        _btn(s, "exit", _exit_c(s), "EXIT", _held_btn == "exit")
    else:
        _btn(s, "melee", _atk_c(s), "", _held_btn == "attack")
        var u := _usable()
        if u != null:
            var kind := str(u.get("kind"))
            var key := "vehicle" if kind == "jack" else ("pickup" if kind in ["loot", "search", "dumpster"] else "interact")
            _btn(s, key, _act_c(s), str(u.get("prompt")), _held_btn == "act")

    # จอยซ้าย — ศูนย์กลาง = จุดสัมผัสตอนกด, idle = มุมซ้ายล่าง (ตามต้นฉบับ)
    var center := _stick_at if _stick_owner >= 0 else _left_home(s)
    var r := R_STICK * s
    var held := _stick_owner >= 0
    var knob := center
    if held:
        var off := _knob_off()
        knob = center + off
    draw_texture_rect(_tex["base"], _sq(center, r * 2.0), false, Color(1, 1, 1, 0.8) if not held else Color.WHITE)
    draw_texture_rect(_tex["knob"], _sq(knob, r), false, HELD if held else Color(1, 1, 1, 0.92))


func _bar(s: float, r: Rect2, frac: float, col: Color, tag: String) -> void:
    draw_rect(r, Color(0, 0, 0, 0.6))
    var f := Rect2(r.position + Vector2(3.0 * s, 3.0 * s),
            Vector2((r.size.x - 6.0 * s) * frac, r.size.y - 6.0 * s))
    draw_rect(f, col)
    draw_string(get_theme_default_font(), Vector2(r.position.x + 8.0 * s, r.position.y + 18.0 * s),
            tag, HORIZONTAL_ALIGNMENT_LEFT, -1, int(22.0 * s), Color.WHITE)


func _btn(s: float, key: String, c: Vector2, text: String, held: bool) -> void:
    var r := _sq(c, D_BTN * s)
    draw_texture_rect(_tex[key], r, false, HELD if held else Color.WHITE)
    if text != "":
        draw_string(get_theme_default_font(), Vector2(c.x - 110.0 * s, r.end.y + 14.0 * s + int(18.0 * s) * 0.8),
                text, HORIZONTAL_ALIGNMENT_CENTER, 220.0 * s, int(18.0 * s), C_LABEL)


func _knob_off() -> Vector2:
    # ใช้ _press_pos เป็นศูนย์กลาง (ตามต้นฉบับ: center = จุดสัมผัสแรก) ลากได้สูงสุด r
    var s := _sc()
    var r := R_STICK * s
    var last := _last_drag
    var off := last - _stick_at
    if off.length() > r:
        off = off.normalized() * r
    return off


var _last_drag := Vector2.ZERO


## ---------- input (สัมผัส = หลายนิ้วจริง, เดสก์ท็อป = เมาส์) ----------
func _input(e: InputEvent) -> void:
    if _modal():
        return
    var touch := DisplayServer.is_touchscreen_available()
    if touch and e is InputEventScreenTouch:
        if e.pressed:
            _press(e.index, e.position)
        else:
            _release(e.index)
    elif touch and e is InputEventScreenDrag:
        if e.index == _stick_owner:
            _last_drag = e.position
            _move_stick()
    elif not touch and e is InputEventMouseButton and e.button_index == MOUSE_BUTTON_LEFT:
        if e.pressed:
            _press(0, e.position)
        else:
            _release(0)
    elif not touch and e is InputEventMouseMotion and _stick_owner == 0:
        _last_drag = e.position
        _move_stick()


func _press(idx: int, pos: Vector2) -> void:
    var s := _sc()
    # แตะแถบ info = สลับ FPS (เหมือนต้นฉบับ)
    if _info_rect(s).has_point(pos):
        _show_fps = not _show_fps
        return
    # ปุ่มก่อน — จอยไม่เกิดใต้ปุ่ม (เทียบกับ used ของต้นฉบับ)
    if _driving():
        if _sq(_exit_c(s), D_BTN * s).has_point(pos):
            _held_btn = "exit"
            _held_owner = idx
            _accept()
            return
    else:
        if _sq(_atk_c(s), D_BTN * s).has_point(pos):
            _held_btn = "attack"
            _held_owner = idx
            if _player != null:
                _player.call("force_attack")
            return
        var u := _usable()
        if u != null and _sq(_act_c(s), D_BTN * s).has_point(pos):
            _held_btn = "act"
            _held_owner = idx
            _accept()
            return
    # จอย: ซ้าย45% จอ + ต่ำกว่า30% บน (เงื่อนไขเดียวกับต้นฉบับ)
    var vs := get_viewport_rect().size
    if _stick_owner < 0 and pos.y > vs.y * 0.3 and pos.x < vs.x * 0.45:
        _stick_owner = idx
        _stick_at = pos
        _last_drag = pos


func _release(idx: int) -> void:
    if idx == _stick_owner:
        _stick_owner = -1
        _clear_move()
    if idx == _held_owner:
        _held_btn = ""
        _held_owner = -1


func _move_stick() -> void:
    var s := _sc()
    var r := R_STICK * s
    var off := _last_drag - _stick_at
    if off.length() > r:
        off = off.normalized() * r
    var v := off / r
    _axis("ui_right", "ui_left", v.x)
    _axis("ui_down", "ui_up", v.y)


func _axis(pos_a: String, neg_a: String, val: float) -> void:
    if val > ON_T:
        _set_a(pos_a, true)
        _set_a(neg_a, false)
    elif val < -ON_T:
        _set_a(pos_a, false)
        _set_a(neg_a, true)
    elif absf(val) < OFF_T:
        _set_a(pos_a, false)
        _set_a(neg_a, false)


func _clear_move() -> void:
    for a in ["ui_left", "ui_right", "ui_up", "ui_down"]:
        _set_a(a, false)


func _set_a(action: String, on: bool) -> void:
    if bool(_move[action]) == on:
        return
    _move[action] = on
    var ev := InputEventAction.new()
    ev.action = action
    ev.pressed = on
    Input.parse_input_event(ev)


func _accept() -> void:
    var ev := InputEventAction.new()
    ev.action = "ui_accept"
    ev.pressed = true
    Input.parse_input_event(ev)
