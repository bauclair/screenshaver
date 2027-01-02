#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Triplanar Projection Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cylindrical Cell Rotation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Optical Feedback Chamber 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Crystallographic Symmetry Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Tangent and Normal Envelope Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":10,"module_id":"screenshaver.coordinates.triplanar_projection_coordinates_3d","name":"Triplanar Projection Coordinates 3D"},{"id":19,"module_id":"screenshaver.coordinates.cylindrical_cell_rotation_3d","name":"Cylindrical Cell Rotation 3D"},{"id":121,"module_id":"screenshaver.compositing.optical_feedback_chamber_2d","name":"Optical Feedback Chamber 2D"},{"id":131,"module_id":"screenshaver.coordinates.crystallographic_symmetry_coordinates_2d","name":"Crystallographic Symmetry Coordinates 2D"},{"id":133,"module_id":"screenshaver.geometry.tangent_normal_envelope_accumulation_2d","name":"Tangent and Normal Envelope Accumulation 2D"}],"connections":[{"from":{"node":10,"id":"xz","name":"XZ Coordinates","ty":"vec2"},"to":{"node":131,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":19,"id":"rotated_position","name":"Rotated Position","ty":"vec3"},"to":{"node":10,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":121,"id":"color","name":"Echo Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":131,"id":"fundamental","name":"Fundamental Position","ty":"vec2"},"to":{"node":121,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":133,"id":"closest","name":"Closest Point","ty":"vec2"},"to":{"node":131,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n10_scale = 1e0;
const float u_n10_sharpness = 2e0;
const float u_n10_bias = 0e0;
const float u_n10_orientation = 0e0;
const float u_n10_coordinate_weighting = 0e0;
const float u_n19_radial_spacing = 1e0;
const float u_n19_axial_spacing = 1e0;
const float u_n19_speed = 3e1;
const float u_n19_radial_influence = 1.5e1;
const float u_n19_axial_influence = 1e1;
const float u_n19_combined_influence = 0e0;
const float u_n19_phase = 0e0;
const float u_n19_axis = 2e0;
const float u_n121_mirrors = 7e0;
const float u_n121_twist = 1.15e0;
const float u_n121_zoom = 1.026e0;
const float u_n121_retention = 9.66375e-1;
const float u_n121_hue = 2.4e0;
const float u_n121_gain = 3.8e-1;
const float u_n131_group = 3e0;
const float u_n131_spacing = 1e0;
const float u_n131_orientation = 0e0;
const float u_n133_family = 1e0;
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
struct MakerTPC { vec2 yz; vec2 xz; vec2 xy; vec3 weights; float wx; float wy; float wz; vec2 blended_coordinates; };
MakerTPC maker_tpc_eval(vec3 p,vec3 n,float sm,float scale,float sharpness,float bias,float orientation,float weighting){
 if(any(isnan(p))||any(isinf(p))||any(isnan(n))||any(isinf(n))||isnan(sm)||isinf(sm))return MakerTPC(vec2(0),vec2(0),vec2(0),vec3(0),0.,0.,0.,vec2(0));
 p=clamp(p,vec3(-1e10),vec3(1e10))*scale*clamp(sm,0.0001,100.0);
 float nm=max(abs(n.x),max(abs(n.y),abs(n.z)));
 n=nm>0.0?normalize(n/nm):vec3(0.0,0.0,1.0);
 vec3 q=max(abs(n)-clamp(bias,0.0,1.0),vec3(0.0));
 float qm=max(q.x,max(q.y,q.z));
 if(qm<=0.0){q=abs(n);qm=max(q.x,max(q.y,q.z));}
 vec3 w=pow(q/qm,vec3(clamp(sharpness,0.1,32.0)));w/=w.x+w.y+w.z;
 vec2 yz=p.yz,xz=p.xz,xy=p.xy;
 if(orientation>=0.5){yz.x*=n.x<0.0?-1.0:1.0;xz.x*=n.y>0.0?-1.0:1.0;xy.x*=n.z<0.0?-1.0:1.0;}
 vec3 cw=w; if(weighting>=0.5){cw=n;if(weighting>=1.5)cw/=abs(n.x)+abs(n.y)+abs(n.z);}
 return MakerTPC(yz,xz,xy,w,w.x,w.y,w.z,yz*cw.x+xz*cw.y+xy*cw.z);
}
struct MakerCCR3 {vec3 position;float angle;float radial;float axial;};
MakerCCR3 maker_ccr3(vec3 p,vec3 c,float time,float modulation,float rs,float zs,float speed,float ri,float zi,float ci,float phase,float axis){
 if(any(isnan(p))||any(isinf(p)))p=vec3(0.0);if(any(isnan(c))||any(isinf(c)))c=vec3(0.0);
 c=clamp(c,vec3(-1e6),vec3(1e6));vec3 v=clamp(p,vec3(-1e6),vec3(1e6))-c;
 vec3 q=axis<0.5?v.yzx:(axis<1.5?v.zxy:v);
 float r=floor(clamp(length(q.xy)/max(rs,0.001),0.0,1e6));float z=floor(clamp(q.z/max(zs,0.001),-1e6,1e6));
 if(isnan(time)||isinf(time))time=0.0;if(isnan(modulation)||isinf(modulation))modulation=0.0;
 float rate=clamp(speed+ri*r+zi*z+ci*r*z,-1e8,1e8);
 float a=radians(mod(rate*clamp(time,-1e6,1e6)+phase+mod(modulation,360.0),360.0));
 float cs=cos(a),sn=sin(a);q.xy=vec2(cs*q.x-sn*q.y,sn*q.x+cs*q.y);
 v=axis<0.5?q.zxy:(axis<1.5?q.yzx:q);
 return MakerCCR3(v+c,a,r,z);
}
vec3 maker_optical_chamber_sample(vec2 p) {
#ifdef MAKER_ISF_COLOR_HISTORY
    return maker_isf_history_sample(p);
#else
    vec2 uv = p * vec2(u_resolution.y / max(u_resolution.x, 1.0), 1.0) + 0.5;
    return textureLod(iChannel0, clamp(uv, vec2(0.0), vec2(1.0)), 0.0).rgb;
#endif
}
struct MakerCSResult { vec2 fundamental; vec2 uv; vec2 cell; float boundary; };
vec2 maker_cs_rot(vec2 p,float a){float c=cos(a),s=sin(a);return vec2(c*p.x-s*p.y,s*p.x+c*p.y);}
MakerCSResult maker_cs_eval(vec2 p,vec2 center,float scale,float am,float group,float spacing,float orientation){
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(scale)||isinf(scale)||isnan(am)||isinf(am))return MakerCSResult(vec2(0),vec2(0),vec2(0),0.);
 vec2 q=clamp(maker_cs_rot(clamp(p,vec2(-1e6),vec2(1e6))-clamp(center,vec2(-1e6),vec2(1e6)),-radians(orientation)-mod(am,6.28318530718))/(spacing*clamp(scale,0.0001,100.)),vec2(-1e6),vec2(1e6));
 bool hex=group>=1.5;bool mirror=group<1.5?group>=0.5:group>=2.5;float h=0.866025403784;vec2 cell;vec2 v;
 if(hex){vec2 a=vec2(q.x-q.y/(2.*h),q.y/h);vec2 b=floor(a+0.5);float best=1e20;cell=b;v=vec2(0);for(int j=-1;j<=1;j++)for(int i=-1;i<=1;i++){vec2 k=b+vec2(i,j);vec2 z=q-vec2(k.x+0.5*k.y,h*k.y);float d=dot(z,z);if(d<best){best=d;cell=k;v=z;}}}else{cell=floor(q+0.5);v=q-cell;}
 float sector=hex?1.047197551197:1.570796326795;float r=length(v);float a=r>0.?mod(atan(v.y,v.x),sector):0.;if(mirror)a=min(a,sector-a);vec2 f=r*vec2(cos(a),sin(a));float end=mirror?sector*0.5:sector;
 float boundary=min(f.y,abs(sin(end)*f.x-cos(end)*f.y));boundary=min(boundary,0.5-f.x);if(!mirror)boundary=min(boundary,hex?0.5-dot(f,vec2(0.5,h)):0.5-f.y);
 vec2 uv=clamp(f/vec2(0.5,mirror?(hex?0.288675134595:0.5):(hex?0.57735026919:0.5)),0.,1.);
 return MakerCSResult(f,uv,cell,max(boundary,0.));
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
  vec2 v133_p6=maker_accum_tangent_normal_envelope_accumulation_2d_eval(maker_uv,vec2(0.0),u_time,u_n133_family,u_n133_mode,u_n133_extent,u_n133_count,u_n133_radius,u_n133_aspect,u_n133_lobes,u_n133_strength,u_n133_frequency_x,u_n133_frequency_y,u_n133_segment_length,u_n133_length_variation,u_n133_angle,u_n133_spin,u_n133_orientation_offset,u_n133_sampling_speed,u_n133_half_width,u_n133_softness).closest;
  vec3 v19_p0=maker_ccr3(vec3(maker_uv,0.0),vec3(0.0),u_time+0.0,0.0,u_n19_radial_spacing,u_n19_axial_spacing,u_n19_speed,u_n19_radial_influence,u_n19_axial_influence,u_n19_combined_influence,u_n19_phase,u_n19_axis).position;
  vec2 v10_p1=maker_tpc_eval(v19_p0,vec3(0.0,0.0,1.0),1.0,u_n10_scale,u_n10_sharpness,u_n10_bias,u_n10_orientation,u_n10_coordinate_weighting).xz;
  vec2 v131_p0=maker_cs_eval(v133_p6,v10_p1,1.0,0.0,u_n131_group,u_n131_spacing,u_n131_orientation).fundamental;
  vec3 v121_p0=maker_optical_chamber_sample(v131_p0);
  fragColor=vec4(clamp(v121_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    vec2 p = (pixel - 0.5*iResolution.xy) / max(iResolution.y,1.0);\n    float t = mod(iTime, 62.831853) * 0.4;\n    vec3 rgb = vec3(0.0);\n    for (int i=0; i<3; ++i) {\n        float n = float(i);\n        vec2 center = vec2(0.12 + 0.09*n + 0.036*cos(t+n),\n                           0.045 + 0.029*n + 0.014*sin(t+n*1.7));\n        vec2 q = p - center;\n        float ring = exp(-abs(length(q) - 0.021 - 0.004*n)*245.0);\n        float hot = exp(-dot(q,q)*1800.0);\n        vec3 tint = 0.57 + 0.43*cos(vec3(0.0,2.1,4.2) + n*1.85 + 0.25*t);\n        rgb += tint * (0.68*ring + 0.37*hot);\n    }\n    color = vec4(clamp(rgb,0.0,1.0),1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"},{"channels":[{"buffer":0},{"buffer":1,"previous":true},null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float CHAMBER_MIRRORS=7e0, CHAMBER_TWIST=1.15e0, CHAMBER_ZOOM=1.026e0;\nconst float CHAMBER_RETENTION=9.66375e-1, CHAMBER_HUE=2.4e0, CHAMBER_GAIN=3.8e-1;\nvec3 chamberSample(sampler2D image, vec2 uv) {\n    if (any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) return vec3(0.0);\n    ivec2 size = textureSize(image, 0);\n    vec2 p = clamp(uv * vec2(size) - 0.5, vec2(0.0), vec2(size - 1));\n    ivec2 a = ivec2(p), b = min(a + 1, size - 1);\n    vec2 f = fract(p);\n    return mix(mix(texelFetch(image, a, 0).rgb, texelFetch(image, ivec2(b.x,a.y), 0).rgb, f.x),\n               mix(texelFetch(image, ivec2(a.x,b.y), 0).rgb, texelFetch(image, b, 0).rgb, f.x), f.y);\n}\n\nvec3 chamberHue(vec3 rgb, float angle) {\n    const vec3 axis = vec3(0.577350269);\n    float c = cos(angle), s = sin(angle);\n    return max(vec3(0.0), rgb*c + cross(axis,rgb)*s + axis*dot(axis,rgb)*(1.0-c));\n}\n\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    vec2 uv = pixel / max(iResolution.xy, vec2(1.0));\n    vec2 aspect = vec2(iResolution.x / max(iResolution.y, 1.0), 1.0);\n    vec2 p = (uv - 0.5) * aspect;\n    float radius = length(p);\n    float angle = abs(p.x) < 0.000001 ? sign(p.y)*1.570796327 : atan(p.y,p.x);\n    float sector = 6.283185307 / CHAMBER_MIRRORS;\n    float folded = CHAMBER_MIRRORS < 1.5 ? angle\n                 : abs(mod(angle + 0.5*sector, sector) - 0.5*sector);\n    vec2 sourcePoint = radius * vec2(cos(folded), sin(folded));\n    vec3 emitter = clamp(chamberSample(iChannel0, sourcePoint/aspect + 0.5), 0.0, 1.0);\n    // Suppress a dim background so the echoes do not accumulate into a flat wash.\n    emitter = max(vec3(0.0), (emitter - 0.025) / 0.975);\n\n    float dt = makerFeedbackStep();\n    float turn = radians(CHAMBER_TWIST) * dt;\n    vec2 previous = mat2(cos(turn), sin(turn), -sin(turn), cos(turn)) * p / pow(CHAMBER_ZOOM, dt);\n    vec3 echo = iFrame == 0 ? vec3(0.0) : chamberSample(iChannel1, previous/aspect + 0.5);\n    echo = chamberHue(echo, radians(CHAMBER_HUE) * dt) * pow(CHAMBER_RETENTION, dt);\n    vec3 injection = 1.0 - pow(1.0 - clamp(emitter * CHAMBER_GAIN, 0.0, 0.98), vec3(dt));\n    color = vec4(clamp(echo + injection * (1.0 - echo), 0.0, 1.0), 1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"}],"image":[{"buffer":1},null,null,null]}
