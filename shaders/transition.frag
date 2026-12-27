#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float progress;
    float kind;
};

layout(binding = 1) uniform sampler2D from;
layout(binding = 2) uniform sampler2D to;

void main() {
    vec2 uv = qt_TexCoord0;
    float p = clamp(progress, 0.0, 1.0);
    float t = p * p * (3.0 - 2.0 * p);
    int k = int(kind + 0.5);
    vec4 col;

    if (k == 1) {
        float n = 14.0;
        float slat = floor(uv.x * n);
        float local = fract(uv.x * n);
        float start = slat / n * 0.55;
        float q = clamp((p - start) / 0.45, 0.0, 1.0);
        q = q * q * (3.0 - 2.0 * q);
        float w = abs(cos(q * 3.14159));
        float half_ = 0.5 * w;
        float inside = step(abs(local - 0.5), half_);
        float shade = mix(0.55, 1.0, w);
        if (q < 0.5)
            col = texture(from, uv) * shade;
        else
            col = texture(to, uv) * shade;
        col = mix(vec4(0.0, 0.0, 0.0, 1.0), col, inside);
        col.a = 1.0;
    } else {
        col = mix(texture(from, uv), texture(to, uv), t);
    }
    col.a = 1.0;
    fragColor = col * qt_Opacity;
}
