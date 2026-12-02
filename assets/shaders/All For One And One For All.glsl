#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Look-at Camera Direction — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Angular Wave Background — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Radial Ray Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n5_fov = 6e1;
const float u_n5_aspect = 1.7777778e0;
const float u_n7_speed = 1e0;
const float u_n7_scale = 1e0;
const vec3 u_n7_color_a = vec3(1.3554947e-1,4.0150258e-1,6.3185596e-1);
const vec3 u_n7_color_b = vec3(9.5791906e-1,7.7932936e-1,6.2411606e-1);
const vec3 u_n7_color_c = vec3(4.5530963e-1,7.3973197e-1,8.150229e-1);
const vec3 u_n7_color_d = vec3(5.1740933e-2,4.2450497e-1,2.1502231e-1);
const float u_n53_density = 1.8e1;
const float u_n53_irregularity = 6.5e-1;
const float u_n53_speed = 7e-1;
const float u_n53_reach = 3.5e-1;
const float u_n53_sharpness = 1e1;
const float u_n53_distribution = 0e0;
const float u_n53_ray_count = 0e0;
const float u_n53_angular_width = 0e0;
const float u_n53_angular_softness = 0e0;
const float u_n53_angular_offset = 0e0;
const float u_n53_velocity_variation = 0e0;
const float u_n53_width_taper = 0e0;
const float u_n53_intensity_variation = 0e0;
const float u_n53_seed = 0e0;
const float u_n53_accumulation = 0e0;
const float u_n73_epsilon = 5e-3;
const float u_n73_strength = 1e0;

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
vec3 maker_look_at_camera_direction(vec3 eye,vec3 target,vec3 up,vec2 uv,float fov,float aspect){
 vec3 forward=target-eye;
 if(dot(forward,forward)<1e-10)forward=vec3(0.0,0.0,-1.0);
 forward=normalize(forward);
 vec3 upDir=dot(up,up)>1e-10?normalize(up):vec3(0.0,1.0,0.0);
 if(abs(dot(forward,upDir))>0.999)upDir=abs(forward.y)<0.9?vec3(0.0,1.0,0.0):vec3(1.0,0.0,0.0);
 vec3 right=normalize(cross(forward,upDir));
 vec3 cameraUp=cross(right,forward);
 float lens=tan(radians(clamp(fov,5.0,150.0))*0.5);
 vec2 screen=(uv*2.0-1.0)*vec2(clamp(aspect,0.25,4.0),1.0)*lens;
 return normalize(forward+right*screen.x+cameraUp*screen.y);
}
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
float maker_procedural_radial_rays(vec2 position,float time,float density,float irregularity,float speed,float reach,float sharpness){
  vec2 p=position-vec2(0.5);
  float radius=length(p);
  float angle=atan(p.y,p.x);
  float phase=time*speed;
  float n=max(density,1.0);
  float w=angle*n;
  // Independent angular harmonic design; no sampled noise or source-shader formulas.
  float perturb=(0.18*sin(w*0.73+phase*0.41)+0.11*sin(w*1.37-phase*0.29)+0.07*cos(w*2.11+phase*0.17));
  float carrier=0.5+0.5*cos(w+irregularity*perturb*5.0+phase*0.23);
  float beam=pow(max(carrier,0.0),max(sharpness,1.0));
  float envelope=exp(-radius/max(reach,0.001));
  float core=1.0-smoothstep(0.0,0.025,radius);
  return clamp(beam*envelope*(1.0-0.35*core),0.0,1.0);
}
struct MakerRays406 {float field;float dominant_index;float maximum_response;float normalized_response;};
MakerRays406 maker_rays406(vec2 position,float time,float density,float irregularity,float speed,float reach,float sharpness,float distribution,float ray_count,float angular_width,float angular_softness,float angular_offset,float velocity_variation,float width_taper,float intensity_variation,float seed,float accumulation){if(distribution<.5){float v=maker_procedural_radial_rays(position,time,density,irregularity,speed,reach,sharpness);return MakerRays406(v,-1.,v,v);}vec2 p=position-vec2(.5);float r=length(p),a=r>1e-8?atan(p.y,p.x):0.,w=angular_width/(1.+width_taper*r),env=exp(-r/max(reach,.001));int n=int(clamp(floor(ray_count+.5),1.,64.));float sum=0.,peak=0.,idx=0.;if(distribution<1.5){float q=(a-angular_offset-time*speed)*float(n)/6.2831853;idx=mod(floor(q+.5),float(n));peak=(1.-smoothstep(w,w+angular_softness,abs(fract(q+.5)-.5)*6.2831853/float(n)))*env;return MakerRays406(peak,idx,peak,peak);}for(int i=0;i<64;i++){if(i>=n)break;float k=float(i)+seed*17.3;float h=fract(sin(k*127.1)*43758.5453),v=fract(sin(k*311.7)*43758.5453),j=fract(sin(k*91.7)*43758.5453);float ph=6.2831853*h+angular_offset+time*(speed+velocity_variation*(2.*v-1.));float delta=abs(mod(a-ph+3.14159265,6.2831853)-3.14159265);float m=(1.-smoothstep(w,w+angular_softness,delta))*env*mix(1.,j,intensity_variation);sum+=m;if(m>peak){peak=m;idx=float(i);}}return MakerRays406(accumulation<.5?sum:(accumulation<1.5?sum/float(n):peak),idx,peak,sum/float(n));}
float maker_callable_53_0(vec3 maker_position);
float maker_field2d_53_4(vec2 p);
float maker_callable_53_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_rays406((maker_position).xy,u_time,u_n53_density,u_n53_irregularity,u_n53_speed,u_n53_reach,u_n53_sharpness,u_n53_distribution,u_n53_ray_count,u_n53_angular_width,u_n53_angular_softness,u_n53_angular_offset,u_n53_velocity_variation,u_n53_width_taper,u_n53_intensity_variation,u_n53_seed,u_n53_accumulation).field;}
float maker_field2d_53_4(vec2 p){return maker_callable_53_0(vec3(p,0.0));}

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
  vec3 v73_p0=normalize(vec3(-u_n73_strength*(maker_field2d_53_4(maker_uv+vec2(u_n73_epsilon,0.0))-maker_field2d_53_4(maker_uv-vec2(u_n73_epsilon,0.0)))/(2.0*max(u_n73_epsilon,0.00001)),-u_n73_strength*(maker_field2d_53_4(maker_uv+vec2(0.0,u_n73_epsilon))-maker_field2d_53_4(maker_uv-vec2(0.0,u_n73_epsilon)))/(2.0*max(u_n73_epsilon,0.00001)),1.0));
  vec3 v5_p0=maker_look_at_camera_direction(v73_p0,vec3(0.0),vec3(0.0,1.0,0.0),gl_FragCoord.xy/max(u_resolution,vec2(1.0)),u_n5_fov,u_n5_aspect);
  vec3 v7_p0=maker_angular_waves(v5_p0,u_time*u_n7_speed,u_n7_scale,u_n7_color_a,u_n7_color_b,u_n7_color_c,u_n7_color_d);
  fragColor=vec4(clamp(v7_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
