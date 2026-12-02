#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Stereographic Sphere Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Simplex Gradient Noise 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n117_radius = 1e0;
const float u_n117_axis = 1e0;
const float u_n117_pole = 0e0;
const float u_n117_plane_scale = 1e0;
const float u_n117_floor = 1e-6;
const float u_n117_cap = 1e4;
const float u_n356_frequency = 4e0;
const float u_n356_amplitude = 1e0;
const float u_n356_seed = 1e0;
const float u_n356_x_animation_speed = 0e0;
const float u_n356_y_animation_speed = 0e0;
const float u_n356_z_animation_speed = 2.5e-1;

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
struct MakerSSP {vec3 sphere;vec2 plane;vec3 normal;float fv;float iv;};
vec3 maker_ssp_pack(vec3 p,float axis){return axis<0.5?p.zxy:(axis<1.5?p.yzx:p);}
vec3 maker_ssp_unpack(vec3 p,float axis){return axis<0.5?p.yzx:(axis<1.5?p.zxy:p);}
MakerSSP maker_ssp(vec2 plane,vec3 sphere,vec3 center,float radius,float axis,float pole,float scale,float eps,float cap){
 MakerSSP r=MakerSSP(vec3(0.0),vec2(0.0),vec3(0.0),0.0,0.0);if(any(isnan(center))||any(isinf(center))||any(greaterThan(abs(center),vec3(1e8))))return r;
 float signp=pole<0.5?1.0:-1.0;
 if(!any(isnan(plane))&&!any(isinf(plane))&&all(lessThanEqual(abs(plane),vec2(1e8)))){vec2 q=plane/scale;float d=dot(q,q);vec3 n=vec3(2.0*q,signp*(d-1.0))/(1.0+d);r.normal=maker_ssp_pack(n,axis);r.sphere=center+radius*r.normal;r.fv=1.0;}
 if(!any(isnan(sphere))&&!any(isinf(sphere))&&all(lessThanEqual(abs(sphere),vec3(1e8)))){vec3 q=maker_ssp_unpack(sphere-center,axis);float l=length(q);if(l>1e-12){q/=l;float den=1.0-signp*q.z;if(den>=eps){vec2 v=scale*q.xy/den;if(length(v)<=cap){r.plane=v;r.iv=1.0;}}}}
 return r;
}
uint maker_b309_hash(uint x){x^=x>>16u;x*=0x7feb352du;x^=x>>15u;x*=0x846ca68bu;return x^(x>>16u);}vec3 maker_b309_grad(ivec3 i,uint s){uint h=maker_b309_hash(uint(i.x)^maker_b309_hash(uint(i.y))^maker_b309_hash(uint(i.z)+s));float z=2.*float(h&65535u)/65535.-1.;float a=6.2831853*float(h>>16u)/65536.;return vec3(sqrt(max(0.,1.-z*z))*vec2(cos(a),sin(a)),z);}
struct MakerB309SimplexGradientNoise3D {float signed_noise;float normalized_noise;vec3 gradient;float gradient_magnitude;};
MakerB309SimplexGradientNoise3D maker_b309_simplex_gradient_noise_3d(vec3 position,float frequency_multiplier,float time_offset,float frequency,float amplitude,float seed,float x_animation_speed,float y_animation_speed,float z_animation_speed,float tm){
float freq=frequency*clamp(frequency_multiplier,0.,100.);vec3 q=clamp(position*freq+vec3(x_animation_speed,y_animation_speed,z_animation_speed)*(tm+time_offset),-1e6,1e6);if(any(isnan(q))||any(isinf(q)))return MakerB309SimplexGradientNoise3D(0.,.5,vec3(0),0.);vec3 cell=floor(q+dot(q,vec3(1./3.)));vec3 x=q-cell+dot(cell,vec3(1./6.));vec3 a=vec3(0),b=vec3(1);if(x.x>=x.y){if(x.y>=x.z){a.x=1.;b.z=0.;}else if(x.x>=x.z){a.x=1.;b.y=0.;}else{a.z=1.;b.y=0.;}}else{if(x.x>=x.z){a.y=1.;b.z=0.;}else if(x.y>=x.z){a.y=1.;b.x=0.;}else{a.z=1.;b.x=0.;}}float n=0.;vec3 g=vec3(0);for(int i=0;i<4;i++){vec3 o=i==0?vec3(0):(i==1?a:(i==2?b:vec3(1)));vec3 d=x-o+float(i)/6.;float w=max(0.,.6-dot(d,d));vec3 h=maker_b309_grad(ivec3(cell+o),uint(seed));float z=dot(h,d);float w3=w*w*w;n+=w3*w*z;g+=w3*w*h-8.*w3*z*d;}n*=32.*amplitude;g*=32.*amplitude*freq;return MakerB309SimplexGradientNoise3D(n,clamp(.5+.5*n,0.,1.),g,length(g));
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
  float v117_p4=maker_ssp(maker_uv,vec3(0.0,-1.0,0.0),vec3(0.0),u_n117_radius,u_n117_axis,u_n117_pole,u_n117_plane_scale,u_n117_floor,u_n117_cap).iv;
  vec3 v356_p2=maker_b309_simplex_gradient_noise_3d(vec3(maker_uv,0.0),v117_p4,0.0,u_n356_frequency,u_n356_amplitude,u_n356_seed,u_n356_x_animation_speed,u_n356_y_animation_speed,u_n356_z_animation_speed,u_time).gradient;
  fragColor=vec4(clamp(v356_p2,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
