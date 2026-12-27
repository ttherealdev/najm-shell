#version 440
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float u_progress;
    vec2 u_res;
    vec2 u_light;
    vec3 u_glow;
};
layout(binding = 1) uniform sampler2D u_tex_old;
layout(binding = 2) uniform sampler2D u_tex_new;
layout(binding = 3) uniform sampler2D u_soft_old;
layout(binding = 4) uniform sampler2D u_soft_new;

float grey(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }
float span(float a, float b, float x) { return clamp((x - a) / (b - a), 0.0, 1.0); }
float ease(float x) { return x * x * (3.0 - 2.0 * x); }

// NOTE: Dusk falls over the old picture, its lights go out last; then the new one is lit from where its
// own light is.
void main() {
    vec2 uv = qt_TexCoord0;
    float p = clamp(u_progress, 0.0, 1.0);
    vec2 wide = vec2(u_res.x / max(u_res.y, 1.0), 1.0);

    vec3 old = texture(u_tex_old, uv).rgb;
    float shine = grey(texture(u_soft_old, uv).rgb);
    float dusk = ease(span(0.18 * shine, 0.32 + 0.18 * shine, p));
    vec3 night = grey(old) * vec3(0.16, 0.2, 0.34);
    vec3 col = mix(old, night, dusk);
    col *= 1.0 - ease(span(0.36, 0.66, p));

    vec3 now = texture(u_tex_new, uv).rgb;
    float bright = grey(texture(u_soft_new, uv).rgb);
    float reach = length(max(u_light, 1.0 - u_light) * wide);
    float away = distance(uv * wide, u_light * wide) / reach;
    float begin = 0.3 + 0.3 * away - 0.08 * bright;
    float lit = ease(span(begin, begin + 0.38, p));
    vec3 warm = mix(vec3(1.0), u_glow / max(max(u_glow.r, max(u_glow.g, u_glow.b)), 0.05), 0.75);
    vec3 dawn = now * mix(warm * vec3(1.05, 0.88, 0.74), vec3(1.0), ease(span(0.35, 1.0, lit)));
    col += dawn * lit * lit;

    float sun = ease(span(0.24, 0.46, p)) * (1.0 - ease(span(0.5, 0.95, p)));
    col += (1.0 - col) * clamp(u_glow, 0.0, 1.0) * warm * sun * (0.55 * exp(-away * 9.0) + 0.22 * exp(-away * 3.0));

    fragColor = vec4(col, 1.0) * qt_Opacity;
}
