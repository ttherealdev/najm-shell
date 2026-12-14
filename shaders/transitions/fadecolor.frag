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

const vec3 color = vec3(0.0);
const float colorPhase = 0.4; // if 0.0, there is no black phase, if 0.9, the black phase is very important
vec4 transition (vec2 uv) {
  return mix(
    mix(vec4(color, 1.0), texture(u_tex_old, uv), smoothstep(1.0-colorPhase, 0.0, u_progress)),
    mix(vec4(color, 1.0), texture(u_tex_new, uv), smoothstep(    colorPhase, 1.0, u_progress)),
    u_progress);
}
void main() {
    frag = transition(v_uv);
}
