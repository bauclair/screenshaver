#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Angular Wave Background — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Coordinate Feedback Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * 3D Grid Ray Step — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Inversion 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n7_speed = 1e0;
const float u_n7_scale = 1e0;
const vec3 u_n7_color_a = vec3(5.895873e-2,5.60844e-1,8.7440246e-1);
const vec3 u_n7_color_b = vec3(3.9900443e-1,7.083311e-1,9.785102e-1);
const vec3 u_n7_color_c = vec3(8.825898e-1,4.7840366e-1,7.676493e-1);
const vec3 u_n7_color_d = vec3(3.5520616e-1,1.9067432e-1,6.999903e-1);
const float u_n25_iterations = 8e0;
const float u_n25_scale = 2e1;
const float u_n25_strength = 1e0;
const float u_n25_speed = 1e0;
const float u_n71_cell_size = 1e0;
const float u_n93_radius = 1e0;
const float u_n93_center_x = 0e0;
const float u_n93_center_y = 0e0;
const float u_n93_center_z = 0e0;
const float u_n93_minimum_radius = 1e-1;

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
vec3 maker_independent_feedback(vec3 position,float time,float count,float scale,float strength,float speed){
  vec3 q=position;
  float phase=time*speed;
  int steps=int(clamp(floor(count+0.5),1.0,40.0));
  for(int k=0;k<40;k++){
    if(k>=steps)break;
    float angle=0.19+0.04*sin(phase*0.21+float(k)*0.3);
    float c=cos(angle),s=sin(angle);
    q.xy=mat2(c,-s,s,c)*q.xy;
    vec3 displacement=sin(q.yzx*1.7+vec3(0.0,1.9,3.8)+phase*0.17);
    q+=displacement*(0.18*strength/(1.0+0.12*float(k)));
  }
  return q/max(scale,0.001);
}
vec4 maker_grid_ray_step(vec3 p,vec3 d,float cellSize){float s=max(cellSize,0.00001);vec3 c=floor(p/s);if(dot(d,d)<1e-12)return vec4(c,-1.0);vec3 edge=vec3(d.x>0.0?c.x+1.0:c.x,d.y>0.0?c.y+1.0:c.y,d.z>0.0?c.z+1.0:c.z)*s;vec3 t=vec3(d.x==0.0?1e30:(edge.x-p.x)/d.x,d.y==0.0?1e30:(edge.y-p.y)/d.y,d.z==0.0?1e30:(edge.z-p.z)/d.z);t=max(t,vec3(0.0));float dt=min(t.x,min(t.y,t.z));vec3 delta=vec3(t.x<=dt+1e-6?sign(d.x):0.0,t.y<=dt+1e-6?sign(d.y):0.0,t.z<=dt+1e-6?sign(d.z):0.0);return vec4(c+delta,dt);}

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
  vec3 v25_p0=maker_independent_feedback(vec3(maker_uv,0.0),u_time,u_n25_iterations,u_n25_scale,u_n25_strength,u_n25_speed);
  vec3 v93_p0=(vec3(u_n93_center_x,u_n93_center_y,u_n93_center_z) + (max(u_n93_radius,0.001)*max(u_n93_radius,0.001)) * ((v25_p0)-vec3(u_n93_center_x,u_n93_center_y,u_n93_center_z)) / max(dot(((v25_p0)-vec3(u_n93_center_x,u_n93_center_y,u_n93_center_z)),((v25_p0)-vec3(u_n93_center_x,u_n93_center_y,u_n93_center_z))),max(u_n93_minimum_radius,0.001)*max(u_n93_minimum_radius,0.001)));
  vec3 v71_p1=maker_grid_ray_step(v93_p0,normalize(vec3(1.0,0.4,0.3)),u_n71_cell_size).xyz;
  vec3 v7_p0=maker_angular_waves(v71_p1,u_time*u_n7_speed,u_n7_scale,u_n7_color_a,u_n7_color_b,u_n7_color_c,u_n7_color_d);
  fragColor=vec4(clamp(v7_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
