#version 440
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float u_time;
    float u_from;
    float u_rise;
    float u_set;
    float u_at;
    float u_count;
    float u_round;
    vec2 u_res;
    vec3 u_ink;
    vec3 u_deep;
};
layout(binding = 1) uniform sampler2D u_air;
layout(binding = 2) uniform sampler2D u_more;

const float PI = 3.14159265;

float hash(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float billow(vec2 p) {
    return noise(p) * 0.5 + noise(p * 2.03 + 7.1) * 0.27 + noise(p * 4.1 + 3.7) * 0.15 + noise(p * 8.3) * 0.08;
}

// NOTE: One texel is one hour. Between two of them it goes over softly, or the hills would have corners.
vec3 hour(sampler2D all, float x) {
    float at = clamp(x, 0.0, 1.0) * (u_count - 1.0);
    float t = fract(at);
    return texture(all, vec2((floor(at) + t * t * (3.0 - 2.0 * t) + 0.5) / u_count, 0.5)).rgb;
}

// NOTE: The sky has no edges: what hangs in it is spread over the hours beside it, and wavers a little.
vec3 around(sampler2D all, float x) {
    float step_ = 0.7 / (u_count - 1.0);
    return hour(all, x - 2.0 * step_) * 0.12 + hour(all, x - step_) * 0.24 + hour(all, x) * 0.28 + hour(all, x + step_) * 0.24 + hour(all, x + 2.0 * step_) * 0.12;
}

// NOTE: How high the sun is at this place of the picture: 1 at noon, 0 when it rises and sets, -1 at night.
float sun(float x) {
    float m = mod(u_from + x * (u_count - 1.0) * 60.0, 1440.0);
    float day = max(u_set - u_rise, 1.0);
    if (m >= u_rise && m <= u_set)
        return sin((m - u_rise) / day * PI);
    float since = m > u_set ? m - u_set : m + 1440.0 - u_set;
    return -sin(since / max(1440.0 - day, 1.0) * PI);
}

vec3 sky(float x, float y, float cloud, float wet) {
    float a = sun(x);
    vec3 night = mix(vec3(0.035, 0.05, 0.13), vec3(0.13, 0.17, 0.36), y);
    vec3 day = mix(vec3(0.16, 0.42, 0.78), vec3(0.62, 0.83, 0.95), y);
    vec3 low = mix(vec3(0.25, 0.22, 0.45), mix(vec3(0.95, 0.45, 0.35), vec3(1.0, 0.75, 0.42), smoothstep(0.5, 1.0, y)), smoothstep(0.05, 0.85, y));
    vec3 c = mix(night, day, smoothstep(-0.30, 0.55, a));
    c = mix(c, low, pow(1.0 - smoothstep(0.0, 0.62, abs(a - 0.05)), 1.4) * (1.0 - 0.6 * cloud));
    float grey = dot(c, vec3(0.3, 0.55, 0.15));
    c = mix(c, vec3(grey) * vec3(0.92, 0.97, 1.06), 0.75 * smoothstep(0.35, 1.0, cloud));
    return c * (1.0 - 0.32 * wet);
}

float ridge(float x, float n) {
    float t = hour(u_air, x).r;
    if (n < 0.5)
        return 0.80 - 0.25 * t;
    float far = billow(vec2(x * 3.2 + n * 9.7, n * 3.0));
    return 0.80 - 0.25 * t - 0.035 - n * 0.04 - (far - 0.45) * 0.16 * n;
}

float pine(vec2 px, float x) {
    float cell = 13.0;
    float i = floor(px.x / cell);
    float r = hash(vec2(i, 4.0));
    if (r > 0.42)
        return 0.0;
    float mid = (i + 0.3 + 0.4 * hash(vec2(i, 9.0))) * cell;
    float tall = 9.0 + 13.0 * hash(vec2(i, 2.0));
    float ground = ridge(mid / u_res.x, 0.0) * u_res.y + 2.0;
    float up = (ground - px.y) / tall;
    if (up < 0.0 || up > 1.0)
        return 0.0;
    float tier = fract(up * 2.99);
    float wide = (1.0 - up) * tall * 0.30 * (1.15 - 0.45 * tier);
    return smoothstep(0.8, -0.4, abs(px.x - mid) - wide);
}

void main() {
    vec2 uv = qt_TexCoord0;
    vec2 px = uv * u_res;
    float x = uv.x;
    float sway = x + (billow(px / vec2(120.0, 70.0) + vec2(u_time * 0.02, 0.0)) - 0.47) * 0.13 + (0.4 - uv.y) * 0.035;
    vec3 air = around(u_air, sway), more = around(u_more, sway);
    float cloud = air.g, rain = air.b, snow = more.r, storm = more.g, fog = more.b;
    float lean = x + (uv.y - 0.4) * 0.045;
    float a = sun(x), light = smoothstep(-0.30, 0.40, a);
    vec3 c = sky(lean, uv.y, cloud, max(rain, storm));

    float clear = (1.0 - smoothstep(-0.25, 0.0, a)) * (1.0 - smoothstep(0.2, 0.75, cloud));
    vec2 cell = floor(px / 17.0);
    float h = hash(cell);
    vec2 star = (cell + 0.2 + 0.6 * vec2(hash(cell + 3.0), hash(cell + 8.0))) * 17.0;
    float twinkle = 0.55 + 0.45 * sin(u_time * (0.8 + 2.0 * h) + h * 40.0);
    c += clear * step(0.72, h) * twinkle * smoothstep(1.5 * h, 0.0, distance(px, star) - 0.4) * (1.0 - uv.y);

    float b = sun(u_at);
    vec2 orb = vec2(u_at * u_res.x, u_res.y * (0.56 - 0.38 * abs(b)));
    float away = distance(px, orb);
    float veil = 1.0 - 0.55 * smoothstep(0.55, 1.0, hour(u_air, u_at).g);
    if (b >= 0.0) {
        vec3 warm = mix(vec3(1.0, 0.55, 0.28), vec3(1.0, 0.93, 0.70), smoothstep(0.0, 0.6, b));
        c += warm * veil * (0.42 * exp(-away / 46.0) + 0.16 * exp(-away / 130.0));
        c = mix(c, warm * 1.08, veil * smoothstep(15.0, 13.4, away));
    } else {
        c += vec3(0.55, 0.65, 0.95) * veil * 0.26 * exp(-away / 40.0);
        float bite = smoothstep(11.2, 12.6, distance(px, orb + vec2(7.0, -4.5)));
        c = mix(c, vec3(0.98, 0.96, 0.88), smoothstep(14.4, 12.9, away) * bite);
    }

    if (cloud > 0.04) {
        vec2 q = vec2(px.x / 95.0 - u_time * 0.035, px.y / 44.0);
        float n = billow(q);
        float under = billow(q + vec2(0.05, -0.22));
        float much = mix(0.72, 0.30, cloud);
        float body = smoothstep(much, much + 0.20, n) * smoothstep(0.80, 0.30, uv.y) * smoothstep(0.02, 0.2, cloud);
        vec3 white = mix(vec3(0.20, 0.23, 0.34), mix(vec3(1.0, 0.80, 0.68), vec3(1.0), smoothstep(0.1, 0.5, a)), light);
        white *= 1.0 - 0.42 * max(rain, storm);
        white *= 0.80 + 0.35 * clamp((n - under) * 3.0 + 0.5, 0.0, 1.0);
        c = mix(c, white, body * 0.92);
    }
    if (storm > 0.05) {
        float beat = floor(u_time * 0.9);
        float when = fract(u_time * 0.9);
        float spot = hash(vec2(beat, 1.0));
        float flash = step(0.6, hash(vec2(beat, 5.0))) * exp(-when * 9.0) * storm;
        float path = spot * u_res.x + (noise(vec2(px.y / 13.0, beat * 7.0)) - 0.5) * 34.0;
        float there = hour(u_more, spot).g;
        c += vec3(0.75, 0.80, 1.0) * flash * 0.35;
        c += vec3(0.95, 0.95, 1.0) * flash * there * exp(-abs(px.x - path) / 1.3) * step(uv.y, 0.62) * step(0.14, uv.y) * 1.6;
    }

    if (rain > 0.02) {
        for (int i = 0; i < 2; i++) {
            float k = float(i);
            vec2 q = vec2(px.x + px.y * 0.16, px.y) / vec2(9.0 + 4.0 * k, 62.0 + 22.0 * k);
            float column = floor(q.x);
            q.y -= u_time * (5.2 - 1.3 * k) + hash(vec2(column, k)) * 9.0;
            float drop = step(hash(vec2(column, floor(q.y) + k * 31.0)), rain * 0.85);
            float line = smoothstep(0.10, 0.03, abs(fract(q.x) - 0.5)) * smoothstep(0.62, 0.95, fract(q.y));
            c += vec3(0.62, 0.76, 0.92) * drop * line * (0.42 - 0.14 * k);
        }
    }
    if (snow > 0.02) {
        for (int i = 0; i < 3; i++) {
            float size = 15.0 + 8.0 * float(i);
            vec2 q = px / size;
            q.y -= u_time * (1.0 - 0.2 * float(i));
            q.x += 0.35 * sin(u_time * 0.7 + floor(q.y) * 1.9);
            vec2 id = floor(q);
            vec2 at = vec2(0.25 + 0.5 * hash(id + 1.7), 0.25 + 0.5 * hash(id + 5.1));
            float flake = step(hash(id + float(i) * 13.0), snow * 0.8);
            c = mix(c, vec3(1.0), flake * smoothstep(0.15, 0.05, distance(fract(q), at)) * 0.85);
        }
    }

    vec3 haze = sky(x, 0.95, cloud, max(rain, storm));
    for (int i = 2; i >= 0; i--) {
        float n = float(i);
        float y = ridge(x, n) * u_res.y;
        float on = smoothstep(0.8, -0.8, y - px.y);
        if (i == 0)
            on = max(on, pine(px, x));
        vec3 ground = mix(u_deep, u_ink, 0.30 + 0.12 * n) * (0.42 + 0.58 * light);
        ground = mix(ground, haze, 0.06 + 0.21 * n);
        float white = snow * (0.65 - 0.1 * n) * smoothstep(26.0, 0.0, px.y - y);
        ground = mix(ground, vec3(0.90, 0.94, 1.0) * (0.45 + 0.55 * light), white);
        ground += u_ink * 0.12 * smoothstep(5.0, 0.0, px.y - y) * step(y, px.y);
        ground = mix(ground, u_deep, 0.55 * smoothstep(0.02, 0.34, uv.y - y / u_res.y) * step(n, 0.5));
        c = mix(c, ground, on);
    }
    if (fog > 0.02) {
        float bank = billow(vec2(px.x / 150.0 + u_time * 0.05, px.y / 36.0)) * smoothstep(0.10, 0.62, uv.y);
        c = mix(c, mix(vec3(0.24, 0.27, 0.33), vec3(0.82, 0.85, 0.88), light), fog * clamp(bank * 1.35, 0.0, 0.85) * (1.0 - 0.6 * smoothstep(0.86, 1.0, uv.y)));
    }

    vec2 q = abs(px - u_res * 0.5) - u_res * 0.5 + u_round;
    float edge = length(max(q, 0.0)) - u_round;
    float inside = smoothstep(0.7, -0.7, edge);
    fragColor = vec4(clamp(c, 0.0, 1.0), 1.0) * inside * qt_Opacity;
}
