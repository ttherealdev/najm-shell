#version 440
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float u_progress;
    vec2 u_res;
    vec2 u_focus_new;
};
layout(binding = 1) uniform sampler2D u_tex_old;
layout(binding = 2) uniform sampler2D u_tex_new;

const float RIB = 0.055;
const float HALF = 0.42;

float ease(float x) { return x * x * (3.0 - 2.0 * x); }

// NOTE: A pane of fluted glass slides over the screen, from the side the new picture's subject is on.
void main() {
    vec2 uv = qt_TexCoord0;
    float p = clamp(u_progress, 0.0, 1.0);
    float wide = u_res.x / max(u_res.y, 1.0);
    float way = u_focus_new.x < 0.5 ? 1.0 : -1.0;

    float x = (way > 0.0 ? uv.x : 1.0 - uv.x) * wide;
    float pane = mix(-HALF, wide + HALF, ease(p));
    float rib = floor(uv.x * wide / RIB);
    float in_rib = fract(uv.x * wide / RIB) * 2.0 - 1.0;
    float middle = (rib + 0.5) * RIB;
    float rib_x = way > 0.0 ? middle : wide - middle;

    float glass = 1.0 - smoothstep(0.35, 1.0, abs(rib_x - pane) / HALF);
    float bend = in_rib * abs(in_rib);
    vec2 through = vec2(clamp((middle + in_rib * RIB * 0.5 + bend * RIB * 3.2 * glass) / wide, 0.0, 1.0), uv.y);
    float swap = smoothstep(-0.16, 0.16, pane - rib_x + in_rib * way * -0.02);

    vec3 old = vec3(0.0), now = vec3(0.0);
    for (int i = -2; i <= 2; i++) {
        vec2 at = clamp(through + vec2(float(i) * 0.0035 * glass, 0.0), 0.0, 1.0);
        old += texture(u_tex_old, at).rgb;
        now += texture(u_tex_new, at).rgb;
    }
    vec3 col = mix(old, now, swap) / 5.0;

    float groove = smoothstep(0.72, 1.0, abs(in_rib));
    float shine = exp(-pow((in_rib + 0.45) * 5.0, 2.0));
    col *= 1.0 - 0.22 * groove * glass;
    col += (1.0 - col) * shine * 0.1 * glass;
    fragColor = vec4(col, 1.0) * qt_Opacity;
}
