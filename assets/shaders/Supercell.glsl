#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Value Noise 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Screen Color Blend — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Ray Intersection 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multilayer Interference Material Response — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multiscale Cyclic Vector Warp 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":4,"module_id":"screenshaver.noise.value2d","name":"Value Noise 2D"},{"id":36,"module_id":"screenshaver.compositing.screen_color_blend","name":"Screen Color Blend"},{"id":73,"module_id":"screenshaver.geometry.height_field_ray_intersection_3d","name":"Height Field Ray Intersection 3D"},{"id":113,"module_id":"screenshaver.materials.multilayer_interference_material_response","name":"Multilayer Interference Material Response"},{"id":174,"module_id":"screenshaver.coordinates.multiscale_cyclic_vector_warp_3d","name":"Multiscale Cyclic Vector Warp 3D"}],"connections":[{"from":{"node":4,"id":"callable_field","name":"Field 2D","ty":"field2d"},"to":{"node":73,"id":"height_field","name":"Height Field 2D","ty":"field2d"},"callable_output_id":"value"},{"from":{"node":36,"id":"color","name":"Screened Color","ty":"vec3"},"to":{"node":113,"id":"normal","name":"Surface Normal","ty":"vec3"}},{"from":{"node":73,"id":"hit_position","name":"Hit Position","ty":"vec3"},"to":{"node":113,"id":"view","name":"View Direction","ty":"vec3"}},{"from":{"node":113,"id":"reflectance","name":"Reflectance","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":174,"id":"displacement","name":"Displacement","ty":"vec3"},"to":{"node":36,"id":"color_b","name":"Color B","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n4_scale = 4e0;
const float u_n36_strength = 1e0;
const float u_n73_height_bound = 1.5e0;
const float u_n73_max_distance = 1.6e1;
const float u_n73_samples = 3.2e1;
const float u_n73_normal_step = 8e-3;
const float u_n113_pairs = 4e0;
const float u_n113_ior_a = 1.46e0;
const float u_n113_ior_b = 2.1320617e0;
const float u_n113_thickness_a = 8.4e1;
const float u_n113_thickness_b = 6.4e1;
const float u_n113_substrate = 1.52e0;
const float u_n113_strength = 1e0;
const float u_n113_exposure = 1e0;
const float u_n174_iterations = 3.75e0;
const float u_n174_frequency = 2e0;
const float u_n174_frequency_multiplier = 2e0;
const float u_n174_amplitude = 5e-1;
const float u_n174_amplitude_multiplier = 5e-1;
const float u_n174_speed = 1e0;
const float u_n174_phase_x = -1.3285715e2;
const float u_n174_phase_y = 2.1428572e1;
const float u_n174_phase_z = 0e0;
const float u_n174_permutation = 0e0;
const float u_n174_waveform = 1e0;
const float u_n174_sampling_mode = 0e0;
const float u_n174_cell_size = 1.5e-1;
const float u_n174_edge_softness = 1.2e-1;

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
#if __VERSION__ < 130
float maker_value_hash(ivec2 p) {
    vec2 cell = vec2(p);
    vec3 q = fract(vec3(cell, cell.x) * vec3(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 19.19);
    return fract((q.x + q.y) * q.z);
}
#else
float maker_value_hash(ivec2 p){uvec2 q=uvec2(p);uint h=q.x*1597334677u+q.y*3812015801u+1013904223u;h^=h>>16;h*=2246822519u;h^=h>>13;return float(h&0x00ffffffu)/16777215.0;}
#endif
float maker_value_lattice(vec2 p){ivec2 cell=ivec2(floor(p));vec2 f=fract(p);vec2 w=f*f*f*(f*(f*6.0-15.0)+10.0);float lo=mix(maker_value_hash(cell),maker_value_hash(cell+ivec2(1,0)),w.x);float hi=mix(maker_value_hash(cell+ivec2(0,1)),maker_value_hash(cell+ivec2(1,1)),w.x);return mix(lo,hi,w.y);}
struct MakerHeightHit { vec3 hit_position; vec2 surface_xy; vec3 normal; float distance; float mask; };


struct MakerMultiFilm{vec3 color;vec3 reflectance;vec3 transmittance;float intensity;};
vec4 maker_mfilm_layer(vec4 m,float n,float thickness,float wavelength,float snell,float polarization){
 float cosine=sqrt(max(1.0-snell*snell/(n*n),1e-8));
 float y=polarization<.5?n*cosine:n/cosine;
 float phase=6.28318530718*n*thickness*cosine/wavelength,c=cos(phase),s=sin(phase);
 return vec4(m.x*c-m.y*y*s,m.x*s/y+m.y*c,m.z*c+m.w*y*s,m.w*c-m.z*s/y);
}
float maker_mfilm_reflect(float wl,float snell,float ci,float na,float nb,float ta,float tb,float substrate,int count,float pol){
 vec4 m=vec4(1,0,0,1);
 for(int i=0;i<6;++i){
  if(i>=count)break;
  m=maker_mfilm_layer(m,na,ta,wl,snell,pol);
  m=maker_mfilm_layer(m,nb,tb,wl,snell,pol);
 }
 float cs=sqrt(max(1.0-snell*snell/(substrate*substrate),1e-8));
 float y0=pol<.5?ci:1.0/ci,ys=pol<.5?substrate*cs:substrate/cs;
 vec2 a=y0*vec2(m.x,m.y*ys),b=vec2(m.w*ys,m.z);
 return clamp(dot(a-b,a-b)/max(dot(a+b,a+b),1e-12),0.0,1.0);
}
float maker_mfilm_band(float wl,float snell,float ci,float na,float nb,float ta,float tb,float sub,int count){
 return .5*(maker_mfilm_reflect(wl,snell,ci,na,nb,ta,tb,sub,count,0.0)+maker_mfilm_reflect(wl,snell,ci,na,nb,ta,tb,sub,count,1.0));
}
MakerMultiFilm maker_mfilm_eval(vec3 n,vec3 view,float mult,vec3 base,float pairs,float na,float nb,float ta,float tb,float sub,float strength,float exposure){
 float nl=length(n),vl=length(view);n=nl>1e-7?n/nl:vec3(0,0,-1);view=vl>1e-7?view/vl:n;
 float ci=clamp(abs(dot(n,view)),.0001,1.0),snell=sqrt(max(1.0-ci*ci,0.0));
 int count=int(clamp(floor(pairs+.5),1.0,6.0));
 na=max(na,1.0001);nb=max(nb,1.0001);sub=max(sub,1.0001);mult=clamp(mult,0.0,8.0);
 ta=clamp(ta,0.0,450.0)*mult;tb=clamp(tb,0.0,450.0)*mult;
 vec3 R=vec3(maker_mfilm_band(650.0,snell,ci,na,nb,ta,tb,sub,count),maker_mfilm_band(550.0,snell,ci,na,nb,ta,tb,sub,count),maker_mfilm_band(450.0,snell,ci,na,nb,ta,tb,sub,count));
 vec3 T=1.0-R;
 vec3 result=mix(max(base,vec3(0.0)),R+T*max(base,vec3(0.0)),clamp(strength,0.0,1.0));
 return MakerMultiFilm(max(exposure,0.0)*result,R,T,dot(R,vec3(.2126,.7152,.0722)));
}

struct MakerMCVW { vec3 warped; vec3 displacement; float magnitude; };
MakerMCVW maker_mcvw_eval(vec3 p,float t,float strength,vec3 phase,float count,float freq,float fm,float amp,float am,float speed,float px,float py,float pz,float perm,float wave,float sampling_mode,float cell_size,float edge_softness){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(t)||isinf(t)||isnan(strength)||isinf(strength))return MakerMCVW(vec3(0),vec3(0),0.0);
 p=clamp(p,vec3(-1e4),vec3(1e4)); vec3 delta=vec3(0.0);
 phase=clamp(phase,vec3(-1e5),vec3(1e5))+radians(vec3(px,py,pz))+clamp(t,-1e5,1e5)*speed;
 int n=int(clamp(floor(count+0.5),1.0,8.0));
 float a=amp*clamp(strength,-4.0,4.0);
 for(int k=0;k<8;k++){
  if(k>=n)break;
  vec3 q=p+delta;
  if(sampling_mode>=0.5){
   float cell=max(cell_size,0.005);
   vec3 grid=q/cell;
   vec3 base=floor(grid);
   float softness=clamp(edge_softness,0.0,1.0);
   vec3 blend=step(vec3(0.5),fract(grid));
   if(softness>0.0){
    float half_transition=0.5*softness;
    blend=smoothstep(vec3(0.5-half_transition),vec3(0.5+half_transition),fract(grid));
   }
   q=(base+blend)*cell;
  }
  vec3 v=perm<0.5?q.yzx:(perm<1.5?q.zxy:q);
  vec3 arg=v*freq+phase;
  delta+=a*(wave<0.5?sin(arg):cos(arg));
  freq=min(freq*fm,4096.0); a*=am;
 }
 return MakerMCVW(p+delta,delta,length(delta));
}
float maker_callable_4_0(vec3 maker_position);
float maker_field2d_4_1(vec2 p);
float maker_callable_4_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_value_lattice((maker_position).xy*u_n4_scale+vec2(u_time*0.17,-u_time*0.11));}
float maker_field2d_4_1(vec2 p){return maker_callable_4_0(vec3(p,0.0));}
float maker_height_residual_73(vec3 point) {
    return point.z - maker_field2d_4_1(point.xy);
}

MakerHeightHit maker_height_intersection_73(vec3 origin, vec3 direction,
        float height_bound, float max_distance, float samples, float normal_step) {
    float travel = max(max_distance,0.001);
    MakerHeightHit miss = MakerHeightHit(vec3(0),vec2(0),vec3(0,0,1),travel,0.0);
    float direction_length = length(direction);
    if (direction_length < 1e-7) return miss;
    vec3 ray = direction/direction_length;
    float bound = max(height_bound,0.001);
    float near_t = 0.0;
    float far_t = travel;
    if (abs(ray.z) < 1e-7) {
        if (abs(origin.z) > bound) return miss;
    } else {
        vec2 slab = (vec2(-bound,bound)-origin.z)/ray.z;
        near_t = max(0.0,min(slab.x,slab.y));
        far_t = min(travel,max(slab.x,slab.y));
        if (far_t < near_t) return miss;
    }

    int count = int(clamp(floor(clamp(samples,8.0,32.0)+0.5),8.0,32.0));
    float lo = near_t;
    float hi = near_t;
    float a = maker_height_residual_73(origin+ray*lo);
    bool found = abs(a) < 1e-5;
    for (int i=1; i<=32; ++i) {
        if (i>count || found) break;
        hi = mix(near_t,far_t,float(i)/float(count));
        float b = maker_height_residual_73(origin+ray*hi);
        if (abs(b) < 1e-5) {
            lo = hi;
            found = true;
        } else if ((a < 0.0) != (b < 0.0)) {
            found = true;
        } else {
            lo = hi;
            a = b;
        }
    }
    if (!found) return miss;

    for (int i=0; i<6; ++i) {
        if (hi <= lo) break;
        float mid = 0.5*(lo+hi);
        float b = maker_height_residual_73(origin+ray*mid);
        if ((a < 0.0) == (b < 0.0)) {
            lo = mid;
            a = b;
        } else {
            hi = mid;
        }
    }
    float distance = 0.5*(lo+hi);
    vec3 point = origin+ray*distance;
    float dx = max(normal_step,0.0001);
    vec2 x = vec2(dx,0), y = vec2(0,dx);
    float gx = maker_field2d_4_1(point.xy+x)-maker_field2d_4_1(point.xy-x);
    float gy = maker_field2d_4_1(point.xy+y)-maker_field2d_4_1(point.xy-y);
    return MakerHeightHit(point,point.xy,normalize(vec3(-gx,-gy,2.0*dx)),distance,1.0);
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
  vec3 v174_p1=maker_mcvw_eval(vec3(maker_uv,0.0),u_time+0.0,1.0,vec3(0.0),u_n174_iterations,u_n174_frequency,u_n174_frequency_multiplier,u_n174_amplitude,u_n174_amplitude_multiplier,u_n174_speed,u_n174_phase_x,u_n174_phase_y,u_n174_phase_z,u_n174_permutation,u_n174_waveform,u_n174_sampling_mode,u_n174_cell_size,u_n174_edge_softness).displacement;
  vec3 v36_p0=mix(clamp(vec3(0.1,0.2,0.8),0.0,1.0),vec3(1.0)-(vec3(1.0)-clamp(vec3(0.1,0.2,0.8),0.0,1.0))*(vec3(1.0)-clamp(v174_p1,0.0,1.0)),clamp(u_n36_strength,0.0,1.0));
  MakerHeightHit maker_height_hit_73=maker_height_intersection_73(vec3(0.0,-3.0,2.2),normalize(vec3(maker_uv.x,1.0+0.5*maker_uv.y,maker_uv.y-0.58)),u_n73_height_bound,u_n73_max_distance,u_n73_samples,u_n73_normal_step);
  vec3 v73_p0=maker_height_hit_73.hit_position;
  vec2 v73_p1=maker_height_hit_73.surface_xy;
  vec3 v73_p2=maker_height_hit_73.normal;
  float v73_p3=maker_height_hit_73.distance;
  float v73_p4=maker_height_hit_73.mask;
  vec3 v113_p1=maker_mfilm_eval(v36_p0,v73_p0,1.0,vec3(.06,.04,.09),u_n113_pairs,u_n113_ior_a,u_n113_ior_b,u_n113_thickness_a,u_n113_thickness_b,u_n113_substrate,u_n113_strength,u_n113_exposure).reflectance;
  fragColor=vec4(clamp(v113_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
