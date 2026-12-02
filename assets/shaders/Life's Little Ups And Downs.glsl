#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Archimedean Tiling Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multi-Harmonic Coordinate Displacement 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Toroidal Helical Coordinate Warp 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n56_tile_size = 2e-1;
const float u_n56_family = 0e0;
const float u_n112_amp1 = 3e-1;
const float u_n112_freq1 = 5e-1;
const float u_n112_speed1 = 3e-1;
const float u_n112_phase1 = 0e0;
const float u_n112_influence1 = 1e0;
const float u_n112_amp2 = 1.8e-1;
const float u_n112_freq2 = 1.2e0;
const float u_n112_speed2 = -2e-1;
const float u_n112_phase2 = 6e1;
const float u_n112_influence2 = 1e0;
const float u_n112_amp3 = 1.2e-1;
const float u_n112_freq3 = 2e0;
const float u_n112_speed3 = 4e-1;
const float u_n112_phase3 = 1.2e2;
const float u_n112_influence3 = 1e0;
const float u_n112_orientation = 0e0;
const float u_n112_strength = 1e0;
const float u_n151_major_radius = 1e0;
const float u_n151_helical_twist_count = 2e0;
const float u_n151_twist_phase = 0e0;
const float u_n151_twist_animation_speed = 5e-1;
const float u_n151_major_angular_flow_speed = 2e-1;
const float u_n151_cross_section_scale = 1e0;
const float u_n151_radial_pulse_amplitude = 0e0;
const float u_n151_radial_pulse_frequency = 1e0;
const float u_n151_radial_pulse_speed = 5e-1;
const float u_n151_warp_strength = 1e0;
const float u_n151_toroidal_axis = 0e0;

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
struct MakerG_archimedean_tiling_coordinates_2d {vec2 local; vec2 tile_center; float boundary; float sides; float tile_random;};
MakerG_archimedean_tiling_coordinates_2d maker_archimedean_tiling_coordinates_2d(vec2 position,vec2 center,float tile_size,float family){
vec2 p=(position-center)/tile_size;vec2 o;float e,sides;if(family<.5){vec2 cell=floor(p+.5);vec2 v=p-cell;float cut=1./(2.+sqrt(2.));vec2 corner=cell+vec2(v.x>=0.? .5:-.5,v.y>=0.? .5:-.5);vec2 w=p-corner;if(abs(w.x)+abs(w.y)<cut){o=corner;e=(cut-abs(w.x)-abs(w.y))/sqrt(2.);sides=4.;}else{o=cell;e=min(.5-max(abs(v.x),abs(v.y)),(1.-cut-abs(v.x)-abs(v.y))/sqrt(2.));sides=8.;}}else{vec2 a=vec2(1.,0.),b=vec2(.5,.86602540378);vec2 t=vec2(p.x-p.y/sqrt(3.),p.y/b.y);vec2 k=floor(t);vec2 v=fract(t);vec2 h=k.x*a+k.y*b;vec2 verts[3];if(v.x+v.y<=1.){verts[0]=h;verts[1]=h+a;verts[2]=h+b;}else{verts[0]=h+a+b;verts[1]=h+b;verts[2]=h+a;}float nearest=1e20;int idx=0;for(int i=0;i<3;i++){float dist=length(p-verts[i]);if(dist<nearest){nearest=dist;idx=i;}}vec2 h0=verts[idx];vec2 w=p-h0;float m=0.;for(int i=0;i<3;i++){float ang=(float(i)+.5)*1.0471975512;m=max(m,abs(dot(w,vec2(cos(ang),sin(ang)))));}if(m<=.43301270189){o=h0;e=.43301270189-m;sides=6.;}else{o=(verts[0]+verts[1]+verts[2])/3.;e=1e20;for(int i=0;i<3;i++){vec2 dir=normalize(o-verts[i]);e=min(e,dot(p-verts[i],dir)-.43301270189);}sides=3.;}}return MakerG_archimedean_tiling_coordinates_2d(p-o,o*tile_size+center,max(e,0.)*tile_size,sides,fract(sin(dot(o,vec2(12.9898,78.233)))*43758.5453));
}
struct MakerHarmonicDisplacement {vec2 displaced;float displacement;float spatial;float temporal;};
vec3 maker_mhd_component(float s,float t,float pm,float a,float f,float v,float ph,float k){
 float tau=6.28318530718;float angle=tau*(f*s+v*t)+radians(ph)+k*pm;float c=a*cos(angle)*tau;return vec3(a*sin(angle),c*f,c*v);
}
MakerHarmonicDisplacement maker_multi_harmonic_displacement(vec2 p,float offset,float pm,float gain,float a1,float f1,float v1,float ph1,float k1,float a2,float f2,float v2,float ph2,float k2,float a3,float f3,float v3,float ph3,float k3,float orientation,float strength){
 MakerHarmonicDisplacement r=MakerHarmonicDisplacement(vec2(0.0),0.0,0.0,0.0);
 if(any(isnan(p))||any(isinf(p))||isnan(offset)||isinf(offset)||isnan(pm)||isinf(pm)||isnan(gain)||isinf(gain))return r;
 p=clamp(p,vec2(-1e4),vec2(1e4));float t=clamp(u_time+offset,-1e5,1e5);pm=clamp(pm,-1e5,1e5);gain=clamp(gain,-100.0,100.0);
 float ang=radians(orientation);vec2 axis=vec2(cos(ang),sin(ang));float s=dot(p,axis);
 vec3 d=gain*strength*(maker_mhd_component(s,t,pm,a1,f1,v1,ph1,k1)+maker_mhd_component(s,t,pm,a2,f2,v2,ph2,k2)+maker_mhd_component(s,t,pm,a3,f3,v3,ph3,k3));
 r.displaced=p+vec2(-axis.y,axis.x)*d.x;r.displacement=d.x;r.spatial=d.y;r.temporal=d.z;return r;
}
struct MakerB362ToroidalHelicalCoordinateWarp3D {vec3 warped_position;vec2 cross_section_coordinates;vec2 twisted_cross_section;float major_angle;float minor_angle;float tube_radial_distance;float helical_phase;vec3 displacement;};
MakerB362ToroidalHelicalCoordinateWarp3D maker_b362_toroidal_helical_coordinate_warp_3d(vec3 position,vec3 center,float time_offset,float strength_multiplier,float major_radius,float helical_twist_count,float twist_phase,float twist_animation_speed,float major_angular_flow_speed,float cross_section_scale,float radial_pulse_amplitude,float radial_pulse_frequency,float radial_pulse_speed,float warp_strength,float toroidal_axis,float tm){
vec3 p=position-center;if(toroidal_axis>.5)p=toroidal_axis<1.5?p.yzx:p.zxy;float r=length(p.xy),a=r>1e-8?atan(p.y,p.x):0.,t=tm+time_offset;vec2 q=vec2(r-major_radius,p.z);float b=length(q)>1e-8?atan(q.y,q.x):0.,phase=round(helical_twist_count)*a+radians(twist_phase)+t*twist_animation_speed;vec2 v=mat2(cos(phase),sin(phase),-sin(phase),cos(phase))*q*cross_section_scale*(1.+radial_pulse_amplitude*sin(round(radial_pulse_frequency)*a+t*radial_pulse_speed));float ang=a+t*major_angular_flow_speed;vec3 outp=vec3((major_radius+v.x)*vec2(cos(ang),sin(ang)),v.y);if(toroidal_axis>.5)outp=toroidal_axis<1.5?outp.zxy:outp.yzx;vec3 d=(outp+center-position)*clamp(warp_strength*strength_multiplier,0.,1.);return MakerB362ToroidalHelicalCoordinateWarp3D(position+d,q,v,a,b,length(q),phase,d);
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
  vec2 v112_p0=maker_multi_harmonic_displacement(maker_uv,0.0,0.0,1.0,u_n112_amp1,u_n112_freq1,u_n112_speed1,u_n112_phase1,u_n112_influence1,u_n112_amp2,u_n112_freq2,u_n112_speed2,u_n112_phase2,u_n112_influence2,u_n112_amp3,u_n112_freq3,u_n112_speed3,u_n112_phase3,u_n112_influence3,u_n112_orientation,u_n112_strength).displaced;
  float v56_p3=maker_archimedean_tiling_coordinates_2d(v112_p0,vec2(0.0),u_n56_tile_size,u_n56_family).sides;
  vec3 v151_p0=maker_b362_toroidal_helical_coordinate_warp_3d(vec3(maker_uv,0.0),vec3(0.0),v56_p3,1.0,u_n151_major_radius,u_n151_helical_twist_count,u_n151_twist_phase,u_n151_twist_animation_speed,u_n151_major_angular_flow_speed,u_n151_cross_section_scale,u_n151_radial_pulse_amplitude,u_n151_radial_pulse_frequency,u_n151_radial_pulse_speed,u_n151_warp_strength,u_n151_toroidal_axis,u_time).warped_position;
  fragColor=vec4(clamp(v151_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
