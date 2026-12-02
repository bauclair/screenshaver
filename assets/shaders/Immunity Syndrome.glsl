#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Inversion Fold 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Organic Coordinate Mutation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Field Traversal — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Ray–Sphere Intersection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n28_iterations = 5e0;
const float u_n28_fold_center = 3.5e-1;
const float u_n28_inversion = 9e-1;
const float u_n28_radius_floor = 1.5e-1;
const float u_n28_offset = 6.5e-1;
const float u_n28_fold_convention = 0e0;
const float u_n28_translation_profile = 0e0;
const float u_n28_initial_reflection = 0e0;
const float u_n28_transform_order = 0e0;
const float u_n28_permutation = 0e0;
const float u_n33_strength = 2.5e-1;
const float u_n33_frequency = 3e0;
const float u_n33_speed = 3e-1;
const float u_n33_phase = 0e0;
const float u_n61_depth = 2.5e0;
const float u_n61_density = 3e0;
const float u_n61_speed = 3e0;
const float u_n61_mode = 0e0;
const float u_n77_radius = 1e0;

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
vec3 maker_bio_mutate(vec3 p,float strength,float frequency,float speed,float phase){
 vec3 q=p*max(frequency,0.001);float t=u_time*speed+phase;
 vec3 w=vec3(sin(q.y+0.61*q.z+t),sin(q.z-0.73*q.x+0.8*t),sin(q.x+0.47*q.y-0.6*t));
 return p+strength*w;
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
vec4 maker_ray_sphere_hit(vec3 origin,vec3 direction,vec3 center,float radius){vec3 v=origin-center;float aa=dot(direction,direction);if(aa<1e-12)return vec4(0.0,0.0,0.0,-1.0);float bb=dot(v,direction);float cc=dot(v,v)-radius*radius;float disc=bb*bb-aa*cc;if(disc<0.0)return vec4(0.0,0.0,0.0,-1.0);float root=sqrt(max(disc,0.0));float t=(-bb-root)/aa;if(t<=0.00001)t=(-bb+root)/aa;if(t<=0.00001)return vec4(0.0,0.0,0.0,-1.0);vec3 n=normalize(origin+t*direction-center);return vec4(n,t);}
vec3 maker_callable_33_0(vec3 maker_position);
vec3 maker_callable_28_0(vec3 maker_position);
float maker_callable_77_0(vec3 maker_position);
vec3 maker_callable_33_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_bio_mutate(maker_position,u_n33_strength,u_n33_frequency,u_n33_speed,u_n33_phase);}
vec3 maker_callable_28_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_modulated_inversion(maker_callable_33_0(maker_position),u_n28_iterations,u_n28_fold_center,u_n28_inversion,u_n28_radius_floor,u_n28_offset,0.0,0.0,0.0,u_n28_fold_convention,u_n28_translation_profile,u_n28_initial_reflection,vec3(1.0),vec3(0.0),u_n28_transform_order,u_n28_permutation).position;}
float maker_callable_77_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_ray_sphere_hit(maker_callable_28_0(maker_position),normalize(vec3(maker_uv,1.5)),maker_position,u_n77_radius).w;}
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
       float field=(maker_callable_77_0(sample_position));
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
