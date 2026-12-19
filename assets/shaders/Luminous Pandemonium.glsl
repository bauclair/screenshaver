#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Rotational Fold 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Trigonometric Interference Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Luminance-Based Color Quantization — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Toroidal Coordinate Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Simplex Gradient Noise 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":62,"module_id":"screenshaver.coordinates.iterative_rotational_fold_3d","name":"Iterative Rotational Fold 3D"},{"id":73,"module_id":"screenshaver.fields.trigonometric_interference_field_3d","name":"Trigonometric Interference Field 3D"},{"id":104,"module_id":"screenshaver.color.luminance_based_color_quantization","name":"Luminance-Based Color Quantization"},{"id":182,"module_id":"screenshaver.coordinates.toroidal_coordinate_mapping_3d","name":"Toroidal Coordinate Mapping 3D"},{"id":191,"module_id":"screenshaver.noise.simplex_gradient_noise_3d","name":"Simplex Gradient Noise 3D"}],"connections":[{"from":{"node":62,"id":"folded","name":"Folded Position","ty":"vec3"},"to":{"node":182,"id":"center","name":"Center","ty":"vec3"}},{"from":{"node":73,"id":"components","name":"Interference Components","ty":"vec3"},"to":{"node":62,"id":"translation_modulation","name":"Translation Modulation","ty":"vec3"}},{"from":{"node":104,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":182,"id":"centerline","name":"Centerline Position","ty":"vec3"},"to":{"node":191,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":191,"id":"gradient","name":"Gradient","ty":"vec3"},"to":{"node":104,"id":"source_color","name":"Source Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n62_iterations = 8e0;
const float u_n62_angle_x = 0e0;
const float u_n62_angle_y = 0e0;
const float u_n62_angle_z = 0e0;
const float u_n62_speed_x = 0e0;
const float u_n62_speed_y = 1.5e1;
const float u_n62_speed_z = -4.285713e0;
const float u_n62_fold_axes = 5e0;
const float u_n62_translation_x = -5e-1;
const float u_n62_translation_y = 0e0;
const float u_n62_translation_z = -5e-1;
const float u_n62_iteration_scale = 1e0;
const float u_n62_transformation_order = 0e0;
const float u_n62_translation_progression = 1e0;
const float u_n62_repetition_axes = 0e0;
const float u_n62_period_x = 2e0;
const float u_n62_period_y = 2e0;
const float u_n62_period_z = 2e0;
const float u_n62_plane_sequence = 0e0;
const float u_n62_inactive_translation = 0e0;
const float u_n73_primary_frequency = 1e0;
const float u_n73_secondary_frequency = 1.5e0;
const float u_n73_primary_function = 1e0;
const float u_n73_secondary_function = 0e0;
const float u_n73_rotation_x = 3e1;
const float u_n73_rotation_y = 4.5e1;
const float u_n73_rotation_z = 1.5e1;
const float u_n73_primary_speed = 0e0;
const float u_n73_secondary_speed = 2e-1;
const float u_n73_phase_offset = 0e0;
const float u_n73_coordinate_relationship = 1e0;
const float u_n104_levels = 5e0;
const float u_n104_strength = 1e0;
const float u_n182_major_radius = 2e0;
const float u_n182_axis = 2e0;
const float u_n182_major_offset = 0e0;
const float u_n182_minor_offset = 0e0;
const float u_n191_frequency = 4e0;
const float u_n191_amplitude = 1e0;
const float u_n191_seed = 1e0;
const float u_n191_x_animation_speed = 0e0;
const float u_n191_y_animation_speed = 0e0;
const float u_n191_z_animation_speed = 2.5e-1;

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
vec3 maker_iterative_rotational_fold(vec3 p,float iterations,vec3 angles,vec3 speeds,float time,float axes,vec3 translation,float scale,float order,vec3 rotation_modulation,vec3 translation_modulation,float progression,float repeat_axes,vec3 period,float sequence,float inactive_translation){
    vec3 a=radians(mod(angles+speeds*time+rotation_modulation,360.0));
    vec3 c=cos(a),s=sin(a);
    int count=int(clamp(floor(iterations+0.5),1.0,32.0));
    int mode=int(clamp(floor(axes+0.5),0.0,7.0));
    bool fx=mode==1||mode==4||mode==5||mode==7;
    bool fy=mode==2||mode==4||mode==6||mode==7;
    bool fz=mode==3||mode==5||mode==6||mode==7;
    float ratio=clamp(progression,0.1,2.0);
    float multiplier=1.0;
    for(int i=0;i<32;++i){
        if(i>=count) break;
        int m=int(clamp(floor(repeat_axes+0.5),0.0,7.0));
        if(m==1||m==4||m==5||m==7) p.x=mod(p.x+0.5*period.x,period.x)-0.5*period.x;
        if(m==2||m==4||m==6||m==7) p.y=mod(p.y+0.5*period.y,period.y)-0.5*period.y;
        if(m==3||m==5||m==6||m==7) p.z=mod(p.z+0.5*period.z,period.z)-0.5*period.z;
        if(sequence>.5){int seq=int(sequence+.5);int cycle=int(mod(float(i),3.0));int plane=seq==1?cycle:seq==2?2-cycle:seq-3;vec3 q=plane==0?p:plane==1?p.yzx:p.zxy;float co=plane==0?c.z:plane==1?c.x:c.y;float si=plane==0?s.z:plane==1?s.x:s.y;if(order<.5)q.xy=vec2(co*q.x-si*q.y,si*q.x+co*q.y);q.xy=abs(q.xy);q*=clamp(scale,.25,4.0);q.z+=inactive_translation*multiplier;if(order>=.5)q.xy=vec2(co*q.x-si*q.y,si*q.x+co*q.y);p=plane==0?q:plane==1?q.zxy:q.yzx;p+=(translation+translation_modulation)*multiplier;multiplier*=ratio;continue;}
        if(order<0.5){
        p=vec3(p.x,c.x*p.y-s.x*p.z,s.x*p.y+c.x*p.z);
        p=vec3(c.y*p.x+s.y*p.z,p.y,-s.y*p.x+c.y*p.z);
        p=vec3(c.z*p.x-s.z*p.y,s.z*p.x+c.z*p.y,p.z);
        }
        if(fx) p.x=abs(p.x);
        if(fy) p.y=abs(p.y);
        if(fz) p.z=abs(p.z);
        p*=clamp(scale,0.25,4.0);
        p+=(translation+translation_modulation)*multiplier;
        multiplier*=ratio;
        if(order>=0.5){
        p=vec3(p.x,c.x*p.y-s.x*p.z,s.x*p.y+c.x*p.z);
        p=vec3(c.y*p.x+s.y*p.z,p.y,-s.y*p.x+c.y*p.z);
        p=vec3(c.z*p.x-s.z*p.y,s.z*p.x+c.z*p.y,p.z);
        }
    }
    return p;
}
float maker_rot_fold_scale(float s,float n){return pow(clamp(s,0.25,4.0),clamp(floor(n+0.5),1.0,32.0));}
float maker_rot_fold_translation_multiplier(float r,float n){return pow(clamp(r,0.1,2.0),clamp(floor(n+0.5),1.0,32.0)-1.0);}
vec3 maker_interference_rx(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(p.x,c*p.y-s*p.z,s*p.y+c*p.z);}
vec3 maker_interference_ry(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(c*p.x+s*p.z,p.y,-s*p.x+c*p.z);}
vec3 maker_interference_rz(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(c*p.x-s*p.y,s*p.x+c*p.y,p.z);}
vec3 maker_interference_components(vec3 p,float t,float fm,float pm,float f1,float f2,float m1,float m2,float rx,float ry,float rz,float s1,float s2,float phase,float relationship){
  vec3 r=radians(vec3(rx,ry,rz));
  vec3 a=p,b=p;
  if(relationship>=0.5){
    vec3 rotated=maker_interference_rz(maker_interference_ry(maker_interference_rx(p,r.x),r.y),r.z);
    if(relationship<1.5) b=rotated;
    else {a=rotated;b=maker_interference_rx(maker_interference_ry(maker_interference_rz(p,-r.z),-r.y),-r.x);}
  }
  vec3 u=a*(f1*fm)+vec3(t*s1),v=b*(f2*fm)+vec3(t*s2+radians(phase)+pm);
  return (m1<0.5?sin(u):cos(u))*(m2<0.5?sin(v):cos(v));
}
float maker_interference_mean(vec3 c){return clamp((c.x+c.y+c.z)/3.0,-1.0,1.0);}
struct MakerAE_luminance_based_color_quantization {vec3 color;float luminance;};
MakerAE_luminance_based_color_quantization maker_ae_luminance_based_color_quantization(vec3 source_color,float levels,float strength){vec3 w=vec3(.2126,.7152,.0722);float y=max(dot(source_color,w),0.),n=max(1.,floor(levels+.5)-1.),v=floor(clamp(y,0.,1.)*n+.5)/n;return MakerAE_luminance_based_color_quantization(mix(source_color,source_color*v/max(y,1e-6),strength),v);
}
struct MakerTCM3 {vec2 cross_section;vec3 toroidal;vec3 centerline;};
MakerTCM3 maker_tcm3(vec3 p,vec3 c,float mult,float radius,float axis,float mo,float mi){
 if(any(isnan(p))||any(isinf(p)))p=vec3(0.0);
 if(any(isnan(c))||any(isinf(c)))c=vec3(0.0);
 if(isnan(mult)||isinf(mult))mult=1.0;
 c=clamp(c,vec3(-1e6),vec3(1e6));vec3 v=clamp(p,vec3(-1e6),vec3(1e6))-c;
 vec3 q=axis<0.5?v.yzx:(axis<1.5?v.zxy:v);
 float r=clamp(radius*clamp(mult,0.0,100.0),0.001,10000.0),rho=length(q.xy);
 vec2 radial=rho>1e-8?q.xy/rho:vec2(1.0,0.0);
 vec2 cs=vec2(rho-r,q.z);float d=length(cs);
 float a=rho>1e-8?atan(radial.y,radial.x):0.0;
 float b=d>1e-8?atan(cs.y,cs.x):0.0;
 vec3 line=vec3(radial*r,0.0);line=axis<0.5?line.zxy:(axis<1.5?line.yzx:line);
 const float tau=6.28318530718;const float pi=3.14159265359;
 a=mod(a+radians(mo)+pi,tau)-pi;b=mod(b+radians(mi)+pi,tau)-pi;
 return MakerTCM3(cs,vec3(a,b,d),c+line);
}
#if __VERSION__ < 130
float maker_b309_legacy(vec3 key) {
    vec3 q = fract(key * vec3(0.1031,0.1030,0.0973) + vec3(0.31,0.57,0.73));
    q += dot(q, q.yzx+19.19);
    return fract((q.x+q.y)*q.z);
}
vec3 maker_b309_grad(ivec3 i,float seed) {
    vec3 key=mod(vec3(i),4093.0)+vec3(mod(seed,256.0),floor(seed/256.0),0.0);
    float z=2.0*maker_b309_legacy(key)-1.0;
    float angle=6.2831853*maker_b309_legacy(key+vec3(17.0,31.0,11.0));
    return vec3(sqrt(max(0.0,1.0-z*z))*vec2(cos(angle),sin(angle)),z);
}
struct MakerB309SimplexGradientNoise3D {float signed_noise;float normalized_noise;vec3 gradient;float gradient_magnitude;};
MakerB309SimplexGradientNoise3D maker_b309_simplex_gradient_noise_3d(vec3 position,float frequency_multiplier,float time_offset,float frequency,float amplitude,float seed,float x_animation_speed,float y_animation_speed,float z_animation_speed,float tm){
float freq=frequency*clamp(frequency_multiplier,0.,100.);vec3 q=clamp(position*freq+vec3(x_animation_speed,y_animation_speed,z_animation_speed)*(tm+time_offset),-1e6,1e6);if(any(isnan(q))||any(isinf(q)))return MakerB309SimplexGradientNoise3D(0.,.5,vec3(0),0.);vec3 cell=floor(q+dot(q,vec3(1./3.)));vec3 x=q-cell+dot(cell,vec3(1./6.));vec3 a=vec3(0),b=vec3(1);if(x.x>=x.y){if(x.y>=x.z){a.x=1.;b.z=0.;}else if(x.x>=x.z){a.x=1.;b.y=0.;}else{a.z=1.;b.y=0.;}}else{if(x.x>=x.z){a.y=1.;b.z=0.;}else if(x.y>=x.z){a.y=1.;b.x=0.;}else{a.z=1.;b.x=0.;}}float n=0.;vec3 g=vec3(0);for(int i=0;i<4;i++){vec3 o=i==0?vec3(0):(i==1?a:(i==2?b:vec3(1)));vec3 d=x-o+float(i)/6.;float w=max(0.,.6-dot(d,d));vec3 h=maker_b309_grad(ivec3(cell+o),floor(seed));float z=dot(h,d);float w3=w*w*w;n+=w3*w*z;g+=w3*w*h-8.*w3*z*d;}n*=32.*amplitude;g*=32.*amplitude*freq;return MakerB309SimplexGradientNoise3D(n,clamp(.5+.5*n,0.,1.),g,length(g));
}
#else
uint maker_b309_hash(uint x){x^=x>>16u;x*=0x7feb352du;x^=x>>15u;x*=0x846ca68bu;return x^(x>>16u);}vec3 maker_b309_grad(ivec3 i,uint s){uint h=maker_b309_hash(uint(i.x)^maker_b309_hash(uint(i.y))^maker_b309_hash(uint(i.z)+s));float z=2.*float(h&65535u)/65535.-1.;float a=6.2831853*float(h>>16u)/65536.;return vec3(sqrt(max(0.,1.-z*z))*vec2(cos(a),sin(a)),z);}
struct MakerB309SimplexGradientNoise3D {float signed_noise;float normalized_noise;vec3 gradient;float gradient_magnitude;};
MakerB309SimplexGradientNoise3D maker_b309_simplex_gradient_noise_3d(vec3 position,float frequency_multiplier,float time_offset,float frequency,float amplitude,float seed,float x_animation_speed,float y_animation_speed,float z_animation_speed,float tm){
float freq=frequency*clamp(frequency_multiplier,0.,100.);vec3 q=clamp(position*freq+vec3(x_animation_speed,y_animation_speed,z_animation_speed)*(tm+time_offset),-1e6,1e6);if(any(isnan(q))||any(isinf(q)))return MakerB309SimplexGradientNoise3D(0.,.5,vec3(0),0.);vec3 cell=floor(q+dot(q,vec3(1./3.)));vec3 x=q-cell+dot(cell,vec3(1./6.));vec3 a=vec3(0),b=vec3(1);if(x.x>=x.y){if(x.y>=x.z){a.x=1.;b.z=0.;}else if(x.x>=x.z){a.x=1.;b.y=0.;}else{a.z=1.;b.y=0.;}}else{if(x.x>=x.z){a.y=1.;b.z=0.;}else if(x.y>=x.z){a.y=1.;b.x=0.;}else{a.z=1.;b.x=0.;}}float n=0.;vec3 g=vec3(0);for(int i=0;i<4;i++){vec3 o=i==0?vec3(0):(i==1?a:(i==2?b:vec3(1)));vec3 d=x-o+float(i)/6.;float w=max(0.,.6-dot(d,d));vec3 h=maker_b309_grad(ivec3(cell+o),uint(seed));float z=dot(h,d);float w3=w*w*w;n+=w3*w*z;g+=w3*w*h-8.*w3*z*d;}n*=32.*amplitude;g*=32.*amplitude*freq;return MakerB309SimplexGradientNoise3D(n,clamp(.5+.5*n,0.,1.),g,length(g));
}
#endif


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
  vec3 v73_p3=maker_interference_components(vec3(maker_uv,0.0),u_time,1.0,0.0,u_n73_primary_frequency,u_n73_secondary_frequency,u_n73_primary_function,u_n73_secondary_function,u_n73_rotation_x,u_n73_rotation_y,u_n73_rotation_z,u_n73_primary_speed,u_n73_secondary_speed,u_n73_phase_offset,u_n73_coordinate_relationship);
  vec3 v62_p0=maker_iterative_rotational_fold(vec3(maker_uv,0.0),u_n62_iterations,vec3(u_n62_angle_x,u_n62_angle_y,u_n62_angle_z),vec3(u_n62_speed_x,u_n62_speed_y,u_n62_speed_z),u_time,u_n62_fold_axes,vec3(u_n62_translation_x,u_n62_translation_y,u_n62_translation_z),u_n62_iteration_scale,u_n62_transformation_order,vec3(0.0),v73_p3,u_n62_translation_progression,u_n62_repetition_axes,vec3(u_n62_period_x,u_n62_period_y,u_n62_period_z),u_n62_plane_sequence,u_n62_inactive_translation);
  vec3 v182_p2=maker_tcm3(vec3(maker_uv,0.0),v62_p0,1.0,u_n182_major_radius,u_n182_axis,u_n182_major_offset,u_n182_minor_offset).centerline;
  vec3 v191_p2=maker_b309_simplex_gradient_noise_3d(v182_p2,1.0,0.0,u_n191_frequency,u_n191_amplitude,u_n191_seed,u_n191_x_animation_speed,u_n191_y_animation_speed,u_n191_z_animation_speed,u_time).gradient;
  vec3 v104_p0=maker_ae_luminance_based_color_quantization(v191_p2,u_n104_levels,u_n104_strength).color;
  fragColor=vec4(clamp(v104_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
