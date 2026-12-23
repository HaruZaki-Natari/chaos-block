shader_type canvas_item;
// จอดำมุมจอ + grade สีอุ่นเบา + grain บางๆ — post FX ทั้งจอ (สไตล์เกม)
uniform float strength : hint_range(0.0, 1.0) = 0.42;
uniform vec3 grade : source_color = vec3(1.03, 1.0, 0.95);
uniform float grain : hint_range(0.0, 0.08) = 0.028;

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

void fragment() {
    vec4 col = COLOR;
    vec2 c = UV - 0.5;
    float vig = smoothstep(0.36, 0.95, length(c)) * strength;
    vec3 rgb = col.rgb * grade;
    rgb *= 1.0 - vig;
    rgb += (hash(UV * 900.0 + fract(TIME) * 37.0) - 0.5) * grain;
    COLOR = vec4(rgb, col.a);
}
