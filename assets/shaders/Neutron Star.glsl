#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Smooth HSV Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Morphing Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Inversion 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n72_scale = 2e0;
const float u_n72_strength = 2e0;
const float u_n72_speed = 2.4642859e0;
const float u_n72_mode = 0e0;
const float u_n129_radius = 9.703869e-1;
const float u_n129_center_x = 0e0;
const float u_n129_center_y = 0e0;
const float u_n129_center_z = 0e0;
const float u_n129_minimum_radius = 8.810119e-2;

float maker_twisted_ring(vec3 p,float radius,float w,float h,float twists,float fold){
 vec2 q=vec2(length(p.xz)-radius,p.y);float a=atan(p.x,p.z)*twists;
 mat2 r=mat2(cos(a),sin(a),-sin(a),cos(a));q=r*q;q.y=abs(q.y)-fold;
 vec2 d=abs(q)-vec2(w,h);return length(max(d,0.0))+min(max(d.x,d.y),0.0);
}
float maker_sequential_morph(float a,float b,float c,float d,float time,float hold){
 float t=mod(time,4.0);float f=clamp((fract(t)-hold)/max(1.0-hold,0.001),0.0,1.0);f=f*f*(3.0-2.0*f);
 return t<1.0?mix(a,b,f):t<2.0?mix(b,c,f):t<3.0?mix(c,d,f):mix(d,a,f);
}
vec3 maker_rotate_3d(vec3 p,float xy,float yz,float xz){
 mat2 a=mat2(cos(xy),sin(xy),-sin(xy),cos(xy));
 mat2 b=mat2(cos(yz),sin(yz),-sin(yz),cos(yz));
 mat2 c=mat2(cos(xz),sin(xz),-sin(xz),cos(xz));
 p.xy=a*p.xy;p.yz=b*p.yz;p.xz=c*p.xz;return p;
}
vec3 maker_smooth_hsv_color(float hue,float saturation,float value){
    float h=fract(hue)*6.0;
    vec3 phase=mod(vec3(h,h+4.0,h+2.0),6.0);
    vec3 rgb=clamp(2.0-abs(phase-3.0),0.0,1.0);
    rgb=rgb*rgb*(3.0-2.0*rgb);
    return clamp(value,0.0,1.0)*mix(vec3(1.0),rgb,clamp(saturation,0.0,1.0));
}
float maker_morph_hash(vec3 p) {
    return fract(sin(dot(p, vec3(41.37, 89.13, 157.61))) * 24634.6345);
}
float maker_morph_noise(vec3 p) {
    vec3 cell = floor(p);
    vec3 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    float result = 0.0;
    for (int z = 0; z < 2; ++z) {
        for (int y = 0; y < 2; ++y) {
            for (int x = 0; x < 2; ++x) {
                vec3 corner = vec3(float(x), float(y), float(z));
                vec3 w = mix(vec3(1.0) - f, f, corner);
                result += maker_morph_hash(cell + corner) * w.x * w.y * w.z;
            }
        }
    }
    return result;
}
float maker_morph_field(vec3 position, float scale, float strength, float speed, float mode) {
    float t = u_time * speed;
    float a = 0.25 * t;
    float c = cos(a);
    float s = sin(a);
    vec3 p = position;
    p.xy = vec2(c * p.x - s * p.y, s * p.x + c * p.y);
    float f = max(scale, 0.001);
    float noisePart = maker_morph_noise(p * f + vec3(0.0, 0.0, 0.35 * t)) - 0.5;
    float wave = sin(f * p.x + t) * cos(0.8 * f * p.y - 0.7 * t);
    float layered = sin(1.7 * f * p.z - 0.45 * t) * cos(1.3 * f * p.x + t);
    return strength * (0.65 * noisePart + 0.25 * wave + step(0.5, mode) * 0.15 * layered);
}
float maker_morph_field(vec3 position, float scale, float strength, float speed) {
    return maker_morph_field(position, scale, strength, speed, 0.0);
}

// Screenshaver Maker export watermark
// Original SVG geometry, expressed in its 1024-unit coordinate system.
vec3 maker_wm_logo(vec2 p) {
    if (p.x<16.0 || p.y<16.0 || p.x>=1008.0 || p.y>=1008.0) return vec3(0.0);
    float s=p.x+p.y;
    float d=p.x-p.y;
    if ((s>=910.0 && s<=1122.0) || (s>=1008.0 && d>=28.0 && d<=222.0)) return vec3(0.0);
    float t=(p.y-16.0)/992.0;
    vec3 a=vec3(255.0,0.0,0.0), b=vec3(255.0,106.0,0.0), c=vec3(255.0,242.0,0.0);
    vec3 e=vec3(69.0,224.0,0.0), f=vec3(0.0,184.0,120.0), g=vec3(0.0,76.0,255.0);
    if(t<0.18) return mix(a,b,t/0.18)/255.0;
    if(t<0.42) return mix(b,c,(t-0.18)/0.24)/255.0;
    if(t<0.67) return mix(c,e,(t-0.42)/0.25)/255.0;
    if(t<0.84) return mix(e,f,(t-0.67)/0.17)/255.0;
    return mix(f,g,(t-0.84)/0.16)/255.0;
}
vec3 maker_wm_composite(vec3 base,vec2 pixel) {
    vec2 res=max(u_resolution,vec2(1.0));
    float shortSide=min(res.x,res.y);
    // Fixed pixel dimensions, reduced only to fit exceptionally tiny viewports.
    float margin=min(4.0,shortSide*0.125);
    float size=min(32.0,shortSide-2.0*margin);
    vec2 origin=vec2(res.x-margin-size,res.y-margin-size);
    vec2 local=(pixel-origin)/size;
    if(all(greaterThanEqual(local,vec2(0.0))) && all(lessThan(local,vec2(1.0)))) {
        return maker_wm_logo(vec2(local.x,1.0-local.y)*1024.0);
    }
    return base;
}
void main(){
  vec2 maker_uv=(gl_FragCoord.xy-u_viewport_origin-0.5*u_resolution)/max(u_resolution.y,1.0);
  vec3 v129_p0=(vec3(u_n129_center_x,u_n129_center_y,u_n129_center_z) + (max(u_n129_radius,0.001)*max(u_n129_radius,0.001)) * ((vec3(maker_uv,0.0))-vec3(u_n129_center_x,u_n129_center_y,u_n129_center_z)) / max(dot(((vec3(maker_uv,0.0))-vec3(u_n129_center_x,u_n129_center_y,u_n129_center_z)),((vec3(maker_uv,0.0))-vec3(u_n129_center_x,u_n129_center_y,u_n129_center_z))),max(u_n129_minimum_radius,0.001)*max(u_n129_minimum_radius,0.001)));
  float v72_p0=maker_morph_field(v129_p0,u_n72_scale,u_n72_strength,u_n72_speed,u_n72_mode);
  vec3 v22_p0=maker_smooth_hsv_color(maker_uv.x,1.0,v72_p0);
  fragColor=vec4(clamp(v22_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
