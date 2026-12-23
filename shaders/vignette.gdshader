shader_type canvas_item;
// ขอบจอนุ่ม + grade อุ่น + grain บาง — post FX ทั้งจอ
// v0.8.6: แก้ "ขอบมืด" — เริ่มจางช้า ค่อยๆ ไล่ + มืดเป็นโทนอุ่น (ไม่ดำแน่น) = เงาสวยมีมิติ
uniform float strength : hint_range(0.0, 1.0) = 0.16;
uniform vec3 grade : source_color = vec3(1.03, 1.0, 0.95);
uniform float grain : hint_range(0.0, 0.08) = 0.024;

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

void fragment() {
    vec4 col = COLOR;
    vec2 c = UV - 0.5;
    // smoothstep เริ่มช้า (0.46) จบเลยจอ (1.08) = ขอบไม่เป็นวงดำรอบจอ
    float vig = smoothstep(0.46, 1.08, length(c)) * strength;
    vec3 rgb = col.rgb * grade;
    // ผสมไปหาโทนอุ่นอมน้ำตาลเบาๆ แทนการคูณดำ = เงานุ่มสไตล์เกม
    rgb = mix(rgb, rgb * vec3(0.72, 0.66, 0.62) + vec3(0.015, 0.010, 0.006), vig);
    rgb += (hash(UV * 900.0 + fract(TIME) * 37.0) - 0.5) * grain;
    COLOR = vec4(rgb, col.a);
}
