#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Axial Twist and Pulse Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Depth-Gated Axis Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Gyroid Surface Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Layered Refractive Boundary Traversal — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n99_twist_rate = 3.5e-1;
const float u_n99_twist_speed = 2.770238e0;
const float u_n99_pulse_frequency = 2e0;
const float u_n99_pulse_depth = 1.5e-1;
const float u_n99_pulse_speed = 1e0;
const float u_n99_minimum_scale = 2e-1;
const float u_n99_coordinate_mapping = 0e0;
const float u_n99_x_mapping_frequency = 1e0;
const float u_n99_y_mapping_frequency = 1e0;
const float u_n99_mapping_amplitude = 1e0;
const float u_n99_mapping_influence = 8.869048e-1;
const float u_n120_x_amplitude = 3.5e-1;
const float u_n120_y_amplitude = 3.5e-1;
const float u_n120_frequency = 1.4e0;
const float u_n120_speed = 7e-1;
const float u_n120_start_depth = 0e0;
const float u_n120_fade_depth = 1e0;
const float u_n120_phase_offset = 1.57e0;
const float u_n420_frequency = 3e0;
const float u_n420_level = 0e0;
const float u_n420_thickness = 2e-1;
const float u_n420_speed = 0e0;
const float u_n522_ior = 1.45e0;
const float u_n522_absorption = 1.5e-1;
const vec3 u_n522_tint = vec3(6.5e-1,8.5e-1,1e0);
const float u_n522_max_boundaries = 4e0;
const float u_n522_max_distance = 1.6e1;
const float u_n522_epsilon = 3e-3;
const float u_n522_camera_z = -4e0;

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
vec3 maker_axial_twist_and_pulse_warp(vec3 p,float time,float twist_rate,float twist_speed,float pulse_frequency,float pulse_depth,float pulse_speed,float minimum_scale){
  float angle=p.z*twist_rate+time*twist_speed;
  float cs=cos(angle),sn=sin(angle);
  vec2 rotated=vec2(cs*p.x-sn*p.y,sn*p.x+cs*p.y);
  float depth=clamp(pulse_depth,0.0,0.9);
  float scale=1.0+depth*sin(p.z*pulse_frequency+time*pulse_speed);
  scale=max(scale,max(minimum_scale,0.05));
  return vec3(rotated*scale,p.z);
}
vec3 maker_axial_twist_extended(vec3 p,float t,float tr,float ts,float pf,float pd,float ps,float ms,float tm,float dm,float mode,float fx,float fy,float amp,float influence){
  if(mode<0.5 && tm==0.0 && dm==1.0) return maker_axial_twist_and_pulse_warp(p,t,tr,ts,pf,pd,ps,ms);
  vec2 q=p.xy;
  if(mode>=0.5) q=mix(q,amp*sin(q*vec2(fx,fy)),clamp(influence,0.0,1.0));
  float angle=p.z*tr+t*ts+tm;
  float cs=cos(angle),sn=sin(angle);
  vec2 rotated=vec2(cs*q.x-sn*q.y,sn*q.x+cs*q.y);
  float depth=clamp(pd*max(dm,0.0),0.0,0.9);
  float scale=max(1.0+depth*sin(p.z*pf+t*ps),max(ms,0.05));
  return vec3(rotated*scale,p.z);
}
vec3 maker_depth_gated_axis_warp(vec3 p,float ax,float ay,float freq,float speed,float start,float fade,float phase){
    float depth=p.z-start;
    float gate=smoothstep(0.0,max(fade,0.001),depth);
    float theta=depth*freq+u_time*speed;
    vec2 shift=vec2(sin(theta),sin(theta+phase))*vec2(ax,ay)*gate;
    return vec3(p.xy+shift,p.z);
}
float maker_bio_gyroid(vec3 p,float freq,float level,float speed){
 vec3 q=p*max(freq,0.001)+vec3(0.0,0.0,u_time*speed);
 return (sin(q.x)*cos(q.y)+sin(q.y)*cos(q.z)+sin(q.z)*cos(q.x))/1.5-level;
}
float maker_bio_gyroid_shell(vec3 p,float freq,float level,float thickness,float speed){
 float f=abs(maker_bio_gyroid(p,freq,level,speed));
 float t=max(thickness,0.001);
 return 1.0-smoothstep(t*0.5,t,f);
}
float maker_callable_420_0(vec3 maker_position);
vec3 maker_callable_99_0(vec3 maker_position);
vec3 maker_callable_120_0(vec3 maker_position);
float maker_callable_420_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_bio_gyroid(maker_position,u_n420_frequency,u_n420_level,u_n420_speed);}
vec3 maker_callable_99_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_axial_twist_extended(maker_position,u_time,u_n99_twist_rate,u_n99_twist_speed,u_n99_pulse_frequency,u_n99_pulse_depth,u_n99_pulse_speed,u_n99_minimum_scale,0.0,1.0,u_n99_coordinate_mapping,u_n99_x_mapping_frequency,u_n99_y_mapping_frequency,u_n99_mapping_amplitude,u_n99_mapping_influence);}
vec3 maker_callable_120_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_depth_gated_axis_warp(maker_callable_99_0(maker_position),u_n120_x_amplitude,u_n120_y_amplitude,u_n120_frequency,u_n120_speed,u_n120_start_depth,u_n120_fade_depth,u_n120_phase_offset);}

float maker_layer_sdf_522(vec3 sample_position){return maker_callable_420_0(sample_position);}
vec3 maker_layer_background_522(vec3 sample_direction){return maker_callable_120_0(sample_direction);}
vec3 maker_layer_normal_522(vec3 p,float e){
 vec3 dx=vec3(e,0.0,0.0),dy=vec3(0.0,e,0.0),dz=vec3(0.0,0.0,e);
 vec3 g=vec3(maker_layer_sdf_522(p+dx)-maker_layer_sdf_522(p-dx),
             maker_layer_sdf_522(p+dy)-maker_layer_sdf_522(p-dy),
             maker_layer_sdf_522(p+dz)-maker_layer_sdf_522(p-dz));
 return length(g)>1e-7?normalize(g):vec3(0.0,0.0,-1.0);
}
vec3 maker_layer_render_522(vec2 uv){
 vec3 ro=vec3(0.0,0.0,u_n522_camera_z);
 vec3 rd=normalize(vec3(uv,1.0));
 float eps=max(u_n522_epsilon,0.001);
 float maxDistance=max(u_n522_max_distance,2.0);
 float ior=max(u_n522_ior,1.0);
 int limit=int(clamp(floor(u_n522_max_boundaries+0.5),1.0,4.0));
 float travelled=0.0;
 float throughput=1.0;
 vec3 attenuation=vec3(1.0);
 // A single path, with a finite total SDF evaluation budget (4*48 march steps).
 for(int boundary=0;boundary<4;boundary++){
  if(boundary>=limit || throughput<0.002 || travelled>=maxDistance)break;
  float t=0.0;
  bool hit=false;
  vec3 p=ro;
  for(int stepIndex=0;stepIndex<48;stepIndex++){
   p=ro+rd*t;
   float d=maker_layer_sdf_522(p);
   if(abs(d)<=eps){hit=true;break;}
   // Safe signed-distance step, including travel inside the object.
   float stepLength=max(abs(d)*0.75,eps*0.75);
   if(travelled+t+stepLength>maxDistance)break;
   t+=stepLength;
  }
  if(!hit){
   float remaining=max(maxDistance-travelled,0.0);
   if(maker_layer_sdf_522(ro)<-eps)
    attenuation*=exp(-max(u_n522_absorption,0.0)*remaining*(vec3(1.0)-clamp(u_n522_tint,0.0,1.0)+vec3(0.05)));
   return clamp(maker_layer_background_522(rd)*attenuation*throughput,0.0,1.0);
  }
  float startInside=maker_layer_sdf_522(ro);
  if(startInside<-eps)
   attenuation*=exp(-max(u_n522_absorption,0.0)*t*(vec3(1.0)-clamp(u_n522_tint,0.0,1.0)+vec3(0.05)));
  travelled+=t;
  vec3 outward=maker_layer_normal_522(p,max(eps*2.0,0.002));
  bool entering=dot(rd,outward)<0.0;
  vec3 normal=entering?outward:-outward;
  float eta=entering?1.0/ior:ior;
  float cosine=clamp(-dot(rd,normal),0.0,1.0);
  float f0=pow((ior-1.0)/(ior+1.0),2.0);
  float fresnel=f0+(1.0-f0)*pow(1.0-cosine,5.0);
  vec3 transmitted=refract(rd,normal,eta);
  bool totalInternal=dot(transmitted,transmitted)<1e-8;
  if(totalInternal){rd=normalize(reflect(rd,normal));}
  else{rd=normalize(transmitted);throughput*=1.0-fresnel;}
  // Offset beyond the interface to avoid self-intersections; keep this distance bounded.
  float offset=eps*3.0;
  ro=p+rd*offset;
  travelled+=offset;
 }
 return clamp(maker_layer_background_522(rd)*attenuation*throughput,0.0,1.0);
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
  vec3 v99_p0=maker_axial_twist_extended(vec3(maker_uv,0.0),u_time,u_n99_twist_rate,u_n99_twist_speed,u_n99_pulse_frequency,u_n99_pulse_depth,u_n99_pulse_speed,u_n99_minimum_scale,0.0,1.0,u_n99_coordinate_mapping,u_n99_x_mapping_frequency,u_n99_y_mapping_frequency,u_n99_mapping_amplitude,u_n99_mapping_influence);
  vec3 v120_p0=maker_depth_gated_axis_warp(v99_p0,u_n120_x_amplitude,u_n120_y_amplitude,u_n120_frequency,u_n120_speed,u_n120_start_depth,u_n120_fade_depth,u_n120_phase_offset);
  vec3 v522_p0=maker_layer_render_522(maker_uv);
  fragColor=vec4(clamp(v522_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
