#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 area;
    float k;
    float invRadius;
    vec4 outer;
    vec4 inner;
    vec4 color;
    vec4 attach;

    vec4 g0; vec4 p0; vec4 i0; vec4 s0; vec4 r0;
    vec4 g1; vec4 p1; vec4 i1; vec4 s1; vec4 r1;
    vec4 g2; vec4 p2; vec4 i2; vec4 s2; vec4 r2;
    vec4 g3; vec4 p3; vec4 i3; vec4 s3; vec4 r3;
    vec4 g4; vec4 p4; vec4 i4; vec4 s4; vec4 r4;
    vec4 g5; vec4 p5; vec4 i5; vec4 s5; vec4 r5;
    vec4 g6; vec4 p6; vec4 i6; vec4 s6; vec4 r6;
    vec4 g7; vec4 p7; vec4 i7; vec4 s7; vec4 r7;
};

float sdRoundedBox(vec2 p, vec2 center, vec2 halfSize, float radius) {
    vec2 d = abs(p - center) - halfSize + vec2(radius);
    return length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - radius;
}

float sdRoundedBox4(vec2 p, vec2 center, vec2 halfSize, vec4 r) {
    p -= center;
    r.xy = (p.x > 0.0) ? r.xy : r.wz;
    r.x  = (p.y > 0.0) ? r.y : r.x;
    vec2 q = abs(p) - halfSize + r.x;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r.x;
}

float sdBox(vec2 p, vec2 center, vec2 halfSize) {
    vec2 d = abs(p - center) - halfSize;
    return length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0);
}

float smin(float a, float b, float k) {
    return max(k, min(a, b)) - length(max(vec2(k) - vec2(a, b), vec2(0.0)));
}

float smaxSharpA(float a, float b, float k) {
    float sm = min(-k, max(a, b)) + length(max(vec2(a, b) + vec2(k), vec2(0.0)));
    float blend = (sm - max(a, b)) * smoothstep(0.0, k * 0.5, -a);
    return max(a, b) + blend;
}

float rectSdf(vec2 pixel, vec4 rect, vec4 props, vec4 invDm, vec4 sh, vec4 radii) {
    if (rect.z <= 0.0 || rect.w <= 0.0) return 1e10;
    vec2 center = rect.xy + props.yz;

    vec2 extent = sh.xy + vec2(k * 1.5);
    if (abs(pixel.x - center.x) > extent.x || abs(pixel.y - center.y) > extent.y) return 1e10;

    mat2 invDeform = mat2(invDm.xy, invDm.zw);
    vec2 transformedPixel = center + invDeform * (pixel - center);
    float d = sdRoundedBox4(transformedPixel, center, rect.zw, radii);
    d *= max(props.w, 0.01);

    vec2 screenHalf = sh.xy;
    float distY0 = (center.y + screenHalf.y) - (inner.y - inner.w);
    float distY1 = (inner.y + inner.w) - (center.y - screenHalf.y);
    float distX0 = (center.x + screenHalf.x) - (inner.x - inner.z);
    float distX1 = (inner.x + inner.z) - (center.x - screenHalf.x);
    float yProx = 1.0 - min(smoothstep(0.0, k, distY0), smoothstep(0.0, k, distY1));
    float xProx = 1.0 - min(smoothstep(0.0, k, distX0), smoothstep(0.0, k, distX1));

    vec2 q = abs(pixel - center) - screenHalf;
    vec2 qp = max(q, vec2(0.0));
    float cornerLen = length(qp);
    float gradX = qp.x / max(cornerLen, 0.001);
    float gradY = qp.y / max(cornerLen, 0.001);
    float faceY = smoothstep(-4.0, 4.0, q.y - q.x);
    float faceX = 1.0 - faceY;
    float t = smoothstep(0.0, 2.0, cornerLen);
    float xWeight = mix(faceX, gradX, t);
    float yWeight = mix(faceY, gradY, t);

    if (props.x > 0.5 && props.x < 1.5) d *= 1.0 + (xProx * xWeight + yProx * yWeight) * 3.0;
    return d;
}

float sinkOf(vec2 pixel, vec4 rect, vec4 props, vec4 sh) {
    if (rect.z <= 0.0 || rect.w <= 0.0 || props.x < 0.5) return 0.0;
    float innerTop = inner.y - inner.w, innerBot = inner.y + inner.w;
    float innerLeft = inner.x - inner.z, innerRight = inner.x + inner.z;
    float outerTop = outer.y - outer.w, outerBot = outer.y + outer.w;
    float outerLeft = outer.x - outer.z, outerRight = outer.x + outer.z;

    vec2 ctr = rect.xy + props.yz;
    float preOff = k * (2.0 - sqrt(2.0)) * 0.5;
    float topPen = clamp(innerTop - (ctr.y + sh.y) - preOff, 0.0, innerTop - outerTop);
    float botPen = clamp((ctr.y - sh.y) - innerBot - preOff, 0.0, outerBot - innerBot);
    float leftPen = clamp(innerLeft - (ctr.x + sh.x) - preOff, 0.0, innerLeft - outerLeft);
    float rightPen = clamp((ctr.x - sh.x) - innerRight - preOff, 0.0, outerRight - innerRight);

    float hLat = max(abs(pixel.x - ctr.x) - sh.x, 0.0);
    float vLat = max(abs(pixel.y - ctr.y) - sh.y, 0.0);
    float topZone = 1.0 - smoothstep(innerTop, innerTop + k, pixel.y);
    float botZone = smoothstep(innerBot - k, innerBot, pixel.y);
    float leftZone = 1.0 - smoothstep(innerLeft, innerLeft + k, pixel.x);
    float rightZone = smoothstep(innerRight - k, innerRight, pixel.x);

    float s = k * 2.0;
    return max(
        max(topPen * smoothstep(s, 0.0, hLat) * topZone, botPen * smoothstep(s, 0.0, hLat) * botZone),
        max(leftPen * smoothstep(s, 0.0, vLat) * leftZone, rightPen * smoothstep(s, 0.0, vLat) * rightZone));
}

void main() {
    vec2 pixel = qt_TexCoord0 * area;

    float d0 = rectSdf(pixel, g0, p0, i0, s0, r0);
    float d1 = rectSdf(pixel, g1, p1, i1, s1, r1);
    float d2 = rectSdf(pixel, g2, p2, i2, s2, r2);
    float d3 = rectSdf(pixel, g3, p3, i3, s3, r3);
    float d4 = rectSdf(pixel, g4, p4, i4, s4, r4);
    float d5 = rectSdf(pixel, g5, p5, i5, s5, r5);
    float d6 = rectSdf(pixel, g6, p6, i6, s6, r6);
    float d7 = rectSdf(pixel, g7, p7, i7, s7, r7);

    float melted = 1e10, hard = 1e10;
    bool anyIsland = g0.z > 0.0 || g1.z > 0.0 || g2.z > 0.0;
    float dGroup = min(d0, min(d1, d2));
    float meltG = g0.z > 0.0 ? p0.x : g1.z > 0.0 ? p1.x : p2.x;
    if (attach.x > 0.5) dGroup = smin(dGroup, d5, k); else if (p5.x > 0.5) melted = min(melted, d5); else hard = min(hard, d5);
    if (attach.y > 0.5) dGroup = smin(dGroup, d6, k); else if (p6.x > 0.5) melted = min(melted, d6); else hard = min(hard, d6);
    if (attach.z > 0.5) dGroup = smin(dGroup, d7, k); else if (p7.x > 0.5) melted = min(melted, d7); else hard = min(hard, d7);
    if (anyIsland) { if (meltG > 0.5) melted = min(melted, dGroup); else hard = min(hard, dGroup); }
    if (p3.x > 0.5) melted = min(melted, d3); else hard = min(hard, d3);
    if (p4.x > 0.5) melted = min(melted, d4); else hard = min(hard, d4);

    float dOuter = sdBox(pixel, outer.xy, outer.zw) - 1.0;
    float dInner = sdRoundedBox(pixel, inner.xy, inner.zw, invRadius);
    float sinkValue = max(max(max(sinkOf(pixel, g0, p0, s0), sinkOf(pixel, g1, p1, s1)),
                              max(sinkOf(pixel, g2, p2, s2), sinkOf(pixel, g3, p3, s3))),
                          max(max(sinkOf(pixel, g4, p4, s4), sinkOf(pixel, g5, p5, s5)),
                              max(sinkOf(pixel, g6, p6, s6), sinkOf(pixel, g7, p7, s7))));
    dInner -= sinkValue;

    float innerTop = inner.y - inner.w, innerBot = inner.y + inner.w;
    float innerLeft = inner.x - inner.z, innerRight = inner.x + inner.z;
    float outerTop = outer.y - outer.w, outerBot = outer.y + outer.w;
    float outerLeft = outer.x - outer.z, outerRight = outer.x + outer.z;
    float minThick = min(min(innerTop - outerTop, outerBot - innerBot), min(innerLeft - outerLeft, outerRight - innerRight));
    float kFrame = clamp(min(k, minThick - 1.0), 1.0, k);
    float dFrame = smaxSharpA(dOuter, -dInner, kFrame);

    float merged = min(smin(melted, dFrame, k), hard);

    float fw = min(fwidth(merged), 2.0);
    float alpha = 1.0 - smoothstep(-fw, fw, merged);
    fragColor = vec4(color.rgb * alpha, alpha) * color.a * qt_Opacity;
}
