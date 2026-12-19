#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Arc-Length Radial Cell Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Axial Harmonic Tube Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Log Polar Mapping — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * XYZ and Linear RGB Conversion — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Clifford Torus Projection Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":3,"module_id":"screenshaver.coordinates.arc_length_radial_cell_coordinates_3d","name":"Arc-Length Radial Cell Coordinates 3D"},{"id":7,"module_id":"screenshaver.geometry.axial_harmonic_tube_field_3d","name":"Axial Harmonic Tube Field 3D"},{"id":37,"module_id":"screenshaver.coordinates.log_polar_mapping","name":"Log Polar Mapping"},{"id":48,"module_id":"screenshaver.color.xyz_linear_rgb_conversion","name":"XYZ and Linear RGB Conversion"},{"id":59,"module_id":"screenshaver.geometry.clifford_torus_projection_field","name":"Clifford Torus Projection Field"}],"connections":[{"from":{"node":3,"id":"cell_center","name":"Cell Center","ty":"vec3"},"to":{"node":48,"id":"color_components","name":"Color Components","ty":"vec3"}},{"from":{"node":7,"id":"centerline_position","name":"Centerline Position","ty":"vec3"},"to":{"node":3,"id":"center","name":"Center","ty":"vec3"}},{"from":{"node":37,"id":"polar","name":"Log Radius / Angle","ty":"vec2"},"to":{"node":59,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":48,"id":"converted_components","name":"Converted Components","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":59,"id":"projected","name":"Projected","ty":"vec3"},"to":{"node":7,"id":"center","name":"Center","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n3_spacing = 5e-1;
const float u_n3_tangent = 5e-1;
const float u_n3_first = 5e-1;
const float u_n3_phase = 0e0;
const float u_n3_max_sectors = 2.56e2;
const float u_n3_axis = 1e0;
const float u_n3_selection = 0e0;
const float u_n7_axis = 0e0;
const float u_n7_amplitude_x = 3e-1;
const float u_n7_amplitude_y = 3e-1;
const float u_n7_frequency_x = 3e0;
const float u_n7_frequency_y = 3e0;
const float u_n7_phase_difference = 9e1;
const float u_n7_speed = 2.6130953e0;
const float u_n7_radius = 1e-1;
const float u_n7_half_extent = 1e0;
const float u_n37_radius_floor = 1e-3;
const float u_n48_conversion_direction = 0e0;
const float u_n48_rgb_color_space = 0e0;
const float u_n48_output_range = 0e0;
const float u_n48_intensity = 1e0;
const float u_n59_radius = 1e0;
const float u_n59_mix_angle = 4.5e1;
const float u_n59_rotation_xw = 0e0;
const float u_n59_rotation_yw = 0e0;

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
struct MakerB296ArcLengthRadialCellCoordinates3D {vec3 local;vec3 cell_center;float ring;float sector;float count;float ring_radius;float cell_angle;};
MakerB296ArcLengthRadialCellCoordinates3D maker_b296_arc_length_radial_cell_coordinates_3d(vec3 position,vec3 center,float angular_offset,float radial_phase,float spacing,float tangent,float first,float phase,float max_sectors,float axis,float selection){
if((any(isnan(position))||any(isinf(position)))||(any(isnan(center))||any(isinf(center)))||(isnan(angular_offset)||isinf(angular_offset))||(isnan(radial_phase)||isinf(radial_phase))||(isnan(spacing)||isinf(spacing))||(isnan(tangent)||isinf(tangent))||(isnan(first)||isinf(first))||(isnan(phase)||isinf(phase))||(isnan(max_sectors)||isinf(max_sectors))||(isnan(axis)||isinf(axis))||(isnan(selection)||isinf(selection)))return MakerB296ArcLengthRadialCellCoordinates3D(vec3(0.0),vec3(0.0),0.0,0.0,0.0,0.0,0.0);
vec3 c=clamp(center,-1e5,1e5),q=clamp(position,-1e5,1e5)-c; int ax=int(round(axis)); vec3 v=ax==0?q.yxz:(ax==2?q.xzy:q);float r=length(v.xz),start=max(.001,first+clamp(radial_phase,-100.,100.));float u=(r-start)/spacing;float ring=max(0.,selection<.5?floor(u+.5):(selection<1.5?floor(u):ceil(u)));float rr=start+ring*spacing;float count=clamp(round(6.283185307*rr/tangent),1.,round(max_sectors));float step_angle=6.283185307/count;float offset=mod(angular_offset+ring*radians(phase),6.283185307);float a=r>1e-8?atan(v.z,v.x):0.;float sector=mod(floor((a-offset)/step_angle+.5),count);float angle=mod(offset+sector*step_angle,6.283185307);vec2 radial=vec2(cos(angle),sin(angle)),tanvec=vec2(-radial.y,radial.x),delta=v.xz-rr*radial;vec3 local=vec3(dot(delta,tanvec),v.y,dot(delta,radial)),cc=vec3(rr*radial.x,0.,rr*radial.y);cc=ax==0?cc.yxz:(ax==2?cc.xzy:cc);return MakerB296ArcLengthRadialCellCoordinates3D(local,cc+c,ring,sector,count,rr,angle);
}
struct MakerTubeResult{float field;float safe_distance;vec3 centerline;float transverse;float axial;};
MakerTubeResult maker_axial_harmonic_tube_field_3d(vec3 p,vec3 c,float t,float axis,float ax,float ay,float fx,float fy,float phase,float speed,float radius,float extent){vec3 q=p-c;if(axis>.5&&axis<1.5)q=q.yzx;else if(axis>=1.5)q=q.zxy;float z=q.z,tm=(u_time+t)*speed;vec2 h=vec2(ax*sin(fx*z+tm),ay*sin(fy*z+tm+radians(phase)));float d=length(q.xy-h),cap=abs(z)-extent;float f=max(d-radius,cap);float lip=sqrt(1.0+ax*ax*fx*fx+ay*ay*fy*fy);vec3 cl=vec3(h,z);if(axis>.5&&axis<1.5)cl=cl.zxy;else if(axis>=1.5)cl=cl.yzx;return MakerTubeResult(f,max((d-radius)/lip,cap),cl+c,d,z);}
vec2 maker_log_polar(vec2 p,float radius_floor){float r=max(length(p),max(radius_floor,0.000001));return vec2(log(r),atan(p.y,p.x));}

struct MakerB309XyzLinearRgbConversion {vec3 converted_components;vec3 raw_components;float luminance;float gamut_mask;};
MakerB309XyzLinearRgbConversion maker_b309_xyz_linear_rgb_conversion(vec3 color_components,float intensity_multiplier,float conversion_direction,float rgb_color_space,float output_range,float intensity,float tm){
mat3 m=mat3(.4123908,.2126390,.0193308,.3575843,.7151687,.1191948,.1804808,.0721923,.9505322);if(rgb_color_space>.5)m=mat3(.4865709,.2289746,0.,.2656677,.6917385,.0451134,.1982173,.0792869,1.0439444);if(rgb_color_space>1.5)m=mat3(.636958,.2627002,0.,.1446169,.6779981,.0280727,.168881,.0593017,1.0609851);vec3 q=clamp(color_components,-1e10,1e10)*intensity*clamp(intensity_multiplier,0.,100.);if(any(isnan(q)))q=vec3(0);vec3 xyz=conversion_direction<.5?q:m*q;vec3 rgb=conversion_direction<.5?inverse(m)*q:q;vec3 raw=conversion_direction<.5?rgb:xyz;float mask=all(greaterThanEqual(rgb,vec3(-1e-6)))&&all(lessThanEqual(rgb,vec3(1.000001)))?1.:0.;vec3 outv=output_range<.5?raw:(output_range<1.5?max(raw,vec3(0)):clamp(raw,0.,1.));return MakerB309XyzLinearRgbConversion(outv,raw,xyz.y,mask);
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
  vec2 v37_p0=maker_log_polar(maker_uv,u_n37_radius_floor);
  vec3 v59_p0=maker_clifford_torus_projection_field(v37_p0,vec2(0.5),u_n59_radius,u_n59_mix_angle,u_n59_rotation_xw,u_n59_rotation_yw).projected;
  vec3 v7_p2=maker_axial_harmonic_tube_field_3d(vec3(maker_uv,0.0),v59_p0,0.0,u_n7_axis,u_n7_amplitude_x,u_n7_amplitude_y,u_n7_frequency_x,u_n7_frequency_y,u_n7_phase_difference,u_n7_speed,u_n7_radius,u_n7_half_extent).centerline;
  vec3 v3_p1=maker_b296_arc_length_radial_cell_coordinates_3d(vec3(maker_uv,0.0),v7_p2,0.0,0.0,u_n3_spacing,u_n3_tangent,u_n3_first,u_n3_phase,u_n3_max_sectors,u_n3_axis,u_n3_selection).cell_center;
  vec3 v48_p0=maker_b309_xyz_linear_rgb_conversion(v3_p1,1.0,u_n48_conversion_direction,u_n48_rgb_color_space,u_n48_output_range,u_n48_intensity,u_time).converted_components;
  fragColor=vec4(clamp(v48_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
