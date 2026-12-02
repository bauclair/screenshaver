#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Primary Spectrum Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Rotational Fold 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Coupled Trigonometric Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n23_scale = 1e0;
const float u_n23_offset = 0e0;
const float u_n23_speed = 0e0;
const vec3 u_n23_color_a = vec3(9.461016e-1,2.7659574e-1,8.8083553e-1);
const vec3 u_n23_color_b = vec3(2.179805e-1,1.7946067e-1,9.013249e-2);
const vec3 u_n23_color_c = vec3(6.9037807e-1,7.495439e-1,1.6492502e-1);
const vec3 u_n23_color_d = vec3(8.04372e-1,7.620397e-1,7.4093506e-2);
const vec3 u_n23_color_e = vec3(7.197939e-1,8.3888155e-1,5.123514e-1);
const float u_n53_iterations = 8e0;
const float u_n53_angle_x = 0e0;
const float u_n53_angle_y = 0e0;
const float u_n53_angle_z = 0e0;
const float u_n53_speed_x = 0e0;
const float u_n53_speed_y = 1.5e1;
const float u_n53_speed_z = 3e1;
const float u_n53_fold_axes = 5e0;
const float u_n53_translation_x = -5e-1;
const float u_n53_translation_y = 0e0;
const float u_n53_translation_z = -5e-1;
const float u_n53_iteration_scale = 1e0;
const float u_n53_transformation_order = 0e0;
const float u_n53_translation_progression = 1e0;
const float u_n53_repetition_axes = 0e0;
const float u_n53_period_x = 0e0;
const float u_n53_period_y = 0e0;
const float u_n53_period_z = 0e0;
const float u_n53_plane_sequence = 0e0;
const float u_n53_inactive_translation = 0e0;
const float u_n191_frequency = 4e0;
const float u_n191_coupling = 1e0;
const float u_n191_coupling_frequency = 1e0;
const float u_n191_speed = 0e0;
const float u_n191_phase = 0e0;
const float u_n191_outer_function = 0e0;
const float u_n191_inner_function = 0e0;
const float u_n191_direction = 0e0;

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
vec3 maker_primary_spectrum_palette(float phase,float scale,float offset,float speed,vec3 a,vec3 b,vec3 c,vec3 d,vec3 e){
 float x=fract(phase*scale+offset+u_time*speed)*5.0;
 float i=floor(x);
 float f=fract(x);f=f*f*(3.0-2.0*f);
 if(i<1.0)return mix(a,b,f);
 if(i<2.0)return mix(b,c,f);
 if(i<3.0)return mix(c,d,f);
 if(i<4.0)return mix(d,e,f);
 return mix(e,a,f);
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
        if(sequence>.5){int seq=int(sequence+.5);int plane=seq==1?i%3:seq==2?2-i%3:seq-3;vec3 q=plane==0?p:plane==1?p.yzx:p.zxy;float co=plane==0?c.z:plane==1?c.x:c.y;float si=plane==0?s.z:plane==1?s.x:s.y;if(order<.5)q.xy=vec2(co*q.x-si*q.y,si*q.x+co*q.y);q.xy=abs(q.xy);q*=clamp(scale,.25,4.0);q.z+=inactive_translation*multiplier;if(order>=.5)q.xy=vec2(co*q.x-si*q.y,si*q.x+co*q.y);p=plane==0?q:plane==1?q.zxy:q.yzx;p+=(translation+translation_modulation)*multiplier;multiplier*=ratio;continue;}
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
vec3 maker_coupled_trig(vec3 p,float t,float k,float a,float h,float speed,float phase,float outer_mode,float inner_mode,float direction){
 vec3 neighbor=direction<0.5?p.yzx:p.zxy;
 vec3 inner=inner_mode<0.5?sin(h*neighbor):cos(h*neighbor);
 vec3 angle=k*p+a*inner+vec3(radians(phase)+speed*t);
 return outer_mode<0.5?sin(angle):cos(angle);
}
float maker_coupled_trig_mean(vec3 q){return clamp(dot(q,vec3(1.0/3.0)),-1.0,1.0);}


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
  vec3 v53_p3=(maker_iterative_rotational_fold(vec3(maker_uv,0.0),u_n53_iterations,vec3(u_n53_angle_x,u_n53_angle_y,u_n53_angle_z),vec3(u_n53_speed_x,u_n53_speed_y,u_n53_speed_z),u_time,u_n53_fold_axes,vec3(u_n53_translation_x,u_n53_translation_y,u_n53_translation_z),u_n53_iteration_scale,u_n53_transformation_order,vec3(0.0),vec3(0.0),u_n53_translation_progression,u_n53_repetition_axes,vec3(u_n53_period_x,u_n53_period_y,u_n53_period_z),u_n53_plane_sequence,u_n53_inactive_translation)/maker_rot_fold_scale(u_n53_iteration_scale,u_n53_iterations));
  float v191_p0=maker_coupled_trig_mean(maker_coupled_trig(v53_p3,u_time,u_n191_frequency,u_n191_coupling,u_n191_coupling_frequency,u_n191_speed,u_n191_phase,u_n191_outer_function,u_n191_inner_function,u_n191_direction));
  vec3 v23_p0=maker_primary_spectrum_palette(v191_p0,u_n23_scale,u_n23_offset,u_n23_speed,u_n23_color_a,u_n23_color_b,u_n23_color_c,u_n23_color_d,u_n23_color_e);
  fragColor=vec4(clamp(v23_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
