#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hexagonal Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Möbius Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multi-Scale Flow Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Chebyshev Voronoi Edge Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Vortex Vector Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n87_radius = 2e-1;
const float u_n110_a_real = 1e0;
const float u_n110_a_imaginary = 0e0;
const float u_n110_b_real = 0e0;
const float u_n110_b_imaginary = 0e0;
const float u_n110_c_real = 0e0;
const float u_n110_c_imaginary = 0e0;
const float u_n110_d_real = 1e0;
const float u_n110_d_imaginary = 0e0;
const float u_n110_denominator_floor = 1e-6;
const float u_n110_maximum_output = 1e4;
const float u_n113_primary_strength = 2.5e-1;
const float u_n113_secondary_strength = 1.5e-1;
const float u_n113_frequency = 1.5e0;
const float u_n113_detail_ratio = 1.65e0;
const float u_n113_speed = 3e-1;
const float u_n113_phase = 0e0;
const float u_n173_density = 5e0;
const float u_n173_jitter = 6.5e-1;
const float u_n173_motion = 0e0;
const float u_n173_speed = 7e-1;
const float u_n173_width = 1.2e-1;
const float u_n227_fx = 2e0;
const float u_n227_fy = 2e0;
const float u_n227_sx = 3e-1;
const float u_n227_sy = -2e-1;
const float u_n227_px = 0e0;
const float u_n227_py = 0e0;
const float u_n227_orientation = 0e0;
const float u_n227_rotation = 0e0;
const float u_n227_rotation_speed = 0e0;
const float u_n227_strength = 1e0;
const float u_n227_displacement = 2.5e-1;
const float u_n227_mode = 0e0;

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
struct MakerMobiusResult {vec2 p;float mag;float angle;float scale;float valid;};
vec2 maker_mobius_mul(vec2 a,vec2 b){return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);}
vec2 maker_mobius_coeff(vec2 a,vec2 fallback){return all(isnan(a))?fallback:a;}
MakerMobiusResult maker_mobius(vec2 z,vec2 a,vec2 b,vec2 c,vec2 d,float ar,float ai,float br,float bi,float cr,float ci,float dr,float di,float eps,float cap){
 MakerMobiusResult bad=MakerMobiusResult(vec2(0.0),0.0,0.0,0.0,0.0);
 a=maker_mobius_coeff(a,vec2(ar,ai));b=maker_mobius_coeff(b,vec2(br,bi));c=maker_mobius_coeff(c,vec2(cr,ci));d=maker_mobius_coeff(d,vec2(dr,di));
 if(any(isnan(z))||any(isinf(z))||any(isnan(a))||any(isinf(a))||any(isnan(b))||any(isinf(b))||any(isnan(c))||any(isinf(c))||any(isnan(d))||any(isinf(d)))return bad;
 if(any(greaterThan(abs(z),vec2(1e8))))return bad;
 float s=max(max(max(abs(a.x),abs(a.y)),max(abs(b.x),abs(b.y))),max(max(abs(c.x),abs(c.y)),max(abs(d.x),abs(d.y))));
 if(s<1e-30)return bad;a/=s;b/=s;c/=s;d/=s;
 vec2 det=maker_mobius_mul(a,d)-maker_mobius_mul(b,c);float dm=length(det);if(dm<=1e-12)return bad;
 vec2 den=maker_mobius_mul(c,z)+d;float dn=length(den);if(dn<eps)return bad;
 vec2 num=maker_mobius_mul(a,z)+b;vec2 p=maker_mobius_mul(num,vec2(den.x,-den.y)/dn)/dn;
 float m=length(p);float sc=dm/(dn*dn);float valid=1.0;
 if(m>cap){p*=cap/m;m=cap;valid=0.0;}if(sc>cap){sc=cap;valid=0.0;}
 return MakerMobiusResult(p,m,m>0.0?atan(p.y,p.x):0.0,sc,valid);
}
vec2 maker_multiscale_flow(vec2 p,float a,float b,float f,float ratio,float speed,float phase,float t){
 float w=max(abs(f),0.0001);
 vec2 q=p;
 q.x+=a*(0.72*sin(p.y*w+t*speed+phase)+0.28*sin((p.x+p.y)*w*0.73-t*speed*0.62+phase));
 q.y+=a*(0.72*sin(p.x*w-t*speed*0.86-phase)+0.28*cos((p.x-p.y)*w*0.81+t*speed*0.55));
 vec2 r=q;
 r.x+=b*sin(q.y*w*ratio+t*speed*0.78+phase);
 r.y+=b*cos(q.x*w*ratio-t*speed*0.72-phase);
 return r;
}
vec2 maker_cv2_hash(vec2 cell) {
    vec2 a = vec2(dot(cell, vec2(19.19, 83.17)), dot(cell, vec2(47.23, 11.71)));
    return fract(sin(a) * vec2(15427.37, 9237.13));
}
struct MakerCV388 {vec2 distances;vec2 feature;vec2 cell;};
MakerCV388 maker_cv2_full(vec2 position, float density, float jitter, float motion, float speed) {
    vec2 q = position * max(density, 0.001);
    vec2 base = floor(q);
    vec2 f = fract(q);
    vec2 feature=vec2(0.0),winner=base;
    float first = 1e6;
    float second = 1e6;
    float j = clamp(jitter, 0.0, 1.0);
    float a = clamp(motion, 0.0, 1.0) * 0.22;
    for (int y = -1; y <= 1; ++y) {
        for (int x = -1; x <= 1; ++x) {
            vec2 cellOffset = vec2(float(x), float(y));
            vec2 h = maker_cv2_hash(base + cellOffset);
            vec2 phase = 6.28318530718 * h;
            vec2 drift = a * sin(vec2(u_time * speed) + phase);
            vec2 site = cellOffset + vec2(0.5) + j * (h - vec2(0.5)) + drift;
            vec2 delta = abs(site - f);
            float d = max(delta.x, delta.y);
            if (d < first) { second = first; first = d; feature=base+site;winner=base+cellOffset; }
            else if (d < second) { second = d; }
        }
    }
    return MakerCV388(vec2(first,second),feature,winner);
}

vec2 maker_cv2_f12(vec2 p,float d,float j,float m,float s){return maker_cv2_full(p,d,j,m,s).distances;}
struct MakerPVFResult { vec2 v; float magnitude; vec2 direction; float potential; vec2 displaced; };
mat2 maker_pvf_rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
MakerPVFResult maker_pvf_eval(vec2 p,float offset,vec2 phase,float fx,float fy,float sx,float sy,float px,float py,float orientation,float rotation,float rotation_speed,float strength,float displacement,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(offset)||isinf(offset)||isnan(u_time)||isinf(u_time))return MakerPVFResult(vec2(0),0.0,vec2(0),0.0,vec2(0));
 p=clamp(p,vec2(-1e4),vec2(1e4));float t=clamp(u_time+offset,-1e5,1e5);mat2 r=maker_pvf_rot(radians(orientation));vec2 q=transpose(r)*p;vec2 k=vec2(fx,fy);vec2 a=k*q+vec2(sx,sy)*t+radians(vec2(px,py))+clamp(phase,vec2(-1e5),vec2(1e5));vec2 s=sin(a),c=cos(a);vec2 v=vec2(fy*s.x*c.y,-fx*c.x*s.y);float m=length(v);if(mode>=0.5)v=mode<1.5?(m>1e-6?v/m:vec2(0)):v/sqrt(1.0+m*m);v=r*maker_pvf_rot(radians(rotation+rotation_speed*t))*v*strength;m=length(v);return MakerPVFResult(v,m,m>1e-6?v/m:vec2(0),s.x*s.y,p+v*displacement);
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
  vec2 v227_p4=maker_pvf_eval(maker_uv,0.0,vec2(0.0),u_n227_fx,u_n227_fy,u_n227_sx,u_n227_sy,u_n227_px,u_n227_py,u_n227_orientation,u_n227_rotation,u_n227_rotation_speed,u_n227_strength,u_n227_displacement,u_n227_mode).displaced;
  vec2 v110_p0=maker_mobius(maker_uv,v227_p4,vec2(uintBitsToFloat(0x7fc00000u)),vec2(uintBitsToFloat(0x7fc00000u)),vec2(uintBitsToFloat(0x7fc00000u)),u_n110_a_real,u_n110_a_imaginary,u_n110_b_real,u_n110_b_imaginary,u_n110_c_real,u_n110_c_imaginary,u_n110_d_real,u_n110_d_imaginary,u_n110_denominator_floor,u_n110_maximum_output).p;
  vec2 v113_p0=maker_multiscale_flow(v110_p0,u_n113_primary_strength,u_n113_secondary_strength,u_n113_frequency,u_n113_detail_ratio,u_n113_speed,u_n113_phase,u_time);
  float v173_p3=(1.0-smoothstep(0.0,max(u_n173_width,0.0001),maker_cv2_f12(v113_p0,u_n173_density,u_n173_jitter,u_n173_motion,u_n173_speed).y-maker_cv2_f12(v113_p0,u_n173_density,u_n173_jitter,u_n173_motion,u_n173_speed).x));
  vec3 v87_p3=maker_hex_modulated_cube(v227_p4,u_n87_radius,v173_p3);
  fragColor=vec4(clamp(v87_p3,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
