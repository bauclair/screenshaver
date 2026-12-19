#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cross-Product Trigonometric Warp 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Aeolian Ripple Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":69,"module_id":"screenshaver.coordinates.deep_fbm_domain_warp","name":"Deep FBM Domain Warp"},{"id":80,"module_id":"screenshaver.coordinates.cross_product_trigonometric_warp_3d","name":"Cross-Product Trigonometric Warp 3D"},{"id":94,"module_id":"screenshaver.fields.aeolian_ripple_field_2d","name":"Aeolian Ripple Field 2D"},{"id":103,"module_id":"screenshaver.geometry.height_field_normal_2d","name":"Height Field Normal 2D"}],"connections":[{"from":{"node":69,"id":"position","name":"Position","ty":"vec2"},"to":{"node":94,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":80,"id":"warped_coordinates","name":"Warped Coordinates","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":94,"id":"callable_field","name":"Field 2D","ty":"field2d"},"to":{"node":103,"id":"field","name":"Height Field 2D","ty":"field2d"},"callable_output_id":"height"},{"from":{"node":103,"id":"gradient_magnitude","name":"Gradient Magnitude","ty":"float"},"to":{"node":80,"id":"strength_multiplier","name":"Strength Multiplier","ty":"float"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n69_strength = 1.5e0;
const float u_n69_speed = 3e-1;
const float u_n69_octaves = 4e0;
const float u_n80_first_frequency = 1e0;
const float u_n80_second_frequency = 1.5e0;
const float u_n80_warp_strength = 2.5e-1;
const float u_n80_first_animation_speed = 5e-1;
const float u_n80_second_animation_speed = -3e-1;
const float u_n80_iterations = 1e0;
const float u_n80_iteration_decay = 8e-1;
const float u_n80_vector_arrangement = 0e0;
const float u_n80_wave_profile = 0e0;
const float u_n94_frequency = 1.8e1;
const float u_n94_direction = 0e0;
const float u_n94_asymmetry = 7e-1;
const float u_n94_crest_warp = 3e-1;
const float u_n94_secondary = 2e-1;
const float u_n94_phase = 0e0;
const float u_n103_epsilon = 5e-3;
const float u_n103_strength = 1e0;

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
uint maker_fbm_mixbits(uint v){
  v^=v>>16;
  v*=0x7feb352du;
  v^=v>>15;
  v*=0x846ca68bu;
  return v^(v>>16);
}
float maker_fbm_cell(ivec2 cell){
  uint h=maker_fbm_mixbits(uint(cell.x)*0x9e3779b9u ^ uint(cell.y)*0x85ebca6bu);
  return float(h & 0x00ffffffu)/16777215.0;
}
float maker_fbm_value(vec2 p){
  ivec2 cell=ivec2(floor(p));
  vec2 f=fract(p);
  vec2 w=f*f*(3.0-2.0*f);
  float bottom=mix(maker_fbm_cell(cell),maker_fbm_cell(cell+ivec2(1,0)),w.x);
  float top=mix(maker_fbm_cell(cell+ivec2(0,1)),maker_fbm_cell(cell+ivec2(1,1)),w.x);
  return mix(bottom,top,w.y);
}
float maker_warp_fbm(vec2 p,int steps){
  float amp=1.0,sum=0.0,norm=0.0;
  for(int k=0;k<8;k++){
    if(k>=steps)break;
    sum+=amp*maker_fbm_value(p);
    norm+=amp;
    p=p*2.0+vec2(7.0,-3.0);
    amp*=0.55;
  }
  return sum/max(norm,0.0001);
}
vec2 maker_warp_pair(vec2 p,int steps,float t){
  return vec2(maker_warp_fbm(p+vec2(13.0,2.0)+t*vec2(0.2,-0.1),steps),
              maker_warp_fbm(p+vec2(-4.0,17.0)+t*vec2(-0.13,0.19),steps))-0.5;
}
vec2 maker_warp_independent(vec2 p,float speed,float strength,float oct){
  int steps=int(clamp(floor(oct+0.5),1.0,8.0));
  float t=u_time*speed;
  vec2 first=maker_warp_pair(p,steps,t);
  return p+strength*(first+0.5*maker_warp_pair(p+strength*first,steps,t+1.0));
}
struct MakerB354CrossProductTrigonometricWarp3D {vec3 warped_coordinates;vec3 displacement;float displacement_magnitude;vec3 first_vector;vec3 second_vector;};
MakerB354CrossProductTrigonometricWarp3D maker_b354_cross_product_trigonometric_warp_3d(vec3 position,float time_offset,float strength_multiplier,float first_frequency,float second_frequency,float warp_strength,float first_animation_speed,float second_animation_speed,float iterations,float iteration_decay,float vector_arrangement,float wave_profile,float tm){
vec3 p=position,a=vec3(0.),b=a;float t=tm+time_offset,w=warp_strength*strength_multiplier;int n=int(clamp(round(iterations),1.,8.));for(int j=0;j<8;j++){if(j>=n)break;vec3 x=p*first_frequency+first_animation_speed*t,y=(vector_arrangement<.5?p.yzx:(vector_arrangement<1.5?p:p.zyx))*second_frequency+second_animation_speed*t;a=sin(x);b=cos(y);if(wave_profile>.5){if(wave_profile<1.5){a=asin(clamp(a,-1.,1.))*.63661977;b=asin(clamp(b,-1.,1.))*.63661977;}else{a=a/(1.+abs(a));b=b/(1.+abs(b));}}p+=w*cross(a,b);w*=iteration_decay;}return MakerB354CrossProductTrigonometricWarp3D(p,p-position,length(p-position),a,b);
}

struct MakerT_aeolian_ripple_field_2d {float height;float crest_mask;float lee_mask;float ripple_phase;};
MakerT_aeolian_ripple_field_2d maker_t_aeolian_ripple_field_2d(vec2 position,float frequency,float direction,float asymmetry,float crest_warp,float secondary,float phase){
vec2 a=vec2(cos(direction),sin(direction));float u=dot(position,a),v=dot(position,vec2(-a.y,a.x));float q=u*frequency+crest_warp*sin(v*frequency*.35)+phase;float f=fract(q/6.2831853);float h=f<asymmetry?f/asymmetry:(1.-f)/(1.-asymmetry);h=h*h*(3.-2.*h);h=mix(h,.5+.5*cos(q*3.+sin(v*frequency)),secondary);return MakerT_aeolian_ripple_field_2d(h,1.-smoothstep(.02,.15,abs(f-asymmetry)),step(asymmetry,f),f);
}
vec2 maker_callable_69_0(vec3 maker_position);
float maker_callable_94_0(vec3 maker_position);
float maker_field2d_94_4(vec2 p);
vec2 maker_callable_69_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_warp_independent((maker_position).xy,u_n69_speed,u_n69_strength,u_n69_octaves);}
float maker_callable_94_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_t_aeolian_ripple_field_2d(maker_callable_69_0(maker_position),u_n94_frequency,u_n94_direction,u_n94_asymmetry,u_n94_crest_warp,u_n94_secondary,u_n94_phase).height;}
float maker_field2d_94_4(vec2 p){return maker_callable_94_0(vec3(p,0.0));}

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
  float v103_p2=length(vec2((maker_field2d_94_4(maker_uv+vec2(u_n103_epsilon,0.0))-maker_field2d_94_4(maker_uv-vec2(u_n103_epsilon,0.0)))/(2.0*max(u_n103_epsilon,0.00001)),(maker_field2d_94_4(maker_uv+vec2(0.0,u_n103_epsilon))-maker_field2d_94_4(maker_uv-vec2(0.0,u_n103_epsilon)))/(2.0*max(u_n103_epsilon,0.00001))));
  vec3 v80_p0=maker_b354_cross_product_trigonometric_warp_3d(vec3(maker_uv,0.0),0.0,v103_p2,u_n80_first_frequency,u_n80_second_frequency,u_n80_warp_strength,u_n80_first_animation_speed,u_n80_second_animation_speed,u_n80_iterations,u_n80_iteration_decay,u_n80_vector_arrangement,u_n80_wave_profile,u_time).warped_coordinates;
  fragColor=vec4(clamp(v80_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
