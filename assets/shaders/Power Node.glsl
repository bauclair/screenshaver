#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Harmonic Radial Curve Accumulation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Reflection-Axis Distance Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Tapered Gaussian Ribbon Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hyperbolic Model Conversion 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Tangent and Normal Envelope Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":2,"module_id":"screenshaver.fields.harmonic_radial_curve_accumulation","name":"Harmonic Radial Curve Accumulation"},{"id":43,"module_id":"screenshaver.coordinates.reflection_axis_distance_coordinates_2d","name":"Reflection-Axis Distance Coordinates 2D"},{"id":101,"module_id":"screenshaver.fields.tapered_gaussian_ribbon_field_2d","name":"Tapered Gaussian Ribbon Field 2D"},{"id":105,"module_id":"screenshaver.coordinates.hyperbolic_model_conversion_2d","name":"Hyperbolic Model Conversion 2D"},{"id":196,"module_id":"screenshaver.geometry.tangent_normal_envelope_accumulation_2d","name":"Tangent and Normal Envelope Accumulation 2D"}],"connections":[{"from":{"node":2,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":43,"id":"folded_coordinates","name":"Folded Coordinates","ty":"vec2"},"to":{"node":196,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":101,"id":"width","name":"Local Width","ty":"float"},"to":{"node":196,"id":"time","name":"Time","ty":"float"}},{"from":{"node":105,"id":"hyperboloid_spatial","name":"Hyperboloid Spatial","ty":"vec2"},"to":{"node":2,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":196,"id":"closest","name":"Closest Point","ty":"vec2"},"to":{"node":105,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n2_radius = 4.5e-1;
const float u_n2_amplitude = 2e-1;
const float u_n2_frequency = 5e0;
const float u_n2_phase = 0e0;
const float u_n2_speed = 3e-1;
const float u_n2_width = 1.2e-2;
const float u_n2_softness = 8e-3;
const float u_n2_count = 1.2e1;
const float u_n2_spacing = 5e-1;
const float u_n2_hue_cycles = 1e0;
const float u_n2_gain = 6e-1;
const float u_n43_orientation = 3.891892e0;
const float u_n43_axis_offset = 0e0;
const float u_n43_reflection_displacement = 0e0;
const float u_n43_distance_scale = 1e0;
const float u_n43_distance_exponent = 1e0;
const float u_n101_start_width = 1e-3;
const float u_n101_end_width = 3.5e-1;
const float u_n101_taper = 8e-1;
const float u_n101_response = 2e0;
const float u_n101_intensity = 3.2e1;
const float u_n101_softness = 5e-2;
const float u_n101_mode = 0e0;
const float u_n105_input_model = 0e0;
const float u_n105_scale = 1e0;
const float u_n196_family = 0e0;
const float u_n196_mode = 0e0;
const float u_n196_extent = 0e0;
const float u_n196_count = 4.8e1;
const float u_n196_radius = 2.5e-1;
const float u_n196_aspect = 7.5e-1;
const float u_n196_lobes = 5e0;
const float u_n196_strength = 2.5e-1;
const float u_n196_frequency_x = 2e0;
const float u_n196_frequency_y = 3e0;
const float u_n196_segment_length = 5e-1;
const float u_n196_length_variation = 2.5355452e-1;
const float u_n196_angle = -2.0473934e1;
const float u_n196_spin = 1.6236965e1;
const float u_n196_orientation_offset = -8.5308045e-1;
const float u_n196_sampling_speed = 1.2e1;
const float u_n196_half_width = 3.5e-3;
const float u_n196_softness = 2e-3;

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
vec3 maker_harmonic_radial_accumulate(vec2 q,float radius,float amplitude,float frequency,float phase,float width,float softness,float count,float spacing,float hueCycles,float gain){
 float r=length(q);
 // Conservative slack covers float arithmetic and the cosine extrema.
 // Outside declared finite controls retain the complete original loop.
 if(r<=1e5&&radius>=0.0&&radius<=4.0&&amplitude>=0.0&&amplitude<=4.0
    &&width>=0.0&&width<=0.2&&softness>=0.0&&softness<=0.2
    &&abs(frequency)<=32.0&&abs(phase)<=1e6&&abs(spacing)<=6.284
    &&abs(hueCycles)<=4.0&&gain>=0.0&&gain<=4.0&&count>=1.0&&count<=64.0){
    float reach=max(width,0.0)+max(softness,1e-5)+2e-5;
    if(r>max(0.0,radius+amplitude)+reach || r<max(0.0,radius-amplitude)-reach)return vec3(0.0);
 }
 float theta=r>1e-7?atan(q.y,q.x):0.0;
 float harmonic=floor(frequency+0.5)*theta;
 int n=int(clamp(floor(count+0.5),1.0,64.0));
 vec3 total=vec3(0.0);
 for(int k=0;k<64;++k){
  if(k>=n)break;
  float target=max(0.0,radius+amplitude*cos(harmonic+phase+float(k)*spacing));
  float weight=1.0-smoothstep(max(width,0.0),max(width,0.0)+max(softness,1e-5),abs(r-target));
  float hue=fract(float(k)/float(n)*hueCycles);
  vec3 rgb=clamp(abs(fract(vec3(hue)+vec3(0.0,0.6666667,0.3333333))*6.0-3.0)-1.0,0.0,1.0);
  total+=weight*rgb;
 }
 return total*max(gain,0.0);
}
struct MakerReflectResult{vec2 reflected;vec2 folded;float signed_axis;float separation;float modulated;};
MakerReflectResult maker_reflection_axis_distance_coordinates_2d(vec2 p,vec2 c,float t,float angle,float offset,float shift,float scale,float exponent){float a=radians(angle);vec2 n=vec2(-sin(a),cos(a));float d=dot(p-c,n)-offset;vec2 r=p+n*(shift-2.0*d);float s=length(r-p);return MakerReflectResult(r,p+n*(abs(d)-d),d,s,pow(max(s*scale,0.0),exponent));}
struct MakerGaussianRibbon {float intensity;float normalized;float width;float longitudinal;float distance;};
MakerGaussianRibbon maker_tapered_gaussian_ribbon(vec2 p,vec2 a,vec2 b,float wa,float wb,float taper,float response,float intensity,float softness,float mode){
 MakerGaussianRibbon r=MakerGaussianRibbon(0.0,0.0,0.0,0.0,0.0);
 if(any(isnan(p))||any(isinf(p))||any(isnan(a))||any(isinf(a))||any(isnan(b))||any(isinf(b)))return r;
 p=clamp(p,vec2(-1e6),vec2(1e6));a=clamp(a,vec2(-1e6),vec2(1e6));b=clamp(b,vec2(-1e6),vec2(1e6));vec2 ab=b-a;float len=length(ab);if(len<1e-6)return r;
 vec2 axis=ab/len;vec2 q=p-a;r.longitudinal=dot(q,axis)/len;r.distance=abs(dot(q,vec2(-axis.y,axis.x)));r.width=mix(wa,wb,pow(clamp(r.longitudinal,0.0,1.0),taper));
 float gate=1.0;if(mode<0.5){if(softness<=0.0)gate=step(0.0,r.longitudinal)*step(r.longitudinal,1.0);else gate=smoothstep(-softness,0.0,r.longitudinal)*(1.0-smoothstep(1.0,1.0+softness,r.longitudinal));}
 r.normalized=gate*exp(-min(80.0,pow(min(r.distance/max(r.width,0.001),1e8),response)));r.intensity=intensity*r.normalized;return r;
}
struct MakerKHyper {vec2 poincare;vec2 klein;vec2 half_plane;vec2 hyperboloid_spatial;float origin_distance;float validity;};
MakerKHyper maker_k_hyperbolic_model_conversion_2d(vec2 position,float input_model,float scale){
 MakerKHyper bad=MakerKHyper(vec2(0),vec2(0),vec2(0),vec2(0),0.,0.);
 vec2 z=position*scale; if(any(isnan(z))||any(isinf(z))||length(z)>1000.)return bad;
 vec2 h;float w;float q=dot(z,z);
 if(input_model<1.5){if(q>=.9999)return bad;if(input_model<.5){h=2.*z/(1.-q);w=(1.+q)/(1.-q);}else{w=inversesqrt(1.-q);h=z*w;}}
 else if(input_model<2.5){if(z.y<.0001)return bad;h=vec2(z.x/z.y,(q-1.)/(2.*z.y));w=(q+1.)/(2.*z.y);}
 else{h=z;w=sqrt(1.+q);}
 vec2 p=h/(w+1.);float den=dot(p-vec2(0,1),p-vec2(0,1));if(den<1e-8)return bad;
 return MakerKHyper(p,h/w,vec2(2.*p.x,1.-dot(p,p))/den,h,asinh(length(h)),1.);
}

vec2 maker_accum_tangent_normal_envelope_accumulation_2d_rot(vec2 v,float a){float c=cos(a),s=sin(a);return vec2(c*v.x-s*v.y,s*v.x+c*v.y);}
float maker_accum_tangent_normal_envelope_accumulation_2d_segment(vec2 p,vec2 a,vec2 b,out float t,out vec2 q){vec2 v=b-a;t=clamp(dot(p-a,v)/max(dot(v,v),1e-14),0.,1.);q=a+v*t;return length(p-q);}
bool maker_accum_tangent_normal_envelope_accumulation_2d_valid(vec2 p,vec2 anchor,float time){
#if __VERSION__ >= 130
 if(any(isnan(p))||any(isinf(p))||any(isnan(anchor))||any(isinf(anchor))||isnan(time)||isinf(time))return false;
#endif
 return all(lessThanEqual(abs(p),vec2(1e4)))&&all(lessThanEqual(abs(anchor),vec2(1e4)))&&abs(time)<=1e6;
}
float maker_accum_tangent_normal_envelope_accumulation_2d_stroke(float d,float w,float s){return 1.-smoothstep(w,w+max(s,.0001),d);}

struct maker_accum_tangent_normal_envelope_accumulation_2d_Result{float distance;float line_mask;float accumulated;float normalized;float sample_index;float progress;vec2 closest;vec2 direction;};
void maker_accum_tangent_normal_envelope_accumulation_2d_curve(float t,float family,float r,float aspect,float m,float strength,float fx,float fy,out vec2 p,out vec2 v){
 float c=cos(t),s=sin(t);
 if(family<.5){p=r*vec2(c,aspect*s);v=r*vec2(-s,aspect*c);}
 else if(family<1.5){float rr=r*(1.+strength*cos(m*t)),dr=-r*strength*m*sin(m*t);p=rr*vec2(c,aspect*s);v=vec2(c,aspect*s)*dr+rr*vec2(-s,aspect*c);}
 else{p=r*vec2(cos(fx*t),aspect*sin(fy*t));v=r*vec2(-fx*sin(fx*t),aspect*fy*cos(fy*t));}
}

maker_accum_tangent_normal_envelope_accumulation_2d_Result maker_accum_tangent_normal_envelope_accumulation_2d_eval(vec2 position, vec2 anchor, float time, float family, float mode, float extent, float count, float radius, float aspect, float lobes, float strength, float frequency_x, float frequency_y, float segment_length, float length_variation, float angle, float spin, float orientation_offset, float sampling_speed, float half_width, float softness){

 if(!maker_accum_tangent_normal_envelope_accumulation_2d_valid(position,anchor,time))return maker_accum_tangent_normal_envelope_accumulation_2d_Result(1e6,0.,0.,0.,-1.,0.,anchor,vec2(0.));
 int n=int(clamp(floor(count+.5),2.,96.));float a=radians(mod(angle+spin*time,360.)),phase=radians(mod(sampling_speed*time,360.));
 float best=1e6,total=0.,peak=0.,idx=-1.,tested=0.;vec2 bc=anchor,bd=vec2(0.);
 for(int i=0;i<96;i++){
  if(i>=n)break;
  float t=6.28318530718*float(i)/float(n)+phase;vec2 p,v;
  maker_accum_tangent_normal_envelope_accumulation_2d_curve(t,family,radius,aspect,floor(lobes+.5),strength,floor(frequency_x+.5),floor(frequency_y+.5),p,v);
  if(length(v)<1e-7)continue;
  p=anchor+maker_accum_tangent_normal_envelope_accumulation_2d_rot(p,a);v=maker_accum_tangent_normal_envelope_accumulation_2d_rot(normalize(v),a+radians(orientation_offset));
  float len=segment_length*(1.+length_variation*cos(3.*t+phase));
  for(int j=0;j<2;j++){
   if(mode<1.5&&j>0)break;
   vec2 dir=(mode>.5&&mode<1.5)||j==1?vec2(-v.y,v.x):v;
   vec2 x=p,y=p;
   if(extent<.5){x-=dir*.5*len;y+=dir*.5*len;}else if(extent<1.5)y+=dir*len;else x-=dir*len;
   float frac;vec2 q;float d=maker_accum_tangent_normal_envelope_accumulation_2d_segment(position,x,y,frac,q),m=maker_accum_tangent_normal_envelope_accumulation_2d_stroke(d,half_width,softness);
   total+=m;peak=max(peak,m);tested+=1.;
   if(d<best){best=d;idx=float(i);bc=q;bd=dir;}
  }
 }
 return maker_accum_tangent_normal_envelope_accumulation_2d_Result(best,peak,total,total/max(tested,1.),idx,max(idx,0.)/float(n-1),bc,bd);

}

// Stroke-only projection: nearest-point/accumulation outputs retain canonical evaluation.
float maker_accum_tangent_normal_envelope_accumulation_2d_mask_only(vec2 position, vec2 anchor, float time, float family, float mode, float extent, float count, float radius, float aspect, float lobes, float strength, float frequency_x, float frequency_y, float segment_length, float length_variation, float angle, float spin, float orientation_offset, float sampling_speed, float half_width, float softness){
#if defined(GL_ES)
 return maker_accum_tangent_normal_envelope_accumulation_2d_eval(position, anchor, time, family, mode, extent, count, radius, aspect, lobes, strength, frequency_x, frequency_y, segment_length, length_variation, angle, spin, orientation_offset, sampling_speed, half_width, softness).line_mask;
#else
 if(!maker_accum_tangent_normal_envelope_accumulation_2d_valid(position,anchor,time))return 0.;
 int n=int(clamp(floor(count+.5),2.,96.));float a=radians(mod(angle+spin*time,360.)),phase=radians(mod(sampling_speed*time,360.));
 float support=half_width+max(softness,.0001);
 float scale=max(max(abs(anchor.x),abs(anchor.y)),max(abs(position.x),abs(position.y)));
 float reach=support+0.00001*(1.+scale+abs(radius)*max(1.,abs(aspect))*(1.+abs(strength))+abs(segment_length)*(1.+abs(length_variation)));
 float bound=abs(radius)*max(1.,abs(aspect))*(family>=.5&&family<1.5?1.+abs(strength):1.)+abs(segment_length)*(1.+abs(length_variation));
 if(max(abs(position.x-anchor.x),abs(position.y-anchor.y))>bound+reach)return 0.;
 float peak=0.;
 for(int i=0;i<96;i++){
  if(i>=n)break;
  float t=6.28318530718*float(i)/float(n)+phase;vec2 p,v;
  maker_accum_tangent_normal_envelope_accumulation_2d_curve(t,family,radius,aspect,floor(lobes+.5),strength,floor(frequency_x+.5),floor(frequency_y+.5),p,v);
  if(length(v)<1e-7)continue;
  p=anchor+maker_accum_tangent_normal_envelope_accumulation_2d_rot(p,a);v=maker_accum_tangent_normal_envelope_accumulation_2d_rot(normalize(v),a+radians(orientation_offset));
  float len=segment_length*(1.+length_variation*cos(3.*t+phase));
  for(int j=0;j<2;j++){
   if(mode<1.5&&j>0)break;
   vec2 dir=(mode>.5&&mode<1.5)||j==1?vec2(-v.y,v.x):v;
   vec2 x=p,y=p;
   if(extent<.5){x-=dir*.5*len;y+=dir*.5*len;}else if(extent<1.5)y+=dir*len;else x-=dir*len;
   // Conservative segment AABB, expanded by the exact stroke support
   // and coordinate-scaled floating point slack.
   vec2 outside=max(min(x,y)-position,position-max(x,y));
   if(max(outside.x,outside.y)>reach)continue;
   float frac;vec2 q;float d=maker_accum_tangent_normal_envelope_accumulation_2d_segment(position,x,y,frac,q),m=maker_accum_tangent_normal_envelope_accumulation_2d_stroke(d,half_width,softness);
   peak=max(peak,m);
   if(peak>=1.)return 1.;
  }
 }
 return peak;
#endif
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
  vec2 v43_p1=maker_reflection_axis_distance_coordinates_2d(maker_uv,vec2(0.0),0.0,u_n43_orientation,u_n43_axis_offset,u_n43_reflection_displacement,u_n43_distance_scale,u_n43_distance_exponent).folded;
  float v101_p2=maker_tapered_gaussian_ribbon((gl_FragCoord.xy/u_resolution.xy*2.0-1.0),vec2(0.0,0.8),vec2(0.0,-0.8),u_n101_start_width,u_n101_end_width,u_n101_taper,u_n101_response,u_n101_intensity,u_n101_softness,u_n101_mode).width;
  vec2 v196_p6=maker_accum_tangent_normal_envelope_accumulation_2d_eval(v43_p1,vec2(0.0),v101_p2,u_n196_family,u_n196_mode,u_n196_extent,u_n196_count,u_n196_radius,u_n196_aspect,u_n196_lobes,u_n196_strength,u_n196_frequency_x,u_n196_frequency_y,u_n196_segment_length,u_n196_length_variation,u_n196_angle,u_n196_spin,u_n196_orientation_offset,u_n196_sampling_speed,u_n196_half_width,u_n196_softness).closest;
  vec2 v105_p3=maker_k_hyperbolic_model_conversion_2d(v196_p6,u_n105_input_model,u_n105_scale).hyperboloid_spatial;
  vec3 v2_p0=maker_harmonic_radial_accumulate(v105_p3,u_n2_radius,u_n2_amplitude,u_n2_frequency,u_n2_phase+u_time*u_n2_speed,u_n2_width,u_n2_softness,u_n2_count,u_n2_spacing,u_n2_hue_cycles,u_n2_gain);
  fragColor=vec4(clamp(v2_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
