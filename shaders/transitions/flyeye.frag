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

const float size_v = 0.04;
const float zoom_v = 50.0;
const float colorSeparation = 0.3;
void main() {
    float inv = 1.0 - u_progress;
    vec2 disp = size_v * vec2(cos(zoom_v * v_uv.x), sin(zoom_v * v_uv.y));
    vec4 texTo = texture(u_tex_new, v_uv + inv * disp);
    vec4 texFrom = vec4(
        texture(u_tex_old, v_uv + u_progress * disp * (1.0 - colorSeparation)).r,
        texture(u_tex_old, v_uv + u_progress * disp).g,
        texture(u_tex_old, v_uv + u_progress * disp * (1.0 + colorSeparation)).b,
        1.0
    );
    frag = texTo * u_progress + texFrom * inv;
}
