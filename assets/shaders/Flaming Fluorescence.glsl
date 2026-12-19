#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Rotation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Angular Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Conoscopic Interference Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Directional Brush Relief 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Sinusoidal Wave Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":5,"module_id":"screenshaver.coordinates.radially_modulated_rotation_2d","name":"Radially Modulated Rotation 2D"},{"id":18,"module_id":"screenshaver.coordinates.radially_modulated_angular_warp_2d","name":"Radially Modulated Angular Warp 2D"},{"id":26,"module_id":"screenshaver.fields.conoscopic_interference_field_2d","name":"Conoscopic Interference Field 2D"},{"id":35,"module_id":"screenshaver.procedural_textures.directional_brush_relief_2d","name":"Directional Brush Relief 2D"},{"id":43,"module_id":"screenshaver.coordinates.iterative_sinusoidal_wave_fold","name":"Iterative Sinusoidal Wave Fold"}],"connections":[{"from":{"node":5,"id":"rotated_position","name":"Rotated Position","ty":"vec2"},"to":{"node":43,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":18,"id":"warped_position","name":"Warped Position","ty":"vec2"},"to":{"node":26,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":26,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":35,"id":"stroke_texture","name":"Stroke Texture","ty":"float"},"to":{"node":5,"id":"time_offset","name":"Time Offset","ty":"float"}},{"from":{"node":43,"id":"position","name":"Position","ty":"vec2"},"to":{"node":18,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n5_base_rotation = 0e0;
const float u_n5_twist_amplitude = 9e1;
const float u_n5_radial_frequency = 4e0;
const float u_n5_animation_speed = 1e0;
const float u_n5_phase = 0e0;
const float u_n5_radial_scale = 1e0;
const float u_n5_response_mode = 0e0;
const float u_n5_radial_exponent = 1e0;
const float u_n5_denominator_floor = 1e-1;
const float u_n18_amplitude = 3.5e1;
const float u_n18_primary_frequency = 1.8e1;
const float u_n18_secondary_frequency = 5e0;
const float u_n18_primary_speed = 1e0;
const float u_n18_secondary_speed = -2e0;
const float u_n18_reference_radius = 1e0;
const float u_n18_exponent = 1.8e0;
const float u_n18_phase = 0e0;
const float u_n26_retardation_nm = 5e3;
const float u_n26_angular_scale = 1e0;
const float u_n26_axis_angle = 0e0;
const float u_n35_angle = 0e0;
const float u_n35_frequency = 2.4e1;
const float u_n35_aspect = 6e0;
const float u_n35_follow = 5e-1;
const float u_n43_iterations = 7e0;
const float u_n43_frequency = 2.5e0;
const float u_n43_amplitude = 1.2e-1;
const float u_n43_speed = 5e-1;
const float u_n43_phase_offset = 6.5e-1;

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

struct MakerB309RadiallyModulatedRotation2D {vec2 rotated_position;float radius;float rotation_angle;float angular_coordinate;};
MakerB309RadiallyModulatedRotation2D maker_b309_radially_modulated_rotation_2d(vec2 position,vec2 center,float time_offset,float strength_multiplier,float base_rotation,float twist_amplitude,float radial_frequency,float animation_speed,float phase,float radial_scale,float response_mode,float radial_exponent,float denominator_floor,float tm){
vec2 q=clamp(position-center,-1e8,1e8);if(any(isnan(q)))q=vec2(0);float r=length(q);float x=radial_frequency*pow(min(r*radial_scale,1e4),radial_exponent)+animation_speed*(tm+time_offset)+radians(phase);float w=response_mode<.5?sin(x):(response_mode<1.5?cos(x):(response_mode<2.5?clamp(x,-1e4,1e4):1.-4.*abs(fract(x/6.2831853)-.5)));if(response_mode>=3.5)w=1.0/max(abs(x),max(denominator_floor,.001));float a=radians(base_rotation+twist_amplitude*clamp(strength_multiplier,-100.,100.)*w);float ca=cos(a),sa=sin(a);vec2 v=mat2(ca,sa,-sa,ca)*q;return MakerB309RadiallyModulatedRotation2D(v+center,r,a,r>0.?atan(v.y,v.x):0.);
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
vec2 maker_directional_brush(vec2 position, vec2 flow, float angle,
                             float frequency, float aspect, float follow) {
    vec2 p = position + follow * flow;
    if (any(isnan(p)) || any(isinf(p))) return vec2(0.0);
    p = clamp(p, vec2(-4096.0), vec2(4096.0));
    float a = radians(angle);
    vec2 q = mat2(cos(a), -sin(a), sin(a), cos(a)) * p;
    q *= 6.2831853 * vec2(frequency, frequency / aspect);
    float bend = 0.8 * sin(q.y + 0.37 * q.x) + 0.35 * sin(2.1 * q.y - 0.14 * q.x);
    float phase = q.x + bend;
    float envelope = 0.7 + 0.3 * cos(q.y * 0.65 + sin(q.x * 0.23));
    float ridge = 0.5 + 0.5 * cos(phase);
    float slope = max(0.0, -sin(phase)) * ridge;
    return envelope * vec2(ridge * ridge, slope);
}
vec2 maker_iterative_sinusoidal_wave_fold(vec2 p,float time,float iterations,float frequency,float amplitude,float speed,float phase_offset){vec2 q=p;int count=clamp(int(floor(iterations+0.5)),1,8);float t=time*speed;for(int j=0;j<8;j++){if(j>=count)break;float layer=float(j)+1.0;float fx=frequency*(1.0+0.38*layer);float fy=frequency*(1.0+0.27*layer);float wave=sin(q.x*fx+t+layer*phase_offset)*cos(q.y*fy-t*0.7+layer*0.43);q.y+=amplitude*wave/(1.0+0.24*layer);}return q;}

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
  float v35_p0=maker_directional_brush(maker_uv,vec2(0.0),u_n35_angle,u_n35_frequency,u_n35_aspect,u_n35_follow).x;
  vec2 v5_p0=maker_b309_radially_modulated_rotation_2d(maker_uv,vec2(0.0),v35_p0,1.0,u_n5_base_rotation,u_n5_twist_amplitude,u_n5_radial_frequency,u_n5_animation_speed,u_n5_phase,u_n5_radial_scale,u_n5_response_mode,u_n5_radial_exponent,u_n5_denominator_floor,u_time).rotated_position;
  vec2 v43_p0=maker_iterative_sinusoidal_wave_fold(v5_p0,u_time,u_n43_iterations,u_n43_frequency,u_n43_amplitude,u_n43_speed,u_n43_phase_offset);
  vec2 v18_p0=maker_polar_warp(v43_p0,vec2(0.0),0.0,u_n18_amplitude,u_n18_primary_frequency,u_n18_secondary_frequency,u_n18_primary_speed,u_n18_secondary_speed,u_n18_reference_radius,u_n18_exponent,u_n18_phase,u_time).warped_position;
  vec3 v26_p0=maker_ac_conoscopic_interference_field_2d(v18_p0,u_n26_retardation_nm,u_n26_angular_scale,u_n26_axis_angle).color;
  fragColor=vec4(clamp(v26_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
