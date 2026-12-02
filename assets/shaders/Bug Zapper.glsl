#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Vector Wrap 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Adaptive Procedural Ray Traversal — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Morphing Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n61_period_x = 1e0;
const float u_n61_period_y = 1e0;
const float u_n61_period_z = 1e0;
const float u_n61_range = 3e0;
const float u_n61_wrap_axes = 7e0;
const float u_n74_max_distance = 1.2e1;
const float u_n74_min_step = 2.5e-2;
const float u_n74_max_step = 2.5e-1;
const float u_n74_response_sharpness = 4e0;
const float u_n74_opacity_gain = 1e0;
const float u_n74_adaptivity = 7.5e-1;
const float u_n74_max_steps = 6.4e1;
const float u_n96_scale = 2e0;
const float u_n96_strength = 7e-1;
const float u_n96_speed = 5e-1;
const float u_n96_mode = 0e0;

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
vec3 maker_periodic_vector_period(vec3 p){return max(abs(p),vec3(0.001));}
vec3 maker_periodic_vector_cell(vec3 v,vec3 p){return floor(v/maker_periodic_vector_period(p));}
vec3 maker_periodic_vector_wrap(vec3 v,vec3 p,float mode){
 p=maker_periodic_vector_period(p);
 vec3 f=fract(v/p);
 if(mode<0.5)return f*p;
 if(mode<1.5)return (f-0.5)*p;
 if(mode<2.5)return f;
 return 2.0*f-1.0;
}
bvec3 maker_periodic_wrap_axes(float axes){
 int m=int(clamp(floor(axes+0.5),0.0,7.0));
 return bvec3(m==1||m==4||m==5||m==7,m==2||m==4||m==6||m==7,m==3||m==5||m==6||m==7);
}
vec3 maker_periodic_wrap_selected(vec3 v,vec3 p,float mode,float axes){
 return mix(v,maker_periodic_vector_wrap(v,p,mode),maker_periodic_wrap_axes(axes));
}
vec3 maker_periodic_cell_selected(vec3 v,vec3 p,float axes){
 return mix(vec3(0.0),maker_periodic_vector_cell(v,p),maker_periodic_wrap_axes(axes));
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
float maker_callable_96_0(vec3 maker_position);
float maker_callable_96_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_morph_field(maker_position,u_n96_scale,u_n96_strength,u_n96_speed,u_n96_mode);}

void maker_adaptive_traverse_74(vec3 origin,vec3 direction,out float intensity,out float travelled,out vec3 endPosition,out float transmission){
 intensity=0.0;travelled=0.0;endPosition=origin;transmission=1.0;
 float dirLen=length(direction);
 if(dirLen<1e-8)return;
 vec3 ray=direction/dirLen;
 float extent=max(u_n74_max_distance,0.0);
 float low=max(u_n74_min_step,0.0001);
 float high=max(u_n74_max_step,low);
 float adapt=clamp(u_n74_adaptivity,0.0,1.0);
 int limit=int(clamp(floor(u_n74_max_steps+0.5),1.0,96.0));
 for(int k=0;k<96;k++){
  if(k>=limit || travelled>=extent || transmission<0.001)break;
  vec3 sample_position=origin+ray*travelled;
  float sampleValue=maker_callable_96_0(sample_position);
  if(isnan(sampleValue)||isinf(sampleValue))break;
  float response=exp(-min(abs(sampleValue)*max(u_n74_response_sharpness,0.0001),80.0));
  float desired=mix(high,mix(high,low,response),adapt);
  float stride=min(clamp(desired,low,high),extent-travelled);
  if(stride<=0.0)break;
  float alpha=1.0-exp(-min(max(u_n74_opacity_gain,0.0)*response*stride,80.0));
  intensity+=transmission*alpha;
  transmission*=1.0-alpha;
  travelled+=stride;
 }
 endPosition=origin+ray*travelled;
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
  float v74_p0; float v74_p1; vec3 v74_p2; float v74_p3;
  maker_adaptive_traverse_74(vec3(0.0,0.0,-2.0),normalize(vec3(maker_uv,1.5)),v74_p0,v74_p1,v74_p2,v74_p3);
  vec3 v61_p0=maker_periodic_wrap_selected(v74_p2,vec3(u_n61_period_x,u_n61_period_y,u_n61_period_z),u_n61_range,u_n61_wrap_axes);
  fragColor=vec4(clamp(v61_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
