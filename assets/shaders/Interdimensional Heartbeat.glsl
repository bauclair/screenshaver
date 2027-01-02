#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radial Wave Coordinate Displacement 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Axial Twist and Pulse Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Planetary Surface and Biome Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Selective Hue Range Adjustment — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":30,"module_id":"screenshaver.coordinates.radial_wave_coordinate_displacement_3d","name":"Radial Wave Coordinate Displacement 3D"},{"id":55,"module_id":"screenshaver.coordinates.axial_twist_and_pulse_warp","name":"Axial Twist and Pulse Warp"},{"id":69,"module_id":"screenshaver.environment.procedural_planetary_surface_biome_field_3d","name":"Procedural Planetary Surface and Biome Field 3D"},{"id":187,"module_id":"screenshaver.color.selective_hue_range_adjustment","name":"Selective Hue Range Adjustment"}],"connections":[{"from":{"node":30,"id":"warped_coordinates","name":"Warped Coordinates","ty":"vec3"},"to":{"node":69,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":55,"id":"position","name":"Warped Position","ty":"vec3"},"to":{"node":30,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":69,"id":"color","name":"Color","ty":"vec3"},"to":{"node":187,"id":"source_color","name":"Source Color","ty":"vec3"}},{"from":{"node":187,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n30_axis = 0e0;
const float u_n30_amplitude = 2e-1;
const float u_n30_frequency = 5e0;
const float u_n30_speed = 1e0;
const float u_n30_phase = 0e0;
const float u_n30_attenuation = 0e0;
const float u_n55_twist_rate = 2.2619039e-2;
const float u_n55_twist_speed = 3.2142878e-2;
const float u_n55_pulse_frequency = 0e0;
const float u_n55_pulse_depth = 0e0;
const float u_n55_pulse_speed = 1e0;
const float u_n55_minimum_scale = 2e-1;
const float u_n55_coordinate_mapping = 0e0;
const float u_n55_x_mapping_frequency = 1e0;
const float u_n55_y_mapping_frequency = 1e0;
const float u_n55_mapping_amplitude = 1e0;
const float u_n55_mapping_influence = 1e0;
const float u_n69_radius = 1e0;
const float u_n69_scale = 2.5e0;
const float u_n69_sea = 4.8e-1;
const float u_n69_relief = 3.5e-2;
const float u_n69_mountain = 8e-1;
const float u_n69_temperature = 0e0;
const float u_n69_ice = 2.4e-1;
const float u_n69_moisture = 0e0;
const float u_n69_seed = 8.6e1;
const float u_n69_rotation = 0e0;
const float u_n69_speed = 4e0;
const vec3 u_n69_ocean = vec3(6.155404e-1,1.4777112e-1,1.2142554e-1);
const vec3 u_n69_coast = vec3(7.352724e-2,7.119593e-1,1.6978025e-2);
const vec3 u_n69_vegetation = vec3(9.0688154e-2,9.637475e-3,4.7858223e-1);
const vec3 u_n69_desert = vec3(1.9950032e-2,6.1093503e-1,7.1481764e-1);
const vec3 u_n69_rock = vec3(7.1006e-1,6.757493e-1,1.9070023e-1);
const vec3 u_n69_snow = vec3(6.2269032e-2,2.3877126e-1,7.5765395e-1);
const float u_n187_center = 0e0;
const float u_n187_width = 2e-1;
const float u_n187_hue_shift = 1e-1;
const float u_n187_saturation = 1e0;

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
struct MakerRadialWarpResult{vec3 warped;float displacement;float radius;float phase;float compensation;};
MakerRadialWarpResult maker_radial_wave_coordinate_displacement_3d(vec3 p,vec3 c,float t,float axis,float amp,float freq,float speed,float phase,float att){vec3 q=p-c;vec3 n=axis<.5?vec3(0,0,1):axis<1.5?vec3(1,0,0):vec3(0,1,0);float r=length(q-n*dot(q,n));float a=r*freq-(u_time+t)*speed+radians(phase);float d=amp*sin(a)*exp(-att*r);return MakerRadialWarpResult(p+n*d,d,r,a,1.0/(1.0+abs(amp)*(abs(freq)+att)));}
vec3 maker_axial_twist_and_pulse_warp(vec3 p,float time,float twist_rate,float twist_speed,float pulse_frequency,float pulse_depth,float pulse_speed,float minimum_scale){
  float angle=p.z*twist_rate+time*twist_speed;
  float cs=cos(angle),sn=sin(angle);
  vec2 rotated=vec2(cs*p.x-sn*p.y,sn*p.x+cs*p.y);
  float depth=clamp(pulse_depth,0.0,0.9);
  float scale=1.0+depth*sin(p.z*pulse_frequency+time*pulse_speed);
  scale=max(scale,max(minimum_scale,0.05));
  return vec3(rotated*scale,p.z);
}
vec3 maker_axial_twist_extended(vec3 p,float t,float tr,float ts,float pf,float pd,float ps,float ms,float tm,float dm,float mode,float fx,float fy,float amp,float influence){
  if(mode<0.5 && tm==0.0 && dm==1.0) return maker_axial_twist_and_pulse_warp(p,t,tr,ts,pf,pd,ps,ms);
  vec2 q=p.xy;
  if(mode>=0.5) q=mix(q,amp*sin(q*vec2(fx,fy)),clamp(influence,0.0,1.0));
  float angle=p.z*tr+t*ts+tm;
  float cs=cos(angle),sn=sin(angle);
  vec2 rotated=vec2(cs*q.x-sn*q.y,sn*q.x+cs*q.y);
  float depth=clamp(pd*max(dm,0.0),0.0,0.9);
  float scale=max(1.0+depth*sin(p.z*pf+t*ps),max(ms,0.05));
  return vec3(rotated*scale,p.z);
}

struct MakerPlanetBiome{float distance;vec3 color;float height;float land;float ocean;float ice;float temperature;float moisture;};
float maker_planet_hash(vec3 p,float seed){
 p=mod(p,289.0);float n=mod(dot(p,vec3(11,47,131))+mod(seed,289.0)*17.0,289.0);
 return fract(mod(n*(19.0*n+7.0),289.0)/289.0);
}
float maker_planet_noise(vec3 p,float seed){
 vec3 i=floor(p),f=fract(p);f=f*f*(3.0-2.0*f);
 float a=mix(maker_planet_hash(i,seed),maker_planet_hash(i+vec3(1,0,0),seed),f.x);
 float b=mix(maker_planet_hash(i+vec3(0,1,0),seed),maker_planet_hash(i+vec3(1,1,0),seed),f.x);
 float c=mix(maker_planet_hash(i+vec3(0,0,1),seed),maker_planet_hash(i+vec3(1,0,1),seed),f.x);
 float d=mix(maker_planet_hash(i+vec3(0,1,1),seed),maker_planet_hash(i+vec3(1,1,1),seed),f.x);
 return mix(mix(a,b,f.y),mix(c,d,f.y),f.z);
}
float maker_planet_fbm(vec3 p,float seed){
 return .57*maker_planet_noise(p,seed)+.27*maker_planet_noise(p*2.03+vec3(5,11,7),seed+31.0)+.12*maker_planet_noise(p*4.13+vec3(7,3,17),seed+61.0)+.04*maker_planet_noise(p*8.19+vec3(3,5,13),seed+91.0);
}
MakerPlanetBiome maker_planet_eval(vec3 position,vec3 center,float time,float radius,float scale,float sea,float relief,float mountain,float tempOffset,float iceExtent,float moistOffset,float seed,float rotation,float speed,vec3 ocean,vec3 coast,vec3 vegetation,vec3 desert,vec3 rock,vec3 snow){
 vec3 p=position-center;float r=length(p);vec3 q=r>1e-7?p/r:vec3(0,1,0);
 float a=radians(rotation+speed*time);q.xz=mat2(cos(a),-sin(a),sin(a),cos(a))*q.xz;
 float continental=maker_planet_fbm(q*scale,seed);
 float land=smoothstep(sea-.017,sea+.022,continental);
 float inland=max(continental-sea,0.0)/max(1.0-sea,.01);
 float ridge=1.0-abs(2.0*maker_planet_fbm(q*scale*3.1+vec3(8,17,2),seed+115.0)-1.0);
 float mt=pow(clamp(ridge,0.0,1.0),3.0)*smoothstep(.02,.45,inland);
 float height=clamp(inland*.68+mountain*mt*.52,0.0,1.0)*land;
 float temperature=clamp(1.0-pow(abs(q.y),1.35)-.49*height+tempOffset,0.0,1.0);
 float moisture=clamp(maker_planet_fbm(q*scale*1.7+vec3(13,6,2),seed+201.0)+moistOffset-.22*height,0.0,1.0);
 float ice=1.0-smoothstep(iceExtent-.05,iceExtent+.07,temperature);
 float deep=smoothstep(0.0,.18,max(sea-continental,0.0));
 vec3 water=mix(coast,ocean,deep);
 vec3 dirt=mix(desert,vegetation,smoothstep(.32,.63,moisture));
 dirt=mix(dirt,rock,smoothstep(.24,.67,height));
 dirt*=.84+.28*maker_planet_noise(q*scale*18.0,seed+233.0);
 vec3 result=mix(mix(water,dirt,land),snow,ice);
 // Radial distance residual, reduced for approximate conservative marching.
 float distance=(r-radius*(1.0+relief*height))*.45;
 return MakerPlanetBiome(distance,result,height*relief*radius,land,1.0-land,ice,temperature,moisture);
}

struct MakerAE_selective_hue_range_adjustment {vec3 color;float mask;};
MakerAE_selective_hue_range_adjustment maker_ae_selective_hue_range_adjustment(vec3 source_color,float center,float width,float hue_shift,float saturation){mat3 m=mat3(.299,.596,.211,.587,-.274,-.523,.114,-.322,.312);vec3 c=m*source_color;float h=atan(c.z,c.y)/6.2831853;float d=abs(fract(h-center+.5)-.5),k=(1.-smoothstep(width*.5,width,d))*smoothstep(0.,.03,length(c.yz));float a=6.2831853*hue_shift*k;c.yz=mat2(cos(a),sin(a),-sin(a),cos(a))*c.yz*mix(1.,saturation,k);return MakerAE_selective_hue_range_adjustment(inverse(m)*c,k);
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
  vec3 v55_p0=maker_axial_twist_extended(vec3(maker_uv,0.0),u_time,u_n55_twist_rate,u_n55_twist_speed,u_n55_pulse_frequency,u_n55_pulse_depth,u_n55_pulse_speed,u_n55_minimum_scale,0.0,1.0,u_n55_coordinate_mapping,u_n55_x_mapping_frequency,u_n55_y_mapping_frequency,u_n55_mapping_amplitude,u_n55_mapping_influence);
  vec3 v30_p0=maker_radial_wave_coordinate_displacement_3d(v55_p0,vec3(0.0),0.0,u_n30_axis,u_n30_amplitude,u_n30_frequency,u_n30_speed,u_n30_phase,u_n30_attenuation).warped;
  vec3 v69_p1=maker_planet_eval(v30_p0,vec3(0.0),u_time,u_n69_radius,u_n69_scale,u_n69_sea,u_n69_relief,u_n69_mountain,u_n69_temperature,u_n69_ice,u_n69_moisture,u_n69_seed,u_n69_rotation,u_n69_speed,u_n69_ocean,u_n69_coast,u_n69_vegetation,u_n69_desert,u_n69_rock,u_n69_snow).color;
  vec3 v187_p0=maker_ae_selective_hue_range_adjustment(v69_p1,u_n187_center,u_n187_width,u_n187_hue_shift,u_n187_saturation).color;
  fragColor=vec4(clamp(v187_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
