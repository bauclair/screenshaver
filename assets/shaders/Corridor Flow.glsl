#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Angular Wave Background — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Organic Coordinate Mutation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Sphere Distribution — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rectangular Tunnel Intersection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n7_speed = 1e0;
const float u_n7_scale = 1e0;
const vec3 u_n7_color_a = vec3(2.5326937e-1,6.6748357e-1,1.8578698e-1);
const vec3 u_n7_color_b = vec3(1.3602778e-1,9.4399124e-1,8.0401516e-1);
const vec3 u_n7_color_c = vec3(3.6687055e-1,2.4463919e-1,8.810242e-1);
const vec3 u_n7_color_d = vec3(9.948775e-1,5.3983444e-1,8.1123225e-2);
const float u_n34_strength = 2.5e-1;
const float u_n34_frequency = 3e0;
const float u_n34_speed = 3e-1;
const float u_n34_phase = 0e0;
const float u_n76_spacing = 2e0;
const float u_n76_jitter = 6.5e-1;
const float u_n76_seed = 1e0;
const float u_n80_half_width = 1.35e0;
const float u_n80_half_height = 8.2e-1;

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
vec3 maker_bio_mutate(vec3 p,float strength,float frequency,float speed,float phase){
 vec3 q=p*max(frequency,0.001);float t=u_time*speed+phase;
 vec3 w=vec3(sin(q.y+0.61*q.z+t),sin(q.z-0.73*q.x+0.8*t),sin(q.x+0.47*q.y-0.6*t));
 return p+strength*w;
}
float maker_sphere_hash(vec3 p){p=fract(p*0.1031);p+=dot(p,p.yzx+19.19);return fract((p.x+p.z)*p.y);}vec3 maker_sphere_cell_center(vec3 cell,float spacing,float jitter,float seed){vec3 c=floor(cell);vec3 h=vec3(maker_sphere_hash(c+vec3(seed,1.0,3.0)),maker_sphere_hash(c+vec3(7.0,seed,5.0)),maker_sphere_hash(c+vec3(2.0,9.0,seed)));return (c+vec3(0.5)+(h-vec3(0.5))*clamp(jitter,0.0,1.0))*max(spacing,0.0001);}
vec4 maker_tunnel_hit(vec3 ro,vec3 rd,float hw,float hh){
 float best=1000000.0;float wall=-1.0;float eps=0.00001;
 float w=max(hw,0.00001),h=max(hh,0.00001);
 if(rd.y< -eps){float t=(-h-ro.y)/rd.y;vec3 p=ro+rd*t;if(t>eps&&t<best&&abs(p.x)<=w+eps){best=t;wall=0.0;}}
 if(rd.y> eps){float t=( h-ro.y)/rd.y;vec3 p=ro+rd*t;if(t>eps&&t<best&&abs(p.x)<=w+eps){best=t;wall=1.0;}}
 if(rd.x< -eps){float t=(-w-ro.x)/rd.x;vec3 p=ro+rd*t;if(t>eps&&t<best&&abs(p.y)<=h+eps){best=t;wall=2.0;}}
 if(rd.x> eps){float t=( w-ro.x)/rd.x;vec3 p=ro+rd*t;if(t>eps&&t<best&&abs(p.y)<=h+eps){best=t;wall=3.0;}}
 return vec4(best,wall,wall>=0.0?1.0:0.0,0.0);
}
vec3 maker_tunnel_hit_position(vec3 ro,vec3 rd,float hw,float hh){vec4 h=maker_tunnel_hit(ro,rd,hw,hh);return h.z>0.5?ro+rd*h.x:ro;}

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
  vec3 v80_p0=maker_tunnel_hit_position(vec3(0.0),normalize(vec3(maker_uv,1.35)),u_n80_half_width,u_n80_half_height);
  vec3 v34_p0=maker_bio_mutate(v80_p0,u_n34_strength,u_n34_frequency,u_n34_speed,u_n34_phase);
  vec3 v76_p0=maker_sphere_cell_center(v34_p0,u_n76_spacing,u_n76_jitter,u_n76_seed);
  vec3 v7_p0=maker_angular_waves(v76_p0,u_time*u_n7_speed,u_n7_scale,u_n7_color_a,u_n7_color_b,u_n7_color_c,u_n7_color_d);
  fragColor=vec4(clamp(v7_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
