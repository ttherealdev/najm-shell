#version 440
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float u_progress;
    vec2 u_res;
    vec2 u_light;
    vec4 u_tone_0;
    vec4 u_tone_1;
    vec4 u_tone_2;
    vec4 u_tone_3;
    vec4 u_tone_4;
};
layout(binding = 1) uniform sampler2D u_tex_old;
layout(binding = 2) uniform sampler2D u_tex_new;
layout(binding = 4) uniform sampler2D u_soft_new;

const float RIBBON = 0.055;

float grey(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }
vec4 tone(int i) {
    return i <= 0 ? u_tone_0 : i == 1 ? u_tone_1 : i == 2 ? u_tone_2 : i == 3 ? u_tone_3 : u_tone_4;
}

float soft(vec2 uv) {
    vec2 px = 1.6 / vec2(textureSize(u_soft_new, 0));
    float sum = 0.0;
    for (int y = -2; y <= 2; y++)
        for (int x = -2; x <= 2; x++)
            sum += grey(texture(u_soft_new, uv + vec2(float(x), float(y)) * px).rgb);
    return sum / 25.0;
}
float rank(float g) {
    float low = 0.0, r = 0.0;
    for (int i = 1; i <= 5; i++) {
        float high = i < 5 ? tone(i).a : 1.0;
        r += clamp((g - low) / max(high - low, 0.02), 0.0, 1.0);
        low = high;
    }
    return r / 5.0;
}

// NOTE: The new picture spreads from its light along its own contours. Its edge is five sheets of paper
// in the picture's own five tones, each throwing a shadow on the next.
void main() {
    vec2 uv = qt_TexCoord0;
    float p = clamp(u_progress, 0.0, 1.0);
    vec2 wide = vec2(u_res.x / max(u_res.y, 1.0), 1.0);

    float away = distance(uv * wide, u_light * wide) / length(max(u_light, 1.0 - u_light) * wide);
    float height = 0.45 * rank(soft(uv)) + 0.55 * (1.0 - away);
    float go = mix(p, p * p * (3.0 - 2.0 * p), 0.6);
    float s = height - mix(1.02, -6.0 * RIBBON, go);
    float slope = max(length(vec2(dFdx(height), dFdy(height))), 0.00005);

    vec3 col = texture(u_tex_old, uv).rgb;
    vec3 now = texture(u_tex_new, uv).rgb;
    for (int i = 0; i <= 5; i++) {
        float before = s - float(i) * RIBBON;
        float d = before / slope;
        float on = clamp(d + 0.5, 0.0, 1.0);
        float reach = (i == 0 ? 0.022 : 0.012) * u_res.y;
        float close = smoothstep(-0.05, 0.0, before);
        col *= 1.0 - 0.45 * close * exp(-max(-d, 0.0) / reach) * (1.0 - on);
        vec3 paper = i < 5 ? tone(i).rgb : now;
        paper += 0.12 * (1.0 - smoothstep(0.0, 2.5, d));
        col = mix(col, paper, on);
    }
    fragColor = vec4(col, 1.0) * qt_Opacity;
}
