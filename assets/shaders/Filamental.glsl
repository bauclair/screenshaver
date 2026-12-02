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
 * Euclidean Voronoi Boundary Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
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
const float u_n61_density = 5e0;
const float u_n61_jitter = 7.5e-1;
const float u_n61_width = 6e-2;
const float u_n61_softness = 3.5e-2;
const float u_n61_animation_amplitude = 0e0;
const float u_n61_animation_speed = 0e0;
const float u_n61_animation_phase = 0e0;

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
vec2 maker_evb_hash(vec2 cell){
    uvec2 v = floatBitsToUint(cell + vec2(103.7, 271.9));
    uint a = v.x * 1664525u + v.y * 1013904223u;
    uint b = v.y * 22695477u + v.x * 1103515245u;
    a ^= a >> 16; a *= 2246822519u; a ^= a >> 13;
    b ^= b >> 15; b *= 3266489917u; b ^= b >> 16;
    return vec2(float(a & 0x00ffffffu), float(b & 0x00ffffffu)) / 16777216.0;
}
vec2 maker_evb_site(vec2 cell,float jitter){
    return cell + vec2(0.5) + (maker_evb_hash(cell)-vec2(0.5))*clamp(jitter,0.0,1.0);
}
vec2 maker_evb_sample(vec2 position,float density,float jitter){
    vec2 p=position*max(density,0.0001);
    vec2 cell=floor(p);
    vec2 closest=vec2(0.0);
    float nearest=1e12;
    for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){
        vec2 site=maker_evb_site(cell+vec2(float(x),float(y)),jitter);
        float d=dot(p-site,p-site);
        if(d<nearest){nearest=d;closest=site;}
    }
    float boundary=1e12;
    for(int y=-2;y<=2;y++)for(int x=-2;x<=2;x++){
        vec2 site=maker_evb_site(cell+vec2(float(x),float(y)),jitter);
        vec2 delta=site-closest;
        float len=length(delta);
        if(len<0.000001)continue;
        // Distance from p to the bisector separating the nearest site and this site.
        float bisector=dot(0.5*(site+closest)-p,delta)/len;
        boundary=min(boundary,bisector);
    }
    return vec2(sqrt(nearest),boundary);
}
struct MakerEVBAnimated {float nearest;float boundary;vec2 feature_point_displacement;vec2 feature_point_position;vec2 cell_identifier;};
vec2 maker_evb_animated_site(vec2 cell,float jitter,float amp,float phase){vec2 base=maker_evb_site(cell,jitter);if(amp<=0.)return base;vec2 h=maker_evb_hash(cell+vec2(17.,43.));vec2 moving=cell+.5+.499*vec2(sin(phase+6.2831853*h.x),cos(phase+6.2831853*h.y));return mix(base,moving,clamp(amp,0.,1.));}
MakerEVBAnimated maker_evb_animated(vec2 position,float density,float jitter,float amp,float speed,float phase,float tm){vec2 p=position*max(density,.0001),cell=floor(p),closest=vec2(0),id=vec2(0);float nearest=1e12;float t=6.2831853*speed*tm+radians(phase);for(int y=-2;y<=2;y++)for(int x=-2;x<=2;x++){if(amp<=0.&&(abs(x)>1||abs(y)>1))continue;vec2 c=cell+vec2(float(x),float(y)),s=maker_evb_animated_site(c,jitter,amp,t);float dist=dot(p-s,p-s);if(dist<nearest){nearest=dist;closest=s;id=c;}}float boundary=1e12;for(int y=-3;y<=3;y++)for(int x=-3;x<=3;x++){if(amp<=0.&&(abs(x)>2||abs(y)>2))continue;vec2 s=maker_evb_animated_site(cell+vec2(float(x),float(y)),jitter,amp,t),delta=s-closest;float len=length(delta);if(len<.000001)continue;boundary=min(boundary,dot(.5*(s+closest)-p,delta)/len);}return MakerEVBAnimated(sqrt(nearest),boundary,closest-p,closest,id);}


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
  float v61_p2=(u_n61_animation_amplitude<=0.0?(1.0-smoothstep(max(u_n61_width,0.0001),max(u_n61_width,0.0001)+max(u_n61_softness,0.0001),maker_evb_sample(v35_p0,u_n61_density,u_n61_jitter).y)):(1.0-smoothstep(max(u_n61_width,0.0001),max(u_n61_width,0.0001)+max(u_n61_softness,0.0001),maker_evb_animated(v35_p0,u_n61_density,u_n61_jitter,u_n61_animation_amplitude,u_n61_animation_speed,u_n61_animation_phase,u_time).boundary)));
  vec3 v22_p0=maker_smooth_hsv_color(maker_uv.x,1.0,v61_p2);
  fragColor=vec4(clamp(v22_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
