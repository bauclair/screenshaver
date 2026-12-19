#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Harmonic Motion Path 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hyperbolic Model Conversion 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Generalized Möbius Strip Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Partial Revolution Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Concentric Ring Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polygonal Polar Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":2,"module_id":"screenshaver.geometry.harmonic_motion_path_2d","name":"Harmonic Motion Path 2D"},{"id":8,"module_id":"screenshaver.coordinates.hyperbolic_model_conversion_2d","name":"Hyperbolic Model Conversion 2D"},{"id":24,"module_id":"screenshaver.coordinates.deep_fbm_domain_warp","name":"Deep FBM Domain Warp"},{"id":27,"module_id":"screenshaver.fields.generalized_mobius_strip_surface_mapping_3d","name":"Generalized Möbius Strip Surface Mapping 3D"},{"id":43,"module_id":"screenshaver.coordinates.partial_revolution_coordinates_3d","name":"Partial Revolution Coordinates 3D"},{"id":112,"module_id":"screenshaver.coordinates.concentric_ring_coordinates_2d","name":"Concentric Ring Coordinates 2D"},{"id":113,"module_id":"screenshaver.coordinates.polygonal_polar_coordinates_2d","name":"Polygonal Polar Coordinates 2D"}],"connections":[{"from":{"node":2,"id":"position","name":"Position","ty":"vec2"},"to":{"node":8,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":8,"id":"klein","name":"Klein","ty":"vec2"},"to":{"node":112,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":24,"id":"position","name":"Position","ty":"vec2"},"to":{"node":113,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":27,"id":"point","name":"Point","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":43,"id":"cross_section_coordinates","name":"Cross Section Coordinates","ty":"vec2"},"to":{"node":112,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":112,"id":"ring_anchor","name":"Ring Anchor","ty":"vec2"},"to":{"node":113,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":113,"id":"polar","name":"Polar Coordinates","ty":"vec2"},"to":{"node":27,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n2_x1_amplitude = 4e-1;
const float u_n2_x1_frequency = 2.5e-1;
const float u_n2_x1_phase = 0e0;
const float u_n2_x2_amplitude = 1e-1;
const float u_n2_x2_frequency = 5e-1;
const float u_n2_x2_phase = 0e0;
const float u_n2_y1_amplitude = 4e-1;
const float u_n2_y1_frequency = 3.75e-1;
const float u_n2_y1_phase = 9e1;
const float u_n2_y2_amplitude = 1e-1;
const float u_n2_y2_frequency = 7.5e-1;
const float u_n2_y2_phase = 0e0;
const float u_n8_input_model = 0e0;
const float u_n8_scale = 1e0;
const float u_n24_strength = 1.5e0;
const float u_n24_speed = 3e-1;
const float u_n24_octaves = 4e0;
const float u_n27_radius = 6e-1;
const float u_n27_half_width = 2e-1;
const float u_n27_half_twists = 3e0;
const float u_n27_phase = 0e0;
const float u_n43_major_radius = 1e0;
const float u_n43_revolution_extent = 2.4e2;
const float u_n43_revolution_orientation = 0e0;
const float u_n43_orientation_animation_speed = 0e0;
const float u_n43_extent_oscillation = 0e0;
const float u_n43_extent_animation_speed = 5e-1;
const float u_n43_cross_section_rotation = 0e0;
const float u_n43_cross_section_animation_speed = 0e0;
const float u_n43_rotation_axis = 0e0;
const float u_n112_spacing = 1e-1;
const float u_n112_first_radius = 0e0;
const float u_n112_selection = 0e0;
const float u_n113_sides = 6e0;
const float u_n113_radial_scale = 1e0;
const float u_n113_orientation = 0e0;
const float u_n113_influence = 1e0;
const float u_n113_normalization = 0e0;
const float u_n113_angular_range = 0e0;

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
struct MakerHarmonicMotion { vec2 displacement; vec2 velocity; };
MakerHarmonicMotion maker_harmonic_motion(float t, vec2 a1, vec2 f1, vec2 p1, vec2 a2, vec2 f2, vec2 p2) {
    vec2 w1 = 6.283185307179586 * f1;
    vec2 w2 = 6.283185307179586 * f2;
    vec2 q1 = w1 * t + radians(p1);
    vec2 q2 = w2 * t + radians(p2);
    return MakerHarmonicMotion(a1*sin(q1)+a2*sin(q2), a1*w1*cos(q1)+a2*w2*cos(q2));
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

struct MakerU_generalized_mobius_strip_surface_mapping_3d {vec3 point;vec3 normal;float area_scale;float valid;};
MakerU_generalized_mobius_strip_surface_mapping_3d maker_u_generalized_mobius_strip_surface_mapping_3d(vec2 position,float radius,float half_width,float half_twists,float phase){
float u=6.2831853*position.x+phase,v=2.*half_width*position.y,k=.5*floor(half_twists+.5);float c=cos(u),s=sin(u),a=cos(k*u),b=sin(k*u);float r=radius+v*a;vec3 p=vec3(r*c,v*b,r*s);vec3 du=vec3(-r*s-v*k*b*c,v*k*a,r*c-v*k*b*s);vec3 dv=vec3(a*c,b,a*s);vec3 nn=cross(du,dv);float m=length(nn);return MakerU_generalized_mobius_strip_surface_mapping_3d(p,nn/max(m,1e-8),m*6.2831853*2.*half_width,step(1e-7,m)*step(abs(position.y),.5));
}
struct MakerB362PartialRevolutionCoordinates3D {vec2 cross_section_coordinates;float angular_coordinate;float clamped_angular_coordinate;float angular_interior_mask;float end_cap_plane_distance;vec3 closest_sweep_center;vec3 sweep_tangent;float normalized_sweep_position;};
MakerB362PartialRevolutionCoordinates3D maker_b362_partial_revolution_coordinates_3d(vec3 position,vec3 center,float time_offset,float radius_multiplier,float major_radius,float revolution_extent,float revolution_orientation,float orientation_animation_speed,float extent_oscillation,float extent_animation_speed,float cross_section_rotation,float cross_section_animation_speed,float rotation_axis,float tm){
vec3 p=position-center;if(rotation_axis<.5)p=p.xzy;else if(rotation_axis<1.5)p=p.yzx;float t=tm+time_offset,R=max(.0001,major_radius*abs(radius_multiplier)),o=radians(revolution_orientation)+t*orientation_animation_speed,h=.5*radians(clamp(revolution_extent+extent_oscillation*sin(t*extent_animation_speed),1.,360.)),a=length(p.xy)>1e-8?atan(p.y,p.x):o,rel=mod(a-o+3.14159265,6.2831853)-3.14159265,cl=clamp(rel,-h,h),ang=o+cl;vec2 n=vec2(cos(ang),sin(ang)),v=vec2(-n.y,n.x);vec2 q=vec2(dot(p.xy,n)-R,p.z);float b=radians(cross_section_rotation)+t*cross_section_animation_speed;q=mat2(cos(b),sin(b),-sin(b),cos(b))*q;float cap=h>=3.14159?0.:length(p.xy)*sin(clamp(abs(rel)-h,-1.5707963,1.5707963));vec3 c=vec3(R*n,0.),tanv=vec3(v,0.);if(rotation_axis<.5){c=c.xzy;tanv=tanv.xzy;}else if(rotation_axis<1.5){c=c.zxy;tanv=tanv.zxy;}return MakerB362PartialRevolutionCoordinates3D(q,rel,cl,step(abs(rel),h),cap,c+center,tanv,(cl+h)/(2.*h));
}
struct MakerConcentricRing {float index;float radius;float offset;float normalized;vec2 anchor;float angle;};
MakerConcentricRing maker_concentric_ring(vec2 p,vec2 c,float spacing,float multiplier,float first,float mode){
 float s=clamp(spacing*max(multiplier,0.0),0.0001,10000.0);vec2 q=p-c;float r=length(q),u=(r-first)/s;
 float n=max(0.0,mode<0.5?floor(u+0.5):mode<1.5?floor(u):ceil(u));float rn=first+n*s,d=r-rn;
 vec2 dir=r>1e-8?q/r:vec2(1.0,0.0);float a=dir.x==0.0?sign(dir.y)*1.5707963267948966:atan(dir.y,dir.x);
 return MakerConcentricRing(n,rn,d,d/s,c+rn*dir,a);
}
struct MakerPPC { vec2 polar; float polygon_radius; float euclidean_radius; float angle; float sector_angle; };
MakerPPC maker_ppc_eval(vec2 p,vec2 center,float sm,float am,float sides,float scale,float orientation,float influence,float normalization,float angular_range){
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(sm)||isinf(sm)||isnan(am)||isinf(am))return MakerPPC(vec2(0.0),0.0,0.0,0.0,0.0);
 const float pi=3.141592653589793; const float tau=6.283185307179586;
 vec2 q=clamp(p,vec2(-1e10),vec2(1e10))-clamp(center,vec2(-1e10),vec2(1e10));
 float r=length(q)*scale*clamp(sm,0.0001,100.0);
 if(r==0.0)return MakerPPC(vec2(0.0),0.0,0.0,0.0,0.0);
 float a=mod(atan(q.y,q.x)-radians(orientation)-mod(am,tau)+pi,tau)-pi;
 float sector=tau/clamp(floor(sides+0.5),3.0,64.0);
 float local=mod(a+0.5*sector,sector)-0.5*sector;
 float factor=cos(local);
 if(normalization<0.5)factor/=cos(0.5*sector);
 float pr=r*factor;
 float angle=a;
 if(angular_range>=0.5)angle=mod(a,tau);
 if(angular_range>=1.5)angle/=tau;
 return MakerPPC(vec2(mix(r,pr,clamp(influence,0.0,1.0)),angle),pr,r,angle,local);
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
  vec2 v2_p0=(vec2(0.0)+maker_harmonic_motion(u_time+0.0,vec2(u_n2_x1_amplitude,u_n2_y1_amplitude),vec2(u_n2_x1_frequency,u_n2_y1_frequency),vec2(u_n2_x1_phase,u_n2_y1_phase),vec2(u_n2_x2_amplitude,u_n2_y2_amplitude),vec2(u_n2_x2_frequency,u_n2_y2_frequency),vec2(u_n2_x2_phase,u_n2_y2_phase)).displacement);
  vec2 v8_p1=maker_k_hyperbolic_model_conversion_2d(v2_p0,u_n8_input_model,u_n8_scale).klein;
  vec2 v43_p0=maker_b362_partial_revolution_coordinates_3d(vec3(maker_uv,0.0),vec3(0.0),0.0,1.0,u_n43_major_radius,u_n43_revolution_extent,u_n43_revolution_orientation,u_n43_orientation_animation_speed,u_n43_extent_oscillation,u_n43_extent_animation_speed,u_n43_cross_section_rotation,u_n43_cross_section_animation_speed,u_n43_rotation_axis,u_time).cross_section_coordinates;
  vec2 v112_p4=maker_concentric_ring(v8_p1,v43_p0,u_n112_spacing,1.0,u_n112_first_radius,u_n112_selection).anchor;
  vec2 v113_p0=maker_ppc_eval(v24_p0,v112_p4,1.0,0.0,u_n113_sides,u_n113_radial_scale,u_n113_orientation,u_n113_influence,u_n113_normalization,u_n113_angular_range).polar;
  vec3 v27_p0=maker_u_generalized_mobius_strip_surface_mapping_3d(v113_p0,u_n27_radius,u_n27_half_width,u_n27_half_twists,u_n27_phase).point;
  fragColor=vec4(clamp(v27_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
