#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Axial Twist and Pulse Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Field Traversal — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Ray–Box Intersection 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Inversion 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":23,"module_id":"screenshaver.coordinates.axial_twist_and_pulse_warp","name":"Axial Twist and Pulse Warp"},{"id":61,"module_id":"screenshaver.fields.traversal","name":"Field Traversal"},{"id":75,"module_id":"screenshaver.geometry.ray_box_intersection_3d","name":"Ray–Box Intersection 3D"},{"id":91,"module_id":"screenshaver.geometry.spherical_inversion_3d","name":"Spherical Inversion 3D"}],"connections":[{"from":{"node":23,"id":"position","name":"Warped Position","ty":"vec3"},"to":{"node":75,"id":"origin","name":"Ray Origin","ty":"vec3"}},{"from":{"node":61,"id":"light","name":"Light","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":75,"id":"exit","name":"Exit Parameter","ty":"float"},"to":{"node":61,"id":"seed","name":"Seed Field","ty":"float"}},{"from":{"node":91,"id":"position","name":"Inverted Position","ty":"vec3"},"to":{"node":23,"id":"position","name":"Position","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n23_twist_rate = 3.5e-1;
const float u_n23_twist_speed = 3e-1;
const float u_n23_pulse_frequency = 2e0;
const float u_n23_pulse_depth = 1.5e-1;
const float u_n23_pulse_speed = 1e0;
const float u_n23_minimum_scale = 2e-1;
const float u_n23_coordinate_mapping = 0e0;
const float u_n23_x_mapping_frequency = 0e0;
const float u_n23_y_mapping_frequency = 0e0;
const float u_n23_mapping_amplitude = 0e0;
const float u_n23_mapping_influence = 0e0;
const float u_n61_depth = 2.5e0;
const float u_n61_density = 3e0;
const float u_n61_speed = 5e-1;
const float u_n61_mode = 0e0;
const float u_n91_radius = 1e0;
const float u_n91_center_x = 0e0;
const float u_n91_center_y = 0e0;
const float u_n91_center_z = 0e0;
const float u_n91_minimum_radius = 1e-1;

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
float maker_trav_density(vec3 p, float seed, float time) {
    float w1 = sin(2.3 * p.x + 0.7 * time) * cos(1.8 * p.y - time);
    float w2 = sin(1.4 * p.z - 0.3 * time + 1.2 * p.y);
    float field = 0.5 + 0.25 * w1 + 0.2 * w2 + 0.1 * (seed / sqrt(1.0 + seed * seed));
    return clamp(field, 0.0, 1.0);
}
vec3 maker_traverse(vec3 origin, float seed, float depth, float density, float speed, float mode) {
    vec3 direction = normalize(vec3(origin.xy, 1.0));
    float travel = 0.0;
    float t = u_time * speed;
    vec3 sum = vec3(0.0);
    for (int k = 0; k < 16; ++k) {
        float baseStep = depth / 16.0;
        vec3 samplePos = vec3(origin.xy, -1.0) + direction * (travel + 0.5 * baseStep);
        float field = maker_trav_density(samplePos, seed, t);
        float adaptive = mix(1.0, 0.45 + 0.8 * (1.0 - field), step(0.5, mode));
        float stride = min(baseStep * adaptive, max(depth - travel, 0.0));
        vec3 tint = 0.55 + 0.45 * cos(vec3(0.0, 2.1, 4.2) + 0.6 * t + 1.5 * travel);
        sum += tint * field * density * stride / (1.0 + 0.2 * travel * travel);
        travel += stride;
        if (travel >= depth) break;
    }
    return sum / max(depth, 0.001);
}
vec3 maker_ray_box_intersection_3d(vec3 origin, vec3 direction, vec3 boxMin, vec3 boxMax){
 vec3 lo=min(boxMin,boxMax),hi=max(boxMin,boxMax);
 if(dot(direction,direction)<1e-12)return vec3(-1.0,-1.0,0.0);
 float nearT=-1e30,farT=1e30;
 for(int axis=0;axis<3;axis++){
  float o=origin[axis],d=direction[axis];
  if(abs(d)<1e-8){if(o<lo[axis]||o>hi[axis])return vec3(-1.0,-1.0,0.0);}
  else {
   float a=(lo[axis]-o)/d,b=(hi[axis]-o)/d;
   nearT=max(nearT,min(a,b));farT=min(farT,max(a,b));
   if(nearT>farT)return vec3(-1.0,-1.0,0.0);
  }
 }
 if(farT<0.0)return vec3(-1.0,-1.0,0.0);
 return vec3(max(nearT,0.0),farT,1.0);
}
vec3 maker_callable_91_0(vec3 maker_position);
vec3 maker_callable_23_0(vec3 maker_position);
float maker_callable_75_1(vec3 maker_position);
vec3 maker_callable_91_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return (vec3(u_n91_center_x,u_n91_center_y,u_n91_center_z) + (max(u_n91_radius,0.001)*max(u_n91_radius,0.001)) * ((maker_position)-vec3(u_n91_center_x,u_n91_center_y,u_n91_center_z)) / max(dot(((maker_position)-vec3(u_n91_center_x,u_n91_center_y,u_n91_center_z)),((maker_position)-vec3(u_n91_center_x,u_n91_center_y,u_n91_center_z))),max(u_n91_minimum_radius,0.001)*max(u_n91_minimum_radius,0.001)));}
vec3 maker_callable_23_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_axial_twist_extended(maker_callable_91_0(maker_position),u_time,u_n23_twist_rate,u_n23_twist_speed,u_n23_pulse_frequency,u_n23_pulse_depth,u_n23_pulse_speed,u_n23_minimum_scale,0.0,1.0,u_n23_coordinate_mapping,u_n23_x_mapping_frequency,u_n23_y_mapping_frequency,u_n23_mapping_amplitude,u_n23_mapping_influence);}
float maker_callable_75_1(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_ray_box_intersection_3d(maker_callable_23_0(maker_position),normalize(vec3(maker_uv,1.5)),vec3(-1.0),vec3(1.0)).y;}
vec3 maker_traverse_connected_61(vec3 origin,float depth,float density,float speed,float mode){
      vec3 ray=normalize(vec3(origin.xy,1.25));
      float extent=max(depth,0.001);
      float step_size=extent/16.0;
      float optical_density=max(density,0.0);
      float t=u_time*speed;
      vec3 accumulated=vec3(0.0);
      float transmittance=1.0;
      for(int k=0;k<16;k++){
       float z=(float(k)+0.5)*step_size;
       vec3 sample_position=vec3(origin.xy,-1.0)+ray*z;
       float field=(maker_callable_75_1(sample_position));
       // Mode 0 emphasizes the field's zero crossing; mode 1 gives a
       // broader response to the same connected field, without singularities.
       float narrow=exp(-min(abs(field)*4.0,80.0));
       float broad=exp(-min(abs(field)*1.5,80.0));
       float occupancy=mix(narrow,broad,step(0.5,mode));
       float attenuation=1.0/(1.0+0.25*z*z);
       float opacity=1.0-exp(-min(optical_density*occupancy*attenuation*step_size,80.0));
       vec3 phase=vec3(0.0,2.1,4.2);
       vec3 tint=0.5+0.5*cos(phase+t*0.4+z*2.0+field*0.5);
       accumulated+=transmittance*opacity*tint;
       transmittance*=1.0-opacity;
      }
      return accumulated;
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
  vec3 v61_p0=maker_traverse_connected_61(vec3(maker_uv,0.0),u_n61_depth,u_n61_density,u_n61_speed,u_n61_mode);
  fragColor=vec4(clamp(v61_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
