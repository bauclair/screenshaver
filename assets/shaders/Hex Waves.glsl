#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Sine RGB — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Depth-Gated Axis Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hexagonal Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multi-Harmonic Coordinate Displacement 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rectangular Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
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
const float u_n78_x_amplitude = 3.5e-1;
const float u_n78_y_amplitude = 3.5e-1;
const float u_n78_frequency = 1.4e0;
const float u_n78_speed = 7e-1;
const float u_n78_start_depth = 0e0;
const float u_n78_fade_depth = 1e0;
const float u_n78_phase_offset = 1.57e0;
const float u_n87_radius = 2e-1;
const float u_n112_amp1 = 3e-1;
const float u_n112_freq1 = 5e-1;
const float u_n112_speed1 = 3e-1;
const float u_n112_phase1 = 0e0;
const float u_n112_influence1 = 1e0;
const float u_n112_amp2 = 1.8e-1;
const float u_n112_freq2 = 1.2e0;
const float u_n112_speed2 = -2e-1;
const float u_n112_phase2 = 6e1;
const float u_n112_influence2 = 1e0;
const float u_n112_amp3 = 1.2e-1;
const float u_n112_freq3 = 2e0;
const float u_n112_speed3 = 4e-1;
const float u_n112_phase3 = 1.2e2;
const float u_n112_influence3 = 1e0;
const float u_n112_orientation = 0e0;
const float u_n112_strength = 1e0;
const float u_n136_cell_width = 1e-1;
const float u_n136_cell_height = 1e-1;
const float u_n136_gap_x = 1e-1;
const float u_n136_gap_y = 1e-1;
const float u_n136_softness = 1e-2;
const float u_n136_offset_x = 0e0;
const float u_n136_offset_y = 0e0;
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

vec3 maker_depth_gated_axis_warp(vec3 p,float ax,float ay,float freq,float speed,float start,float fade,float phase){
    float depth=p.z-start;
    float gate=smoothstep(0.0,max(fade,0.001),depth);
    float theta=depth*freq+u_time*speed;
    vec2 shift=vec2(sin(theta),sin(theta+phase))*vec2(ax,ay)*gate;
    return vec3(p.xy+shift,p.z);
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
struct MakerHarmonicDisplacement {vec2 displaced;float displacement;float spatial;float temporal;};
vec3 maker_mhd_component(float s,float t,float pm,float a,float f,float v,float ph,float k){
 float tau=6.28318530718;float angle=tau*(f*s+v*t)+radians(ph)+k*pm;float c=a*cos(angle)*tau;return vec3(a*sin(angle),c*f,c*v);
}
MakerHarmonicDisplacement maker_multi_harmonic_displacement(vec2 p,float offset,float pm,float gain,float a1,float f1,float v1,float ph1,float k1,float a2,float f2,float v2,float ph2,float k2,float a3,float f3,float v3,float ph3,float k3,float orientation,float strength){
 MakerHarmonicDisplacement r=MakerHarmonicDisplacement(vec2(0.0),0.0,0.0,0.0);
 if(any(isnan(p))||any(isinf(p))||isnan(offset)||isinf(offset)||isnan(pm)||isinf(pm)||isnan(gain)||isinf(gain))return r;
 p=clamp(p,vec2(-1e4),vec2(1e4));float t=clamp(u_time+offset,-1e5,1e5);pm=clamp(pm,-1e5,1e5);gain=clamp(gain,-100.0,100.0);
 float ang=radians(orientation);vec2 axis=vec2(cos(ang),sin(ang));float s=dot(p,axis);
 vec3 d=gain*strength*(maker_mhd_component(s,t,pm,a1,f1,v1,ph1,k1)+maker_mhd_component(s,t,pm,a2,f2,v2,ph2,k2)+maker_mhd_component(s,t,pm,a3,f3,v3,ph3,k3));
 r.displaced=p+vec2(-axis.y,axis.x)*d.x;r.displacement=d.x;r.spatial=d.y;r.temporal=d.z;return r;
}
vec2 maker_rect_grid_size(vec2 s){return max(abs(s),vec2(0.001));}
vec2 maker_rect_grid_index(vec2 p,vec2 s,vec2 o){return floor((p-o)/maker_rect_grid_size(s));}
vec2 maker_rect_grid_center(vec2 p,vec2 s,vec2 o){return o+maker_rect_grid_size(s)*(maker_rect_grid_index(p,s,o)+0.5);}
float maker_rect_grid_axis(float x,float gap,float soft){
 gap=clamp(gap,0.0,1.0); if(gap<=0.0)return 1.0; if(gap>=1.0)return 0.0;
 float margin=0.5*(1.0-gap)-abs(x-0.5);
 float w=min(max(soft,0.0),0.5*(1.0-gap));
 return w<=0.0?step(0.0,margin):smoothstep(0.0,w,margin);
}
float maker_rect_grid_mask(vec2 p,vec2 s,vec2 o,vec2 gap,float soft){
 vec2 q=fract((p-o)/maker_rect_grid_size(s));
 return maker_rect_grid_axis(q.x,gap.x,soft)*maker_rect_grid_axis(q.y,gap.y,soft);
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
  vec2 v87_p0=(maker_uv-maker_hex_modulated_center(maker_uv,u_n87_radius,1.0));
  vec2 v112_p0=maker_multi_harmonic_displacement(v87_p0,0.0,0.0,1.0,u_n112_amp1,u_n112_freq1,u_n112_speed1,u_n112_phase1,u_n112_influence1,u_n112_amp2,u_n112_freq2,u_n112_speed2,u_n112_phase2,u_n112_influence2,u_n112_amp3,u_n112_freq3,u_n112_speed3,u_n112_phase3,u_n112_influence3,u_n112_orientation,u_n112_strength).displaced;
  vec2 v136_p2=maker_rect_grid_center(v112_p0,vec2(u_n136_cell_width,u_n136_cell_height),vec2(u_n136_offset_x,u_n136_offset_y));
  vec3 v31_p0=maker_sine_rgb_modes(v136_p2,u_n31_frequency,u_n31_brightness,u_n31_phase,u_n31_channel_mode,u_n31_wave_response,vec2(u_n31_red_x_frequency,u_n31_red_y_frequency),vec2(u_n31_green_x_frequency,u_n31_green_y_frequency),vec2(u_n31_blue_x_frequency,u_n31_blue_y_frequency),vec3(u_n31_red_phase,u_n31_green_phase,u_n31_blue_phase),vec3(u_n31_red_gain,u_n31_green_gain,u_n31_blue_gain),vec3(u_n31_red_bias,u_n31_green_bias,u_n31_blue_bias));
  vec3 v314_p0=maker_four_dimensional_rotation_transformation(v31_p0,vec3(0.0),u_n314_fourth_coordinate,u_n314_angle_xy,u_n314_angle_xz,u_n314_angle_xw,u_n314_angle_yz,u_n314_angle_yw,u_n314_angle_zw).rotated;
  vec3 v78_p0=maker_depth_gated_axis_warp(v314_p0,u_n78_x_amplitude,u_n78_y_amplitude,u_n78_frequency,u_n78_speed,u_n78_start_depth,u_n78_fade_depth,u_n78_phase_offset);
  fragColor=vec4(clamp(v78_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
