// ISF's browser target uses GLSL ES 1.00. Define the missing overloads
// before the module helpers so every emitted graph uses the same formulas.
#if __VERSION__ < 130
float maker_isf_round(float x) { return sign(x) * floor(abs(x) + 0.5); }
vec2 maker_isf_round(vec2 x) { return sign(x) * floor(abs(x) + 0.5); }
vec3 maker_isf_round(vec3 x) { return sign(x) * floor(abs(x) + 0.5); }
vec4 maker_isf_round(vec4 x) { return sign(x) * floor(abs(x) + 0.5); }

mat2 maker_isf_transpose(mat2 m) {
    return mat2(m[0].x, m[1].x, m[0].y, m[1].y);
}
mat3 maker_isf_transpose(mat3 m) {
    return mat3(m[0].x, m[1].x, m[2].x,
                m[0].y, m[1].y, m[2].y,
                m[0].z, m[1].z, m[2].z);
}
mat4 maker_isf_transpose(mat4 m) {
    return mat4(m[0].x, m[1].x, m[2].x, m[3].x,
                m[0].y, m[1].y, m[2].y, m[3].y,
                m[0].z, m[1].z, m[2].z, m[3].z,
                m[0].w, m[1].w, m[2].w, m[3].w);
}
mat3 maker_isf_inverse(mat3 m) {
    vec3 a = cross(m[1], m[2]);
    vec3 b = cross(m[2], m[0]);
    vec3 c = cross(m[0], m[1]);
    return maker_isf_transpose(mat3(a, b, c)) / dot(m[0], a);
}

float maker_isf_sinh(float x) {
    float e = exp(abs(x));
    return sign(x) * 0.5 * (e - 1.0 / e);
}
float maker_isf_cosh(float x) {
    float e = exp(abs(x));
    return 0.5 * (e + 1.0 / e);
}
float maker_isf_tanh(float x) {
    float e = exp(-2.0 * abs(x));
    return sign(x) * (1.0 - e) / (1.0 + e);
}
vec2 maker_isf_tanh(vec2 x) {
    vec2 e = exp(-2.0 * abs(x));
    return sign(x) * (1.0 - e) / (1.0 + e);
}
vec3 maker_isf_tanh(vec3 x) {
    vec3 e = exp(-2.0 * abs(x));
    return sign(x) * (1.0 - e) / (1.0 + e);
}
vec4 maker_isf_tanh(vec4 x) {
    vec4 e = exp(-2.0 * abs(x));
    return sign(x) * (1.0 - e) / (1.0 + e);
}
float maker_isf_asinh(float x) {
    float a = abs(x);
    return sign(x) * log(a + sqrt(a * a + 1.0));
}
float maker_isf_acosh(float x) {
    return log(x + sqrt((x - 1.0) * (x + 1.0)));
}

float maker_isf_mix(float a, float b, float t) { return mix(a, b, t); }
vec2 maker_isf_mix(vec2 a, vec2 b, float t) { return mix(a, b, t); }
vec3 maker_isf_mix(vec3 a, vec3 b, float t) { return mix(a, b, t); }
vec4 maker_isf_mix(vec4 a, vec4 b, float t) { return mix(a, b, t); }
vec2 maker_isf_mix(vec2 a, vec2 b, vec2 t) { return mix(a, b, t); }
vec3 maker_isf_mix(vec3 a, vec3 b, vec3 t) { return mix(a, b, t); }
vec4 maker_isf_mix(vec4 a, vec4 b, vec4 t) { return mix(a, b, t); }
float maker_isf_mix(float a, float b, bool t) { return t ? b : a; }
vec2 maker_isf_mix(vec2 a, vec2 b, bvec2 t) {
    return vec2(t.x ? b.x : a.x, t.y ? b.y : a.y);
}
vec3 maker_isf_mix(vec3 a, vec3 b, bvec3 t) {
    return vec3(maker_isf_mix(a.xy, b.xy, t.xy), t.z ? b.z : a.z);
}
vec4 maker_isf_mix(vec4 a, vec4 b, bvec4 t) {
    return vec4(maker_isf_mix(a.xy, b.xy, t.xy), maker_isf_mix(a.zw, b.zw, t.zw));
}

int maker_isf_abs(int x) { return x < 0 ? -x : x; }
float maker_isf_abs(float x) { return abs(x); }
vec2 maker_isf_abs(vec2 x) { return abs(x); }
ivec2 maker_isf_abs(ivec2 x) { return ivec2(maker_isf_abs(x.x), maker_isf_abs(x.y)); }
vec3 maker_isf_abs(vec3 x) { return abs(x); }
ivec3 maker_isf_abs(ivec3 x) { return ivec3(maker_isf_abs(x.x), maker_isf_abs(x.y), maker_isf_abs(x.z)); }
vec4 maker_isf_abs(vec4 x) { return abs(x); }
ivec4 maker_isf_abs(ivec4 x) { return ivec4(maker_isf_abs(x.x), maker_isf_abs(x.y), maker_isf_abs(x.z), maker_isf_abs(x.w)); }

int maker_isf_min(int x, int y) { return x < y ? x : y; }
float maker_isf_min(float x, float y) { return min(x, y); }
vec2 maker_isf_min(vec2 x, vec2 y) { return min(x, y); }
vec2 maker_isf_min(vec2 x, float y) { return min(x, y); }
ivec2 maker_isf_min(ivec2 x, ivec2 y) { return ivec2(maker_isf_min(x.x, y.x), maker_isf_min(x.y, y.y)); }
ivec2 maker_isf_min(ivec2 x, int y) { return ivec2(maker_isf_min(x.x, y), maker_isf_min(x.y, y)); }
vec3 maker_isf_min(vec3 x, vec3 y) { return min(x, y); }
vec3 maker_isf_min(vec3 x, float y) { return min(x, y); }
ivec3 maker_isf_min(ivec3 x, ivec3 y) { return ivec3(maker_isf_min(x.x, y.x), maker_isf_min(x.y, y.y), maker_isf_min(x.z, y.z)); }
ivec3 maker_isf_min(ivec3 x, int y) { return ivec3(maker_isf_min(x.x, y), maker_isf_min(x.y, y), maker_isf_min(x.z, y)); }
vec4 maker_isf_min(vec4 x, vec4 y) { return min(x, y); }
vec4 maker_isf_min(vec4 x, float y) { return min(x, y); }
ivec4 maker_isf_min(ivec4 x, ivec4 y) { return ivec4(maker_isf_min(x.x, y.x), maker_isf_min(x.y, y.y), maker_isf_min(x.z, y.z), maker_isf_min(x.w, y.w)); }
ivec4 maker_isf_min(ivec4 x, int y) { return ivec4(maker_isf_min(x.x, y), maker_isf_min(x.y, y), maker_isf_min(x.z, y), maker_isf_min(x.w, y)); }

int maker_isf_max(int x, int y) { return x > y ? x : y; }
float maker_isf_max(float x, float y) { return max(x, y); }
vec2 maker_isf_max(vec2 x, vec2 y) { return max(x, y); }
vec2 maker_isf_max(vec2 x, float y) { return max(x, y); }
ivec2 maker_isf_max(ivec2 x, ivec2 y) { return ivec2(maker_isf_max(x.x, y.x), maker_isf_max(x.y, y.y)); }
ivec2 maker_isf_max(ivec2 x, int y) { return ivec2(maker_isf_max(x.x, y), maker_isf_max(x.y, y)); }
vec3 maker_isf_max(vec3 x, vec3 y) { return max(x, y); }
vec3 maker_isf_max(vec3 x, float y) { return max(x, y); }
ivec3 maker_isf_max(ivec3 x, ivec3 y) { return ivec3(maker_isf_max(x.x, y.x), maker_isf_max(x.y, y.y), maker_isf_max(x.z, y.z)); }
ivec3 maker_isf_max(ivec3 x, int y) { return ivec3(maker_isf_max(x.x, y), maker_isf_max(x.y, y), maker_isf_max(x.z, y)); }
vec4 maker_isf_max(vec4 x, vec4 y) { return max(x, y); }
vec4 maker_isf_max(vec4 x, float y) { return max(x, y); }
ivec4 maker_isf_max(ivec4 x, ivec4 y) { return ivec4(maker_isf_max(x.x, y.x), maker_isf_max(x.y, y.y), maker_isf_max(x.z, y.z), maker_isf_max(x.w, y.w)); }
ivec4 maker_isf_max(ivec4 x, int y) { return ivec4(maker_isf_max(x.x, y), maker_isf_max(x.y, y), maker_isf_max(x.z, y), maker_isf_max(x.w, y)); }

int maker_isf_clamp(int x, int y, int z) { return maker_isf_min(maker_isf_max(x, y), z); }
float maker_isf_clamp(float x, float y, float z) { return clamp(x, y, z); }
vec2 maker_isf_clamp(vec2 x, vec2 y, vec2 z) { return clamp(x, y, z); }
vec2 maker_isf_clamp(vec2 x, float y, float z) { return clamp(x, y, z); }
ivec2 maker_isf_clamp(ivec2 x, ivec2 y, ivec2 z) { return ivec2(maker_isf_clamp(x.x, y.x, z.x), maker_isf_clamp(x.y, y.y, z.y)); }
ivec2 maker_isf_clamp(ivec2 x, int y, int z) { return ivec2(maker_isf_clamp(x.x, y, z), maker_isf_clamp(x.y, y, z)); }
vec3 maker_isf_clamp(vec3 x, vec3 y, vec3 z) { return clamp(x, y, z); }
vec3 maker_isf_clamp(vec3 x, float y, float z) { return clamp(x, y, z); }
ivec3 maker_isf_clamp(ivec3 x, ivec3 y, ivec3 z) { return ivec3(maker_isf_clamp(x.x, y.x, z.x), maker_isf_clamp(x.y, y.y, z.y), maker_isf_clamp(x.z, y.z, z.z)); }
ivec3 maker_isf_clamp(ivec3 x, int y, int z) { return ivec3(maker_isf_clamp(x.x, y, z), maker_isf_clamp(x.y, y, z), maker_isf_clamp(x.z, y, z)); }
vec4 maker_isf_clamp(vec4 x, vec4 y, vec4 z) { return clamp(x, y, z); }
vec4 maker_isf_clamp(vec4 x, float y, float z) { return clamp(x, y, z); }
ivec4 maker_isf_clamp(ivec4 x, ivec4 y, ivec4 z) { return ivec4(maker_isf_clamp(x.x, y.x, z.x), maker_isf_clamp(x.y, y.y, z.y), maker_isf_clamp(x.z, y.z, z.z), maker_isf_clamp(x.w, y.w, z.w)); }
ivec4 maker_isf_clamp(ivec4 x, int y, int z) { return ivec4(maker_isf_clamp(x.x, y, z), maker_isf_clamp(x.y, y, z), maker_isf_clamp(x.z, y, z), maker_isf_clamp(x.w, y, z)); }

#define abs maker_isf_abs
#define min maker_isf_min
#define max maker_isf_max
#define clamp maker_isf_clamp
#define round maker_isf_round
#define transpose maker_isf_transpose
#define inverse maker_isf_inverse
#define sinh maker_isf_sinh
#define cosh maker_isf_cosh
#define tanh maker_isf_tanh
#define asinh maker_isf_asinh
#define acosh maker_isf_acosh
#define mix maker_isf_mix
#endif
