#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Sine RGB — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cylindrical Cell Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Depth-Gated Axis Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Coordinate Fold 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radial Vortex Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Four-Dimensional Rotation Transformation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n31_frequency = 3e0;
const float u_n31_brightness = 9.75e-1;
const float u_n31_phase = 0e0;
const float u_n31_channel_mode = 0e0;
const float u_n31_wave_response = 2e0;
const float u_n31_red_x_frequency = 1e0;
const float u_n31_red_y_frequency = 0e0;
const float u_n31_red_phase = 0e0;
const float u_n31_red_gain = 1e0;
const float u_n31_red_bias = 0e0;
const float u_n31_green_x_frequency = 0e0;
const float u_n31_green_y_frequency = 1e0;
const float u_n31_green_phase = 0e0;
const float u_n31_green_gain = 1e0;
const float u_n31_green_bias = 0e0;
const float u_n31_blue_x_frequency = 1e0;
const float u_n31_blue_y_frequency = 1e0;
const float u_n31_blue_phase = 0e0;
const float u_n31_blue_gain = 1e0;
const float u_n31_blue_bias = 0e0;
const float u_n73_radial_spacing = 2.1833124e1;
const float u_n73_sectors = 8e0;
const float u_n73_axial_spacing = 1.6476036e1;
const float u_n73_axis = 2e0;
const float u_n73_radial_phase = 0e0;
const float u_n73_axial_phase = 0e0;
const float u_n78_x_amplitude = 3.5e-1;
const float u_n78_y_amplitude = 3.5e-1;
const float u_n78_frequency = 1.4e0;
const float u_n78_speed = 7e-1;
const float u_n78_start_depth = 0e0;
const float u_n78_fade_depth = 1e0;
const float u_n78_phase_offset = 1.57e0;
const float u_n97_iterations = 6e0;
const float u_n97_iteration_scale = 1.5e0;
const float u_n97_rotation = 1.5e1;
const float u_n97_speed = 2e-1;
const float u_n97_fold_mode = 2e0;
const float u_n97_period = 1e0;
const float u_n97_symmetry = 0e0;
const float u_n97_sectors = 6e0;
const float u_n97_twist = 0e0;
const float u_n97_frequency = 3e0;
const float u_n97_response = 0e0;
const float u_n97_width = 1e-1;
const float u_n97_exponent = 2e0;
const float u_n97_gain = 1e0;
const float u_n130_strength = 2.75e0;
const float u_n130_falloff = 1.75e0;
const float u_n130_core = 3.6480358e0;
const float u_n130_spin = 0e0;
const float u_n314_fourth_coordinate = 0e0;
const float u_n314_angle_xy = 0e0;
const float u_n314_angle_xz = 0e0;
const float u_n314_angle_xw = 0e0;
const float u_n314_angle_yz = 0e0;
const float u_n314_angle_yw = 0e0;
const float u_n314_angle_zw = 0e0;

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
vec3 maker_sine_color_wheel(vec2 q,float f,float gain,float phase){float a=f*(q.x+0.35*q.y)+phase;float b=f*(q.y-0.25*q.x)+phase;return gain*(vec3(1.0)+sin(vec3(a,b,0.5*(a+b))+vec3(0.0,2.0943951,4.1887902)))*0.5;}
vec3 maker_sine_rgb_modes(vec2 p,float f,float brightness,float phase,float mode,float response,vec2 kr,vec2 kg,vec2 kb,vec3 phases,vec3 gains,vec3 biases){
 if(mode<0.5)return maker_sine_color_wheel(p,f,brightness,phase);
 vec3 wave=sin(f*vec3(dot(kr,p),dot(kg,p),dot(kb,p))+vec3(phase)+radians(phases));
 if(response>=2.5)wave*=wave;
 else if(response>=1.5)wave=abs(wave);
 else if(response>=0.5)wave=0.5+0.5*wave;
 return brightness*(gains*wave+biases);
}

struct MakerCCC3 {vec3 cylindrical;vec3 cell;vec3 local;};
MakerCCC3 maker_ccc3(vec3 p,vec3 c,float offset,float rs,float sectors,float zs,float axis,float rp,float zp){
 if(any(isnan(p))||any(isinf(p)))p=vec3(0.0);if(any(isnan(c))||any(isinf(c)))c=vec3(0.0);
 vec3 v=clamp(p,vec3(-1e6),vec3(1e6))-clamp(c,vec3(-1e6),vec3(1e6));
 vec3 q=axis<0.5?v.yzx:(axis<1.5?v.zxy:v);
 float r=length(q.xy),a=r>1e-10?atan(q.y,q.x):0.0;
 if(isnan(offset)||isinf(offset))offset=0.0;
 float tau=6.28318530718,n=clamp(floor(sectors+0.5),1.0,128.0),w=tau/n;
 float angular=mod(a-mod(offset,tau),tau);
 vec3 units=vec3(max(rs,0.001),w,max(zs,0.001));
 vec3 t=vec3(r-rp,angular,q.z-zp)/units;
 t=clamp(t,vec3(-1e6),vec3(1e6));vec3 cell=floor(t);cell.y=min(cell.y,n-1.0);
 return MakerCCC3(vec3(r,a,q.z),cell,(t-cell-0.5)*units);
}
vec3 maker_depth_gated_axis_warp(vec3 p,float ax,float ay,float freq,float speed,float start,float fade,float phase){
    float depth=p.z-start;
    float gate=smoothstep(0.0,max(fade,0.001),depth);
    float theta=depth*freq+u_time*speed;
    vec2 shift=vec2(sin(theta),sin(theta+phase))*vec2(ax,ay)*gate;
    return vec3(p.xy+shift,p.z);
}
struct MakerFold2DResult { vec2 folded; float final_radius; float minimum_radius; float mean_radius; float accumulated_response; };
MakerFold2DResult maker_iterative_coordinate_fold_2d(vec2 p,float t,vec2 center,float iterations,float scale,float rotation,float speed,float foldMode,float period,float symmetry,float sectors,float twist,float frequency,float response,float width,float exponent,float gain){
 MakerFold2DResult result=MakerFold2DResult(vec2(0.0),0.0,0.0,0.0,0.0);
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(t)||isinf(t)) return result;
 center=clamp(center,vec2(-1000000.0),vec2(1000000.0));
 vec2 q=clamp(p-center,vec2(-1000000.0),vec2(1000000.0));
 int count=int(clamp(floor(iterations+0.5),1.0,24.0));
 float cell=clamp(period,0.1,5.0), wedge=6.28318530718/clamp(floor(sectors+0.5),2.0,24.0);
 float base=radians(rotation)+mod(t,6.28318530718/max(abs(speed),0.000001))*speed;
 float smallest=2000000.0,total=0.0,acc=0.0,r=0.0;
 for(int i=0;i<24;++i){
  if(i>=count) break;
  float a=base+twist*sin(length(q)*frequency);
  float c=cos(a),s=sin(a);
  q=clamp(scale*vec2(c*q.x-s*q.y,s*q.x+c*q.y),vec2(-1000000.0),vec2(1000000.0));
  if(foldMode>=0.5&&foldMode<1.5) q=abs(q);
  else if(foldMode>=1.5&&foldMode<2.5) q=mod(q+0.5*cell,cell)-0.5*cell;
  else if(foldMode>=2.5) q=0.5*cell-abs(mod(q+0.5*cell,2.0*cell)-cell);
  r=length(q);
  if(symmetry>=0.5&&r>0.0){
   float phi=mod(atan(q.y,q.x)+0.5*wedge,wedge)-0.5*wedge;
   if(symmetry>=1.5) phi=abs(phi);
   q=r*vec2(cos(phi),sin(phi));
  }
  smallest=min(smallest,r); total+=r;
  float x=r/max(width,0.001), e=clamp(exponent,0.25,8.0);
  float v=pow(min(x,10000.0),e);
  if(response<0.5) acc+=exp(-min(v,80.0));
  else if(response<1.5) acc+=1.0/(1.0+v);
  else acc+=exp(-min(0.5*min(v,20.0)*min(v,20.0),80.0));
 }
 return MakerFold2DResult(q+center,r,smallest,total/float(count),acc/float(count)*clamp(gain,0.0,10.0));
}
vec2 maker_radial_vortex_warp(vec2 p,float strength,float falloff,float core,float spin){
 float radius=length(p);
 float twist=strength/(max(core,0.0001)+max(falloff,0.0)*radius)+u_time*spin;
 float c=cos(twist),s=sin(twist);
 return vec2(c*p.x-s*p.y,s*p.x+c*p.y);
}
vec2 maker_f429rot(vec2 p,float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c)*p;}
struct MakerShape3 {vec3 rotated; float fourth; float magnitude;};
MakerShape3 maker_four_dimensional_rotation_transformation(vec3 position,vec3 center,float fourth_coordinate,float angle_xy,float angle_xz,float angle_xw,float angle_yz,float angle_yw,float angle_zw){
vec4 q=vec4(position-center,fourth_coordinate);q.xy=maker_f429rot(q.xy,radians(angle_xy));q.xz=maker_f429rot(q.xz,radians(angle_xz));q.xw=maker_f429rot(q.xw,radians(angle_xw));q.yz=maker_f429rot(q.yz,radians(angle_yz));q.yw=maker_f429rot(q.yw,radians(angle_yw));q.zw=maker_f429rot(q.zw,radians(angle_zw));return MakerShape3(q.xyz+center,q.w,length(q));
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
  vec2 v130_p0=maker_radial_vortex_warp(maker_uv,u_n130_strength,u_n130_falloff,u_n130_core,u_n130_spin);
  vec2 v97_p0=maker_iterative_coordinate_fold_2d(maker_uv,u_time,v130_p0,u_n97_iterations,u_n97_iteration_scale,u_n97_rotation,u_n97_speed,u_n97_fold_mode,u_n97_period,u_n97_symmetry,u_n97_sectors,u_n97_twist,u_n97_frequency,u_n97_response,u_n97_width,u_n97_exponent,u_n97_gain).folded;
  vec3 v31_p0=maker_sine_rgb_modes(v97_p0,u_n31_frequency,u_n31_brightness,u_n31_phase,u_n31_channel_mode,u_n31_wave_response,vec2(u_n31_red_x_frequency,u_n31_red_y_frequency),vec2(u_n31_green_x_frequency,u_n31_green_y_frequency),vec2(u_n31_blue_x_frequency,u_n31_blue_y_frequency),vec3(u_n31_red_phase,u_n31_green_phase,u_n31_blue_phase),vec3(u_n31_red_gain,u_n31_green_gain,u_n31_blue_gain),vec3(u_n31_red_bias,u_n31_green_bias,u_n31_blue_bias));
  vec3 v73_p1=maker_ccc3(vec3(maker_uv,0.0),vec3(0.0),0.0,u_n73_radial_spacing,u_n73_sectors,u_n73_axial_spacing,u_n73_axis,u_n73_radial_phase,u_n73_axial_phase).cell;
  vec3 v314_p0=maker_four_dimensional_rotation_transformation(v31_p0,v73_p1,u_n314_fourth_coordinate,u_n314_angle_xy,u_n314_angle_xz,u_n314_angle_xw,u_n314_angle_yz,u_n314_angle_yw,u_n314_angle_zw).rotated;
  vec3 v78_p0=maker_depth_gated_axis_warp(v314_p0,u_n78_x_amplitude,u_n78_y_amplitude,u_n78_frequency,u_n78_speed,u_n78_start_depth,u_n78_fade_depth,u_n78_phase_offset);
  fragColor=vec4(clamp(v78_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
