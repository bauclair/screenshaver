#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Sine RGB — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Circle Inversion Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Depth-Gated Axis Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rectangular Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Vortex Vector Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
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
const float u_n62_radius = 5.069474e-1;
const float u_n62_minimum_radius = 1.0814179e-1;
const float u_n62_maximum_distance = 5.8213804e3;
const float u_n62_mode = 0e0;
const float u_n78_x_amplitude = 3.5e-1;
const float u_n78_y_amplitude = 3.5e-1;
const float u_n78_frequency = 1.4e0;
const float u_n78_speed = 7e-1;
const float u_n78_start_depth = 0e0;
const float u_n78_fade_depth = 1e0;
const float u_n78_phase_offset = 1.57e0;
const float u_n136_cell_width = 1e-1;
const float u_n136_cell_height = 1e-1;
const float u_n136_gap_x = 1e-1;
const float u_n136_gap_y = 1e-1;
const float u_n136_softness = 1e-2;
const float u_n136_offset_x = 0e0;
const float u_n136_offset_y = 0e0;
const float u_n227_fx = 2e0;
const float u_n227_fy = 2e0;
const float u_n227_sx = 3e-1;
const float u_n227_sy = -2.142857e-2;
const float u_n227_px = 0e0;
const float u_n227_py = 4.9285713e1;
const float u_n227_orientation = 2.5714287e1;
const float u_n227_rotation = -1.9285715e1;
const float u_n227_rotation_speed = -3.0428572e1;
const float u_n227_strength = 7.0238096e-1;
const float u_n227_displacement = 4.4761906e0;
const float u_n227_mode = 0e0;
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

struct MakerCIResult { vec2 inverted; float original_radius; float inverted_radius; float magnification; float validity; };
MakerCIResult maker_ci_eval(vec2 p,vec2 c,float multiplier,float radius,float minimum_radius,float maximum_distance,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(c))||any(isinf(c))||isnan(multiplier)||isinf(multiplier))return MakerCIResult(vec2(0),0.,0.,0.,0.);
 vec2 q=clamp(p,vec2(-1e10),vec2(1e10))-clamp(c,vec2(-1e10),vec2(1e10));float r=length(q);float R=radius*clamp(multiplier,0.0001,100.0);float m=minimum_radius;
 float k=R*R/(mode<0.5?max(r*r,m*m):r*r+m*m);float d=r*k;float bounded=min(d,maximum_distance);vec2 v=r>0.?q/r*bounded:vec2(0.);float valid=mode<0.5&&r>=m&&d<=maximum_distance&&multiplier>=0.0001&&multiplier<=100.&&all(equal(p,clamp(p,vec2(-1e10),vec2(1e10))))&&all(equal(c,clamp(c,vec2(-1e10),vec2(1e10))))?1.:0.;
 return MakerCIResult(clamp(c,vec2(-1e10),vec2(1e10))+v,r,bounded,k,valid);
}
vec3 maker_depth_gated_axis_warp(vec3 p,float ax,float ay,float freq,float speed,float start,float fade,float phase){
    float depth=p.z-start;
    float gate=smoothstep(0.0,max(fade,0.001),depth);
    float theta=depth*freq+u_time*speed;
    vec2 shift=vec2(sin(theta),sin(theta+phase))*vec2(ax,ay)*gate;
    return vec3(p.xy+shift,p.z);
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
struct MakerPVFResult { vec2 v; float magnitude; vec2 direction; float potential; vec2 displaced; };
mat2 maker_pvf_rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
MakerPVFResult maker_pvf_eval(vec2 p,float offset,vec2 phase,float fx,float fy,float sx,float sy,float px,float py,float orientation,float rotation,float rotation_speed,float strength,float displacement,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(offset)||isinf(offset)||isnan(u_time)||isinf(u_time))return MakerPVFResult(vec2(0),0.0,vec2(0),0.0,vec2(0));
 p=clamp(p,vec2(-1e4),vec2(1e4));float t=clamp(u_time+offset,-1e5,1e5);mat2 r=maker_pvf_rot(radians(orientation));vec2 q=transpose(r)*p;vec2 k=vec2(fx,fy);vec2 a=k*q+vec2(sx,sy)*t+radians(vec2(px,py))+clamp(phase,vec2(-1e5),vec2(1e5));vec2 s=sin(a),c=cos(a);vec2 v=vec2(fy*s.x*c.y,-fx*c.x*s.y);float m=length(v);if(mode>=0.5)v=mode<1.5?(m>1e-6?v/m:vec2(0)):v/sqrt(1.0+m*m);v=r*maker_pvf_rot(radians(rotation+rotation_speed*t))*v*strength;m=length(v);return MakerPVFResult(v,m,m>1e-6?v/m:vec2(0),s.x*s.y,p+v*displacement);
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
  vec2 v62_p0=maker_ci_eval(maker_uv,vec2(0.0),1.0,u_n62_radius,u_n62_minimum_radius,u_n62_maximum_distance,u_n62_mode).inverted;
  vec2 v227_p0=maker_pvf_eval(v62_p0,0.0,vec2(0.0),u_n227_fx,u_n227_fy,u_n227_sx,u_n227_sy,u_n227_px,u_n227_py,u_n227_orientation,u_n227_rotation,u_n227_rotation_speed,u_n227_strength,u_n227_displacement,u_n227_mode).v;
  vec2 v136_p2=maker_rect_grid_center(v227_p0,vec2(u_n136_cell_width,u_n136_cell_height),vec2(u_n136_offset_x,u_n136_offset_y));
  vec3 v31_p0=maker_sine_rgb_modes(v136_p2,u_n31_frequency,u_n31_brightness,u_n31_phase,u_n31_channel_mode,u_n31_wave_response,vec2(u_n31_red_x_frequency,u_n31_red_y_frequency),vec2(u_n31_green_x_frequency,u_n31_green_y_frequency),vec2(u_n31_blue_x_frequency,u_n31_blue_y_frequency),vec3(u_n31_red_phase,u_n31_green_phase,u_n31_blue_phase),vec3(u_n31_red_gain,u_n31_green_gain,u_n31_blue_gain),vec3(u_n31_red_bias,u_n31_green_bias,u_n31_blue_bias));
  vec3 v314_p0=maker_four_dimensional_rotation_transformation(v31_p0,vec3(0.0),u_n314_fourth_coordinate,u_n314_angle_xy,u_n314_angle_xz,u_n314_angle_xw,u_n314_angle_yz,u_n314_angle_yw,u_n314_angle_zw).rotated;
  vec3 v78_p0=maker_depth_gated_axis_warp(v314_p0,u_n78_x_amplitude,u_n78_y_amplitude,u_n78_frequency,u_n78_speed,u_n78_start_depth,u_n78_fade_depth,u_n78_phase_offset);
  fragColor=vec4(clamp(v78_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
