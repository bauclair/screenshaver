#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Angular Wave Background — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Inversion Fold 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Value Noise 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n7_speed = 1e0;
const float u_n7_scale = 1e0;
const vec3 u_n7_color_a = vec3(7.964168e-1,8.852436e-1,7.0224386e-1);
const vec3 u_n7_color_b = vec3(4.4879696e-1,3.76617e-2,8.1225765e-1);
const vec3 u_n7_color_c = vec3(8.6965954e-1,6.304584e-1,6.4798003e-1);
const vec3 u_n7_color_d = vec3(2.14208e-2,3.8473487e-1,7.377564e-1);
const float u_n29_iterations = 5e0;
const float u_n29_fold_center = 3.5e-1;
const float u_n29_inversion = 9e-1;
const float u_n29_radius_floor = 1.5e-1;
const float u_n29_offset = 6.5e-1;
const float u_n29_fold_convention = 0e0;
const float u_n29_translation_profile = 0e0;
const float u_n29_initial_reflection = 0e0;
const float u_n29_transform_order = 0e0;
const float u_n29_permutation = 0e0;
const float u_n73_epsilon = 5e-3;
const float u_n73_strength = 1e0;
const float u_n121_scale = 4e0;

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
vec3 maker_angular_waves(vec3 direction,float time,float frequency,vec3 a,vec3 b,vec3 c,vec3 d){
 vec3 ray=normalize(direction);
 float angle=atan(ray.x,ray.z)*frequency;
 float k=clamp(ray.y*0.5+0.5,0.0,1.0);
 float mask=1.0-smoothstep(0.5,0.8,k);
 float w1=sin(angle*2.0+time)*sin(angle*10.0+time)*sin(angle*4.0);
 float w2=sin(angle*10.0+time+10.0)*sin(angle*2.0+time+10.0)*sin(angle*6.0+10.0);
 float w3=sin(angle*5.0+time+20.0)*sin(angle*3.0+time+30.0)*sin(angle*8.0+20.0);
 float w4=sin(angle*3.0+time+30.0)*sin(angle*5.0+time+20.0)*sin(angle*10.0+30.0);
 return max(vec3(0.0),vec3(1.0-k)+mask*(w1*a+w2*b+w3*c+w4*d));
}
struct MakerInversionResult { vec3 position; float scale; float log_scale; };
MakerInversionResult maker_modulated_inversion(vec3 p,float count,float center,float gain,float radius_floor,float shift,float cm,float gm,float tm,float convention,float profile,float reflection,vec3 axis_gain,vec3 axis_translation,float transform_order,float permutation){
 float c=clamp(center+cm,-3.0,3.0),g=clamp(gain+gm,0.0,10.0),b=clamp(shift+tm,-10.0,10.0);
 float rf=clamp(radius_floor,0.001,2.0);
 vec3 q=reflection<0.5?p:(reflection<1.5?abs(p):-abs(p));
 vec3 translation=profile<0.5?vec3(b,b*0.73,b*1.19):vec3(b);
 float ls=0.0;
 int n=int(clamp(floor(count+0.5),1.0,32.0));
 for(int i=0;i<32;++i){
  if(i>=n)break;
  vec3 v=convention<0.5?abs(q-vec3(c)):abs(q)-vec3(c);
  if(transform_order>=0.5)v=q;
  float factor=g/max(dot(v,v),rf*rf);
  ls+=log(max(factor,1e-35));
  vec3 delta=clamp(axis_translation,vec3(-10.0),vec3(10.0));
  vec3 next=transform_order<0.5?abs(v)*factor-translation+delta:abs(v*factor-translation+delta);
  next*=clamp(axis_gain,vec3(-10.0),vec3(10.0));
  int perm=int(clamp(floor(permutation+0.5),0.0,5.0));
  if(perm==1)next=next.xzy;
  else if(perm==2)next=next.yxz;
  else if(perm==3)next=next.yzx;
  else if(perm==4)next=next.zxy;
  else if(perm==5)next=next.zyx;
  q=clamp(next,vec3(-10000.0),vec3(10000.0));
 }
 return MakerInversionResult(q,g<=0.0?0.0:exp(clamp(ls,-80.0,80.0)),g<=0.0?-80.0:ls);
}
float maker_value_hash(ivec2 p){uvec2 q=uvec2(p);uint h=q.x*1597334677u+q.y*3812015801u+1013904223u;h^=h>>16;h*=2246822519u;h^=h>>13;return float(h&0x00ffffffu)/16777215.0;}
float maker_value_lattice(vec2 p){ivec2 cell=ivec2(floor(p));vec2 f=fract(p);vec2 w=f*f*f*(f*(f*6.0-15.0)+10.0);float lo=mix(maker_value_hash(cell),maker_value_hash(cell+ivec2(1,0)),w.x);float hi=mix(maker_value_hash(cell+ivec2(0,1)),maker_value_hash(cell+ivec2(1,1)),w.x);return mix(lo,hi,w.y);}
float maker_callable_121_0(vec3 maker_position);
float maker_field2d_121_1(vec2 p);
float maker_callable_121_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_value_lattice((maker_position).xy*u_n121_scale+vec2(u_time*0.17,-u_time*0.11));}
float maker_field2d_121_1(vec2 p){return maker_callable_121_0(vec3(p,0.0));}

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
  vec3 v73_p0=normalize(vec3(-u_n73_strength*(maker_field2d_121_1(maker_uv+vec2(u_n73_epsilon,0.0))-maker_field2d_121_1(maker_uv-vec2(u_n73_epsilon,0.0)))/(2.0*max(u_n73_epsilon,0.00001)),-u_n73_strength*(maker_field2d_121_1(maker_uv+vec2(0.0,u_n73_epsilon))-maker_field2d_121_1(maker_uv-vec2(0.0,u_n73_epsilon)))/(2.0*max(u_n73_epsilon,0.00001)),1.0));
  vec3 v29_p0=maker_modulated_inversion(v73_p0,u_n29_iterations,u_n29_fold_center,u_n29_inversion,u_n29_radius_floor,u_n29_offset,0.0,0.0,0.0,u_n29_fold_convention,u_n29_translation_profile,u_n29_initial_reflection,vec3(1.0),vec3(0.0),u_n29_transform_order,u_n29_permutation).position;
  vec3 v7_p0=maker_angular_waves(v29_p0,u_time*u_n7_speed,u_n7_scale,u_n7_color_a,u_n7_color_b,u_n7_color_c,u_n7_color_d);
  fragColor=vec4(clamp(v7_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
