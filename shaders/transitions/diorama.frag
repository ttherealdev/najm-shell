#version 440
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float u_progress;
    vec2 u_res;
    vec2 u_focus_old;
    vec2 u_focus_new;
};
layout(binding = 1) uniform sampler2D u_tex_old;
layout(binding = 2) uniform sampler2D u_tex_new;

const int SHEETS = 6;

float span(float a, float b, float x) { return clamp((x - a) / (b - a), 0.0, 1.0); }
float ease(float x) { return x < 0.5 ? 4.0 * x * x * x : 1.0 - pow(-2.0 * x + 2.0, 3.0) / 2.0; }

float window(vec2 uv, float open, vec2 wide) {
    vec2 at = mix(u_focus_old, vec2(0.5), open);
    vec2 size = wide * open * 0.56;
    float round_ = min(0.09, min(size.x, size.y));
    vec2 q = abs((uv - at) * wide) - size + round_;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - round_;
}

// NOTE: The old picture is cut into sheets, one behind the other, and the camera goes through them
// towards what the picture is about. The new one stands at the end.
void main() {
    vec2 uv = qt_TexCoord0;
    float p = clamp(u_progress, 0.0, 1.0);
    vec2 wide = vec2(u_res.x / max(u_res.y, 1.0), 1.0);
    float px = 1.0 / max(u_res.y, 1.0);

    float come = 1.0 - pow(1.0 - span(0.12, 1.0, p), 3.0);
    vec3 col = texture(u_tex_new, u_focus_new + (uv - u_focus_new) / mix(1.35, 1.0, come)).rgb;

    for (int i = SHEETS - 1; i >= 0; i--) {
        float n = float(i) / float(SHEETS - 1);
        float open = ease(span(0.3 * n, 0.7 + 0.3 * n, p));
        if (open <= 0.0) {
            col = texture(u_tex_old, u_focus_old + (uv - u_focus_old) / (1.0 + 0.35 * ease(p) * (1.0 - n))).rgb;
            continue;
        }
        float d = window(uv, open, wide);
        float lift = smoothstep(0.0, 0.12, open);
        float shade = window(uv - vec2(0.0, 0.012 * lift), open, wide);
        col *= 1.0 - 0.5 * lift * (1.0 - smoothstep(0.7, 0.98, open)) * exp(-max(-shade, 0.0) * 22.0);

        float near = 1.0 + 0.35 * ease(p) * (1.0 - n) + 0.55 * open;
        vec3 sheet = texture(u_tex_old, u_focus_old + (uv - u_focus_old) / near).rgb;
        float rim = exp(-abs(d) / (1.6 * px)) * 0.28 * lift;
        sheet = mix(sheet, vec3(1.0), rim);
        col = mix(col, sheet, smoothstep(-px, px, d));
    }
    fragColor = vec4(col, 1.0) * qt_Opacity;
}
