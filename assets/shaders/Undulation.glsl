#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Sinusoidal Wave Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Oblique Periodic Lattice Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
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
const float u_n120_sx = 1e0;
const float u_n120_sy = 1e0;
const float u_n120_xy = 5e-1;
const float u_n120_yx = 5e-1;
const float u_n120_px = 1e0;
const float u_n120_py = 1e0;
const float u_n120_rotation = 0e0;
const float u_n120_mode = 0e0;
const float u_n352_epsilon = 5e-3;
const float u_n352_strength = 1e0;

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
struct MakerOPL { vec2 local; vec2 cell; vec2 transformed; float radius; float boundary; };
MakerOPL maker_opl_eval(vec2 p,vec2 center,vec2 phase,float sx,float sy,float xy,float yx,float px,float py,float rotation,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||any(isnan(phase))||any(isinf(phase)))return MakerOPL(vec2(0.0),vec2(0.0),vec2(0.0),0.0,0.0);
 vec2 q=clamp(p,vec2(-1e6),vec2(1e6))-clamp(center,vec2(-1e6),vec2(1e6));
 float a=radians(rotation), c=cos(a), s=sin(a);
 q=vec2(c*q.x-s*q.y,s*q.x+c*q.y);
 vec2 t=clamp(vec2(sx*q.x+xy*q.y,yx*q.x+sy*q.y)+clamp(phase,vec2(-1e6),vec2(1e6)),vec2(-1e5),vec2(1e5));
 vec2 period=max(vec2(px,py),vec2(0.01));
 vec2 u=t/period+vec2(mode<0.5||mode>=1.5?0.5:0.0);
 vec2 cell=floor(u), f=fract(u), centered=(f-0.5)*period;
 vec2 local=centered;
 if(mode>=0.5&&mode<1.5)local=f*period;
 else if(mode>=1.5)local=centered*(1.0-2.0*mod(cell,2.0));
 vec2 b=min(f,1.0-f)*period;
 return MakerOPL(local,cell,t,length(centered),min(b.x,b.y));
}
vec2 maker_callable_107_0(vec3 maker_position);
float maker_callable_120_3(vec3 maker_position);
float maker_field2d_120_5(vec2 p);
vec2 maker_callable_107_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_iterative_sinusoidal_wave_fold((maker_position).xy,u_time,u_n107_iterations,u_n107_frequency,u_n107_amplitude,u_n107_speed,u_n107_phase_offset);}
float maker_callable_120_3(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_opl_eval(maker_callable_107_0(maker_position),vec2(0.0),vec2(0.0),u_n120_sx,u_n120_sy,u_n120_xy,u_n120_yx,u_n120_px,u_n120_py,u_n120_rotation,u_n120_mode).radius;}
float maker_field2d_120_5(vec2 p){return maker_callable_120_3(vec3(p,0.0));}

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
  vec3 v352_p0=normalize(vec3(-u_n352_strength*(maker_field2d_120_5(maker_uv+vec2(u_n352_epsilon,0.0))-maker_field2d_120_5(maker_uv-vec2(u_n352_epsilon,0.0)))/(2.0*max(u_n352_epsilon,0.00001)),-u_n352_strength*(maker_field2d_120_5(maker_uv+vec2(0.0,u_n352_epsilon))-maker_field2d_120_5(maker_uv-vec2(0.0,u_n352_epsilon)))/(2.0*max(u_n352_epsilon,0.00001)),1.0));
  fragColor=vec4(clamp(v352_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
