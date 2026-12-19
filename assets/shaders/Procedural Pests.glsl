#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Vortex Vector Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rectangular Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Independent Floating Particle Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Moiré Grating Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radial Normalization Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":38,"module_id":"screenshaver.fields.periodic_vortex_vector_field_2d","name":"Periodic Vortex Vector Field 2D"},{"id":54,"module_id":"screenshaver.coordinates.rectangular_grid_coordinates_2d","name":"Rectangular Grid Coordinates 2D"},{"id":56,"module_id":"screenshaver.fields.independent_floating_particle_field_2d","name":"Independent Floating Particle Field 2D"},{"id":77,"module_id":"screenshaver.patterns.moire_grating_accumulation_2d","name":"Moiré Grating Accumulation 2D"},{"id":99,"module_id":"screenshaver.coordinates.radial_normalization_warp_2d","name":"Radial Normalization Warp 2D"}],"connections":[{"from":{"node":38,"id":"displaced","name":"Displaced Position","ty":"vec2"},"to":{"node":99,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":54,"id":"local","name":"Local Position","ty":"vec2"},"to":{"node":38,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":56,"id":"combined","name":"Combined Intensity","ty":"float"},"to":{"node":99,"id":"depth_multiplier","name":"Depth Multiplier","ty":"float"}},{"from":{"node":77,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":99,"id":"warped","name":"Warped Position","ty":"vec2"},"to":{"node":77,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n38_fx = 2e0;
const float u_n38_fy = 2e0;
const float u_n38_sx = 2.3809671e-3;
const float u_n38_sy = -3.5714284e-3;
const float u_n38_px = 0e0;
const float u_n38_py = 0e0;
const float u_n38_orientation = 0e0;
const float u_n38_rotation = 0e0;
const float u_n38_rotation_speed = 0e0;
const float u_n38_strength = 1e0;
const float u_n38_displacement = 2.5e-1;
const float u_n38_mode = 1e0;
const float u_n54_cell_width = 1e-1;
const float u_n54_cell_height = 1e-1;
const float u_n54_gap_x = 1e-1;
const float u_n54_gap_y = 1e-1;
const float u_n54_softness = 1e-2;
const float u_n54_offset_x = 0e0;
const float u_n54_offset_y = 0e0;
const float u_n56_count = 6.4e1;
const float u_n56_extent_x = 2e0;
const float u_n56_extent_y = 1e0;
const float u_n56_radius_min = 1e-2;
const float u_n56_radius_max = 2.5e-2;
const float u_n56_speed = 2e-1;
const float u_n56_variation = 5e-1;
const float u_n56_sway = 4e-2;
const float u_n56_frequency = 1e0;
const float u_n56_softness = 2.5e-1;
const float u_n56_glow = 5e-1;
const float u_n56_falloff = 2e0;
const float u_n56_seed = 1e0;
const float u_n77_density = 1.7e1;
const float u_n77_ratio = 1.06e0;
const float u_n77_width = 8e-2;
const float u_n77_softness = 4.5e-2;
const float u_n77_beat = 7e-1;
const vec3 u_n77_first_color = vec3(8.4746844e-1,2.1408635e-1,2.6990613e-1);
const vec3 u_n77_second_color = vec3(9.588453e-1,1.961412e-1,4.998772e-1);
const float u_n99_depth = 1.2e0;
const float u_n99_radius = 1e0;
const float u_n99_blend = 1e0;
const float u_n99_restriction_mode = 0e0;
const float u_n99_radial_offset = 0e0;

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
vec2 maker_rect_grid_size(vec2 s){return max(abs(s),vec2(0.001));}
vec2 maker_rect_grid_index(vec2 p,vec2 s,vec2 o){return floor((p-o)/maker_rect_grid_size(s));}
vec2 maker_rect_grid_center(vec2 p,vec2 s,vec2 o){return o+maker_rect_grid_size(s)*(maker_rect_grid_index(p,s,o)+0.5);}
float maker_rect_grid_axis(float x,float gap,float soft){
 gap=clamp(gap,0.0,1.0); if(gap<=0.0)return 1.0; if(gap>=1.0)return 0.0;
 float margin=0.5*(1.0-gap)-abs(x-0.5);
 float w=min(max(soft,0.0),0.5*(1.0-gap));
 return w<=0.0?step(0.0,margin):smoothstep(0.0,w,margin);
}
float maker_rect_grid_mask(vec2 p,vec2 s,vec2 o,vec2 gap,float soft){
 vec2 q=fract((p-o)/maker_rect_grid_size(s));
 return maker_rect_grid_axis(q.x,gap.x,soft)*maker_rect_grid_axis(q.y,gap.y,soft);
}
uint maker_ifp_hash(uint x){x ^= x >> 16u; x *= 0x7feb352du; x ^= x >> 15u; x *= 0x846ca68bu; return x ^ (x >> 16u);}
float maker_ifp_random(uint x){return float(maker_ifp_hash(x)>>8u)*(1.0/16777216.0);}
vec2 maker_ifp_evaluate(vec2 p,float t,float count,float ex,float ey,float rmin,float rmax,float speed,float variation,float sway,float frequency,float softness,float glow,float falloff,float seed,int mode){
 vec2 halfExtent=max(vec2(ex,ey),vec2(0.1)); vec2 span=2.0*halfExtent;
 float lo=max(min(rmin,rmax),0.001), hi=max(max(rmin,rmax),lo);
 int n=int(clamp(floor(count+0.5),1.0,256.0)); uint s=uint(clamp(floor(seed+0.5),0.0,1000.0));
 vec2 total=vec2(0.0);
 for(int i=0;i<256;++i){if(i>=n)break;
  uint k=uint(i)*8u+s*2048u;
  float v=speed*(1.0+clamp(variation,0.0,1.0)*(2.0*maker_ifp_random(k+2u)-1.0));
  float phase=6.28318530718*maker_ifp_random(k+3u);
  vec2 center=vec2(maker_ifp_random(k),maker_ifp_random(k+1u))*span-halfExtent;
  center.y+=t*v;
  center.x+=sway*sin(6.28318530718*frequency*t+phase);
  vec2 delta=mod(p-center+halfExtent,span)-halfExtent;
  float r=mix(lo,hi,maker_ifp_random(k+4u)); float q=dot(delta,delta)/(r*r);
  if(mode!=1 && q<1.0){float inner=1.0-clamp(softness,0.01,1.0);total.x+=1.0-smoothstep(inner,1.0,sqrt(q));}
  if(mode!=0 && glow>0.0){float denom=abs(falloff-2.0)<0.0001?q:pow(max(q,0.0),0.5*clamp(falloff,0.5,8.0));total.y+=glow/(1.0+denom);}
 }return total;
}
struct MakerMoireGrating { vec3 color; float mask; float crossing; };

float maker_moire_line(float phase, float width, float softness) {
    float d = abs(fract(phase+0.5)-0.5);
    return 1.0-smoothstep(width,min(width+max(softness,0.001),0.5),d);
}

MakerMoireGrating maker_moire_accum(vec2 position, vec2 center, float angle, float delta,
        float phase, float density, float ratio, float width, float softness,
        float beat, vec3 first_color, vec3 second_color) {
    vec2 p = (position-center)*max(density,0.001);
    float u = dot(p,vec2(cos(angle),sin(angle)));
    float v = max(ratio,0.01)*dot(p,vec2(cos(angle+delta),sin(angle+delta)))+phase;
    float a = maker_moire_line(u,width,softness);
    float b = maker_moire_line(v,width,softness);
    float envelope = 0.5+0.5*cos(6.28318530718*fract(u-v));
    float gain = mix(1.0,0.2+0.8*envelope,clamp(beat,0.0,1.0));
    vec3 rgb = gain*(a*first_color+b*second_color);
    return MakerMoireGrating(rgb,max(a,b),a*b);
}

struct MakerRNW { vec2 warped; float original_radius; float warped_radius; float factor; };
MakerRNW maker_rnw_eval(vec2 pos,vec2 center,float dm,float depth,float radius,float blend,float mode,float offset){
 if(any(isnan(pos))||any(isinf(pos))||any(isnan(center))||any(isinf(center))||isnan(dm)||isinf(dm))return MakerRNW(vec2(0.0),0.0,0.0,0.0);
 center=clamp(center,vec2(-1e6),vec2(1e6));
 vec2 q=clamp(pos,vec2(-1e6),vec2(1e6))-center;
 float h=depth*clamp(dm,0.0001,100.0), r=length(q);
 float factor=mix(1.0,radius/sqrt(dot(q,q)+h*h),blend);
 vec2 w=q*factor;
 if(mode>.5){float target=mode<1.5?min(r,radius):mode<2.5?max(r,radius):mode<3.5?radius:clamp(r+offset,0.,radius);float outR=mix(r,target,blend);w=(r>1e-8?q/r:vec2(1.,0.))*outR;factor=r>1e-8?outR/r:0.;}
 return MakerRNW(center+w,r,length(w),factor);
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
  vec2 v54_p0=(maker_uv-maker_rect_grid_center(maker_uv,vec2(u_n54_cell_width,u_n54_cell_height),vec2(u_n54_offset_x,u_n54_offset_y)));
  vec2 v38_p4=maker_pvf_eval(v54_p0,0.0,vec2(0.0),u_n38_fx,u_n38_fy,u_n38_sx,u_n38_sy,u_n38_px,u_n38_py,u_n38_orientation,u_n38_rotation,u_n38_rotation_speed,u_n38_strength,u_n38_displacement,u_n38_mode).displaced;
  float v56_p2=dot(maker_ifp_evaluate(maker_uv,u_time,u_n56_count,u_n56_extent_x,u_n56_extent_y,u_n56_radius_min,u_n56_radius_max,u_n56_speed,u_n56_variation,u_n56_sway,u_n56_frequency,u_n56_softness,u_n56_glow,u_n56_falloff,u_n56_seed,2),vec2(1.0));
  vec2 v99_p0=maker_rnw_eval(v38_p4,vec2(0.0),v56_p2,u_n99_depth,u_n99_radius,u_n99_blend,u_n99_restriction_mode,u_n99_radial_offset).warped;
  vec3 v77_p0=maker_moire_accum(v99_p0,vec2(0.0),0.12,0.12 + 0.10*sin(u_time*0.37),u_time*0.12,u_n77_density,u_n77_ratio,u_n77_width,u_n77_softness,u_n77_beat,u_n77_first_color,u_n77_second_color).color;
  fragColor=vec4(clamp(v77_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
