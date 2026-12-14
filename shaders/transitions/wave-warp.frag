#version 440
// najm: ported from skwd-daemon (MIT, github.com/liixini/skwd-daemon)
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float u_progress;
};
layout(binding = 1) uniform sampler2D u_tex_old;
layout(binding = 2) uniform sampler2D u_tex_new;
#define v_uv qt_TexCoord0
#define frag fragColor

const float smoothness = 0.5;
const vec2 direction = vec2(1.0, 0.0);
const vec2 center = vec2(0.5, 0.5);
void main() {
    vec2 v = normalize(direction);
    v /= abs(v.x) + abs(v.y);
    float d = v.x * center.x + v.y * center.y;
    float m = 1.0 - smoothstep(-smoothness, 0.0, v.x * v_uv.x + v.y * v_uv.y - (d - 0.5 + u_progress * (1.0 + smoothness)));
    frag = mix(
        texture(u_tex_old, (v_uv - 0.5) * (1.0 - m) + 0.5),
        texture(u_tex_new, (v_uv - 0.5) * m + 0.5),
        m
    );
}
