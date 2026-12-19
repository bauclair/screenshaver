#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Crystallographic Symmetry Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Conoscopic Interference Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n113_group = 3e0;
const float u_n113_spacing = 1e0;
const float u_n113_orientation = 0e0;
const float u_n119_strength = 1.5e0;
const float u_n119_speed = 3e-1;
const float u_n119_octaves = 4e0;
const float u_n234_retardation_nm = 5e3;
const float u_n234_angular_scale = 1e0;
const float u_n234_axis_angle = 0e0;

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
struct MakerCSResult { vec2 fundamental; vec2 uv; vec2 cell; float boundary; };
vec2 maker_cs_rot(vec2 p,float a){float c=cos(a),s=sin(a);return vec2(c*p.x-s*p.y,s*p.x+c*p.y);}
MakerCSResult maker_cs_eval(vec2 p,vec2 center,float scale,float am,float group,float spacing,float orientation){
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(scale)||isinf(scale)||isnan(am)||isinf(am))return MakerCSResult(vec2(0),vec2(0),vec2(0),0.);
 vec2 q=clamp(maker_cs_rot(clamp(p,vec2(-1e6),vec2(1e6))-clamp(center,vec2(-1e6),vec2(1e6)),-radians(orientation)-mod(am,6.28318530718))/(spacing*clamp(scale,0.0001,100.)),vec2(-1e6),vec2(1e6));
 bool hex=group>=1.5;bool mirror=group<1.5?group>=0.5:group>=2.5;float h=0.866025403784;vec2 cell;vec2 v;
 if(hex){vec2 a=vec2(q.x-q.y/(2.*h),q.y/h);vec2 b=floor(a+0.5);float best=1e20;cell=b;v=vec2(0);for(int j=-1;j<=1;j++)for(int i=-1;i<=1;i++){vec2 k=b+vec2(i,j);vec2 z=q-vec2(k.x+0.5*k.y,h*k.y);float d=dot(z,z);if(d<best){best=d;cell=k;v=z;}}}else{cell=floor(q+0.5);v=q-cell;}
 float sector=hex?1.047197551197:1.570796326795;float r=length(v);float a=r>0.?mod(atan(v.y,v.x),sector):0.;if(mirror)a=min(a,sector-a);vec2 f=r*vec2(cos(a),sin(a));float end=mirror?sector*0.5:sector;
 float boundary=min(f.y,abs(sin(end)*f.x-cos(end)*f.y));boundary=min(boundary,0.5-f.x);if(!mirror)boundary=min(boundary,hex?0.5-dot(f,vec2(0.5,h)):0.5-f.y);
 vec2 uv=clamp(f/vec2(0.5,mirror?(hex?0.288675134595:0.5):(hex?0.57735026919:0.5)),0.,1.);
 return MakerCSResult(f,uv,cell,max(boundary,0.));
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
struct MakerAC_conoscopic_interference_field_2d{vec3 color;float intensity;float retardation;};
MakerAC_conoscopic_interference_field_2d maker_ac_conoscopic_interference_field_2d(vec2 position,float retardation_nm,float angular_scale,float axis_angle){
vec2 q=clamp(position,-100.,100.)*angular_scale;float r2=dot(q,q);float a=r2>1e-12?atan(q.y,q.x):0.;float opd=retardation_nm*r2/(1.+r2);float s=sin(2.*(a-radians(axis_angle)));vec3 v=sin(3.14159265*opd/vec3(650.,530.,450.));vec3 c=s*s*v*v;return MakerAC_conoscopic_interference_field_2d(c,dot(c,vec3(.2126,.7152,.0722)),opd);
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
  vec2 v119_p0=maker_warp_independent(maker_uv,u_n119_speed,u_n119_strength,u_n119_octaves);
  vec2 v113_p0=maker_cs_eval(maker_uv,v119_p0,1.0,0.0,u_n113_group,u_n113_spacing,u_n113_orientation).fundamental;
  vec3 v234_p0=maker_ac_conoscopic_interference_field_2d(v113_p0,u_n234_retardation_nm,u_n234_angular_scale,u_n234_axis_angle).color;
  fragColor=vec4(clamp(v234_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
