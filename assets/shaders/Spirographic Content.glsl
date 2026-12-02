#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Partial Revolution Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Harmonic Radial Curve Accumulation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Ray–Finite Cylinder Intersection 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n118_major_radius = 1e0;
const float u_n118_revolution_extent = 2.4e2;
const float u_n118_revolution_orientation = 0e0;
const float u_n118_orientation_animation_speed = 0e0;
const float u_n118_extent_oscillation = 0e0;
const float u_n118_extent_animation_speed = 5e-1;
const float u_n118_cross_section_rotation = 0e0;
const float u_n118_cross_section_animation_speed = 0e0;
const float u_n118_rotation_axis = 0e0;
const float u_n193_radius = 4.5e-1;
const float u_n193_amplitude = 2e-1;
const float u_n193_frequency = 5e0;
const float u_n193_phase = 0e0;
const float u_n193_speed = 3e-1;
const float u_n193_width = 1.2e-2;
const float u_n193_softness = 8e-3;
const float u_n193_count = 1.2e1;
const float u_n193_spacing = 5e-1;
const float u_n193_hue_cycles = 1e0;
const float u_n193_gain = 6e-1;
const float u_n343_radius = 1e0;
const float u_n343_half_height = 5e-1;
const float u_n343_tolerance = 1e-6;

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
struct MakerB362PartialRevolutionCoordinates3D {vec2 cross_section_coordinates;float angular_coordinate;float clamped_angular_coordinate;float angular_interior_mask;float end_cap_plane_distance;vec3 closest_sweep_center;vec3 sweep_tangent;float normalized_sweep_position;};
MakerB362PartialRevolutionCoordinates3D maker_b362_partial_revolution_coordinates_3d(vec3 position,vec3 center,float time_offset,float radius_multiplier,float major_radius,float revolution_extent,float revolution_orientation,float orientation_animation_speed,float extent_oscillation,float extent_animation_speed,float cross_section_rotation,float cross_section_animation_speed,float rotation_axis,float tm){
vec3 p=position-center;if(rotation_axis<.5)p=p.xzy;else if(rotation_axis<1.5)p=p.yzx;float t=tm+time_offset,R=max(.0001,major_radius*abs(radius_multiplier)),o=radians(revolution_orientation)+t*orientation_animation_speed,h=.5*radians(clamp(revolution_extent+extent_oscillation*sin(t*extent_animation_speed),1.,360.)),a=length(p.xy)>1e-8?atan(p.y,p.x):o,rel=mod(a-o+3.14159265,6.2831853)-3.14159265,cl=clamp(rel,-h,h),ang=o+cl;vec2 n=vec2(cos(ang),sin(ang)),v=vec2(-n.y,n.x);vec2 q=vec2(dot(p.xy,n)-R,p.z);float b=radians(cross_section_rotation)+t*cross_section_animation_speed;q=mat2(cos(b),sin(b),-sin(b),cos(b))*q;float cap=h>=3.14159?0.:length(p.xy)*sin(clamp(abs(rel)-h,-1.5707963,1.5707963));vec3 c=vec3(R*n,0.),tanv=vec3(v,0.);if(rotation_axis<.5){c=c.xzy;tanv=tanv.xzy;}else if(rotation_axis<1.5){c=c.zxy;tanv=tanv.zxy;}return MakerB362PartialRevolutionCoordinates3D(q,rel,cl,step(abs(rel),h),cap,c+center,tanv,(cl+h)/(2.*h));
}
vec3 maker_harmonic_radial_accumulate(vec2 q,float radius,float amplitude,float frequency,float phase,float width,float softness,float count,float spacing,float hueCycles,float gain){
 float r=length(q);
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
struct MakerRFC {float hit;float entry;float exit_t;vec3 ep;vec3 xp;vec3 n;float inside;float travel;};
MakerRFC maker_rfc(vec3 o,vec3 d,vec3 c,vec3 a,float r,float h,float eps){
 MakerRFC miss=MakerRFC(0.0,0.0,0.0,vec3(0.0),vec3(0.0),vec3(0.0),0.0,0.0);
 if(any(isnan(o))||any(isinf(o))||any(isnan(c))||any(isinf(c))||any(isnan(d))||any(isinf(d))||any(isnan(a))||any(isinf(a)))return miss;
 float ds=max(max(abs(d.x),abs(d.y)),abs(d.z)),axs=max(max(abs(a.x),abs(a.y)),abs(a.z));
 if(ds<1e-20||axs<1e-20)return miss;d=normalize(d/ds);a=normalize(a/axs);
 vec3 v=o-c;if(any(greaterThan(abs(v),vec3(1e7))))return miss;
 float z=dot(v,a),dz=dot(d,a);vec3 q=v-z*a,w=d-dz*a;
 float lo=-1e9,hi=1e9;float aa=dot(w,w),rr=dot(q,q);bool inside=rr<r*r&&abs(z)<h;
 if(aa<=eps*eps){if(rr>r*r)return miss;}else{
 float mid=-dot(q,w)/aa;vec3 nearq=q+mid*w;float disc=r*r-dot(nearq,nearq);if(disc<0.0)return miss;
 float span=sqrt(max(disc,0.0)/aa);lo=mid-span;hi=mid+span;}
 if(abs(dz)<=eps){if(abs(z)>h)return miss;}else{float t0=(-h-z)/dz,t1=(h-z)/dz;lo=max(lo,min(t0,t1));hi=min(hi,max(t0,t1));}
 if(hi<max(lo,0.0))return miss;float en=max(lo,0.0),ex=hi;
 float surface=lo<0.0?ex:en;vec3 s=v+surface*d;float sz=dot(s,a);vec3 radial=s-sz*a;
 vec3 n=abs(abs(sz)-h)<=eps*max(1.0,h)?(sz>=0.0?a:-a):(length(radial)>1e-20?normalize(radial):vec3(0.0));
 return MakerRFC(1.0,en,ex,o+en*d,o+ex*d,n,inside?1.0:0.0,max(ex-en,0.0));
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
  vec3 v343_p4=maker_rfc(vec3(0.0,0.0,3.0),vec3(0.0,0.0,-1.0),vec3(0.0),vec3(0.0,0.0,1.0),u_n343_radius,u_n343_half_height,u_n343_tolerance).xp;
  vec2 v118_p0=maker_b362_partial_revolution_coordinates_3d(vec3(maker_uv,0.0),v343_p4,0.0,1.0,u_n118_major_radius,u_n118_revolution_extent,u_n118_revolution_orientation,u_n118_orientation_animation_speed,u_n118_extent_oscillation,u_n118_extent_animation_speed,u_n118_cross_section_rotation,u_n118_cross_section_animation_speed,u_n118_rotation_axis,u_time).cross_section_coordinates;
  vec3 v193_p0=maker_harmonic_radial_accumulate(v118_p0,u_n193_radius,u_n193_amplitude,u_n193_frequency,u_n193_phase+u_time*u_n193_speed,u_n193_width,u_n193_softness,u_n193_count,u_n193_spacing,u_n193_hue_cycles,u_n193_gain);
  fragColor=vec4(clamp(v193_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
