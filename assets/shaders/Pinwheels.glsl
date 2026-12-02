#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Ordered Color Dithering — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Rotation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Staggered Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Cell Envelope 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n52_density = 6.4e1;
const float u_n52_levels = 5e0;
const float u_n179_base_rotation = -3.4285713e1;
const float u_n179_twist_amplitude = -1.5e2;
const float u_n179_radial_frequency = 2.6666665e0;
const float u_n179_animation_speed = 1e0;
const float u_n179_phase = -3.0000002e1;
const float u_n179_radial_scale = 1e0;
const float u_n179_response_mode = 1e0;
const float u_n179_radial_exponent = 1e0;
const float u_n179_denominator_floor = 1e-1;
const float u_n192_cell_width = 2.5e-1;
const float u_n192_cell_height = 2.5e-1;
const float u_n192_row_offset = 5e-1;
const float u_n192_stagger_axis = 0e0;
const float u_n192_stagger_mode = 0e0;
const float u_n192_random_seed = 1e0;
const float u_n302_x_frequency = 4e0;
const float u_n302_y_frequency = 4e0;
const float u_n302_x_exponent = 1e0;
const float u_n302_y_exponent = 1.004613e0;
const float u_n302_rotation = 0e0;
const float u_n302_envelope_function = 0e0;
const float u_n302_axis_combination = 0e0;
const float u_n418_epsilon = 1.8974107e-2;
const float u_n418_strength = 1.1488096e0;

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
struct MakerAE_ordered_color_dithering {vec3 color;float threshold;};
MakerAE_ordered_color_dithering maker_ae_ordered_color_dithering(vec3 source_color,vec2 position,float density,float levels){ivec2 p=ivec2(mod(floor(position*density),4.));int x=p.x,y=p.y;int a=((x&1)^(y&1))*2+(y&1),b=(((x>>1)&1)^((y>>1)&1))*2+((y>>1)&1);float t=(float(4*a+b)+.5)/16.,n=max(1.,floor(levels+.5)-1.);return MakerAE_ordered_color_dithering(clamp(floor(clamp(source_color,0.,1.)*n+t)/n,0.,1.),t);
}

struct MakerB309RadiallyModulatedRotation2D {vec2 rotated_position;float radius;float rotation_angle;float angular_coordinate;};
MakerB309RadiallyModulatedRotation2D maker_b309_radially_modulated_rotation_2d(vec2 position,vec2 center,float time_offset,float strength_multiplier,float base_rotation,float twist_amplitude,float radial_frequency,float animation_speed,float phase,float radial_scale,float response_mode,float radial_exponent,float denominator_floor,float tm){
vec2 q=clamp(position-center,-1e8,1e8);if(any(isnan(q)))q=vec2(0);float r=length(q);float x=radial_frequency*pow(min(r*radial_scale,1e4),radial_exponent)+animation_speed*(tm+time_offset)+radians(phase);float w=response_mode<.5?sin(x):(response_mode<1.5?cos(x):(response_mode<2.5?clamp(x,-1e4,1e4):1.-4.*abs(fract(x/6.2831853)-.5)));if(response_mode>=3.5)w=1.0/max(abs(x),max(denominator_floor,.001));float a=radians(base_rotation+twist_amplitude*clamp(strength_multiplier,-100.,100.)*w);float ca=cos(a),sa=sin(a);vec2 v=mat2(ca,sa,-sa,ca)*q;return MakerB309RadiallyModulatedRotation2D(v+center,r,a,r>0.?atan(v.y,v.x):0.);
}
vec2 maker_bokeh_grid_cell(vec2 p,vec2 size,float offset){
 vec2 s=max(abs(size),vec2(0.0001));
 float row=floor(p.y/s.y+0.5);
 float shift=mod(row,2.0)*offset*s.x;
 return vec2(floor((p.x-shift)/s.x+0.5),row);
}
vec2 maker_bokeh_grid_local(vec2 p,vec2 size,float offset){
 vec2 s=max(abs(size),vec2(0.0001));
 vec2 cell=maker_bokeh_grid_cell(p,s,offset);
 float shift=mod(cell.y,2.0)*offset*s.x;
 return p-vec2(cell.x*s.x+shift,cell.y*s.y);
}
float maker_stagger_shift(float i,float mode,float seed){
 if(mode<0.5)return mod(i,2.0);
 uint h=uint(mod(i,1048576.0))+uint(clamp(floor(seed+0.5),0.0,65535.0))*747796405u;
 h=(h^(h>>16u))*2246822519u;h=(h^(h>>13u))*3266489917u;h^=h>>16u;
 return float(h>>8u)/16777216.0;
}
vec2 maker_stagger_extended(vec2 p,vec2 size,float offset,float axis,float mode,float seed,bool local){
 if(axis<0.5&&mode<0.5)return local?maker_bokeh_grid_local(p,size,offset):maker_bokeh_grid_cell(p,size,offset);
 bool flip=axis>=0.5;vec2 q=flip?p.yx:p;vec2 s=max(abs(flip?size.yx:size),vec2(0.0001));
 float row=floor(q.y/s.y+0.5);float shift=maker_stagger_shift(row,mode,seed)*offset*s.x;
 vec2 cell=vec2(floor((q.x-shift)/s.x+0.5),row);vec2 v=local?q-vec2(cell.x*s.x+shift,cell.y*s.y):cell;return flip?v.yx:v;
}
vec2 maker_stagger_progressive(vec2 p,vec2 size,float offset,float axis,float mode,float seed,bool local){
 if(mode<1.5)return maker_stagger_extended(p,size,offset,axis,mode,seed,local);
 bool flip=axis>=0.5;
 vec2 q=flip?p.yx:p;
 vec2 s=max(abs(flip?size.yx:size),vec2(0.0001));
 float row=floor(q.y/s.y+0.5);
 float shift=fract(row*offset)*s.x;
 vec2 cell=vec2(floor((q.x-shift)/s.x+0.5),row);
 vec2 v=local?q-vec2(cell.x*s.x+shift,cell.y*s.y):cell;
 return flip?v.yx:v;
}
struct MakerB303PeriodicCellEnvelope2D {float envelope;float inverse_envelope;vec2 local_coordinates;vec2 cell_index;float boundary_distance;};
MakerB303PeriodicCellEnvelope2D maker_b303_periodic_cell_envelope_2d(vec2 position,vec2 phase_offset,float frequency_multiplier,float x_frequency,float y_frequency,float x_exponent,float y_exponent,float rotation,float envelope_function,float axis_combination,float tm){
if(any(isnan(position))||any(isinf(position))||any(isnan(phase_offset))||any(isinf(phase_offset))||isnan(frequency_multiplier)||isinf(frequency_multiplier)||isnan(x_frequency)||isinf(x_frequency)||isnan(y_frequency)||isinf(y_frequency)||isnan(x_exponent)||isinf(x_exponent)||isnan(y_exponent)||isinf(y_exponent)||isnan(rotation)||isinf(rotation)||isnan(envelope_function)||isinf(envelope_function)||isnan(axis_combination)||isinf(axis_combination))return MakerB303PeriodicCellEnvelope2D(float(0.0),float(0.0),vec2(0.0),vec2(0.0),float(0.0));
float a=radians(rotation);vec2 q=mat2(cos(a),sin(a),-sin(a),cos(a))*clamp(position,-1e5,1e5)*vec2(x_frequency,y_frequency)*clamp(frequency_multiplier,-16.,16.)+clamp(phase_offset,-1e5,1e5);vec2 f=fract(q),v=envelope_function<.5?4.*f*(1.-f):sin(3.14159265*f);v=pow(clamp(v,0.,1.),vec2(x_exponent,y_exponent));float e=axis_combination<.5?v.x*v.y:axis_combination<1.5?min(v.x,v.y):max(v.x,v.y);vec2 b=min(f,1.-f);return MakerB303PeriodicCellEnvelope2D(e,1.-e,f,floor(q),min(b.x,b.y));
}
vec2 maker_callable_179_0(vec3 maker_position);
float maker_callable_302_0(vec3 maker_position);
float maker_field2d_302_5(vec2 p);
vec2 maker_callable_179_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_b309_radially_modulated_rotation_2d((maker_position).xy,vec2(0.0),0.0,1.0,u_n179_base_rotation,u_n179_twist_amplitude,u_n179_radial_frequency,u_n179_animation_speed,u_n179_phase,u_n179_radial_scale,u_n179_response_mode,u_n179_radial_exponent,u_n179_denominator_floor,u_time).rotated_position;}
float maker_callable_302_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_b303_periodic_cell_envelope_2d(maker_callable_179_0(maker_position),vec2(0.0),1.0,u_n302_x_frequency,u_n302_y_frequency,u_n302_x_exponent,u_n302_y_exponent,u_n302_rotation,u_n302_envelope_function,u_n302_axis_combination,u_time).envelope;}
float maker_field2d_302_5(vec2 p){return maker_callable_302_0(vec3(p,0.0));}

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
  vec2 v192_p0=maker_stagger_progressive(maker_uv,vec2(u_n192_cell_width,u_n192_cell_height),u_n192_row_offset,u_n192_stagger_axis,u_n192_stagger_mode,u_n192_random_seed,true);
  vec3 v418_p0=normalize(vec3(-u_n418_strength*(maker_field2d_302_5(v192_p0+vec2(u_n418_epsilon,0.0))-maker_field2d_302_5(v192_p0-vec2(u_n418_epsilon,0.0)))/(2.0*max(u_n418_epsilon,0.00001)),-u_n418_strength*(maker_field2d_302_5(v192_p0+vec2(0.0,u_n418_epsilon))-maker_field2d_302_5(v192_p0-vec2(0.0,u_n418_epsilon)))/(2.0*max(u_n418_epsilon,0.00001)),1.0));
  vec3 v52_p0=maker_ae_ordered_color_dithering(v418_p0,vec2(0),u_n52_density,u_n52_levels).color;
  fragColor=vec4(clamp(v52_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
