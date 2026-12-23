extends Node2D
## เมือง P2 — สร้างจากโค้ดทั้งหมด: พื้นถนน+ฟุตบาท+ทางม้าลาย, อาคาร cutaway, ต้นไม้, ของริมถนน
## สไตล์อ้างอิง: reference/style/* (ไม่ใช่แมพเหลี่ยมโล่ง — มี texture, ของตกแต่ง, เงา, หลายระดับ)

const Building := preload("res://scripts/building.gd")

func _ready() -> void:
    y_sort_enabled = true                  # ให้ตัวละคร/ของในเมือง sort กับ player ได้
    _ground()
    _buildings()
    _trees()
    _props()
    _npcs()
    _animals()
    _traffic()
    _ambience()
    _lighting()


## ---------- พื้น (TextureRect ซ้ำ texture = ไม่ต้องวาง tile เป็นแสน node) ----------
func _surface(path: String, rect: Rect2, z: int = -10) -> void:
    var t := TextureRect.new()
    t.texture = load(path)
    t.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
    t.stretch_mode = TextureRect.STRETCH_TILE
    t.position = rect.position
    t.size = rect.size
    t.mouse_filter = Control.MOUSE_FILTER_IGNORE
    t.z_index = z
    add_child(t)


func _ground() -> void:
    _surface("res://gen/tile_grass.png", Rect2(-600, -600, 4400, 3400))
    # ถนนสายหลัก (แนวนอน) + ถนนซอย (แนวตั้ง) = สี่แยก
    _surface("res://gen/tile_asphalt_h.png", Rect2(-600, 480, 4400, 280))  # v1.0.2: ไทล์หมุนตามแนวถนน
    _surface("res://gen/tile_asphalt.png", Rect2(1360, -600, 280, 3400))
    # ฟุตบาท (เว้นช่องตรงทางแยก)
    _surface("res://gen/tile_sidewalk.png", Rect2(-600, 416, 1900, 64))
    _surface("res://gen/tile_sidewalk.png", Rect2(1700, 416, 2100, 64))
    _surface("res://gen/tile_sidewalk.png", Rect2(-600, 760, 1900, 64))
    _surface("res://gen/tile_sidewalk.png", Rect2(1700, 760, 2100, 64))
    _surface("res://gen/tile_sidewalk.png", Rect2(1296, -600, 64, 1080))
    _surface("res://gen/tile_sidewalk.png", Rect2(1296, 760, 64, 2040))
    _surface("res://gen/tile_sidewalk.png", Rect2(1640, -600, 64, 1080))
    _surface("res://gen/tile_sidewalk.png", Rect2(1640, 760, 64, 2040))
    # ทางม้าลาย 4 ปากทาง (สีจางตามสไตล์อ้างอิง)
    _surface("res://gen/tile_crosswalk.png", Rect2(1248, 480, 96, 280), -9)
    _surface("res://gen/tile_crosswalk.png", Rect2(1656, 480, 96, 280), -9)
    _surface("res://gen/tile_crosswalk.png", Rect2(1360, 404, 280, 96), -9)
    _surface("res://gen/tile_crosswalk.png", Rect2(1360, 740, 280, 96), -9)
    # ลานดิน (เพิ่มลายพื้น ไม่ให้เป็นสีเดียวทั้งแผนที่)
    _surface("res://gen/tile_dirt.png", Rect2(-600, 950, 760, 520))


## ---------- อาคาร (cutaway: เดินเข้าประตู → หลังคาจาง เห็นห้องข้างใน) ----------
func _buildings() -> void:
    var specs := [
        ["house_r0c0", "int_living", Vector2(300, 416), false],
        ["house_r0c1", "int_shop", Vector2(820, 416), false],
        ["house_r0c2", "int_storage", Vector2(1880, 416), false],
        ["house_r0c0", "int_bedroom", Vector2(2420, 416), true],
    ]
    for s in specs:
        var b := Building.new()
        b.house = s[0]
        b.interior = s[1]
        b.position = s[2]
        b.flip = s[3]
        add_child(b)


## ---------- ต้นไม้ (สวนสาธารณะใต้ถนน + ประดับรอบเมือง) ----------
func _trees() -> void:
    _dec("res://gen/parts/tree_oak_l.png", 980, 1180, 270)
    _dec("res://gen/parts/tree_oak_m.png", 1240, 1270, 210)
    _dec("res://gen/parts/tree_palm.png", 2060, 1250, 250)
    _dec("res://gen/parts/tree_pine.png", 430, 1310, 240)
    _dec("res://gen/parts/tree_bush.png", 1110, 1340, 90)
    _dec("res://gen/parts/tree_flower.png", 850, 1310, 90)
    _dec("res://gen/parts/tree_dead.png", 3040, 1210, 180)
    _dec("res://gen/parts/tree_grass.png", 1520, 1160, 46)
    _dec("res://gen/parts/tree_grass.png", 1930, 1360, 46)
    _dec("res://gen/parts/tree_grass.png", 640, 1160, 46)
    _dec("res://gen/parts/tree_oak_m.png", 2760, 640, 190)
    _dec("res://gen/parts/tree_bush.png", 2620, 660, 80)


## ---------- ของริมถนน (ระบุเซลล์จาก docs/_check_props → gen/props_map_check) ----------
func _props() -> void:
    var P := "res://gen/base/"
    # ไฟถนน + ไฟจราจรที่สี่แยก
    _dec(P + "prop_r0c4.png", 600, 474, 150)
    _dec(P + "prop_r0c4.png", 1120, 474, 150)
    _dec(P + "prop_r0c4.png", 2140, 474, 150)
    _dec(P + "prop_r0c1.png", 1330, 476, 120)
    _dec(P + "prop_r0c1.png", 1668, 818, 120)
    # ฟุตบาทสายหลัก
    _dec(P + "prop_r0c6.png", 900, 474, 54)       # hydrant
    _dec(P + "prop_r1c4.png", 760, 472, 56)       # ตู้ไปรษณีย์
    _dec(P + "prop_r1c11.png", 950, 478, 92)      # ตู้กด (ใช้ได้ภายหลัง)
    _dec(P + "prop_r1c1.png", 1950, 478, 70)      # ม้านั่ง
    _dec(P + "prop_r1c9.png", 2440, 476, 60)      # ถังขยะ
    _dec(P + "prop_r2c1.png", 1760, 474, 64)      # กระถาง
    _dec(P + "prop_r2c13.png", 2300, 478, 110)   # ตู้โทรศัพท์
    _dec(P + "prop_r0c9.png", 2080, 404, 84)      # ถังขยะใหญ่ (dumpster) หลังบ้าน slum
    # ปากทางแยกใต้
    _dec(P + "prop_r1c6.png", 1440, 744, 36)      # กรวย
    _dec(P + "prop_r1c6.png", 1500, 744, 36)
    _dec(P + "prop_r2c11.png", 1344, 818, 46)     # เสาเขตกัน
    _dec(P + "prop_r2c11.png", 1656, 818, 46)
    # ลานตะวันออก (ลังไม้ กองกล่อง pallet — กอง clutter ไม่ซ้ำ pattern)
    _dec(P + "prop_r0c11.png", 2760, 980, 74)
    _dec(P + "prop_r2c9.png", 2850, 1040, 62)
    _dec(P + "prop_r2c6.png", 2680, 1050, 52)
    _dec(P + "prop_r1c13.png", 2960, 900, 96)     # รั้วตาข่าย
    # ม้านั่งสวน
    _dec(P + "prop_r1c1.png", 1060, 1230, 70)

    # ---- ของเขตสลัมเฉพาะ (ไม่ก๊อปของเขตอื่น — ตามกฎผู้ใช้) ----
    _dec("res://gen/parts/slum_tarp.png", 1620, 472, 96)
    _dec("res://gen/parts/slum_tires.png", 2105, 468, 64)
    _dec("res://gen/parts/slum_drum.png", 2188, 472, 74)
    _dec("res://gen/parts/slum_mattress.png", 1694, 474, 66)
    _dec("res://gen/parts/slum_bike.png", 2392, 474, 70)
    _dec("res://gen/parts/slum_laundry.png", 2560, 1052, 110)
    _dec("res://gen/parts/slum_barricade.png", 1300, 832, 74)

    # ---- รถจอดริมถนน (ท่า top-down จากเขต — ระบบวิ่งจริงตามมาในระบบ3) ----
    _car("res://gen/parts/car_sedan.png", 520, 750, 104, false)
    _car("res://gen/parts/car_taxi.png", 2210, 750, 104, false)
    _car("res://gen/parts/car_van.png", 1130, 524, 110, true)

    # ---- วัตถุใช้ได้ริมถนน (คิว1: ทุกของที่ควรใช้ได้ = ใช้ได้จริง) ----
    _usable(950, 438, 84, 84, "Shop", "shop")        # ตู้กด
    _usable(1950, 448, 116, 56, "Rest", "rest")      # ม้านั่ง
    _usable(2080, 366, 128, 84, "Search", "loot")    # dumpster
    _usable(2850, 1004, 116, 84, "Search", "loot")   # กองกล่อง
    _usable(2760, 948, 104, 80, "Search", "loot")    # ลังไม้


## ---------- แสง/เงา/บรรยากาศ (shader ตามเขต + วัน-คืน) ----------
var _mod: CanvasModulate = null
var _glows: Array = []
var _motes: Array = []
var _cycle := 0.18        # เริ่มช่วงเช้า

func _lighting() -> void:
    _mod = CanvasModulate.new()
    add_child(_mod)
    # แสงไฟถนน3 ดวง (สั่นเบาๆ ตอนกลางคืนด้วย flicker shader)
    for x in [600.0, 1120.0, 2140.0]:
        var g := Sprite2D.new()
        g.texture = load("res://gen/parts/glow.png")
        g.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
        g.position = Vector2(x, 332)
        g.scale = Vector2(1.7, 1.7)
        g.z_index = -6
        var mat := ShaderMaterial.new()
        mat.shader = load("res://shaders/flicker.gdshader")
        g.material = mat
        g.visible = false
        add_child(g)
        _glows.append(g)
    # Shader ตามเขต: downtown อุ่น / สลัม อมเทาสกปรก / สวน เขียวสด
    _zone(Rect2(180, 60, 1240, 460), Vector3(1.0, 0.96, 0.90), 0.18, 0.12)
    _zone(Rect2(1460, 60, 980, 460), Vector3(0.97, 0.93, 0.86), 0.30, 0.55)
    _zone(Rect2(-200, 930, 1700, 620), Vector3(0.94, 1.0, 0.94), 0.20, 0.05)
    # ฝุ่น/หิ่งห้อยลอยเบาๆ ในสวน
    for i in range(8):
        var m := Sprite2D.new()
        m.texture = load("res://gen/parts/shadow.png")
        m.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
        m.modulate = Color(1, 1, 0.9, 0.13)
        m.scale = Vector2(0.3, 0.3)
        var base := Vector2(randf_range(500, 1900), randf_range(1020, 1440))
        m.position = base
        m.z_index = -5
        m.set_meta("base", base)
        m.set_meta("phase", randf() * TAU)
        add_child(m)
        _motes.append(m)

func _zone(rect: Rect2, tint: Vector3, strength: float, grime: float) -> void:
    var r := ColorRect.new()
    r.color = Color(1, 1, 1, 1)
    r.position = rect.position
    r.size = rect.size
    r.mouse_filter = Control.MOUSE_FILTER_IGNORE
    r.z_index = -8
    var mat := ShaderMaterial.new()
    mat.shader = load("res://shaders/zone_grade.gdshader")
    mat.set_shader_parameter("tint", Color(tint.x, tint.y, tint.z))
    mat.set_shader_parameter("strength", strength)
    mat.set_shader_parameter("grime", grime)
    r.material = mat
    add_child(r)

func _process(delta: float) -> void:
    # วัน-คืน 4 นาที/รอบ — CanvasModulate ไล่โทน + เปิด glow ตอนกลางคืน
    _cycle = fmod(_cycle + delta / 240.0, 1.0)
    if _mod != null:
        var col := _sky_color(_cycle)
        _mod.color = col
        var night := (col.r + col.g + col.b) < 2.2
        for g in _glows:
            (g as Node).visible = night
    var t := Time.get_ticks_msec() / 1000.0
    for i in range(_motes.size()):
        var m := _motes[i] as Sprite2D
        var base: Vector2 = m.get_meta("base")
        var ph: float = m.get_meta("phase")
        m.position = base + Vector2(sin(t * 0.3 + ph) * 22.0, cos(t * 0.23 + ph) * 15.0)

func _sky_color(t: float) -> Color:
    var keys := [Color(1, 0.93, 0.85), Color(1, 1, 1), Color(1, 0.90, 0.78), Color(0.50, 0.55, 0.78), Color(1, 0.93, 0.85)]
    var f := t * 4.0
    var i := int(f) % 4
    return keys[i].lerp(keys[i + 1], f - floor(f))


## ---------- NPC ตามเขต (มือเปล่าเสมอ — ตำรวจมีอาวุธเฉพาะตอนระบบ wanted) ----------
func _npcs() -> void:
    _npc("npc_slum_m", Vector2(1704, 458))    # หน้าบ้านสลัม
    _npc("npc_slum_f", Vector2(1988, 452))
    _npc("npc_shop", Vector2(878, 458))       # หน้าร้าน
    _npc("npc_cop", Vector2(1352, 470))       # ตู้สี่แยก (มือเปล่า)
    _npc("npc_cop", Vector2(1652, 812))
    _npc("npc_city", Vector2(620, 456))       # คนเมืองปกติ (ไม่ถืออาวุธ)

    # ---- เดิน: เด็กชายสลัม (v0.8.7 — ชีตผ่านเกณฑ์ IoU 32%) ----
    _npc("npc_kid_m", Vector2(1790, 468), {"scale_k": 0.68})

    # ---- ท่านั่ง/นอน (v0.8.6): ม้านั่งริมถนน, พื้นริมถนนสลัม, เตียงในบ้าน ----
    _npc("npc_old_f", Vector2(1950, 474), {"pose": "sit_bench", "scale_k": 0.95})
    _npc("npc_punk", Vector2(1746, 474), {"pose": "sit_floor"})
    _npc("npc_city", Vector2(2401, 355), {"pose": "sleep", "z": -4})   # บนเตียง int_bedroom

    # ---- ท่าเพิ่ม (v0.8.7): ย่อ/ยืนพิง/นอนเล่น/คุกเข่า/กอดเข่า/ยืนดูนาฬิกา ----
    _npc("npc_slum_f", Vector2(2330, 476), {"pose": "sit_step"})       # ย่อตัวริมถนนสลัม
    _npc("npc_tall", Vector2(450, 442), {"pose": "lean"})              # ยืนกอดอกพิงผนังบ้าน downtown
    _npc("npc_city", Vector2(1000, 1300), {"pose": "lie_back"})        # นอนเล่นในสวน
    _npc("npc_old_m", Vector2(1370, 1256), {"pose": "kneel"})          # คุกเข่าทำสวน
    _npc("npc_shop", Vector2(700, 796), {"pose": "sit_hug"})           # กอดเข่านั่งฟุตบาทใต้
    _npc("npc_cop", Vector2(1250, 456), {"pose": "stand_wait"})        # ยืนดูนาฬิการอสัญญาณไฟ
    # คนเดินเพิ่ม (v1.0): เด็กหญิง/แก่/หนุ่มสูง — ชีตผ่าน stride gate ทั้งคู่
    _npc("npc_kid_f", Vector2(1856, 470), {"scale_k": 0.68})
    _npc("npc_old_m", Vector2(1050, 474))
    _npc("npc_tall", Vector2(760, 474))


## ---------- system3: การจราจร — รถวิ่งบนถนนหลัก (ชนิดรถตามเขต) ----------
func _traffic() -> void:
    # ครึ่งตะวันตก ( downtown/ร้าน ) = รถทันสมัย, ครึ่งตะวันออก (สลัม/ชานเมือง ) = เก่า/บรรทุก
    _mk_traffic("res://gen/parts/car_sedan.png", 400.0, 1)       # เลนล่าง → ไปขวา
    _mk_traffic("res://gen/parts/car_taxi.png", 1500.0, 1)
    _mk_traffic("res://gen/parts/car_jalopy.png", 2600.0, 1)
    _mk_traffic("res://gen/parts/car_sport.png", 900.0, 0)       # เลนบน → ไปซ้าย
    _mk_traffic("res://gen/parts/car_van.png", 3300.0, 0)


func _mk_traffic(path: String, x: float, lane_i: int) -> void:
    var c := TrafficCar.new()
    c.tex_path = path
    c.lane = lane_i
    c.dir = -1.0 if lane_i == 0 else 1.0
    c.position = Vector2(x, float(TrafficCar.LANES[lane_i]))
    add_child(c)


## ---------- system5: บรรยากาศ (ใบไม้/ฝุ่น + ฝูงนก) ----------
func _ambience() -> void:
    add_child(Ambience.new())

func _npc(sheet_name: String, pos: Vector2, opts: Dictionary = {}) -> void:
    var n := Npc.new()
    n.sheet = sheet_name
    n.position = pos
    n.pose = str(opts.get("pose", ""))          # sit_bench | sit_floor | sleep
    n.scale_k = float(opts.get("scale_k", 1.0)) # ส่วนสูงต่างกัน = ตัวไม่ซ้ำกัน
    if opts.has("z"):
        n.z_index = int(opts["z"])              # เช่น คนนอนบนเตียง = ใต้หลังคา แต่บนพื้นห้อง
    add_child(n)


## ---------- สัตว์ตามเขต + ลูกเล่นเฉพาะสายพันธุ์ ----------
func _animals() -> void:
    # เขตสลัม/ริมถังขยะ: หนู×2, แมว, ไก่
    _animal("rat", Vector2(2130, 434))
    _animal("rat", Vector2(2044, 448))
    _animal("cat", Vector2(1644, 442))
    _animal("chicken", Vector2(2545, 1012))
    # ทั่วไป: นกพิราบฟุตบาท+สวน, นกกระจอกสวน, สุนัขหน้าร้าน, อีกาบนไฟถนน, ผีเสื้อสวน
    _animal("pigeon", Vector2(762, 470))
    _animal("pigeon", Vector2(1188, 466))
    _animal("pigeon", Vector2(1054, 1142))
    _animal("sparrow", Vector2(1306, 1214))
    _animal("sparrow", Vector2(884, 1252))
    _animal("dog", Vector2(1014, 466))
    _animal("crow", Vector2(604, 322))        # ยืนบนหัวไฟถนน
    _animal("butterfly", Vector2(1152, 1184))

func _animal(species: String, pos: Vector2) -> void:
    var a := Animal.new()
    a.species = species
    a.position = pos
    add_child(a)


## รถจอด: sprite วางกึ่งกลางล่าง + StaticBody กันเดินชน
func _car(path: String, x: float, y: float, target_h: float, flip: bool) -> void:
    if not ResourceLoader.exists(path):
        push_warning("missing car: " + path)
        return
    var t := load(path) as Texture2D
    var body := StaticBody2D.new()
    body.position = Vector2(x, y)
    body.add_to_group("car")               # มินิแมพแสดงตำแหน่งรถ
    # เงารถ
    var sh := Sprite2D.new()
    sh.texture = load("res://gen/parts/shadow.png")
    sh.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    sh.position = Vector2(0, -target_h * 0.42)
    sh.scale = Vector2(target_h / 120.0, target_h / 260.0)
    body.add_child(sh)
    var sp := Sprite2D.new()
    sp.texture = t
    sp.centered = false
    sp.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    sp.flip_h = flip
    var k := target_h / maxf(t.get_height(), 1.0)
    sp.scale = Vector2(k, k)
    sp.offset = Vector2(-t.get_width() / 2.0, -t.get_height())
    body.add_child(sp)
    var cs := CollisionShape2D.new()
    var rs := RectangleShape2D.new()
    rs.size = Vector2(t.get_width() * k * 0.86, t.get_height() * k * 0.6)
    cs.shape = rs
    cs.position = Vector2(0, -t.get_height() * k * 0.5)
    body.add_child(cs)
    add_child(body)


## วัตถุใช้ได้ (Area2D สำหรับเขตตรวจของ player)
func _usable(x: float, y: float, w: float, h: float, prompt: String, kind: String) -> void:
    var p := UsableProp.new()
    p.prompt = prompt
    p.kind = kind
    p.position = Vector2(x, y)
    var cs := CollisionShape2D.new()
    var rs := RectangleShape2D.new()
    rs.size = Vector2(w, h)
    cs.shape = rs
    p.add_child(cs)
    add_child(p)


## วางของตกแต่ง: ย่อสูง target_h, วางกึ่งกลางล่างที่ (x,y)
func _dec(path: String, x: float, y: float, target_h: float, flip := false) -> void:
    if not ResourceLoader.exists(path):
        push_warning("missing dec: " + path)
        return
    var t := load(path) as Texture2D
    # เงานุ่มใต้ของ (ก่อน sprite = วาดก่อน = อยู่ใต้)
    var sh := Sprite2D.new()
    sh.texture = load("res://gen/parts/shadow.png")
    sh.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    sh.position = Vector2(x, y - 2)
    sh.scale = Vector2(maxf(t.get_width() * (target_h / maxf(t.get_height(), 1.0)) / 160.0, 0.5), 0.34)
    sh.z_index = -1
    add_child(sh)
    var sp := Sprite2D.new()
    sp.texture = t
    sp.centered = false
    sp.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    sp.flip_h = flip
    var k := target_h / maxf(t.get_height(), 1.0)
    sp.scale = Vector2(k, k)
    sp.offset = Vector2(-t.get_width() / 2.0, -t.get_height())
    sp.position = Vector2(x, y)
    add_child(sp)
