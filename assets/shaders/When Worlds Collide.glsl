#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Affine Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Staggered Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Conoscopic Interference Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Sinusoidal Wave Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":2,"module_id":"screenshaver.coordinates.radially_modulated_affine_warp_2d","name":"Radially Modulated Affine Warp 2D"},{"id":11,"module_id":"screenshaver.coordinates.staggered_grid_coordinates_2d","name":"Staggered Grid Coordinates 2D"},{"id":26,"module_id":"screenshaver.fields.conoscopic_interference_field_2d","name":"Conoscopic Interference Field 2D"},{"id":43,"module_id":"screenshaver.coordinates.iterative_sinusoidal_wave_fold","name":"Iterative Sinusoidal Wave Fold"}],"connections":[{"from":{"node":2,"id":"displacement","name":"Displacement","ty":"vec2"},"to":{"node":11,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":11,"id":"local","name":"Local Position","ty":"vec2"},"to":{"node":43,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":26,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":43,"id":"position","name":"Position","ty":"vec2"},"to":{"node":26,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n2_inner_scale_x = 3e-1;
const float u_n2_inner_scale_y = 1e0;
const float u_n2_outer_scale_x = 1e0;
const float u_n2_outer_scale_y = 1e0;
const float u_n2_horizontal_shear = 5e-1;
const float u_n2_vertical_shear = 0e0;
const float u_n2_influence_radius = 5e-1;
const float u_n2_falloff_exponent = 2e0;
const float u_n2_orientation = 0e0;
const float u_n2_animation_speed = 0e0;
const float u_n2_falloff_profile = 0e0;
const float u_n2_warp_strength = 1e0;
const float u_n11_cell_width = 2.5e-1;
const float u_n11_cell_height = 2.5e-1;
const float u_n11_row_offset = 5e-1;
const float u_n11_stagger_axis = 1e0;
const float u_n11_stagger_mode = 0e0;
const float u_n11_random_seed = 1e0;
const float u_n26_retardation_nm = 4.375e3;
const float u_n26_angular_scale = 1e0;
const float u_n26_axis_angle = 0e0;
const float u_n43_iterations = 7e0;
const float u_n43_frequency = 2.5e0;
const float u_n43_amplitude = 2.6880953e-1;
const float u_n43_speed = 5e-1;
const float u_n43_phase_offset = 6.5e-1;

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
struct MakerB362RadiallyModulatedAffineWarp2D {vec2 warped_coordinates;vec2 displacement;float radial_distance;float modulation_factor;vec2 local_scale;vec2 local_shear;};
MakerB362RadiallyModulatedAffineWarp2D maker_b362_radially_modulated_affine_warp_2d(vec2 position,vec2 center,float time_offset,float strength_multiplier,float inner_scale_x,float inner_scale_y,float outer_scale_x,float outer_scale_y,float horizontal_shear,float vertical_shear,float influence_radius,float falloff_exponent,float orientation,float animation_speed,float falloff_profile,float warp_strength,float tm){
vec2 p=position-center;float r=length(p),x=pow(min(r/influence_radius,1e4),falloff_exponent),m=falloff_profile<.5?1./(1.+x):(falloff_profile<1.5?exp(-x):1.-smoothstep(0.,1.,x)),a=radians(orientation)+(tm+time_offset)*animation_speed;mat2 rot=mat2(cos(a),sin(a),-sin(a),cos(a));vec2 q=transpose(rot)*p,sc=mix(vec2(outer_scale_x,outer_scale_y),vec2(inner_scale_x,inner_scale_y),m),sh=m*vec2(horizontal_shear,vertical_shear);vec2 v=rot*(q*sc+sh*q.yx),d=(v-p)*warp_strength*strength_multiplier;return MakerB362RadiallyModulatedAffineWarp2D(position+d,d,r,m,sc,sh);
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
struct MakerAC_conoscopic_interference_field_2d{vec3 color;float intensity;float retardation;};
MakerAC_conoscopic_interference_field_2d maker_ac_conoscopic_interference_field_2d(vec2 position,float retardation_nm,float angular_scale,float axis_angle){
vec2 q=clamp(position,-100.,100.)*angular_scale;float r2=dot(q,q);float a=r2>1e-12?atan(q.y,q.x):0.;float opd=retardation_nm*r2/(1.+r2);float s=sin(2.*(a-radians(axis_angle)));vec3 v=sin(3.14159265*opd/vec3(650.,530.,450.));vec3 c=s*s*v*v;return MakerAC_conoscopic_interference_field_2d(c,dot(c,vec3(.2126,.7152,.0722)),opd);
}
vec2 maker_iterative_sinusoidal_wave_fold(vec2 p,float time,float iterations,float frequency,float amplitude,float speed,float phase_offset){vec2 q=p;int count=clamp(int(floor(iterations+0.5)),1,8);float t=time*speed;for(int j=0;j<8;j++){if(j>=count)break;float layer=float(j)+1.0;float fx=frequency*(1.0+0.38*layer);float fy=frequency*(1.0+0.27*layer);float wave=sin(q.x*fx+t+layer*phase_offset)*cos(q.y*fy-t*0.7+layer*0.43);q.y+=amplitude*wave/(1.0+0.24*layer);}return q;}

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
  vec2 v2_p1=maker_b362_radially_modulated_affine_warp_2d(maker_uv,vec2(0.0),0.0,1.0,u_n2_inner_scale_x,u_n2_inner_scale_y,u_n2_outer_scale_x,u_n2_outer_scale_y,u_n2_horizontal_shear,u_n2_vertical_shear,u_n2_influence_radius,u_n2_falloff_exponent,u_n2_orientation,u_n2_animation_speed,u_n2_falloff_profile,u_n2_warp_strength,u_time).displacement;
  vec2 v11_p0=maker_stagger_progressive(v2_p1,vec2(u_n11_cell_width,u_n11_cell_height),u_n11_row_offset,u_n11_stagger_axis,u_n11_stagger_mode,u_n11_random_seed,true);
  vec2 v43_p0=maker_iterative_sinusoidal_wave_fold(v11_p0,u_time,u_n43_iterations,u_n43_frequency,u_n43_amplitude,u_n43_speed,u_n43_phase_offset);
  vec3 v26_p0=maker_ac_conoscopic_interference_field_2d(v43_p0,u_n26_retardation_nm,u_n26_angular_scale,u_n26_axis_angle).color;
  fragColor=vec4(clamp(v26_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
