extends Node2D
## อาคาร Cutaway — ตาม reference/style/cutaway_ref.jpg
## อยู่ข้างนอก: เห็น exterior (หลังคา+ผนัง) ทึบ / เดินเข้าประตู: exterior จางหาย เห็นห้องข้างใน
## ออกประตู: กลับมาทึบเหมือนเดิม — ผนังรอบมีกำแพงกันเดินทะลุ (เว้นช่องประตู)

var house := "house_r0c0"
var interior := "int_living"
var flip := false

var _ext: Sprite2D = null
var _inside := false
var _tw: Tween = null

func _ready() -> void:
    var ext_tex := load("res://gen/base/%s.png" % house) as Texture2D
    var int_tex := load("res://gen/parts/%s.png" % interior) as Texture2D
    if ext_tex == null:
        push_error("building missing exterior: " + house)
        return
    var w := ext_tex.get_width()
    var h := ext_tex.get_height()
    var k := 340.0 / maxf(h, 1.0)              # สูง ~340px ตอนย่อ
    var kw := w * k
    var kh := h * k

    # เงายาวอาคารทอดลงพื้น (ทิศตะวันตกเฉียงใต้ — ให้มีมิติ)
    var shadow := Polygon2D.new()
    shadow.polygon = PackedVector2Array([
        Vector2(-kw / 2.0, 0), Vector2(kw / 2.0, 0),
        Vector2(kw / 2.0 + 64.0, 56.0), Vector2(-kw / 2.0 + 64.0, 56.0),
    ])
    shadow.color = Color(0, 0, 0, 0.15)
    shadow.z_index = -9
    add_child(shadow)

    # ห้องข้างใน (ใต้ exterior, z ต่ำกว่า — มองเห็นเมื่อ exterior จาง)
    if int_tex != null:
        var iv := Sprite2D.new()
        iv.texture = int_tex
        iv.centered = false
        iv.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
        var k2 := minf(kw * 0.94 / maxf(int_tex.get_width(), 1.0), kh * 0.82 / maxf(int_tex.get_height(), 1.0))
        iv.scale = Vector2(k2, k2)
        iv.offset = Vector2(-int_tex.get_width() / 2.0, -int_tex.get_height())
        iv.position = Vector2(0, -4)
        iv.z_index = -5
        add_child(iv)

    # exterior: กึ่งกลางแนวนอน, ฐานล่างตรงจุดอ้างอิง (y=0 = หน้าอาคาร)
    _ext = Sprite2D.new()
    _ext.texture = ext_tex
    _ext.centered = false
    _ext.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    _ext.flip_h = flip
    _ext.scale = Vector2(k, k)
    _ext.offset = Vector2(-w / 2.0, -h)
    add_child(_ext)

    # ผนังกันทะลุ 4 ด้าน + หน้า 2 ชิ้น (เว้นประตูตรงกลาง ~26% ความกว้าง)
    var body := StaticBody2D.new()
    _wall(body, Vector2(0, -kh + 8), Vector2(kw, 16))                 # หลัง
    _wall(body, Vector2(-kw / 2 + 8, -kh / 2), Vector2(16, kh))       # ซ้าย
    _wall(body, Vector2(kw / 2 - 8, -kh / 2), Vector2(16, kh))        # ขวา
    var fw := kw * 0.5 - kw * 0.13
    _wall(body, Vector2(-(kw * 0.13 + fw / 2), -8), Vector2(fw, 16))  # หน้าซ้าย
    _wall(body, Vector2(kw * 0.13 + fw / 2, -8), Vector2(fw, 16))     # หน้าขวา
    add_child(body)

    # ทริกเกอร์ประตู (เฉพาะตอนเดินเข้าช่องประตูจริงๆ)
    var area := Area2D.new()
    var cs := CollisionShape2D.new()
    var rs := RectangleShape2D.new()
    rs.size = Vector2(kw * 0.24, 90)
    cs.shape = rs
    cs.position = Vector2(0, -20)
    area.add_child(cs)
    add_child(area)
    area.body_entered.connect(_on_enter)
    area.body_exited.connect(_on_exit)

    # จุดใช้ได้ในห้อง (คิว1: เตียงพัก / เคาน์เตอร์ร้าน / กล่องรื้อ)
    var z := UsableProp.new()
    match interior:
        "int_shop":
            z.prompt = "Shop"
            z.kind = "shop"
        "int_storage":
            z.prompt = "Loot"
            z.kind = "loot"
        _:
            z.prompt = "Rest"
            z.kind = "rest"
    var zcs := CollisionShape2D.new()
    var zrs := RectangleShape2D.new()
    zrs.size = Vector2(kw * 0.5, kh * 0.3)
    zcs.shape = zrs
    z.add_child(zcs)
    z.position = Vector2(0, -kh * 0.55)
    add_child(z)


func _wall(body: StaticBody2D, pos: Vector2, size: Vector2) -> void:
    var cs := CollisionShape2D.new()
    var rs := RectangleShape2D.new()
    rs.size = size
    cs.shape = rs
    cs.position = pos
    body.add_child(cs)


func _on_enter(_b: Node) -> void:
    _set_inside(true)


func _on_exit(_b: Node) -> void:
    _set_inside(false)


func _set_inside(v: bool) -> void:
    if _inside == v or _ext == null:
        return
    _inside = v
    if _tw != null and _tw.is_valid():
        _tw.kill()
    _tw = create_tween()
    _tw.tween_property(_ext, "modulate:a", 0.0 if v else 1.0, 0.35) \
        .set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
