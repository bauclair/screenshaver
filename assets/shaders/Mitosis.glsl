#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Toroidal Helical Coordinate Warp 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Algebraic Implicit Surface Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Clifford Torus Projection Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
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
const float u_n279_surface = 0e0;
const float u_n279_scale = 2e0;
const float u_n279_level = 0e0;
const float u_n279_contour_width = 3e-2;
const float u_n293_radius = 1e0;
const float u_n293_mix_angle = 4.5e1;
const float u_n293_rotation_xw = 0e0;
const float u_n293_rotation_yw = 0e0;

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
struct MakerB362ToroidalHelicalCoordinateWarp3D {vec3 warped_position;vec2 cross_section_coordinates;vec2 twisted_cross_section;float major_angle;float minor_angle;float tube_radial_distance;float helical_phase;vec3 displacement;};
MakerB362ToroidalHelicalCoordinateWarp3D maker_b362_toroidal_helical_coordinate_warp_3d(vec3 position,vec3 center,float time_offset,float strength_multiplier,float major_radius,float helical_twist_count,float twist_phase,float twist_animation_speed,float major_angular_flow_speed,float cross_section_scale,float radial_pulse_amplitude,float radial_pulse_frequency,float radial_pulse_speed,float warp_strength,float toroidal_axis,float tm){
vec3 p=position-center;if(toroidal_axis>.5)p=toroidal_axis<1.5?p.yzx:p.zxy;float r=length(p.xy),a=r>1e-8?atan(p.y,p.x):0.,t=tm+time_offset;vec2 q=vec2(r-major_radius,p.z);float b=length(q)>1e-8?atan(q.y,q.x):0.,phase=round(helical_twist_count)*a+radians(twist_phase)+t*twist_animation_speed;vec2 v=mat2(cos(phase),sin(phase),-sin(phase),cos(phase))*q*cross_section_scale*(1.+radial_pulse_amplitude*sin(round(radial_pulse_frequency)*a+t*radial_pulse_speed));float ang=a+t*major_angular_flow_speed;vec3 outp=vec3((major_radius+v.x)*vec2(cos(ang),sin(ang)),v.y);if(toroidal_axis>.5)outp=toroidal_axis<1.5?outp.zxy:outp.yzx;vec3 d=(outp+center-position)*clamp(warp_strength*strength_multiplier,0.,1.);return MakerB362ToroidalHelicalCoordinateWarp3D(position+d,q,v,a,b,length(q),phase,d);
}
struct MakerTopology_algebraic_implicit_surface_field_3d {float residual; vec3 gradient; float gradient_magnitude; vec3 normal; float linearized_residual; float negative_mask; float contour_mask;};
MakerTopology_algebraic_implicit_surface_field_3d maker_algebraic_implicit_surface_field_3d(vec3 position,vec3 center,float surface,float scale,float level,float contour_width){
vec3 v=clamp((position-center)*scale,vec3(-100.),vec3(100.));float x=v.x,y=v.y,z=v.z,X=x*x,Y=y*y,Z=z*z;float f;vec3 g;int m=int(clamp(floor(surface+.5),0.,4.));if(m==0){f=X*X+Y*Y+Z*Z-5.*(X+Y+Z)+11.8;g=4.*v*v*v-10.*v;}else if(m==1){f=X+Y+Z+2.*x*y*z-1.;g=2.*vec3(x+y*z,y+x*z,z+x*y);}else if(m==2){f=X*Y+Y*Z+Z*X-x*y*z;g=vec3(2.*x*(Y+Z)-y*z,2.*y*(X+Z)-x*z,2.*z*(X+Y)-x*y);}else if(m==3){f=X-Y*z;g=vec3(2.*x,-2.*y*z,-Y);}else{float t=2.61803398875,k=4.2360679775,A=t*X-Y,B=t*Y-Z,C=t*Z-X,S=X+Y+Z-1.;f=4.*A*B*C-k*S*S;g=vec3(8.*x*B*(t*C-A),8.*y*C*(t*A-B),8.*z*A*(t*B-C))-4.*k*S*v;}f-=level;g*=scale;float mag=length(g);vec3 n=mag>1e-8?g/mag:vec3(0.);float d=f/max(mag,1e-6);return MakerTopology_algebraic_implicit_surface_field_3d(f,g,mag,n,d,step(f,0.),1.-smoothstep(0.,contour_width,abs(d)));
}

struct MakerShape2 {vec3 projected; float fourth; float valid;};
MakerShape2 maker_clifford_torus_projection_field(vec2 position,vec2 center,float radius,float mix_angle,float rotation_xw,float rotation_yw){
vec2 a=(position-center)*6.2831853;float b=radians(mix_angle);vec4 q=vec4(cos(b)*vec2(cos(a.x),sin(a.x)),sin(b)*vec2(cos(a.y),sin(a.y)));float c=cos(radians(rotation_xw)),s=sin(radians(rotation_xw));q.xw=mat2(c,s,-s,c)*q.xw;c=cos(radians(rotation_yw));s=sin(radians(rotation_yw));q.yw=mat2(c,s,-s,c)*q.yw;float d=1.-q.w;return MakerShape2(radius*q.xyz/max(d,1e-5),q.w,step(1e-5,d));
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
  vec3 v293_p0=maker_clifford_torus_projection_field(maker_uv,vec2(0.5),u_n293_radius,u_n293_mix_angle,u_n293_rotation_xw,u_n293_rotation_yw).projected;
  vec3 v151_p0=maker_b362_toroidal_helical_coordinate_warp_3d(v293_p0,v293_p0,0.0,1.0,u_n151_major_radius,u_n151_helical_twist_count,u_n151_twist_phase,u_n151_twist_animation_speed,u_n151_major_angular_flow_speed,u_n151_cross_section_scale,u_n151_radial_pulse_amplitude,u_n151_radial_pulse_frequency,u_n151_radial_pulse_speed,u_n151_warp_strength,u_n151_toroidal_axis,u_time).warped_position;
  vec3 v279_p1=maker_algebraic_implicit_surface_field_3d(v151_p0,vec3(0.0),u_n279_surface,u_n279_scale,u_n279_level,u_n279_contour_width).gradient;
  fragColor=vec4(clamp(v279_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
