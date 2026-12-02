#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Smooth HSV Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Randomized Bokeh Disc Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n35_strength = 1.5e0;
const float u_n35_speed = 3e-1;
const float u_n35_octaves = 4e0;
const float u_n77_radius = 7e-2;
const float u_n77_radius_variation = 3.5e-1;
const float u_n77_shape_variation = 1.5e-1;
const float u_n77_edge_softness = 2e-2;
const float u_n77_glow_width = 8e-2;
const float u_n77_glow_strength = 5e-1;
const float u_n77_seed = 0e0;
const float u_n77_center_brightness = 0e0;
const float u_n77_rim_brightness = 0e0;
const float u_n77_rim_width = 0e0;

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
vec3 maker_smooth_hsv_color(float hue,float saturation,float value){
    float h=fract(hue)*6.0;
    vec3 phase=mod(vec3(h,h+4.0,h+2.0),6.0);
    vec3 rgb=clamp(2.0-abs(phase-3.0),0.0,1.0);
    rgb=rgb*rgb*(3.0-2.0*rgb);
    return clamp(value,0.0,1.0)*mix(vec3(1.0),rgb,clamp(saturation,0.0,1.0));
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
float maker_bokeh_hash(vec2 p){
 vec2 q=fract(p*vec2(0.1031,0.11369));
 q+=dot(q,q.yx+19.19);
 return fract((q.x+q.y)*q.x);
}
vec2 maker_bokeh_disc_data(vec2 p,vec2 cell,float radius,float variation,float shape,float softness,float halo,float strength,float seed){
 float h=maker_bokeh_hash(cell+vec2(seed,seed*0.73));
 float hx=maker_bokeh_hash(cell+vec2(seed+17.0,seed-9.0));
 float hy=maker_bokeh_hash(cell+vec2(seed-23.0,seed+31.0));
 float r=max(radius,0.0001)*max(0.05,1.0+(h*2.0-1.0)*clamp(variation,0.0,1.0));
 vec2 aspect=vec2(1.0+(hx*2.0-1.0)*clamp(shape,0.0,0.95),1.0+(hy*2.0-1.0)*clamp(shape,0.0,0.95));
 float d=length(p/max(aspect,vec2(0.05)))-r;
 float mask=1.0-smoothstep(-max(softness,0.0001),max(softness,0.0001),d);
 float glow=exp(-max(d,0.0)/max(halo,0.0001))*max(strength,0.0)*(1.0-mask);
 return vec2(mask,glow);
}
float maker_bokeh_disc_intensity(vec2 p,vec2 cell,float radius,float variation,float shape,float softness,float seed,float center_brightness,float rim_brightness,float rim_width){
 float h=maker_bokeh_hash(cell+vec2(seed,seed*0.73));
 float hx=maker_bokeh_hash(cell+vec2(seed+17.0,seed-9.0));
 float hy=maker_bokeh_hash(cell+vec2(seed-23.0,seed+31.0));
 float r=max(radius,0.0001)*max(0.05,1.0+(h*2.0-1.0)*clamp(variation,0.0,1.0));
 vec2 aspect=vec2(1.0+(hx*2.0-1.0)*clamp(shape,0.0,0.95),1.0+(hy*2.0-1.0)*clamp(shape,0.0,0.95));
 float d=length(p/max(aspect,vec2(0.05)))-r;
 float mask=1.0-smoothstep(-max(softness,0.0001),max(softness,0.0001),d);
 float rho=clamp((d+r)/r,0.0,1.0);
 float w=smoothstep(1.0-clamp(rim_width,0.01,1.0),1.0,rho);
 return mask*mix(clamp(center_brightness,0.0,2.0),clamp(rim_brightness,0.0,2.0),w);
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
  vec2 v35_p0=maker_warp_independent(maker_uv,u_n35_speed,u_n35_strength,u_n35_octaves);
  float v77_p1=maker_bokeh_disc_data(v35_p0,vec2(0.0),u_n77_radius,u_n77_radius_variation,u_n77_shape_variation,u_n77_edge_softness,u_n77_glow_width,u_n77_glow_strength,u_n77_seed).y;
  vec3 v22_p0=maker_smooth_hsv_color(maker_uv.x,1.0,v77_p1);
  fragColor=vec4(clamp(v22_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
