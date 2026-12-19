#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Gradient-Attenuated Fractal Noise 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Orbital Path 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Angular Wave Background — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":79,"module_id":"screenshaver.noise.gradient_attenuated_fractal_noise_2d","name":"Gradient-Attenuated Fractal Noise 2D"},{"id":112,"module_id":"screenshaver.geometry.spherical_orbital_path_3d","name":"Spherical Orbital Path 3D"},{"id":135,"module_id":"screenshaver.color.angular_wave_background","name":"Angular Wave Background"}],"connections":[{"from":{"node":79,"id":"attenuation","name":"Attenuation","ty":"float"},"to":{"node":112,"id":"time_offset","name":"Time Offset","ty":"float"}},{"from":{"node":135,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":112,"id":"lateral_direction","name":"Lateral Direction","ty":"vec3"},"to":{"node":135,"id":"direction","name":"Direction","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n79_frequency = 3e0;
const float u_n79_amplitude = 1e0;
const float u_n79_octaves = 4e0;
const float u_n79_lacunarity = 2e0;
const float u_n79_persistence = 5e-1;
const float u_n79_rotation = 3e1;
const float u_n79_attenuation = 1e0;
const float u_n79_seed = 1e0;
const float u_n79_speed = 8.0281734e-1;
const float u_n112_radius = 1e0;
const float u_n112_inclination = 3e1;
const float u_n112_orbital_speed = 4.5e1;
const float u_n112_precession_speed = 5e0;
const float u_n112_wobble_amplitude = 5e0;
const float u_n112_wobble_frequency = 1e0;
const float u_n112_initial_phase = 0e0;
const float u_n135_speed = 1e0;
const float u_n135_scale = 1e-1;
const vec3 u_n135_color_a = vec3(7.251167e-1,4.6635714e-1,7.327485e-2);
const vec3 u_n135_color_b = vec3(7.327485e-2,7.251167e-1,1.4043611e-1);
const vec3 u_n135_color_c = vec3(7.327485e-2,3.3203453e-1,7.251167e-1);
const vec3 u_n135_color_d = vec3(7.251167e-1,7.327485e-2,6.5795547e-1);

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
#if __VERSION__ < 130
vec2 maker_gafn2_grad(vec2 cell,float seed,float phase) {
 vec3 h=fract(vec3(mod(cell,289.0),mod(seed,289.0))*vec3(0.1031,0.1030,0.0973));
 h+=dot(h,h.yzx+19.19);
 float angle=6.28318530718*fract((h.x+h.y)*h.z)+phase;
 return vec2(cos(angle),sin(angle));
}
#else
uint maker_gafn2_hash(uint x){x ^= x >> 16u; x *= 0x7feb352du; x ^= x >> 15u; x *= 0x846ca68bu; return x ^ (x >> 16u);}
vec2 maker_gafn2_grad(ivec2 c,uint seed,float phase){uint h=maker_gafn2_hash(uint(c.x)^maker_gafn2_hash(uint(c.y)^seed));float a=float(h & 65535u)*0.00009587379924+phase;return vec2(cos(a),sin(a));}
#endif
vec3 maker_gafn2_eval(vec2 p,float t,float freq,float amp,float seed,float speed,float phase,float mode){
 if(any(isnan(p))||any(isinf(p))||isnan(t)||isinf(t)) return vec3(0.0);
 vec2 q=mod(clamp(p,vec2(-1e8),vec2(1e8))*freq,65536.0); vec2 f=fract(q);
 vec2 w=mode<0.5?f*f*(3.0-2.0*f):f*f*f*(f*(6.0*f-15.0)+10.0);
 vec2 dw=mode<0.5?6.0*f*(1.0-f):30.0*f*f*(f-1.0)*(f-1.0);
 float a=radians(mod(clamp(t,-1e8,1e8)*speed+phase,360.0));
#if __VERSION__ < 130
 vec2 c=floor(q);
 float s=floor(clamp(seed,0.0,65535.0));
 vec2 g0=maker_gafn2_grad(c,s,a);
 vec2 g1=maker_gafn2_grad(mod(c+vec2(1.0,0.0),65536.0),s,a);
 vec2 g2=maker_gafn2_grad(mod(c+vec2(0.0,1.0),65536.0),s,a);
 vec2 g3=maker_gafn2_grad(mod(c+vec2(1.0),65536.0),s,a);
#else
 ivec2 c=ivec2(floor(q));uint s=uint(clamp(seed,0.0,65535.0));
 vec2 g0=maker_gafn2_grad(c,s,a),g1=maker_gafn2_grad((c+ivec2(1,0))%65536,s,a),g2=maker_gafn2_grad((c+ivec2(0,1))%65536,s,a),g3=maker_gafn2_grad((c+ivec2(1,1))%65536,s,a);
#endif
 float v0=dot(g0,f),v1=dot(g1,f-vec2(1,0)),v2=dot(g2,f-vec2(0,1)),v3=dot(g3,f-vec2(1));
 float lo=mix(v0,v1,w.x),hi=mix(v2,v3,w.x);
 vec2 dlo=mix(g0,g1,w.x)+vec2((v1-v0)*dw.x,0),dhi=mix(g2,g3,w.x)+vec2((v3-v2)*dw.x,0);
 vec2 grad=(mix(dlo,dhi,w.y)+vec2(0,(hi-lo)*dw.y))*freq;
 if(abs(p.x)>1e8) grad.x=0.0;if(abs(p.y)>1e8) grad.y=0.0;
 return vec3(mix(lo,hi,w.y),grad)*amp*0.70710678118;
}
vec4 maker_gafn2_fractal(vec2 p,float t,float freq,float amp,float oct,float lac,float pers,float angle,float k,float seed,float speed){
 if(any(isnan(p))||any(isinf(p))||isnan(t)||isinf(t))return vec4(0.0);
 p=clamp(p,vec2(-1e6),vec2(1e6)); float a=1.0,h=0.0,total=0.0,att=0.0;vec2 g=vec2(0.0);float theta=radians(angle);mat2 R=mat2(cos(theta),sin(theta),-sin(theta),cos(theta)),M=mat2(1.0);float f=freq;
 for(int i=0;i<8;++i){if(i>=int(clamp(floor(oct+0.5),1.0,8.0)))break;
 vec3 n=maker_gafn2_eval(M*p,t,f,1.0,mod(seed+float(i)*101.0,65536.0),speed,0.0,1.0);
 g+=a*(n.yz*M);float w=1.0/(1.0+k*dot(g,g));h+=a*n.x*w;att+=a*w;total+=a;a*=pers;f=min(f*lac,4096.0);M=R*M;}
 return vec4(amp*h/max(total,1e-6),g,att/max(total,1e-6));
}
struct MakerOrbit {vec3 p;vec3 radial;vec3 tangent;vec3 velocity;vec3 lateral;float speed;};
vec3 maker_orbit_rx(vec3 p,float a){return vec3(p.x,cos(a)*p.y-sin(a)*p.z,sin(a)*p.y+cos(a)*p.z);}
vec3 maker_orbit_rz(vec3 p,float a){return vec3(cos(a)*p.x-sin(a)*p.y,sin(a)*p.x+cos(a)*p.y,p.z);}
MakerOrbit maker_orbit(float t,vec3 c,float r,float inc,float os,float ps,float wa,float wf,float phase){r=clamp(r,0.0,20.0);float w=radians(os),v=radians(ps),k=6.28318530718*wf,a=w*t+radians(phase),b=radians(wa)*sin(k*t),bd=radians(wa)*k*cos(k*t);vec3 u=vec3(cos(a)*cos(b),sin(a)*cos(b),sin(b));vec3 du=w*vec3(-sin(a)*cos(b),cos(a)*cos(b),0.0)+bd*vec3(-cos(a)*sin(b),-sin(a)*sin(b),cos(b));vec3 n=maker_orbit_rz(maker_orbit_rx(u,radians(inc)),v*t);vec3 vel=r*(maker_orbit_rz(maker_orbit_rx(du,radians(inc)),v*t)+v*cross(vec3(0,0,1),n));float s=length(vel);vec3 tangent=s>1e-8?vel/s:normalize(cross(abs(n.z)<0.9?vec3(0,0,1):vec3(1,0,0),n));return MakerOrbit(c+r*n,n,tangent,vel,normalize(cross(n,tangent)),s);}
vec3 maker_angular_waves(vec3 direction,float time,float frequency,vec3 a,vec3 b,vec3 c,vec3 d){
 vec3 ray=normalize(direction);
 float angle=atan(ray.x,ray.z)*frequency;
 float k=clamp(ray.y*0.5+0.5,0.0,1.0);
 float mask=1.0-smoothstep(0.5,0.8,k);
 float w1=sin(angle*2.0+time)*sin(angle*10.0+time)*sin(angle*4.0);
 float w2=sin(angle*10.0+time+10.0)*sin(angle*2.0+time+10.0)*sin(angle*6.0+10.0);
 float w3=sin(angle*5.0+time+20.0)*sin(angle*3.0+time+30.0)*sin(angle*8.0+20.0);
 float w4=sin(angle*3.0+time+30.0)*sin(angle*5.0+time+20.0)*sin(angle*10.0+30.0);
 return max(vec3(0.0),vec3(1.0-k)+mask*(w1*a+w2*b+w3*c+w4*d));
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
  float v79_p3=maker_gafn2_fractal(maker_uv,u_time+0.0,u_n79_frequency,u_n79_amplitude,u_n79_octaves,u_n79_lacunarity,u_n79_persistence,u_n79_rotation,u_n79_attenuation,u_n79_seed,u_n79_speed).w;
  vec3 v112_p4=maker_orbit(u_time+v79_p3,vec3(0.0),u_n112_radius+0.0,u_n112_inclination,u_n112_orbital_speed,u_n112_precession_speed,u_n112_wobble_amplitude,u_n112_wobble_frequency,u_n112_initial_phase).lateral;
  vec3 v135_p0=maker_angular_waves(v112_p4,u_time*u_n135_speed,u_n135_scale,u_n135_color_a,u_n135_color_b,u_n135_color_c,u_n135_color_d);
  fragColor=vec4(clamp(v135_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
