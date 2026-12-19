#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hopf Fibration Coordinate Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Soft Interference Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Component-Based Color Blend — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Toroidal Helical Coordinate Warp 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Ray Intersection 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hyperbolic Translation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":21,"module_id":"screenshaver.coordinates.hopf_fibration_coordinate_field_3d","name":"Hopf Fibration Coordinate Field 3D"},{"id":37,"module_id":"screenshaver.fields.soft_interference_field","name":"Soft Interference Field"},{"id":49,"module_id":"screenshaver.compositing.component_based_color_blend","name":"Component-Based Color Blend"},{"id":62,"module_id":"screenshaver.coordinates.toroidal_helical_coordinate_warp_3d","name":"Toroidal Helical Coordinate Warp 3D"},{"id":66,"module_id":"screenshaver.geometry.height_field_ray_intersection_3d","name":"Height Field Ray Intersection 3D"},{"id":99,"module_id":"screenshaver.coordinates.hyperbolic_translation_3d","name":"Hyperbolic Translation 3D"}],"connections":[{"from":{"node":21,"id":"base_radius","name":"Base Radius","ty":"float"},"to":{"node":99,"id":"time_offset","name":"Time Offset","ty":"float"}},{"from":{"node":37,"id":"callable_field","name":"Field 2D","ty":"field2d"},"to":{"node":66,"id":"height_field","name":"Height Field 2D","ty":"field2d"},"callable_output_id":"field"},{"from":{"node":49,"id":"color","name":"Color","ty":"vec3"},"to":{"node":21,"id":"center","name":"Center","ty":"vec3"}},{"from":{"node":62,"id":"displacement","name":"Displacement","ty":"vec3"},"to":{"node":99,"id":"direction","name":"Direction","ty":"vec3"}},{"from":{"node":66,"id":"normal","name":"Surface Normal","ty":"vec3"},"to":{"node":62,"id":"center","name":"Center","ty":"vec3"}},{"from":{"node":99,"id":"transformed_coordinates","name":"Transformed Coordinates","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n21_scale = 1e0;
const float u_n21_phase_offset = 0e0;
const float u_n37_frequency = 1e0;
const float u_n37_distortion = 2.2e-1;
const float u_n37_speed = 1e0;
const float u_n37_phase = 0e0;
const float u_n49_luminance_mix = 0e0;
const float u_n49_hue_mix = 1e0;
const float u_n49_chroma_mix = 5e-1;
const float u_n62_major_radius = 1e0;
const float u_n62_helical_twist_count = 2e0;
const float u_n62_twist_phase = 0e0;
const float u_n62_twist_animation_speed = 5e-1;
const float u_n62_major_angular_flow_speed = 2e-1;
const float u_n62_cross_section_scale = 1e0;
const float u_n62_radial_pulse_amplitude = 0e0;
const float u_n62_radial_pulse_frequency = 1e0;
const float u_n62_radial_pulse_speed = 5e-1;
const float u_n62_warp_strength = 1e0;
const float u_n62_toroidal_axis = 0e0;
const float u_n66_height_bound = 1.5e0;
const float u_n66_max_distance = 1.6e1;
const float u_n66_samples = 3.2e1;
const float u_n66_normal_step = 8e-3;
const float u_n99_input_model = 0e0;
const float u_n99_curvature_radius = 1e0;
const float u_n99_boundary_margin = 1e-3;
const float u_n99_translation_distance = 5e-1;
const float u_n99_speed = 0e0;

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
struct MakerAI_component_based_color_blend {vec3 color;};
MakerAI_component_based_color_blend maker_ai_component_based_color_blend(vec3 color_a,vec3 color_b,float luminance_mix,float hue_mix,float chroma_mix){vec3 a=color_a,b=color_b;vec3 y=vec3(.299,.587,.114),i=vec3(.596,-.274,-.322),q=vec3(.211,-.523,.312);vec2 u=vec2(dot(a,i),dot(a,q)),v=vec2(dot(b,i),dot(b,q));float h=length(u)>1e-6?atan(u.y,u.x):0.,j=length(v)>1e-6?atan(v.y,v.x):h;h+=hue_mix*mod(j-h+3.14159265,6.2831853)-hue_mix*3.14159265;vec2 c=mix(length(u),length(v),chroma_mix)*vec2(cos(h),sin(h));return MakerAI_component_based_color_blend(vec3(mix(dot(a,y),dot(b,y),luminance_mix))+vec3(.956,-.272,-1.106)*c.x+vec3(.621,-.647,1.703)*c.y);
}
struct MakerB362ToroidalHelicalCoordinateWarp3D {vec3 warped_position;vec2 cross_section_coordinates;vec2 twisted_cross_section;float major_angle;float minor_angle;float tube_radial_distance;float helical_phase;vec3 displacement;};
MakerB362ToroidalHelicalCoordinateWarp3D maker_b362_toroidal_helical_coordinate_warp_3d(vec3 position,vec3 center,float time_offset,float strength_multiplier,float major_radius,float helical_twist_count,float twist_phase,float twist_animation_speed,float major_angular_flow_speed,float cross_section_scale,float radial_pulse_amplitude,float radial_pulse_frequency,float radial_pulse_speed,float warp_strength,float toroidal_axis,float tm){
vec3 p=position-center;if(toroidal_axis>.5)p=toroidal_axis<1.5?p.yzx:p.zxy;float r=length(p.xy),a=r>1e-8?atan(p.y,p.x):0.,t=tm+time_offset;vec2 q=vec2(r-major_radius,p.z);float b=length(q)>1e-8?atan(q.y,q.x):0.,phase=round(helical_twist_count)*a+radians(twist_phase)+t*twist_animation_speed;vec2 v=mat2(cos(phase),sin(phase),-sin(phase),cos(phase))*q*cross_section_scale*(1.+radial_pulse_amplitude*sin(round(radial_pulse_frequency)*a+t*radial_pulse_speed));float ang=a+t*major_angular_flow_speed;vec3 outp=vec3((major_radius+v.x)*vec2(cos(ang),sin(ang)),v.y);if(toroidal_axis>.5)outp=toroidal_axis<1.5?outp.zxy:outp.yzx;vec3 d=(outp+center-position)*clamp(warp_strength*strength_multiplier,0.,1.);return MakerB362ToroidalHelicalCoordinateWarp3D(position+d,q,v,a,b,length(q),phase,d);
}
struct MakerHeightHit { vec3 hit_position; vec2 surface_xy; vec3 normal; float distance; float mask; };

struct MakerB388HyperbolicTranslation3D{vec3 transformed_coordinates;vec3 displacement;float conformal_scale;float origin_distance;float validity;};
MakerB388HyperbolicTranslation3D maker_b388_hyperbolic_translation_3d(vec3 position,vec3 direction,float distance_multiplier,float time_offset,float input_model,float curvature_radius,float boundary_margin,float translation_distance,float speed){float R=max(curvature_radius,.001),lim=1.0-boundary_margin;vec3 x=clamp(position/R,-1e4,1e4);float r=length(x),valid=1.0;vec3 h;float w;if(input_model<1.5){valid=step(r,lim);x*=min(1.0,lim/max(r,1e-8));float q=dot(x,x);if(input_model<.5){w=inversesqrt(max(1.0-q,1e-8));h=x*w;}else{w=(1.0+q)/(1.0-q);h=2.0*x/(1.0-q);}}else{h=x;w=sqrt(1.0+dot(h,h));}vec3 d=length(direction)>1e-8?normalize(direction):vec3(1.0,0.0,0.0);float a=clamp((translation_distance+(u_time+time_offset)*speed)*distance_multiplier/R,-8.0,8.0),s=sinh(a),b=cosh(a),old=w;float along=dot(h,d);h+=d*((b-1.0)*along+s*w);w=sqrt(1.0+dot(h,h));vec3 outp=R*(input_model<.5?h/w:(input_model<1.5?h/(w+1.0):h));return MakerB388HyperbolicTranslation3D(outp,outp-position,(old+1.0)/(w+1.0),R*asinh(length(h)),valid);}
float maker_callable_37_0(vec3 maker_position);
float maker_field2d_37_1(vec2 p);
float maker_callable_37_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_soft_interference_field((maker_position).xy,u_n37_frequency,u_n37_distortion,u_n37_speed,u_n37_phase);}
float maker_field2d_37_1(vec2 p){return maker_callable_37_0(vec3(p,0.0));}
float maker_height_residual_66(vec3 point) {
    return point.z - maker_field2d_37_1(point.xy);
}

MakerHeightHit maker_height_intersection_66(vec3 origin, vec3 direction,
        float height_bound, float max_distance, float samples, float normal_step) {
    float travel = max(max_distance,0.001);
    MakerHeightHit miss = MakerHeightHit(vec3(0),vec2(0),vec3(0,0,1),travel,0.0);
    float direction_length = length(direction);
    if (direction_length < 1e-7) return miss;
    vec3 ray = direction/direction_length;
    float bound = max(height_bound,0.001);
    float near_t = 0.0;
    float far_t = travel;
    if (abs(ray.z) < 1e-7) {
        if (abs(origin.z) > bound) return miss;
    } else {
        vec2 slab = (vec2(-bound,bound)-origin.z)/ray.z;
        near_t = max(0.0,min(slab.x,slab.y));
        far_t = min(travel,max(slab.x,slab.y));
        if (far_t < near_t) return miss;
    }

    int count = int(clamp(round(samples),8.0,32.0));
    float lo = near_t;
    float hi = near_t;
    float a = maker_height_residual_66(origin+ray*lo);
    bool found = abs(a) < 1e-5;
    for (int i=1; i<=count && !found; ++i) {
        hi = mix(near_t,far_t,float(i)/float(count));
        float b = maker_height_residual_66(origin+ray*hi);
        if (abs(b) < 1e-5) {
            lo = hi;
            found = true;
        } else if ((a < 0.0) != (b < 0.0)) {
            found = true;
        } else {
            lo = hi;
            a = b;
        }
    }
    if (!found) return miss;

    for (int i=0; i<6 && hi > lo; ++i) {
        float mid = 0.5*(lo+hi);
        float b = maker_height_residual_66(origin+ray*mid);
        if ((a < 0.0) == (b < 0.0)) {
            lo = mid;
            a = b;
        } else {
            hi = mid;
        }
    }
    float distance = 0.5*(lo+hi);
    vec3 point = origin+ray*distance;
    float dx = max(normal_step,0.0001);
    vec2 x = vec2(dx,0), y = vec2(0,dx);
    float gx = maker_field2d_37_1(point.xy+x)-maker_field2d_37_1(point.xy-x);
    float gy = maker_field2d_37_1(point.xy+y)-maker_field2d_37_1(point.xy-y);
    return MakerHeightHit(point,point.xy,normalize(vec3(-gx,-gy,2.0*dx)),distance,1.0);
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
  MakerHeightHit maker_height_hit_66=maker_height_intersection_66(vec3(0.0,-3.0,2.2),normalize(vec3(maker_uv.x,1.0+0.5*maker_uv.y,maker_uv.y-0.58)),u_n66_height_bound,u_n66_max_distance,u_n66_samples,u_n66_normal_step);
  vec3 v66_p0=maker_height_hit_66.hit_position;
  vec2 v66_p1=maker_height_hit_66.surface_xy;
  vec3 v66_p2=maker_height_hit_66.normal;
  float v66_p3=maker_height_hit_66.distance;
  float v66_p4=maker_height_hit_66.mask;
  vec3 v62_p7=maker_b362_toroidal_helical_coordinate_warp_3d(vec3(maker_uv,0.0),v66_p2,0.0,1.0,u_n62_major_radius,u_n62_helical_twist_count,u_n62_twist_phase,u_n62_twist_animation_speed,u_n62_major_angular_flow_speed,u_n62_cross_section_scale,u_n62_radial_pulse_amplitude,u_n62_radial_pulse_frequency,u_n62_radial_pulse_speed,u_n62_warp_strength,u_n62_toroidal_axis,u_time).displacement;
  vec3 v49_p0=maker_ai_component_based_color_blend(vec3(.15,.4,.8),vec3(.9,.3,.1),u_n49_luminance_mix,u_n49_hue_mix,u_n49_chroma_mix).color;
  float v21_p6=maker_hopf_fibration_coordinate_field_3d(vec3(maker_uv-vec2(0.5),0.0),v49_p0,u_n21_scale,u_n21_phase_offset).base_radius;
  vec3 v99_p0=maker_b388_hyperbolic_translation_3d(vec3(maker_uv,0.0),v62_p7,1.0,v21_p6,u_n99_input_model,u_n99_curvature_radius,u_n99_boundary_margin,u_n99_translation_distance,u_n99_speed).transformed_coordinates;
  fragColor=vec4(clamp(v99_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
