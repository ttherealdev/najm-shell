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

const float amplitude = 100.0;
const float speed = 50.0;
void main() {
    vec2 dir = v_uv - vec2(0.5);
    float dist = length(dir);
    vec2 offset = dir * (sin(u_progress * dist * amplitude - u_progress * speed) + 0.5) / 30.0 * u_progress;
    frag = mix(
        texture(u_tex_old, v_uv + offset),
        texture(u_tex_new, v_uv),
        smoothstep(0.2, 1.0, u_progress)
    );
}
