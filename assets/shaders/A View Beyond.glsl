#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Joukowski Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Generalized 4D Hyperspherical Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hexagonal Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Complex Domain Coloring — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":51,"module_id":"screenshaver.coordinates.joukowski_coordinate_transformation_2d","name":"Joukowski Coordinate Transformation 2D"},{"id":53,"module_id":"screenshaver.fields.generalized_hyperspherical_projection_4d","name":"Generalized 4D Hyperspherical Projection"},{"id":85,"module_id":"screenshaver.coordinates.hexagonal_grid_coordinates_2d","name":"Hexagonal Grid Coordinates 2D"},{"id":87,"module_id":"screenshaver.color.complex_domain_coloring","name":"Complex Domain Coloring"}],"connections":[{"from":{"node":51,"id":"transformed","name":"Transformed","ty":"vec2"},"to":{"node":87,"id":"complex_value","name":"Complex Value","ty":"vec2"}},{"from":{"node":53,"id":"projection_scale","name":"Projection Scale","ty":"float"},"to":{"node":85,"id":"frequency_multiplier","name":"Frequency Multiplier","ty":"float"}},{"from":{"node":85,"id":"local","name":"Local Position","ty":"vec2"},"to":{"node":51,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":85,"id":"center","name":"Cell Center","ty":"vec2"},"to":{"node":51,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":87,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n51_scale = 1e0;
const float u_n51_radius = 2e-1;
const float u_n53_radius = 1e0;
const float u_n53_rotation_xw = 0e0;
const float u_n53_rotation_yw = 0e0;
const float u_n53_rotation_zw = 0e0;
const float u_n53_speed = 2e-1;
const float u_n53_projection_mode = 1e0;
const float u_n53_pole_margin = 2e-2;
const float u_n85_radius = 2e-1;
const float u_n87_hue_offset = 0e0;
const float u_n87_saturation = 8.5e-1;
const float u_n87_brightness = 1e0;
const float u_n87_magnitude_scale = 1e0;
const float u_n87_radial_frequency = 1e0;
const float u_n87_angular_frequency = 1.2e1;
const float u_n87_contour_strength = 4.5e-1;
const float u_n87_contour_width = 8e-2;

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
struct MakerJ_joukowski_coordinate_transformation_2d {vec2 transformed; vec2 derivative; float local_scale; float valid;};
MakerJ_joukowski_coordinate_transformation_2d maker_joukowski_coordinate_transformation_2d(vec2 position,vec2 center,float scale,float radius){
vec2 z=(position-center)*scale;float d=dot(z,z),a=radius*radius;if(any(isnan(z))||any(isinf(z))||d>1e12)return MakerJ_joukowski_coordinate_transformation_2d(vec2(0.),vec2(0.),0.,0.);if(a==0.)return MakerJ_joukowski_coordinate_transformation_2d(z,vec2(scale,0.),scale,1.);if(d<1e-12)return MakerJ_joukowski_coordinate_transformation_2d(vec2(0.),vec2(0.),0.,0.);vec2 inv=vec2(z.x,-z.y)/d;vec2 deriv=scale*(vec2(1.,0.)-a*vec2(inv.x*inv.x-inv.y*inv.y,2.*inv.x*inv.y));return MakerJ_joukowski_coordinate_transformation_2d(z+a*inv,deriv,length(deriv),1.);
}
struct MakerAB_generalized_hyperspherical_projection_4d{vec3 projected;float fourth;float projection_scale;float validity;};
MakerAB_generalized_hyperspherical_projection_4d maker_ab_generalized_hyperspherical_projection_4d(vec3 position,float fourth_coordinate,float time,float radius,float rotation_xw,float rotation_yw,float rotation_zw,float speed,float projection_mode,float pole_margin){
vec4 q=vec4(position,fourth_coordinate);float l=length(q);if(l<1e-6)return MakerAB_generalized_hyperspherical_projection_4d(vec3(0.),0.,0.,0.);q/=l;
float a=radians(rotation_xw)+time*speed,c=cos(a),s=sin(a);q.xw=mat2(c,s,-s,c)*q.xw;
a=radians(rotation_yw);c=cos(a);s=sin(a);q.yw=mat2(c,s,-s,c)*q.yw;
a=radians(rotation_zw);c=cos(a);s=sin(a);q.zw=mat2(c,s,-s,c)*q.zw;
float d=projection_mode<.5?1.:1.-q.w;if(d<pole_margin)return MakerAB_generalized_hyperspherical_projection_4d(vec3(0.),q.w,0.,0.);float f=radius/d;return MakerAB_generalized_hyperspherical_projection_4d(q.xyz*f,q.w,f,1.);
}
vec2 maker_hex_axial_cell(vec2 p,float radius){
 float s=max(abs(radius),0.0001);
 vec2 a=vec2((0.5773502691896258*p.x-0.3333333333333333*p.y)/s,0.6666666666666666*p.y/s);
 vec3 c=vec3(a.x,-a.x-a.y,a.y);
 vec3 rounded=floor(c+0.5);
 vec3 err=abs(rounded-c);
 if(err.x>err.y && err.x>err.z)rounded.x=-rounded.y-rounded.z;
 else if(err.y>err.z)rounded.y=-rounded.x-rounded.z;
 else rounded.z=-rounded.x-rounded.y;
 return vec2(rounded.x,rounded.z);
}
vec2 maker_hex_center(vec2 cell,float radius){
 float s=max(abs(radius),0.0001);
 return s*vec2(1.7320508075688772*(cell.x+0.5*cell.y),1.5*cell.y);
}
vec3 maker_hex_continuous_cube(vec2 p,float radius){
 float scale=max(abs(radius),0.0001);
 float q=(p.x/sqrt(3.0)-p.y/3.0)/scale;
 float r=(2.0*p.y/3.0)/scale;
 return vec3(q,r,-q-r);
}
float maker_hex_effective_radius(float radius,float frequency){
 return max(max(abs(radius),0.0001)/max(frequency,1e-20),0.0001);
}
vec2 maker_hex_modulated_cell(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 return maker_hex_axial_cell(p,maker_hex_effective_radius(radius,frequency));
}
vec2 maker_hex_modulated_center(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 float r=maker_hex_effective_radius(radius,frequency);
 return maker_hex_center(maker_hex_axial_cell(p,r),r);
}
vec3 maker_hex_modulated_cube(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec3(0.0);
 return maker_hex_continuous_cube(p,maker_hex_effective_radius(radius,frequency));
}
struct MakerDomainResult {vec3 color;float phase;float magnitude;float radial_contour;float angular_contour;float phase_valid;};
MakerDomainResult maker_complex_domain_coloring(vec2 complex_value,float hue_offset,float saturation,float brightness,float magnitude_scale,float radial_frequency,float angular_frequency,float contour_strength,float contour_width){
if(any(isnan(complex_value))||any(isinf(complex_value)))return MakerDomainResult(vec3(0.),0.,0.,0.,0.,0.);vec2 z=clamp(complex_value,vec2(-1e15),vec2(1e15));float mag=length(z),valid=step(1e-8,mag),phase=valid>.5?atan(z.y,z.x):0.;float h=fract(phase/6.28318530718+hue_offset);float r=mag*magnitude_scale;float rv=fract(log2(max(r,1e-8))*radial_frequency),av=fract(phase/6.28318530718*angular_frequency);float rc=radial_frequency>0.&&valid>.5?1.-smoothstep(0.,contour_width,min(rv,1.-rv)):0.;float ac=angular_frequency>0.&&valid>.5?1.-smoothstep(0.,contour_width,min(av,1.-av)):0.;vec3 rgb=clamp(abs(fract(h+vec3(0.,2./3.,1./3.))*6.-3.)-1.,0.,1.);float v=brightness*(r/(1.+r))*(1.-contour_strength*max(rc,ac));return MakerDomainResult(mix(vec3(1.),rgb,saturation)*v,phase,mag,rc,ac,valid);}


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
  float v53_p2=maker_ab_generalized_hyperspherical_projection_4d(vec3(maker_uv-vec2(0.5),0.5),0.5,u_time,u_n53_radius,u_n53_rotation_xw,u_n53_rotation_yw,u_n53_rotation_zw,u_n53_speed,u_n53_projection_mode,u_n53_pole_margin).projection_scale;
  vec2 v85_p0=(maker_uv-maker_hex_modulated_center(maker_uv,u_n85_radius,v53_p2));
  vec2 v85_p2=maker_hex_modulated_center(maker_uv,u_n85_radius,v53_p2);
  vec2 v51_p0=maker_joukowski_coordinate_transformation_2d(v85_p0,v85_p2,u_n51_scale,u_n51_radius).transformed;
  vec3 v87_p0=maker_complex_domain_coloring(v51_p0,u_n87_hue_offset,u_n87_saturation,u_n87_brightness,u_n87_magnitude_scale,u_n87_radial_frequency,u_n87_angular_frequency,u_n87_contour_strength,u_n87_contour_width).color;
  fragColor=vec4(clamp(v87_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
