class_name Ambience
extends Node2D
## system5: บรรยากาศมีชีวิต — ใบไม้/ฝุ่นลอยตามเขต + ฝูงนกบินผ่านฟ้า
## วาดสดทั้งหมด (_draw) = ไม่ต้องมี art, GL Compatibility ปลอดภัย (ไม่อ่าน texture จอ)

const LEAF_N := 44
const FIELD_X := 720.0
const FIELD_Y := 430.0

var _leaves: Array = []      # {x, y, vx, vy, rot, vr, s}
var _birds: Array = []       # {x, y, vx, ph}
var _bird_t := 5.0
var _player: Node2D = null


func _ready() -> void:
    add_to_group("ambience")
    z_index = 60                                # เหนืออาคาร (นก/ใบไม้ = ชั้นบนสุด)
    _player = get_tree().get_first_node_in_group("player")
    for i in LEAF_N:
        _leaves.append({
            "x": randf_range(-FIELD_X, FIELD_X),
            "y": randf_range(-FIELD_Y, FIELD_Y),
            "vx": randf_range(-16.0, -34.0),
            "vy": randf_range(6.0, 16.0),
            "rot": randf() * TAU,
            "vr": randf_range(-2.2, 2.2),
            "s": randf_range(5.0, 10.0),
        })


func _process(delta: float) -> void:
    if _player != null:
        global_position = _player.global_position      # สนาม particle ลอยตามผู้เล่น
    # ใบไม้/ฝุ่น: ปลิว + หมุน + wrap รอบตัวผู้เล่น
    for l in _leaves:
        l["x"] = float(l["x"]) + float(l["vx"]) * delta
        l["y"] = float(l["y"]) + float(l["vy"]) * delta
        l["rot"] = float(l["rot"]) + float(l["vr"]) * delta
        if float(l["x"]) < -FIELD_X:
            l["x"] = FIELD_X
            l["y"] = randf_range(-FIELD_Y, FIELD_Y)
        if float(l["y"]) > FIELD_Y:
            l["y"] = -FIELD_Y
            l["x"] = randf_range(-FIELD_X, FIELD_X)
    # ฝูงนก: โผล่เป็นระยะ บินผ่านฟ้าแล้วหายไป
    _bird_t -= delta
    if _bird_t <= 0.0:
        _bird_t = randf_range(7.0, 13.0)
        var n := 3 + randi() % 3
        var from_left := randi() % 2 == 0
        var vx := randf_range(120.0, 165.0) * (1.0 if from_left else -1.0)
        var x0 := -780.0 if from_left else 780.0
        var y0 := randf_range(-360.0, -170.0)
        for i in n:
            _birds.append({
                "x": x0 + randf_range(-46.0, 46.0) * float(i),
                "y": y0 + randf_range(-26.0, 26.0),
                "vx": vx + randf_range(-8.0, 8.0),
                "ph": randf() * TAU,
            })
    var alive: Array = []
    for b in _birds:
        b["x"] = float(b["x"]) + float(b["vx"]) * delta
        if absf(float(b["x"])) < 860.0:
            alive.append(b)
    _birds = alive
    queue_redraw()


func _draw() -> void:
    var park := _player != null and (_player as Node2D).global_position.y > 930.0
    var leaf_col := Color(0.55, 0.78, 0.32, 0.5) if park else Color(1.0, 0.93, 0.72, 0.3)
    var bird_col := Color(0.16, 0.17, 0.2, 0.45)
    for l in _leaves:
        var s := float(l["s"])
        draw_set_transform(Vector2(float(l["x"]), float(l["y"])), float(l["rot"]), Vector2.ONE)
        draw_rect(Rect2(-s * 0.5, -s * 0.28, s, s * 0.56), leaf_col)
    draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
    for b in _birds:
        var p := Vector2(float(b["x"]), float(b["y"]))
        var flap := sin(_bird_t * 3.0 + float(b["ph"]) + Time.get_ticks_msec() * 0.009)
        var wing := Vector2(9.0, -3.0 - 4.0 * flap)
        draw_line(p - wing, p, bird_col, 2.0, true)
        draw_line(p, p + wing, bird_col, 2.0, true)
