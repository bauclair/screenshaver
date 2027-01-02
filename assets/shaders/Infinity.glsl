#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Joukowski Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hyperbolic Möbius Coordinate Transformation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Modular Cardioid Web — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Directional Environment Plane Response 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":28,"module_id":"screenshaver.coordinates.joukowski_coordinate_transformation_2d","name":"Joukowski Coordinate Transformation 2D"},{"id":51,"module_id":"screenshaver.coordinates.hyperbolic_mobius_coordinate_transformation_3d","name":"Hyperbolic Möbius Coordinate Transformation 3D"},{"id":182,"module_id":"screenshaver.geometry.modular_cardioid_web_2d","name":"Modular Cardioid Web"},{"id":207,"module_id":"screenshaver.lighting.directional_environment_plane_response_3d","name":"Directional Environment Plane Response 3D"}],"connections":[{"from":{"node":28,"id":"transformed","name":"Transformed","ty":"vec2"},"to":{"node":182,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":51,"id":"height","name":"Boundary Height","ty":"float"},"to":{"node":182,"id":"modulation","name":"Multiplier Modulation","ty":"float"}},{"from":{"node":182,"id":"color","name":"Web Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":207,"id":"coordinates","name":"Plane Coordinates","ty":"vec2"},"to":{"node":28,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n28_scale = 1.0529075e0;
const float u_n28_radius = 2.0132276e-1;
const float u_n51_a_real = 1e0;
const float u_n51_a_imaginary = 0e0;
const float u_n51_b_real = 0e0;
const float u_n51_b_imaginary = 0e0;
const float u_n51_c_real = 0e0;
const float u_n51_c_imaginary = 0e0;
const float u_n51_d_real = 1e0;
const float u_n51_d_imaginary = 0e0;
const float u_n51_axis = 1e0;
const float u_n51_denominator_floor = 1e-6;
const float u_n51_maximum_output = 1e4;
const float u_n182_count = 1.28e2;
const float u_n182_radius = 3.8669643e-1;
const float u_n182_aspect = 1e0;
const float u_n182_multiplier = 5.1428497e-1;
const float u_n182_sweep = 0e0;
const float u_n182_sweep_frequency = 8e-2;
const float u_n182_offset = 0e0;
const float u_n182_offset_speed = -2.9714285e1;
const float u_n182_mapping = 0e0;
const float u_n182_rotation = 0e0;
const float u_n182_spin = 4.5e1;
const float u_n182_line_width = 1e-4;
const float u_n182_softness = 1.5e-3;
const float u_n182_halo_width = 3.238095e-3;
const float u_n182_halo_strength = 4e0;
const float u_n182_color_mode = 1e0;
const vec3 u_n182_color_a = vec3(5.445338e-1,1.5299676e-1,1.0656476e-1);
const vec3 u_n182_color_b = vec3(3.9524995e-2,2.3840249e-2,5.7436484e-1);
const float u_n182_gain = 1.6428569e-1;
const float u_n207_shape = 0e0;
const float u_n207_width = 1e0;
const float u_n207_height = 1e0;
const float u_n207_corner = 2e-1;
const float u_n207_softness = 1e-1;
const float u_n207_falloff = 1e0;
const float u_n207_angular_power = 2e0;
const float u_n207_gain = 1e0;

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
struct MakerHMB {vec3 p;float scale;float height;float valid;};
vec2 maker_hmb_mul(vec2 a,vec2 b){return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);}
vec2 maker_hmb_conj(vec2 a){return vec2(a.x,-a.y);}
vec2 maker_hmb_coeff(vec2 a,vec2 b){return all(isnan(a))?b:a;}
MakerHMB maker_hmb(vec3 p,vec2 a,vec2 b,vec2 c,vec2 d,float ar,float ai,float br,float bi,float cr,float ci,float dr,float di,float axis,float eps,float cap){
 MakerHMB bad=MakerHMB(vec3(0.0),0.0,0.0,0.0);
 a=maker_hmb_coeff(a,vec2(ar,ai));b=maker_hmb_coeff(b,vec2(br,bi));c=maker_hmb_coeff(c,vec2(cr,ci));d=maker_hmb_coeff(d,vec2(dr,di));
 if(any(isnan(p))||any(isinf(p))||any(greaterThan(abs(p),vec3(1e8)))||any(isnan(a))||any(isinf(a))||any(isnan(b))||any(isinf(b))||any(isnan(c))||any(isinf(c))||any(isnan(d))||any(isinf(d)))return bad;
 vec3 q=axis<0.5?p.yzx:(axis<1.5?p.zxy:p.xyz);float h=q.z;if(h<=0.0)return bad;
 float s=max(max(max(abs(a.x),abs(a.y)),max(abs(b.x),abs(b.y))),max(max(abs(c.x),abs(c.y)),max(abs(d.x),abs(d.y))));if(s<1e-30)return bad;a/=s;b/=s;c/=s;d/=s;
 float det=length(maker_hmb_mul(a,d)-maker_hmb_mul(b,c));if(det<=1e-12)return bad;
 vec2 den=maker_hmb_mul(c,q.xy)+d;vec2 ch=c*h;float n=dot(den,den)+dot(ch,ch);if(n<eps*eps)return bad;
 vec2 num=maker_hmb_mul(a,q.xy)+b;vec2 z=(maker_hmb_mul(num,maker_hmb_conj(den))+maker_hmb_mul(a*h,maker_hmb_conj(ch)))/n;
 float scale=det/n;float ht=h*scale;vec3 outp=vec3(z,ht);if(any(isnan(outp))||any(isinf(outp))||ht<=0.0||length(outp)>cap||scale>cap)return bad;
 return MakerHMB(axis<0.5?outp.zxy:(axis<1.5?outp.yzx:outp),scale,ht,1.0);
}
// Circular modular chord construction. Independent analytical finite-segment sampler.
struct MakerCardioidWeb {
    vec3 color;
    float line_mask;
    float core;
    float halo;
    float distance;
    float source_index;
    float target_index;
    vec2 closest;
};

bool maker_cweb_valid(vec2 p,float t,float modulation) {
#if __VERSION__ >= 130
    if(any(isnan(p))||isnan(t)||isnan(modulation)) return false;
#endif
    return all(lessThanEqual(abs(p),vec2(1e5))) && abs(t)<=1e6 && abs(modulation)<=1e5;
}

vec2 maker_cweb_unit(float angle) {
    return vec2(cos(angle),sin(angle));
}

vec2 maker_cweb_rotate(vec2 v,vec2 cs) {
    return vec2(cs.x*v.x-cs.y*v.y,cs.y*v.x+cs.x*v.y);
}

MakerCardioidWeb maker_cweb_eval(vec2 p,vec2 center,float t,float modulation,
    float countRaw,float radiusRaw,float aspectRaw,float multiplier,float sweep,
    float sweepFrequency,float offsetRaw,float offsetSpeed,float mapping,
    float rotation,float spin,float lineWidth,float softness,float haloWidth,
    float haloStrength,float colorMode,vec3 colorA,vec3 colorB,float gain) {
    MakerCardioidWeb result=MakerCardioidWeb(vec3(0.0),0.0,0.0,0.0,-1.0,-1.0,-1.0,vec2(0.0));
    if(!maker_cweb_valid(p,t,modulation)||!maker_cweb_valid(center,t,modulation)) return result;
    result.closest=center;
    const float tau=6.283185307179586;
    int count=int(clamp(floor(countRaw+0.5),8.0,256.0));
    float n=float(count);
    float radius=clamp(radiusRaw,0.01,2.0),aspect=clamp(aspectRaw,0.25,4.0);
    float factor=clamp(clamp(multiplier,-32.0,32.0)+clamp(modulation,-32.0,32.0)
        +clamp(sweep,0.0,16.0)*sin(tau*fract(t*clamp(sweepFrequency,0.0,2.0))),-64.0,64.0);
    float offset=mod(clamp(offsetRaw,-256.0,256.0)+t*clamp(offsetSpeed,-64.0,64.0),n);
    float angle=radians(clamp(rotation,-180.0,180.0))+tau*fract(t*clamp(spin,-180.0,180.0)/360.0);
    vec2 rot=maker_cweb_unit(angle);
    vec2 scale=radius*vec2(1.0,aspect);
    vec2 sourceStep=maker_cweb_unit(tau/n);
    vec2 targetStep=maker_cweb_unit(tau*fract(factor/n));
    vec2 src=vec2(1.0,0.0),dst=maker_cweb_unit(tau*offset/n);
    float halfWidth=clamp(lineWidth,0.0001,0.08),soft=max(clamp(softness,0.0,0.08),0.000001);
    float coreReach=halfWidth+soft;
    float haloExtra=clamp(haloWidth,0.0,0.2),haloGain=clamp(haloStrength,0.0,4.0);
    float reach=coreReach+(haloGain>0.0?haloExtra:0.0);
    float best2=1e20;
    vec3 a=clamp(colorA,vec3(0.0),vec3(1.0)),b=clamp(colorB,vec3(0.0),vec3(1.0));
    float colorGain=clamp(gain,0.0,8.0);
    for(int i=0;i<256;++i) {
        if(i>=count) break;
        float id=float(i);
        float target=mod(factor*id+offset,n);
        if(mapping>=0.5) target=mod(floor(target+0.5),n);
        // Periodically rebase the trigonometric recurrence to bound roundoff.
        if(mod(id,32.0)==0.0) {
            src=maker_cweb_unit(tau*id/n);
            dst=maker_cweb_unit(tau*target/n);
        }
        vec2 s=src,d=mapping>=0.5?maker_cweb_unit(tau*target/n):dst;
        src=maker_cweb_rotate(src,sourceStep);
        dst=maker_cweb_rotate(dst,targetStep);
        float separation=abs(id-target);
        // Coincident vertices do not create artificial point markers.
        if(min(separation,n-separation)<0.00001) continue;
        vec2 start=center+maker_cweb_rotate(s*scale,rot);
        vec2 end=center+maker_cweb_rotate(d*scale,rot);
        vec2 v=end-start;
        float length2=dot(v,v);
        if(length2<=1e-12) continue;
        vec2 closest=start+clamp(dot(p-start,v)/length2,0.0,1.0)*v;
        vec2 delta=p-closest;
        float dist2=dot(delta,delta);
        if(dist2<best2) {
            best2=dist2;
            result.source_index=id;
            result.target_index=target;
            result.closest=closest;
        }
        if(dist2>=reach*reach) continue;
        float dist=sqrt(dist2);
        float core=1.0-smoothstep(halfWidth,coreReach,dist);
        float halo=haloExtra>0.0&&haloGain>0.0?haloGain*(1.0-smoothstep(0.0,reach,dist)):0.0;
        float hue=0.0;
        if(colorMode>=1.5) hue=clamp(sqrt(length2)/(2.0*radius*max(1.0,aspect)),0.0,1.0);
        else if(colorMode>=0.5) hue=id/(n-1.0);
        result.line_mask=max(result.line_mask,core);
        result.core+=core;
        result.halo+=halo;
        result.color+=mix(a,b,hue)*(core+halo)*colorGain;
    }
    if(result.source_index>=0.0) result.distance=sqrt(best2);
    return result;
}

struct MakerEnvPlane {vec3 color; float intensity; vec3 position; vec2 coordinates; float distance; float valid;};
MakerEnvPlane maker_env_plane(vec3 o,vec3 d,vec3 c,vec3 n,vec3 rgb,float shape,float w,float h,float corner,float softness,float falloff,float angular_power,float gain){
 MakerEnvPlane miss=MakerEnvPlane(vec3(0),0.,vec3(0),vec2(0),0.,0.);
 if(any(isnan(o))||any(isinf(o))||any(isnan(c))||any(isinf(c))||any(isnan(d))||any(isinf(d))||any(isnan(n))||any(isinf(n))||any(isnan(rgb))||any(isinf(rgb)))return miss;
 float dm=max(abs(d.x),max(abs(d.y),abs(d.z))),nm=max(abs(n.x),max(abs(n.y),abs(n.z)));if(dm<1e-12||nm<1e-12)return miss;
 d=normalize(d/dm);n=normalize(n/nm);float den=dot(d,n);if(abs(den)<1e-6)return miss;
 float t=dot(c-o,n)/den;if(isnan(t)||isinf(t)||t<=0.||t>1e8)return miss;
 vec3 hit=o+t*d;vec3 delta=hit-c;if(any(isnan(delta))||any(isinf(delta)))return miss;
 vec3 axis=abs(n.y)<.99?vec3(0,1,0):vec3(1,0,0);vec3 u=normalize(cross(axis,n)),v=cross(n,u);vec2 q=vec2(dot(delta,u),dot(delta,v));if(any(isnan(q))||any(isinf(q)))return miss;
 vec2 b=max(vec2(w,h),vec2(.001));float s;
 if(shape<.5)s=length(q)-b.x;
 else if(shape<1.5)s=(length(q/b)-1.)*min(b.x,b.y);
 else {float r=clamp(corner,0.,min(b.x,b.y));vec2 z=abs(q)-b+r;s=length(max(z,vec2(0)))+min(max(z.x,z.y),0.)-r;}
 float edge=1.-smoothstep(-max(softness,.001),max(softness,.001),s);float halo=exp(-max(falloff,0.)*max(s,0.));float angular=angular_power<=0.?1.:pow(clamp(abs(den),0.,1.),angular_power);float intensity=gain*edge*halo*angular;
 return MakerEnvPlane(rgb*intensity,intensity,hit,q,t,1.);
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
  vec2 v207_p3=maker_env_plane(vec3(maker_uv,0.0),vec3(0.0,0.0,1.0),vec3(0.0,0.0,3.0),vec3(0.0,0.0,1.0),vec3(1.0),u_n207_shape,u_n207_width,u_n207_height,u_n207_corner,u_n207_softness,u_n207_falloff,u_n207_angular_power,u_n207_gain).coordinates;
  vec2 v28_p0=maker_joukowski_coordinate_transformation_2d(v207_p3,vec2(0.),u_n28_scale,u_n28_radius).transformed;
  float v51_p2=maker_hmb(vec3(maker_uv.x,1.0,maker_uv.y),vec2(u_n51_a_real, u_n51_a_imaginary),vec2(u_n51_b_real, u_n51_b_imaginary),vec2(u_n51_c_real, u_n51_c_imaginary),vec2(u_n51_d_real, u_n51_d_imaginary),u_n51_a_real,u_n51_a_imaginary,u_n51_b_real,u_n51_b_imaginary,u_n51_c_real,u_n51_c_imaginary,u_n51_d_real,u_n51_d_imaginary,u_n51_axis,u_n51_denominator_floor,u_n51_maximum_output).height;
  vec3 v182_p0=maker_cweb_eval(v28_p0,vec2(0.0),u_time,v51_p2,u_n182_count,u_n182_radius,u_n182_aspect,u_n182_multiplier,u_n182_sweep,u_n182_sweep_frequency,u_n182_offset,u_n182_offset_speed,u_n182_mapping,u_n182_rotation,u_n182_spin,u_n182_line_width,u_n182_softness,u_n182_halo_width,u_n182_halo_strength,u_n182_color_mode,u_n182_color_a,u_n182_color_b,u_n182_gain).color;
  fragColor=vec4(clamp(v182_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
