#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Crystallographic Symmetry Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Vortex Vector Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Gerstner Wave Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":3,"module_id":"screenshaver.coordinates.crystallographic_symmetry_coordinates_2d","name":"Crystallographic Symmetry Coordinates 2D"},{"id":19,"module_id":"screenshaver.fields.periodic_vortex_vector_field_2d","name":"Periodic Vortex Vector Field 2D"},{"id":24,"module_id":"screenshaver.fields.gerstner_wave_surface_mapping_3d","name":"Gerstner Wave Surface Mapping 3D"}],"connections":[{"from":{"node":3,"id":"fundamental","name":"Fundamental Position","ty":"vec2"},"to":{"node":24,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":19,"id":"displaced","name":"Displaced Position","ty":"vec2"},"to":{"node":3,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":24,"id":"point","name":"Point","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n3_group = 3e0;
const float u_n3_spacing = 1e0;
const float u_n3_orientation = 0e0;
const float u_n19_fx = 2e0;
const float u_n19_fy = 2e0;
const float u_n19_sx = 3e-1;
const float u_n19_sy = -2e-1;
const float u_n19_px = 0e0;
const float u_n19_py = 0e0;
const float u_n19_orientation = 0e0;
const float u_n19_rotation = 0e0;
const float u_n19_rotation_speed = 0e0;
const float u_n19_strength = 1e0;
const float u_n19_displacement = 2.5e-1;
const float u_n19_mode = 0e0;
const float u_n24_wavelength = 5e-1;
const float u_n24_amplitude = 5e-2;
const float u_n24_direction = 4e-1;
const float u_n24_phase = 0e0;
const float u_n24_speed = 1e0;
const float u_n24_steepness = 7e-1;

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
struct MakerCSResult { vec2 fundamental; vec2 uv; vec2 cell; float boundary; };
vec2 maker_cs_rot(vec2 p,float a){float c=cos(a),s=sin(a);return vec2(c*p.x-s*p.y,s*p.x+c*p.y);}
MakerCSResult maker_cs_eval(vec2 p,vec2 center,float scale,float am,float group,float spacing,float orientation){
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(scale)||isinf(scale)||isnan(am)||isinf(am))return MakerCSResult(vec2(0),vec2(0),vec2(0),0.);
 vec2 q=clamp(maker_cs_rot(clamp(p,vec2(-1e6),vec2(1e6))-clamp(center,vec2(-1e6),vec2(1e6)),-radians(orientation)-mod(am,6.28318530718))/(spacing*clamp(scale,0.0001,100.)),vec2(-1e6),vec2(1e6));
 bool hex=group>=1.5;bool mirror=group<1.5?group>=0.5:group>=2.5;float h=0.866025403784;vec2 cell;vec2 v;
 if(hex){vec2 a=vec2(q.x-q.y/(2.*h),q.y/h);vec2 b=floor(a+0.5);float best=1e20;cell=b;v=vec2(0);for(int j=-1;j<=1;j++)for(int i=-1;i<=1;i++){vec2 k=b+vec2(i,j);vec2 z=q-vec2(k.x+0.5*k.y,h*k.y);float d=dot(z,z);if(d<best){best=d;cell=k;v=z;}}}else{cell=floor(q+0.5);v=q-cell;}
 float sector=hex?1.047197551197:1.570796326795;float r=length(v);float a=r>0.?mod(atan(v.y,v.x),sector):0.;if(mirror)a=min(a,sector-a);vec2 f=r*vec2(cos(a),sin(a));float end=mirror?sector*0.5:sector;
 float boundary=min(f.y,abs(sin(end)*f.x-cos(end)*f.y));boundary=min(boundary,0.5-f.x);if(!mirror)boundary=min(boundary,hex?0.5-dot(f,vec2(0.5,h)):0.5-f.y);
 vec2 uv=clamp(f/vec2(0.5,mirror?(hex?0.288675134595:0.5):(hex?0.57735026919:0.5)),0.,1.);
 return MakerCSResult(f,uv,cell,max(boundary,0.));
}
struct MakerPVFResult { vec2 v; float magnitude; vec2 direction; float potential; vec2 displaced; };
mat2 maker_pvf_rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
MakerPVFResult maker_pvf_eval(vec2 p,float offset,vec2 phase,float fx,float fy,float sx,float sy,float px,float py,float orientation,float rotation,float rotation_speed,float strength,float displacement,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(offset)||isinf(offset)||isnan(u_time)||isinf(u_time))return MakerPVFResult(vec2(0),0.0,vec2(0),0.0,vec2(0));
 p=clamp(p,vec2(-1e4),vec2(1e4));float t=clamp(u_time+offset,-1e5,1e5);mat2 r=maker_pvf_rot(radians(orientation));vec2 q=transpose(r)*p;vec2 k=vec2(fx,fy);vec2 a=k*q+vec2(sx,sy)*t+radians(vec2(px,py))+clamp(phase,vec2(-1e5),vec2(1e5));vec2 s=sin(a),c=cos(a);vec2 v=vec2(fy*s.x*c.y,-fx*c.x*s.y);float m=length(v);if(mode>=0.5)v=mode<1.5?(m>1e-6?v/m:vec2(0)):v/sqrt(1.0+m*m);v=r*maker_pvf_rot(radians(rotation+rotation_speed*t))*v*strength;m=length(v);return MakerPVFResult(v,m,m>1e-6?v/m:vec2(0),s.x*s.y,p+v*displacement);
}

struct MakerV_gerstner_wave_surface_mapping_3d {vec3 point;vec3 normal;float height;float area_scale;};
MakerV_gerstner_wave_surface_mapping_3d maker_v_gerstner_wave_surface_mapping_3d(vec2 position,float wavelength,float amplitude,float direction,float phase,float speed,float steepness){
vec2 d=vec2(cos(direction),sin(direction));float k=6.2831853/wavelength;float a=min(amplitude,.95/k);float q=k*dot(position,d)-sqrt(9.81*k)*speed*u_time+phase;float h=a*sin(q);vec2 p=position+steepness*a*d*cos(q);vec2 dx=vec2(1,0)-steepness*a*k*d*d.x*sin(q),dy=vec2(0,1)-steepness*a*k*d*d.y*sin(q);vec3 tx=vec3(dx.x,a*k*d.x*cos(q),dx.y),ty=vec3(dy.x,a*k*d.y*cos(q),dy.y);vec3 n=cross(ty,tx);float m=length(n);return MakerV_gerstner_wave_surface_mapping_3d(vec3(p.x,h,p.y),n/max(m,1e-6),h,m);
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
  vec2 v19_p4=maker_pvf_eval(maker_uv,0.0,vec2(0.0),u_n19_fx,u_n19_fy,u_n19_sx,u_n19_sy,u_n19_px,u_n19_py,u_n19_orientation,u_n19_rotation,u_n19_rotation_speed,u_n19_strength,u_n19_displacement,u_n19_mode).displaced;
  vec2 v3_p0=maker_cs_eval(v19_p4,vec2(0.0),1.0,0.0,u_n3_group,u_n3_spacing,u_n3_orientation).fundamental;
  vec3 v24_p0=maker_v_gerstner_wave_surface_mapping_3d(v3_p0,u_n24_wavelength,u_n24_amplitude,u_n24_direction,u_n24_phase,u_n24_speed,u_n24_steepness).point;
  fragColor=vec4(clamp(v24_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
