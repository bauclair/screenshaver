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
 * Radially Modulated Angular Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Möbius Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Conoscopic Interference Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":2,"module_id":"screenshaver.coordinates.radially_modulated_affine_warp_2d","name":"Radially Modulated Affine Warp 2D"},{"id":11,"module_id":"screenshaver.coordinates.staggered_grid_coordinates_2d","name":"Staggered Grid Coordinates 2D"},{"id":18,"module_id":"screenshaver.coordinates.radially_modulated_angular_warp_2d","name":"Radially Modulated Angular Warp 2D"},{"id":20,"module_id":"screenshaver.coordinates.mobius_coordinate_transformation_2d","name":"Möbius Coordinate Transformation 2D"},{"id":26,"module_id":"screenshaver.fields.conoscopic_interference_field_2d","name":"Conoscopic Interference Field 2D"}],"connections":[{"from":{"node":2,"id":"local_shear","name":"Local Shear","ty":"vec2"},"to":{"node":20,"id":"d","name":"Coefficient D","ty":"vec2"}},{"from":{"node":11,"id":"local","name":"Local Position","ty":"vec2"},"to":{"node":26,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":18,"id":"warped_position","name":"Warped Position","ty":"vec2"},"to":{"node":20,"id":"c","name":"Coefficient C","ty":"vec2"}},{"from":{"node":20,"id":"transformed","name":"Transformed Position","ty":"vec2"},"to":{"node":11,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":26,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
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
const float u_n11_stagger_axis = 0e0;
const float u_n11_stagger_mode = 0e0;
const float u_n11_random_seed = 1e0;
const float u_n18_amplitude = 1.0384615e1;
const float u_n18_primary_frequency = 7.789174e0;
const float u_n18_secondary_frequency = 1.5940171e1;
const float u_n18_primary_speed = 1.3418803e0;
const float u_n18_secondary_speed = 1.9886041e0;
const float u_n18_reference_radius = 1e0;
const float u_n18_exponent = 2.362678e0;
const float u_n18_phase = 0e0;
const float u_n20_a_real = 1e0;
const float u_n20_a_imaginary = 0e0;
const float u_n20_b_real = 0e0;
const float u_n20_b_imaginary = 0e0;
const float u_n20_c_real = 0e0;
const float u_n20_c_imaginary = 0e0;
const float u_n20_d_real = 1e0;
const float u_n20_d_imaginary = 0e0;
const float u_n20_denominator_floor = 1e-6;
const float u_n20_maximum_output = 1e4;
const float u_n26_retardation_nm = 2.0892857e4;
const float u_n26_angular_scale = 1e0;
const float u_n26_axis_angle = -1.3071428e2;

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
struct MakerPolarWarp {vec2 warped_position; vec2 polar_coordinates; float angular_displacement; float radius; float radial_envelope;};
MakerPolarWarp maker_polar_warp(vec2 p,vec2 c,float offset,float amp,float k,float q,float s1,float s2,float ref_r,float exponent,float phase,float tm){
 if(any(isnan(c))||any(isinf(c))) c=vec2(0.0); c=clamp(c,vec2(-1e8),vec2(1e8));
 if(any(isnan(p))||any(isinf(p))) p=c;
 vec2 v=clamp(p-c,vec2(-1e8),vec2(1e8)); float r=length(v);
 float t=tm+offset; if(isnan(t)||isinf(t)) t=0.0; t=clamp(t,-1e8,1e8);
 float env=pow(clamp(1.0-r/max(ref_r,0.001),0.0,1.0),max(exponent,0.1));
 float delta=radians(amp)*env*sin(k*r*sin(q*r+s1*t)+s2*t+radians(phase));
 float a=cos(delta),b=sin(delta); vec2 w=mat2(a,b,-b,a)*v;
 float theta=r>0.0?atan(w.y,w.x):0.0;
 return MakerPolarWarp(c+w,vec2(theta,r),delta,r,env);
}
struct MakerMobiusResult {vec2 p;float mag;float angle;float scale;float valid;};
vec2 maker_mobius_mul(vec2 a,vec2 b){return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);}
vec2 maker_mobius_coeff(vec2 a,vec2 fallback){return all(isnan(a))?fallback:a;}
MakerMobiusResult maker_mobius(vec2 z,vec2 a,vec2 b,vec2 c,vec2 d,float ar,float ai,float br,float bi,float cr,float ci,float dr,float di,float eps,float cap){
 MakerMobiusResult bad=MakerMobiusResult(vec2(0.0),0.0,0.0,0.0,0.0);
 a=maker_mobius_coeff(a,vec2(ar,ai));b=maker_mobius_coeff(b,vec2(br,bi));c=maker_mobius_coeff(c,vec2(cr,ci));d=maker_mobius_coeff(d,vec2(dr,di));
 if(any(isnan(z))||any(isinf(z))||any(isnan(a))||any(isinf(a))||any(isnan(b))||any(isinf(b))||any(isnan(c))||any(isinf(c))||any(isnan(d))||any(isinf(d)))return bad;
 if(any(greaterThan(abs(z),vec2(1e8))))return bad;
 float s=max(max(max(abs(a.x),abs(a.y)),max(abs(b.x),abs(b.y))),max(max(abs(c.x),abs(c.y)),max(abs(d.x),abs(d.y))));
 if(s<1e-30)return bad;a/=s;b/=s;c/=s;d/=s;
 vec2 det=maker_mobius_mul(a,d)-maker_mobius_mul(b,c);float dm=length(det);if(dm<=1e-12)return bad;
 vec2 den=maker_mobius_mul(c,z)+d;float dn=length(den);if(dn<eps)return bad;
 vec2 num=maker_mobius_mul(a,z)+b;vec2 p=maker_mobius_mul(num,vec2(den.x,-den.y)/dn)/dn;
 float m=length(p);float sc=dm/(dn*dn);float valid=1.0;
 if(m>cap){p*=cap/m;m=cap;valid=0.0;}if(sc>cap){sc=cap;valid=0.0;}
 return MakerMobiusResult(p,m,m>0.0?atan(p.y,p.x):0.0,sc,valid);
}
struct MakerAC_conoscopic_interference_field_2d{vec3 color;float intensity;float retardation;};
MakerAC_conoscopic_interference_field_2d maker_ac_conoscopic_interference_field_2d(vec2 position,float retardation_nm,float angular_scale,float axis_angle){
vec2 q=clamp(position,-100.,100.)*angular_scale;float r2=dot(q,q);float a=r2>1e-12?atan(q.y,q.x):0.;float opd=retardation_nm*r2/(1.+r2);float s=sin(2.*(a-radians(axis_angle)));vec3 v=sin(3.14159265*opd/vec3(650.,530.,450.));vec3 c=s*s*v*v;return MakerAC_conoscopic_interference_field_2d(c,dot(c,vec3(.2126,.7152,.0722)),opd);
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
  vec2 v18_p0=maker_polar_warp(maker_uv,vec2(0.0),0.0,u_n18_amplitude,u_n18_primary_frequency,u_n18_secondary_frequency,u_n18_primary_speed,u_n18_secondary_speed,u_n18_reference_radius,u_n18_exponent,u_n18_phase,u_time).warped_position;
  vec2 v2_p5=maker_b362_radially_modulated_affine_warp_2d(maker_uv,vec2(0.0),0.0,1.0,u_n2_inner_scale_x,u_n2_inner_scale_y,u_n2_outer_scale_x,u_n2_outer_scale_y,u_n2_horizontal_shear,u_n2_vertical_shear,u_n2_influence_radius,u_n2_falloff_exponent,u_n2_orientation,u_n2_animation_speed,u_n2_falloff_profile,u_n2_warp_strength,u_time).local_shear;
  vec2 v20_p0=maker_mobius(maker_uv,vec2(uintBitsToFloat(0x7fc00000u)),vec2(uintBitsToFloat(0x7fc00000u)),v18_p0,v2_p5,u_n20_a_real,u_n20_a_imaginary,u_n20_b_real,u_n20_b_imaginary,u_n20_c_real,u_n20_c_imaginary,u_n20_d_real,u_n20_d_imaginary,u_n20_denominator_floor,u_n20_maximum_output).p;
  vec2 v11_p0=maker_stagger_progressive(v20_p0,vec2(u_n11_cell_width,u_n11_cell_height),u_n11_row_offset,u_n11_stagger_axis,u_n11_stagger_mode,u_n11_random_seed,true);
  vec3 v26_p0=maker_ac_conoscopic_interference_field_2d(v11_p0,u_n26_retardation_nm,u_n26_angular_scale,u_n26_axis_angle).color;
  fragColor=vec4(clamp(v26_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
