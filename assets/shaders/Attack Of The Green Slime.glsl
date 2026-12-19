#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hyperbolic Model Conversion 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Generalized Petal Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Depth-Gated Axis Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Concentric Ring Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":8,"module_id":"screenshaver.coordinates.hyperbolic_model_conversion_2d","name":"Hyperbolic Model Conversion 2D"},{"id":24,"module_id":"screenshaver.coordinates.deep_fbm_domain_warp","name":"Deep FBM Domain Warp"},{"id":31,"module_id":"screenshaver.geometry.generalized_petal_surface_mapping_3d","name":"Generalized Petal Surface Mapping 3D"},{"id":94,"module_id":"screenshaver.coordinates.depth_gated_axis_warp","name":"Depth-Gated Axis Warp"},{"id":112,"module_id":"screenshaver.coordinates.concentric_ring_coordinates_2d","name":"Concentric Ring Coordinates 2D"}],"connections":[{"from":{"node":8,"id":"hyperboloid_spatial","name":"Hyperboloid Spatial","ty":"vec2"},"to":{"node":31,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":24,"id":"position","name":"Position","ty":"vec2"},"to":{"node":112,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":31,"id":"point","name":"Point","ty":"vec3"},"to":{"node":94,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":94,"id":"position","name":"Warped Position","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":112,"id":"ring_anchor","name":"Ring Anchor","ty":"vec2"},"to":{"node":8,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n8_input_model = 0e0;
const float u_n8_scale = 1e0;
const float u_n24_strength = 1.5e0;
const float u_n24_speed = 3e-1;
const float u_n24_octaves = 4e0;
const float u_n31_size = 1e0;
const float u_n31_breadth = 3.5e-1;
const float u_n31_curl = 5e-1;
const float u_n31_fold = 2e-1;
const float u_n31_twist = 6e-1;
const float u_n94_x_amplitude = 3.5e-1;
const float u_n94_y_amplitude = 3.5e-1;
const float u_n94_frequency = 1.4e0;
const float u_n94_speed = 7e-1;
const float u_n94_start_depth = 0e0;
const float u_n94_fade_depth = 1e0;
const float u_n94_phase_offset = 1.57e0;
const float u_n112_spacing = 1e-1;
const float u_n112_first_radius = 0e0;
const float u_n112_selection = 0e0;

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
struct MakerKHyper {vec2 poincare;vec2 klein;vec2 half_plane;vec2 hyperboloid_spatial;float origin_distance;float validity;};
MakerKHyper maker_k_hyperbolic_model_conversion_2d(vec2 position,float input_model,float scale){
 MakerKHyper bad=MakerKHyper(vec2(0),vec2(0),vec2(0),vec2(0),0.,0.);
 vec2 z=position*scale; if(any(isnan(z))||any(isinf(z))||length(z)>1000.)return bad;
 vec2 h;float w;float q=dot(z,z);
 if(input_model<1.5){if(q>=.9999)return bad;if(input_model<.5){h=2.*z/(1.-q);w=(1.+q)/(1.-q);}else{w=inversesqrt(1.-q);h=z*w;}}
 else if(input_model<2.5){if(z.y<.0001)return bad;h=vec2(z.x/z.y,(q-1.)/(2.*z.y));w=(q+1.)/(2.*z.y);}
 else{h=z;w=sqrt(1.+q);}
 vec2 p=h/(w+1.);float den=dot(p-vec2(0,1),p-vec2(0,1));if(den<1e-8)return bad;
 return MakerKHyper(p,h/w,vec2(2.*p.x,1.-dot(p,p))/den,h,asinh(length(h)),1.);
}
uint maker_fbm_mixbits(uint v){
  v^=v>>16;
  v*=0x7feb352du;
  v^=v>>15;
  v*=0x846ca68bu;
  return v^(v>>16);
}
float maker_fbm_cell(ivec2 cell){
  uint h=maker_fbm_mixbits(uint(cell.x)*0x9e3779b9u ^ uint(cell.y)*0x85ebca6bu);
  return float(h & 0x00ffffffu)/16777215.0;
}
float maker_fbm_value(vec2 p){
  ivec2 cell=ivec2(floor(p));
  vec2 f=fract(p);
  vec2 w=f*f*(3.0-2.0*f);
  float bottom=mix(maker_fbm_cell(cell),maker_fbm_cell(cell+ivec2(1,0)),w.x);
  float top=mix(maker_fbm_cell(cell+ivec2(0,1)),maker_fbm_cell(cell+ivec2(1,1)),w.x);
  return mix(bottom,top,w.y);
}
float maker_warp_fbm(vec2 p,int steps){
  float amp=1.0,sum=0.0,norm=0.0;
  for(int k=0;k<8;k++){
    if(k>=steps)break;
    sum+=amp*maker_fbm_value(p);
    norm+=amp;
    p=p*2.0+vec2(7.0,-3.0);
    amp*=0.55;
  }
  return sum/max(norm,0.0001);
}
vec2 maker_warp_pair(vec2 p,int steps,float t){
  return vec2(maker_warp_fbm(p+vec2(13.0,2.0)+t*vec2(0.2,-0.1),steps),
              maker_warp_fbm(p+vec2(-4.0,17.0)+t*vec2(-0.13,0.19),steps))-0.5;
}
vec2 maker_warp_independent(vec2 p,float speed,float strength,float oct){
  int steps=int(clamp(floor(oct+0.5),1.0,8.0));
  float t=u_time*speed;
  vec2 first=maker_warp_pair(p,steps,t);
  return p+strength*(first+0.5*maker_warp_pair(p+strength*first,steps,t+1.0));
}
struct MakerQ_generalized_petal_surface_mapping_3d {vec3 point;vec3 normal;float area_scale;float validity;};
MakerQ_generalized_petal_surface_mapping_3d maker_q_generalized_petal_surface_mapping_3d(vec2 position,float size,float breadth,float curl,float fold,float twist){
float u=clamp(position.x+.5,0.,1.),v=clamp(position.y*2.,-1.,1.);float b=breadth*sin(3.14159265*u),db=breadth*3.14159265*cos(3.14159265*u);float a=twist*u,c=cos(a),s=sin(a);float x=b*v,z=curl*u*u+fold*b*v*v;float xu=db*v,zu=2.*curl*u+fold*db*v*v;vec3 p=size*vec3(c*x-s*z,u,s*x+c*z);vec3 du=size*vec3(c*xu-s*zu-twist*(s*x+c*z),1.,s*xu+c*zu+twist*(c*x-s*z));vec3 dv=size*vec3(c*b-s*2.*fold*b*v,0.,s*b+c*2.*fold*b*v);vec3 n=cross(du,dv);float m=length(n);float valid=step(abs(position.x),.5)*step(abs(position.y),.5)*step(1e-7,m);return MakerQ_generalized_petal_surface_mapping_3d(p,m>1e-7?n/m:vec3(0),2.*m,valid);
}
vec3 maker_depth_gated_axis_warp(vec3 p,float ax,float ay,float freq,float speed,float start,float fade,float phase){
    float depth=p.z-start;
    float gate=smoothstep(0.0,max(fade,0.001),depth);
    float theta=depth*freq+u_time*speed;
    vec2 shift=vec2(sin(theta),sin(theta+phase))*vec2(ax,ay)*gate;
    return vec3(p.xy+shift,p.z);
}
struct MakerConcentricRing {float index;float radius;float offset;float normalized;vec2 anchor;float angle;};
MakerConcentricRing maker_concentric_ring(vec2 p,vec2 c,float spacing,float multiplier,float first,float mode){
 float s=clamp(spacing*max(multiplier,0.0),0.0001,10000.0);vec2 q=p-c;float r=length(q),u=(r-first)/s;
 float n=max(0.0,mode<0.5?floor(u+0.5):mode<1.5?floor(u):ceil(u));float rn=first+n*s,d=r-rn;
 vec2 dir=r>1e-8?q/r:vec2(1.0,0.0);float a=dir.x==0.0?sign(dir.y)*1.5707963267948966:atan(dir.y,dir.x);
 return MakerConcentricRing(n,rn,d,d/s,c+rn*dir,a);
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
  vec2 v24_p0=maker_warp_independent(maker_uv,u_n24_speed,u_n24_strength,u_n24_octaves);
  vec2 v112_p4=maker_concentric_ring(v24_p0,vec2(0.0),u_n112_spacing,1.0,u_n112_first_radius,u_n112_selection).anchor;
  vec2 v8_p3=maker_k_hyperbolic_model_conversion_2d(v112_p4,u_n8_input_model,u_n8_scale).hyperboloid_spatial;
  vec3 v31_p0=maker_q_generalized_petal_surface_mapping_3d(v8_p3,u_n31_size,u_n31_breadth,u_n31_curl,u_n31_fold,u_n31_twist).point;
  vec3 v94_p0=maker_depth_gated_axis_warp(v31_p0,u_n94_x_amplitude,u_n94_y_amplitude,u_n94_frequency,u_n94_speed,u_n94_start_depth,u_n94_fade_depth,u_n94_phase_offset);
  fragColor=vec4(clamp(v94_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
