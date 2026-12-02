#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * RGB Transfer Function — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Möbius Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Angular Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Conoscopic Interference Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n63_mode = 0e0;
const float u_n63_gamma = 2.2e0;
const float u_n63_range = 0e0;
const float u_n154_a_real = 1e0;
const float u_n154_a_imaginary = 0e0;
const float u_n154_b_real = 0e0;
const float u_n154_b_imaginary = 0e0;
const float u_n154_c_real = 0e0;
const float u_n154_c_imaginary = 0e0;
const float u_n154_d_real = 1e0;
const float u_n154_d_imaginary = 0e0;
const float u_n154_denominator_floor = 1e-6;
const float u_n154_maximum_output = 1e4;
const float u_n178_amplitude = 3.5e1;
const float u_n178_primary_frequency = 1.8e1;
const float u_n178_secondary_frequency = 5e0;
const float u_n178_primary_speed = 1e0;
const float u_n178_secondary_speed = -2e0;
const float u_n178_reference_radius = 1e0;
const float u_n178_exponent = 1.8e0;
const float u_n178_phase = 0e0;
const float u_n232_retardation_nm = 5e3;
const float u_n232_angular_scale = 1e0;
const float u_n232_axis_angle = 0e0;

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
float maker_rgbtf_channel(float x,float m,float g,float r){if(isnan(x)||isinf(x))return 0.0;x=r<0.5?clamp(x,0.0,1.0):clamp(x,-10000.0,10000.0);float a=abs(x),v=a;if(m<0.5)v=a<=0.0031308?12.92*a:1.055*pow(a,1.0/2.4)-0.055;else if(m<1.5)v=a<=0.04045?a/12.92:pow((a+0.055)/1.055,2.4);else if(m<2.5)v=pow(a,1.0/g);else if(m<3.5)v=pow(a,g);return sign(x)*min(v,1e20);}
vec3 maker_rgbtf(vec3 c,float m,float g,float r){return vec3(maker_rgbtf_channel(c.x,m,g,r),maker_rgbtf_channel(c.y,m,g,r),maker_rgbtf_channel(c.z,m,g,r));}
struct MakerMobiusResult {vec2 p;float mag;float angle;float scale;float valid;};
vec2 maker_mobius_mul(vec2 a,vec2 b){return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);}
vec2 maker_mobius_coeff(vec2 a,vec2 fallback){return all(isnan(a))?fallback:a;}
MakerMobiusResult maker_mobius(vec2 z,vec2 a,vec2 b,vec2 c,vec2 d,float ar,float ai,float br,float bi,float cr,float ci,float dr,float di,float eps,float cap){
 MakerMobiusResult bad=MakerMobiusResult(vec2(0.0),0.0,0.0,0.0,0.0);
 a=maker_mobius_coeff(a,vec2(ar,ai));b=maker_mobius_coeff(b,vec2(br,bi));c=maker_mobius_coeff(c,vec2(cr,ci));d=maker_mobius_coeff(d,vec2(dr,di));
 if(any(isnan(z))||any(isinf(z))||any(isnan(a))||any(isinf(a))||any(isnan(b))||any(isinf(b))||any(isnan(c))||any(isinf(c))||any(isnan(d))||any(isinf(d)))return bad;
 if(any(greaterThan(abs(z),vec2(1e8))))return bad;
 float s=max(max(max(abs(a.x),abs(a.y)),max(abs(b.x),abs(b.y))),max(max(abs(c.x),abs(c.y)),max(abs(d.x),abs(d.y))));
 if(s<1e-30)return bad;a/=s;b/=s;c/=s;d/=s;
 vec2 det=maker_mobius_mul(a,d)-maker_mobius_mul(b,c);float dm=length(det);if(dm<=1e-12)return bad;
 vec2 den=maker_mobius_mul(c,z)+d;float dn=length(den);if(dn<eps)return bad;
 vec2 num=maker_mobius_mul(a,z)+b;vec2 p=maker_mobius_mul(num,vec2(den.x,-den.y)/dn)/dn;
 float m=length(p);float sc=dm/(dn*dn);float valid=1.0;
 if(m>cap){p*=cap/m;m=cap;valid=0.0;}if(sc>cap){sc=cap;valid=0.0;}
 return MakerMobiusResult(p,m,m>0.0?atan(p.y,p.x):0.0,sc,valid);
}
struct MakerPolarWarp {vec2 warped_position; vec2 polar_coordinates; float angular_displacement; float radius; float radial_envelope;};
MakerPolarWarp maker_polar_warp(vec2 p,vec2 c,float offset,float amp,float k,float q,float s1,float s2,float ref_r,float exponent,float phase,float tm){
 if(any(isnan(c))||any(isinf(c))) c=vec2(0.0); c=clamp(c,vec2(-1e8),vec2(1e8));
 if(any(isnan(p))||any(isinf(p))) p=c;
 vec2 v=clamp(p-c,vec2(-1e8),vec2(1e8)); float r=length(v);
 float t=tm+offset; if(isnan(t)||isinf(t)) t=0.0; t=clamp(t,-1e8,1e8);
 float env=pow(clamp(1.0-r/max(ref_r,0.001),0.0,1.0),max(exponent,0.1));
 float delta=radians(amp)*env*sin(k*r*sin(q*r+s1*t)+s2*t+radians(phase));
 float a=cos(delta),b=sin(delta); vec2 w=mat2(a,b,-b,a)*v;
 float theta=r>0.0?atan(w.y,w.x):0.0;
 return MakerPolarWarp(c+w,vec2(theta,r),delta,r,env);
}
struct MakerAC_conoscopic_interference_field_2d{vec3 color;float intensity;float retardation;};
MakerAC_conoscopic_interference_field_2d maker_ac_conoscopic_interference_field_2d(vec2 position,float retardation_nm,float angular_scale,float axis_angle){
vec2 q=clamp(position,-100.,100.)*angular_scale;float r2=dot(q,q);float a=r2>1e-12?atan(q.y,q.x):0.;float opd=retardation_nm*r2/(1.+r2);float s=sin(2.*(a-radians(axis_angle)));vec3 v=sin(3.14159265*opd/vec3(650.,530.,450.));vec3 c=s*s*v*v;return MakerAC_conoscopic_interference_field_2d(c,dot(c,vec3(.2126,.7152,.0722)),opd);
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
  vec2 v178_p0=maker_polar_warp(maker_uv,vec2(0.0),0.0,u_n178_amplitude,u_n178_primary_frequency,u_n178_secondary_frequency,u_n178_primary_speed,u_n178_secondary_speed,u_n178_reference_radius,u_n178_exponent,u_n178_phase,u_time).warped_position;
  vec2 v154_p0=maker_mobius(maker_uv,v178_p0,vec2(uintBitsToFloat(0x7fc00000u)),vec2(uintBitsToFloat(0x7fc00000u)),vec2(uintBitsToFloat(0x7fc00000u)),u_n154_a_real,u_n154_a_imaginary,u_n154_b_real,u_n154_b_imaginary,u_n154_c_real,u_n154_c_imaginary,u_n154_d_real,u_n154_d_imaginary,u_n154_denominator_floor,u_n154_maximum_output).p;
  vec3 v232_p0=maker_ac_conoscopic_interference_field_2d(v154_p0,u_n232_retardation_nm,u_n232_angular_scale,u_n232_axis_angle).color;
  vec3 v63_p0=maker_rgbtf(v232_p0,u_n63_mode,u_n63_gamma,u_n63_range);
  fragColor=vec4(clamp(v63_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
