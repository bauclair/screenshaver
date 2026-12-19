#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polar Coordinate Mapping 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Edge-Matched Ribbon Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cyclic Exponential Coordinate Scaling 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Fractal Orbit Variation Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radial Normalization Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":37,"module_id":"screenshaver.coordinates.polar_coordinate_mapping_2d","name":"Polar Coordinate Mapping 2D"},{"id":75,"module_id":"screenshaver.patterns.edge_matched_ribbon_accumulation_2d","name":"Edge-Matched Ribbon Accumulation 2D"},{"id":86,"module_id":"screenshaver.coordinates.cyclic_exponential_coordinate_scaling_2d","name":"Cyclic Exponential Coordinate Scaling 2D"},{"id":88,"module_id":"screenshaver.fields.fractal_orbit_variation_field","name":"Fractal Orbit Variation Field"},{"id":106,"module_id":"screenshaver.coordinates.radial_normalization_warp_2d","name":"Radial Normalization Warp 2D"}],"connections":[{"from":{"node":37,"id":"direction","name":"Circular Direction","ty":"vec2"},"to":{"node":86,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":75,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":86,"id":"scaled","name":"Scaled Position","ty":"vec2"},"to":{"node":106,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":88,"id":"variation","name":"Orbit Variation","ty":"float"},"to":{"node":106,"id":"depth_multiplier","name":"Depth Multiplier","ty":"float"}},{"from":{"node":106,"id":"warped","name":"Warped Position","ty":"vec2"},"to":{"node":75,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n37_center_x = 0e0;
const float u_n37_center_y = 0e0;
const float u_n37_radial_scale = 1e0;
const float u_n37_angular_scale = 1e0;
const float u_n37_radial_speed = 0e0;
const float u_n37_angular_speed = 0e0;
const float u_n37_angular_offset = 0e0;
const float u_n37_radial_mapping = 0e0;
const float u_n37_radius_floor = 1e-2;
const float u_n37_radial_exponent = 1e0;
const float u_n37_angular_mapping = 0e0;
const float u_n75_scale = 5e0;
const float u_n75_width = 8e-2;
const float u_n75_crossings = 3.8e-1;
const float u_n75_seed = 0e0;
const float u_n75_trim_width = 2.4e-1;
const vec3 u_n75_core = vec3(9.588137e-1,2.6360473e-1,1.3427284e-2);
const vec3 u_n75_trim = vec3(2.553665e-1,5.3996197e-3,6.3743526e-1);
const vec3 u_n75_accent = vec3(7.114098e-1,5.747959e-2,7.570969e-1);
const vec3 u_n75_background = vec3(9.958234e-1,7.64583e-1,8.0160236e-1);
const float u_n86_ratio = 4e0;
const float u_n86_frequency = 5e-1;
const float u_n86_phase = 0e0;
const float u_n86_base = 1e0;
const float u_n86_direction = 0e0;
const float u_n86_mode = 0e0;
const float u_n88_iterations = 7e0;
const float u_n88_inversion = 9e-1;
const float u_n88_radius_floor = 1.8e-1;
const float u_n88_offset = 6.5e-1;
const float u_n88_sensitivity = 3e0;
const float u_n88_decay = 8.4e-1;
const float u_n88_orbit_metric = 0e0;
const float u_n88_response_exponent = 1e0;
const float u_n106_depth = 1.2e0;
const float u_n106_radius = 1e0;
const float u_n106_blend = 1e0;
const float u_n106_restriction_mode = 0e0;
const float u_n106_radial_offset = 0e0;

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
float maker_linear_polar_angle(vec2 v){
 if(dot(v,v)<1e-16)return 0.0;
 if(v.x==0.0)return sign(v.y)*1.5707963267948966;
 return atan(v.y,v.x);
}
vec2 maker_linear_polar_direction(vec2 v){float r=length(v);return r<1e-8?vec2(1.0,0.0):v/r;}
vec2 maker_linear_polar_map(vec2 v,float t,float rs,float ascale,float rv,float av,float offset){
 return vec2(rs*length(v)-rv*t,ascale*maker_linear_polar_angle(v)-av*t+radians(offset));
}
vec2 maker_extended_polar_map(vec2 v,float t,float rs,float ascale,float rv,float av,float offset,float rm,float eps,float exponent,float am){
 if(rm<0.5 && am<0.5)return maker_linear_polar_map(v,t,rs,ascale,rv,av,offset);
 float r=length(v), a=maker_linear_polar_angle(v);
 if(rm>=0.5 && rm<1.5)r=1.0/max(r,max(eps,0.0001));
 else if(rm>=1.5 && rm<2.5)r=log(1.0+r);
 else if(rm>=2.5)r=pow(r,max(exponent,0.1));
 if(am>=0.5)a=mod(a+1.5707963267948966,3.141592653589793)-1.5707963267948966;
 return vec2(rs*r-rv*t,ascale*a-av*t+radians(offset));
}
float maker_accum_ribbon_hash(ivec2 cell, uint seed, uint axis) {
    uint h = uint(cell.x)*1597334677u ^ uint(cell.y)*3812015801u ^ seed*747796405u ^ axis*2891336453u;
    h ^= h >> 16; h *= 2246822519u; h ^= h >> 13; h *= 3266489917u; h ^= h >> 16;
    return float(h & 65535u) / 65536.0;
}

float maker_accum_ribbon_curve(vec2 p, vec2 a, vec2 b, vec2 c, vec2 d) {
    vec2 previous = a;
    float nearest = 2.0;
    for (int i = 1; i <= 10; ++i) {
        float t = float(i) / 10.0;
        vec2 k = mix(mix(a,b,t),mix(b,c,t),t);
        vec2 l = mix(mix(b,c,t),mix(c,d,t),t);
        vec2 next = mix(k,l,t);
        vec2 segment = next - previous;
        float u = clamp(dot(p-previous,segment)/max(dot(segment,segment),1e-8),0.0,1.0);
        vec2 error = p - previous - segment*u;
        nearest = min(nearest,dot(error,error));
        previous = next;
    }
    return sqrt(nearest);
}

vec4 maker_accum_ribbon_geometry(vec2 position, float scale, float width, float crossings, float seed_value) {
    float repeats = max(scale,0.001);
    vec2 q = clamp(position * repeats,vec2(-32760),vec2(32760));
    ivec2 cell = ivec2(floor(q));
    vec2 p = fract(q);
    uint seed = uint(clamp(round(seed_value),0.0,65535.0));
    vec2 west = vec2(0,mix(0.32,0.68,maker_accum_ribbon_hash(cell,seed,0u)));
    vec2 east = vec2(1,mix(0.32,0.68,maker_accum_ribbon_hash(cell+ivec2(1,0),seed,0u)));
    vec2 south = vec2(mix(0.32,0.68,maker_accum_ribbon_hash(cell,seed,1u)),0);
    vec2 north = vec2(mix(0.32,0.68,maker_accum_ribbon_hash(cell+ivec2(0,1),seed,1u)),1);
    vec2 dx = vec2(0.28,0);
    vec2 dy = vec2(0,0.28);
    float d1, d2;
    bool crossing = maker_accum_ribbon_hash(cell,seed,2u) < crossings;
    if (crossing) {
        d1 = maker_accum_ribbon_curve(p,west,west+dx,east-dx,east);
        d2 = maker_accum_ribbon_curve(p,south,south+dy,north-dy,north);
    } else if (maker_accum_ribbon_hash(cell,seed,3u) < 0.5) {
        d1 = maker_accum_ribbon_curve(p,west,west+dx,north-dy,north);
        d2 = maker_accum_ribbon_curve(p,east,east-dx,south+dy,south);
    } else {
        d1 = maker_accum_ribbon_curve(p,west,west+dx,south+dy,south);
        d2 = maker_accum_ribbon_curve(p,east,east-dx,north-dy,north);
    }
    float w = clamp(width,0.001,0.12);
    float first = 1.0-smoothstep(0.0,w,d1);
    float second = 1.0-smoothstep(0.0,w,d2);
    float near_edge = min(min(p.x,1.0-p.x),min(p.y,1.0-p.y));
    float bridge = crossing ? first*smoothstep(0.08,0.25,near_edge) : 0.0;
    float d = min(d1,d2);
    return vec4(max(first+0.5*bridge,second*(1.0-bridge)),(d-w)/repeats,
                1.0-smoothstep(w*0.82,w,d),bridge);
}

struct MakerColoredRibbons { vec3 color; float mask; float overpass; };

MakerColoredRibbons maker_colored_ribbons(vec2 position, float scale, float width, float crossings,
        float seed, float trim_width, vec3 core, vec3 trim, vec3 accent, vec3 background) {
    vec4 geometry = maker_accum_ribbon_geometry(position,scale,width,crossings,seed);
    float tile_scale = max(scale,0.001);
    float w = clamp(width,0.001,0.12);
    float edge = geometry.y*tile_scale;
    float trim_size = w*clamp(trim_width,0.0,0.8);
    float rim = trim_size > 0.0 ? smoothstep(-trim_size,-0.5*trim_size,edge) : 0.0;
    float raised = clamp(geometry.w,0.0,1.0);
    vec3 enamel = mix(core,accent,raised)*(0.72+0.28*clamp(geometry.x,0.0,1.0));
    vec3 ribbon_color = mix(enamel,trim,rim);
    return MakerColoredRibbons(mix(background,ribbon_color,geometry.z),geometry.z,raised*geometry.z);
}

vec4 maker_cecs_eval(vec2 p,vec2 center,float offset,float modulation,float ratio,float freq,float phase,float base,float direction,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(offset)||isinf(offset)||isnan(modulation)||isinf(modulation)||isnan(u_time)||isinf(u_time))return vec4(0.0);
 float t=clamp(u_time+offset,-1e5,1e5);float q=fract(freq*t+phase+clamp(modulation,-1e5,1e5));float progress=mode<0.5?q:1.0-abs(2.0*q-1.0);float scale=base*exp((direction<0.5?-1.0:1.0)*progress*log(ratio));vec2 c=clamp(center,vec2(-1e6),vec2(1e6));vec2 v=c+scale*(clamp(p,vec2(-1e6),vec2(1e6))-c);return vec4(v,scale,q);
}
vec2 maker_bcc_orbit_signal(vec3 p,float count,float gain,float radius_floor,float offset,float sensitivity,float decay,float metric,float exponent){
 vec3 q=p;float last=length(q);float total=0.0;float weight=1.0;float weights=0.0;
 for(int i=0;i<32;i++){
  if(float(i)>=floor(count+0.5))break;
  vec3 f=abs(q+vec3(0.21,-0.17,0.09));
  float r2=max(dot(f,f),radius_floor*radius_floor);
  q=clamp(gain*f/r2-vec3(offset,offset*0.61,offset*1.13),vec3(-10000.0),vec3(10000.0));
  float current=length(q);
  float change=abs(current-last)/(1.0+current+last);
  if(metric>1.5)change=abs(current*current-last*last);
  else if(metric>0.5)change=abs(current-last);
  float response=exponent==1.0?change:pow(change,clamp(exponent,0.25,4.0));
  total+=weight*(1.0-exp(-sensitivity*response));
  weights+=weight;
  weight*=clamp(decay,0.1,1.0);
  last=current;
 }
 float v=clamp(total/max(weights,0.00001),0.0,1.0);
 return vec2(v,1.0-v);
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
  vec2 v37_p3=maker_linear_polar_direction((maker_uv-vec2(u_n37_center_x,u_n37_center_y)));
  vec2 v86_p0=maker_cecs_eval(v37_p3,vec2(0.0),0.0,0.0,u_n86_ratio,u_n86_frequency,u_n86_phase,u_n86_base,u_n86_direction,u_n86_mode).xy;
  float v88_p0=maker_bcc_orbit_signal(vec3(maker_uv,0.35),u_n88_iterations,u_n88_inversion,u_n88_radius_floor,u_n88_offset,u_n88_sensitivity,u_n88_decay,u_n88_orbit_metric,u_n88_response_exponent).x;
  vec2 v106_p0=maker_rnw_eval(v86_p0,vec2(0.0),v88_p0,u_n106_depth,u_n106_radius,u_n106_blend,u_n106_restriction_mode,u_n106_radial_offset).warped;
  vec3 v75_p0=maker_colored_ribbons(v106_p0,u_n75_scale,u_n75_width,u_n75_crossings,u_n75_seed,u_n75_trim_width,u_n75_core,u_n75_trim,u_n75_accent,u_n75_background).color;
  fragColor=vec4(clamp(v75_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
