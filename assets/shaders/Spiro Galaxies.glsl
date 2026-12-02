#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Harmonic Radial Curve Accumulation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Vortex Vector Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n216_radius = 4.5e-1;
const float u_n216_amplitude = 2e-1;
const float u_n216_frequency = 2.2290504e0;
const float u_n216_phase = -9.47743e-1;
const float u_n216_speed = 3e-1;
const float u_n216_width = 1.2e-2;
const float u_n216_softness = 8e-3;
const float u_n216_count = 1.6927374e1;
const float u_n216_spacing = 4.648984e-1;
const float u_n216_hue_cycles = 1e0;
const float u_n216_gain = 7.1173185e-1;
const float u_n251_fx = 2.2975893e0;
const float u_n251_fy = 4.083125e0;
const float u_n251_sx = -8.9047617e-1;
const float u_n251_sy = 9.761906e-2;
const float u_n251_px = -6.428571e1;
const float u_n251_py = -3.857143e1;
const float u_n251_orientation = 2.1428572e1;
const float u_n251_rotation = 0e0;
const float u_n251_rotation_speed = -7.285712e1;
const float u_n251_strength = 7.023809e-1;
const float u_n251_displacement = -1.5952381e0;
const float u_n251_mode = 2e0;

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
struct MakerPVFResult { vec2 v; float magnitude; vec2 direction; float potential; vec2 displaced; };
mat2 maker_pvf_rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
MakerPVFResult maker_pvf_eval(vec2 p,float offset,vec2 phase,float fx,float fy,float sx,float sy,float px,float py,float orientation,float rotation,float rotation_speed,float strength,float displacement,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(offset)||isinf(offset)||isnan(u_time)||isinf(u_time))return MakerPVFResult(vec2(0),0.0,vec2(0),0.0,vec2(0));
 p=clamp(p,vec2(-1e4),vec2(1e4));float t=clamp(u_time+offset,-1e5,1e5);mat2 r=maker_pvf_rot(radians(orientation));vec2 q=transpose(r)*p;vec2 k=vec2(fx,fy);vec2 a=k*q+vec2(sx,sy)*t+radians(vec2(px,py))+clamp(phase,vec2(-1e5),vec2(1e5));vec2 s=sin(a),c=cos(a);vec2 v=vec2(fy*s.x*c.y,-fx*c.x*s.y);float m=length(v);if(mode>=0.5)v=mode<1.5?(m>1e-6?v/m:vec2(0)):v/sqrt(1.0+m*m);v=r*maker_pvf_rot(radians(rotation+rotation_speed*t))*v*strength;m=length(v);return MakerPVFResult(v,m,m>1e-6?v/m:vec2(0),s.x*s.y,p+v*displacement);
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
  vec2 v251_p0=maker_pvf_eval(maker_uv,0.0,vec2(0.0),u_n251_fx,u_n251_fy,u_n251_sx,u_n251_sy,u_n251_px,u_n251_py,u_n251_orientation,u_n251_rotation,u_n251_rotation_speed,u_n251_strength,u_n251_displacement,u_n251_mode).v;
  vec3 v216_p0=maker_harmonic_radial_accumulate(v251_p0,u_n216_radius,u_n216_amplitude,u_n216_frequency,u_n216_phase+u_time*u_n216_speed,u_n216_width,u_n216_softness,u_n216_count,u_n216_spacing,u_n216_hue_cycles,u_n216_gain);
  fragColor=vec4(clamp(v216_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
