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

const float power = 5.0;

vec4 transition(vec2 p) {
  vec4 fTex = texture(u_tex_old, p);
  vec4 tTex = texture(u_tex_new, p);
  float m = step(distance(fTex, tTex), u_progress);
  return mix(
    mix(fTex, tTex, m),
    tTex,
    pow(u_progress, power)
  );
}
void main() {
    frag = transition(v_uv);
}
