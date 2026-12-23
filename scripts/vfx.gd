class_name Vfx
extends Node2D
## เอฟเฟกต์สั้นสไตล์เกม: poof | sparkle | arc | text | step — สร้างเองแล้วหายเอง
## ใช้: Vfx.spawn(get_tree().current_scene, pos, "sparkle", {"text": "+$5"})

var kind := "poof"
var text := ""
var dir := 0.0

static func spawn(parent: Node, at: Vector2, vkind: String, opts: Dictionary = {}) -> void:
    if parent == null:
        return
    var v := Vfx.new()
    v.kind = vkind
    v.text = str(opts.get("text", ""))
    v.dir = float(opts.get("dir", 0.0))
    v.position = at
    parent.add_child(v)

func _ready() -> void:
    match kind:
        "text":
            _text()
            return
        "step":
            _step()
        "poof":
            _poof()
        "sparkle":
            _sparkle()
        "arc":
            _arc()
        _:
            _poof()
    _common()

func _common() -> void:
    var dur := 0.45
    match kind:
        "arc":
            dur = 0.16
        "step":
            dur = 0.32
        "sparkle":
            dur = 0.5
    scale = Vector2.ONE * 0.6
    var tw := create_tween()
    tw.tween_property(self, "scale", Vector2.ONE * 1.4, dur).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
    tw.parallel().tween_property(self, "modulate:a", 0.0, dur)
    tw.tween_callback(queue_free)

func _shadow_tex() -> Texture2D:
    return load("res://gen/parts/shadow.png") as Texture2D

func _step() -> void:
    var s := Sprite2D.new()
    s.texture = _shadow_tex()
    s.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    s.modulate = Color(1, 1, 1, 0.4)
    s.scale = Vector2(0.5, 0.26)
    add_child(s)
    z_index = -1

func _poof() -> void:
    for i in range(3):
        var s := Sprite2D.new()
        s.texture = _shadow_tex()
        s.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
        s.modulate = Color(0.9, 0.9, 0.88, 0.75)
        s.position = Vector2(randf_range(-14, 14), randf_range(-8, 4))
        s.scale = Vector2(0.55, 0.3)
        add_child(s)

func _sparkle() -> void:
    var s := Sprite2D.new()
    s.texture = load("res://gen/parts/spark.png") as Texture2D
    s.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    add_child(s)
    var tw := create_tween()
    tw.tween_property(self, "rotation", TAU * 1.5, 0.5)

func _arc() -> void:
    # รูปดาบ/หมัดกวาด (ส่วนวงกลม) ชี้ตาม dir
    var pts := PackedVector2Array()
    var r0 := 26.0
    var r1 := 46.0
    for i in range(9):
        var a := deg_to_rad(-55.0 + i * 110.0 / 8.0) + dir
        pts.append(Vector2(cos(a), sin(a)) * r1)
    for i in range(8, -1, -1):
        var a := deg_to_rad(-55.0 + i * 110.0 / 8.0) + dir
        pts.append(Vector2(cos(a), sin(a)) * r0)
    var poly := Polygon2D.new()
    poly.polygon = pts
    poly.color = Color(1, 1, 1, 0.7)
    add_child(poly)
    z_index = 1

func _text() -> void:
    var l := Label.new()
    l.text = text
    l.position = Vector2(-50, -40)
    l.custom_minimum_size = Vector2(100, 0)
    l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
    l.add_theme_font_size_override("font_size", 18)
    l.add_theme_color_override("font_color", Color(1, 0.95, 0.55))
    l.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.9))
    l.add_theme_constant_override("outline_size", 5)
    add_child(l)
    z_index = 5
    var tw := create_tween()
    tw.tween_property(l, "position:y", l.position.y - 36, 0.9).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
    tw.parallel().tween_property(self, "modulate:a", 0.0, 0.9).set_delay(0.25)
    tw.tween_callback(queue_free)
