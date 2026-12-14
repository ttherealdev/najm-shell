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

const vec2 direction = vec2(0.0, 1.0);

vec4 transition (vec2 uv) {
  vec2 p = uv + u_progress * sign(direction);
  vec2 f = fract(p);
  return mix(
    texture(u_tex_new, f),
    texture(u_tex_old, f),
    step(0.0, p.y) * step(p.y, 1.0) * step(0.0, p.x) * step(p.x, 1.0)
  );
}
void main() {
    frag = transition(v_uv);
}
