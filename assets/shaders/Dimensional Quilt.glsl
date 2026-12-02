#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Organic Coordinate Mutation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Fibonacci Spherical Lattice Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Environment Reflection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n45_strength = 2.5e-1;
const float u_n45_frequency = 3e0;
const float u_n45_speed = 3e-1;
const float u_n45_phase = 0e0;
const float u_n62_dot_radius = 2.5e-2;
const float u_n62_softness = 5e-3;
const float u_n62_angular_offset = 0e0;
const float u_n62_animation_speed = 0e0;
const float u_n144_frequency = 6e0;
const float u_n144_tile_scale = 5.5e0;
const float u_n144_strength = 5e-1;
const vec3 u_n144_sky_dark = vec3(5.493781e-1,1.427939e-1,5.792384e-1);
const vec3 u_n144_sky_bright = vec3(9.810042e-1,5.677917e-1,4.2618904e-1);
const vec3 u_n144_accent_color = vec3(3.8134354e-1,9.319345e-2,7.1455896e-1);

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
vec3 maker_bio_mutate(vec3 p,float strength,float frequency,float speed,float phase){
 vec3 q=p*max(frequency,0.001);float t=u_time*speed+phase;
 vec3 w=vec3(sin(q.y+0.61*q.z+t),sin(q.z-0.73*q.x+0.8*t),sin(q.x+0.47*q.y-0.6*t));
 return p+strength*w;
}
vec3 maker_fibl_point(float index,float count,float angle){
 float n=clamp(floor(count+0.5),1.0,4096.0);
 float i=clamp(floor(index+0.5),0.0,n-1.0);
 float y=1.0-2.0*(i+0.5)/n;
 float r=sqrt(max(0.0,1.0-y*y));
 float a=mod(i*2.399963229728653+angle,6.283185307179586);
 return vec3(r*cos(a),y,r*sin(a));
}
vec4 maker_fibl_nearest(vec3 p,vec3 center,float count,float angle){
 vec3 v=p-center; float len=length(v);
 vec3 d=len>1e-8?v/len:vec3(0.0,1.0,0.0);
 int n=int(clamp(floor(count+0.5),1.0,4096.0));
 int mid=clamp(int(floor((1.0-d.y)*float(n)*0.5)),0,n-1);
 vec3 q=maker_fibl_point(float(mid),float(n),angle);
 float best=dot(q-d,q-d); int winner=mid;
 for(int side=0;side<2;++side){
  int stepDir=side==0?-1:1;
  for(int k=1;k<4096;++k){
   int j=mid+k*stepDir; if(j<0||j>=n)break;
   float dy=1.0-2.0*(float(j)+0.5)/float(n)-d.y;
   if(dy*dy>best+0.000001)break;
   vec3 candidate=maker_fibl_point(float(j),float(n),angle);
   float ds=dot(candidate-d,candidate-d);
   if(ds<best||(ds==best&&j<winner)){best=ds;winner=j;}
  }
 }
 return vec4(maker_fibl_point(float(winner),float(n),angle),float(winner));
}
float maker_fibl_distance(vec3 p,vec3 center,vec3 q){
 vec3 v=p-center;float l=length(v);return length((l>1e-8?v/l:vec3(0.0,1.0,0.0))-q);
}
vec3 maker_procedural_env(vec3 direction,float frequency,float tileScale,float strength,vec3 skyDark,vec3 skyBright,vec3 accentColor){
 vec3 d=normalize(direction);
 float sky=smoothstep(-0.6,0.9,d.y);
 vec3 base=mix(skyDark,skyBright,sky);
 float f=max(frequency,0.001)/max(tileScale,0.001);
 vec2 uv=d.xz*f;
 vec2 grid=abs(fract(uv)-0.5);
 float lines=1.0-smoothstep(0.43,0.49,max(grid.x,grid.y));
 vec3 accent=accentColor*lines*(0.35+0.65*sky);
 return (base+accent)*strength;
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
  vec3 v45_p0=maker_bio_mutate(vec3(maker_uv,0.0),u_n45_strength,u_n45_frequency,u_n45_speed,u_n45_phase);
  vec3 v62_p2=maker_fibl_nearest(vec3(0.0),v45_p0,256.0,radians(u_n62_angular_offset+u_n62_animation_speed*u_time)).xyz;
  vec3 v144_p0=maker_procedural_env(reflect(normalize(v62_p2+vec3(0.000001)),normalize(vec3(0.0,1.0,0.0)+vec3(0.000001))),u_n144_frequency,u_n144_tile_scale,u_n144_strength,u_n144_sky_dark,u_n144_sky_bright,u_n144_accent_color);
  fragColor=vec4(clamp(v144_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
