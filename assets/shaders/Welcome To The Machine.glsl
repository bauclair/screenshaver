#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cell-Indexed Temporal Oscillator 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Generalized Curvilinear Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Strip-Indexed Coordinate Displacement 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Conoscopic Interference Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n4_cell_width = 2e-1;
const float u_n4_cell_height = 2e-1;
const float u_n4_frequency = 1e0;
const float u_n4_frequency_variation = 5e-1;
const float u_n4_phase_variation = 1e0;
const float u_n4_seed = 1e0;
const float u_n4_waveform = 0e0;
const float u_n126_family = 0e0;
const float u_n126_focal_distance = 2e-1;
const float u_n196_strip_width = 5e-2;
const float u_n196_orientation = 0e0;
const float u_n196_displacement_direction = 0e0;
const float u_n196_amplitude = 1e-1;
const float u_n196_random_influence = 6.5e-1;
const float u_n196_harmonic_frequency = 7e-1;
const float u_n196_secondary_frequency = 1.3e0;
const float u_n196_seed = 1e0;
const float u_n196_animation_speed = 1e0;
const float u_n196_edge_transition = 0e0;
const float u_n234_retardation_nm = 5e3;
const float u_n234_angular_scale = 1e0;
const float u_n234_axis_angle = 0e0;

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
vec2 maker_cto(vec2 p,float offset,float w,float h,float f,float fv,float pv,float seed,float mode){vec2 c=floor(p/vec2(w,h));float a=fract(sin(dot(c,vec2(83.7,149.3))+seed*.13)*43758.5453);float b=fract(sin(dot(c,vec2(213.1,57.9))+seed*.19)*19341.13);float clock=(u_time+offset)*f*(1.0+fv*(2.0*a-1.0))+pv*b;float t=fract(clock);float v=.5+.5*sin(6.2831853*t);if(mode>.5)v=1.0-abs(2.0*t-1.0);if(mode>1.5)v=t;if(mode>2.5)v=step(.5,t);if(mode>3.5){float n=floor(clock);float h0=fract(sin(dot(c,vec2(97.3,173.1))+seed*.17+n*41.73)*43758.5453);float h1=fract(sin(dot(c,vec2(97.3,173.1))+seed*.17+(n+1.)*41.73)*43758.5453);v=mode>4.5?mix(h0,h1,t*t*(3.-2.*t)):h0;}return vec2(v,t);}
struct MakerJ_generalized_curvilinear_coordinates_2d {vec2 coordinates; float first; float second; float metric_scale; float valid;};
MakerJ_generalized_curvilinear_coordinates_2d maker_generalized_curvilinear_coordinates_2d(vec2 position,float family,float focal_distance){
vec2 p=position;float a=focal_distance;vec2 q;float h;float valid=1.;if(any(isnan(p))||any(isinf(p))||length(p)>1e5)return MakerJ_generalized_curvilinear_coordinates_2d(vec2(0.),0.,0.,0.,0.);if(family<.5){float l=length(p+vec2(a,0.)),r=length(p-vec2(a,0.));q=vec2(acosh(max(1.,(l+r)/(2.*a))),acos(clamp((l-r)/(2.*a),-1.,1.)));if(p.y<0.)q.y=-q.y;h=a*length(vec2(sinh(q.x),sin(q.y)));}else if(family<1.5){float r=length(p);q=vec2(sqrt(max(0.,r+p.x)),sqrt(max(0.,r-p.x))*(p.y<0.?-1.:1.));h=length(q);}else{vec2 l=p+vec2(a,0.),r=p-vec2(a,0.);float dl=length(l),dr=length(r);if(min(dl,dr)<1e-8)return MakerJ_generalized_curvilinear_coordinates_2d(vec2(0.),0.,0.,0.,0.);q=vec2(log(dl/dr),atan(l.y,l.x)-atan(r.y,r.x));q.y=mod(q.y+3.14159265,6.2831853)-3.14159265;h=dl*dr/(2.*a);}if(h<1e-8)valid=0.;return MakerJ_generalized_curvilinear_coordinates_2d(q,q.x,q.y,h,valid);
}
struct Maker4063 {vec2 warped; vec2 displacement; float strip_index; float local_coordinate; float random_value; float harmonic_response; float applied_displacement;};
Maker4063 maker_strip_indexed_coordinate_displacement_2d(vec2 position,vec2 center,float progress,float amplitude_multiplier,float time_offset,float strip_width,float orientation,float displacement_direction,float amplitude,float random_influence,float harmonic_frequency,float secondary_frequency,float seed,float animation_speed,float edge_transition){
vec2 a=vec2(sin(orientation),cos(orientation)),b=vec2(a.y,-a.x);float q=clamp(dot(position-center,b)/strip_width,-1e7,1e7),idx=floor(q),f=fract(q),t=(u_time+time_offset)*animation_speed;float rv=0.,hv=0.,val=0.;for(int j=-1;j<=1;j++){float k=idx+float(j);float r=fract(sin(mod(k,65521.)*127.1+seed*31.7)*43758.5453)*2.-1.;float h=.5*(sin(k*harmonic_frequency+t)+sin(k*secondary_frequency-t));float w=j==0?1.:0.;if(edge_transition>0.){float l=.5*(1.-smoothstep(0.,edge_transition,f)),rr=.5*smoothstep(1.-edge_transition,1.,f);w=j<0?l:(j>0?rr:1.-l-rr);}rv+=w*r;hv+=w*h;}val=amplitude*clamp(progress,0.,1.)*clamp(amplitude_multiplier,-100.,100.)*mix(hv,rv,random_influence);vec2 d=(displacement_direction<.5?a:b)*val;return Maker4063(position+d,d,idx,f,rv,hv,val);
}
struct MakerAC_conoscopic_interference_field_2d{vec3 color;float intensity;float retardation;};
MakerAC_conoscopic_interference_field_2d maker_ac_conoscopic_interference_field_2d(vec2 position,float retardation_nm,float angular_scale,float axis_angle){
vec2 q=clamp(position,-100.,100.)*angular_scale;float r2=dot(q,q);float a=r2>1e-12?atan(q.y,q.x):0.;float opd=retardation_nm*r2/(1.+r2);float s=sin(2.*(a-radians(axis_angle)));vec3 v=sin(3.14159265*opd/vec3(650.,530.,450.));vec3 c=s*s*v*v;return MakerAC_conoscopic_interference_field_2d(c,dot(c,vec3(.2126,.7152,.0722)),opd);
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
  vec2 v126_p0=maker_generalized_curvilinear_coordinates_2d(maker_uv-vec2(0.5),u_n126_family,u_n126_focal_distance).coordinates;
  float v4_p0=maker_cto(v126_p0,0.0,u_n4_cell_width,u_n4_cell_height,u_n4_frequency,u_n4_frequency_variation,u_n4_phase_variation,u_n4_seed,u_n4_waveform).x;
  vec2 v196_p0=maker_strip_indexed_coordinate_displacement_2d(maker_uv,vec2(0.5),1.0,v4_p0,0.0,u_n196_strip_width,u_n196_orientation,u_n196_displacement_direction,u_n196_amplitude,u_n196_random_influence,u_n196_harmonic_frequency,u_n196_secondary_frequency,u_n196_seed,u_n196_animation_speed,u_n196_edge_transition).warped;
  vec3 v234_p0=maker_ac_conoscopic_interference_field_2d(v196_p0,u_n234_retardation_nm,u_n234_angular_scale,u_n234_axis_angle).color;
  fragColor=vec4(clamp(v234_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
