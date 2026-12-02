#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Sinusoidal Wave Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Kaleidoscopic Sector Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Soft Interference Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n107_iterations = 7e0;
const float u_n107_frequency = 2.5e0;
const float u_n107_amplitude = 1.2e-1;
const float u_n107_speed = 5e-1;
const float u_n107_phase_offset = 6.5e-1;
const float u_n110_sectors = 1.2e1;
const float u_n110_rotation = 0e0;
const float u_n110_speed = 0e0;
const float u_n110_scale = 1e0;
const float u_n110_symmetry_mode = 0e0;
const float u_n110_angular_smoothing = 0e0;
const float u_n110_smoothing_profile = 0e0;
const float u_n300_frequency = 1e0;
const float u_n300_distortion = 2.2e-1;
const float u_n300_speed = 1e0;
const float u_n300_phase = 0e0;
const float u_n379_epsilon = 5e-3;
const float u_n379_strength = 1e0;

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
vec2 maker_iterative_sinusoidal_wave_fold(vec2 p,float time,float iterations,float frequency,float amplitude,float speed,float phase_offset){vec2 q=p;int count=clamp(int(floor(iterations+0.5)),1,8);float t=time*speed;for(int j=0;j<8;j++){if(j>=count)break;float layer=float(j)+1.0;float fx=frequency*(1.0+0.38*layer);float fy=frequency*(1.0+0.27*layer);float wave=sin(q.x*fx+t+layer*phase_offset)*cos(q.y*fy-t*0.7+layer*0.43);q.y+=amplitude*wave/(1.0+0.24*layer);}return q;}
vec2 maker_kaleidoscopic_sector_fold(vec2 p,float sectors,float rotation,float speed,float scale,float mode,float angular_smoothing,float smoothing_profile){
 float n=clamp(floor(sectors+0.5),2.0,32.0);
 float sector=6.28318530718/n;
 if(dot(p,p)==0.0) return vec2(0.0);
 float angle=atan(p.y,p.x)-rotation-u_time*speed;
 float folded=abs(mod(angle+0.5*sector,sector)-0.5*sector);
 if(mode<.5 && angular_smoothing>0.){float k=sector*clamp(angular_smoothing,0.,.24);float a=folded;float b=.5*sector-a;if(a<k)folded=smoothing_profile<.5?.5*k+.5*a*a/k:k*(sqrt(1.+a*a/(k*k))*1.41421356237-1.);else if(b<k)folded=.5*sector-(smoothing_profile<.5?.5*k+.5*b*b/k:k*(sqrt(1.+b*b/(k*k))*1.41421356237-1.));}
 if(mode>=0.5) folded=mod(angle+0.5*sector,sector)-0.5*sector;
 return vec2(cos(folded),sin(folded))*length(p)*max(scale,0.0001);
}
float maker_soft_interference_field(vec2 p,float frequency,float distortion,float speed,float phase){
 vec2 q=p*max(frequency,0.0001);
 float t=u_time*speed;
 q.x+=distortion*sin(q.y*1.35+t*0.31+phase);
 q.y+=distortion*0.83*sin(q.x*1.10-t*0.27+phase*1.3);
 float a=sin(q.x*1.55+q.y*0.72+t*0.34+phase);
 float b=sin(q.y*1.82-q.x*0.48-t*0.29+phase*1.7);
 float c=sin((q.x+q.y)*0.91+t*0.21-phase*0.8);
 return (a+b+c)/3.0;
}
vec2 maker_callable_110_0(vec3 maker_position);
vec2 maker_callable_107_0(vec3 maker_position);
float maker_callable_300_0(vec3 maker_position);
float maker_field2d_300_1(vec2 p);
vec2 maker_callable_110_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_kaleidoscopic_sector_fold((maker_position).xy,u_n110_sectors,u_n110_rotation,u_n110_speed,u_n110_scale,u_n110_symmetry_mode,u_n110_angular_smoothing,u_n110_smoothing_profile);}
vec2 maker_callable_107_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_iterative_sinusoidal_wave_fold(maker_callable_110_0(maker_position),u_time,u_n107_iterations,u_n107_frequency,u_n107_amplitude,u_n107_speed,u_n107_phase_offset);}
float maker_callable_300_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_soft_interference_field(maker_callable_107_0(maker_position),u_n300_frequency,u_n300_distortion,u_n300_speed,u_n300_phase);}
float maker_field2d_300_1(vec2 p){return maker_callable_300_0(vec3(p,0.0));}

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
  vec2 v110_p0=maker_kaleidoscopic_sector_fold(maker_uv,u_n110_sectors,u_n110_rotation,u_n110_speed,u_n110_scale,u_n110_symmetry_mode,u_n110_angular_smoothing,u_n110_smoothing_profile);
  vec2 v107_p0=maker_iterative_sinusoidal_wave_fold(v110_p0,u_time,u_n107_iterations,u_n107_frequency,u_n107_amplitude,u_n107_speed,u_n107_phase_offset);
  vec3 v379_p0=normalize(vec3(-u_n379_strength*(maker_field2d_300_1(v107_p0+vec2(u_n379_epsilon,0.0))-maker_field2d_300_1(v107_p0-vec2(u_n379_epsilon,0.0)))/(2.0*max(u_n379_epsilon,0.00001)),-u_n379_strength*(maker_field2d_300_1(v107_p0+vec2(0.0,u_n379_epsilon))-maker_field2d_300_1(v107_p0-vec2(0.0,u_n379_epsilon)))/(2.0*max(u_n379_epsilon,0.00001)),1.0));
  fragColor=vec4(clamp(v379_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
