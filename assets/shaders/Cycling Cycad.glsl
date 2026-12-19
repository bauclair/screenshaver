#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Animated Polygon Sector Mask — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Complex Arithmetic Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Gerstner Wave Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Affine Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Ring-Indexed Angular Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":6,"module_id":"screenshaver.geometry.animated_polygon_sector_mask","name":"Animated Polygon Sector Mask"},{"id":9,"module_id":"screenshaver.coordinates.complex_arithmetic_transformation_2d","name":"Complex Arithmetic Transformation 2D"},{"id":18,"module_id":"screenshaver.fields.gerstner_wave_surface_mapping_3d","name":"Gerstner Wave Surface Mapping 3D"},{"id":75,"module_id":"screenshaver.coordinates.radially_modulated_affine_warp_2d","name":"Radially Modulated Affine Warp 2D"},{"id":79,"module_id":"screenshaver.coordinates.ring_indexed_angular_coordinates_2d","name":"Ring-Indexed Angular Coordinates 2D"}],"connections":[{"from":{"node":6,"id":"sector_uv","name":"Sector Coordinates","ty":"vec2"},"to":{"node":75,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":9,"id":"transformed","name":"Transformed","ty":"vec2"},"to":{"node":79,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":18,"id":"point","name":"Point","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":75,"id":"local_shear","name":"Local Shear","ty":"vec2"},"to":{"node":9,"id":"primary","name":"Primary","ty":"vec2"}},{"from":{"node":79,"id":"transformed_coordinates","name":"Transformed Coordinates","ty":"vec2"},"to":{"node":18,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n6_sectors = 1.2e1;
const float u_n6_radius = 7e-1;
const float u_n6_opening = 7.5e-1;
const float u_n6_pulse = 2e-1;
const float u_n6_speed = 1e0;
const float u_n6_rotation = 0e0;
const float u_n6_feather = 8e-3;
const float u_n9_exponent = 2e0;
const float u_n9_denominator_floor = 1e-4;
const float u_n9_maximum_magnitude = 1e2;
const float u_n9_operation = 0e0;
const float u_n18_wavelength = 5e-1;
const float u_n18_amplitude = 5e-2;
const float u_n18_direction = 4e-1;
const float u_n18_phase = 0e0;
const float u_n18_speed = 5.568513e-1;
const float u_n18_steepness = 7e-1;
const float u_n75_inner_scale_x = 3e-1;
const float u_n75_inner_scale_y = 1e0;
const float u_n75_outer_scale_x = 1e0;
const float u_n75_outer_scale_y = 1e0;
const float u_n75_horizontal_shear = 5e-1;
const float u_n75_vertical_shear = 0e0;
const float u_n75_influence_radius = 5e-1;
const float u_n75_falloff_exponent = 2e0;
const float u_n75_orientation = 0e0;
const float u_n75_animation_speed = 0e0;
const float u_n75_falloff_profile = 0e0;
const float u_n75_warp_strength = 1e0;
const float u_n79_spacing = 2e-1;
const float u_n79_inner_radius = 0e0;
const float u_n79_speed = 2e-1;
const float u_n79_speed_variation = 5e-1;
const float u_n79_phase_variation = 1e0;
const float u_n79_extent = 7.5e-1;
const float u_n79_seed = 1e0;
const float u_n79_index_selection = 0e0;
const float u_n79_angular_reflection = 0e0;
const float u_n79_angular_progression = 0e0;
const float u_n79_extent_modulation = 0e0;
const float u_n79_extent_frequency = 1e0;
const float u_n79_extent_phase_progression = 0e0;
const float u_n79_angular_softness = 0e0;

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
struct MakerB402ComplexArithmeticTransformation2D {vec2 transformed;float real_component;float imaginary_component;float magnitude;float argument;float validity;};
MakerB402ComplexArithmeticTransformation2D maker_b402_complex_arithmetic_transformation_2d(vec2 primary,vec2 secondary,float exponent_multiplier,float exponent,float denominator_floor,float maximum_magnitude,float operation){
vec2 z=clamp(primary,-1e6,1e6),w=clamp(secondary,-1e6,1e6),q=z;float r=length(z),a=r>1e-12?atan(z.y,z.x):0.,valid=1.;int op=int(round(operation));if(op==0)q=z+w;else if(op==1)q=z-w;else if(op==2)q=vec2(z.x*w.x-z.y*w.y,z.x*w.y+z.y*w.x);else if(op==3){valid=step(denominator_floor,length(w));q=vec2(dot(z,w),z.y*w.x-z.x*w.y)/max(dot(w,w),denominator_floor*denominator_floor);}else if(op==4){valid=step(denominator_floor,r);q=vec2(z.x,-z.y)/max(dot(z,z),denominator_floor*denominator_floor);}else if(op==5)q=vec2(z.x,-z.y);else if(op==6){float p=clamp(exponent*exponent_multiplier,-16.,16.);valid=float(r>=denominator_floor||p>0.);q=(r==0.&&p>0.)?vec2(0.):exp(clamp(p*log(max(r,denominator_floor)),-40.,40.))*vec2(cos(p*a),sin(p*a));}else if(op==7)q=exp(clamp(z.x,-40.,40.))*vec2(cos(z.y),sin(z.y));else if(op==8){valid=step(denominator_floor,r);q=vec2(log(max(r,denominator_floor)),a);}else {float y=clamp(z.y,-40.,40.);q=op==9?vec2(sin(z.x)*cosh(y),cos(z.x)*sinh(y)):vec2(cos(z.x)*cosh(y),-sin(z.x)*sinh(y));}q*=min(1.,maximum_magnitude/max(length(q),1e-12));return MakerB402ComplexArithmeticTransformation2D(q,q.x,q.y,length(q),length(q)>1e-12?atan(q.y,q.x):0.,valid);
}

struct MakerV_gerstner_wave_surface_mapping_3d {vec3 point;vec3 normal;float height;float area_scale;};
MakerV_gerstner_wave_surface_mapping_3d maker_v_gerstner_wave_surface_mapping_3d(vec2 position,float wavelength,float amplitude,float direction,float phase,float speed,float steepness){
vec2 d=vec2(cos(direction),sin(direction));float k=6.2831853/wavelength;float a=min(amplitude,.95/k);float q=k*dot(position,d)-sqrt(9.81*k)*speed*u_time+phase;float h=a*sin(q);vec2 p=position+steepness*a*d*cos(q);vec2 dx=vec2(1,0)-steepness*a*k*d*d.x*sin(q),dy=vec2(0,1)-steepness*a*k*d*d.y*sin(q);vec3 tx=vec3(dx.x,a*k*d.x*cos(q),dx.y),ty=vec3(dy.x,a*k*d.y*cos(q),dy.y);vec3 n=cross(ty,tx);float m=length(n);return MakerV_gerstner_wave_surface_mapping_3d(vec3(p.x,h,p.y),n/max(m,1e-6),h,m);
}
struct MakerB362RadiallyModulatedAffineWarp2D {vec2 warped_coordinates;vec2 displacement;float radial_distance;float modulation_factor;vec2 local_scale;vec2 local_shear;};
MakerB362RadiallyModulatedAffineWarp2D maker_b362_radially_modulated_affine_warp_2d(vec2 position,vec2 center,float time_offset,float strength_multiplier,float inner_scale_x,float inner_scale_y,float outer_scale_x,float outer_scale_y,float horizontal_shear,float vertical_shear,float influence_radius,float falloff_exponent,float orientation,float animation_speed,float falloff_profile,float warp_strength,float tm){
vec2 p=position-center;float r=length(p),x=pow(min(r/influence_radius,1e4),falloff_exponent),m=falloff_profile<.5?1./(1.+x):(falloff_profile<1.5?exp(-x):1.-smoothstep(0.,1.,x)),a=radians(orientation)+(tm+time_offset)*animation_speed;mat2 rot=mat2(cos(a),sin(a),-sin(a),cos(a));vec2 q=transpose(rot)*p,sc=mix(vec2(outer_scale_x,outer_scale_y),vec2(inner_scale_x,inner_scale_y),m),sh=m*vec2(horizontal_shear,vertical_shear);vec2 v=rot*(q*sc+sh*q.yx),d=(v-p)*warp_strength*strength_multiplier;return MakerB362RadiallyModulatedAffineWarp2D(position+d,d,r,m,sc,sh);
}
vec4 maker_ria(vec2 p,vec2 c,float t,float spacing,float inner,float speed,float sv,float pv,float extent,float seed,float idx,float mir,float prog,float em,float ef,float ep,float soft){vec2 q=p-c;float r=length(q),z=(r-inner)/spacing,i=idx>.5?floor(z+.5):floor(z);float h=fract(sin(i*127.1+seed*.13)*43758.5453),j=fract(sin(i*91.7+seed*.23)*19341.13);float a=fract((r>1e-8?atan(q.y,q.x)/6.2831853:0.0)+(u_time+t)*speed*(1.0+sv*(2.0*h-1.0))+pv*j+i*prog/6.2831853);if(mir>.5)a=2.*min(a,1.-a);float ex=clamp(extent+em*sin((u_time+t)*ef*6.2831853+i*ep),0.,1.);float mask=soft>0.?1.-smoothstep(ex,ex+soft,a):1.-step(ex,a);return vec4(a,i,(z-i)*spacing,step(0.0,z)*mask);}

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
  vec2 v6_p1=maker_polygon_iris(maker_uv,u_n6_sectors,u_n6_radius,u_n6_opening,u_n6_pulse,u_n6_speed,u_n6_rotation,u_n6_feather).yz;
  vec2 v75_p5=maker_b362_radially_modulated_affine_warp_2d(v6_p1,vec2(0.0),0.0,1.0,u_n75_inner_scale_x,u_n75_inner_scale_y,u_n75_outer_scale_x,u_n75_outer_scale_y,u_n75_horizontal_shear,u_n75_vertical_shear,u_n75_influence_radius,u_n75_falloff_exponent,u_n75_orientation,u_n75_animation_speed,u_n75_falloff_profile,u_n75_warp_strength,u_time).local_shear;
  vec2 v9_p0=maker_b402_complex_arithmetic_transformation_2d(v75_p5,vec2(1.,0.),1.0,u_n9_exponent,u_n9_denominator_floor,u_n9_maximum_magnitude,u_n9_operation).transformed;
  vec2 v79_p0=vec2(maker_ria(maker_uv,v9_p0,0.0,u_n79_spacing,u_n79_inner_radius,u_n79_speed,u_n79_speed_variation,u_n79_phase_variation,u_n79_extent,u_n79_seed,u_n79_index_selection,u_n79_angular_reflection,u_n79_angular_progression,u_n79_extent_modulation,u_n79_extent_frequency,u_n79_extent_phase_progression,u_n79_angular_softness).x,maker_ria(maker_uv,v9_p0,0.0,u_n79_spacing,u_n79_inner_radius,u_n79_speed,u_n79_speed_variation,u_n79_phase_variation,u_n79_extent,u_n79_seed,u_n79_index_selection,u_n79_angular_reflection,u_n79_angular_progression,u_n79_extent_modulation,u_n79_extent_frequency,u_n79_extent_phase_progression,u_n79_angular_softness).z);
  vec3 v18_p0=maker_v_gerstner_wave_surface_mapping_3d(v79_p0,u_n18_wavelength,u_n18_amplitude,u_n18_direction,u_n18_phase,u_n18_speed,u_n18_steepness).point;
  fragColor=vec4(clamp(v18_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
