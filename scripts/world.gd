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
    _surface("res://gen/tile_asphalt.png", Rect2(-600, 480, 4400, 280))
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
    _car("car_sedan", 520, 750, 104, false)
    _car("car_taxi", 2210, 750, 104, false)
    _car("car_van", 1130, 524, 110, true)

    # ---- วัตถุใช้ได้ริมถนน (คิว1: ทุกของที่ควรใช้ได้ = ใช้ได้จริง) ----
    _usable(950, 438, 84, 84, "Shop", "shop")        # ตู้กด
    _usable(1950, 448, 116, 56, "Rest", "rest")      # ม้านั่ง
    _usable(2080, 366, 128, 84, "Search", "loot")    # dumpster
    _usable(2850, 1004, 116, 84, "Search", "loot")   # กองกล่อง
    _usable(2760, 948, 104, 80, "Search", "loot")    # ลังไม้


## ---------- NPC ตามเขต (มือเปล่าเสมอ — ตำรวจมีอาวุธเฉพาะตอนระบบ wanted) ----------
func _npcs() -> void:
    _npc("npc_slum_m", Vector2(1704, 458))    # หน้าบ้านสลัม
    _npc("npc_slum_f", Vector2(1988, 452))
    _npc("npc_shop", Vector2(878, 458))       # หน้าร้าน
    _npc("npc_cop", Vector2(1352, 470))       # ตู้สี่แยก (มือเปล่า)
    _npc("npc_cop", Vector2(1652, 812))
    _npc("npc_city", Vector2(620, 456))       # คนเมืองปกติ (ไม่ถืออาวุธ)

func _npc(sheet_name: String, pos: Vector2) -> void:
    var n := Npc.new()
    n.sheet = sheet_name
    n.position = pos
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
