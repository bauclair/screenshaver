#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Three-Color Cycling Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cross-Axis Sine Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Chebyshev Voronoi Edge Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n22_shift = 0e0;
const float u_n22_cycle_speed = 0e0;
const vec3 u_n22_color_a = vec3(9.9550384e-1,6.9863625e-2,9.323532e-1);
const vec3 u_n22_color_b = vec3(3.7881845e-1,8.6476374e-1,3.3375615e-1);
const vec3 u_n22_color_c = vec3(9.102775e-1,6.3459563e-1,5.588913e-1);
const float u_n29_iterations = 3.9e1;
const float u_n29_strength = 2.5e-1;
const float u_n29_scale = 1e0;
const float u_n29_speed = 1.25e0;
const float u_n29_x_boost = 5e0;
const float u_n29_y_boost = 5e0;
const float u_n29_feedback_mode = 0e0;
const float u_n29_translation_mode = 0e0;
const float u_n29_amplitude_exponent = 0e0;
const float u_n29_x_wave_phase = 0e0;
const float u_n29_y_wave_phase = 0e0;
const float u_n29_x_frequency_multiplier = 0e0;
const float u_n29_y_frequency_multiplier = 0e0;
const float u_n29_rotation_per_iteration = 0e0;
const float u_n29_rotation_animation_speed = 0e0;
const float u_n29_axis_activation = 0e0;
const float u_n29_activation_pattern = 0e0;
const float u_n29_frequency_progression = 0e0;
const float u_n29_frequency_step = 0e0;
const float u_n30_strength = 1.5e0;
const float u_n30_speed = 3e-1;
const float u_n30_octaves = 4e0;
const float u_n47_density = 5e0;
const float u_n47_jitter = 6.5e-1;
const float u_n47_motion = 0e0;
const float u_n47_speed = 7e-1;
const float u_n47_width = 1.2e-1;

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
vec3 maker_abs_three_palette(float v,float shift,float cycle,vec3 a,vec3 b,vec3 c){float t=fract(v+shift+u_time*cycle*0.1);return t<0.5?mix(a,b,t*2.0):mix(b,c,(t-0.5)*2.0);}
vec2 maker_cross_warp_independent(vec2 p,float time,float iterations,float strength,float scale,float speed,float xb,float yb){vec2 q=p;float t=time*speed;int count=clamp(int(iterations+0.5),1,12);for(int j=0;j<12;j++){if(j>=count)break;float k=float(j)+1.0;vec2 v=vec2(sin(scale*q.y*(1.0+0.3*k)+t+0.7*k),cos(scale*q.x*(1.0+0.2*k)-t+0.9*k));q+=strength*v/(k*float(count));}return q+vec2(xb,yb);}
vec2 maker_cross_warp_modes(vec2 p,float time,float iterations,float strength,float scale,float speed,float xb,float yb,float mode,float translation,float exponent,float xp,float yp,float xm,float ym,float rotation_per_iteration,float rotation_animation_speed,float axis_activation,float activation_pattern,float progression,float step_size){
 if(mode<0.5 && rotation_per_iteration==0. && rotation_animation_speed==0. && axis_activation<.5 && activation_pattern<.5 && progression<.5)return maker_cross_warp_independent(p,time,iterations,strength,scale,speed,xb,yb);
 int count=int(clamp(floor(iterations+0.5),1.0,50.0));
 float base=max(scale,0.05), t=time*speed;
 vec2 q=p, shift=vec2(xb,yb); bool each=translation>=0.5;
 for(int j=0;j<50;++j){if(j>=count)break;
 float a=radians(rotation_per_iteration)+time*rotation_animation_speed; if(a!=0.)q=mat2(cos(a),sin(a),-sin(a),cos(a))*q; bool odd=(j%2)==0; bool enabled_axis=activation_pattern<.5 || activation_pattern>2.5 || (activation_pattern<1.5?odd:!odd); bool ax=enabled_axis && axis_activation<1.5 && (activation_pattern<2.5||odd); bool ay=enabled_axis && (axis_activation<.5||axis_activation>1.5) && (activation_pattern<2.5||!odd); float harmonic=base*float(j+1); if(progression>=.5){float k=float(j);harmonic=clamp(base*(progression<1.5?1.0:progression<2.5?1.0+k*step_size:pow(max(step_size,.05),k)),.05,256.0);}
 float amplitude=strength/pow(harmonic,clamp(exponent,0.0,3.0));
 if(ax)q.x+=amplitude*sin(harmonic*xm*q.y+t+radians(xp));
 if(each)q.x+=shift.x;
 if(ay)q.y+=amplitude*sin(harmonic*ym*q.x+t+radians(yp));
 if(each)q.y+=shift.y;
 }
 return each?q:q+shift;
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
vec2 maker_cv2_hash(vec2 cell) {
    vec2 a = vec2(dot(cell, vec2(19.19, 83.17)), dot(cell, vec2(47.23, 11.71)));
    return fract(sin(a) * vec2(15427.37, 9237.13));
}
struct MakerCV388 {vec2 distances;vec2 feature;vec2 cell;};
MakerCV388 maker_cv2_full(vec2 position, float density, float jitter, float motion, float speed) {
    vec2 q = position * max(density, 0.001);
    vec2 base = floor(q);
    vec2 f = fract(q);
    vec2 feature=vec2(0.0),winner=base;
    float first = 1e6;
    float second = 1e6;
    float j = clamp(jitter, 0.0, 1.0);
    float a = clamp(motion, 0.0, 1.0) * 0.22;
    for (int y = -1; y <= 1; ++y) {
        for (int x = -1; x <= 1; ++x) {
            vec2 cellOffset = vec2(float(x), float(y));
            vec2 h = maker_cv2_hash(base + cellOffset);
            vec2 phase = 6.28318530718 * h;
            vec2 drift = a * sin(vec2(u_time * speed) + phase);
            vec2 site = cellOffset + vec2(0.5) + j * (h - vec2(0.5)) + drift;
            vec2 delta = abs(site - f);
            float d = max(delta.x, delta.y);
            if (d < first) { second = first; first = d; feature=base+site;winner=base+cellOffset; }
            else if (d < second) { second = d; }
        }
    }
    return MakerCV388(vec2(first,second),feature,winner);
}

vec2 maker_cv2_f12(vec2 p,float d,float j,float m,float s){return maker_cv2_full(p,d,j,m,s).distances;}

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
  vec2 v30_p0=maker_warp_independent(maker_uv,u_n30_speed,u_n30_strength,u_n30_octaves);
  vec2 v29_p0=maker_cross_warp_modes(v30_p0,u_time,u_n29_iterations,u_n29_strength,u_n29_scale,u_n29_speed,u_n29_x_boost,u_n29_y_boost,u_n29_feedback_mode,u_n29_translation_mode,u_n29_amplitude_exponent,u_n29_x_wave_phase,u_n29_y_wave_phase,u_n29_x_frequency_multiplier,u_n29_y_frequency_multiplier,u_n29_rotation_per_iteration,u_n29_rotation_animation_speed,u_n29_axis_activation,u_n29_activation_pattern,u_n29_frequency_progression,u_n29_frequency_step);
  float v47_p3=(1.0-smoothstep(0.0,max(u_n47_width,0.0001),maker_cv2_f12(v29_p0,u_n47_density,u_n47_jitter,u_n47_motion,u_n47_speed).y-maker_cv2_f12(v29_p0,u_n47_density,u_n47_jitter,u_n47_motion,u_n47_speed).x));
  vec3 v22_p0=maker_abs_three_palette(v47_p3,u_n22_shift,u_n22_cycle_speed,u_n22_color_a,u_n22_color_b,u_n22_color_c);
  fragColor=vec4(clamp(v22_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
