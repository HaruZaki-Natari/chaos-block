class_name TouchUI
extends CanvasLayer
## UI สัมผัสสำหรับมือถือ (v1.0.2) — จอยซ้าย (ui_*) + ปุ่ม ACT (ui_accept) + ปุ่ม MAP (KEY_M)
## ใช้ assets/ui ชุดเดิมตั้งแต่แรก: stick_base/knob, world/interact, slots/slot
## สร้างเฉพาะอุปที่มี touchscreen (CI headless = ไม่สร้าง → gate เดิมไม่กระทบ)

const STICK_BASE := "res://assets/ui/joysticks/stick_base.png"
const STICK_KNOB := "res://assets/ui/joysticks/stick_knob.png"
const ACT_ICON := "res://assets/ui/world/interact.png"
const MAP_ICON := "res://assets/ui/slots/slot.png"

const STICK_SIZE := 210.0
const KNOB_SIZE := 104.0
const ON_THRESHOLD := 0.34    # ดันเกินนี้ = เดิน
const OFF_THRESHOLD := 0.16   # กลับต่ำกว่านี้ = หยุด (กันสั่น)

var _area: Control = null
var _base: TextureRect = null
var _knob: TextureRect = null
var _dragging := false
var _stick_center := Vector2.ZERO
var _state := {"ui_left": false, "ui_right": false, "ui_up": false, "ui_down": false}


func _ready() -> void:
    layer = 2
    # ---------- พื้นที่จอย (ซ้ายล่าง) — anchors+offsets กันเพี้ยนทุกความละเอียด ----------
    _area = Control.new()
    _area.set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
    _area.offset_left = 16.0
    _area.offset_top = -340.0
    _area.offset_right = 16.0 + 480.0
    _area.offset_bottom = -340.0 + 324.0
    _area.mouse_filter = Control.MOUSE_FILTER_IGNORE
    add_child(_area)

    _base = _mk_tex(STICK_BASE, Vector2(40, 52), Vector2(STICK_SIZE, STICK_SIZE), 0.72)
    _area.add_child(_base)
    _knob = _mk_tex(STICK_KNOB, Vector2(40 + (STICK_SIZE - KNOB_SIZE) / 2.0, 52 + (STICK_SIZE - KNOB_SIZE) / 2.0),
            Vector2(KNOB_SIZE, KNOB_SIZE), 0.9)
    _area.add_child(_knob)

    # ---------- ปุ่ม ACT (ขวาล่าง) — ui_accept = use/talk/attack/exit car ----------
    var act := _mk_btn(ACT_ICON, Vector2(176, 176))
    act.set_anchors_preset(Control.PRESET_BOTTOM_RIGHT)
    act.offset_left = -216.0
    act.offset_top = -216.0
    act.offset_right = -40.0
    act.offset_bottom = -40.0
    act.pressed.connect(_on_act_down)
    act.button_up.connect(_on_act_up)   # Godot4: ไม่มี signal 'released' → ใช้ button_up
    add_child(act)

    # ---------- ปุ่ม MAP (ขวาล่าง ถัดจาก ACT) — ส่ง KEY_M เหมือนกดคีย์บอร์ด ----------
    var mapb := _mk_btn(MAP_ICON, Vector2(120, 120))
    mapb.set_anchors_preset(Control.PRESET_BOTTOM_RIGHT)
    mapb.offset_left = -372.0
    mapb.offset_top = -184.0
    mapb.offset_right = -252.0
    mapb.offset_bottom = -64.0
    mapb.pressed.connect(_on_map)
    add_child(mapb)
    var lbl := Label.new()
    lbl.text = "MAP"
    lbl.add_theme_font_size_override("font_size", 18)
    lbl.add_theme_color_override("font_color", Color(1, 1, 1, 0.95))
    lbl.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.9))
    lbl.add_theme_constant_override("outline_size", 5)
    lbl.set_anchors_preset(Control.PRESET_BOTTOM_RIGHT)
    lbl.offset_left = -372.0 + 32.0
    lbl.offset_top = -184.0 + 46.0
    lbl.offset_right = -252.0 - 32.0
    lbl.offset_bottom = -64.0 - 40.0
    lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
    add_child(lbl)


func _mk_tex(path: String, pos: Vector2, sz: Vector2, alpha: float) -> TextureRect:
    var t := TextureRect.new()
    t.texture = load(path)
    t.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
    t.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
    t.position = pos
    t.size = sz
    t.modulate = Color(1, 1, 1, alpha)
    t.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    t.mouse_filter = Control.MOUSE_FILTER_IGNORE
    return t


func _mk_btn(path: String, sz: Vector2) -> TextureButton:
    var b := TextureButton.new()
    b.texture_normal = load(path)
    b.ignore_texture_size = true
    b.stretch_mode = TextureButton.STRETCH_KEEP_ASPECT_CENTERED
    b.custom_minimum_size = sz
    b.modulate = Color(1, 1, 1, 0.88)
    b.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    return b


## ---------- จอย: จับ-ลาก-ปล่อย (mouse emulated จาก touch บน Android) ----------
func _input(e: InputEvent) -> void:
    if e is InputEventMouseButton and e.button_index == MOUSE_BUTTON_LEFT:
        if e.pressed and not _dragging:
            if _in_stick_zone(e.position):
                _dragging = true
                _stick_center = _base.global_position + _base.size * 0.5
                _update_stick(e.position)
        elif not e.pressed and _dragging:
            _dragging = false
            _knob.position = _base.position + Vector2((STICK_SIZE - KNOB_SIZE) / 2.0, (STICK_SIZE - KNOB_SIZE) / 2.0)
            _apply(Vector2.ZERO)
    elif e is InputEventMouseMotion and _dragging:
        _update_stick(e.position)


func _in_stick_zone(p: Vector2) -> bool:
    # โซนจอย = พื้นที่ _area + ยืดขึ้นด้านบน80px (ให้ลากได้สูงหน่อย)
    var r := Rect2(_area.global_position - Vector2(0, 80), _area.size + Vector2(0, 80))
    return r.has_point(p)


func _update_stick(p: Vector2) -> void:
    var d := p - _stick_center
    var max_r := (STICK_SIZE - KNOB_SIZE) * 0.5
    if d.length() > max_r:
        d = d.normalized() * max_r
    _knob.position = _base.position + Vector2((STICK_SIZE - KNOB_SIZE) / 2.0, (STICK_SIZE - KNOB_SIZE) / 2.0) + d
    var n := d / max_r
    # deadzone แบบ hysteresis ต่อแกน — กันสั่นตอนค่าขอบ
    _axis("ui_right", "ui_left", n.x)
    _axis("ui_down", "ui_up", n.y)


func _axis(pos_action: String, neg_action: String, v: float) -> void:
    if v > ON_THRESHOLD:
        _set_action(pos_action, true)
        _set_action(neg_action, false)
    elif v < -ON_THRESHOLD:
        _set_action(pos_action, false)
        _set_action(neg_action, true)
    elif absf(v) < OFF_THRESHOLD:
        _set_action(pos_action, false)
        _set_action(neg_action, false)


func _apply(v: Vector2) -> void:
    _set_action("ui_right", v.x > ON_THRESHOLD)
    _set_action("ui_left", v.x < -ON_THRESHOLD)
    _set_action("ui_down", v.y > ON_THRESHOLD)
    _set_action("ui_up", v.y < -ON_THRESHOLD)


func _set_action(action: String, on: bool) -> void:
    if bool(_state[action]) == on:
        return
    _state[action] = on
    var ev := InputEventAction.new()
    ev.action = action
    ev.pressed = on
    Input.parse_input_event(ev)


func _on_act_down() -> void:
    var ev := InputEventAction.new()
    ev.action = "ui_accept"
    ev.pressed = true
    Input.parse_input_event(ev)


func _on_act_up() -> void:
    var ev := InputEventAction.new()
    ev.action = "ui_accept"
    ev.pressed = false
    Input.parse_input_event(ev)


func _on_map() -> void:
    # เหมือนกด M บนคีย์บอร์ด — minimap.gd รอ KEY_M ใน _unhandled_input
    var down := InputEventKey.new()
    down.keycode = KEY_M
    down.pressed = true
    Input.parse_input_event(down)
    var up := InputEventKey.new()
    up.keycode = KEY_M
    up.pressed = false
    Input.parse_input_event(up)
