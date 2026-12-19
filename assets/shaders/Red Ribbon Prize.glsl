#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Generalized Ruled Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Staggered Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Rotation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cassini Oval Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":20,"module_id":"screenshaver.geometry.height_field_normal_2d","name":"Height Field Normal 2D"},{"id":22,"module_id":"screenshaver.fields.generalized_ruled_surface_mapping_3d","name":"Generalized Ruled Surface Mapping 3D"},{"id":59,"module_id":"screenshaver.coordinates.staggered_grid_coordinates_2d","name":"Staggered Grid Coordinates 2D"},{"id":86,"module_id":"screenshaver.coordinates.radially_modulated_rotation_2d","name":"Radially Modulated Rotation 2D"},{"id":112,"module_id":"screenshaver.geometry.cassini_oval_field_2d","name":"Cassini Oval Field 2D"}],"connections":[{"from":{"node":20,"id":"gradient","name":"Gradient","ty":"vec2"},"to":{"node":59,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":22,"id":"point","name":"Point","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":59,"id":"local","name":"Local Position","ty":"vec2"},"to":{"node":22,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":86,"id":"rotated_position","name":"Rotated Position","ty":"vec2"},"to":{"node":20,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":112,"id":"callable_field","name":"Field 2D","ty":"field2d"},"to":{"node":20,"id":"field","name":"Height Field 2D","ty":"field2d"},"callable_output_id":"residual"}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n20_epsilon = 5e-3;
const float u_n20_strength = 1e0;
const float u_n22_radius_a = 1e0;
const float u_n22_radius_b = 7e-1;
const float u_n22_height = 1e0;
const float u_n22_twist = 1.5e0;
const float u_n22_pitch = 0e0;
const float u_n59_cell_width = 2.5e-1;
const float u_n59_cell_height = 2.5e-1;
const float u_n59_row_offset = 5e-1;
const float u_n59_stagger_axis = 0e0;
const float u_n59_stagger_mode = 0e0;
const float u_n59_random_seed = 1e0;
const float u_n86_base_rotation = 0e0;
const float u_n86_twist_amplitude = 9e1;
const float u_n86_radial_frequency = 4e0;
const float u_n86_animation_speed = 1e0;
const float u_n86_phase = 0e0;
const float u_n86_radial_scale = 1e0;
const float u_n86_response_mode = 0e0;
const float u_n86_radial_exponent = 1e0;
const float u_n86_denominator_floor = 1e-1;
const float u_n112_focal_half_separation = 2e-1;
const float u_n112_product_radius = 2e-1;
const float u_n112_orientation = 0e0;
const float u_n112_contour_width = 1e-2;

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
struct MakerY_generalized_ruled_surface_mapping_3d{vec3 point;vec3 normal;float area_scale;float valid;};
MakerY_generalized_ruled_surface_mapping_3d maker_y_generalized_ruled_surface_mapping_3d(vec2 position,float radius_a,float radius_b,float height,float twist,float pitch){
float t=position.x*6.28318530718,v=position.y;vec3 a=vec3(radius_a*cos(t),radius_a*sin(t),pitch*position.x);vec3 b=vec3(radius_b*cos(t+twist),radius_b*sin(t+twist),height+pitch*position.x);vec3 da=vec3(-radius_a*sin(t)*6.28318530718,radius_a*cos(t)*6.28318530718,pitch);vec3 db=vec3(-radius_b*sin(t+twist)*6.28318530718,radius_b*cos(t+twist)*6.28318530718,pitch);vec3 n=cross(mix(da,db,v),b-a);float area=length(n);return MakerY_generalized_ruled_surface_mapping_3d(mix(a,b,v),n/max(area,1e-8),area,area>1e-8?1.:0.);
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

struct MakerB309RadiallyModulatedRotation2D {vec2 rotated_position;float radius;float rotation_angle;float angular_coordinate;};
MakerB309RadiallyModulatedRotation2D maker_b309_radially_modulated_rotation_2d(vec2 position,vec2 center,float time_offset,float strength_multiplier,float base_rotation,float twist_amplitude,float radial_frequency,float animation_speed,float phase,float radial_scale,float response_mode,float radial_exponent,float denominator_floor,float tm){
vec2 q=clamp(position-center,-1e8,1e8);if(any(isnan(q)))q=vec2(0);float r=length(q);float x=radial_frequency*pow(min(r*radial_scale,1e4),radial_exponent)+animation_speed*(tm+time_offset)+radians(phase);float w=response_mode<.5?sin(x):(response_mode<1.5?cos(x):(response_mode<2.5?clamp(x,-1e4,1e4):1.-4.*abs(fract(x/6.2831853)-.5)));if(response_mode>=3.5)w=1.0/max(abs(x),max(denominator_floor,.001));float a=radians(base_rotation+twist_amplitude*clamp(strength_multiplier,-100.,100.)*w);float ca=cos(a),sa=sin(a);vec2 v=mat2(ca,sa,-sa,ca)*q;return MakerB309RadiallyModulatedRotation2D(v+center,r,a,r>0.?atan(v.y,v.x):0.);
}

struct MakerShape4 {float residual; float interior_mask; float contour; float first_focal_distance; float second_focal_distance; float distance_product;};
MakerShape4 maker_cassini_oval_field_2d(vec2 position,vec2 center,float focal_half_separation,float product_radius,float orientation,float contour_width){
vec2 q=clamp(position-center,vec2(-1e6),vec2(1e6));float c=cos(orientation),s=sin(orientation);q=mat2(c,-s,s,c)*q;vec2 f=vec2(focal_half_separation,0.);float a=length(q-f),b=length(q+f),p=a*b,d=sqrt(p)-product_radius;return MakerShape4(d,step(d,0.),1.-smoothstep(0.,contour_width,abs(d)),a,b,p);
}
float maker_callable_112_0(vec3 maker_position);
float maker_field2d_112_6(vec2 p);
float maker_callable_112_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_cassini_oval_field_2d((maker_position).xy,vec2(0.5),u_n112_focal_half_separation,u_n112_product_radius,u_n112_orientation,u_n112_contour_width).residual;}
float maker_field2d_112_6(vec2 p){return maker_callable_112_0(vec3(p,0.0));}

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
  vec2 v86_p0=maker_b309_radially_modulated_rotation_2d(maker_uv,vec2(0.0),0.0,1.0,u_n86_base_rotation,u_n86_twist_amplitude,u_n86_radial_frequency,u_n86_animation_speed,u_n86_phase,u_n86_radial_scale,u_n86_response_mode,u_n86_radial_exponent,u_n86_denominator_floor,u_time).rotated_position;
  vec2 v20_p1=vec2((maker_field2d_112_6(v86_p0+vec2(u_n20_epsilon,0.0))-maker_field2d_112_6(v86_p0-vec2(u_n20_epsilon,0.0)))/(2.0*max(u_n20_epsilon,0.00001)),(maker_field2d_112_6(v86_p0+vec2(0.0,u_n20_epsilon))-maker_field2d_112_6(v86_p0-vec2(0.0,u_n20_epsilon)))/(2.0*max(u_n20_epsilon,0.00001)));
  vec2 v59_p0=maker_stagger_progressive(v20_p1,vec2(u_n59_cell_width,u_n59_cell_height),u_n59_row_offset,u_n59_stagger_axis,u_n59_stagger_mode,u_n59_random_seed,true);
  vec3 v22_p0=maker_y_generalized_ruled_surface_mapping_3d(v59_p0,u_n22_radius_a,u_n22_radius_b,u_n22_height,u_n22_twist,u_n22_pitch).point;
  fragColor=vec4(clamp(v22_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
