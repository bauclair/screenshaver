#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Vortex Vector Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Two-Tone Gooch Shading — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Modular Cell Classification 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Projective Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":58,"module_id":"screenshaver.fields.periodic_vortex_vector_field_2d","name":"Periodic Vortex Vector Field 2D"},{"id":119,"module_id":"screenshaver.lighting.two_tone_gooch_shading","name":"Two-Tone Gooch Shading"},{"id":122,"module_id":"screenshaver.fields.modular_cell_classification_2d","name":"Modular Cell Classification 2D"},{"id":136,"module_id":"screenshaver.coordinates.deep_fbm_domain_warp","name":"Deep FBM Domain Warp"},{"id":153,"module_id":"screenshaver.geometry.projective_surface_mapping_3d","name":"Projective Surface Mapping 3D"}],"connections":[{"from":{"node":58,"id":"vector","name":"Vector","ty":"vec2"},"to":{"node":153,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":119,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":122,"id":"local_position","name":"Local Position","ty":"vec2"},"to":{"node":136,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":136,"id":"position","name":"Position","ty":"vec2"},"to":{"node":58,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":153,"id":"normal","name":"Normal","ty":"vec3"},"to":{"node":119,"id":"base_color","name":"Base Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n58_fx = 2e0;
const float u_n58_fy = 2e0;
const float u_n58_sx = 3e-1;
const float u_n58_sy = -2e-1;
const float u_n58_px = 0e0;
const float u_n58_py = 0e0;
const float u_n58_orientation = 0e0;
const float u_n58_rotation = 0e0;
const float u_n58_rotation_speed = 0e0;
const float u_n58_strength = 1e0;
const float u_n58_displacement = 2.5e-1;
const float u_n58_mode = 0e0;
const float u_n119_base_strength = 5e-1;
const float u_n119_highlight_strength = 2e-1;
const float u_n119_shininess = 3.2e1;
const float u_n122_cell_width = 2.5e-1;
const float u_n122_cell_height = 2.5e-1;
const float u_n122_x_weight = 1e0;
const float u_n122_y_weight = 1e0;
const float u_n122_class_count = 3e0;
const float u_n122_class_offset = 0e0;
const float u_n122_selected_class = 0e0;
const float u_n136_strength = 1.5e0;
const float u_n136_speed = 3e-1;
const float u_n136_octaves = 4e0;
const float u_n153_size = 5e-1;
const float u_n153_rotation = 0e0;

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
struct MakerPVFResult { vec2 v; float magnitude; vec2 direction; float potential; vec2 displaced; };
mat2 maker_pvf_rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
MakerPVFResult maker_pvf_eval(vec2 p,float offset,vec2 phase,float fx,float fy,float sx,float sy,float px,float py,float orientation,float rotation,float rotation_speed,float strength,float displacement,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(offset)||isinf(offset)||isnan(u_time)||isinf(u_time))return MakerPVFResult(vec2(0),0.0,vec2(0),0.0,vec2(0));
 p=clamp(p,vec2(-1e4),vec2(1e4));float t=clamp(u_time+offset,-1e5,1e5);mat2 r=maker_pvf_rot(radians(orientation));vec2 q=transpose(r)*p;vec2 k=vec2(fx,fy);vec2 a=k*q+vec2(sx,sy)*t+radians(vec2(px,py))+clamp(phase,vec2(-1e5),vec2(1e5));vec2 s=sin(a),c=cos(a);vec2 v=vec2(fy*s.x*c.y,-fx*c.x*s.y);float m=length(v);if(mode>=0.5)v=mode<1.5?(m>1e-6?v/m:vec2(0)):v/sqrt(1.0+m*m);v=r*maker_pvf_rot(radians(rotation+rotation_speed*t))*v*strength;m=length(v);return MakerPVFResult(v,m,m>1e-6?v/m:vec2(0),s.x*s.y,p+v*displacement);
}
struct MakerAD_two_tone_gooch_shading {vec3 color;float tone;};
MakerAD_two_tone_gooch_shading maker_ad_two_tone_gooch_shading(vec3 surface_normal,vec3 light_direction,vec3 view_direction,vec3 cool_color,vec3 warm_color,vec3 base_color,float base_strength,float highlight_strength,float shininess){vec3 n=surface_normal/max(length(surface_normal),1e-6),l=light_direction/max(length(light_direction),1e-6),v=view_direction/max(length(view_direction),1e-6);float nl=max(dot(n,l),0.),nv=max(dot(n,v),0.);float t=.5+.5*clamp(dot(n,l),-1.,1.);float s=nl>0.&&nv>0.?highlight_strength*pow(max(dot(reflect(-l,n),v),0.),shininess):0.;return MakerAD_two_tone_gooch_shading(mix(cool_color,warm_color,t)+base_strength*base_color+vec3(s),t);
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
uint maker_fbm_mixbits(uint v){
  v^=v>>16;
  v*=0x7feb352du;
  v^=v>>15;
  v*=0x846ca68bu;
  return v^(v>>16);
}
float maker_fbm_cell(ivec2 cell){
  uint h=maker_fbm_mixbits(uint(cell.x)*0x9e3779b9u ^ uint(cell.y)*0x85ebca6bu);
  return float(h & 0x00ffffffu)/16777215.0;
}
float maker_fbm_value(vec2 p){
  ivec2 cell=ivec2(floor(p));
  vec2 f=fract(p);
  vec2 w=f*f*(3.0-2.0*f);
  float bottom=mix(maker_fbm_cell(cell),maker_fbm_cell(cell+ivec2(1,0)),w.x);
  float top=mix(maker_fbm_cell(cell+ivec2(0,1)),maker_fbm_cell(cell+ivec2(1,1)),w.x);
  return mix(bottom,top,w.y);
}
float maker_warp_fbm(vec2 p,int steps){
  float amp=1.0,sum=0.0,norm=0.0;
  for(int k=0;k<8;k++){
    if(k>=steps)break;
    sum+=amp*maker_fbm_value(p);
    norm+=amp;
    p=p*2.0+vec2(7.0,-3.0);
    amp*=0.55;
  }
  return sum/max(norm,0.0001);
}
vec2 maker_warp_pair(vec2 p,int steps,float t){
  return vec2(maker_warp_fbm(p+vec2(13.0,2.0)+t*vec2(0.2,-0.1),steps),
              maker_warp_fbm(p+vec2(-4.0,17.0)+t*vec2(-0.13,0.19),steps))-0.5;
}
vec2 maker_warp_independent(vec2 p,float speed,float strength,float oct){
  int steps=int(clamp(floor(oct+0.5),1.0,8.0));
  float t=u_time*speed;
  vec2 first=maker_warp_pair(p,steps,t);
  return p+strength*(first+0.5*maker_warp_pair(p+strength*first,steps,t+1.0));
}
struct MakerLprojective_surface_mapping_3d {vec3 point;vec3 normal;float area_scale;float validity;};
vec3 maker_l_projective_surface_mapping_3d_point(vec2 p,float size,float rotation){float u=p.x*6.2831853+radians(rotation),v=p.y*3.14159265;vec3 n=vec3(cos(u)*cos(v),sin(u)*cos(v),sin(v));return size*vec3(n.y*n.z,n.z*n.x,n.x*n.y);}
MakerLprojective_surface_mapping_3d maker_l_projective_surface_mapping_3d(vec2 position,float size,float rotation){
 if(any(isnan(position))||any(isinf(position)))return MakerLprojective_surface_mapping_3d(vec3(0),vec3(0),0.,0.);
 vec2 p=clamp(position,vec2(-8),vec2(8));float h=.001;
 vec3 q=maker_l_projective_surface_mapping_3d_point(p,size,rotation);vec3 a=(maker_l_projective_surface_mapping_3d_point(p+vec2(h,0),size,rotation)-maker_l_projective_surface_mapping_3d_point(p-vec2(h,0),size,rotation))/(2.*h);vec3 b=(maker_l_projective_surface_mapping_3d_point(p+vec2(0,h),size,rotation)-maker_l_projective_surface_mapping_3d_point(p-vec2(0,h),size,rotation))/(2.*h);vec3 n=cross(a,b);float m=length(n);return MakerLprojective_surface_mapping_3d(q,m>1e-7?n/m:vec3(0),m,step(1e-7,m));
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
  vec2 v122_p4=maker_modular_cell(maker_uv,vec2(0.0),vec2(u_n122_cell_width,u_n122_cell_height),vec2(u_n122_x_weight,u_n122_y_weight),u_n122_class_count,u_n122_class_offset,u_n122_selected_class).local;
  vec2 v136_p0=maker_warp_independent(v122_p4,u_n136_speed,u_n136_strength,u_n136_octaves);
  vec2 v58_p0=maker_pvf_eval(v136_p0,0.0,vec2(0.0),u_n58_fx,u_n58_fy,u_n58_sx,u_n58_sy,u_n58_px,u_n58_py,u_n58_orientation,u_n58_rotation,u_n58_rotation_speed,u_n58_strength,u_n58_displacement,u_n58_mode).v;
  vec3 v153_p1=maker_l_projective_surface_mapping_3d(v58_p0,u_n153_size,u_n153_rotation).normal;
  vec3 v119_p0=maker_ad_two_tone_gooch_shading(vec3(0,0,1),vec3(0.4,0.5,1),vec3(0,0,1),vec3(.05,.15,.6),vec3(.9,.65,.1),v153_p1,u_n119_base_strength,u_n119_highlight_strength,u_n119_shininess).color;
  fragColor=vec4(clamp(v119_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
