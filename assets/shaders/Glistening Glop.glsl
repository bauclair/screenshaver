#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spiral Galaxy Gas and Dust Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cinematic Camera Sway — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Enneper Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Organic Coordinate Mutation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":6,"module_id":"screenshaver.volumetrics.spiral_galaxy_gas_dust_field_3d","name":"Spiral Galaxy Gas and Dust Field 3D"},{"id":42,"module_id":"screenshaver.camera.cinematic_camera_sway","name":"Cinematic Camera Sway"},{"id":103,"module_id":"screenshaver.geometry.enneper_surface_mapping_3d","name":"Enneper Surface Mapping 3D"},{"id":176,"module_id":"screenshaver.coordinates.organic_coordinate_mutation_3d","name":"Organic Coordinate Mutation 3D"}],"connections":[{"from":{"node":6,"id":"emission","name":"Emission Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":42,"id":"up_direction","name":"Up Direction","ty":"vec3"},"to":{"node":176,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":103,"id":"point","name":"Point","ty":"vec3"},"to":{"node":42,"id":"eye","name":"Eye","ty":"vec3"}},{"from":{"node":176,"id":"mutated","name":"Mutated Position","ty":"vec3"},"to":{"node":6,"id":"center","name":"Center","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n6_radius = 1.26e0;
const float u_n6_thickness = 9e-2;
const float u_n6_arms = 3e0;
const float u_n6_winding = 2.3e0;
const float u_n6_width = 3.8e-1;
const float u_n6_pattern_speed = 8e0;
const float u_n6_shear = 1.8e0;
const float u_n6_bulge = 2.4e0;
const float u_n6_dust_gain = 2.3e0;
const float u_n6_clumps = 2e0;
const float u_n6_detail = 1.1e1;
const float u_n6_gain = 4.6e0;
const float u_n6_seed = 1.07e2;
const float u_n6_rot_x = 2.6e1;
const float u_n6_rot_y = -8e0;
const float u_n6_rot_z = -1.3e1;
const float u_n6_speed_x = 0e0;
const float u_n6_speed_y = 0e0;
const float u_n6_speed_z = 0e0;
const vec3 u_n6_arm_color = vec3(4.4480374e-1,5.630181e-2,1.1269543e-1);
const vec3 u_n6_core_color = vec3(5.360406e-1,8.455415e-1,2.2388539e-1);
const vec3 u_n6_star_color = vec3(3.309308e-1,7.69763e-1,9.037911e-1);
const vec3 u_n6_dust_color = vec3(8.696057e-1,7.8902125e-1,8.757382e-1);
const float u_n42_frequency = 2e-1;
const float u_n42_translation = 2e-1;
const float u_n42_angle = 3e0;
const float u_n103_size = 5e-1;
const float u_n103_extent = 2e0;
const float u_n176_strength = 2.5e-1;
const float u_n176_frequency = 3e0;
const float u_n176_speed = 3e-1;
const float u_n176_phase = 0e0;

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

float maker_galaxy_hash(vec3 p,float seed){
    // Hash lattice coordinates, not time. Periodic integer arithmetic avoids
    // precision loss and discontinuities when smoothly advecting the domain.
    p=mod(p,289.0);
    float n=mod(dot(p,vec3(11.0,47.0,131.0))+mod(seed,289.0)*17.0,289.0);
    n=mod(n*(n*19.0+7.0),289.0);
    return fract(n/289.0);
}
float maker_galaxy_noise(vec3 p,float seed){
    vec3 i=floor(p),f=fract(p);f=f*f*(3.0-2.0*f);
    float a=mix(maker_galaxy_hash(i,seed),maker_galaxy_hash(i+vec3(1,0,0),seed),f.x);
    float b=mix(maker_galaxy_hash(i+vec3(0,1,0),seed),maker_galaxy_hash(i+vec3(1,1,0),seed),f.x);
    float c=mix(maker_galaxy_hash(i+vec3(0,0,1),seed),maker_galaxy_hash(i+vec3(1,0,1),seed),f.x);
    float d=mix(maker_galaxy_hash(i+vec3(0,1,1),seed),maker_galaxy_hash(i+vec3(1,1,1),seed),f.x);
    return mix(mix(a,b,f.y),mix(c,d,f.y),f.z);
}
float maker_galaxy_fbm(vec3 p,float seed){
    float a=maker_galaxy_noise(p,seed),b=maker_galaxy_noise(p*2.07+vec3(17.3,9.1,5.7),seed+31.0);
    float c=maker_galaxy_noise(p*4.21+vec3(4.7,21.4,11.2),seed+59.0);
    return (a*0.57+b*0.28+c*0.15);
}

struct MakerGalaxy {float density;float gas;float dust;float star_formation;vec3 emission;vec3 absorption;};
vec3 maker_galaxy_inverse(vec3 p,float ax,float ay,float az){
    vec3 a=radians(vec3(ax,ay,az)),c=cos(a),s=sin(a);
    p.xy=vec2(c.z*p.x+s.z*p.y,-s.z*p.x+c.z*p.y);
    p.xz=vec2(c.y*p.x-s.y*p.z,s.y*p.x+c.y*p.z);
    p.yz=vec2(c.x*p.y+s.x*p.z,-s.x*p.y+c.x*p.z);
    return p;
}
MakerGalaxy maker_galaxy_eval(vec3 p,vec3 center,float time,float multiplier,float radius,float thickness,
 float arms,float winding,float width,float patternSpeed,float shear,float bulgeGain,float dustGain,
 float clumpGain,float detail,float gain,float seed,float ax,float ay,float az,
 float sx,float sy,float sz,vec3 armColor,vec3 coreColor,vec3 starColor,vec3 dustColor){
    vec3 q=maker_galaxy_inverse(p-center,ax+sx*time,ay+sy*time,az+sz*time)/max(radius,0.02);
    float r=length(q.xy),z=abs(q.z);
    if(r>=1.10||z>=1.1)return MakerGalaxy(0.,0.,0.,0.,vec3(0.),vec3(1.));
    float disk=exp(-z/max(thickness,0.015))*(1.0-smoothstep(.77,1.10,r));
    float rr=max(r,.035),theta=r>1e-6?atan(q.y,q.x):0.0;
    float count=clamp(floor(arms+.5),1.0,8.0);
    float phase=count*(theta-radians(patternSpeed)*time/(1.0+max(shear,0.0)*r)-winding*log(rr+.12));
    float lane=0.5+0.5*cos(phase);
    float spiral=pow(max(lane,0.0),mix(13.0,1.7,clamp(width,0.0,1.0)));
    float dustLane=pow(max(0.5+0.5*cos(phase-.78),0.0),17.0);
    float n=maker_galaxy_fbm(q*detail,seed);
    float armPatch=smoothstep(.32,.74,n);
    float star=clamp(clumpGain,0.0,4.0)*disk*spiral*pow(armPatch,4.0)*(1.0-smoothstep(.78,1.1,r));
    float bulge=bulgeGain*exp(-5.8*length(vec3(q.xy,q.z*1.9)))*(1.0-smoothstep(.6,1.0,r));
    float diffuse=disk*exp(-1.65*r)*(.24+1.15*spiral*mix(.38,1.0,armPatch));
    float gas=(bulge+diffuse+star)*max(gain,0.0)*max(multiplier,0.0);
    float dust=disk*dustGain*dustLane*(.15+.85*armPatch)*smoothstep(.08,.28,r)*max(multiplier,0.0);
    float total=gas+dust,inv=1.0/max(total,1e-6);
    vec3 emitted=(bulge*coreColor+diffuse*armColor+star*starColor*2.2)*max(gain,0.0)*max(multiplier,0.0)*inv;
    vec3 absorb=mix(vec3(.15),dustColor,dust*inv);
    return MakerGalaxy(min(total,64.0),min(gas,64.0),min(dust,64.0),min(star,64.0),emitted,absorb);
}

struct MakerAJ_cinematic_camera_sway {vec3 eye_position;vec3 target_position;vec3 up_direction;};
MakerAJ_cinematic_camera_sway maker_aj_cinematic_camera_sway(float time,vec3 eye,vec3 target,vec3 up,float frequency,float translation,float angle){vec3 f=target-eye;f=length(f)>1e-6?normalize(f):vec3(0,0,-1);vec3 r=cross(f,up);if(length(r)<1e-6)r=cross(f,abs(f.y)<.9?vec3(0,1,0):vec3(1,0,0));r=normalize(r);vec3 u=cross(r,f);float a=6.2831853*time*frequency;vec3 p=eye+translation*(r*sin(a)+u*sin(a*1.41421356)+.5*f*sin(a*1.61803399));vec3 d=normalize(f+tan(radians(angle))* (r*sin(a*1.61803399)+u*sin(a*1.41421356)));return MakerAJ_cinematic_camera_sway(p,p+d*max(length(target-eye),.1),u);
}
struct MakerLenneper_surface_mapping_3d {vec3 point;vec3 normal;float area_scale;float validity;};
vec3 maker_l_enneper_surface_mapping_3d_point(vec2 p,float size,float extent){vec2 q=clamp(p*extent,vec2(-4),vec2(4));float u=q.x,v=q.y;return size*vec3(u-u*u*u/3.+u*v*v,v-v*v*v/3.+v*u*u,u*u-v*v);}
MakerLenneper_surface_mapping_3d maker_l_enneper_surface_mapping_3d(vec2 position,float size,float extent){
 if(any(isnan(position))||any(isinf(position)))return MakerLenneper_surface_mapping_3d(vec3(0),vec3(0),0.,0.);
 vec2 p=clamp(position,vec2(-8),vec2(8));float h=.001;
 vec3 q=maker_l_enneper_surface_mapping_3d_point(p,size,extent);vec3 a=(maker_l_enneper_surface_mapping_3d_point(p+vec2(h,0),size,extent)-maker_l_enneper_surface_mapping_3d_point(p-vec2(h,0),size,extent))/(2.*h);vec3 b=(maker_l_enneper_surface_mapping_3d_point(p+vec2(0,h),size,extent)-maker_l_enneper_surface_mapping_3d_point(p-vec2(0,h),size,extent))/(2.*h);vec3 n=cross(a,b);float m=length(n);return MakerLenneper_surface_mapping_3d(q,m>1e-7?n/m:vec3(0),m,step(1e-7,m));
}
vec3 maker_bio_mutate(vec3 p,float strength,float frequency,float speed,float phase){
 vec3 q=p*max(frequency,0.001);float t=u_time*speed+phase;
 vec3 w=vec3(sin(q.y+0.61*q.z+t),sin(q.z-0.73*q.x+0.8*t),sin(q.x+0.47*q.y-0.6*t));
 return p+strength*w;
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
  vec3 v103_p0=maker_l_enneper_surface_mapping_3d(maker_uv-vec2(0.5),u_n103_size,u_n103_extent).point;
  vec3 v42_p2=maker_aj_cinematic_camera_sway(u_time,v103_p0,vec3(0),vec3(0,1,0),u_n42_frequency,u_n42_translation,u_n42_angle).up_direction;
  vec3 v176_p0=maker_bio_mutate(v42_p2,u_n176_strength,u_n176_frequency,u_n176_speed,u_n176_phase);
  vec3 v6_p4=maker_galaxy_eval(vec3(maker_uv,0.0),v176_p0,u_time,1.0,u_n6_radius,u_n6_thickness,u_n6_arms,u_n6_winding,u_n6_width,u_n6_pattern_speed,u_n6_shear,u_n6_bulge,u_n6_dust_gain,u_n6_clumps,u_n6_detail,u_n6_gain,u_n6_seed,u_n6_rot_x,u_n6_rot_y,u_n6_rot_z,u_n6_speed_x,u_n6_speed_y,u_n6_speed_z,u_n6_arm_color,u_n6_core_color,u_n6_star_color,u_n6_dust_color).emission;
  fragColor=vec4(clamp(v6_p4,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
