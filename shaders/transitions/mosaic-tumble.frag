#version 440
// najm: ported from skwd-daemon (MIT, github.com/liixini/skwd-daemon)
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float u_progress;
    int u_thumb_count;
};
layout(binding = 1) uniform sampler2D u_tex_old;
layout(binding = 2) uniform sampler2D u_tex_new;
layout(binding = 3) uniform sampler2D u_tex_thumb_0;
layout(binding = 4) uniform sampler2D u_tex_thumb_1;
layout(binding = 5) uniform sampler2D u_tex_thumb_2;
layout(binding = 6) uniform sampler2D u_tex_thumb_3;
layout(binding = 7) uniform sampler2D u_tex_thumb_4;
layout(binding = 8) uniform sampler2D u_tex_thumb_5;
layout(binding = 9) uniform sampler2D u_tex_thumb_6;
layout(binding = 10) uniform sampler2D u_tex_thumb_7;
layout(binding = 11) uniform sampler2D u_tex_thumb_8;
layout(binding = 12) uniform sampler2D u_tex_thumb_9;
layout(binding = 13) uniform sampler2D u_tex_thumb_10;
layout(binding = 14) uniform sampler2D u_tex_thumb_11;
layout(binding = 15) uniform sampler2D u_tex_thumb_12;
layout(binding = 16) uniform sampler2D u_tex_thumb_13;
layout(binding = 17) uniform sampler2D u_tex_thumb_14;
layout(binding = 18) uniform sampler2D u_tex_thumb_15;
layout(binding = 19) uniform sampler2D u_tex_thumb_16;
layout(binding = 20) uniform sampler2D u_tex_thumb_17;
layout(binding = 21) uniform sampler2D u_tex_thumb_18;
layout(binding = 22) uniform sampler2D u_tex_thumb_19;
#define v_uv qt_TexCoord0
#define frag fragColor

const float PI = 3.14159265358979323;
const int endx = 2;
const int endy = -1;
float Rand(vec2 v) { return fract(sin(dot(v.xy, vec2(12.9898, 78.233))) * 43758.5453); }
vec2 Rotate(vec2 v, float a) {
    mat2 rm = mat2(cos(a), -sin(a), sin(a), cos(a));
    return rm * v;
}
float CosInterpolation(float x) { return -cos(x * PI) / 2.0 + 0.5; }
vec4 sample_thumb(int idx, vec2 uv) {
    if (idx ==  0) return texture(u_tex_thumb_0,  uv);
    if (idx ==  1) return texture(u_tex_thumb_1,  uv);
    if (idx ==  2) return texture(u_tex_thumb_2,  uv);
    if (idx ==  3) return texture(u_tex_thumb_3,  uv);
    if (idx ==  4) return texture(u_tex_thumb_4,  uv);
    if (idx ==  5) return texture(u_tex_thumb_5,  uv);
    if (idx ==  6) return texture(u_tex_thumb_6,  uv);
    if (idx ==  7) return texture(u_tex_thumb_7,  uv);
    if (idx ==  8) return texture(u_tex_thumb_8,  uv);
    if (idx ==  9) return texture(u_tex_thumb_9,  uv);
    if (idx == 10) return texture(u_tex_thumb_10, uv);
    if (idx == 11) return texture(u_tex_thumb_11, uv);
    if (idx == 12) return texture(u_tex_thumb_12, uv);
    if (idx == 13) return texture(u_tex_thumb_13, uv);
    if (idx == 14) return texture(u_tex_thumb_14, uv);
    if (idx == 15) return texture(u_tex_thumb_15, uv);
    if (idx == 16) return texture(u_tex_thumb_16, uv);
    if (idx == 17) return texture(u_tex_thumb_17, uv);
    if (idx == 18) return texture(u_tex_thumb_18, uv);
    return texture(u_tex_thumb_19, uv);
}
void main() {
    vec2 p = v_uv - 0.5;
    vec2 rp = p;
    float rpr = (u_progress * 2.0 - 1.0);
    float z = -(rpr * rpr * 2.0) + 3.0;
    float az = abs(z);
    rp *= az;
    rp += mix(vec2(0.5, 0.5), vec2(float(endx) + 0.5, float(endy) + 0.5),
              CosInterpolation(u_progress) * CosInterpolation(u_progress));
    vec2 mrp = mod(rp, 1.0);
    vec2 crp = rp;
    int cx = int(floor(crp.x));
    int cy = int(floor(crp.y));
    bool onEnd = cx == endx && cy == endy;
    bool onStart = cx == 0 && cy == 0;
    if (onEnd) {
        frag = texture(u_tex_new, mrp);
    } else if (onStart) {
        frag = texture(u_tex_old, mrp);
    } else if (u_thumb_count > 0) {
        int idx = int(Rand(floor(crp) + vec2(7.3, 1.1)) * float(u_thumb_count));
        if (idx >= u_thumb_count) idx = u_thumb_count - 1;
        frag = sample_thumb(idx, mrp);
    } else {
        float ang = float(int(Rand(floor(crp)) * 4.0)) * 0.5 * PI;
        vec2 rotated = vec2(0.5) + Rotate(mrp - vec2(0.5), ang);
        if (Rand(floor(crp)) > 0.5) {
            frag = texture(u_tex_new, rotated);
        } else {
            frag = texture(u_tex_old, rotated);
        }
    }
}
