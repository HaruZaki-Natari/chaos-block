class_name CharacterRig
extends Node2D
## ตัวละครแบบ "แยกร่าง" — ชิ้นส่วน AI (gen/parts/) + ท่าขยับคำนวณจากโค้ด
## ไม่มีเฟรมซ้ำ: เดิน/หยุด/โจมตี = หมุนแขน-ขาด้วย sin ทุกเฟรม, สลับขากันจริง
## ใช้: rig = CharacterRig.new(); rig.female = false; rig.set_view(true); add_child(rig)

const PART_NAMES := ["head", "torso", "arm_a", "arm_b", "leg_a", "leg_b"]
const TARGET_H := 62.0          # ส่วนสูงที่ย่อให้เท่าตัวละคร atlas (~62px)

var female := false
var facing := 1                 # 1=ขวา, -1=ซ้าย
var state := "idle"             # idle | walk | attack
var phase := 0.0
var attack_t := -1.0            # >=0 = กำลังโจมตี (วินาทีที่เริ่ม)
var weapon_name := ""           # "" = มือเปล่า

var _sprites := {}              # name -> Sprite2D (มุมมองปัจจุบัน)
var _weapon: Sprite2D = null
var _base_scale := 1.0
var _view_side := true
var _built_side := {}
var _built_front := {}
var _bob := 0.0


func _ready() -> void:
    set_view(true)
    set_facing(1)


func set_facing(f: int) -> void:
    facing = 1 if f >= 0 else -1
    scale = Vector2(_base_scale * facing, _base_scale)


func set_view(side: bool) -> void:
    """true = ด้านข้าง (เดิน E/SE), false = ด้านหน้า (หยุด/เดิน N/S)"""
    _view_side = side
    var built = _built_side if side else _built_front
    if built.is_empty():
        built = _build_parts(side)
        if side:
            _built_side = built
        else:
            _built_front = built
    for k in _sprites.values():
        (k as Node).visible = false
    _sprites = built
    for k in _sprites.values():
        (k as Node).visible = true
    _refresh_weapon()


func set_weapon(w: String) -> void:
    weapon_name = w
    _refresh_weapon()


func start_attack() -> void:
    attack_t = phase


func _build_parts(side: bool) -> Dictionary:
    var prefix := ("m_" if not female else "f_") + ("side" if side else "front")
    var out := {}
    # หาสเกล: รวมสูง head+torso+leg จาก tex จริง
    var leg_h := 300.0
    var lp := _tex_path(prefix, "leg_a")
    if ResourceLoader.exists(lp):
        leg_h = (load(lp) as Texture2D).get_height()
    _base_scale = TARGET_H / maxf(leg_h * 2.0, 1.0)   # ขากับตัว ≈ ครึ่งๆ

    for n in PART_NAMES:
        var path := _tex_path(prefix, n)
        var tex: Texture2D = null
        if ResourceLoader.exists(path):
            tex = load(path)
        elif n == "leg_b" and ResourceLoader.exists(_tex_path(prefix, "leg_a")):
            tex = load(_tex_path(prefix, "leg_a"))     # ขาด leg_b = ใช้ leg_a (หน้าสมมาตร)
        if tex == null:
            continue
        var sp := Sprite2D.new()
        sp.texture = tex
        sp.centered = false
        sp.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
        add_child(sp)
        out[n] = sp

    _layout(out, side)
    # z-order: แขน/ขาหลังอยู่ใต้ตัว, แขนหน้าอยู่บน
    if out.has("leg_b"):
        (out["leg_b"] as Sprite2D).z_index = -3
    if out.has("arm_b"):
        (out["arm_b"] as Sprite2D).z_index = -2
    if out.has("leg_a"):
        (out["leg_a"] as Sprite2D).z_index = -1
    if out.has("torso"):
        (out["torso"] as Sprite2D).z_index = 0
    if out.has("head"):
        (out["head"] as Sprite2D).z_index = 1
    if out.has("arm_a"):
        (out["arm_a"] as Sprite2D).z_index = 2
    return out


func _layout(out: Dictionary, side: bool) -> void:
    """วางจุดหมุน (ข้อ): แขนขาแขวนจากจุดข้อ, ตัว/หัววางทับ — y ติดลบทะลุขึ้นบน"""
    var leg_h := 300.0
    var torso_h := 300.0
    if out.has("leg_a"):
        leg_h = (out["leg_a"] as Sprite2D).texture.get_height()
    if out.has("torso"):
        torso_h = (out["torso"] as Sprite2D).texture.get_height()
    var hip_y := -leg_h                       # เท้าอยู่ y=0 → สะโพก = -leg_h
    var leg_spread := leg_h * (0.06 if side else 0.16)

    _place(out, "leg_a", Vector2(leg_spread, hip_y), Vector2(-0.5, 0.0))
    _place(out, "leg_b", Vector2(-leg_spread, hip_y), Vector2(-0.5, 0.0))
    if out.has("leg_b") and not ResourceLoader.exists(_tex_path(_prefix(side), "leg_b")):
        (out["leg_b"] as Sprite2D).flip_h = true   # mirror = ขาด้านขวา
    _place(out, "torso", Vector2(0, hip_y), Vector2(-0.5, -1.0))
    var neck_y := hip_y - torso_h
    _place(out, "head", Vector2(0, neck_y), Vector2(-0.5, -1.0))
    var shoulder_y := neck_y + torso_h * 0.10
    var arm_x := torso_h * (0.18 if side else 0.34)
    _place(out, "arm_a", Vector2(arm_x, shoulder_y), Vector2(-0.5, 0.0))
    _place(out, "arm_b", Vector2(-arm_x, shoulder_y), Vector2(-0.5, 0.0))


func _place(out: Dictionary, n: String, pos: Vector2, off_frac: Vector2) -> void:
    if not out.has(n):
        return
    var sp := out[n] as Sprite2D
    sp.position = pos
    var t := sp.texture
    sp.offset = Vector2(t.get_width() * off_frac.x, t.get_height() * off_frac.y)


func _prefix(side: bool) -> String:
    return ("m_" if not female else "f_") + ("side" if side else "front")


func _tex_path(prefix: String, n: String) -> String:
    return "res://gen/parts/%s_%s.png" % [prefix, n]


func _refresh_weapon() -> void:
    if _weapon != null:
        _weapon.queue_free()
        _weapon = null
    if weapon_name.is_empty() or not _sprites.has("arm_a"):
        return
    var path := "res://gen/parts/wep_%s.png" % weapon_name
    if not ResourceLoader.exists(path):
        return
    _weapon = Sprite2D.new()
    _weapon.texture = load(path)
    _weapon.centered = false
    _weapon.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    _weapon.z_index = 3
    var arm := _sprites["arm_a"] as Sprite2D
    _weapon.position = Vector2(-_weapon.texture.get_width() * 0.1, arm.texture.get_height() * 0.9)
    arm.add_child(_weapon)


func _process(delta: float) -> void:
    phase += delta
    if _sprites.is_empty():
        return
    var s := sin(phase * 9.0)                 # เดิน ~1.4 ก้าว/วินาที
    var target_bob := 0.0

    if attack_t >= 0.0:
        var t := (phase - attack_t) / 0.30
        if t >= 1.0:
            attack_t = -1.0
        else:
            # ฟัน: แขนขึ้นเหนือหัวแล้วฟาดลง (ease-out)
            var swing := -2.2 + 2.9 * (t * t) if t < 1.0 else 0.7
            _set_rot("arm_a", swing)
            _set_rot("arm_b", -0.2)
            _set_rot("leg_a", 0.0)
            _set_rot("leg_b", 0.0)
            return

    match state:
        "walk":
            _set_rot("leg_a", s * 0.65)       # ขาA ไปข้างหน้า...
            _set_rot("leg_b", -s * 0.65)      # ...ขาB สวนทาง = สลับขากันจริง
            _set_rot("arm_a", -s * 0.50)      # มือสลับคู่กับขา
            _set_rot("arm_b", s * 0.50)
            target_bob = absf(cos(phase * 9.0)) * 2.5
        "idle":
            var breathe := sin(phase * 2.2) * 0.03
            _set_rot("arm_a", 0.06 + breathe)
            _set_rot("arm_b", -0.06 - breathe)
            _set_rot("leg_a", 0.0)
            _set_rot("leg_b", 0.0)
            target_bob = breathe * 6.0
        _:
            pass
    _bob = lerpf(_bob, target_bob, minf(delta * 12.0, 1.0))
    if _sprites.has("torso"):
        var torso := _sprites["torso"] as Sprite2D
        torso.position.y = torso.position.y  # คงไว้ (layout กำหนด)
    # เด้งทั้งตัว: ขยับ root ภายใน (ไม่แตะ position จริงของ node นอก)
    position.y = position.y + 0.0            # กันเผลอ — bob ใช้ offset ของชิ้น
    _apply_bob()


func _apply_bob() -> void:
    # bob = ขยับหัว+ตัวเล็กน้อย (สะโพกนิ่ง = ขาดันตัว)
    for n in ["torso", "head", "arm_a", "arm_b"]:
        if _sprites.has(n):
            var sp := _sprites[n] as Sprite2D
            if not sp.has_meta("base_y"):
                sp.set_meta("base_y", sp.position.y)
            sp.position.y = sp.get_meta("base_y") + _bob


func _set_rot(n: String, r: float) -> void:
    if _sprites.has(n):
        (_sprites[n] as Sprite2D).rotation = r
