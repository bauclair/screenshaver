#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Gyroid Surface Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Geodesic Web Accumulation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Ice-Crystal Halo and Parhelia Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Adaptive Procedural Ray Traversal — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":6,"module_id":"screenshaver.geometry.gyroid_surface_field_3d","name":"Gyroid Surface Field 3D"},{"id":25,"module_id":"screenshaver.geometry.spherical_geodesic_web_accumulation_3d","name":"Spherical Geodesic Web Accumulation 3D"},{"id":48,"module_id":"screenshaver.optics.ice_crystal_halo_parhelia_field_3d","name":"Ice-Crystal Halo and Parhelia Field 3D"},{"id":105,"module_id":"screenshaver.fields.adaptive_procedural_ray_traversal","name":"Adaptive Procedural Ray Traversal"}],"connections":[{"from":{"node":6,"id":"callable_field","name":"Field 3D","ty":"field3d"},"to":{"node":105,"id":"field","name":"Scalar Field","ty":"field3d"},"callable_output_id":"field"},{"from":{"node":25,"id":"closest","name":"Closest Arc Point","ty":"vec3"},"to":{"node":48,"id":"sun","name":"Sun Direction","ty":"vec3"}},{"from":{"node":48,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":105,"id":"end_position","name":"Final Position","ty":"vec3"},"to":{"node":25,"id":"position","name":"Position","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n6_frequency = 3e0;
const float u_n6_level = 0e0;
const float u_n6_thickness = 2e-1;
const float u_n6_speed = 0e0;
const float u_n25_layout_mode = 0e0;
const float u_n25_topology = 0e0;
const float u_n25_extent = 0e0;
const float u_n25_count = 1.2e1;
const float u_n25_radius = 8e-1;
const float u_n25_step_index = 3e0;
const float u_n25_multiplier = 2e0;
const float u_n25_index_offset = 1e0;
const float u_n25_latitude = 3.2e1;
const float u_n25_tube_radius = 1.5e-2;
const float u_n25_proximity_width = 2.5e-2;
const float u_n25_angle_x = 0e0;
const float u_n25_angle_y = 0e0;
const float u_n25_angle_z = 0e0;
const float u_n25_spin_x = 7e0;
const float u_n25_spin_y = -9e0;
const float u_n25_spin_z = 5e0;
const float u_n48_halo22 = 8.5e-1;
const float u_n48_halo46 = 3.6e-1;
const float u_n48_dogs = 1.1e0;
const float u_n48_arcs = 6.6e-1;
const float u_n48_zenith = 4.5e-1;
const float u_n48_width = 7.5e-1;
const float u_n48_dispersion = 1e0;
const float u_n48_exposure = 1e0;
const float u_n105_max_distance = 1.2e1;
const float u_n105_min_step = 2.5e-2;
const float u_n105_max_step = 2.5e-1;
const float u_n105_response_sharpness = 4e0;
const float u_n105_opacity_gain = 1e0;
const float u_n105_adaptivity = 7.5e-1;
const float u_n105_max_steps = 6.4e1;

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
float maker_bio_gyroid(vec3 p,float freq,float level,float speed){
 vec3 q=p*max(freq,0.001)+vec3(0.0,0.0,u_time*speed);
 return (sin(q.x)*cos(q.y)+sin(q.y)*cos(q.z)+sin(q.z)*cos(q.x))/1.5-level;
}
float maker_bio_gyroid_shell(vec3 p,float freq,float level,float thickness,float speed){
 float f=abs(maker_bio_gyroid(p,freq,level,speed));
 float t=max(thickness,0.001);
 return 1.0-smoothstep(t*0.5,t,f);
}

struct maker_accum_spherical_geodesic_web_accumulation_3d_Result{float distance;float centerline;float proximity;float source_index;float target_index;float progress;vec3 closest;float edge_count;};
vec2 maker_accum_spherical_geodesic_web_accumulation_3d_rot2(vec2 p,float a){float c=cos(a),s=sin(a);return vec2(c*p.x-s*p.y,s*p.x+c*p.y);}
vec3 maker_accum_spherical_geodesic_web_accumulation_3d_rot(vec3 p,vec3 a){p.yz=maker_accum_spherical_geodesic_web_accumulation_3d_rot2(p.yz,a.x);p.xz=maker_accum_spherical_geodesic_web_accumulation_3d_rot2(p.xz,-a.y);p.xy=maker_accum_spherical_geodesic_web_accumulation_3d_rot2(p.xy,a.z);return p;}
bool maker_accum_spherical_geodesic_web_accumulation_3d_valid(vec3 p,vec3 anchor,float time){
#if __VERSION__ >= 130
 if(any(isnan(p))||any(isinf(p))||any(isnan(anchor))||any(isinf(anchor))||isnan(time)||isinf(time))return false;
#endif
 return all(lessThanEqual(abs(p),vec3(1e4)))&&all(lessThanEqual(abs(anchor),vec3(1e4)))&&abs(time)<=1e6;
}
vec3 maker_accum_spherical_geodesic_web_accumulation_3d_site(int i,int count,float layout_mode,float latitude){
 float f=float(i),n=float(count),a=6.28318530718*f/n,y=0.;
 if(layout_mode<.5){y=1.-2.*(f+.5)/n;a=f*2.39996322973;}
 else if(layout_mode<1.5)y=sin(radians(latitude))*(mod(f,2.)<.5?1.:-1.);
 float s=sqrt(max(1.-y*y,0.));return vec3(s*cos(a),y,s*sin(a));
}
int maker_accum_spherical_geodesic_web_accumulation_3d_partner(int i,int n,float topology,float step_index,float multiplier,float index_offset,float layout_mode,float latitude){
 if(topology<.5)return int(mod(float(i)+floor(step_index+.5),float(n)));
 if(topology<1.5)return int(mod(float(i)*floor(multiplier+.5)+floor(index_offset+.5),float(n)));
 vec3 a=maker_accum_spherical_geodesic_web_accumulation_3d_site(i,n,layout_mode,latitude);int j0=i;float best=-2.;
 for(int j=0;j<32;j++){if(j>=n)break;if(j==i)continue;float d=dot(a,maker_accum_spherical_geodesic_web_accumulation_3d_site(j,n,layout_mode,latitude));if(d>best){best=d;j0=j;}}
 return j0;
}

maker_accum_spherical_geodesic_web_accumulation_3d_Result maker_accum_spherical_geodesic_web_accumulation_3d_eval(vec3 position, vec3 anchor, float time, float layout_mode, float topology, float extent, float count, float radius, float step_index, float multiplier, float index_offset, float latitude, float tube_radius, float proximity_width, float angle_x, float angle_y, float angle_z, float spin_x, float spin_y, float spin_z){

 if(!maker_accum_spherical_geodesic_web_accumulation_3d_valid(position,anchor,time))return maker_accum_spherical_geodesic_web_accumulation_3d_Result(1e6,1e6,0.,-1.,-1.,0.,anchor,0.);
 int n=int(clamp(floor(count+.5),2.,32.));
 vec3 angles=radians(mod(vec3(angle_x,angle_y,angle_z)+time*vec3(spin_x,spin_y,spin_z),360.));
 vec3 p=position-anchor,best_point=anchor;float best=1e6,idx=-1.,jdx=-1.,progress=0.,edges=0.;
 for(int i=0;i<32;i++){
  if(i>=n)break;int j=maker_accum_spherical_geodesic_web_accumulation_3d_partner(i,n,topology,step_index,multiplier,index_offset,layout_mode,latitude);
  if(i==j)continue;if(j<i&&maker_accum_spherical_geodesic_web_accumulation_3d_partner(j,n,topology,step_index,multiplier,index_offset,layout_mode,latitude)==i)continue;
  vec3 a=maker_accum_spherical_geodesic_web_accumulation_3d_rot(maker_accum_spherical_geodesic_web_accumulation_3d_site(i,n,layout_mode,latitude),angles),b=maker_accum_spherical_geodesic_web_accumulation_3d_rot(maker_accum_spherical_geodesic_web_accumulation_3d_site(j,n,layout_mode,latitude),angles),normal=cross(a,b);
  float ln=length(normal);if(ln<1e-6)continue;normal/=ln;vec3 tangent=cross(normal,a);
  float arc=atan(ln,clamp(dot(a,b),-1.,1.));float full=extent>.5?6.28318530718:arc;
  vec3 q=a;float phase=0.;float d=length(p-radius*a);
  if(extent<.5){float db=length(p-radius*b);if(db<d){d=db;q=b;phase=arc;}}
  vec3 proj=p-normal*dot(p,normal);float lp=length(proj);
  if(lp>1e-8){
   vec3 u=proj/lp;float t=mod(atan(dot(u,tangent),dot(u,a)),6.28318530718);
   if(extent>.5||t<=arc+1e-6){float du=length(p-radius*u);if(du<d){d=du;q=u;phase=min(t,full);}}
  }
  edges+=1.;
  if(d<best){best=d;idx=float(i);jdx=float(j);progress=phase/max(full,1e-6);best_point=anchor+radius*q;}
 }
 float signed_d=edges>0.?best-tube_radius:1e6;
 return maker_accum_spherical_geodesic_web_accumulation_3d_Result(signed_d,best,exp(-max(signed_d,0.)/max(proximity_width,.001)),idx,jdx,progress,best_point,edges);

}


struct MakerIceHalo{vec3 color;float halo22;float halo46;float parhelia;float arc;float zenith;};
vec3 maker_ice_unit(vec3 p,vec3 fallback){float l=length(p);return l>1e-7?p/l:fallback;}
vec3 maker_ice_band(float angle,float radius,float width,float dispersion,float spectral){
 vec3 target=vec3(radius)+dispersion*spectral*vec3(-.42,0,.48);
 vec3 d=(vec3(angle)-target)/max(width,.015);
 return exp(-.5*d*d);
}
MakerIceHalo maker_ice_eval(vec3 ray,vec3 sun,vec3 up,vec3 sunColor,float halo22,float halo46,float dogs,float arcs,float zenith,float width,float dispersion,float exposure){
 ray=maker_ice_unit(ray,vec3(0,0,1));sun=maker_ice_unit(sun,vec3(0,0,1));up=maker_ice_unit(up,vec3(0,1,0));
 float sunAlt=asin(clamp(dot(sun,up),-1.0,1.0));
 float rayAlt=asin(clamp(dot(ray,up),-1.0,1.0));
 vec3 tangent=up-sun*dot(sun,up);
 if(length(tangent)<1e-5)tangent=cross(sun,abs(sun.x)<.95?vec3(1,0,0):vec3(0,0,1));
 tangent=normalize(tangent);vec3 right=cross(tangent,sun);
 float angle=degrees(acos(clamp(dot(ray,sun),-1.0,1.0)));
 vec3 h22=maker_ice_band(angle,22.0,width,dispersion,1.0)*halo22;
 vec3 h46=maker_ice_band(angle,46.0,width*1.38,dispersion,2.1)*halo46;
 float x=dot(ray,right),y=dot(ray,tangent);
 // Solar elevation constrains parhelia to the same small circle.
 float cosAlt=cos(sunAlt),den=max(cosAlt*cosAlt,1e-5);
 float ca=(cos(radians(22.0))-sin(sunAlt)*sin(sunAlt))/den;
 float phi=acos(clamp(ca,-1.0,1.0)),dogFade=1.0-smoothstep(radians(55.0),radians(80.0),abs(sunAlt));
 vec3 horizontal=maker_ice_unit(sun-up*dot(sun,up),right),azRight=cross(up,horizontal);
 float az=atan(dot(ray,azRight),dot(ray,horizontal)+1e-8);
 float azDiff=degrees(abs(abs(az)-phi)),altDiff=degrees(rayAlt-sunAlt);
 float dogV=exp(-.5*pow(altDiff/max(width*.9,.10),2.0))*dogFade;
 vec3 dog=maker_ice_band(azDiff,0.0,width*1.9,dispersion,1.6)*dogV*dogs;
 // Stylized upper tangent arcs: strongest at the top of the 22-degree circle.
 float top=clamp(y/max(sin(radians(22.0)),.01),0.0,1.0);
 float arcTarget=22.0+3.5*pow(abs(x)/max(sin(radians(22.0)),.1),2.0);
 vec3 arc=maker_ice_band(angle,arcTarget,width*.63,dispersion,1.2)*pow(top,3.0)*arcs;
 // A low-sun zenith-centered arc, fading smoothly at high solar elevations.
 float zFade=(1.0-smoothstep(radians(27.0),radians(34.0),sunAlt))*smoothstep(radians(-3.0),radians(5.0),sunAlt);
 float zAngle=degrees(acos(clamp(dot(ray,up),-1.0,1.0)));
 vec3 zArc=maker_ice_band(zAngle,clamp(48.0-degrees(sunAlt)*.35,18.0,48.0),width*.75,dispersion,2.0)*pow(max(dot(maker_ice_unit(ray-up*dot(ray,up),horizontal),horizontal),0.0),6.0)*zenith*zFade;
 vec3 result=max(sunColor,vec3(0.0))*max(exposure,0.0)*(h22+h46+dog+arc+zArc);
 return MakerIceHalo(result,clamp(dot(h22,vec3(.333333)),0.0,1.0),clamp(dot(h46,vec3(.333333)),0.0,1.0),clamp(dot(dog,vec3(.333333)),0.0,1.0),clamp(dot(arc,vec3(.333333)),0.0,1.0),clamp(dot(zArc,vec3(.333333)),0.0,1.0));
}

float maker_callable_6_0(vec3 maker_position);
float maker_callable_6_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_bio_gyroid(maker_position,u_n6_frequency,u_n6_level,u_n6_speed);}

void maker_adaptive_traverse_105(vec3 origin,vec3 direction,out float intensity,out float travelled,out vec3 endPosition,out float transmission,out float minimumSample,out vec3 closestPosition){
 intensity=0.0;travelled=0.0;endPosition=origin;transmission=1.0;
 minimumSample=-1.0;closestPosition=origin;
 float dirLen=length(direction);
 if(dirLen<1e-8)return;
 vec3 ray=direction/dirLen;
 float extent=max(u_n105_max_distance,0.0);
 float low=max(u_n105_min_step,0.0001);
 float high=max(u_n105_max_step,low);
 float adapt=clamp(u_n105_adaptivity,0.0,1.0);
 int limit=int(clamp(floor(u_n105_max_steps+0.5),1.0,96.0));
 for(int k=0;k<96;k++){
  if(k>=limit || travelled>=extent || transmission<0.001)break;
  vec3 sample_position=origin+ray*travelled;
  float sampleValue=maker_callable_6_0(sample_position);
  if(isnan(sampleValue)||isinf(sampleValue))break;
  float sampleDistance=abs(sampleValue);
  if(minimumSample<0.0 || sampleDistance<minimumSample){
   minimumSample=sampleDistance;
   closestPosition=sample_position;
  }
  float response=exp(-min(sampleDistance*max(u_n105_response_sharpness,0.0001),80.0));
  float desired=mix(high,mix(high,low,response),adapt);
  float stride=min(clamp(desired,low,high),extent-travelled);
  if(stride<=0.0)break;
  float alpha=1.0-exp(-min(max(u_n105_opacity_gain,0.0)*response*stride,80.0));
  intensity+=transmission*alpha;
  transmission*=1.0-alpha;
  travelled+=stride;
 }
 endPosition=origin+ray*travelled;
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
  float v105_p0; float v105_p1; vec3 v105_p2; float v105_p3; float v105_p4; vec3 v105_p5;
  maker_adaptive_traverse_105(vec3(0.0,0.0,-2.0),normalize(vec3(maker_uv,1.5)),v105_p0,v105_p1,v105_p2,v105_p3,v105_p4,v105_p5);
  vec3 v25_p6=maker_accum_spherical_geodesic_web_accumulation_3d_eval(v105_p2,vec3(0.0),u_time,u_n25_layout_mode,u_n25_topology,u_n25_extent,u_n25_count,u_n25_radius,u_n25_step_index,u_n25_multiplier,u_n25_index_offset,u_n25_latitude,u_n25_tube_radius,u_n25_proximity_width,u_n25_angle_x,u_n25_angle_y,u_n25_angle_z,u_n25_spin_x,u_n25_spin_y,u_n25_spin_z).closest;
  vec3 v48_p0=maker_ice_eval(normalize(vec3(maker_uv*2.0,1.0)),v25_p6,vec3(0,1,0),vec3(1.0,.94,.84),u_n48_halo22,u_n48_halo46,u_n48_dogs,u_n48_arcs,u_n48_zenith,u_n48_width,u_n48_dispersion,u_n48_exposure).color;
  fragColor=vec4(clamp(v48_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
