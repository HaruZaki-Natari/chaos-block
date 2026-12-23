class_name Minimap
extends Control
## มินิแมพมุมขวา (P2) — ถนน/ฟุตบาท/ทางม้าลาย/เขต/ตึก + จุดสด: ผู้เล่น(ขาว) NPC(เหลือง)
## สัตว์(ส้ม) รถ(เทา) ของใช้ได้(เขียวมิ้นต์) — คลิกหรือกด M = ขยายเป็นแผนที่เมืองใหญ่
## วาดทั้งหมดจากตำแหน่งจริงในโลก (group) = ตรงกับแมพเสมอ

const WORLD := Rect2(-600, -600, 4400, 3400)
const SMALL_SIZE := Vector2(224, 172)
const BIG_SIZE := Vector2(672, 516)

var expanded := false
var _player: Node2D = null
var _s := 0.0              # สเกลโลก→แผนที่ (คำนวณตอน _draw)
var _org := Vector2.ZERO   # จุดเริ่ม WORLD ในพิกัดแผง

func _ready() -> void:
    mouse_filter = Control.MOUSE_FILTER_STOP
    _place()
    _player = get_tree().get_first_node_in_group("player")
    queue_redraw()


func _place() -> void:
    if expanded:
        size = BIG_SIZE
        position = Vector2((1280.0 - BIG_SIZE.x) * 0.5, (720.0 - BIG_SIZE.y) * 0.5)
    else:
        size = SMALL_SIZE
        # มุมขวาบน — ใต้แถบ hint (hint อยู่ซ้าย)
        position = Vector2(1280.0 - SMALL_SIZE.x - 18.0, 64.0)


func toggle() -> void:
    expanded = not expanded
    _place()
    queue_redraw()


func _unhandled_input(e: InputEvent) -> void:
    if e is InputEventKey and e.pressed and not e.echo and e.keycode == KEY_M:
        toggle()
        get_viewport().set_input_as_handled()


func _gui_input(e: InputEvent) -> void:
    if e is InputEventMouseButton and e.pressed and e.button_index == MOUSE_BUTTON_LEFT:
        toggle()
        accept_event()


func _process(_delta: float) -> void:
    if _player == null:
        _player = get_tree().get_first_node_in_group("player")
    queue_redraw()


## ---------- เครื่องมือแปลงพิกัด ----------
func _m(p: Vector2) -> Vector2:
    return _org + (p - WORLD.position) * _s


func _rect(r: Rect2) -> Rect2:
    return Rect2(_m(r.position), r.size * _s)


func _dot(p: Vector2, world_r: float, col: Color) -> void:
    draw_circle(_m(p), maxf(world_r * _s, 1.5), col)


## ---------- วาด ----------
func _draw() -> void:
    # กรอบแผง (สไตล์ UI อุ่น ๆ ไม่ใช่ฟ้า)
    draw_rect(Rect2(Vector2.ZERO, size), Color(0.06, 0.06, 0.08, 0.93), true)
    draw_rect(Rect2(Vector2.ZERO, size), Color(0.82, 0.72, 0.48, 0.9), false, 2.0)
    # พื้นที่แผนที่ — letterbox คงสัดส่วนโลก
    var inner := Rect2(5, 5, size.x - 10.0, size.y - 10.0)
    _s = minf(inner.size.x / WORLD.size.x, inner.size.y / WORLD.size.y)
    _org = Vector2(
        inner.position.x + (inner.size.x - WORLD.size.x * _s) * 0.5,
        inner.position.y + (inner.size.y - WORLD.size.y * _s) * 0.5)
    _draw_world()
    if expanded:
        _draw_labels()


func _draw_world() -> void:
    # พื้นหญ้า
    draw_rect(_rect(WORLD), Color(0.30, 0.42, 0.27), true)
    # ลานดิน (ตะวันตก) + สวนสาธารณะ (ใต้)
    draw_rect(_rect(Rect2(-600, 950, 760, 520)), Color(0.55, 0.45, 0.31), true)
    draw_rect(_rect(Rect2(-200, 930, 1700, 620)), Color(0.33, 0.52, 0.31), true)
    # ฟุตบาท (ใหญ่กว่าถนน) แล้วค่อยถนนทับ
    var side := Color(0.58, 0.56, 0.52)
    draw_rect(_rect(Rect2(-600, 416, 4400, 64)), side, true)
    draw_rect(_rect(Rect2(-600, 760, 4400, 64)), side, true)
    draw_rect(_rect(Rect2(1296, -600, 64, 3400)), side, true)
    draw_rect(_rect(Rect2(1640, -600, 64, 3400)), side, true)
    # ถนนสายหลัก + ถนนซอย (สี่แยก)
    var road := Color(0.21, 0.21, 0.23)
    draw_rect(_rect(Rect2(-600, 480, 4400, 280)), road, true)
    draw_rect(_rect(Rect2(1360, -600, 280, 3400)), road, true)
    # ทางม้าลาย4 ปากทาง
    for cr: Rect2 in [Rect2(1248, 480, 96, 280), Rect2(1656, 480, 96, 280),
            Rect2(1360, 404, 280, 96), Rect2(1360, 740, 280, 96)]:
        draw_rect(_rect(cr), Color(0.78, 0.78, 0.74), true)
    # เขตตาม shader grade ( downtown อุ่น / สลัม ขมุกขมัว )
    draw_rect(_rect(Rect2(180, 60, 1240, 460)), Color(1.0, 0.96, 0.90, 0.16), true)
    draw_rect(_rect(Rect2(1460, 60, 980, 460)), Color(0.5, 0.45, 0.40, 0.42), true)
    # อาคาร4 หลัง (ตาม footprint จริง: ฐาน y416 ยกขึ้น 340)
    for b: Rect2 in [Rect2(170, 76, 261, 340), Rect2(693, 76, 253, 340),
            Rect2(1749, 76, 262, 340), Rect2(2289, 76, 261, 340)]:
        draw_rect(_rect(b), Color(0.62, 0.60, 0.58), true)
        draw_rect(_rect(b), Color(0.40, 0.38, 0.36), false, maxf(_s * 10.0, 1.0))
    # ---- จุดสดจากตำแหน่งจริงในโลก ----
    for u in get_tree().get_nodes_in_group("usable"):
        if u is Animal:
            continue
        _dot((u as Node2D).global_position, 34.0, Color(0.35, 0.9, 0.75))
    for c in get_tree().get_nodes_in_group("car"):
        _dot((c as Node2D).global_position, 64.0, Color(0.62, 0.66, 0.72))
    for a in get_tree().get_nodes_in_group("animal"):
        if not (a as Node).visible:
            continue                        # หนี/หาย = ไม่ขึ้นแผนที่
        _dot((a as Node2D).global_position, 26.0, Color(1.0, 0.62, 0.30))
    for n in get_tree().get_nodes_in_group("npc"):
        _dot((n as Node2D).global_position, 30.0, Color(1.0, 0.85, 0.30))
    # ผู้เล่น: วงแหวนดำ + จุดขาว (เห็นชัดสุด)
    if _player != null:
        var pp := _m(_player.global_position)
        var pr := maxf(56.0 * _s, 3.5)
        draw_circle(pp, pr + 2.0, Color(0, 0, 0, 0.85))
        draw_circle(pp, pr, Color(1, 1, 1))


func _draw_labels() -> void:
    """ป้ายชื่อเขต — เฉพาะตอนแผนที่ขยาย (ฟอนต์จอ ไม่โดนสเกลโลก)"""
    var font := get_theme_default_font()
    var marks := [
        [Vector2(560, 260), "DOWNTOWN"],
        [Vector2(1780, 260), "SLUM"],
        [Vector2(360, 1160), "PARK"],
        [Vector2(-420, 1180), "YARD"],
    ]
    for m in marks:
        var p: Vector2 = _m(m[0])
        draw_string(font, p + Vector2(1, 1), m[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 15, Color(0, 0, 0, 0.8))
        draw_string(font, p, m[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 15, Color(1, 1, 1, 0.95))
