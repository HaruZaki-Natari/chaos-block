class_name Drop
extends Area2D
## ของดรอปจากกล่อง/ถังขยะ — เดินเหยียบเพื่อเก็บ (เด้งเบาๆ + หายไปเอง)

var kind := "money"       # money | medkit | food | ammo
var value := 10
var _t := 0.0
var _sprite: Sprite2D = null

func _ready() -> void:
    var path := "res://gen/parts/loot_%s.png" % kind
    if ResourceLoader.exists(path):
        _sprite = Sprite2D.new()
        _sprite.texture = load(path)
        _sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
        var k := 26.0 / maxf(_sprite.texture.get_height(), 1.0)
        _sprite.scale = Vector2(k, k)
        add_child(_sprite)
    var cs := CollisionShape2D.new()
    var rs := CircleShape2D.new()
    rs.radius = 22.0
    cs.shape = rs
    add_child(cs)
    body_entered.connect(_on_body)

func _physics_process(delta: float) -> void:
    _t += delta
    if _sprite != null:
        _sprite.position.y = sin(_t * 4.0) * 3.0     # เด้งเบาๆ = ของมีชีวิต
    if _t > 12.0:
        modulate.a = maxf(1.0 - (_t - 12.0) / 2.0, 0.0)
        if _t > 14.0:
            queue_free()

func _on_body(body: Node) -> void:
    if not (body is CharacterBody2D):
        return
    var player := body as CharacterBody2D
    if kind == "money":
        player.set("money", int(player.get("money")) + value)
    else:
        var inv: Dictionary = player.get("inventory")
        inv[kind] = int(inv.get(kind, 0)) + 1
    var main := get_tree().get_first_node_in_group("main")
    if main != null:
        var txt := ("+$%d" % value) if kind == "money" else ("Picked up: " + kind.capitalize())
        main.call("show_notice", txt)
    # ประกาย + ตัวเลขเด้งตอนเก็บ
    var scene := get_tree().current_scene
    Vfx.spawn(scene, global_position, "sparkle")
    if kind == "money":
        Vfx.spawn(scene, global_position, "text", {"text": "+$%d" % value})
    queue_free()
