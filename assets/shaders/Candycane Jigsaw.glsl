#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Primary Spectrum Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * XYZ and Linear RGB Conversion — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Harmonic Revolution Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hyperbolic Möbius Coordinate Transformation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polygonal Revolution Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Toroidal Coordinate Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Triplanar Projection Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Chebyshev Voronoi Edge Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Dielectric Refraction Direction 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Differential Harmonic Path 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Euclidean Box Distance Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * 3-Axis Rotation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Two-Bone Joint Solver 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n30_scale = 1e0;
const float u_n30_offset = 0e0;
const float u_n30_speed = 0e0;
const vec3 u_n30_color_a = vec3(7.799524e-1,8.5653114e-1,8.489683e-1);
const vec3 u_n30_color_b = vec3(6.6004455e-1,8.208963e-2,2.2421843e-1);
const vec3 u_n30_color_c = vec3(2.8280365e-1,3.570226e-1,5.569239e-1);
const vec3 u_n30_color_d = vec3(8.0056834e-1,5.324149e-1,8.3091396e-1);
const vec3 u_n30_color_e = vec3(4.6951348e-1,1.6076732e-1,6.2099206e-1);
const float u_n42_conversion_direction = 0e0;
const float u_n42_rgb_color_space = 0e0;
const float u_n42_output_range = 0e0;
const float u_n42_intensity = 1e0;
const float u_n86_major_radius = 1.5e0;
const float u_n86_radial_amplitude = 2.5e-1;
const float u_n86_radial_lobes = 3e0;
const float u_n86_axial_amplitude = 4e-1;
const float u_n86_axial_lobes = 3e0;
const float u_n86_radial_phase = 0e0;
const float u_n86_axial_phase = 0e0;
const float u_n86_cross_section_twists = 2e0;
const float u_n86_revolution_speed = 2.5e-1;
const float u_n86_twist_animation_speed = 0e0;
const float u_n86_rotation_axis = 1e0;
const float u_n89_a_real = 1e0;
const float u_n89_a_imaginary = 0e0;
const float u_n89_b_real = 0e0;
const float u_n89_b_imaginary = 0e0;
const float u_n89_c_real = 0e0;
const float u_n89_c_imaginary = 0e0;
const float u_n89_d_real = 1e0;
const float u_n89_d_imaginary = 0e0;
const float u_n89_axis = 1e0;
const float u_n89_denominator_floor = 1e-6;
const float u_n89_maximum_output = 1e4;
const float u_n125_polygon_sides = 6e0;
const float u_n125_major_radius = 1e0;
const float u_n125_orientation = 0e0;
const float u_n125_circular_blend = 0e0;
const float u_n125_cross_section_twist = 0e0;
const float u_n125_twist_animation_speed = 0e0;
const float u_n125_rotation_axis = 2e0;
const float u_n150_major_radius = 2e0;
const float u_n150_axis = 2e0;
const float u_n150_major_offset = 0e0;
const float u_n150_minor_offset = 0e0;
const float u_n153_scale = 1e0;
const float u_n153_sharpness = 2e0;
const float u_n153_bias = 0e0;
const float u_n153_orientation = 0e0;
const float u_n153_coordinate_weighting = 0e0;
const float u_n173_density = 5e0;
const float u_n173_jitter = 6.5e-1;
const float u_n173_motion = 0e0;
const float u_n173_speed = 7e-1;
const float u_n173_width = 1.2e-1;
const float u_n303_exterior = 1e0;
const float u_n303_interior = 1.5e0;
const float u_n303_mode = 0e0;
const float u_n304_horizontal_amplitude = 1e0;
const float u_n304_vertical_amplitude = 7e-1;
const float u_n304_horizontal_frequency = 3e-1;
const float u_n304_vertical_frequency = 4e-1;
const float u_n304_horizontal_phase = 0e0;
const float u_n304_vertical_phase = 0e0;
const float u_n304_longitudinal_scale = 1e0;
const float u_n304_animation_speed = 0e0;
const float u_n304_longitudinal_axis = 2e0;
const float u_n309_hx = 5e-1;
const float u_n309_hy = 5e-1;
const float u_n309_hz = 5e-1;
const float u_n349_xy = 0e0;
const float u_n349_yz = 0e0;
const float u_n349_xz = 0e0;
const float u_n349_speed = 0e0;
const float u_n381_first_length = 7.5e-1;
const float u_n381_second_length = 6.5e-1;
const float u_n381_bend_orientation = 0e0;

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
vec3 maker_primary_spectrum_palette(float phase,float scale,float offset,float speed,vec3 a,vec3 b,vec3 c,vec3 d,vec3 e){
 float x=fract(phase*scale+offset+u_time*speed)*5.0;
 float i=floor(x);
 float f=fract(x);f=f*f*(3.0-2.0*f);
 if(i<1.0)return mix(a,b,f);
 if(i<2.0)return mix(b,c,f);
 if(i<3.0)return mix(c,d,f);
 if(i<4.0)return mix(d,e,f);
 return mix(e,a,f);
}

struct MakerB309XyzLinearRgbConversion {vec3 converted_components;vec3 raw_components;float luminance;float gamut_mask;};
MakerB309XyzLinearRgbConversion maker_b309_xyz_linear_rgb_conversion(vec3 color_components,float intensity_multiplier,float conversion_direction,float rgb_color_space,float output_range,float intensity,float tm){
mat3 m=mat3(.4123908,.2126390,.0193308,.3575843,.7151687,.1191948,.1804808,.0721923,.9505322);if(rgb_color_space>.5)m=mat3(.4865709,.2289746,0.,.2656677,.6917385,.0451134,.1982173,.0792869,1.0439444);if(rgb_color_space>1.5)m=mat3(.636958,.2627002,0.,.1446169,.6779981,.0280727,.168881,.0593017,1.0609851);vec3 q=clamp(color_components,-1e10,1e10)*intensity*clamp(intensity_multiplier,0.,100.);if(any(isnan(q)))q=vec3(0);vec3 xyz=conversion_direction<.5?q:m*q;vec3 rgb=conversion_direction<.5?inverse(m)*q:q;vec3 raw=conversion_direction<.5?rgb:xyz;float mask=all(greaterThanEqual(rgb,vec3(-1e-6)))&&all(lessThanEqual(rgb,vec3(1.000001)))?1.:0.;vec3 outv=output_range<.5?raw:(output_range<1.5?max(raw,vec3(0)):clamp(raw,0.,1.));return MakerB309XyzLinearRgbConversion(outv,raw,xyz.y,mask);
}
struct MakerB336HarmonicRevolutionCoordinates3D {vec2 cross_section_coordinates;vec3 transformed_position;float angular_coordinate;float centerline_radius;float centerline_height;float twist_angle;};
MakerB336HarmonicRevolutionCoordinates3D maker_b336_harmonic_revolution_coordinates_3d(vec3 position,vec3 center,float time_offset,float scale_multiplier,float major_radius,float radial_amplitude,float radial_lobes,float axial_amplitude,float axial_lobes,float radial_phase,float axial_phase,float cross_section_twists,float revolution_speed,float twist_animation_speed,float rotation_axis,float tm){
vec3 p=position-center;if(rotation_axis<.5)p=p.yzx;else if(rotation_axis<1.5)p=p.zxy;float t=tm+time_offset;float a=length(p.xy)>1e-8?atan(p.y,p.x):0.;float b=a-t*revolution_speed;float s=max(abs(scale_multiplier),.0001);float r=max(.0001,(major_radius+radial_amplitude*cos(round(radial_lobes)*b+radians(radial_phase)))*s);float h=axial_amplitude*s*sin(round(axial_lobes)*b+radians(axial_phase));float tw=round(cross_section_twists)*b+t*twist_animation_speed;vec2 q=vec2(length(p.xy)-r,p.z-h);q=mat2(cos(tw),sin(tw),-sin(tw),cos(tw))*q;return MakerB336HarmonicRevolutionCoordinates3D(q,vec3(q,a),a,r,h,tw);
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

struct MakerB321PolygonalRevolutionCoordinates3D {vec2 cross_section_coordinates;vec3 transformed_position;float polygonal_radius;float circular_radius;float angular_coordinate;float sector_index;};
MakerB321PolygonalRevolutionCoordinates3D maker_b321_polygonal_revolution_coordinates_3d(vec3 position,vec3 center,float time_offset,float scale_multiplier,float polygon_sides,float major_radius,float orientation,float circular_blend,float cross_section_twist,float twist_animation_speed,float rotation_axis,float tm){
vec3 q=(position-center)*max(0.,scale_multiplier);if(rotation_axis<.5)q=q.yzx;else if(rotation_axis<1.5)q=q.zxy;float r=length(q.xy);float a=r>1e-8?atan(q.y,q.x):0.;float n=clamp(round(polygon_sides),3.,32.);float period=6.283185307/n;float angle=mod(a-radians(orientation),6.283185307);float idx=floor((angle+.5*period)/period);float delta=angle-idx*period;float rp=r*cos(delta);vec2 v=vec2(mix(rp,r,circular_blend)-major_radius,q.z);float t=cross_section_twist*a+twist_animation_speed*(tm+time_offset);v=mat2(cos(t),sin(t),-sin(t),cos(t))*v;return MakerB321PolygonalRevolutionCoordinates3D(v,vec3(v,a),rp,r,a,mod(idx,n));
}
struct MakerTCM3 {vec2 cross_section;vec3 toroidal;vec3 centerline;};
MakerTCM3 maker_tcm3(vec3 p,vec3 c,float mult,float radius,float axis,float mo,float mi){
 if(any(isnan(p))||any(isinf(p)))p=vec3(0.0);
 if(any(isnan(c))||any(isinf(c)))c=vec3(0.0);
 if(isnan(mult)||isinf(mult))mult=1.0;
 c=clamp(c,vec3(-1e6),vec3(1e6));vec3 v=clamp(p,vec3(-1e6),vec3(1e6))-c;
 vec3 q=axis<0.5?v.yzx:(axis<1.5?v.zxy:v);
 float r=clamp(radius*clamp(mult,0.0,100.0),0.001,10000.0),rho=length(q.xy);
 vec2 radial=rho>1e-8?q.xy/rho:vec2(1.0,0.0);
 vec2 cs=vec2(rho-r,q.z);float d=length(cs);
 float a=rho>1e-8?atan(radial.y,radial.x):0.0;
 float b=d>1e-8?atan(cs.y,cs.x):0.0;
 vec3 line=vec3(radial*r,0.0);line=axis<0.5?line.zxy:(axis<1.5?line.yzx:line);
 const float tau=6.28318530718;const float pi=3.14159265359;
 a=mod(a+radians(mo)+pi,tau)-pi;b=mod(b+radians(mi)+pi,tau)-pi;
 return MakerTCM3(cs,vec3(a,b,d),c+line);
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
vec3 maker_dr3_unit(vec3 v){if(any(isnan(v))||any(isinf(v)))return vec3(0.0);float m=max(max(abs(v.x),abs(v.y)),abs(v.z));if(m==0.0)return vec3(0.0);v/=m;return v*inversesqrt(dot(v,v));}
vec4 maker_dr3_eval(vec3 d,vec3 n,float ext,float interior,float mode){d=maker_dr3_unit(d);n=maker_dr3_unit(n);if(dot(d,d)==0.0||dot(n,n)==0.0)return vec4(0.0);bool entering=mode<0.5?dot(d,n)<=0.0:mode<1.5; if(dot(d,n)>0.0)n=-n;float eta=entering?ext/interior:interior/ext;float c=clamp(-dot(d,n),0.0,1.0);float k=1.0-eta*eta*(1.0-c*c);if(k<0.0)return vec4(0.0,0.0,0.0,1.0);return vec4(maker_dr3_unit(eta*d+(eta*c-sqrt(k))*n),0.0);}
vec3 maker_dr3_reflect(vec3 d,vec3 n){d=maker_dr3_unit(d);n=maker_dr3_unit(n);if(dot(n,n)==0.0)return vec3(0.0);return reflect(d,n);}
vec3 maker_dr3_effective(vec3 d,vec3 n,float a,float b,float m){vec4 r=maker_dr3_eval(d,n,a,b,m);return r.w>0.5?maker_dr3_reflect(d,n):r.xyz;}
struct MakerB315DifferentialHarmonicPath3D {vec3 position;vec3 first_derivative;vec3 second_derivative;vec3 unit_tangent;float curvature;float parameter_speed;};
MakerB315DifferentialHarmonicPath3D maker_b315_differential_harmonic_path_3d(float path_parameter,vec3 origin,float time_offset,float horizontal_amplitude,float vertical_amplitude,float horizontal_frequency,float vertical_frequency,float horizontal_phase,float vertical_phase,float longitudinal_scale,float animation_speed,float longitudinal_axis,float tm){
float s=clamp(path_parameter,-1e6,1e6);float t=animation_speed*(tm+time_offset);float a=horizontal_frequency*s+radians(horizontal_phase)+t,b=vertical_frequency*s+radians(vertical_phase)+t;vec3 p=vec3(horizontal_amplitude*sin(a),vertical_amplitude*sin(b),longitudinal_scale*s);vec3 d=vec3(horizontal_amplitude*horizontal_frequency*cos(a),vertical_amplitude*vertical_frequency*cos(b),longitudinal_scale);vec3 dd=vec3(-horizontal_amplitude*horizontal_frequency*horizontal_frequency*sin(a),-vertical_amplitude*vertical_frequency*vertical_frequency*sin(b),0.);if(longitudinal_axis<.5){p=p.zxy;d=d.zxy;dd=dd.zxy;}else if(longitudinal_axis<1.5){p=p.yzx;d=d.yzx;dd=dd.yzx;}float speed=length(d);return MakerB315DifferentialHarmonicPath3D(p+origin,d,dd,d/max(speed,1e-8),length(cross(d,dd))/max(speed*speed*speed,1e-12),speed);
}
struct MakerEBoxResult { float distance; float surface; float depth; float mask; };
MakerEBoxResult maker_ebox_eval(vec3 p,vec3 c,float scale,float hx,float hy,float hz){
 if(any(isnan(p))||any(isinf(p))||any(isnan(c))||any(isinf(c))||isnan(scale)||isinf(scale))return MakerEBoxResult(0.0,0.0,0.0,0.0);
 vec3 halfsize=vec3(hx,hy,hz)*clamp(scale,0.0001,100.0);
 vec3 local=abs(clamp(p,vec3(-1e10),vec3(1e10))-clamp(c,vec3(-1e10),vec3(1e10)));
 vec3 excess=max(local-halfsize,vec3(0.0));
 float clearance=min(halfsize.x-local.x,min(halfsize.y-local.y,halfsize.z-local.z));
 float d=clearance>=0.0?-clearance:length(excess);
 return MakerEBoxResult(d,abs(d),max(-d,0.0),d<=0.0?1.0:0.0);
}
struct MakerJoint {vec3 joint;vec3 end;vec3 first;vec3 second;float reachable;float error;};
MakerJoint maker_joint(vec3 p,vec3 target,vec3 bend,float a,float b,float mode){a=clamp(a,0.001,20.0);b=clamp(b,0.001,20.0);vec3 delta=target-p;float raw=length(delta),l=clamp(raw,abs(a-b),a+b);vec3 u=raw>1e-8?delta/raw:vec3(1,0,0);vec3 n=bend-u*dot(bend,u);if(length(n)<1e-8){vec3 axis=abs(u.y)<0.9?vec3(0,1,0):vec3(0,0,1);n=axis-u*dot(axis,u);}n=normalize(n)*(mode<0.5?1.0:-1.0);float x=l>1e-8?0.5*(l+(a-b)*(a+b)/l):0.0;float h=sqrt(max(0.0,a*a-x*x));vec3 j=p+x*u+h*n,e=p+l*u;return MakerJoint(j,e,normalize(j-p),normalize(e-j),raw>=abs(a-b)&&raw<=a+b?1.0:0.0,length(e-target));}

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
  vec3 v42_p0=maker_b309_xyz_linear_rgb_conversion(vec3(0.5),1.0,u_n42_conversion_direction,u_n42_rgb_color_space,u_n42_output_range,u_n42_intensity,u_time).converted_components;
  vec3 v304_p3=maker_b315_differential_harmonic_path_3d(0.0,v42_p0,0.0,u_n304_horizontal_amplitude,u_n304_vertical_amplitude,u_n304_horizontal_frequency,u_n304_vertical_frequency,u_n304_horizontal_phase,u_n304_vertical_phase,u_n304_longitudinal_scale,u_n304_animation_speed,u_n304_longitudinal_axis,u_time).unit_tangent;
  float v309_p1=maker_ebox_eval(vec3(0.0),vec3(0.0),1.0,u_n309_hx,u_n309_hy,u_n309_hz).surface;
  vec3 v150_p1=maker_tcm3(v304_p3,vec3(0.0),v309_p1,u_n150_major_radius,u_n150_axis,u_n150_major_offset,u_n150_minor_offset).toroidal;
  vec2 v173_p5=(maker_cv2_full(maker_uv,u_n173_density,u_n173_jitter,u_n173_motion,u_n173_speed).feature/max(u_n173_density,0.001)-maker_uv);
  vec3 v303_p1=maker_dr3_reflect(normalize(vec3(maker_uv,1.0)),vec3(0,0,-1));
  vec3 v125_p1=maker_b321_polygonal_revolution_coordinates_3d(vec3(maker_uv,0.0),vec3(0),0.0,1.0,u_n125_polygon_sides,u_n125_major_radius,u_n125_orientation,u_n125_circular_blend,u_n125_cross_section_twist,u_n125_twist_animation_speed,u_n125_rotation_axis,u_time).transformed_position;
  vec3 v381_p0=maker_joint(v125_p1,vec3(1.0,0.0,0.0),vec3(0.0,1.0,0.0),u_n381_first_length*1.0,u_n381_second_length*1.0,u_n381_bend_orientation).joint;
  float v153_p5=maker_tpc_eval(vec3(maker_uv,0.0),vec3(0.0,0.0,1.0),1.0,u_n153_scale,u_n153_sharpness,u_n153_bias,u_n153_orientation,u_n153_coordinate_weighting).wy;
  vec2 v86_p0=maker_b336_harmonic_revolution_coordinates_3d(v303_p1,v381_p0,v153_p5,1.0,u_n86_major_radius,u_n86_radial_amplitude,u_n86_radial_lobes,u_n86_axial_amplitude,u_n86_axial_lobes,u_n86_radial_phase,u_n86_axial_phase,u_n86_cross_section_twists,u_n86_revolution_speed,u_n86_twist_animation_speed,u_n86_rotation_axis,u_time).cross_section_coordinates;
  float v89_p1=maker_hmb(v150_p1,vec2(uintBitsToFloat(0x7fc00000u)),vec2(uintBitsToFloat(0x7fc00000u)),v173_p5,v86_p0,u_n89_a_real,u_n89_a_imaginary,u_n89_b_real,u_n89_b_imaginary,u_n89_c_real,u_n89_c_imaginary,u_n89_d_real,u_n89_d_imaginary,u_n89_axis,u_n89_denominator_floor,u_n89_maximum_output).scale;
  float v349_p0=v89_p1;
  vec3 v30_p0=maker_primary_spectrum_palette(v349_p0,u_n30_scale,u_n30_offset,u_n30_speed,u_n30_color_a,u_n30_color_b,u_n30_color_c,u_n30_color_d,u_n30_color_e);
  fragColor=vec4(clamp(v30_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
