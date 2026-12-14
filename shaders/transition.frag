#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float progress;
    float kind;
    float aspect;
    vec2 origin;
    vec4 accent;
};

layout(binding = 1) uniform sampler2D from;
layout(binding = 2) uniform sampler2D to;

float hash2(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 s = f * f * (3.0 - 2.0 * f);
    float a = hash2(i);
    float b = hash2(i + vec2(1.0, 0.0));
    float c = hash2(i + vec2(0.0, 1.0));
    float d = hash2(i + vec2(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

vec4 split(sampler2D tex, vec2 uv, vec2 off) {
    return vec4(texture(tex, clamp(uv + off * 1.6, 0.0, 1.0)).r,
                texture(tex, clamp(uv + off, 0.0, 1.0)).g,
                texture(tex, clamp(uv + off * 0.4, 0.0, 1.0)).b,
                1.0);
}

void main() {
    vec2 uv = qt_TexCoord0;
    float p = clamp(progress, 0.0, 1.0);
    float t = p * p * (3.0 - 2.0 * p);
    int k = int(kind + 0.5);
    vec4 col;

    if (k == 1) {
        vec2 pos = vec2(uv.x * aspect, uv.y);
        vec2 org = vec2(origin.x * aspect, origin.y);
        float d = distance(pos, org);
        float wave = sin(d * 44.0 - p * 18.0);
        float amp = 0.022 * (1.0 - p) * smoothstep(0.0, 0.2, p);
        vec2 dir = normalize(pos - org + vec2(0.0001, 0.0));
        vec2 off = vec2(dir.x / aspect, dir.y) * wave * amp;
        col = mix(split(from, uv, off), split(to, uv, off), t);
        float ring = exp(-abs(d - p * 1.6) * 26.0) * (1.0 - p) * 1.4;
        col.rgb += accent.rgb * ring;
    } else if (k == 2) {
        float n = vnoise(uv * vec2(aspect, 1.0) * 9.0) * 0.7 + vnoise(uv * vec2(aspect, 1.0) * 31.0) * 0.3;
        float edge = 0.06;
        float cut = p * (1.0 + edge * 2.0) - edge;
        float m = smoothstep(cut - edge, cut + edge, n);
        col = mix(texture(to, uv), texture(from, uv), m);
        float burn = smoothstep(cut - edge, cut, n) * smoothstep(cut + edge, cut, n);
        col.rgb += accent.rgb * burn * 1.8;
    } else if (k == 3) {
        float row = floor(uv.y * 36.0);
        float jitter = (hash2(vec2(row, floor(p * 14.0))) - 0.5) * 2.0;
        float strength = sin(p * 3.14159);
        vec2 us = vec2(clamp(uv.x + jitter * 0.08 * strength, 0.0, 1.0), uv.y);
        vec2 sp = vec2(0.012 * strength, 0.0);
        if (step(hash2(vec2(row, 7.0)), p) > 0.5)
            col = vec4(texture(to, us + sp).r, texture(to, us).g, texture(to, us - sp).b, 1.0);
        else
            col = vec4(texture(from, us + sp).r, texture(from, us).g, texture(from, us - sp).b, 1.0);
    } else if (k == 4) {
        vec2 pos = vec2(uv.x * aspect, uv.y);
        vec2 org = vec2(origin.x * aspect, origin.y);
        float far = max(max(distance(org, vec2(0.0)), distance(org, vec2(aspect, 0.0))),
                        max(distance(org, vec2(0.0, 1.0)), distance(org, vec2(aspect, 1.0))));
        float d = distance(pos, org);
        float r = t * (far + 0.08);
        float m = smoothstep(r, r - 0.06, d);
        col = mix(texture(from, uv), texture(to, uv), m);
        float rim = exp(-abs(d - r) * 60.0) * sin(p * 3.14159);
        col.rgb += accent.rgb * rim * 0.9;
    } else if (k == 5) {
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
