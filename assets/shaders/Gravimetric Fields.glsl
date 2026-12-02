#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Parametric Harmonic RGB Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Bipolar Distance Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Coordinate Feedback Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hopf Fibration Coordinate Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Logarithmic Spiral Coordinate Mapping 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Organic Coordinate Mutation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Toroidal Coordinate Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Perspective Ring Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Inversion 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Superformula Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Orthogonal Polynomial Response — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n29_red_bias = 5e-1;
const float u_n29_green_bias = 5e-1;
const float u_n29_blue_bias = 5e-1;
const float u_n29_red_amplitude = 5e-1;
const float u_n29_green_amplitude = 5e-1;
const float u_n29_blue_amplitude = 5e-1;
const float u_n29_red_frequency = 1e0;
const float u_n29_green_frequency = 1e0;
const float u_n29_blue_frequency = 1e0;
const float u_n29_red_phase = 0e0;
const float u_n29_green_phase = 1.2e2;
const float u_n29_blue_phase = 2.4e2;
const float u_n29_speed = 0e0;
const float u_n29_wave = 0e0;
const float u_n29_mode = 0e0;
const float u_n61_separation = 3.202381e0;
const float u_n61_orientation = -2.5714287e1;
const float u_n61_offset_a = 0e0;
const float u_n61_offset_b = 0e0;
const float u_n61_scale = 1e0;
const float u_n67_iterations = 8e0;
const float u_n67_scale = 2e1;
const float u_n67_strength = 1e0;
const float u_n67_speed = 1e0;
const float u_n88_scale = 1e0;
const float u_n88_phase_offset = 0e0;
const float u_n109_u_angular = 4e0;
const float u_n109_u_log = 1e0;
const float u_n109_v_angular = 1e0;
const float u_n109_v_log = -1e0;
const float u_n109_reference_radius = 1e0;
const float u_n109_radius_floor = 1e-4;
const float u_n109_u_speed = 1e-1;
const float u_n109_v_speed = 0e0;
const float u_n109_u_phase = 0e0;
const float u_n109_v_phase = 0e0;
const float u_n109_winding_mode = 0e0;
const float u_n109_log_interval = 1e0;
const float u_n109_angular_progression = 0e0;
const float u_n116_strength = 2.5e-1;
const float u_n116_frequency = 3e0;
const float u_n116_speed = 3e-1;
const float u_n116_phase = 0e0;
const float u_n150_major_radius = 2e0;
const float u_n150_axis = 2e0;
const float u_n150_major_offset = 0e0;
const float u_n150_minor_offset = 0e0;
const float u_n330_radius = 1e0;
const float u_n330_focal_length = 1e0;
const float u_n330_near_plane = 5e-2;
const float u_n366_radius = 1e0;
const float u_n366_center_x = 0e0;
const float u_n366_center_y = 0e0;
const float u_n366_center_z = 0e0;
const float u_n366_minimum_radius = 1e-1;
const float u_n368_symmetry = 4e0;
const float u_n368_a = 1e0;
const float u_n368_b = 1e0;
const float u_n368_n1 = 1e0;
const float u_n368_n2 = 2e0;
const float u_n368_n3 = 2e0;
const float u_n368_radius = 3e-1;
const float u_n368_orientation = 0e0;
const float u_n368_contour_width = 1e-2;
const float u_n425_family = 0e0;
const float u_n425_degree = 4e0;
const float u_n425_alpha = 0e0;
const float u_n425_beta = 0e0;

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
struct MakerB296ParametricHarmonicRgbPalette {vec3 color;vec3 raw;float luminance;};
MakerB296ParametricHarmonicRgbPalette maker_b296_parametric_harmonic_rgb_palette(float index,float time_offset,float frequency_multiplier,float red_bias,float green_bias,float blue_bias,float red_amplitude,float green_amplitude,float blue_amplitude,float red_frequency,float green_frequency,float blue_frequency,float red_phase,float green_phase,float blue_phase,float speed,float wave,float mode){
if((isnan(index)||isinf(index))||(isnan(time_offset)||isinf(time_offset))||(isnan(frequency_multiplier)||isinf(frequency_multiplier))||(isnan(red_bias)||isinf(red_bias))||(isnan(green_bias)||isinf(green_bias))||(isnan(blue_bias)||isinf(blue_bias))||(isnan(red_amplitude)||isinf(red_amplitude))||(isnan(green_amplitude)||isinf(green_amplitude))||(isnan(blue_amplitude)||isinf(blue_amplitude))||(isnan(red_frequency)||isinf(red_frequency))||(isnan(green_frequency)||isinf(green_frequency))||(isnan(blue_frequency)||isinf(blue_frequency))||(isnan(red_phase)||isinf(red_phase))||(isnan(green_phase)||isinf(green_phase))||(isnan(blue_phase)||isinf(blue_phase))||(isnan(speed)||isinf(speed))||(isnan(wave)||isinf(wave))||(isnan(mode)||isinf(mode)))return MakerB296ParametricHarmonicRgbPalette(vec3(0.0),vec3(0.0),0.0);
float t=clamp(index,-1e5,1e5)+clamp(time_offset,-1e6,1e6)*speed;vec3 a=vec3(red_bias,green_bias,blue_bias),b=vec3(red_amplitude,green_amplitude,blue_amplitude),f=vec3(red_frequency,green_frequency,blue_frequency),ph=vec3(red_phase,green_phase,blue_phase)/360.;vec3 angle=6.283185307*fract(f*t*clamp(frequency_multiplier,-32.,32.)+ph);vec3 raw=a+b*(wave<.5?cos(angle):sin(angle));vec3 color=mode<.5?clamp(raw,0.,1.):(mode<1.5?max(raw,0.):raw);return MakerB296ParametricHarmonicRgbPalette(color,raw,dot(color,vec3(.2126,.7152,.0722)));
}
vec2 maker_bdc(vec2 p,vec2 c,float sep,float angle,float oa,float ob,float s){float a=radians(angle);vec2 f=.5*sep*vec2(cos(a),sin(a));return s*(vec2(length(p-c-f),length(p-c+f))+vec2(oa,ob));}
vec2 maker_b392_bipolar(vec2 p,vec2 c,float sep,float angle){vec2 f=.5*sep*vec2(cos(radians(angle)),sin(radians(angle))),a=p-c-f,b=p-c+f;float la=length(a),lb=length(b);return vec2(la*lb>1e-12?atan(a.x*b.y-a.y*b.x,dot(a,b)):0.,log(max(lb,1e-6)/max(la,1e-6)));}
vec3 maker_independent_feedback(vec3 position,float time,float count,float scale,float strength,float speed){
  vec3 q=position;
  float phase=time*speed;
  int steps=int(clamp(floor(count+0.5),1.0,40.0));
  for(int k=0;k<40;k++){
    if(k>=steps)break;
    float angle=0.19+0.04*sin(phase*0.21+float(k)*0.3);
    float c=cos(angle),s=sin(angle);
    q.xy=mat2(c,-s,s,c)*q.xy;
    vec3 displacement=sin(q.yzx*1.7+vec3(0.0,1.9,3.8)+phase*0.17);
    q+=displacement*(0.18*strength/(1.0+0.12*float(k)));
  }
  return q/max(scale,0.001);
}
struct MakerTopology_hopf_fibration_coordinate_field_3d {vec3 base_direction; float longitude; float colatitude; float fiber_phase; float fiber_phase_valid; float stereographic_radius; float base_radius;};
MakerTopology_hopf_fibration_coordinate_field_3d maker_hopf_fibration_coordinate_field_3d(vec3 position,vec3 center,float scale,float phase_offset){
vec3 x=clamp((position-center)*scale,vec3(-1e6),vec3(1e6));float r2=dot(x,x),den=1.+r2;vec2 a=2.*x.xy/den,b=vec2(2.*x.z,r2-1.)/den;vec3 h=vec3(2.*dot(a,b),2.*(a.y*b.x-a.x*b.y),dot(a,a)-dot(b,b));float lon=length(h.xy)>1e-8?atan(h.y,h.x):0.;float valid=step(1e-6,length(a));float phase=valid>.5?atan(a.y,a.x)+phase_offset:0.;return MakerTopology_hopf_fibration_coordinate_field_3d(h,lon,acos(clamp(h.z,-1.,1.)),phase,valid,sqrt(r2),length(h));
}
struct MakerLogSpiralResult {vec2 p;float lr;float a;float r;float valid;float wi;float wp;};
MakerLogSpiralResult maker_log_spiral(vec2 p,vec2 center,float t,vec2 phase,float ua,float ul,float va,float vl,float refR,float floorR,float us,float vs,float up,float vp,float wm,float interval,float progression){
 MakerLogSpiralResult bad=MakerLogSpiralResult(vec2(0.0),0.0,0.0,0.0,0.0,0.0,0.0);
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(t)||isinf(t)||any(isnan(phase))||any(isinf(phase)))return bad;
 if(any(greaterThan(abs(p),vec2(1e8)))||any(greaterThan(abs(center),vec2(1e8)))||abs(t)>1e6||any(greaterThan(abs(phase),vec2(1e6))))return bad;
 vec2 q=p-center;float r=length(q);float rr=r/refR;float a=r>0.0?atan(q.y,q.x)/6.283185307179586:0.0;float lr=log(max(rr,floorR));
 float w=lr/max(interval,.001),wi=wm<.5?w:(wm<1.5?floor(w):(wm<2.5?ceil(w):floor(w+.5)));float aa=a+(wm<.5?0.0:wi*progression/360.0);
 vec2 mapped=vec2(ua*aa+ul*lr,va*aa+vl*lr)+vec2(up,vp)+phase+t*vec2(us,vs);
 return MakerLogSpiralResult(mapped,lr,a,r,rr>=floorR?1.0:0.0,wi,fract(w));
}
vec3 maker_bio_mutate(vec3 p,float strength,float frequency,float speed,float phase){
 vec3 q=p*max(frequency,0.001);float t=u_time*speed+phase;
 vec3 w=vec3(sin(q.y+0.61*q.z+t),sin(q.z-0.73*q.x+0.8*t),sin(q.x+0.47*q.y-0.6*t));
 return p+strength*w;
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
float maker_sf412a(float t,float m,float a,float b,float n1,float n2,float n3){float v=m*t*.25;float s=pow(abs(cos(v))/a,n2)+pow(abs(sin(v))/b,n3);return exp(clamp(-log(max(s,1e-12))/n1,-6.907755,6.907755));}
struct MakerShape0 {float radial_residual; float target_radius; float interior_mask; float angle; float contour;};
MakerShape0 maker_superformula_field_2d(vec2 position,vec2 center,float symmetry,float a,float b,float n1,float n2,float n3,float radius,float orientation,float contour_width){
vec2 q=clamp(position-center,vec2(-1e6),vec2(1e6));float r=length(q),t=r>1e-8?atan(q.y,q.x)-orientation:0.;t=mod(t+3.14159265,6.2831853)-3.14159265;float target=radius*maker_sf412a(t,symmetry,a,b,n1,n2,n3),d=r-target;return MakerShape0(d,target,step(d,0.),t,1.-smoothstep(0.,contour_width,abs(d)));
}
struct MakerI_orthogonal_polynomial_response {float value; float magnitude; float evaluated_argument; float valid;};
MakerI_orthogonal_polynomial_response maker_orthogonal_polynomial_response(float argument,float family,float degree,float alpha,float beta){
float x=clamp(argument,-1.,1.);if(family>1.5&&family<2.5)x=clamp(argument,-6.,6.);if(family>2.5&&family<3.5)x=clamp(argument,0.,24.);int n=int(clamp(floor(degree+.5),0.,16.));float a=1.,b=x;if(family>1.5&&family<2.5)b=2.*x;else if(family>2.5&&family<3.5)b=1.-x;else if(family>3.5)b=.5*(alpha-beta+(alpha+beta+2.)*x);for(int j=2;j<=16;j++){if(j>n)break;float k=float(j),c;if(family<.5)c=2.*x*b-a;else if(family<1.5)c=((2.*k-1.)*x*b-(k-1.)*a)/k;else if(family<2.5)c=2.*x*b-2.*(k-1.)*a;else if(family<3.5)c=((2.*k-1.-x)*b-(k-1.)*a)/k;else{float s=2.*k+alpha+beta;c=((s-1.)*(s*(s-2.)*x+alpha*alpha-beta*beta)*b-2.*(k+alpha-1.)*(k+beta-1.)*s*a)/(2.*k*(k+alpha+beta)*(s-2.));}a=b;b=c;}float v=n==0?1.:b;return MakerI_orthogonal_polynomial_response(v,abs(v),x,argument==x?1.:0.);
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
  float v109_p3=maker_log_spiral(maker_uv,vec2(0.0),(u_time+0.0),vec2(0.0),u_n109_u_angular,u_n109_u_log,u_n109_v_angular,u_n109_v_log,u_n109_reference_radius,u_n109_radius_floor,u_n109_u_speed,u_n109_v_speed,u_n109_u_phase,u_n109_v_phase,u_n109_winding_mode,u_n109_log_interval,u_n109_angular_progression).r;
  float v425_p3=maker_orthogonal_polynomial_response(v109_p3,u_n425_family,u_n425_degree,u_n425_alpha,u_n425_beta).valid;
  vec3 v366_p0=(vec3(u_n366_center_x,u_n366_center_y,u_n366_center_z) + (max(u_n366_radius,0.001)*max(u_n366_radius,0.001)) * ((vec3(maker_uv,0.0))-vec3(u_n366_center_x,u_n366_center_y,u_n366_center_z)) / max(dot(((vec3(maker_uv,0.0))-vec3(u_n366_center_x,u_n366_center_y,u_n366_center_z)),((vec3(maker_uv,0.0))-vec3(u_n366_center_x,u_n366_center_y,u_n366_center_z))),max(u_n366_minimum_radius,0.001)*max(u_n366_minimum_radius,0.001)));
  vec3 v150_p1=maker_tcm3(vec3(maker_uv,0.0),vec3(0.0),1.0,u_n150_major_radius,u_n150_axis,u_n150_major_offset,u_n150_minor_offset).toroidal;
  vec3 v67_p0=maker_independent_feedback(v150_p1,u_time,u_n67_iterations,u_n67_scale,u_n67_strength,u_n67_speed);
  float v88_p1=maker_hopf_fibration_coordinate_field_3d(v366_p0,v67_p0,u_n88_scale,u_n88_phase_offset).longitude;
  vec3 v116_p0=maker_bio_mutate(vec3(maker_uv,0.0),u_n116_strength,u_n116_frequency,u_n116_speed,u_n116_phase);
  vec2 v61_p5=maker_bdc(maker_uv,vec2(0.0),u_n61_separation,u_n61_orientation,u_n61_offset_a,u_n61_offset_b,u_n61_scale);
  vec2 v330_p0=(v116_p0.xy * u_n330_focal_length / max(v116_p0.z, u_n330_near_plane));
  float v368_p0=maker_superformula_field_2d(v330_p0,vec2(0.5),u_n368_symmetry,u_n368_a,u_n368_b,u_n368_n1,u_n368_n2,u_n368_n3,u_n368_radius,u_n368_orientation,u_n368_contour_width).radial_residual;
  vec3 v29_p1=maker_b296_parametric_harmonic_rgb_palette(v425_p3,v88_p1,v368_p0,u_n29_red_bias,u_n29_green_bias,u_n29_blue_bias,u_n29_red_amplitude,u_n29_green_amplitude,u_n29_blue_amplitude,u_n29_red_frequency,u_n29_green_frequency,u_n29_blue_frequency,u_n29_red_phase,u_n29_green_phase,u_n29_blue_phase,u_n29_speed,u_n29_wave,u_n29_mode).raw;
  fragColor=vec4(clamp(v29_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
