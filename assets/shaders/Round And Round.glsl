#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Filmic Tone Mapping — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Divergence-Free Procedural Flow Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Sinusoidal Wave Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polar Coordinate Mapping 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Conoscopic Interference Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n122_frequency = 6.2341084e0;
const float u_n122_phase = 0e0;
const float u_n122_strength = 1e0;
const float u_n148_iterations = 7e0;
const float u_n148_frequency = 2.5e0;
const float u_n148_amplitude = 1.2e-1;
const float u_n148_speed = 5e-1;
const float u_n148_phase_offset = 6.5e-1;
const float u_n169_center_x = 0e0;
const float u_n169_center_y = 0e0;
const float u_n169_radial_scale = 1e0;
const float u_n169_angular_scale = 1e0;
const float u_n169_radial_speed = 9.523809e-2;
const float u_n169_angular_speed = 7.3214287e-1;
const float u_n169_angular_offset = 0e0;
const float u_n169_radial_mapping = 0e0;
const float u_n169_radius_floor = 1e-2;
const float u_n169_radial_exponent = 1e0;
const float u_n169_angular_mapping = 0e0;
const float u_n234_retardation_nm = 5e3;
const float u_n234_angular_scale = 1.2723145e0;
const float u_n234_axis_angle = 1.324629e2;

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
vec3 maker_filmic_independent(vec3 rgb){vec3 c=max(rgb,vec3(0.0));float lum=dot(c,vec3(0.2126,0.7152,0.0722));float mapped=lum/(1.0+lum);float factor=mapped/max(lum,0.000001);return clamp(c*factor,0.0,1.0);}

struct MakerO_divergence_free_procedural_flow_field_2d {vec2 velocity;float speed;float stream;};
MakerO_divergence_free_procedural_flow_field_2d maker_o_divergence_free_procedural_flow_field_2d(vec2 position,float frequency,float phase,float strength){
vec2 p=position*frequency+vec2(phase,-phase); float a=sin(p.x),b=sin(p.y); vec2 v=strength*frequency*vec2(a*cos(p.y),-cos(p.x)*b); return MakerO_divergence_free_procedural_flow_field_2d(v,length(v),strength*a*b);
}
vec2 maker_iterative_sinusoidal_wave_fold(vec2 p,float time,float iterations,float frequency,float amplitude,float speed,float phase_offset){vec2 q=p;int count=clamp(int(floor(iterations+0.5)),1,8);float t=time*speed;for(int j=0;j<8;j++){if(j>=count)break;float layer=float(j)+1.0;float fx=frequency*(1.0+0.38*layer);float fy=frequency*(1.0+0.27*layer);float wave=sin(q.x*fx+t+layer*phase_offset)*cos(q.y*fy-t*0.7+layer*0.43);q.y+=amplitude*wave/(1.0+0.24*layer);}return q;}
float maker_linear_polar_angle(vec2 v){
 if(dot(v,v)<1e-16)return 0.0;
 if(v.x==0.0)return sign(v.y)*1.5707963267948966;
 return atan(v.y,v.x);
}
vec2 maker_linear_polar_direction(vec2 v){float r=length(v);return r<1e-8?vec2(1.0,0.0):v/r;}
vec2 maker_linear_polar_map(vec2 v,float t,float rs,float ascale,float rv,float av,float offset){
 return vec2(rs*length(v)-rv*t,ascale*maker_linear_polar_angle(v)-av*t+radians(offset));
}
vec2 maker_extended_polar_map(vec2 v,float t,float rs,float ascale,float rv,float av,float offset,float rm,float eps,float exponent,float am){
 if(rm<0.5 && am<0.5)return maker_linear_polar_map(v,t,rs,ascale,rv,av,offset);
 float r=length(v), a=maker_linear_polar_angle(v);
 if(rm>=0.5 && rm<1.5)r=1.0/max(r,max(eps,0.0001));
 else if(rm>=1.5 && rm<2.5)r=log(1.0+r);
 else if(rm>=2.5)r=pow(r,max(exponent,0.1));
 if(am>=0.5)a=mod(a+1.5707963267948966,3.141592653589793)-1.5707963267948966;
 return vec2(rs*r-rv*t,ascale*a-av*t+radians(offset));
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
  vec2 v169_p0=maker_extended_polar_map((maker_uv-vec2(u_n169_center_x,u_n169_center_y)),u_time,u_n169_radial_scale,u_n169_angular_scale,u_n169_radial_speed,u_n169_angular_speed,u_n169_angular_offset,u_n169_radial_mapping,u_n169_radius_floor,u_n169_radial_exponent,u_n169_angular_mapping);
  vec2 v122_p0=maker_o_divergence_free_procedural_flow_field_2d(v169_p0,u_n122_frequency,u_n122_phase,u_n122_strength).velocity;
  vec2 v148_p0=maker_iterative_sinusoidal_wave_fold(v122_p0,u_time,u_n148_iterations,u_n148_frequency,u_n148_amplitude,u_n148_speed,u_n148_phase_offset);
  vec3 v234_p0=maker_ac_conoscopic_interference_field_2d(v148_p0,u_n234_retardation_nm,u_n234_angular_scale,u_n234_axis_angle).color;
  vec3 v46_p0=maker_filmic_independent(v234_p0);
  fragColor=vec4(clamp(v46_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
