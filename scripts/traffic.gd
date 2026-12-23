class_name TrafficCar
extends Node2D
## system3: รถวิ่งบนถนนหลัก (เลนบน=ไปซ้าย, เลนล่าง=ไปขวา) + แยกรถ (carjack)
## ศิลปะรถเดิมจาก gen/parts/car_*.png (v1.0.2: path เดิมชี้ gen/ ที่ไม่มีไฟล์ → รถหายเงียบๆ) — ผู้เล่นกด SPACE ในเขต Jack → คนขับหนี (panic)
## + wanted+1 → ผู้เล่นขับเองได้ด้วยลูกศร (ซ้าย/ขวาเร่ง, บน/ล่างเปลี่ยนเลน, SPACE ลงรถ)

const MAX_SPEED := 150.0
const ACCEL := 230.0
const FRICTION := 170.0
const CRUISE := 92.0
const LANES: Array = [540.0, 700.0]    # [0]=เลนบน (วิ่งไปซ้าย), [1]=เลนล่าง (วิ่งไปขวา)
const ROAD_X0 := -560.0
const ROAD_X1 := 3760.0

var tex_path := "res://gen/parts/car_sedan.png"
var lane := 0
var dir := -1.0            # ทิศวิ่งอัตโนมัติ (ตรงกับเลน)
var driving := false       # ผู้เล่นนั่งอยู่

var _speed := CRUISE
var _sprite: Sprite2D = null
var _prop: UsableProp = null
var _cool := 0.0
var _player: Node2D = null


func _ready() -> void:
    add_to_group("car")             # มินิแมพแสดงตำแหน่งรถ
    add_to_group("traffic_car")
    position.y = float(LANES[lane])
    if not ResourceLoader.exists(tex_path):
        push_warning("missing traffic car: " + tex_path)
        return
    var t := load(tex_path) as Texture2D
    # เงานุ่มใต้รถ
    var sh := Sprite2D.new()
    sh.texture = load("res://gen/parts/shadow.png")
    sh.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    sh.position = Vector2(0, -44)
    sh.scale = Vector2(2.4, 0.62)
    sh.z_index = -1
    add_child(sh)
    # ตัวรถ (art มองด้านข้าง — หันตามทิศวิ่ง)
    _sprite = Sprite2D.new()
    _sprite.texture = t
    _sprite.centered = false
    _sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    var k := 104.0 / float(t.get_height())
    _sprite.scale = Vector2(k, k)
    _sprite.offset = Vector2(-float(t.get_width()) / 2.0, -float(t.get_height()))
    _sprite.flip_h = dir < 0.0
    add_child(_sprite)
    # เขตแยกรถ (วัตถุใช้ได้ของ player)
    _prop = UsableProp.new()
    _prop.prompt = "Jack"
    _prop.kind = "jack"
    _prop.traffic = self
    var cs := CollisionShape2D.new()
    var rs := RectangleShape2D.new()
    rs.size = Vector2(150, 90)
    cs.shape = rs
    cs.position = Vector2(0, -46)
    _prop.add_child(cs)
    add_child(_prop)


func _physics_process(delta: float) -> void:
    _cool -= delta
    if driving:
        _drive(delta)
        if _player != null:
            _player.global_position = global_position      # กล้อง (ลูกติด Player) ตามรถเอง
        return
    # วิ่งอัตโนมัติ + เลี้ยวกลับที่ปลายถนน
    position.x += dir * CRUISE * delta
    if position.x > ROAD_X1:
        position.x = ROAD_X1
        dir = -1.0
        _sprite.flip_h = true
    elif position.x < ROAD_X0:
        position.x = ROAD_X0
        dir = 1.0
        _sprite.flip_h = false


func _drive(delta: float) -> void:
    """ผู้เล่นขับ: ลูกศรซ้าย/ขวา = เร่ง/เบรก, บน/ล่าง = เปลี่ยนเลน, SPACE = ลงรถ"""
    var a := Input.get_axis("ui_left", "ui_right")
    if absf(a) > 0.01:
        _speed += a * ACCEL * delta
    else:
        _speed = move_toward(_speed, 0.0, FRICTION * delta)
    _speed = clampf(_speed, -MAX_SPEED, MAX_SPEED)
    position.x += _speed * delta
    position.x = clampf(position.x, ROAD_X0, ROAD_X1)
    if Input.is_action_just_pressed("ui_up"):
        lane = 0
    elif Input.is_action_just_pressed("ui_down"):
        lane = 1
    position.y = move_toward(position.y, float(LANES[lane]), 300.0 * delta)
    if absf(_speed) > 4.0:
        _sprite.flip_h = _speed < 0.0
        dir = 1.0 if _speed > 0.0 else -1.0
    if Input.is_action_just_pressed("ui_accept"):
        exit_car()


func jack(player: Node2D) -> bool:
    """แยกรถ: คนขับหนี (panic = พยานตกใจ) + wanted+1 + ผู้เล่นเข้าควบคุม"""
    if driving or _cool > 0.0 or player == null:
        return false
    driving = true
    _speed = 0.0
    _player = player
    # คนขับเดิมตกใจหนี (สร้าง NPC จริง — ใช้ชีตที่มีอยู่)
    var drv := Npc.new()
    drv.sheet = ["npc_city", "npc_shop", "npc_slum_m"][randi() % 3]
    drv.position = global_position + Vector2(0, 70)
    get_parent().add_child(drv)
    drv.on_attack(global_position)              # เห็นรถถูกแย่ง = ตื่นตระหนก
    # ระบบ wanted: มีพยาน = +1 ดาว
    player.call("add_wanted", 1)
    # เข้าโหมดขับ
    player.set_physics_process(false)
    player.visible = false
    player.set("active_usable", null)
    Vfx.spawn(get_tree().current_scene, global_position + Vector2(0, -90), "poof")
    return true


func exit_car() -> void:
    """ลงรถ: คืนสภาพผู้เล่นข้างรถ (นอกเขต Jack 58px กันกดซ้ำ) + เย็นชั่วคราว"""
    if not driving:
        return
    driving = false
    var p := _player
    _player = null
    _speed = 0.0
    _cool = 1.2
    if p != null:
        p.global_position = global_position + Vector2(0, 82)
        p.visible = true
        p.set_physics_process(true)
    Vfx.spawn(get_tree().current_scene, global_position + Vector2(0, -90), "poof")
