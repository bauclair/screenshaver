#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Adaptive Procedural Ray Traversal — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hyperbolic Tangent RGB Response — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Trigonometric Interference Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Coupled Trigonometric Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Triply Periodic Surface Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":16,"module_id":"screenshaver.fields.adaptive_procedural_ray_traversal","name":"Adaptive Procedural Ray Traversal"},{"id":81,"module_id":"screenshaver.color.hyperbolic_tangent_rgb_response","name":"Hyperbolic Tangent RGB Response"},{"id":94,"module_id":"screenshaver.fields.trigonometric_interference_field_3d","name":"Trigonometric Interference Field 3D"},{"id":97,"module_id":"screenshaver.math.coupled_trigonometric_field_3d","name":"Coupled Trigonometric Field 3D"},{"id":116,"module_id":"screenshaver.geometry.triply_periodic_surface_field_3d","name":"Triply Periodic Surface Field 3D"}],"connections":[{"from":{"node":16,"id":"closest_sample_position","name":"Closest Sample Position","ty":"vec3"},"to":{"node":116,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":81,"id":"response","name":"Response Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":94,"id":"callable_field","name":"Field 3D","ty":"field3d"},"to":{"node":16,"id":"field","name":"Scalar Field","ty":"field3d"},"callable_output_id":"field"},{"from":{"node":97,"id":"components","name":"Component Values","ty":"vec3"},"to":{"node":81,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":116,"id":"negative_mask","name":"Negative Mask","ty":"float"},"to":{"node":81,"id":"gain_multiplier","name":"Gain Multiplier","ty":"float"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n16_max_distance = 1.2e1;
const float u_n16_min_step = 2.5e-2;
const float u_n16_max_step = 2.5e-1;
const float u_n16_response_sharpness = 4e0;
const float u_n16_opacity_gain = 1e0;
const float u_n16_adaptivity = 7.5e-1;
const float u_n16_max_steps = 6.4e1;
const float u_n81_gain = 1e0;
const float u_n81_output_gain = 1e0;
const float u_n81_response_mode = 0e0;
const float u_n81_processing_mode = 0e0;
const float u_n81_blend = 1e0;
const float u_n94_primary_frequency = 1e0;
const float u_n94_secondary_frequency = 1.5e0;
const float u_n94_primary_function = 1e0;
const float u_n94_secondary_function = 0e0;
const float u_n94_rotation_x = 3e1;
const float u_n94_rotation_y = 4.5e1;
const float u_n94_rotation_z = 1.5e1;
const float u_n94_primary_speed = 0e0;
const float u_n94_secondary_speed = 2e-1;
const float u_n94_phase_offset = 0e0;
const float u_n94_coordinate_relationship = 1e0;
const float u_n97_frequency = 4e0;
const float u_n97_coupling = 1e0;
const float u_n97_coupling_frequency = 1e0;
const float u_n97_speed = 0e0;
const float u_n97_phase = -2.2071428e2;
const float u_n97_outer_function = 0e0;
const float u_n97_inner_function = 0e0;
const float u_n97_direction = 0e0;
const float u_n116_family = 0e0;
const float u_n116_frequency = 6e0;
const float u_n116_level = 0e0;
const float u_n116_width = 5e-2;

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
struct MakerHTRGB { vec3 processed; vec3 response; float luminance; };
MakerHTRGB maker_htrgb_eval(vec3 col,float gm,float gain,float og,float mode,float processing,float blend){
 if(any(isnan(col))||any(isinf(col))||isnan(gm)||isinf(gm))return MakerHTRGB(vec3(0),vec3(0),0.0);
 col=clamp(col,vec3(-1e6),vec3(1e6)); float g=gain*clamp(gm,0.0,10.0);
 vec3 weights=vec3(0.2126,0.7152,0.0722); vec3 response;
 if(processing<0.5){response=tanh(col*g);if(mode>=0.5)response*=col;}
 else {float l=dot(abs(col),weights);float r=tanh(l*g);response=col*(mode<0.5?(l>1e-8?r/l:g):r);}
 return MakerHTRGB(mix(col,response*og,blend),response,dot(response,weights));
}
vec3 maker_interference_rx(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(p.x,c*p.y-s*p.z,s*p.y+c*p.z);}
vec3 maker_interference_ry(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(c*p.x+s*p.z,p.y,-s*p.x+c*p.z);}
vec3 maker_interference_rz(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(c*p.x-s*p.y,s*p.x+c*p.y,p.z);}
vec3 maker_interference_components(vec3 p,float t,float fm,float pm,float f1,float f2,float m1,float m2,float rx,float ry,float rz,float s1,float s2,float phase,float relationship){
  vec3 r=radians(vec3(rx,ry,rz));
  vec3 a=p,b=p;
  if(relationship>=0.5){
    vec3 rotated=maker_interference_rz(maker_interference_ry(maker_interference_rx(p,r.x),r.y),r.z);
    if(relationship<1.5) b=rotated;
    else {a=rotated;b=maker_interference_rx(maker_interference_ry(maker_interference_rz(p,-r.z),-r.y),-r.x);}
  }
  vec3 u=a*(f1*fm)+vec3(t*s1),v=b*(f2*fm)+vec3(t*s2+radians(phase)+pm);
  return (m1<0.5?sin(u):cos(u))*(m2<0.5?sin(v):cos(v));
}
float maker_interference_mean(vec3 c){return clamp((c.x+c.y+c.z)/3.0,-1.0,1.0);}
vec3 maker_coupled_trig(vec3 p,float t,float k,float a,float h,float speed,float phase,float outer_mode,float inner_mode,float direction){
 vec3 neighbor=direction<0.5?p.yzx:p.zxy;
 vec3 inner=inner_mode<0.5?sin(h*neighbor):cos(h*neighbor);
 vec3 angle=k*p+a*inner+vec3(radians(phase)+speed*t);
 return outer_mode<0.5?sin(angle):cos(angle);
}
float maker_coupled_trig_mean(vec3 q){return clamp(dot(q,vec3(1.0/3.0)),-1.0,1.0);}


struct MakerShape0 {float residual; float shell; float negative_mask;};
MakerShape0 maker_triply_periodic_surface_field_3d(vec3 position,vec3 center,float family,float frequency,float level,float width){
vec3 q=(position-center)*frequency;vec3 c=cos(q),s=sin(q);float f=c.x+c.y+c.z;if(family>.5&&family<1.5)f=s.x*s.y*s.z+s.x*c.y*c.z+c.x*s.y*c.z+c.x*c.y*s.z;else if(family>1.5&&family<2.5)f=3.*(c.x+c.y+c.z)+4.*c.x*c.y*c.z;else if(family>2.5&&family<3.5)f=2.*(c.x*c.y+c.y*c.z+c.z*c.x)-dot(cos(2.*q),vec3(1.));else if(family>3.5)f=cos(2.*q.x)*s.y*c.z+cos(2.*q.y)*s.z*c.x+cos(2.*q.z)*s.x*c.y;f-=level;return MakerShape0(f,1.-smoothstep(0.,width,abs(f)),step(f,0.));
}
float maker_callable_94_0(vec3 maker_position);
float maker_callable_94_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_interference_mean(maker_interference_components(maker_position,u_time,1.0,0.0,u_n94_primary_frequency,u_n94_secondary_frequency,u_n94_primary_function,u_n94_secondary_function,u_n94_rotation_x,u_n94_rotation_y,u_n94_rotation_z,u_n94_primary_speed,u_n94_secondary_speed,u_n94_phase_offset,u_n94_coordinate_relationship));}

void maker_adaptive_traverse_16(vec3 origin,vec3 direction,out float intensity,out float travelled,out vec3 endPosition,out float transmission,out float minimumSample,out vec3 closestPosition){
 intensity=0.0;travelled=0.0;endPosition=origin;transmission=1.0;
 minimumSample=-1.0;closestPosition=origin;
 float dirLen=length(direction);
 if(dirLen<1e-8)return;
 vec3 ray=direction/dirLen;
 float extent=max(u_n16_max_distance,0.0);
 float low=max(u_n16_min_step,0.0001);
 float high=max(u_n16_max_step,low);
 float adapt=clamp(u_n16_adaptivity,0.0,1.0);
 int limit=int(clamp(floor(u_n16_max_steps+0.5),1.0,96.0));
 for(int k=0;k<96;k++){
  if(k>=limit || travelled>=extent || transmission<0.001)break;
  vec3 sample_position=origin+ray*travelled;
  float sampleValue=maker_callable_94_0(sample_position);
  if(isnan(sampleValue)||isinf(sampleValue))break;
  float sampleDistance=abs(sampleValue);
  if(minimumSample<0.0 || sampleDistance<minimumSample){
   minimumSample=sampleDistance;
   closestPosition=sample_position;
  }
  float response=exp(-min(sampleDistance*max(u_n16_response_sharpness,0.0001),80.0));
  float desired=mix(high,mix(high,low,response),adapt);
  float stride=min(clamp(desired,low,high),extent-travelled);
  if(stride<=0.0)break;
  float alpha=1.0-exp(-min(max(u_n16_opacity_gain,0.0)*response*stride,80.0));
  intensity+=transmission*alpha;
  transmission*=1.0-alpha;
  travelled+=stride;
 }
 endPosition=origin+ray*travelled;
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
  vec3 v97_p2=maker_coupled_trig(vec3(maker_uv,0.0),u_time,u_n97_frequency,u_n97_coupling,u_n97_coupling_frequency,u_n97_speed,u_n97_phase,u_n97_outer_function,u_n97_inner_function,u_n97_direction);
  float v16_p0; float v16_p1; vec3 v16_p2; float v16_p3; float v16_p4; vec3 v16_p5;
  maker_adaptive_traverse_16(vec3(0.0,0.0,-2.0),normalize(vec3(maker_uv,1.5)),v16_p0,v16_p1,v16_p2,v16_p3,v16_p4,v16_p5);
  float v116_p2=maker_triply_periodic_surface_field_3d(v16_p5,vec3(0.0),u_n116_family,u_n116_frequency,u_n116_level,u_n116_width).negative_mask;
  vec3 v81_p1=maker_htrgb_eval(v97_p2,v116_p2,u_n81_gain,u_n81_output_gain,u_n81_response_mode,u_n81_processing_mode,u_n81_blend).response;
  fragColor=vec4(clamp(v81_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
