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
 * Iterative Spiral Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n7_speed = 1e0;
const float u_n7_scale = 1e0;
const vec3 u_n7_color_a = vec3(8.2119507e-1,1.9915688e-1,4.7262e-2);
const vec3 u_n7_color_b = vec3(3.4894937e-1,7.6852125e-1,4.7795907e-1);
const vec3 u_n7_color_c = vec3(5.994193e-2,6.058086e-1,6.02793e-1);
const vec3 u_n7_color_d = vec3(7.5180763e-1,9.794165e-1,5.613901e-3);
const float u_n34_strength = 2.5e-1;
const float u_n34_frequency = 3e0;
const float u_n34_speed = 3e-1;
const float u_n34_phase = 0e0;
const float u_n49_iterations = 1.2e1;
const float u_n49_rotation = 4.5e-1;
const float u_n49_radial_scale = 1.12e0;
const float u_n49_frequency = 4e0;
const float u_n49_decay = 8.5e-1;
const float u_n49_speed = 2.5e-1;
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
float maker_aurora_spiral(vec2 p,float iterations,float rotation,float radial_scale,float frequency,float decay,float speed){int count=int(clamp(floor(iterations+0.5),1.0,32.0));float radius=length(p);float angle=atan(p.y,p.x);float sum=0.0;float total=0.0;float weight=1.0;float scale=1.0;float shrink=clamp(decay,0.1,1.0);float step_scale=clamp(radial_scale,0.5,2.0);for(int i=0;i<32;i++){if(i>=count)break;float a=angle+float(i)*rotation;float r=radius*scale;float wave=0.5+0.5*cos(6.28318530718*frequency*r+2.0*sin(a*3.0+u_time*speed));sum+=weight*wave;total+=weight;weight*=shrink;scale*=step_scale;}return clamp(sum/max(total,0.00001),0.0,1.0);}
float maker_callable_49_0(vec3 maker_position);
float maker_field2d_49_1(vec2 p);
float maker_callable_49_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_aurora_spiral((maker_position).xy,u_n49_iterations,u_n49_rotation,u_n49_radial_scale,u_n49_frequency,u_n49_decay,u_n49_speed);}
float maker_field2d_49_1(vec2 p){return maker_callable_49_0(vec3(p,0.0));}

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
  vec3 v73_p0=normalize(vec3(-u_n73_strength*(maker_field2d_49_1(maker_uv+vec2(u_n73_epsilon,0.0))-maker_field2d_49_1(maker_uv-vec2(u_n73_epsilon,0.0)))/(2.0*max(u_n73_epsilon,0.00001)),-u_n73_strength*(maker_field2d_49_1(maker_uv+vec2(0.0,u_n73_epsilon))-maker_field2d_49_1(maker_uv-vec2(0.0,u_n73_epsilon)))/(2.0*max(u_n73_epsilon,0.00001)),1.0));
  vec3 v34_p0=maker_bio_mutate(v73_p0,u_n34_strength,u_n34_frequency,u_n34_speed,u_n34_phase);
  vec3 v7_p0=maker_angular_waves(v34_p0,u_time*u_n7_speed,u_n7_scale,u_n7_color_a,u_n7_color_b,u_n7_color_c,u_n7_color_d);
  fragColor=vec4(clamp(v7_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
