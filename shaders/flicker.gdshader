shader_type canvas_item;
// ไฟสั่น/ดิ้งแบบ neon + แสงอุ่น — ใช้กับ glow ไฟถนนตอนกลางคืน
uniform float speed = 5.0;
uniform float amount : hint_range(0.0, 1.0) = 0.35;
uniform vec3 color_tint : source_color = vec3(1.0, 0.86, 0.55);

void fragment() {
    vec4 col = COLOR;
    float w = sin(TIME * speed) * 0.5 + 0.5;
    float w2 = sin(TIME * speed * 2.7 + 1.3) * 0.5 + 0.5;
    float flick = 1.0 - amount * w * w2;
    vec3 rgb = col.rgb * color_tint * flick;
    COLOR = vec4(rgb, col.a * (0.75 + 0.25 * flick));
}
