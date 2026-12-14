#version 440
// najm: ported from skwd-paper (MIT, github.com/liixini/skwd-paper); studio lighting adapted from three.js (MIT)
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float u_progress;
    vec3 u_studio_surface;
    vec3 u_studio_surface_variant;
    vec3 u_studio_primary_container;
    vec3 u_studio_secondary_container;
    vec2 u_res;
};
layout(binding = 1) uniform sampler2D u_tex_old;
layout(binding = 2) uniform sampler2D u_tex_new;
layout(binding = 3) uniform sampler2D u_studio_environment;
#define v_uv qt_TexCoord0
#define frag fragColor

const float STUDIO_PI = 3.141592653589793;
const float STUDIO_FIRST = 0.015;
const float STUDIO_LAST = 0.985;
const float STUDIO_SETTLE_SPLIT = 0.72;
const float STUDIO_SETTLE_PEAK = 1.025;
const vec3 STUDIO_IVORY = vec3(0.94509804, 0.92156863, 0.86274510);
const vec3 STUDIO_INK = vec3(0.12549020, 0.12549020, 0.11764706);
const vec3 STUDIO_GRAY_WEIGHTS = vec3(0.2126, 0.7152, 0.0722);

float studio_span(float t, vec2 interval) {
    return clamp((t - interval.x) / (interval.y - interval.x), 0.0, 1.0);
}

float studio_ease(float t) {
    float p = clamp(t, 0.0, 1.0);
    return p < 0.5 ? 4.0 * p * p * p : 1.0 - pow(-2.0 * p + 2.0, 3.0) * 0.5;
}

float studio_out(float t) {
    return 1.0 - pow(1.0 - clamp(t, 0.0, 1.0), 3.0);
}

float studio_settle(float t) {
    float p = clamp(t, 0.0, 1.0);
    return p < STUDIO_SETTLE_SPLIT
        ? studio_out(p / STUDIO_SETTLE_SPLIT) * STUDIO_SETTLE_PEAK
        : mix(STUDIO_SETTLE_PEAK, 1.0, studio_ease((p - STUDIO_SETTLE_SPLIT) / (1.0 - STUDIO_SETTLE_SPLIT)));
}

float studio_pulse(float t, vec3 interval) {
    return t < interval.y ? studio_out(studio_span(t, interval.xy)) : 1.0 - studio_ease(studio_span(t, interval.yz));
}

vec2 studio_turn(vec2 p, float angle) {
    float co = cos(angle);
    float si = sin(angle);
    return vec2(co * p.x - si * p.y, si * p.x + co * p.y);
}

vec2 studio_camera(vec2 uv, float scale, vec2 offset) {
    return (uv - vec2(0.5) - offset) / scale + vec2(0.5);
}

vec4 studio_old(vec2 uv, float scale, vec2 offset) {
    return texture(u_tex_old, studio_camera(uv, scale, offset));
}

vec4 studio_new(vec2 uv, float scale, vec2 offset) {
    return texture(u_tex_new, studio_camera(uv, scale, offset));
}

vec3 studio_mono(vec3 color, float contrast) {
    float gray = dot(color, STUDIO_GRAY_WEIGHTS);
    return clamp(vec3((gray - 0.5) * contrast + 0.5), 0.0, 1.0);
}

vec4 studio_over(vec4 base, vec4 top, float alpha) {
    return mix(base, top, clamp(alpha, 0.0, 1.0));
}
const vec2 STUDIO_SIZE = vec2(768.0, 1024.0);
const float STUDIO_BYTE_MAX = 255.0;
const float STUDIO_BYTE_RADIX = 256.0;
const float STUDIO_HALF_MANTISSA = 1024.0;
const float STUDIO_HALF_BIAS = 15.0;
const float STUDIO_HALF_SUBNORMAL = -24.0;
const float STUDIO_MIN_MIP = 4.0;
const float STUDIO_MAX_MIP = 8.0;
const float STUDIO_MIN_TILE = 16.0;
const float STUDIO_FACE_ROW = 3.0;
const float STUDIO_TILE_STRIDE = 4.0;
const int STUDIO_ROUGHNESS_STOPS = 5;
const vec2 STUDIO_ROUGHNESS[STUDIO_ROUGHNESS_STOPS] = vec2[STUDIO_ROUGHNESS_STOPS](vec2(1.0, -2.0), vec2(0.8, -1.0), vec2(0.4, 2.0), vec2(0.305, 3.0), vec2(0.21, 4.0));
const float STUDIO_ROUGHNESS_SCALE = 1.16;
const vec4 STUDIO_DFG_LOW = vec4(-1.0, -0.0275, -0.572, 0.022);
const vec4 STUDIO_DFG_HIGH = vec4(1.0, 0.0425, 1.04, -0.04);
const float STUDIO_DFG_EXP = -9.28;
const vec2 STUDIO_DFG_SCALE = vec2(-1.04, 1.04);
const float STUDIO_FRESNEL_AVERAGE = 0.047619;

float studio_half(vec2 bytes) {
    float bits = bytes.x + bytes.y * STUDIO_BYTE_RADIX;
    float exponent = floor(bits / STUDIO_HALF_MANTISSA);
    float mantissa = bits - exponent * STUDIO_HALF_MANTISSA;
    return exponent == 0.0 ? mantissa * exp2(STUDIO_HALF_SUBNORMAL)
        : (1.0 + mantissa / STUDIO_HALF_MANTISSA) * exp2(exponent - STUDIO_HALF_BIAS);
}

vec3 studio_texel(ivec2 position) {
    ivec2 cell = clamp(position, ivec2(0), ivec2(STUDIO_SIZE) - 1);
    vec4 first = floor(texelFetch(u_studio_environment, ivec2(cell.x * 2, cell.y), 0) * STUDIO_BYTE_MAX + 0.5);
    vec4 second = floor(texelFetch(u_studio_environment, ivec2(cell.x * 2 + 1, cell.y), 0) * STUDIO_BYTE_MAX + 0.5);
    return vec3(studio_half(first.xy), studio_half(vec2(first.z, second.x)), studio_half(second.yz));
}

vec3 studio_bilinear(vec2 position) {
    vec2 point = position - 0.5;
    ivec2 cell = ivec2(floor(point));
    vec2 amount = fract(point);
    return mix(mix(studio_texel(cell), studio_texel(cell + ivec2(1, 0)), amount.x),
        mix(studio_texel(cell + ivec2(0, 1)), studio_texel(cell + ivec2(1, 1)), amount.x), amount.y);
}

vec3 studio_cube(vec3 direction, float mip) {
    vec3 size = abs(direction);
    float face;
    vec2 uv;
    if (size.x > size.z && size.x > size.y) {
        face = direction.x > 0.0 ? 0.0 : STUDIO_FACE_ROW;
        uv = vec2(direction.x > 0.0 ? direction.z : -direction.z, direction.y) / size.x;
    } else if (size.y >= size.x && size.y >= size.z) {
        face = direction.y > 0.0 ? 1.0 : STUDIO_FACE_ROW + 1.0;
        uv = vec2(-direction.x, direction.y > 0.0 ? -direction.z : direction.z) / size.y;
    } else {
        face = direction.z > 0.0 ? 2.0 : STUDIO_FACE_ROW + 2.0;
        uv = vec2(direction.z > 0.0 ? -direction.x : direction.x, direction.y) / size.z;
    }
    float filter_level = max(STUDIO_MIN_MIP - mip, 0.0);
    float face_size = exp2(max(mip, STUDIO_MIN_MIP));
    uv = (uv + 1.0) * 0.5 * (face_size - 2.0) + 1.0;
    if (face > 2.0) {
        uv.y += face_size;
        face -= STUDIO_FACE_ROW;
    }
    uv.x += face * face_size + filter_level * STUDIO_FACE_ROW * STUDIO_MIN_TILE;
    uv.y += STUDIO_TILE_STRIDE * (exp2(STUDIO_MAX_MIP) - face_size);
    return studio_bilinear(uv);
}

float studio_mip(float roughness) {
    for (int idx = 1; idx < STUDIO_ROUGHNESS_STOPS; ++idx) {
        vec2 upper = STUDIO_ROUGHNESS[idx - 1];
        vec2 lower = STUDIO_ROUGHNESS[idx];
        if (roughness >= lower.x) return mix(upper.y, lower.y, (upper.x - roughness) / (upper.x - lower.x));
    }
    return -2.0 * log2(STUDIO_ROUGHNESS_SCALE * roughness);
}

vec3 studio_radiance(vec3 direction, float roughness) {
    float mip = clamp(studio_mip(roughness), STUDIO_ROUGHNESS[0].y, STUDIO_MAX_MIP);
    float base = floor(mip);
    vec3 color = studio_cube(direction, base);
    return fract(mip) == 0.0 ? color : mix(color, studio_cube(direction, base + 1.0), fract(mip));
}

vec2 studio_dfg(float dot_view, float roughness) {
    vec4 response = roughness * STUDIO_DFG_LOW + STUDIO_DFG_HIGH;
    float grazing = min(response.x * response.x, exp2(STUDIO_DFG_EXP * dot_view)) * response.x + response.y;
    return STUDIO_DFG_SCALE * grazing + response.zw;
}

vec3 studio_reflection(vec3 normal, vec3 view, float roughness) {
    return studio_radiance(normalize(mix(reflect(-view, normal), normal, roughness * roughness)), roughness);
}

vec3 studio_indirect(vec3 normal, vec3 view, vec3 diffuse, vec3 specular, float roughness) {
    vec2 response = studio_dfg(clamp(dot(normal, view), 0.0, 1.0), roughness);
    vec3 single_scatter = specular * response.x + response.y;
    float missing = 1.0 - response.x - response.y;
    vec3 average = specular + (1.0 - specular) * STUDIO_FRESNEL_AVERAGE;
    vec3 multiple_scatter = single_scatter * average / (1.0 - missing * average) * missing;
    vec3 total = single_scatter + multiple_scatter;
    vec3 residual = diffuse * (1.0 - max(max(total.r, total.g), total.b));
    return studio_reflection(normal, view, roughness) * single_scatter + (multiple_scatter + residual) * studio_radiance(normal, 1.0);
}
const float WORLD_HEIGHT = 6.0;
const float WORLD_HALF_FOV = STUDIO_PI / 9.0;
const float WORLD_NEAR = 0.05;
const float WORLD_FAR = 100.0;
const float WORLD_EPSILON = 0.000001;
const float WORLD_EASE_POWER = 4.0;
const float WORLD_EASE_SCALE = 8.0;
const vec3 WORLD_LIGHT_POS[3] = vec3[3](vec3(-3.0, 5.0, 6.0), vec3(5.0, 0.0, 3.0), vec3(0.0, -4.0, 2.0));
const vec3 WORLD_LIGHT_COLOR[3] = vec3[3](vec3(1.0), vec3(0.462077, 0.597202, 1.0), vec3(1.0, 0.871367, 0.610496));
const float WORLD_LIGHT_POWER[3] = float[3](4.0, 3.0, 2.0);
const vec3 WORLD_SKY = vec3(0.863157, 0.887923, 1.0);
const vec3 WORLD_GROUND = vec3(0.015996, 0.014444, 0.023153);
const float WORLD_HEMISPHERE_POWER = 2.0;
const float WORLD_DIELECTRIC = 0.04;
const float WORLD_MIN_ROUGHNESS = 0.0525;
const float WORLD_EXPOSURE = 1.12 / 0.6;
const float WORLD_SRGB_CUTOFF = 0.04045;
const float WORLD_LINEAR_CUTOFF = 0.0031308;
const float WORLD_SRGB_SLOPE = 12.92;
const float WORLD_SRGB_SCALE = 1.055;
const float WORLD_SRGB_OFFSET = 0.055;
const float WORLD_SRGB_POWER = 2.4;
const vec2 WORLD_FRESNEL_EXP = vec2(-5.55473, -6.98316);
const mat3 WORLD_ACES_INPUT = mat3(0.59719, 0.07600, 0.02840, 0.35458, 0.90834, 0.13383, 0.04823, 0.01566, 0.83777);
const mat3 WORLD_ACES_OUTPUT = mat3(1.60475, -0.10208, -0.00327, -0.53108, 1.10813, -0.07276, -0.07367, -0.00605, 1.07602);
const vec2 WORLD_ACES_NUMERATOR = vec2(0.0245786, 0.000090537);
const vec3 WORLD_ACES_DENOMINATOR = vec3(0.983729, 0.4329510, 0.238081);

float world_ease(float t) {
    float p = clamp(t, 0.0, 1.0);
    return p < 0.5 ? WORLD_EASE_SCALE * pow(p, WORLD_EASE_POWER)
        : 1.0 - pow(-2.0 * p + 2.0, WORLD_EASE_POWER) * 0.5;
}

float world_bell(float t, vec3 interval) {
    return t < interval.y
        ? 1.0 - pow(1.0 - studio_span(t, interval.xy), WORLD_EASE_POWER)
        : 1.0 - world_ease(studio_span(t, interval.yz));
}

mat3 world_rotation(vec3 angle) {
    vec3 co = cos(angle);
    vec3 si = sin(angle);
    mat3 around_x = mat3(1.0, 0.0, 0.0, 0.0, co.x, si.x, 0.0, -si.x, co.x);
    mat3 around_y = mat3(co.y, 0.0, -si.y, 0.0, 1.0, 0.0, si.y, 0.0, co.y);
    mat3 around_z = mat3(co.z, si.z, 0.0, -si.z, co.z, 0.0, 0.0, 0.0, 1.0);
    return around_x * around_y * around_z;
}

vec3 world_ray(vec2 uv) {
    float distance = WORLD_HEIGHT * 0.5 / tan(WORLD_HALF_FOV);
    return normalize(vec3((uv.x - 0.5) * WORLD_HEIGHT * u_res.x / u_res.y, (0.5 - uv.y) * WORLD_HEIGHT, -distance));
}

vec4 world_box(vec3 origin, vec3 ray, vec3 half_size) {
    vec3 direction = mix(vec3(-1.0), vec3(1.0), greaterThanEqual(ray, vec3(0.0)));
    vec3 inverse = direction / max(abs(ray), vec3(WORLD_EPSILON));
    vec3 first = (-half_size - origin) * inverse;
    vec3 last = (half_size - origin) * inverse;
    vec3 near_face = min(first, last);
    vec3 far_face = max(first, last);
    float enter = max(max(near_face.x, near_face.y), near_face.z);
    float leave = min(min(far_face.x, far_face.y), far_face.z);
    if (leave < max(enter, WORLD_NEAR)) return vec4(0.0, 0.0, 0.0, WORLD_FAR);
    bool inside = enter < WORLD_NEAR;
    float distance = inside ? leave : enter;
    vec3 face = inside ? far_face : near_face;
    vec3 normal = vec3(0.0);
    if (face.x == distance) normal.x = direction.x;
    else if (face.y == distance) normal.y = direction.y;
    else normal.z = direction.z;
    return vec4(inside ? normal : -normal, distance);
}

float world_plane(vec3 origin, vec3 ray, vec2 size) {
    if (abs(ray.z) < WORLD_EPSILON) return WORLD_FAR;
    float distance = -origin.z / ray.z;
    vec2 p = origin.xy + ray.xy * distance;
    return distance >= WORLD_NEAR && all(lessThanEqual(abs(p), size * 0.5)) ? distance : WORLD_FAR;
}

vec3 world_linear(vec3 color) {
    return mix(pow((color + WORLD_SRGB_OFFSET) / WORLD_SRGB_SCALE, vec3(WORLD_SRGB_POWER)), color / WORLD_SRGB_SLOPE, lessThanEqual(color, vec3(WORLD_SRGB_CUTOFF)));
}

vec3 world_output(vec3 color) {
    vec3 mapped = WORLD_ACES_INPUT * (color * WORLD_EXPOSURE);
    vec3 numerator = mapped * (mapped + WORLD_ACES_NUMERATOR.x) - WORLD_ACES_NUMERATOR.y;
    vec3 denominator = mapped * (WORLD_ACES_DENOMINATOR.x * mapped + WORLD_ACES_DENOMINATOR.y) + WORLD_ACES_DENOMINATOR.z;
    mapped = clamp(WORLD_ACES_OUTPUT * (numerator / denominator), 0.0, 1.0);
    return mix(WORLD_SRGB_SCALE * pow(mapped, vec3(1.0 / WORLD_SRGB_POWER)) - WORLD_SRGB_OFFSET, mapped * WORLD_SRGB_SLOPE, lessThanEqual(mapped, vec3(WORLD_LINEAR_CUTOFF)));
}

vec3 world_light(vec3 normal, vec3 view, vec3 light, vec3 specular, float roughness) {
    vec3 half_direction = normalize(light + view);
    float dot_light = max(dot(normal, light), 0.0);
    float dot_view = max(dot(normal, view), 0.0);
    float dot_half = max(dot(normal, half_direction), 0.0);
    float dot_view_half = max(dot(view, half_direction), 0.0);
    float alpha = roughness * roughness;
    float alpha_squared = alpha * alpha;
    float fresnel = exp2((WORLD_FRESNEL_EXP.x * dot_view_half + WORLD_FRESNEL_EXP.y) * dot_view_half);
    float geometry_light = dot_view * sqrt(alpha_squared + (1.0 - alpha_squared) * dot_light * dot_light);
    float geometry_view = dot_light * sqrt(alpha_squared + (1.0 - alpha_squared) * dot_view * dot_view);
    float visibility = 0.5 / max(geometry_light + geometry_view, WORLD_EPSILON);
    float denominator = dot_half * dot_half * (alpha_squared - 1.0) + 1.0;
    float distribution = alpha_squared / (STUDIO_PI * denominator * denominator);
    return mix(specular, vec3(1.0), fresnel) * visibility * distribution;
}

vec3 world_material(vec3 normal, vec3 view, vec3 color, vec3 finish) {
    vec3 linear = world_linear(color);
    vec3 diffuse = linear * (1.0 - finish.y);
    vec3 specular = mix(vec3(WORLD_DIELECTRIC), linear, finish.y);
    float roughness = max(finish.x, WORLD_MIN_ROUGHNESS);
    vec3 irradiance = mix(WORLD_GROUND, WORLD_SKY, dot(normal, vec3(0.0, 1.0, 0.0)) * 0.5 + 0.5) * WORLD_HEMISPHERE_POWER;
    vec3 shaded = irradiance * diffuse / STUDIO_PI;
    vec3 coat = vec3(0.0);
    for (int idx = 0; idx < 3; ++idx) {
        vec3 light = normalize(WORLD_LIGHT_POS[idx]);
        float dot_light = max(dot(normal, light), 0.0);
        vec3 incident = WORLD_LIGHT_COLOR[idx] * WORLD_LIGHT_POWER[idx] * dot_light;
        shaded += incident * (diffuse / STUDIO_PI + world_light(normal, view, light, specular, roughness));
        coat += incident * world_light(normal, view, light, vec3(WORLD_DIELECTRIC), WORLD_MIN_ROUGHNESS);
    }
    shaded += studio_indirect(normal, view, diffuse, specular, roughness);
    float dot_view = max(dot(normal, view), 0.0);
    vec2 coat_response = studio_dfg(dot_view, WORLD_MIN_ROUGHNESS);
    coat += studio_reflection(normal, view, WORLD_MIN_ROUGHNESS) * (WORLD_DIELECTRIC * coat_response.x + coat_response.y);
    float coat_fresnel = mix(WORLD_DIELECTRIC, 1.0, exp2((WORLD_FRESNEL_EXP.x * dot_view + WORLD_FRESNEL_EXP.y) * dot_view));
    return world_output(shaded * (1.0 - finish.z * coat_fresnel) + coat * finish.z);
}
const float ARCADE_GAP = 5.0;
const vec3 ARCADE_CAMERA_SWAY = vec3(0.25, 1.7, -0.035);
const vec3 ARCADE_FLOOR_CENTER = vec3(0.0, -3.3, -10.0);
const vec3 ARCADE_FLOOR_SIZE = vec3(50.0, 0.25, 60.0);
const vec3 ARCADE_FLOOR_FINISH = vec3(0.23, 0.35, 0.0);
const vec3 ARCADE_COLUMN_FINISH = vec3(0.9, 0.0, 0.0);
const vec3 ARCADE_STONE_FINISH = vec3(0.8, 0.0, 0.0);
const int ARCADE_COLUMN_COUNT = 3;
const float ARCADE_COLUMN_START = 1.0;
const float ARCADE_COLUMN_SPACING = 1.5;
const float ARCADE_FRONT = 3.0;
const float ARCADE_CAPITAL_HEIGHT = 2.65;
const vec3 ARCADE_COLUMN_SIZE = vec3(0.7, 12.0, 1.8);
const vec3 ARCADE_BASE_SIZE = vec3(1.1, 0.5, 2.1);
const vec3 ARCADE_CAPITAL_SIZE = vec3(1.1, 0.4, 2.1);
const vec3 ARCADE_CORNICE_CENTER = vec3(2.5, 5.0, 3.0);
const vec3 ARCADE_CORNICE_SIZE = vec3(5.0, 4.0, 2.2);
const int ARCADE_DENTIL_COUNT = 12;
const float ARCADE_DENTIL_SPACING = 0.3;
const vec2 ARCADE_DENTIL_CENTER = vec2(3.3, 4.2);
const vec3 ARCADE_DENTIL_SIZE = vec3(0.12, 0.6, 0.2);
const int ARCADE_SURFACE_FLOOR = 0;
const int ARCADE_SURFACE_COLUMN = 1;
const int ARCADE_SURFACE_STONE = 2;

struct ArcadeHit {
    float distance;
    vec3 normal;
    int surface;
};

void arcade_box(vec3 origin, vec3 ray, vec3 size, int surface, inout ArcadeHit nearest) {
    vec4 hit = world_box(origin, ray, size * 0.5);
    if (hit.w >= nearest.distance) return;
    nearest = ArcadeHit(hit.w, hit.xyz, surface);
}

void main() {
    float t = u_progress;
    if (t <= 0.0) {
        frag = texture(u_tex_old, v_uv);
        return;
    }
    if (t >= 1.0) {
        frag = texture(u_tex_new, v_uv);
        return;
    }
    float width = WORLD_HEIGHT * u_res.x / u_res.y;
    float distance = width + ARCADE_GAP;
    float progress = world_ease(t);
    float swoop = sin(progress * STUDIO_PI);
    vec3 origin = vec3(distance * progress, swoop * ARCADE_CAMERA_SWAY.x, WORLD_HEIGHT * 0.5 / tan(WORLD_HALF_FOV) - swoop * ARCADE_CAMERA_SWAY.y);
    vec3 ray = world_rotation(vec3(0.0, 0.0, sin(progress * STUDIO_PI * 2.0) * ARCADE_CAMERA_SWAY.z)) * world_ray(v_uv);
    vec2 photo_size = vec2(width, WORLD_HEIGHT);
    float photo_a = world_plane(origin, ray, photo_size);
    float photo_b = world_plane(origin - vec3(distance, 0.0, 0.0), ray, photo_size);
    float photo = min(photo_a, photo_b);
    ArcadeHit nearest = ArcadeHit(photo, vec3(0.0), -1);
    arcade_box(origin - ARCADE_FLOOR_CENTER, ray, ARCADE_FLOOR_SIZE, ARCADE_SURFACE_FLOOR, nearest);
    for (int idx = 0; idx < ARCADE_COLUMN_COUNT; ++idx) {
        float x = width * 0.5 + ARCADE_COLUMN_START + float(idx) * ARCADE_COLUMN_SPACING;
        arcade_box(origin - vec3(x, 0.0, ARCADE_FRONT), ray, ARCADE_COLUMN_SIZE, ARCADE_SURFACE_COLUMN, nearest);
        arcade_box(origin - vec3(x, -ARCADE_CAPITAL_HEIGHT, ARCADE_FRONT), ray, ARCADE_BASE_SIZE, ARCADE_SURFACE_STONE, nearest);
        arcade_box(origin - vec3(x, ARCADE_CAPITAL_HEIGHT, ARCADE_FRONT), ray, ARCADE_CAPITAL_SIZE, ARCADE_SURFACE_STONE, nearest);
    }
    vec3 cornice = ARCADE_CORNICE_CENTER + vec3(width * 0.5, 0.0, 0.0);
    arcade_box(origin - cornice, ray, ARCADE_CORNICE_SIZE, ARCADE_SURFACE_COLUMN, nearest);
    for (int idx = 0; idx < ARCADE_DENTIL_COUNT; ++idx) {
        float x = cornice.x + (float(idx) - float(ARCADE_DENTIL_COUNT - 1) * 0.5) * ARCADE_DENTIL_SPACING;
        arcade_box(origin - vec3(x, ARCADE_DENTIL_CENTER), ray, ARCADE_DENTIL_SIZE, ARCADE_SURFACE_STONE, nearest);
    }
    vec3 color = u_studio_surface;
    if (nearest.surface >= 0) {
        vec3 pigment = nearest.surface == ARCADE_SURFACE_FLOOR ? u_studio_surface_variant
            : nearest.surface == ARCADE_SURFACE_COLUMN ? u_studio_primary_container : u_studio_secondary_container;
        vec3 finish = nearest.surface == ARCADE_SURFACE_FLOOR ? ARCADE_FLOOR_FINISH
            : nearest.surface == ARCADE_SURFACE_COLUMN ? ARCADE_COLUMN_FINISH : ARCADE_STONE_FINISH;
        color = world_material(nearest.normal, -ray, pigment, finish);
    } else if (photo < WORLD_FAR) {
        vec2 hit = origin.xy + ray.xy * photo;
        bool incoming = photo_b < photo_a;
        if (incoming) hit.x -= distance;
        vec2 uv = vec2(hit.x / width + 0.5, 0.5 - hit.y / WORLD_HEIGHT);
        color = incoming ? texture(u_tex_new, uv).rgb : texture(u_tex_old, uv).rgb;
    }
    frag = vec4(color, 1.0);
}
