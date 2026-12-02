#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Complex Domain Coloring — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Randomized Cell Transform 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Projective Cross-Ratio Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Soft Interference Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n39_hue_offset = 0e0;
const float u_n39_saturation = 8.5e-1;
const float u_n39_brightness = 1e0;
const float u_n39_magnitude_scale = 1e0;
const float u_n39_radial_frequency = 1e0;
const float u_n39_angular_frequency = 1.2e1;
const float u_n39_contour_strength = 4.5e-1;
const float u_n39_contour_width = 8e-2;
const float u_n180_jitter_x = 1.5e-1;
const float u_n180_jitter_y = 1.5e-1;
const float u_n180_rotation_range = 1.8e2;
const float u_n180_rotation_offset = 0e0;
const float u_n180_rotation_speed = 9e1;
const float u_n180_speed_variation = 0e0;
const float u_n180_seed = 1e0;
const float u_n180_translation_mode = 0e0;
const float u_n180_motion_frequency = 5e-1;
const float u_n180_frequency_variation = 5e-1;
const float u_n180_axis_phase_mode = 0e0;
const float u_n180_motion_amplitude_multiplier = 1e0;
const float u_n312_denominator_floor = 1e-4;
const float u_n312_maximum_magnitude = 1e2;
const float u_n339_frequency = 1e0;
const float u_n339_distortion = 2.2e-1;
const float u_n339_speed = 1e0;
const float u_n339_phase = 0e0;
const float u_n418_epsilon = 5e-3;
const float u_n418_strength = 1e0;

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
struct MakerDomainResult {vec3 color;float phase;float magnitude;float radial_contour;float angular_contour;float phase_valid;};
MakerDomainResult maker_complex_domain_coloring(vec2 complex_value,float hue_offset,float saturation,float brightness,float magnitude_scale,float radial_frequency,float angular_frequency,float contour_strength,float contour_width){
if(any(isnan(complex_value))||any(isinf(complex_value)))return MakerDomainResult(vec3(0.),0.,0.,0.,0.,0.);vec2 z=clamp(complex_value,vec2(-1e15),vec2(1e15));float mag=length(z),valid=step(1e-8,mag),phase=valid>.5?atan(z.y,z.x):0.;float h=fract(phase/6.28318530718+hue_offset);float r=mag*magnitude_scale;float rv=fract(log2(max(r,1e-8))*radial_frequency),av=fract(phase/6.28318530718*angular_frequency);float rc=radial_frequency>0.&&valid>.5?1.-smoothstep(0.,contour_width,min(rv,1.-rv)):0.;float ac=angular_frequency>0.&&valid>.5?1.-smoothstep(0.,contour_width,min(av,1.-av)):0.;vec3 rgb=clamp(abs(fract(h+vec3(0.,2./3.,1./3.))*6.-3.)-1.,0.,1.);float v=brightness*(r/(1.+r))*(1.-contour_strength*max(rc,ac));return MakerDomainResult(mix(vec3(1.),rgb,saturation)*v,phase,mag,rc,ac,valid);}

uint maker_rct_hash(uint x){x^=x>>16u;x*=0x7feb352du;x^=x>>15u;x*=0x846ca68bu;return x^(x>>16u);}
float maker_rct_unit(uint x){return float(maker_rct_hash(x)>>8u)/16777216.0;}
vec4 maker_rct_samples(vec2 cell,float seed){
 ivec2 i=ivec2(floor(clamp(cell,vec2(-1000000000.0),vec2(1000000000.0))));
 uint h=maker_rct_hash(uint(i.x)^maker_rct_hash(uint(i.y)^0x9e3779b9u)^maker_rct_hash(uint(floor(clamp(seed,0.0,1000.0)+0.5))));
 return vec4(maker_rct_unit(h^0x243f6a88u),maker_rct_unit(h^0x85a308d3u),maker_rct_unit(h^0x13198a2eu),maker_rct_unit(h^0x03707344u));
}
float maker_rct_angle(vec4 r,float t,float range_deg,float offset_deg,float speed_deg,float variation){
 return radians(offset_deg+(2.0*r.z-1.0)*range_deg+t*speed_deg*(1.0+(2.0*r.w-1.0)*clamp(variation,0.0,1.0)));
}
vec2 maker_rct_inverse(vec2 p,vec2 d,float a){vec2 q=p-d;float c=cos(a),s=sin(a);return vec2(c*q.x+s*q.y,-s*q.x+c*q.y);}
vec2 maker_rct_translation(vec2 cell,float seed,float t,vec2 jitter,float mode,float freq,float variation,float phaseMode,float amp){
 vec4 r=maker_rct_samples(cell,seed);vec2 base=(r.xy*2.0-1.0)*jitter;
 if(mode<0.5)return base;
 vec4 q=maker_rct_samples(cell+vec2(17.0,31.0),seed);
 vec2 phase=q.xy;if(phaseMode>=0.5)phase.y=phase.x;
 vec2 f=freq*(1.0+(2.0*q.zw-1.0)*clamp(variation,0.0,1.0));
 vec2 motion=jitter*amp*sin(6.28318530718*(f*t+phase));
 return mode<1.5?motion:base+motion;
}
struct MakerAB_projective_cross_ratio_transformation_2d{vec2 transformed;float magnitude;float phase;float validity;};
MakerAB_projective_cross_ratio_transformation_2d maker_ab_projective_cross_ratio_transformation_2d(vec2 position,vec2 point_a,vec2 point_b,vec2 point_c,float denominator_floor,float maximum_magnitude){
vec2 z=clamp(position,-1e4,1e4),a=clamp(point_a,-1e4,1e4),b=clamp(point_b,-1e4,1e4),c=clamp(point_c,-1e4,1e4);vec2 x=z-a,y=b-c,u=z-c,v=b-a;vec2 n=vec2(x.x*y.x-x.y*y.y,x.x*y.y+x.y*y.x),d=vec2(u.x*v.x-u.y*v.y,u.x*v.y+u.y*v.x);float l=length(d);if(l<denominator_floor||length(a-b)<denominator_floor||length(a-c)<denominator_floor||length(b-c)<denominator_floor)return MakerAB_projective_cross_ratio_transformation_2d(vec2(0.),0.,0.,0.);vec2 q=vec2(dot(n,d),n.y*d.x-n.x*d.y)/dot(d,d);float m=length(q);if(m>maximum_magnitude)return MakerAB_projective_cross_ratio_transformation_2d(vec2(0.),0.,0.,0.);return MakerAB_projective_cross_ratio_transformation_2d(q,m,m>1e-8?atan(q.y,q.x):0.,1.);
}
float maker_soft_interference_field(vec2 p,float frequency,float distortion,float speed,float phase){
 vec2 q=p*max(frequency,0.0001);
 float t=u_time*speed;
 q.x+=distortion*sin(q.y*1.35+t*0.31+phase);
 q.y+=distortion*0.83*sin(q.x*1.10-t*0.27+phase*1.3);
 float a=sin(q.x*1.55+q.y*0.72+t*0.34+phase);
 float b=sin(q.y*1.82-q.x*0.48-t*0.29+phase*1.7);
 float c=sin((q.x+q.y)*0.91+t*0.21-phase*0.8);
 return (a+b+c)/3.0;
}
float maker_callable_339_0(vec3 maker_position);
float maker_field2d_339_1(vec2 p);
float maker_callable_339_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_soft_interference_field((maker_position).xy,u_n339_frequency,u_n339_distortion,u_n339_speed,u_n339_phase);}
float maker_field2d_339_1(vec2 p){return maker_callable_339_0(vec3(p,0.0));}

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
  vec2 v418_p1=vec2((maker_field2d_339_1(maker_uv+vec2(u_n418_epsilon,0.0))-maker_field2d_339_1(maker_uv-vec2(u_n418_epsilon,0.0)))/(2.0*max(u_n418_epsilon,0.00001)),(maker_field2d_339_1(maker_uv+vec2(0.0,u_n418_epsilon))-maker_field2d_339_1(maker_uv-vec2(0.0,u_n418_epsilon)))/(2.0*max(u_n418_epsilon,0.00001)));
  vec2 v312_p0=maker_ab_projective_cross_ratio_transformation_2d((maker_uv-vec2(0.5))*2.0,vec2(-0.5,0.0),vec2(0.5,0.0),v418_p1,u_n312_denominator_floor,u_n312_maximum_magnitude).transformed;
  vec2 v180_p0=(maker_rct_inverse(v312_p0,maker_rct_translation(vec2(0.0),u_n180_seed,u_time,vec2(u_n180_jitter_x,u_n180_jitter_y),u_n180_translation_mode,u_n180_motion_frequency,u_n180_frequency_variation,u_n180_axis_phase_mode,u_n180_motion_amplitude_multiplier),(maker_rct_angle(maker_rct_samples(vec2(0.0),u_n180_seed),u_time,u_n180_rotation_range,u_n180_rotation_offset,u_n180_rotation_speed,u_n180_speed_variation)+0.0))/clamp(1.0,0.001,100.0));
  vec3 v39_p0=maker_complex_domain_coloring(v180_p0,u_n39_hue_offset,u_n39_saturation,u_n39_brightness,u_n39_magnitude_scale,u_n39_radial_frequency,u_n39_angular_frequency,u_n39_contour_strength,u_n39_contour_width).color;
  fragColor=vec4(clamp(v39_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
