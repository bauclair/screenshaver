#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Look-at Camera Direction — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hexagonal Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hyperbolic Möbius Coordinate Transformation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Logarithmic Spherical Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multiscale Cyclic Vector Warp 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * RGB-to-Vector Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spatially Modulated Cell Displacement — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Stereographic Sphere Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Modular Cell Classification 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Great-Circle Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Trigonometric Interference Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Animated Polygon Sector Mask — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Orbital Path 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n14_fov = 6.776786e1;
const float u_n14_aspect = 1.889385e0;
const float u_n87_radius = 7.9517853e-1;
const float u_n89_a_real = 1e0;
const float u_n89_a_imaginary = 0e0;
const float u_n89_b_real = 0e0;
const float u_n89_b_imaginary = 0e0;
const float u_n89_c_real = 0e0;
const float u_n89_c_imaginary = 0e0;
const float u_n89_d_real = 1e0;
const float u_n89_d_imaginary = 0e0;
const float u_n89_axis = 1e0;
const float u_n89_denominator_floor = 1e-8;
const float u_n89_maximum_output = 1e4;
const float u_n108_radial_scale = 1e0;
const float u_n108_angular_scale = 1e0;
const float u_n108_radial_animation_speed = 5.8011025e-2;
const float u_n108_angular_animation_speed = 1.6574585e-1;
const float u_n108_logarithmic_twist = 8.8950276e-1;
const float u_n108_radius_floor = 1e-3;
const float u_n108_azimuth_offset = 0e0;
const float u_n108_polar_axis = 1e0;
const float u_n114_iterations = 2.6666667e0;
const float u_n114_frequency = 7.14125e0;
const float u_n114_frequency_multiplier = 2e0;
const float u_n114_amplitude = 5e-1;
const float u_n114_amplitude_multiplier = 3.9285713e-1;
const float u_n114_speed = 6.4285713e-1;
const float u_n114_phase_x = 0e0;
const float u_n114_phase_y = 0e0;
const float u_n114_phase_z = 0e0;
const float u_n114_permutation = 0e0;
const float u_n114_waveform = 0e0;
const float u_n139_x_red = 1e0;
const float u_n139_x_green = 0e0;
const float u_n139_x_blue = 0e0;
const float u_n139_y_red = 0e0;
const float u_n139_y_green = 1e0;
const float u_n139_y_blue = 0e0;
const float u_n139_x_bias = -5e-1;
const float u_n139_y_bias = -5e-1;
const float u_n139_strength = 1e0;
const float u_n139_maximum_displacement = 1e0;
const float u_n139_limiting_mode = 1e0;
const float u_n143_cell_size = 2e0;
const float u_n143_amplitude_x = 0e0;
const float u_n143_amplitude_y = 5e-1;
const float u_n143_amplitude_z = 0e0;
const float u_n143_spatial_frequency = 7e-1;
const float u_n143_speed = 2.3705721e-1;
const float u_n143_phase = 0e0;
const float u_n143_anchor_source = 0e0;
const float u_n143_radial_expansion = 0e0;
const float u_n143_expansion_mode = 0e0;
const float u_n143_displacement_combination = 0e0;
const float u_n147_radius = 1e0;
const float u_n147_axis = 1e0;
const float u_n147_pole = 0e0;
const float u_n147_plane_scale = 1e0;
const float u_n147_floor = 1e-6;
const float u_n147_cap = 1e4;
const float u_n210_cell_width = 2.5e-1;
const float u_n210_cell_height = 2.5e-1;
const float u_n210_x_weight = 1e0;
const float u_n210_y_weight = 1e0;
const float u_n210_class_count = 3e0;
const float u_n210_class_offset = 0e0;
const float u_n210_selected_class = 0e0;
const float u_n257_width = 2e0;
const float u_n257_softness = 1e0;
const float u_n257_extent = 0e0;
const float u_n271_primary_frequency = 1e0;
const float u_n271_secondary_frequency = 1.5e0;
const float u_n271_primary_function = 1e0;
const float u_n271_secondary_function = 1e0;
const float u_n271_rotation_x = 2.898017e1;
const float u_n271_rotation_y = -7.228046e1;
const float u_n271_rotation_z = 1.5e1;
const float u_n271_primary_speed = -1.6997167e-1;
const float u_n271_secondary_speed = -2.6628897e-2;
const float u_n271_phase_offset = 0e0;
const float u_n271_coordinate_relationship = 1e0;
const float u_n283_sectors = 1.2e1;
const float u_n283_radius = 7e-1;
const float u_n283_opening = 7.5e-1;
const float u_n283_pulse = 2e-1;
const float u_n283_speed = 0e0;
const float u_n283_rotation = 0e0;
const float u_n283_feather = 8e-3;
const float u_n367_radius = 3.0833333e0;
const float u_n367_inclination = 3e1;
const float u_n367_orbital_speed = -3.6e2;
const float u_n367_precession_speed = -1e1;
const float u_n367_wobble_amplitude = 1.8928572e1;
const float u_n367_wobble_frequency = 8.8095236e-1;
const float u_n367_initial_phase = -9.857143e1;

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
vec3 maker_look_at_camera_direction(vec3 eye,vec3 target,vec3 up,vec2 uv,float fov,float aspect){
 vec3 forward=target-eye;
 if(dot(forward,forward)<1e-10)forward=vec3(0.0,0.0,-1.0);
 forward=normalize(forward);
 vec3 upDir=dot(up,up)>1e-10?normalize(up):vec3(0.0,1.0,0.0);
 if(abs(dot(forward,upDir))>0.999)upDir=abs(forward.y)<0.9?vec3(0.0,1.0,0.0):vec3(1.0,0.0,0.0);
 vec3 right=normalize(cross(forward,upDir));
 vec3 cameraUp=cross(right,forward);
 float lens=tan(radians(clamp(fov,5.0,150.0))*0.5);
 vec2 screen=(uv*2.0-1.0)*vec2(clamp(aspect,0.25,4.0),1.0)*lens;
 return normalize(forward+right*screen.x+cameraUp*screen.y);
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
struct MakerB354LogarithmicSphericalCoordinates3D {vec3 transformed_coordinates;float radial_distance;float logarithmic_radius;float azimuth;float inclination;float twisted_azimuth;};
MakerB354LogarithmicSphericalCoordinates3D maker_b354_logarithmic_spherical_coordinates_3d(vec3 position,vec3 center,float time_offset,float scale_multiplier,float radial_scale,float angular_scale,float radial_animation_speed,float angular_animation_speed,float logarithmic_twist,float radius_floor,float azimuth_offset,float polar_axis,float tm){
vec3 p=(position-center)*scale_multiplier;if(polar_axis>.5)p=polar_axis<1.5?p.yzx:p.zxy;float r=length(p),rho=log(max(r,radius_floor)),a=length(p.xy)>1e-8?atan(p.y,p.x):0.,b=r>1e-8?acos(clamp(p.z/r,-1.,1.)):0.,t=tm+time_offset,tw=a+logarithmic_twist*rho+radians(azimuth_offset)+angular_animation_speed*t;return MakerB354LogarithmicSphericalCoordinates3D(vec3(radial_scale*rho-radial_animation_speed*t,angular_scale*b,angular_scale*tw),r,rho,a,b,tw);
}
struct MakerMCVW { vec3 warped; vec3 displacement; float magnitude; };
MakerMCVW maker_mcvw_eval(vec3 p,float t,float strength,vec3 phase,float count,float freq,float fm,float amp,float am,float speed,float px,float py,float pz,float perm,float wave){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(t)||isinf(t)||isnan(strength)||isinf(strength))return MakerMCVW(vec3(0),vec3(0),0.0);
 p=clamp(p,vec3(-1e4),vec3(1e4)); vec3 delta=vec3(0.0);
 phase=clamp(phase,vec3(-1e5),vec3(1e5))+radians(vec3(px,py,pz))+clamp(t,-1e5,1e5)*speed;
 int n=int(clamp(floor(count+0.5),1.0,8.0));
 float a=amp*clamp(strength,-4.0,4.0);
 for(int k=0;k<8;k++){
  if(k>=n)break;
  vec3 q=p+delta; vec3 v=perm<0.5?q.yzx:(perm<1.5?q.zxy:q);
  vec3 arg=v*freq+phase;
  delta+=a*(wave<0.5?sin(arg):cos(arg));
  freq=min(freq*fm,4096.0); a*=am;
 }
 return MakerMCVW(p+delta,delta,length(delta));
}
struct MakerB383RgbToVectorTransformation2D{vec2 displacement;float horizontal_displacement;float vertical_displacement;float magnitude;};
MakerB383RgbToVectorTransformation2D maker_b383_rgb_to_vector_transformation_2d(vec3 color,float strength_multiplier,float x_red,float x_green,float x_blue,float y_red,float y_green,float y_blue,float x_bias,float y_bias,float strength,float maximum_displacement,float limiting_mode){
vec3 v=clamp(color,-1e6,1e6);if(any(isnan(v)))v=vec3(0.0);float s=clamp(strength_multiplier,-100.0,100.0);if(isnan(s))s=0.0;vec2 d=(vec2(dot(v,vec3(x_red,x_green,x_blue)),dot(v,vec3(y_red,y_green,y_blue)))+vec2(x_bias,y_bias))*strength*s;float l=length(d);if(limiting_mode>1.5)d=clamp(d,-maximum_displacement,maximum_displacement);else if(limiting_mode>0.5&&l>maximum_displacement)d*=maximum_displacement/max(l,1e-20);return MakerB383RgbToVectorTransformation2D(d,d.x,d.y,length(d));
}
vec3 maker_cell_displacement(vec3 p,float t,float cellSize,vec3 amplitude,float frequency,float speed,float phase,vec3 anchor,float multiplier,float source){
 vec3 cell=floor(p/max(abs(cellSize),0.0001));
 if(source>=0.5)cell=anchor;
 float theta=dot(cell,vec3(0.754877666,1.324717957,0.569840291))*frequency+t*speed+phase;
 return multiplier*amplitude*vec3(sin(theta),sin(theta+2.094395102),sin(theta+4.188790205));
}
vec3 maker_cell_displacement_extended(vec3 p,float t,float cellSize,vec3 amplitude,float frequency,float speed,float phase,vec3 anchor,float multiplier,float source,vec3 center,float expansion,float mode,float combination){
 vec3 animated=vec3(0.0);
 if(combination<0.5 || combination>=1.5) animated=maker_cell_displacement(p,t,cellSize,amplitude,frequency,speed,phase,anchor,multiplier,source);
 if(combination>=1.5 || expansion==0.0) return animated;
 float size=max(abs(cellSize),0.0001);
 vec3 cellCenter=(floor(p/size)+vec3(0.5))*size;
 if(source>=0.5) cellCenter=anchor;
 vec3 delta=cellCenter-center;
 float e=clamp(expansion,-0.9,4.0);
 vec3 radial=delta*e;
 if(mode>=0.5){
  float r=length(delta);
  radial=vec3(0.0);
  if(r>0.000001) radial=(delta/r)*max(e,-0.9*r);
 }
 return animated+radial;
}
struct MakerSSP {vec3 sphere;vec2 plane;vec3 normal;float fv;float iv;};
vec3 maker_ssp_pack(vec3 p,float axis){return axis<0.5?p.zxy:(axis<1.5?p.yzx:p);}
vec3 maker_ssp_unpack(vec3 p,float axis){return axis<0.5?p.yzx:(axis<1.5?p.zxy:p);}
MakerSSP maker_ssp(vec2 plane,vec3 sphere,vec3 center,float radius,float axis,float pole,float scale,float eps,float cap){
 MakerSSP r=MakerSSP(vec3(0.0),vec2(0.0),vec3(0.0),0.0,0.0);if(any(isnan(center))||any(isinf(center))||any(greaterThan(abs(center),vec3(1e8))))return r;
 float signp=pole<0.5?1.0:-1.0;
 if(!any(isnan(plane))&&!any(isinf(plane))&&all(lessThanEqual(abs(plane),vec2(1e8)))){vec2 q=plane/scale;float d=dot(q,q);vec3 n=vec3(2.0*q,signp*(d-1.0))/(1.0+d);r.normal=maker_ssp_pack(n,axis);r.sphere=center+radius*r.normal;r.fv=1.0;}
 if(!any(isnan(sphere))&&!any(isinf(sphere))&&all(lessThanEqual(abs(sphere),vec3(1e8)))){vec3 q=maker_ssp_unpack(sphere-center,axis);float l=length(q);if(l>1e-12){q/=l;float den=1.0-signp*q.z;if(den>=eps){vec2 v=scale*q.xy/den;if(length(v)<=cap){r.plane=v;r.iv=1.0;}}}}
 return r;
}
struct MakerModularCell { float index; float normalized; float mask; vec2 cell; vec2 local; };
MakerModularCell maker_modular_cell(vec2 p, vec2 origin, vec2 size, vec2 weights, float count, float offset, float selected) {
    vec2 s = max(abs(size), vec2(0.001));
    vec2 q = (p-origin)/s;
    vec2 cell = floor(q);
    float n = clamp(floor(count+0.5),2.0,16.0);
    vec2 w = floor(weights+0.5);
    float index = mod(dot(mod(cell,vec2(n)),mod(w,vec2(n)))+mod(floor(offset+0.5),n),n);
    float target = mod(floor(selected+0.5),n);
    return MakerModularCell(index,index/(n-1.0),float(index==target),cell,(fract(q)-0.5)*s);
}
vec3 maker_great_circle(vec3 p,vec3 a,vec3 b,float width,float softness,float extent){
 float lp=length(p),la=length(a),lb=length(b);if(min(lp,min(la,lb))<1e-8)return vec3(0.0);
 p/=lp;a/=la;b/=lb;vec3 n=cross(a,b);float ln=length(n);if(ln<1e-6)return vec3(0.0);n/=ln;
 float sd=asin(clamp(dot(p,n),-1.0,1.0)),d=abs(sd);
 if(extent>=0.5){vec3 proj=p-n*dot(p,n);float l=length(proj);d=min(acos(clamp(dot(p,a),-1.0,1.0)),acos(clamp(dot(p,b),-1.0,1.0)));if(l>1e-6){vec3 q=proj/l;if(dot(cross(a,q),n)>=-1e-6&&dot(cross(q,b),n)>=-1e-6)d=abs(sd);}}
 return vec3(sd,d,1.0-smoothstep(radians(width),radians(width+softness),d));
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
// Independently designed polar-sector iris mask; no source-shader expressions reused.
vec4 maker_polygon_iris(vec2 p,float sectors,float radius,float opening,float pulse,float speed,float rotation,float feather){
 float count=clamp(floor(sectors+0.5),3.0,32.0);
 float tau=6.283185307179586;
 float wedge=tau/count;
 float angle=atan(p.y,p.x)-rotation;
 float sectorIndex=mod(floor((angle+0.5*wedge)/wedge),count);
 float localAngle=mod(angle+0.5*wedge,wedge)-0.5*wedge;
 float phase=0.5+0.5*sin(u_time*speed);
 float animated=clamp(opening+pulse*(2.0*phase-1.0),0.02,1.0);
 float halfWidth=0.5*wedge*animated;
 float edge=max(feather,0.0001);
 float radial=length(p);
 // A radial taper makes the aperture read as a polygonal shutter rather than a ring of rectangles.
 float taperedWidth=halfWidth*clamp(1.0-0.22*radial/max(radius,0.0001),0.15,1.0);
 float angularDistance=(abs(localAngle)-taperedWidth)*max(radial,0.025);
 float angularMask=1.0-smoothstep(-edge,edge,angularDistance);
 float radialMask=1.0-smoothstep(max(radius-edge,0.0),radius+edge,radial);
 float mask=clamp(angularMask*radialMask,0.0,1.0);
 vec2 sectorUV=vec2(localAngle/max(halfWidth,0.0001)*0.5+0.5,radial/max(radius,0.0001));
 return vec4(mask,sectorUV,sectorIndex);
}
struct MakerOrbit {vec3 p;vec3 radial;vec3 tangent;vec3 velocity;vec3 lateral;float speed;};
vec3 maker_orbit_rx(vec3 p,float a){return vec3(p.x,cos(a)*p.y-sin(a)*p.z,sin(a)*p.y+cos(a)*p.z);}
vec3 maker_orbit_rz(vec3 p,float a){return vec3(cos(a)*p.x-sin(a)*p.y,sin(a)*p.x+cos(a)*p.y,p.z);}
MakerOrbit maker_orbit(float t,vec3 c,float r,float inc,float os,float ps,float wa,float wf,float phase){r=clamp(r,0.0,20.0);float w=radians(os),v=radians(ps),k=6.28318530718*wf,a=w*t+radians(phase),b=radians(wa)*sin(k*t),bd=radians(wa)*k*cos(k*t);vec3 u=vec3(cos(a)*cos(b),sin(a)*cos(b),sin(b));vec3 du=w*vec3(-sin(a)*cos(b),cos(a)*cos(b),0.0)+bd*vec3(-cos(a)*sin(b),-sin(a)*sin(b),cos(b));vec3 n=maker_orbit_rz(maker_orbit_rx(u,radians(inc)),v*t);vec3 vel=r*(maker_orbit_rz(maker_orbit_rx(du,radians(inc)),v*t)+v*cross(vec3(0,0,1),n));float s=length(vel);vec3 tangent=s>1e-8?vel/s:normalize(cross(abs(n.z)<0.9?vec3(0,0,1):vec3(1,0,0),n));return MakerOrbit(c+r*n,n,tangent,vel,normalize(cross(n,tangent)),s);}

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
  vec3 v143_p0=(vec3(maker_uv,0.0)+maker_cell_displacement_extended(vec3(maker_uv,0.0),u_time,u_n143_cell_size,vec3(u_n143_amplitude_x,u_n143_amplitude_y,u_n143_amplitude_z),u_n143_spatial_frequency,u_n143_speed,u_n143_phase,vec3(0.0),1.0,u_n143_anchor_source,vec3(0.0),u_n143_radial_expansion,u_n143_expansion_mode,u_n143_displacement_combination));
  vec3 v147_p0=maker_ssp(maker_uv,vec3(0.0,-1.0,0.0),v143_p0,u_n147_radius,u_n147_axis,u_n147_pole,u_n147_plane_scale,u_n147_floor,u_n147_cap).sphere;
  vec3 v114_p0=maker_mcvw_eval(vec3(maker_uv,0.0),u_time+0.0,1.0,vec3(0.0),u_n114_iterations,u_n114_frequency,u_n114_frequency_multiplier,u_n114_amplitude,u_n114_amplitude_multiplier,u_n114_speed,u_n114_phase_x,u_n114_phase_y,u_n114_phase_z,u_n114_permutation,u_n114_waveform).warped;
  vec3 v14_p1=v147_p0;
  vec3 v367_p4=maker_orbit(u_time+0.0,v14_p1,u_n367_radius+0.0,u_n367_inclination,u_n367_orbital_speed,u_n367_precession_speed,u_n367_wobble_amplitude,u_n367_wobble_frequency,u_n367_initial_phase).lateral;
  vec2 v283_p1=maker_polygon_iris(maker_uv,u_n283_sectors,u_n283_radius,u_n283_opening,u_n283_pulse,u_n283_speed,u_n283_rotation,u_n283_feather).yz;
  float v257_p1=maker_great_circle(vec3(maker_uv,0.0),vec3(1.0,0.0,0.0),vec3(0.0,1.0,0.0),u_n257_width,u_n257_softness,u_n257_extent).y;
  vec2 v139_p0=maker_b383_rgb_to_vector_transformation_2d(vec3(0.5),v257_p1,u_n139_x_red,u_n139_x_green,u_n139_x_blue,u_n139_y_red,u_n139_y_green,u_n139_y_blue,u_n139_x_bias,u_n139_y_bias,u_n139_strength,u_n139_maximum_displacement,u_n139_limiting_mode).displacement;
  float v108_p2=maker_b354_logarithmic_spherical_coordinates_3d(vec3(maker_uv,0.0),vec3(0.0),0.0,1.0,u_n108_radial_scale,u_n108_angular_scale,u_n108_radial_animation_speed,u_n108_angular_animation_speed,u_n108_logarithmic_twist,u_n108_radius_floor,u_n108_azimuth_offset,u_n108_polar_axis,u_time).logarithmic_radius;
  vec2 v87_p0=(maker_uv-maker_hex_modulated_center(maker_uv,u_n87_radius,v108_p2));
  vec2 v210_p4=maker_modular_cell(v87_p0,vec2(0.0),vec2(u_n210_cell_width,u_n210_cell_height),vec2(u_n210_x_weight,u_n210_y_weight),u_n210_class_count,u_n210_class_offset,u_n210_selected_class).local;
  float v89_p1=maker_hmb(vec3(maker_uv.x,1.0,maker_uv.y),v283_p1,v139_p0,vec2(uintBitsToFloat(0x7fc00000u)),v210_p4,u_n89_a_real,u_n89_a_imaginary,u_n89_b_real,u_n89_b_imaginary,u_n89_c_real,u_n89_c_imaginary,u_n89_d_real,u_n89_d_imaginary,u_n89_axis,u_n89_denominator_floor,u_n89_maximum_output).scale;
  vec3 v271_p3=maker_interference_components(v367_p4,u_time,v89_p1,0.0,u_n271_primary_frequency,u_n271_secondary_frequency,u_n271_primary_function,u_n271_secondary_function,u_n271_rotation_x,u_n271_rotation_y,u_n271_rotation_z,u_n271_primary_speed,u_n271_secondary_speed,u_n271_phase_offset,u_n271_coordinate_relationship);
  fragColor=vec4(clamp(v271_p3,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
