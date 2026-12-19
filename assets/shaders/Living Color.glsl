#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multiscale Harmonic Recurrence Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polygonal Polar Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Vector Alignment Rotation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Dielectric Refraction Direction 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Two-Bone Joint Solver 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Circle Inversion Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":11,"module_id":"screenshaver.fields.multiscale_harmonic_recurrence_field_3d","name":"Multiscale Harmonic Recurrence Field 3D"},{"id":42,"module_id":"screenshaver.coordinates.polygonal_polar_coordinates_2d","name":"Polygonal Polar Coordinates 2D"},{"id":47,"module_id":"screenshaver.coordinates.vector_alignment_rotation_3d","name":"Vector Alignment Rotation 3D"},{"id":50,"module_id":"screenshaver.geometry.dielectric_refraction_direction_3d","name":"Dielectric Refraction Direction 3D"},{"id":52,"module_id":"screenshaver.geometry.two_bone_joint_solver_3d","name":"Two-Bone Joint Solver 3D"},{"id":62,"module_id":"screenshaver.coordinates.circle_inversion_coordinates_2d","name":"Circle Inversion Coordinates 2D"}],"connections":[{"from":{"node":11,"id":"final_sine_vector","name":"Final Sine Vector","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":42,"id":"sector_angle","name":"Sector Angle","ty":"float"},"to":{"node":11,"id":"frequency_multiplier","name":"Frequency Multiplier","ty":"float"}},{"from":{"node":47,"id":"rotated","name":"Rotated Position","ty":"vec3"},"to":{"node":11,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":50,"id":"refracted","name":"Refracted Direction","ty":"vec3"},"to":{"node":47,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":52,"id":"second_bone_direction","name":"Second Bone Direction","ty":"vec3"},"to":{"node":47,"id":"source","name":"Source Direction","ty":"vec3"}},{"from":{"node":62,"id":"inverted","name":"Inverted Position","ty":"vec2"},"to":{"node":42,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n11_harmonic_levels = 6e0;
const float u_n11_initial_frequency = 1e0;
const float u_n11_animation_speed = 3.0213904e-1;
const float u_n11_harmonic_decay = 5e-1;
const float u_n11_coupling_strength = 5e-1;
const float u_n11_response_gain = 1e0;
const float u_n11_response_profile = 2e0;
const float u_n11_accumulation_mode = 2e0;
const float u_n42_sides = 6e0;
const float u_n42_radial_scale = 1e0;
const float u_n42_orientation = 0e0;
const float u_n42_influence = 1e0;
const float u_n42_normalization = 0e0;
const float u_n42_angular_range = 0e0;
const float u_n50_exterior = 1e0;
const float u_n50_interior = 1.5e0;
const float u_n50_mode = 0e0;
const float u_n52_first_length = 7.5e-1;
const float u_n52_second_length = 6.5e-1;
const float u_n52_bend_orientation = 0e0;
const float u_n62_radius = 1e0;
const float u_n62_minimum_radius = 1e-3;
const float u_n62_maximum_distance = 1e3;
const float u_n62_mode = 0e0;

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
struct MakerB354MultiscaleHarmonicRecurrenceField3D {float accumulated_field;float normalized_field;float peak_response;vec3 final_cosine_vector;vec3 final_sine_vector;float mean_response;};
MakerB354MultiscaleHarmonicRecurrenceField3D maker_b354_multiscale_harmonic_recurrence_field_3d(vec3 position,float time_offset,float frequency_multiplier,float strength_multiplier,float harmonic_levels,float initial_frequency,float animation_speed,float harmonic_decay,float coupling_strength,float response_gain,float response_profile,float accumulation_mode,float tm){
vec3 p=position*initial_frequency*frequency_multiplier+vec3((tm+time_offset)*animation_speed),s=sin(p),c=cos(p);float w=1.,sumv=0.,weights=0.,peak=0.;int n=int(clamp(round(harmonic_levels),1.,12.));for(int j=0;j<12;j++){if(j>=n)break;float v=response_profile<.5?length(s)/sqrt(3.):(response_profile<1.5?abs(s.x*s.y*s.z):abs(dot(s,c.yzx))/3.);sumv+=w*v;weights+=w;peak=max(peak,w*v);if(j+1<n){vec3 ns=2.*s*c,nc=c*c-s*s,ph=coupling_strength*s.yzx; s=ns*cos(ph)+nc*sin(ph);c=nc*cos(ph)-ns*sin(ph);vec3 normv=inversesqrt(max(s*s+c*c,vec3(1e-8)));s*=normv;c*=normv;}w*=harmonic_decay;}float m=sumv/max(weights,1e-8),g=response_gain*strength_multiplier;return MakerB354MultiscaleHarmonicRecurrenceField3D(g*(accumulation_mode<.5?m:(accumulation_mode<1.5?sumv:peak)),m,g*peak,c,s,g*m);
}
struct MakerPPC { vec2 polar; float polygon_radius; float euclidean_radius; float angle; float sector_angle; };
MakerPPC maker_ppc_eval(vec2 p,vec2 center,float sm,float am,float sides,float scale,float orientation,float influence,float normalization,float angular_range){
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(sm)||isinf(sm)||isnan(am)||isinf(am))return MakerPPC(vec2(0.0),0.0,0.0,0.0,0.0);
 const float pi=3.141592653589793; const float tau=6.283185307179586;
 vec2 q=clamp(p,vec2(-1e10),vec2(1e10))-clamp(center,vec2(-1e10),vec2(1e10));
 float r=length(q)*scale*clamp(sm,0.0001,100.0);
 if(r==0.0)return MakerPPC(vec2(0.0),0.0,0.0,0.0,0.0);
 float a=mod(atan(q.y,q.x)-radians(orientation)-mod(am,tau)+pi,tau)-pi;
 float sector=tau/clamp(floor(sides+0.5),3.0,64.0);
 float local=mod(a+0.5*sector,sector)-0.5*sector;
 float factor=cos(local);
 if(normalization<0.5)factor/=cos(0.5*sector);
 float pr=r*factor;
 float angle=a;
 if(angular_range>=0.5)angle=mod(a,tau);
 if(angular_range>=1.5)angle/=tau;
 return MakerPPC(vec2(mix(r,pr,clamp(influence,0.0,1.0)),angle),pr,r,angle,local);
}
vec3 maker_align_vector_quaternion(vec3 p, vec3 sourceDir, vec3 targetDir) {
    float aLen=length(sourceDir), bLen=length(targetDir);
    if(aLen<=1e-8 || bLen<=1e-8) return p;
    vec3 a=sourceDir/aLen, b=targetDir/bLen;
    vec3 axis=cross(a,b);
    float s=length(axis), c=clamp(dot(a,b),-1.0,1.0);
    if(s<=1e-7) {
        if(c>=0.0) return p;
        vec3 basis=abs(a.x)<=abs(a.y) && abs(a.x)<=abs(a.z) ? vec3(1,0,0) : (abs(a.y)<=abs(a.z) ? vec3(0,1,0) : vec3(0,0,1));
        vec3 u=normalize(cross(a,basis));
        return 2.0*u*dot(u,p)-p;
    }
    float halfAngle=0.5*atan(s,c);
    vec3 q=axis/s*sin(halfAngle);
    return p+2.0*cross(q,cross(q,p)+cos(halfAngle)*p);
}
vec3 maker_dr3_unit(vec3 v){if(any(isnan(v))||any(isinf(v)))return vec3(0.0);float m=max(max(abs(v.x),abs(v.y)),abs(v.z));if(m==0.0)return vec3(0.0);v/=m;return v*inversesqrt(dot(v,v));}
vec4 maker_dr3_eval(vec3 d,vec3 n,float ext,float interior,float mode){d=maker_dr3_unit(d);n=maker_dr3_unit(n);if(dot(d,d)==0.0||dot(n,n)==0.0)return vec4(0.0);bool entering=mode<0.5?dot(d,n)<=0.0:mode<1.5; if(dot(d,n)>0.0)n=-n;float eta=entering?ext/interior:interior/ext;float c=clamp(-dot(d,n),0.0,1.0);float k=1.0-eta*eta*(1.0-c*c);if(k<0.0)return vec4(0.0,0.0,0.0,1.0);return vec4(maker_dr3_unit(eta*d+(eta*c-sqrt(k))*n),0.0);}
vec3 maker_dr3_reflect(vec3 d,vec3 n){d=maker_dr3_unit(d);n=maker_dr3_unit(n);if(dot(n,n)==0.0)return vec3(0.0);return reflect(d,n);}
vec3 maker_dr3_effective(vec3 d,vec3 n,float a,float b,float m){vec4 r=maker_dr3_eval(d,n,a,b,m);return r.w>0.5?maker_dr3_reflect(d,n):r.xyz;}
struct MakerJoint {vec3 joint;vec3 end;vec3 first;vec3 second;float reachable;float error;};
MakerJoint maker_joint(vec3 p,vec3 target,vec3 bend,float a,float b,float mode){a=clamp(a,0.001,20.0);b=clamp(b,0.001,20.0);vec3 delta=target-p;float raw=length(delta),l=clamp(raw,abs(a-b),a+b);vec3 u=raw>1e-8?delta/raw:vec3(1,0,0);vec3 n=bend-u*dot(bend,u);if(length(n)<1e-8){vec3 axis=abs(u.y)<0.9?vec3(0,1,0):vec3(0,0,1);n=axis-u*dot(axis,u);}n=normalize(n)*(mode<0.5?1.0:-1.0);float x=l>1e-8?0.5*(l+(a-b)*(a+b)/l):0.0;float h=sqrt(max(0.0,a*a-x*x));vec3 j=p+x*u+h*n,e=p+l*u;return MakerJoint(j,e,normalize(j-p),normalize(e-j),raw>=abs(a-b)&&raw<=a+b?1.0:0.0,length(e-target));}
struct MakerCIResult { vec2 inverted; float original_radius; float inverted_radius; float magnification; float validity; };
MakerCIResult maker_ci_eval(vec2 p,vec2 c,float multiplier,float radius,float minimum_radius,float maximum_distance,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(c))||any(isinf(c))||isnan(multiplier)||isinf(multiplier))return MakerCIResult(vec2(0),0.,0.,0.,0.);
 vec2 q=clamp(p,vec2(-1e10),vec2(1e10))-clamp(c,vec2(-1e10),vec2(1e10));float r=length(q);float R=radius*clamp(multiplier,0.0001,100.0);float m=minimum_radius;
 float k=R*R/(mode<0.5?max(r*r,m*m):r*r+m*m);float d=r*k;float bounded=min(d,maximum_distance);vec2 v=r>0.?q/r*bounded:vec2(0.);float valid=mode<0.5&&r>=m&&d<=maximum_distance&&multiplier>=0.0001&&multiplier<=100.&&all(equal(p,clamp(p,vec2(-1e10),vec2(1e10))))&&all(equal(c,clamp(c,vec2(-1e10),vec2(1e10))))?1.:0.;
 return MakerCIResult(clamp(c,vec2(-1e10),vec2(1e10))+v,r,bounded,k,valid);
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
  vec3 v50_p0=maker_dr3_eval(normalize(vec3(maker_uv,1.0)),vec3(0,0,-1),u_n50_exterior,u_n50_interior,u_n50_mode).xyz;
  vec3 v52_p3=maker_joint(vec3(0.0),vec3(1.0,0.0,0.0),vec3(0.0,1.0,0.0),u_n52_first_length*1.0,u_n52_second_length*1.0,u_n52_bend_orientation).second;
  vec3 v47_p0=maker_align_vector_quaternion(v50_p0,v52_p3,vec3(0.0,1.0,0.0));
  vec2 v62_p0=maker_ci_eval(maker_uv,vec2(0.0),1.0,u_n62_radius,u_n62_minimum_radius,u_n62_maximum_distance,u_n62_mode).inverted;
  float v42_p4=maker_ppc_eval(v62_p0,vec2(0.0),1.0,0.0,u_n42_sides,u_n42_radial_scale,u_n42_orientation,u_n42_influence,u_n42_normalization,u_n42_angular_range).sector_angle;
  vec3 v11_p4=maker_b354_multiscale_harmonic_recurrence_field_3d(v47_p0,0.0,v42_p4,1.0,u_n11_harmonic_levels,u_n11_initial_frequency,u_n11_animation_speed,u_n11_harmonic_decay,u_n11_coupling_strength,u_n11_response_gain,u_n11_response_profile,u_n11_accumulation_mode,u_time).final_sine_vector;
  fragColor=vec4(clamp(v11_p4,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
