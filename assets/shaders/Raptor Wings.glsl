#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Inverse Bilinear Mapping 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Birefringent Retardation Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Tangent and Normal Envelope Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Joukowski Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Sinusoidal Wave Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":108,"module_id":"screenshaver.coordinates.inverse_bilinear_mapping_2d","name":"Inverse Bilinear Mapping 2D"},{"id":129,"module_id":"screenshaver.lighting.birefringent_retardation_color","name":"Birefringent Retardation Color"},{"id":133,"module_id":"screenshaver.geometry.tangent_normal_envelope_accumulation_2d","name":"Tangent and Normal Envelope Accumulation 2D"},{"id":146,"module_id":"screenshaver.coordinates.joukowski_coordinate_transformation_2d","name":"Joukowski Coordinate Transformation 2D"},{"id":162,"module_id":"screenshaver.coordinates.iterative_sinusoidal_wave_fold","name":"Iterative Sinusoidal Wave Fold"}],"connections":[{"from":{"node":108,"id":"uv","name":"Mapped UV","ty":"vec2"},"to":{"node":129,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":129,"id":"retardation_color","name":"Retardation Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":133,"id":"closest","name":"Closest Point","ty":"vec2"},"to":{"node":108,"id":"c","name":"Corner C","ty":"vec2"}},{"from":{"node":146,"id":"transformed","name":"Transformed","ty":"vec2"},"to":{"node":108,"id":"d","name":"Corner D","ty":"vec2"}},{"from":{"node":162,"id":"position","name":"Position","ty":"vec2"},"to":{"node":108,"id":"b","name":"Corner B","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n108_outside = 0e0;
const float u_n108_tolerance = 1e-5;
const float u_n108_interior = 1e-4;
const float u_n129_thickness_nm = 3.298214e4;
const float u_n129_thickness_gradient = 1e0;
const float u_n129_birefringence = 3.5e-2;
const float u_n129_axis_angle = 4.5e1;
const float u_n129_axis_gradient = 9e1;
const float u_n129_analyzer_angle = 9e1;
const float u_n129_red_nm = 6.5e2;
const float u_n129_green_nm = 5.3e2;
const float u_n129_blue_nm = 4.5e2;
const float u_n133_family = 0e0;
const float u_n133_mode = 0e0;
const float u_n133_extent = 0e0;
const float u_n133_count = 4.8e1;
const float u_n133_radius = 2.5e-1;
const float u_n133_aspect = 7.5e-1;
const float u_n133_lobes = 5e0;
const float u_n133_strength = 2.5e-1;
const float u_n133_frequency_x = 2e0;
const float u_n133_frequency_y = 3e0;
const float u_n133_segment_length = 5e-1;
const float u_n133_length_variation = 1.5e-1;
const float u_n133_angle = 0e0;
const float u_n133_spin = 6e0;
const float u_n133_orientation_offset = 0e0;
const float u_n133_sampling_speed = 1.2e1;
const float u_n133_half_width = 3.5e-3;
const float u_n133_softness = 2e-3;
const float u_n146_scale = 1e0;
const float u_n146_radius = 2e-1;
const float u_n162_iterations = 7e0;
const float u_n162_frequency = 2.5e0;
const float u_n162_amplitude = 1.2e-1;
const float u_n162_speed = 5e-1;
const float u_n162_phase_offset = 6.5e-1;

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
struct MakerIBResult { vec2 uv; float inside; float valid; float error; float jac; };
float maker_ib_det(vec2 a,vec2 b){return a.x*b.y-a.y*b.x;}
bool maker_ib_finite(vec2 p){return !any(isnan(p))&&!any(isinf(p));}
MakerIBResult maker_ib_candidate(float u,vec2 x,vec2 e,vec2 f,vec2 g,float orientation,float eps,float interior,float scale){
 MakerIBResult r=MakerIBResult(vec2(0),0.0,0.0,0.0,0.0);
 vec2 axis=f+u*g; float den=dot(axis,axis);
 if(isnan(u)||isinf(u)||abs(u)>1e6||den<eps*eps)return r;
 float v=dot(x-u*e,axis)/den; vec2 uv=vec2(u,v);
 if(!maker_ib_finite(uv)||abs(v)>1e6)return r;
 float j=maker_ib_det(e+v*g,axis); float err=length(u*e+v*axis-x);
 if(j*orientation<=eps||err>eps*max(1.0,length(x))*8.0)return r;
 r.uv=uv; r.valid=1.0; r.inside=all(greaterThanEqual(uv,vec2(-interior)))&&all(lessThanEqual(uv,vec2(1.0+interior)))?1.0:0.0;
 r.error=err*scale; r.jac=j*scale*scale; return r;
}
MakerIBResult maker_ib_solve(vec2 p,vec2 a,vec2 b,vec2 c,vec2 d,float mode,float tolerance,float interior){
 MakerIBResult bad=MakerIBResult(vec2(0),0.0,0.0,0.0,0.0);
 if(!maker_ib_finite(p)||!maker_ib_finite(a)||!maker_ib_finite(b)||!maker_ib_finite(c)||!maker_ib_finite(d))return bad;
 if(max(max(length(a),length(b)),max(max(length(c),length(d)),length(p)))>1e12)return bad;
 float eps=clamp(tolerance,1e-6,1e-3);
 float s=max(max(length(b-a),length(c-b)),max(length(d-c),length(a-d)));
 if(s<1e-12)return bad;
 vec2 e=(b-a)/s,f=(d-a)/s,g=(c-b-d+a)/s,x=(p-a)/s;
 if(!maker_ib_finite(x)||length(x)>1e6)return bad;
 float j0=maker_ib_det(e,f),orient=sign(j0);
 if(abs(j0)<=eps||orient*maker_ib_det(e,f+g)<=eps||orient*maker_ib_det(e+g,f)<=eps||orient*maker_ib_det(e+g,f+g)<=eps)return bad;
 // Eliminate v from x-u*e = v*(f+u*g).
 float qa=-maker_ib_det(e,g),qb=maker_ib_det(x,g)-maker_ib_det(e,f),qc=maker_ib_det(x,f);
 MakerIBResult r=bad;
 if(abs(qa)<=eps*max(abs(qb),1e-6)){
   if(abs(qb)<=eps)return bad;
   r=maker_ib_candidate(-qc/qb,x,e,f,g,orient,eps,interior,s);
 }else{
   float disc=qb*qb-4.0*qa*qc;
   if(disc<0.0)return bad;
   float q=-0.5*(qb+(qb>=0.0?1.0:-1.0)*sqrt(disc));
   MakerIBResult r1=maker_ib_candidate(q/qa,x,e,f,g,orient,eps,interior,s);
   MakerIBResult r2=bad;
   if(abs(q)>1e-20)r2=maker_ib_candidate(qc/q,x,e,f,g,orient,eps,interior,s);
   if(r1.valid>0.5&&r2.valid>0.5&&length(r1.uv-r2.uv)>eps*8.0){
      if(r1.inside==r2.inside)return bad;
      if(r1.inside>r2.inside)r=r1;else r=r2;
   }else {if(r1.valid>0.5)r=r1;else r=r2;}
 }
 if(r.valid<0.5)return bad;
 if(mode>=0.5&&mode<1.5)r.uv=clamp(r.uv,0.0,1.0);
 else if(mode>=1.5&&r.inside<0.5)r.uv=vec2(0);
 return r;
}
struct MakerN_birefringent_retardation_color {vec3 retardation_color;float intensity;float optical_path_difference;float valid;};
MakerN_birefringent_retardation_color maker_n_birefringent_retardation_color(vec2 position,float thickness_nm,float thickness_gradient,float birefringence,float axis_angle,float axis_gradient,float analyzer_angle,float red_nm,float green_nm,float blue_nm){
if(any(isnan(position))||any(isinf(position)))return MakerN_birefringent_retardation_color(vec3(0),0.,0.,0.);
vec2 p=clamp(position,vec2(-100),vec2(100));float t=thickness_nm*clamp(1.+p.x*thickness_gradient,0.,4.);float opd=t*birefringence;float theta=radians(axis_angle+p.y*axis_gradient);float beta=radians(analyzer_angle);float a=cos(theta)*cos(beta-theta);float b=-sin(theta)*sin(beta-theta);vec3 phase=6.2831853*opd/max(vec3(red_nm,green_nm,blue_nm),vec3(1));vec3 v=clamp(vec3(a*a+b*b)+2.*a*b*cos(phase),0.,1.);return MakerN_birefringent_retardation_color(v,dot(v,vec3(.2126,.7152,.0722)),opd,1.);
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

struct MakerJ_joukowski_coordinate_transformation_2d {vec2 transformed; vec2 derivative; float local_scale; float valid;};
MakerJ_joukowski_coordinate_transformation_2d maker_joukowski_coordinate_transformation_2d(vec2 position,vec2 center,float scale,float radius){
vec2 z=(position-center)*scale;float d=dot(z,z),a=radius*radius;if(any(isnan(z))||any(isinf(z))||d>1e12)return MakerJ_joukowski_coordinate_transformation_2d(vec2(0.),vec2(0.),0.,0.);if(a==0.)return MakerJ_joukowski_coordinate_transformation_2d(z,vec2(scale,0.),scale,1.);if(d<1e-12)return MakerJ_joukowski_coordinate_transformation_2d(vec2(0.),vec2(0.),0.,0.);vec2 inv=vec2(z.x,-z.y)/d;vec2 deriv=scale*(vec2(1.,0.)-a*vec2(inv.x*inv.x-inv.y*inv.y,2.*inv.x*inv.y));return MakerJ_joukowski_coordinate_transformation_2d(z+a*inv,deriv,length(deriv),1.);
}
vec2 maker_iterative_sinusoidal_wave_fold(vec2 p,float time,float iterations,float frequency,float amplitude,float speed,float phase_offset){vec2 q=p;int count=clamp(int(floor(iterations+0.5)),1,8);float t=time*speed;for(int j=0;j<8;j++){if(j>=count)break;float layer=float(j)+1.0;float fx=frequency*(1.0+0.38*layer);float fy=frequency*(1.0+0.27*layer);float wave=sin(q.x*fx+t+layer*phase_offset)*cos(q.y*fy-t*0.7+layer*0.43);q.y+=amplitude*wave/(1.0+0.24*layer);}return q;}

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
  vec2 v162_p0=maker_iterative_sinusoidal_wave_fold(maker_uv,u_time,u_n162_iterations,u_n162_frequency,u_n162_amplitude,u_n162_speed,u_n162_phase_offset);
  vec2 v133_p6=maker_accum_tangent_normal_envelope_accumulation_2d_eval(maker_uv,vec2(0.0),u_time,u_n133_family,u_n133_mode,u_n133_extent,u_n133_count,u_n133_radius,u_n133_aspect,u_n133_lobes,u_n133_strength,u_n133_frequency_x,u_n133_frequency_y,u_n133_segment_length,u_n133_length_variation,u_n133_angle,u_n133_spin,u_n133_orientation_offset,u_n133_sampling_speed,u_n133_half_width,u_n133_softness).closest;
  vec2 v146_p0=maker_joukowski_coordinate_transformation_2d(maker_uv-vec2(0.5),vec2(0.),u_n146_scale,u_n146_radius).transformed;
  vec2 v108_p0=maker_ib_solve(maker_uv,vec2(-1.0,-1.0),v162_p0,v133_p6,v146_p0,u_n108_outside,u_n108_tolerance,u_n108_interior).uv;
  vec3 v129_p0=maker_n_birefringent_retardation_color(v108_p0,u_n129_thickness_nm,u_n129_thickness_gradient,u_n129_birefringence,u_n129_axis_angle,u_n129_axis_gradient,u_n129_analyzer_angle,u_n129_red_nm,u_n129_green_nm,u_n129_blue_nm).retardation_color;
  fragColor=vec4(clamp(v129_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
