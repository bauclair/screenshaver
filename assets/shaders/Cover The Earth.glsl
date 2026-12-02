#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hyperbolic Möbius Coordinate Transformation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multiscale Cyclic Vector Warp 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n89_a_real = 1e0;
const float u_n89_a_imaginary = 0e0;
const float u_n89_b_real = 0e0;
const float u_n89_b_imaginary = 0e0;
const float u_n89_c_real = 0e0;
const float u_n89_c_imaginary = 0e0;
const float u_n89_d_real = 1e0;
const float u_n89_d_imaginary = 0e0;
const float u_n89_axis = 1e0;
const float u_n89_denominator_floor = 1e-6;
const float u_n89_maximum_output = 1e4;
const float u_n114_iterations = 3e0;
const float u_n114_frequency = 2e0;
const float u_n114_frequency_multiplier = 2e0;
const float u_n114_amplitude = 5e-1;
const float u_n114_amplitude_multiplier = 5e-1;
const float u_n114_speed = 1e0;
const float u_n114_phase_x = 0e0;
const float u_n114_phase_y = 0e0;
const float u_n114_phase_z = 0e0;
const float u_n114_permutation = 0e0;
const float u_n114_waveform = 0e0;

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
struct MakerHMB {vec3 p;float scale;float height;float valid;};
vec2 maker_hmb_mul(vec2 a,vec2 b){return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);}
vec2 maker_hmb_conj(vec2 a){return vec2(a.x,-a.y);}
vec2 maker_hmb_coeff(vec2 a,vec2 b){return all(isnan(a))?b:a;}
MakerHMB maker_hmb(vec3 p,vec2 a,vec2 b,vec2 c,vec2 d,float ar,float ai,float br,float bi,float cr,float ci,float dr,float di,float axis,float eps,float cap){
 MakerHMB bad=MakerHMB(vec3(0.0),0.0,0.0,0.0);
 a=maker_hmb_coeff(a,vec2(ar,ai));b=maker_hmb_coeff(b,vec2(br,bi));c=maker_hmb_coeff(c,vec2(cr,ci));d=maker_hmb_coeff(d,vec2(dr,di));
 if(any(isnan(p))||any(isinf(p))||any(greaterThan(abs(p),vec3(1e8)))||any(isnan(a))||any(isinf(a))||any(isnan(b))||any(isinf(b))||any(isnan(c))||any(isinf(c))||any(isnan(d))||any(isinf(d)))return bad;
 vec3 q=axis<0.5?p.yzx:(axis<1.5?p.zxy:p.xyz);float h=q.z;if(h<=0.0)return bad;
 float s=max(max(max(abs(a.x),abs(a.y)),max(abs(b.x),abs(b.y))),max(max(abs(c.x),abs(c.y)),max(abs(d.x),abs(d.y))));if(s<1e-30)return bad;a/=s;b/=s;c/=s;d/=s;
 float det=length(maker_hmb_mul(a,d)-maker_hmb_mul(b,c));if(det<=1e-12)return bad;
 vec2 den=maker_hmb_mul(c,q.xy)+d;vec2 ch=c*h;float n=dot(den,den)+dot(ch,ch);if(n<eps*eps)return bad;
 vec2 num=maker_hmb_mul(a,q.xy)+b;vec2 z=(maker_hmb_mul(num,maker_hmb_conj(den))+maker_hmb_mul(a*h,maker_hmb_conj(ch)))/n;
 float scale=det/n;float ht=h*scale;vec3 outp=vec3(z,ht);if(any(isnan(outp))||any(isinf(outp))||ht<=0.0||length(outp)>cap||scale>cap)return bad;
 return MakerHMB(axis<0.5?outp.zxy:(axis<1.5?outp.yzx:outp),scale,ht,1.0);
}
struct MakerMCVW { vec3 warped; vec3 displacement; float magnitude; };
MakerMCVW maker_mcvw_eval(vec3 p,float t,float strength,vec3 phase,float count,float freq,float fm,float amp,float am,float speed,float px,float py,float pz,float perm,float wave){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(t)||isinf(t)||isnan(strength)||isinf(strength))return MakerMCVW(vec3(0),vec3(0),0.0);
 p=clamp(p,vec3(-1e4),vec3(1e4)); vec3 delta=vec3(0.0);
 phase=clamp(phase,vec3(-1e5),vec3(1e5))+radians(vec3(px,py,pz))+clamp(t,-1e5,1e5)*speed;
 int n=int(clamp(floor(count+0.5),1.0,8.0));
 float a=amp*clamp(strength,-4.0,4.0);
 for(int k=0;k<8;k++){
  if(k>=n)break;
  vec3 q=p+delta; vec3 v=perm<0.5?q.yzx:(perm<1.5?q.zxy:q);
  vec3 arg=v*freq+phase;
  delta+=a*(wave<0.5?sin(arg):cos(arg));
  freq=min(freq*fm,4096.0); a*=am;
 }
 return MakerMCVW(p+delta,delta,length(delta));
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
  vec3 v114_p0=maker_mcvw_eval(vec3(maker_uv,0.0),u_time+0.0,1.0,vec3(0.0),u_n114_iterations,u_n114_frequency,u_n114_frequency_multiplier,u_n114_amplitude,u_n114_amplitude_multiplier,u_n114_speed,u_n114_phase_x,u_n114_phase_y,u_n114_phase_z,u_n114_permutation,u_n114_waveform).warped;
  vec3 v89_p0=maker_hmb(v114_p0,vec2(uintBitsToFloat(0x7fc00000u)),vec2(uintBitsToFloat(0x7fc00000u)),vec2(uintBitsToFloat(0x7fc00000u)),vec2(uintBitsToFloat(0x7fc00000u)),u_n89_a_real,u_n89_a_imaginary,u_n89_b_real,u_n89_b_imaginary,u_n89_c_real,u_n89_c_imaginary,u_n89_d_real,u_n89_d_imaginary,u_n89_axis,u_n89_denominator_floor,u_n89_maximum_output).p;
  fragColor=vec4(clamp(v89_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
