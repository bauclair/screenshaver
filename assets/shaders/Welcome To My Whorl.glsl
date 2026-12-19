#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Bipolar Distance Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Animated Polygon Sector Mask — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Rotation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Birefringent Retardation Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Log Polar Mapping — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":5,"module_id":"screenshaver.coordinates.bipolar_distance_coordinates_2d","name":"Bipolar Distance Coordinates 2D"},{"id":34,"module_id":"screenshaver.geometry.animated_polygon_sector_mask","name":"Animated Polygon Sector Mask"},{"id":45,"module_id":"screenshaver.coordinates.radially_modulated_rotation_2d","name":"Radially Modulated Rotation 2D"},{"id":50,"module_id":"screenshaver.lighting.birefringent_retardation_color","name":"Birefringent Retardation Color"},{"id":69,"module_id":"screenshaver.coordinates.log_polar_mapping","name":"Log Polar Mapping"}],"connections":[{"from":{"node":5,"id":"transformed_coordinates","name":"Transformed Coordinates","ty":"vec2"},"to":{"node":34,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":34,"id":"sector_uv","name":"Sector Coordinates","ty":"vec2"},"to":{"node":69,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":45,"id":"rotated_position","name":"Rotated Position","ty":"vec2"},"to":{"node":5,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":50,"id":"retardation_color","name":"Retardation Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":69,"id":"polar","name":"Log Radius / Angle","ty":"vec2"},"to":{"node":50,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n5_separation = 1e0;
const float u_n5_orientation = 0e0;
const float u_n5_offset_a = 0e0;
const float u_n5_offset_b = 0e0;
const float u_n5_scale = 1e0;
const float u_n34_sectors = 1.2e1;
const float u_n34_radius = 7e-1;
const float u_n34_opening = 7.5e-1;
const float u_n34_pulse = 2e-1;
const float u_n34_speed = 1e0;
const float u_n34_rotation = 0e0;
const float u_n34_feather = 8e-3;
const float u_n45_base_rotation = 0e0;
const float u_n45_twist_amplitude = 9e1;
const float u_n45_radial_frequency = 4e0;
const float u_n45_animation_speed = 1e0;
const float u_n45_phase = 0e0;
const float u_n45_radial_scale = 1e0;
const float u_n45_response_mode = 0e0;
const float u_n45_radial_exponent = 1e0;
const float u_n45_denominator_floor = 1e-1;
const float u_n50_thickness_nm = 1.2e4;
const float u_n50_thickness_gradient = 1e0;
const float u_n50_birefringence = 3.5e-2;
const float u_n50_axis_angle = 4.5e1;
const float u_n50_axis_gradient = 9e1;
const float u_n50_analyzer_angle = 9e1;
const float u_n50_red_nm = 6.5e2;
const float u_n50_green_nm = 5.3e2;
const float u_n50_blue_nm = 4.5e2;
const float u_n69_radius_floor = 1e-3;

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
vec2 maker_bdc(vec2 p,vec2 c,float sep,float angle,float oa,float ob,float s){float a=radians(angle);vec2 f=.5*sep*vec2(cos(a),sin(a));return s*(vec2(length(p-c-f),length(p-c+f))+vec2(oa,ob));}
vec2 maker_b392_bipolar(vec2 p,vec2 c,float sep,float angle){vec2 f=.5*sep*vec2(cos(radians(angle)),sin(radians(angle))),a=p-c-f,b=p-c+f;float la=length(a),lb=length(b);return vec2(la*lb>1e-12?atan(a.x*b.y-a.y*b.x,dot(a,b)):0.,log(max(lb,1e-6)/max(la,1e-6)));}
// Independently designed polar-sector iris mask; no source-shader expressions reused.
vec4 maker_polygon_iris(vec2 p,float sectors,float radius,float opening,float pulse,float speed,float rotation,float feather){
 float count=clamp(floor(sectors+0.5),3.0,32.0);
 float tau=6.283185307179586;
 float wedge=tau/count;
 float angle=atan(p.y,p.x)-rotation;
 float sectorIndex=mod(floor((angle+0.5*wedge)/wedge),count);
 float localAngle=mod(angle+0.5*wedge,wedge)-0.5*wedge;
 float phase=0.5+0.5*sin(u_time*speed);
 float animated=clamp(opening+pulse*(2.0*phase-1.0),0.02,1.0);
 float halfWidth=0.5*wedge*animated;
 float edge=max(feather,0.0001);
 float radial=length(p);
 // A radial taper makes the aperture read as a polygonal shutter rather than a ring of rectangles.
 float taperedWidth=halfWidth*clamp(1.0-0.22*radial/max(radius,0.0001),0.15,1.0);
 float angularDistance=(abs(localAngle)-taperedWidth)*max(radial,0.025);
 float angularMask=1.0-smoothstep(-edge,edge,angularDistance);
 float radialMask=1.0-smoothstep(max(radius-edge,0.0),radius+edge,radial);
 float mask=clamp(angularMask*radialMask,0.0,1.0);
 vec2 sectorUV=vec2(localAngle/max(halfWidth,0.0001)*0.5+0.5,radial/max(radius,0.0001));
 return vec4(mask,sectorUV,sectorIndex);
}

struct MakerB309RadiallyModulatedRotation2D {vec2 rotated_position;float radius;float rotation_angle;float angular_coordinate;};
MakerB309RadiallyModulatedRotation2D maker_b309_radially_modulated_rotation_2d(vec2 position,vec2 center,float time_offset,float strength_multiplier,float base_rotation,float twist_amplitude,float radial_frequency,float animation_speed,float phase,float radial_scale,float response_mode,float radial_exponent,float denominator_floor,float tm){
vec2 q=clamp(position-center,-1e8,1e8);if(any(isnan(q)))q=vec2(0);float r=length(q);float x=radial_frequency*pow(min(r*radial_scale,1e4),radial_exponent)+animation_speed*(tm+time_offset)+radians(phase);float w=response_mode<.5?sin(x):(response_mode<1.5?cos(x):(response_mode<2.5?clamp(x,-1e4,1e4):1.-4.*abs(fract(x/6.2831853)-.5)));if(response_mode>=3.5)w=1.0/max(abs(x),max(denominator_floor,.001));float a=radians(base_rotation+twist_amplitude*clamp(strength_multiplier,-100.,100.)*w);float ca=cos(a),sa=sin(a);vec2 v=mat2(ca,sa,-sa,ca)*q;return MakerB309RadiallyModulatedRotation2D(v+center,r,a,r>0.?atan(v.y,v.x):0.);
}
struct MakerN_birefringent_retardation_color {vec3 retardation_color;float intensity;float optical_path_difference;float valid;};
MakerN_birefringent_retardation_color maker_n_birefringent_retardation_color(vec2 position,float thickness_nm,float thickness_gradient,float birefringence,float axis_angle,float axis_gradient,float analyzer_angle,float red_nm,float green_nm,float blue_nm){
if(any(isnan(position))||any(isinf(position)))return MakerN_birefringent_retardation_color(vec3(0),0.,0.,0.);
vec2 p=clamp(position,vec2(-100),vec2(100));float t=thickness_nm*clamp(1.+p.x*thickness_gradient,0.,4.);float opd=t*birefringence;float theta=radians(axis_angle+p.y*axis_gradient);float beta=radians(analyzer_angle);float a=cos(theta)*cos(beta-theta);float b=-sin(theta)*sin(beta-theta);vec3 phase=6.2831853*opd/max(vec3(red_nm,green_nm,blue_nm),vec3(1));vec3 v=clamp(vec3(a*a+b*b)+2.*a*b*cos(phase),0.,1.);return MakerN_birefringent_retardation_color(v,dot(v,vec3(.2126,.7152,.0722)),opd,1.);
}
vec2 maker_log_polar(vec2 p,float radius_floor){float r=max(length(p),max(radius_floor,0.000001));return vec2(log(r),atan(p.y,p.x));}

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
  vec2 v45_p0=maker_b309_radially_modulated_rotation_2d(maker_uv,vec2(0.0),0.0,1.0,u_n45_base_rotation,u_n45_twist_amplitude,u_n45_radial_frequency,u_n45_animation_speed,u_n45_phase,u_n45_radial_scale,u_n45_response_mode,u_n45_radial_exponent,u_n45_denominator_floor,u_time).rotated_position;
  vec2 v5_p5=maker_bdc(v45_p0,vec2(0.0),u_n5_separation,u_n5_orientation,u_n5_offset_a,u_n5_offset_b,u_n5_scale);
  vec2 v34_p1=maker_polygon_iris(v5_p5,u_n34_sectors,u_n34_radius,u_n34_opening,u_n34_pulse,u_n34_speed,u_n34_rotation,u_n34_feather).yz;
  vec2 v69_p0=maker_log_polar(v34_p1,u_n69_radius_floor);
  vec3 v50_p0=maker_n_birefringent_retardation_color(v69_p0,u_n50_thickness_nm,u_n50_thickness_gradient,u_n50_birefringence,u_n50_axis_angle,u_n50_axis_gradient,u_n50_analyzer_angle,u_n50_red_nm,u_n50_green_nm,u_n50_blue_nm).retardation_color;
  fragColor=vec4(clamp(v50_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
