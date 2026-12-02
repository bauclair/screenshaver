#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * CIE Lab and LCh Color Conversion — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Angular Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Clifford Torus Projection Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n18_direction = 0e0;
const float u_n18_rgb_encoding = 0e0;
const float u_n18_gamut_policy = 0e0;
const float u_n133_amplitude = -2.5335197e1;
const float u_n133_primary_frequency = 1.5568714e1;
const float u_n133_secondary_frequency = 5e0;
const float u_n133_primary_speed = -2.575419e0;
const float u_n133_secondary_speed = -3.7877095e0;
const float u_n133_reference_radius = 1e0;
const float u_n133_exponent = 1.9765363e0;
const float u_n133_phase = 3.1776535e2;
const float u_n293_radius = 8.514881e-1;
const float u_n293_mix_angle = 8.595238e0;
const float u_n293_rotation_xw = -6.4285755e-1;
const float u_n293_rotation_yw = 8.571434e-1;
const float u_n321_epsilon = 2.194732e-2;
const float u_n321_strength = 1.4880952e0;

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
struct MakerJ_cie_lab_lch_color_conversion {vec3 converted; vec3 lab; vec3 lch; vec3 rgb; float gamut_mask; float valid;};
MakerJ_cie_lab_lch_color_conversion maker_cie_lab_lch_color_conversion(vec3 components,float direction,float rgb_encoding,float gamut_policy){
if(any(isnan(components))||any(isinf(components))||any(greaterThan(abs(components),vec3(1e4))))return MakerJ_cie_lab_lch_color_conversion(vec3(0.),vec3(0.),vec3(0.),vec3(0.),0.,0.);bool forward=direction<.5||(direction>1.5&&direction<2.5);vec3 rgb=components,lab; if(forward){if(rgb_encoding>.5){vec3 a=abs(rgb);rgb=sign(rgb)*mix(a/12.92,pow((a+.055)/1.055,vec3(2.4)),greaterThan(a,vec3(.04045)));}vec3 xyz=mat3(.4124564,.2126729,.0193339,.3575761,.7151522,.1191920,.1804375,.0721750,.9503041)*rgb/vec3(.95047,1.,1.08883);vec3 t=mix((903.296296*xyz+16.)/116.,pow(max(xyz,vec3(0.)),vec3(1./3.)),greaterThan(xyz,vec3(.00885645168)));lab=vec3(116.*t.y-16.,500.*(t.x-t.y),200.*(t.y-t.z));}else{lab=components;if(direction>2.5)lab=vec3(components.x,components.y*cos(components.z),components.y*sin(components.z));float y=(lab.x+16.)/116.;vec3 t=vec3(y+lab.y/500.,y,y-lab.z/200.);vec3 xyz=mix((116.*t-16.)/903.296296,t*t*t,greaterThan(t,vec3(.2068965517)))*vec3(.95047,1.,1.08883);rgb=mat3(3.2404542,-.9692660,.0556434,-1.5371385,1.8760108,-.2040259,-.4985314,.0415560,1.0572252)*xyz;}vec3 lch=vec3(lab.x,length(lab.yz),length(lab.yz)>1e-7?mod(atan(lab.z,lab.y)+6.28318530718,6.28318530718):0.);float gamut=all(greaterThanEqual(rgb,vec3(-1e-6)))&&all(lessThanEqual(rgb,vec3(1.000001)))?1.:0.;if(gamut_policy>.5)rgb=clamp(rgb,0.,1.);if(rgb_encoding>.5){vec3 a=abs(rgb);rgb=sign(rgb)*mix(12.92*a,1.055*pow(a,vec3(1./2.4))-.055,greaterThan(a,vec3(.0031308)));}vec3 converted=forward?(direction<.5?lab:lch):rgb;return MakerJ_cie_lab_lch_color_conversion(converted,lab,lch,rgb,gamut,1.);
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

struct MakerShape2 {vec3 projected; float fourth; float valid;};
MakerShape2 maker_clifford_torus_projection_field(vec2 position,vec2 center,float radius,float mix_angle,float rotation_xw,float rotation_yw){
vec2 a=(position-center)*6.2831853;float b=radians(mix_angle);vec4 q=vec4(cos(b)*vec2(cos(a.x),sin(a.x)),sin(b)*vec2(cos(a.y),sin(a.y)));float c=cos(radians(rotation_xw)),s=sin(radians(rotation_xw));q.xw=mat2(c,s,-s,c)*q.xw;c=cos(radians(rotation_yw));s=sin(radians(rotation_yw));q.yw=mat2(c,s,-s,c)*q.yw;float d=1.-q.w;return MakerShape2(radius*q.xyz/max(d,1e-5),q.w,step(1e-5,d));
}
float maker_callable_293_1(vec3 maker_position);
float maker_field2d_293_3(vec2 p);
float maker_callable_293_1(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_clifford_torus_projection_field((maker_position).xy,vec2(0.5),u_n293_radius,u_n293_mix_angle,u_n293_rotation_xw,u_n293_rotation_yw).fourth;}
float maker_field2d_293_3(vec2 p){return maker_callable_293_1(vec3(p,0.0));}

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
  vec2 v133_p0=maker_polar_warp(maker_uv,vec2(0.0),0.0,u_n133_amplitude,u_n133_primary_frequency,u_n133_secondary_frequency,u_n133_primary_speed,u_n133_secondary_speed,u_n133_reference_radius,u_n133_exponent,u_n133_phase,u_time).warped_position;
  vec3 v321_p0=normalize(vec3(-u_n321_strength*(maker_field2d_293_3(v133_p0+vec2(u_n321_epsilon,0.0))-maker_field2d_293_3(v133_p0-vec2(u_n321_epsilon,0.0)))/(2.0*max(u_n321_epsilon,0.00001)),-u_n321_strength*(maker_field2d_293_3(v133_p0+vec2(0.0,u_n321_epsilon))-maker_field2d_293_3(v133_p0-vec2(0.0,u_n321_epsilon)))/(2.0*max(u_n321_epsilon,0.00001)),1.0));
  vec3 v18_p0=maker_cie_lab_lch_color_conversion(v321_p0,u_n18_direction,u_n18_rgb_encoding,u_n18_gamut_policy).converted;
  fragColor=vec4(clamp(v18_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
