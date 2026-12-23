shader_type canvas_item;
// grade ตามเขต — tint โทนเขต + รอยสกปรก grime แบบมีชีวิต (noise ขยับเบาๆ)
// ใช้: สลัม = อมเหลืองเทา grime สูง /  downtown = โทนอุ่น / สวน = เขียวสด
uniform vec3 tint : source_color = vec3(1.0, 1.0, 1.0);
uniform float strength : hint_range(0.0, 1.0) = 0.2;
uniform float grime : hint_range(0.0, 1.0) = 0.0;

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), u.x),
               mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), u.x), u.y);
}

void fragment() {
    vec4 col = COLOR;
    float n = noise(UV * 16.0 + vec2(TIME * 0.05, TIME * 0.03));
    float n2 = noise(UV * 42.0 - vec2(0.0, TIME * 0.07));
    vec3 rgb = mix(col.rgb, col.rgb * tint, strength);
    // grime = จุดด่างสกปรกเป็นหย่อม ค่อยๆ ขยับ (ดูสกปรกมีชีวิต)
    float g = smoothstep(0.58, 0.85, n) * grime * 0.5;
    float g2 = smoothstep(0.70, 0.95, n2) * grime * 0.25;
    rgb = mix(rgb, rgb * vec3(0.72, 0.68, 0.60), clamp(g + g2, 0.0, 0.6));
    // v1.0.2: โปร่งใส — film บางตาม strength + จุด grime (เดิม col.a = ColorRect 1.0 = ทึบเต็มบล็อก = จอครีม/เขียว)
    float a = strength * 0.55 + clamp(g + g2, 0.0, 0.6) * 0.9;
    COLOR = vec4(rgb, clamp(a, 0.0, 0.85));
}
