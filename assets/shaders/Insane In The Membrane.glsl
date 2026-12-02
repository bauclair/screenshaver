#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Field Traversal — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Trigonometric Interference Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Refractive Surface Sampling — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n119_depth = 2.5e0;
const float u_n119_density = 1e0;
const float u_n119_speed = 5e-1;
const float u_n119_mode = 0e0;
const float u_n120_primary_frequency = 1e0;
const float u_n120_secondary_frequency = 1.5e0;
const float u_n120_primary_function = 1e0;
const float u_n120_secondary_function = 0e0;
const float u_n120_rotation_x = 3e1;
const float u_n120_rotation_y = 4.5e1;
const float u_n120_rotation_z = 1.5e1;
const float u_n120_primary_speed = 0e0;
const float u_n120_secondary_speed = 2e-1;
const float u_n120_phase_offset = 0e0;
const float u_n120_coordinate_relationship = 1e0;
const float u_n186_refraction_ratio = 1e-1;
const float u_n186_max_distance = 3e1;
const float u_n186_epsilon = 2e-3;
const float u_n186_step_scale = 7e-1;
const float u_n186_camera_z = -4e0;
const float u_n186_fade_distance = 4e0;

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
float maker_callable_120_0(vec3 maker_position);
vec3 maker_callable_119_0(vec3 maker_position);
float maker_callable_120_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_interference_mean(maker_interference_components(maker_position,u_time,1.0,0.0,u_n120_primary_frequency,u_n120_secondary_frequency,u_n120_primary_function,u_n120_secondary_function,u_n120_rotation_x,u_n120_rotation_y,u_n120_rotation_z,u_n120_primary_speed,u_n120_secondary_speed,u_n120_phase_offset,u_n120_coordinate_relationship));}
vec3 maker_callable_119_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_traverse(maker_position,0.0,u_n119_depth,u_n119_density,u_n119_speed,u_n119_mode);}

float maker_optical_sdf_186(vec3 sample_position){return maker_callable_120_0(sample_position);}
vec3 maker_optical_background_186(vec3 sample_direction){return maker_callable_119_0(sample_direction);}
vec3 maker_optical_render_186(vec2 uv){
 vec3 ro=vec3(0.0,0.0,u_n186_camera_z);
 vec3 rd=normalize(vec3(uv,1.0));
 float t=0.0;
 for(int k=0;k<96;k++){
  if(t>u_n186_max_distance)break;
  vec3 p=ro+rd*t;
  float d=maker_optical_sdf_186(p);
  if(abs(d)<u_n186_epsilon){
   float e=max(u_n186_epsilon*2.0,0.002);
   vec3 dx=vec3(e,0.0,0.0),dy=vec3(0.0,e,0.0),dz=vec3(0.0,0.0,e);
   vec3 nor=normalize(vec3(
    maker_optical_sdf_186(p+dx)-maker_optical_sdf_186(p-dx),
    maker_optical_sdf_186(p+dy)-maker_optical_sdf_186(p-dy),
    maker_optical_sdf_186(p+dz)-maker_optical_sdf_186(p-dz)));
   vec3 refracted=refract(rd,nor,u_n186_refraction_ratio);
   if(dot(refracted,refracted)<0.00001)refracted=reflect(rd,nor);
   float fade=smoothstep(0.0,max(u_n186_fade_distance,0.001),t);
   return maker_optical_background_186(normalize(refracted))*fade;
  }
  t+=max(abs(d)*u_n186_step_scale,u_n186_epsilon*0.7);
 }
 return maker_optical_background_186(rd);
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
  float v120_p0=maker_interference_mean(maker_interference_components(vec3(maker_uv,0.0),u_time,1.0,0.0,u_n120_primary_frequency,u_n120_secondary_frequency,u_n120_primary_function,u_n120_secondary_function,u_n120_rotation_x,u_n120_rotation_y,u_n120_rotation_z,u_n120_primary_speed,u_n120_secondary_speed,u_n120_phase_offset,u_n120_coordinate_relationship));
  vec3 v119_p0=maker_traverse(vec3(maker_uv,0.0),0.0,u_n119_depth,u_n119_density,u_n119_speed,u_n119_mode);
  vec3 v186_p0=maker_optical_render_186(maker_uv);
  fragColor=vec4(clamp(v186_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
