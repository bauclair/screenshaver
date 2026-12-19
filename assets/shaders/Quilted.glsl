#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Coordinate Fold 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Sinusoidal Wave Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Concentric Ring Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multi-Scale Flow Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Birefringent Retardation Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":11,"module_id":"screenshaver.coordinates.iterative_coordinate_fold_2d","name":"Iterative Coordinate Fold 2D"},{"id":31,"module_id":"screenshaver.coordinates.iterative_sinusoidal_wave_fold","name":"Iterative Sinusoidal Wave Fold"},{"id":32,"module_id":"screenshaver.coordinates.concentric_ring_coordinates_2d","name":"Concentric Ring Coordinates 2D"},{"id":37,"module_id":"screenshaver.coordinates.multi_scale_flow_warp","name":"Multi-Scale Flow Warp"},{"id":42,"module_id":"screenshaver.lighting.birefringent_retardation_color","name":"Birefringent Retardation Color"}],"connections":[{"from":{"node":11,"id":"folded","name":"Folded Position","ty":"vec2"},"to":{"node":32,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":31,"id":"position","name":"Position","ty":"vec2"},"to":{"node":32,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":32,"id":"ring_anchor","name":"Ring Anchor","ty":"vec2"},"to":{"node":42,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":37,"id":"warped","name":"Warped Position","ty":"vec2"},"to":{"node":11,"id":"center","name":"Fold Center","ty":"vec2"}},{"from":{"node":42,"id":"retardation_color","name":"Retardation Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n11_iterations = 6e0;
const float u_n11_iteration_scale = 1.5e0;
const float u_n11_rotation = 1.5e1;
const float u_n11_speed = 2e-1;
const float u_n11_fold_mode = 2e0;
const float u_n11_period = 1e0;
const float u_n11_symmetry = 0e0;
const float u_n11_sectors = 6e0;
const float u_n11_twist = 0e0;
const float u_n11_frequency = 3e0;
const float u_n11_response = 0e0;
const float u_n11_width = 1e-1;
const float u_n11_exponent = 2e0;
const float u_n11_gain = 1e0;
const float u_n31_iterations = 7e0;
const float u_n31_frequency = 2.5e0;
const float u_n31_amplitude = 1.2e-1;
const float u_n31_speed = 5e-1;
const float u_n31_phase_offset = 6.5e-1;
const float u_n32_spacing = 1e-1;
const float u_n32_first_radius = 0e0;
const float u_n32_selection = 0e0;
const float u_n37_primary_strength = 2.5e-1;
const float u_n37_secondary_strength = 1.5e-1;
const float u_n37_frequency = 1.5e0;
const float u_n37_detail_ratio = 1.65e0;
const float u_n37_speed = 3e-1;
const float u_n37_phase = 0e0;
const float u_n42_thickness_nm = 1.2e4;
const float u_n42_thickness_gradient = 1e0;
const float u_n42_birefringence = 3.5e-2;
const float u_n42_axis_angle = 4.5e1;
const float u_n42_axis_gradient = 9e1;
const float u_n42_analyzer_angle = 9e1;
const float u_n42_red_nm = 6.5e2;
const float u_n42_green_nm = 5.3e2;
const float u_n42_blue_nm = 4.5e2;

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
struct MakerFold2DResult { vec2 folded; float final_radius; float minimum_radius; float mean_radius; float accumulated_response; };
MakerFold2DResult maker_iterative_coordinate_fold_2d(vec2 p,float t,vec2 center,float iterations,float scale,float rotation,float speed,float foldMode,float period,float symmetry,float sectors,float twist,float frequency,float response,float width,float exponent,float gain){
 MakerFold2DResult result=MakerFold2DResult(vec2(0.0),0.0,0.0,0.0,0.0);
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(t)||isinf(t)) return result;
 center=clamp(center,vec2(-1000000.0),vec2(1000000.0));
 vec2 q=clamp(p-center,vec2(-1000000.0),vec2(1000000.0));
 int count=int(clamp(floor(iterations+0.5),1.0,24.0));
 float cell=clamp(period,0.1,5.0), wedge=6.28318530718/clamp(floor(sectors+0.5),2.0,24.0);
 float base=radians(rotation)+mod(t,6.28318530718/max(abs(speed),0.000001))*speed;
 float smallest=2000000.0,total=0.0,acc=0.0,r=0.0;
 for(int i=0;i<24;++i){
  if(i>=count) break;
  float a=base+twist*sin(length(q)*frequency);
  float c=cos(a),s=sin(a);
  q=clamp(scale*vec2(c*q.x-s*q.y,s*q.x+c*q.y),vec2(-1000000.0),vec2(1000000.0));
  if(foldMode>=0.5&&foldMode<1.5) q=abs(q);
  else if(foldMode>=1.5&&foldMode<2.5) q=mod(q+0.5*cell,cell)-0.5*cell;
  else if(foldMode>=2.5) q=0.5*cell-abs(mod(q+0.5*cell,2.0*cell)-cell);
  r=length(q);
  if(symmetry>=0.5&&r>0.0){
   float phi=mod(atan(q.y,q.x)+0.5*wedge,wedge)-0.5*wedge;
   if(symmetry>=1.5) phi=abs(phi);
   q=r*vec2(cos(phi),sin(phi));
  }
  smallest=min(smallest,r); total+=r;
  float x=r/max(width,0.001), e=clamp(exponent,0.25,8.0);
  float v=pow(min(x,10000.0),e);
  if(response<0.5) acc+=exp(-min(v,80.0));
  else if(response<1.5) acc+=1.0/(1.0+v);
  else acc+=exp(-min(0.5*min(v,20.0)*min(v,20.0),80.0));
 }
 return MakerFold2DResult(q+center,r,smallest,total/float(count),acc/float(count)*clamp(gain,0.0,10.0));
}
vec2 maker_iterative_sinusoidal_wave_fold(vec2 p,float time,float iterations,float frequency,float amplitude,float speed,float phase_offset){vec2 q=p;int count=clamp(int(floor(iterations+0.5)),1,8);float t=time*speed;for(int j=0;j<8;j++){if(j>=count)break;float layer=float(j)+1.0;float fx=frequency*(1.0+0.38*layer);float fy=frequency*(1.0+0.27*layer);float wave=sin(q.x*fx+t+layer*phase_offset)*cos(q.y*fy-t*0.7+layer*0.43);q.y+=amplitude*wave/(1.0+0.24*layer);}return q;}
struct MakerConcentricRing {float index;float radius;float offset;float normalized;vec2 anchor;float angle;};
MakerConcentricRing maker_concentric_ring(vec2 p,vec2 c,float spacing,float multiplier,float first,float mode){
 float s=clamp(spacing*max(multiplier,0.0),0.0001,10000.0);vec2 q=p-c;float r=length(q),u=(r-first)/s;
 float n=max(0.0,mode<0.5?floor(u+0.5):mode<1.5?floor(u):ceil(u));float rn=first+n*s,d=r-rn;
 vec2 dir=r>1e-8?q/r:vec2(1.0,0.0);float a=dir.x==0.0?sign(dir.y)*1.5707963267948966:atan(dir.y,dir.x);
 return MakerConcentricRing(n,rn,d,d/s,c+rn*dir,a);
}
vec2 maker_multiscale_flow(vec2 p,float a,float b,float f,float ratio,float speed,float phase,float t){
 float w=max(abs(f),0.0001);
 vec2 q=p;
 q.x+=a*(0.72*sin(p.y*w+t*speed+phase)+0.28*sin((p.x+p.y)*w*0.73-t*speed*0.62+phase));
 q.y+=a*(0.72*sin(p.x*w-t*speed*0.86-phase)+0.28*cos((p.x-p.y)*w*0.81+t*speed*0.55));
 vec2 r=q;
 r.x+=b*sin(q.y*w*ratio+t*speed*0.78+phase);
 r.y+=b*cos(q.x*w*ratio-t*speed*0.72-phase);
 return r;
}
struct MakerN_birefringent_retardation_color {vec3 retardation_color;float intensity;float optical_path_difference;float valid;};
MakerN_birefringent_retardation_color maker_n_birefringent_retardation_color(vec2 position,float thickness_nm,float thickness_gradient,float birefringence,float axis_angle,float axis_gradient,float analyzer_angle,float red_nm,float green_nm,float blue_nm){
if(any(isnan(position))||any(isinf(position)))return MakerN_birefringent_retardation_color(vec3(0),0.,0.,0.);
vec2 p=clamp(position,vec2(-100),vec2(100));float t=thickness_nm*clamp(1.+p.x*thickness_gradient,0.,4.);float opd=t*birefringence;float theta=radians(axis_angle+p.y*axis_gradient);float beta=radians(analyzer_angle);float a=cos(theta)*cos(beta-theta);float b=-sin(theta)*sin(beta-theta);vec3 phase=6.2831853*opd/max(vec3(red_nm,green_nm,blue_nm),vec3(1));vec3 v=clamp(vec3(a*a+b*b)+2.*a*b*cos(phase),0.,1.);return MakerN_birefringent_retardation_color(v,dot(v,vec3(.2126,.7152,.0722)),opd,1.);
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
  vec2 v31_p0=maker_iterative_sinusoidal_wave_fold(maker_uv,u_time,u_n31_iterations,u_n31_frequency,u_n31_amplitude,u_n31_speed,u_n31_phase_offset);
  vec2 v37_p0=maker_multiscale_flow(maker_uv,u_n37_primary_strength,u_n37_secondary_strength,u_n37_frequency,u_n37_detail_ratio,u_n37_speed,u_n37_phase,u_time);
  vec2 v11_p0=maker_iterative_coordinate_fold_2d(maker_uv,u_time,v37_p0,u_n11_iterations,u_n11_iteration_scale,u_n11_rotation,u_n11_speed,u_n11_fold_mode,u_n11_period,u_n11_symmetry,u_n11_sectors,u_n11_twist,u_n11_frequency,u_n11_response,u_n11_width,u_n11_exponent,u_n11_gain).folded;
  vec2 v32_p4=maker_concentric_ring(v31_p0,v11_p0,u_n32_spacing,1.0,u_n32_first_radius,u_n32_selection).anchor;
  vec3 v42_p0=maker_n_birefringent_retardation_color(v32_p4,u_n42_thickness_nm,u_n42_thickness_gradient,u_n42_birefringence,u_n42_axis_angle,u_n42_axis_gradient,u_n42_analyzer_angle,u_n42_red_nm,u_n42_green_nm,u_n42_blue_nm).retardation_color;
  fragColor=vec4(clamp(v42_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
