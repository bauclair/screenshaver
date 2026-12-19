#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hexagonal Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Trochoidal Curve Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":10,"module_id":"screenshaver.coordinates.hexagonal_grid_coordinates_2d","name":"Hexagonal Grid Coordinates 2D"},{"id":31,"module_id":"screenshaver.geometry.trochoidal_curve_accumulation_2d","name":"Trochoidal Curve Accumulation 2D"},{"id":44,"module_id":"screenshaver.coordinates.deep_fbm_domain_warp","name":"Deep FBM Domain Warp"}],"connections":[{"from":{"node":10,"id":"local","name":"Local Position","ty":"vec2"},"to":{"node":44,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":31,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":44,"id":"position","name":"Position","ty":"vec2"},"to":{"node":31,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n10_radius = 2e-1;
const float u_n31_radius = 6.2e-1;
const float u_n31_ratio = 5e0;
const float u_n31_outside = 0e0;
const float u_n31_offset = 8.6e-1;
const float u_n31_offset_step = 1.2e-1;
const float u_n31_layers = 4e0;
const float u_n31_samples = 7.2e1;
const float u_n31_scale_step = 9.2e-1;
const float u_n31_rotation_step = 2.1e-1;
const float u_n31_width = 5e-3;
const float u_n31_softness = 3e-3;
const float u_n31_hue = 4e-2;
const float u_n31_hue_step = 1.6e-1;
const float u_n31_fade = 8.8e-1;
const float u_n44_strength = 1.5e0;
const float u_n44_speed = 3e-1;
const float u_n44_octaves = 4e0;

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
vec2 maker_hex_axial_cell(vec2 p,float radius){
 float s=max(abs(radius),0.0001);
 vec2 a=vec2((0.5773502691896258*p.x-0.3333333333333333*p.y)/s,0.6666666666666666*p.y/s);
 vec3 c=vec3(a.x,-a.x-a.y,a.y);
 vec3 rounded=floor(c+0.5);
 vec3 err=abs(rounded-c);
 if(err.x>err.y && err.x>err.z)rounded.x=-rounded.y-rounded.z;
 else if(err.y>err.z)rounded.y=-rounded.x-rounded.z;
 else rounded.z=-rounded.x-rounded.y;
 return vec2(rounded.x,rounded.z);
}
vec2 maker_hex_center(vec2 cell,float radius){
 float s=max(abs(radius),0.0001);
 return s*vec2(1.7320508075688772*(cell.x+0.5*cell.y),1.5*cell.y);
}
vec3 maker_hex_continuous_cube(vec2 p,float radius){
 float scale=max(abs(radius),0.0001);
 float q=(p.x/sqrt(3.0)-p.y/3.0)/scale;
 float r=(2.0*p.y/3.0)/scale;
 return vec3(q,r,-q-r);
}
float maker_hex_effective_radius(float radius,float frequency){
 return max(max(abs(radius),0.0001)/max(frequency,1e-20),0.0001);
}
vec2 maker_hex_modulated_cell(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 return maker_hex_axial_cell(p,maker_hex_effective_radius(radius,frequency));
}
vec2 maker_hex_modulated_center(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 float r=maker_hex_effective_radius(radius,frequency);
 return maker_hex_center(maker_hex_axial_cell(p,r),r);
}
vec3 maker_hex_modulated_cube(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec3(0.0);
 return maker_hex_continuous_cube(p,maker_hex_effective_radius(radius,frequency));
}
vec2 maker_trochoid_product(vec2 a, vec2 b) {
    return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);
}

vec4 maker_trochoid_accum(vec2 position, vec2 center, float rotation, float radius,
        float ratio, float outside, float offset, float offset_step, float layers,
        float samples, float scale_step, float rotation_step, float width, float softness,
        float hue, float hue_step, float fade) {
    float k = clamp(round(ratio),2.0,8.0);
    int count = int(clamp(round(layers),1.0,6.0));
    int segments = int(clamp(round(samples),32.0,96.0));
    float dt = 6.28318530718/float(segments);
    float sign_roll = outside >= 0.5 ? 1.0 : -1.0;
    float spin = (1.0+sign_roll*k)*dt;
    vec2 orbit_step = vec2(cos(dt),sin(dt));
    vec2 wheel_step = vec2(cos(spin),sin(spin));
    float best_scale = max(radius,0.001);
    vec3 rgb = vec3(0);
    float mask = 0.0;
    float weight = 1.0;
    for (int layer=0; layer<count; ++layer) {
        float a = rotation+float(layer)*rotation_step;
        vec2 p = maker_trochoid_product(position-center,vec2(cos(a),-sin(a)));
        float r = best_scale/k;
        float orbit_radius = best_scale+sign_roll*r;
        float pen_radius = -sign_roll*r*clamp(offset+float(layer)*offset_step,0.0,2.5);
        // The complete curve lies within these radial bounds.
        float bound = width+max(softness,1e-5);
        float radial = length(p);
        float inner = orbit_radius*cos(0.5*dt)-abs(pen_radius)-bound;
        float outer = orbit_radius+abs(pen_radius)+bound;
        if (radial >= inner && radial <= outer) {
            vec2 orbit = vec2(1,0), wheel = vec2(1,0);
            vec2 first = vec2(orbit_radius+pen_radius,0);
            vec2 previous = first;
            float nearest = 1e30;
            for (int s=1; s<=segments; ++s) {
                orbit = maker_trochoid_product(orbit,orbit_step);
                wheel = maker_trochoid_product(wheel,wheel_step);
                vec2 point = s==segments ? first : orbit_radius*orbit+pen_radius*wheel;
                vec2 delta = point-previous;
                float t = clamp(dot(p-previous,delta)/max(dot(delta,delta),1e-12),0.0,1.0);
                vec2 error = p-previous-t*delta;
                nearest = min(nearest,dot(error,error));
                previous = point;
            }
            float stroke = 1.0-smoothstep(width,bound,sqrt(nearest));
            float h = hue+float(layer)*hue_step;
            vec3 tint = clamp(abs(fract(vec3(h)+vec3(0,0.666667,0.333333))*6.0-3.0)-1.0,0.0,1.0);
            rgb += weight*stroke*tint;
            mask = max(mask,stroke);
        }
        best_scale *= clamp(scale_step,0.5,1.2);
        weight *= clamp(fade,0.0,1.0);
    }
    return vec4(rgb,mask);
}

uint maker_fbm_mixbits(uint v){
  v^=v>>16;
  v*=0x7feb352du;
  v^=v>>15;
  v*=0x846ca68bu;
  return v^(v>>16);
}
float maker_fbm_cell(ivec2 cell){
  uint h=maker_fbm_mixbits(uint(cell.x)*0x9e3779b9u ^ uint(cell.y)*0x85ebca6bu);
  return float(h & 0x00ffffffu)/16777215.0;
}
float maker_fbm_value(vec2 p){
  ivec2 cell=ivec2(floor(p));
  vec2 f=fract(p);
  vec2 w=f*f*(3.0-2.0*f);
  float bottom=mix(maker_fbm_cell(cell),maker_fbm_cell(cell+ivec2(1,0)),w.x);
  float top=mix(maker_fbm_cell(cell+ivec2(0,1)),maker_fbm_cell(cell+ivec2(1,1)),w.x);
  return mix(bottom,top,w.y);
}
float maker_warp_fbm(vec2 p,int steps){
  float amp=1.0,sum=0.0,norm=0.0;
  for(int k=0;k<8;k++){
    if(k>=steps)break;
    sum+=amp*maker_fbm_value(p);
    norm+=amp;
    p=p*2.0+vec2(7.0,-3.0);
    amp*=0.55;
  }
  return sum/max(norm,0.0001);
}
vec2 maker_warp_pair(vec2 p,int steps,float t){
  return vec2(maker_warp_fbm(p+vec2(13.0,2.0)+t*vec2(0.2,-0.1),steps),
              maker_warp_fbm(p+vec2(-4.0,17.0)+t*vec2(-0.13,0.19),steps))-0.5;
}
vec2 maker_warp_independent(vec2 p,float speed,float strength,float oct){
  int steps=int(clamp(floor(oct+0.5),1.0,8.0));
  float t=u_time*speed;
  vec2 first=maker_warp_pair(p,steps,t);
  return p+strength*(first+0.5*maker_warp_pair(p+strength*first,steps,t+1.0));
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
  vec2 v10_p0=(maker_uv-maker_hex_modulated_center(maker_uv,u_n10_radius,1.0));
  vec2 v44_p0=maker_warp_independent(v10_p0,u_n44_speed,u_n44_strength,u_n44_octaves);
  vec3 v31_p0=maker_trochoid_accum(v44_p0,vec2(0.0),u_time * 0.18,u_n31_radius,u_n31_ratio,u_n31_outside,u_n31_offset,u_n31_offset_step,u_n31_layers,u_n31_samples,u_n31_scale_step,u_n31_rotation_step,u_n31_width,u_n31_softness,u_n31_hue,u_n31_hue_step,u_n31_fade).rgb;
  fragColor=vec4(clamp(v31_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
