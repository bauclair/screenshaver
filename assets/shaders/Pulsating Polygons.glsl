#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hopf Fibration Coordinate Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Angular Wave Background — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Dini Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polygonal Revolution Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":73,"module_id":"screenshaver.coordinates.hopf_fibration_coordinate_field_3d","name":"Hopf Fibration Coordinate Field 3D"},{"id":135,"module_id":"screenshaver.color.angular_wave_background","name":"Angular Wave Background"},{"id":150,"module_id":"screenshaver.geometry.dini_surface_mapping_3d","name":"Dini Surface Mapping 3D"},{"id":185,"module_id":"screenshaver.coordinates.polygonal_revolution_coordinates_3d","name":"Polygonal Revolution Coordinates 3D"}],"connections":[{"from":{"node":73,"id":"base_direction","name":"Base Direction","ty":"vec3"},"to":{"node":135,"id":"direction","name":"Direction","ty":"vec3"}},{"from":{"node":135,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":150,"id":"point","name":"Point","ty":"vec3"},"to":{"node":73,"id":"center","name":"Center","ty":"vec3"}},{"from":{"node":185,"id":"cross_section_coordinates","name":"Cross Section Coordinates","ty":"vec2"},"to":{"node":150,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n73_scale = 1e0;
const float u_n73_phase_offset = 0e0;
const float u_n135_speed = 1e0;
const float u_n135_scale = 1e0;
const vec3 u_n135_color_a = vec3(3.822948e-1,3.0351132e-2,4.0566352e-1);
const vec3 u_n135_color_b = vec3(4.3867907e-1,1.6147456e-1,9.02173e-2);
const vec3 u_n135_color_c = vec3(1.8412785e-1,9.8554295e-1,3.4777063e-1);
const vec3 u_n135_color_d = vec3(8.60609e-1,6.116784e-1,2.409681e-2);
const float u_n150_size = 5e-1;
const float u_n150_turns = 2e0;
const float u_n150_pitch = 1.8e-1;
const float u_n185_polygon_sides = 6e0;
const float u_n185_major_radius = 1e0;
const float u_n185_orientation = 0e0;
const float u_n185_circular_blend = 0e0;
const float u_n185_cross_section_twist = 0e0;
const float u_n185_twist_animation_speed = 0e0;
const float u_n185_rotation_axis = 2e0;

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
struct MakerTopology_hopf_fibration_coordinate_field_3d {vec3 base_direction; float longitude; float colatitude; float fiber_phase; float fiber_phase_valid; float stereographic_radius; float base_radius;};
MakerTopology_hopf_fibration_coordinate_field_3d maker_hopf_fibration_coordinate_field_3d(vec3 position,vec3 center,float scale,float phase_offset){
vec3 x=clamp((position-center)*scale,vec3(-1e6),vec3(1e6));float r2=dot(x,x),den=1.+r2;vec2 a=2.*x.xy/den,b=vec2(2.*x.z,r2-1.)/den;vec3 h=vec3(2.*dot(a,b),2.*(a.y*b.x-a.x*b.y),dot(a,a)-dot(b,b));float lon=length(h.xy)>1e-8?atan(h.y,h.x):0.;float valid=step(1e-6,length(a));float phase=valid>.5?atan(a.y,a.x)+phase_offset:0.;return MakerTopology_hopf_fibration_coordinate_field_3d(h,lon,acos(clamp(h.z,-1.,1.)),phase,valid,sqrt(r2),length(h));
}
vec3 maker_angular_waves(vec3 direction,float time,float frequency,vec3 a,vec3 b,vec3 c,vec3 d){
 vec3 ray=normalize(direction);
 float angle=atan(ray.x,ray.z)*frequency;
 float k=clamp(ray.y*0.5+0.5,0.0,1.0);
 float mask=1.0-smoothstep(0.5,0.8,k);
 float w1=sin(angle*2.0+time)*sin(angle*10.0+time)*sin(angle*4.0);
 float w2=sin(angle*10.0+time+10.0)*sin(angle*2.0+time+10.0)*sin(angle*6.0+10.0);
 float w3=sin(angle*5.0+time+20.0)*sin(angle*3.0+time+30.0)*sin(angle*8.0+20.0);
 float w4=sin(angle*3.0+time+30.0)*sin(angle*5.0+time+20.0)*sin(angle*10.0+30.0);
 return max(vec3(0.0),vec3(1.0-k)+mask*(w1*a+w2*b+w3*c+w4*d));
}
struct MakerLdini_surface_mapping_3d {vec3 point;vec3 normal;float area_scale;float validity;};
vec3 maker_l_dini_surface_mapping_3d_point(vec2 p,float size,float turns,float pitch){float u=p.x*6.2831853*turns;float v=clamp(.8+p.y*1.4,.05,1.55);return size*vec3(cos(u)*sin(v),sin(u)*sin(v),cos(v)+log(tan(v*.5))+pitch*u);}
MakerLdini_surface_mapping_3d maker_l_dini_surface_mapping_3d(vec2 position,float size,float turns,float pitch){
 if(any(isnan(position))||any(isinf(position)))return MakerLdini_surface_mapping_3d(vec3(0),vec3(0),0.,0.);
 vec2 p=clamp(position,vec2(-8),vec2(8));float h=.001;
 vec3 q=maker_l_dini_surface_mapping_3d_point(p,size,turns,pitch);vec3 a=(maker_l_dini_surface_mapping_3d_point(p+vec2(h,0),size,turns,pitch)-maker_l_dini_surface_mapping_3d_point(p-vec2(h,0),size,turns,pitch))/(2.*h);vec3 b=(maker_l_dini_surface_mapping_3d_point(p+vec2(0,h),size,turns,pitch)-maker_l_dini_surface_mapping_3d_point(p-vec2(0,h),size,turns,pitch))/(2.*h);vec3 n=cross(a,b);float m=length(n);return MakerLdini_surface_mapping_3d(q,m>1e-7?n/m:vec3(0),m,step(1e-7,m));
}

struct MakerB321PolygonalRevolutionCoordinates3D {vec2 cross_section_coordinates;vec3 transformed_position;float polygonal_radius;float circular_radius;float angular_coordinate;float sector_index;};
MakerB321PolygonalRevolutionCoordinates3D maker_b321_polygonal_revolution_coordinates_3d(vec3 position,vec3 center,float time_offset,float scale_multiplier,float polygon_sides,float major_radius,float orientation,float circular_blend,float cross_section_twist,float twist_animation_speed,float rotation_axis,float tm){
vec3 q=(position-center)*max(0.,scale_multiplier);if(rotation_axis<.5)q=q.yzx;else if(rotation_axis<1.5)q=q.zxy;float r=length(q.xy);float a=r>1e-8?atan(q.y,q.x):0.;float n=clamp(round(polygon_sides),3.,32.);float period=6.283185307/n;float angle=mod(a-radians(orientation),6.283185307);float idx=floor((angle+.5*period)/period);float delta=angle-idx*period;float rp=r*cos(delta);vec2 v=vec2(mix(rp,r,circular_blend)-major_radius,q.z);float t=cross_section_twist*a+twist_animation_speed*(tm+time_offset);v=mat2(cos(t),sin(t),-sin(t),cos(t))*v;return MakerB321PolygonalRevolutionCoordinates3D(v,vec3(v,a),rp,r,a,mod(idx,n));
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
  vec2 v185_p0=maker_b321_polygonal_revolution_coordinates_3d(vec3(maker_uv,0.0),vec3(0),0.0,1.0,u_n185_polygon_sides,u_n185_major_radius,u_n185_orientation,u_n185_circular_blend,u_n185_cross_section_twist,u_n185_twist_animation_speed,u_n185_rotation_axis,u_time).cross_section_coordinates;
  vec3 v150_p0=maker_l_dini_surface_mapping_3d(v185_p0,u_n150_size,u_n150_turns,u_n150_pitch).point;
  vec3 v73_p0=maker_hopf_fibration_coordinate_field_3d(vec3(maker_uv-vec2(0.5),0.0),v150_p0,u_n73_scale,u_n73_phase_offset).base_direction;
  vec3 v135_p0=maker_angular_waves(v73_p0,u_time*u_n135_speed,u_n135_scale,u_n135_color_a,u_n135_color_b,u_n135_color_c,u_n135_color_d);
  fragColor=vec4(clamp(v135_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
