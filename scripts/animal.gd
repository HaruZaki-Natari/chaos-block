class_name Animal
extends UsableProp
## สัตว์เมือง — ลูกเล่นเฉพาะสายพันธุ์: กด SPACE คุยได้, หนี/โต้ตอบเมื่อเข้าใกล้, กลับมาใหม่ภายหลัง
## วางตามเขต (สลัม: หนู/แมว/ไก่ — ทั่วไป: นก/สุนัข/ผีเสื้อ)

enum Beh { FLY, RUN, DART, BARK, HOP, FLIT }

var species := "pigeon"
var behavior := Beh.FLY
var home := Vector2.ZERO
var flee_radius := 110.0
var lines := ["..."]
var flee_line := ""

var _sprite: Sprite2D = null
var _bubble: Label = null
var _state := "idle"        # idle | flee | gone | excited
var _t := 0.0
var _talk_cd := 0.0
var _vel := Vector2.ZERO
var _hidden_t := 0.0
var _base_y := 0.0

func _ready() -> void:
    prompt = "Talk"
    kind = "talk"
    super._ready()          # + group "usable"
    add_to_group("animal")  # system2: ตกใจเมื่อผู้เล่นโจมตีใกล้ๆ
    home = position
    _configure()
    # เงานุ่มใต้สัตว์
    var sh := Sprite2D.new()
    sh.texture = load("res://gen/parts/shadow.png")
    sh.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
    sh.position = Vector2(0, 14)
    sh.scale = Vector2(0.55, 0.26)
    sh.z_index = -1
    add_child(sh)
    # sprite (จุดกึ่งกลาง = ตำแหน่ง node)
    var path := "res://gen/parts/animal_%s.png" % species
    if ResourceLoader.exists(path):
        _sprite = Sprite2D.new()
        _sprite.texture = load(path)
        _sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
        var k := 40.0 / maxf(_sprite.texture.get_height(), 1.0)
        _sprite.scale = Vector2(k, k)
        add_child(_sprite)
    var cs := CollisionShape2D.new()
    var rs := CircleShape2D.new()
    rs.radius = 22.0
    cs.shape = rs
    add_child(cs)
    # ฟองสนทนา
    _bubble = Label.new()
    _bubble.position = Vector2(-70, -56)
    _bubble.custom_minimum_size = Vector2(140, 0)
    _bubble.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
    _bubble.add_theme_font_size_override("font_size", 14)
    _bubble.add_theme_color_override("font_color", Color(1, 1, 0.85))
    _bubble.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.9))
    _bubble.add_theme_constant_override("outline_size", 5)
    add_child(_bubble)
    _bubble.visible = false
    activated.connect(_on_talk)
    _base_y = position.y


func _configure() -> void:
    match species:
        "pigeon":
            behavior = Beh.FLY
            lines = ["COO! Got bread?", "*fluffles feathers*", "COO COO."]
            flee_line = "*flutters away*"
            flee_radius = 105.0
        "crow":
            behavior = Beh.FLY
            lines = ["CAW! Shiny?", "*eyes your pocket*", "CAW CAW!"]
            flee_line = "*takes off*"
            flee_radius = 115.0
        "sparrow":
            behavior = Beh.FLY
            lines = ["Chirp chirp!", "*hops twice*", "Cheep!"]
            flee_line = "*zip!*"
            flee_radius = 90.0
        "rat":
            behavior = Beh.DART
            lines = ["*squeak*", "The dumpster is MINE.", "*nervous sniffing*"]
            flee_line = "*scurries!*"
            flee_radius = 120.0
        "cat":
            behavior = Beh.RUN
            lines = ["Mrrp.", "*slow blink*", "Mrrp... purrr."]
            flee_line = "*dashes off*"
            flee_radius = 95.0
        "dog":
            behavior = Beh.BARK
            lines = ["WOOF! ...you're alright.", "*tail wag*", "Woof woof!"]
            flee_line = ""
            flee_radius = 75.0
        "chicken":
            behavior = Beh.HOP
            lines = ["Bawk?!", "*peck peck*", "BAWK!"]
            flee_line = "*flaps wildly*"
            flee_radius = 100.0
        "butterfly":
            behavior = Beh.FLIT
            lines = ["*dances in the wind*", "*silently drifts*", "..."]
            flee_line = "*drifts away*"
            flee_radius = 70.0
        _:
            behavior = Beh.RUN
            lines = ["..."]


func _physics_process(delta: float) -> void:
    if _sprite == null:
        return
    _t += delta
    if _talk_cd > 0.0:
        _talk_cd -= delta

    match _state:
        "gone":
            _hidden_t -= delta
            if _hidden_t <= 0.0:
                position = home
                modulate.a = 1.0
                visible = true
                _state = "idle"
            return
        "flee":
            _flee_step(delta)
            return
        "excited":
            # reaction สั้นๆ ตอนคุย (กระตุก/กระดิก)
            match behavior:
                Beh.BARK:
                    _sprite.position.y = -absf(sin(_t * 18.0)) * 6.0
                Beh.HOP:
                    _sprite.position.y = -absf(sin(_t * 14.0)) * 8.0
                    _sprite.position.x = sin(_t * 14.0) * 5.0
                Beh.FLY:
                    _sprite.position.y = -absf(sin(_t * 12.0)) * 5.0
                _:
                    _sprite.position.y = -absf(sin(_t * 10.0)) * 3.0
            if _t > 0.9:
                _state = "idle"
                _sprite.position = Vector2.ZERO
            return

    # idle + ตรวจผู้เล่นเข้าใกล้
    var player := get_tree().get_first_node_in_group("player")
    var dist := 99999.0
    if player != null:
        dist = global_position.distance_to((player as Node2D).global_position)

    match behavior:
        Beh.FLIT:
            # ผีเสื้อ: ลอยด้วย sin ตลอด + ถอยอ่อนโยนเมื่อเข้าใกล้
            var drift := Vector2(sin(_t * 1.3), cos(_t * 0.9)) * 14.0
            if dist < flee_radius and player != null:
                var away := (global_position - (player as Node2D).global_position).normalized()
                drift += away * 60.0
            position = home + drift + Vector2(0, sin(_t * 3.0) * 4.0)
        Beh.HOP:
            # ไก่: กระตุกสั้นๆ ตลอด, หนีแบบซิกแซกถ้าเข้าใกล้
            _sprite.position.y = -absf(sin(_t * 6.0)) * 3.0
            if dist < flee_radius and player != null:
                _start_flee()
        Beh.BARK:
            # สุนัข: ไม่หนี — เห่า+กระดิกเมื่อเข้าใกล้ (ลูกเล่น)
            if dist < flee_radius and player != null and _talk_cd <= 0.0:
                _talk_cd = 2.4
                _say(["WOOF!", "*bark bark*", "Grrr... woof!"][randi() % 3])
                _state = "excited"
                _t = 0.0
        _:
            if dist < flee_radius and player != null:
                _start_flee()
            elif behavior == Beh.DART or behavior == Beh.RUN:
                # เดินเล็กๆ รอบบ้านเป็นระยะ
                if int(_t * 0.4) % 7 == 0 and _vel == Vector2.ZERO:
                    _vel = Vector2(randf_range(-1, 1), randf_range(-1, 1)).normalized() * 18.0
                position += _vel * delta
                if position.distance_to(home) > 46.0:
                    _vel = -_vel
            elif behavior == Beh.FLY:
                _sprite.position.y = -absf(sin(_t * 7.0)) * 3.0   # กระพือเบาๆ


func startle(pos: Vector2) -> void:
    """system2: เสียงฟัน/ความวุ่นวายใกล้ๆ → สัตว์ตกใจ (สุนัขเห่าแทนหนี, ผีเสื้อไม่ตื่นตระหนก)"""
    if _state != "idle":
        return
    var d := global_position.distance_to(pos)
    match behavior:
        Beh.BARK:
            if d < 280.0 and _talk_cd <= 0.0:
                _talk_cd = 2.2
                _say(["WOOF!!", "*bark bark bark*", "Grrr—woof!"][randi() % 3])
                _state = "excited"
                _t = 0.0
        Beh.FLIT:
            pass                              # ผีเสื้อ: แค่ลอยถอยอ่อนโยน — ไม่ตื่นตระหนก
        _:
            if d < 175.0:
                _start_flee()


func _start_flee() -> void:
    if _state != "idle":
        return
    _state = "flee"
    _t = 0.0
    Vfx.spawn(get_tree().current_scene, global_position, "poof")   # ฝุ่นตอนแตกตื่น
    if flee_line != "":
        _say(flee_line)
    var player := get_tree().get_first_node_in_group("player")
    var away := Vector2(1, 0)
    if player != null:
        away = (global_position - (player as Node2D).global_position).normalized()
        if away.length() < 0.1:
            away = Vector2(1, 0)
    match behavior:
        Beh.FLY, Beh.FLIT:
            _vel = (away * 130.0) + Vector2(0, -90.0)     # บินขึ้น+หนี
        Beh.DART:
            _vel = away * 170.0                            # หนู: วิ่งพุ่ง
        Beh.RUN:
            _vel = away * 150.0                            # แมว: วิ่งฉับ
        Beh.HOP:
            _vel = away * 120.0                            # ไก่: กระเจิง
        _:
            _vel = away * 100.0


func _flee_step(delta: float) -> void:
    position += _vel * delta
    match behavior:
        Beh.FLY, Beh.FLIT:
            _vel.y -= 40.0 * delta
            modulate.a = maxf(1.0 - _t * 1.1, 0.0)
            if _t > 0.9:
                _begin_gone(randf_range(12.0, 18.0))
        Beh.DART:
            if _t > 0.7:
                _begin_gone(randf_range(10.0, 16.0))
        _:
            if _t > 1.6 or global_position.distance_to(home) > 320.0:
                _state = "idle"
                home = position          # หนีไปตั้งหลักที่ใหม่
                _vel = Vector2.ZERO


func _begin_gone(seconds: float) -> void:
    _state = "gone"
    _hidden_t = seconds
    visible = false
    _vel = Vector2.ZERO


func _on_talk(_prop: UsableProp) -> void:
    if _talk_cd > 0.0 or _state == "gone" or _state == "flee":
        return
    _talk_cd = 2.2
    _say(lines[randi() % lines.size()])
    _state = "excited"
    _t = 0.0


func _say(text: String) -> void:
    _bubble.text = text
    _bubble.visible = true
    get_tree().create_timer(2.0).timeout.connect(func() -> void:
        if _bubble != null and _state != "gone":
            _bubble.visible = false)
