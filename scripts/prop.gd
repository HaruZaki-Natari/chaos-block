class_name UsableProp
extends Area2D
## วัตถุใช้ได้ (เตียง/ตู้กด/ถังขยะ/กล่อง...) — player อยู่ใกล้จะเห็น prompt กดใช้

signal activated(prop: UsableProp)

var prompt := "Use"
var kind := "loot"        # rest | shop | loot

func _ready() -> void:
    add_to_group("usable")
