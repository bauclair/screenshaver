#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Coordinate Fold 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Harmonic Radial Curve Accumulation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n102_iterations = 4.904762e0;
const float u_n102_iteration_scale = 1.4434524e0;
const float u_n102_rotation = 5.357143e1;
const float u_n102_speed = 2e-1;
const float u_n102_fold_mode = 3e0;
const float u_n102_period = 1e0;
const float u_n102_symmetry = 2e0;
const float u_n102_sectors = 6e0;
const float u_n102_twist = 0e0;
const float u_n102_frequency = 3e0;
const float u_n102_response = 0e0;
const float u_n102_width = 1e-1;
const float u_n102_exponent = 2e0;
const float u_n102_gain = 1e0;
const float u_n216_radius = 4.5e-1;
const float u_n216_amplitude = 2e-1;
const float u_n216_frequency = 5e0;
const float u_n216_phase = 0e0;
const float u_n216_speed = 3e-1;
const float u_n216_width = 1.2e-2;
const float u_n216_softness = 8e-3;
const float u_n216_count = 1.2e1;
const float u_n216_spacing = 5e-1;
const float u_n216_hue_cycles = 1e0;
const float u_n216_gain = 6e-1;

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
vec3 maker_harmonic_radial_accumulate(vec2 q,float radius,float amplitude,float frequency,float phase,float width,float softness,float count,float spacing,float hueCycles,float gain){
 float r=length(q);
 float theta=r>1e-7?atan(q.y,q.x):0.0;
 float harmonic=floor(frequency+0.5)*theta;
 int n=int(clamp(floor(count+0.5),1.0,64.0));
 vec3 total=vec3(0.0);
 for(int k=0;k<64;++k){
  if(k>=n)break;
  float target=max(0.0,radius+amplitude*cos(harmonic+phase+float(k)*spacing));
  float weight=1.0-smoothstep(max(width,0.0),max(width,0.0)+max(softness,1e-5),abs(r-target));
  float hue=fract(float(k)/float(n)*hueCycles);
  vec3 rgb=clamp(abs(fract(vec3(hue)+vec3(0.0,0.6666667,0.3333333))*6.0-3.0)-1.0,0.0,1.0);
  total+=weight*rgb;
 }
 return total*max(gain,0.0);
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
  vec2 v102_p0=maker_iterative_coordinate_fold_2d(maker_uv,u_time,vec2(0.0),u_n102_iterations,u_n102_iteration_scale,u_n102_rotation,u_n102_speed,u_n102_fold_mode,u_n102_period,u_n102_symmetry,u_n102_sectors,u_n102_twist,u_n102_frequency,u_n102_response,u_n102_width,u_n102_exponent,u_n102_gain).folded;
  vec3 v216_p0=maker_harmonic_radial_accumulate(v102_p0,u_n216_radius,u_n216_amplitude,u_n216_frequency,u_n216_phase+u_time*u_n216_speed,u_n216_width,u_n216_softness,u_n216_count,u_n216_spacing,u_n216_hue_cycles,u_n216_gain);
  fragColor=vec4(clamp(v216_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
