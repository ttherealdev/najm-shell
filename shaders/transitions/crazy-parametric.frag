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

const float a = 4.0;
const float b = 1.0;
const float amplitude = 120.0;
const float smoothness = 0.1;

vec4 transition(vec2 uv) {
  vec2 p = uv.xy / vec2(1.0).xy;
  vec2 dir = p - vec2(.5);
  float dist = length(dir);
  float x = (a - b) * cos(u_progress) + b * cos(u_progress * ((a / b) - 1.) );
  float y = (a - b) * sin(u_progress) - b * sin(u_progress * ((a / b) - 1.));
  vec2 offset = dir * vec2(sin(u_progress  * dist * amplitude * x), sin(u_progress * dist * amplitude * y)) / smoothness;
  return mix(texture(u_tex_old, p + offset), texture(u_tex_new, p), smoothstep(0.2, 1.0, u_progress));
}
void main() {
    frag = transition(v_uv);
}
