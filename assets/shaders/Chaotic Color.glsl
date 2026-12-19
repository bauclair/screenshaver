#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Geodesic Dual Cell Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Configurable Lattice Value Noise 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Triangular Lattice Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hopf Fibration Coordinate Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Inverse Bilinear Mapping 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Ray Intersection 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":2,"module_id":"screenshaver.fields.geodesic_dual_cell_field_3d","name":"Geodesic Dual Cell Field 3D"},{"id":10,"module_id":"screenshaver.noise.configurable_lattice_value_noise_3d","name":"Configurable Lattice Value Noise 3D"},{"id":15,"module_id":"screenshaver.noise.triangular_lattice_field","name":"Triangular Lattice Field"},{"id":21,"module_id":"screenshaver.coordinates.hopf_fibration_coordinate_field_3d","name":"Hopf Fibration Coordinate Field 3D"},{"id":28,"module_id":"screenshaver.coordinates.inverse_bilinear_mapping_2d","name":"Inverse Bilinear Mapping 2D"},{"id":66,"module_id":"screenshaver.geometry.height_field_ray_intersection_3d","name":"Height Field Ray Intersection 3D"}],"connections":[{"from":{"node":2,"id":"center","name":"Cell Center Direction","ty":"vec3"},"to":{"node":66,"id":"direction","name":"Ray Direction","ty":"vec3"}},{"from":{"node":10,"id":"gradient","name":"Gradient","ty":"vec3"},"to":{"node":21,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":15,"id":"callable_field","name":"Field 2D","ty":"field2d"},"to":{"node":66,"id":"height_field","name":"Height Field 2D","ty":"field2d"},"callable_output_id":"field"},{"from":{"node":21,"id":"base_direction","name":"Base Direction","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":28,"id":"u","name":"U Coordinate","ty":"float"},"to":{"node":10,"id":"frequency_multiplier","name":"Frequency Multiplier","ty":"float"}},{"from":{"node":66,"id":"hit_position","name":"Hit Position","ty":"vec3"},"to":{"node":21,"id":"center","name":"Center","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n2_gap = 5e-1;
const float u_n2_width = 5e-1;
const float u_n2_softness = 2.5e-1;
const float u_n10_frequency = 4e0;
const float u_n10_cx = 1e0;
const float u_n10_cy = 4.3e1;
const float u_n10_cz = 4.7e1;
const float u_n10_seed = 1e0;
const float u_n10_speed = 1e0;
const float u_n10_interpolation = 1e0;
const float u_n15_scale = 6e0;
const float u_n15_seed = 1e0;
const float u_n21_scale = 1e0;
const float u_n21_phase_offset = 0e0;
const float u_n28_outside = 0e0;
const float u_n28_tolerance = 1e-5;
const float u_n28_interior = 1e-4;
const float u_n66_height_bound = 1.5e0;
const float u_n66_max_distance = 1.6e1;
const float u_n66_samples = 3.2e1;
const float u_n66_normal_step = 8e-3;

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
struct MakerGeoDual {vec3 center;float metric;float interior;float boundary;float index;};
vec3 maker_geo_dual_unit(vec3 p){float l=length(p);return l>1e-8?p/l:vec3(0,0,1);}
MakerGeoDual maker_geo_dual(vec3 p,vec3 a,vec3 b,vec3 c,float gap,float width,float softness){
 vec3 q=maker_geo_dual_unit(p);vec3 vv[3]=vec3[3](maker_geo_dual_unit(a),maker_geo_dual_unit(b),maker_geo_dual_unit(c));int best=0;
 for(int i=1;i<3;i++)if(dot(q,vv[i])>dot(q,vv[best]))best=i;
 float clearance=1.57079632679;int valid=0;for(int i=0;i<3;i++){if(i==best)continue;vec3 delta=vv[best]-vv[i];float l=length(delta);if(l>1e-8){clearance=min(clearance,asin(clamp(dot(q,delta/l),0.0,1.0)));valid++;}}
 if(valid==0)return MakerGeoDual(vv[best],1.57079632679,0.0,0.0,float(best));
 float metric=radians(gap)*0.5-clearance;float soft=max(radians(softness),1e-6);float interior=1.0-smoothstep(-soft,soft,metric);float boundary=1.0-smoothstep(radians(width),radians(width)+soft,abs(metric));return MakerGeoDual(vv[best],metric,interior,boundary,float(best));
}
struct MakerCLVN { float noise; float signed_noise; vec3 gradient; };
float maker_clvn_hash(int n,uint seed){
 uint h=uint(n+800000000) ^ (seed*747796405u);
 h^=h>>16u; h*=2246822519u; h^=h>>13u; h*=3266489917u; h^=h>>16u;
 return float(h & 16777215u)/16777215.0;
}
MakerCLVN maker_clvn_eval(vec3 p,float offset,float mult,float freq,float cx,float cy,float cz,float seed,float speed,float interp){
 if(any(isnan(p))||any(isinf(p))||isnan(offset)||isinf(offset)||isnan(mult)||isinf(mult)||isnan(u_time)||isinf(u_time))return MakerCLVN(0.0,0.0,vec3(0.0));
 vec3 raw=clamp(p,vec3(-1e6),vec3(1e6))*freq*clamp(mult,-16.0,16.0)+vec3(speed*(clamp(u_time,-1e5,1e5)+clamp(offset,-1e5,1e5)));vec3 q=clamp(raw,vec3(-1e6),vec3(1e6));
 ivec3 cell=ivec3(floor(q)), c=ivec3(clamp(floor(vec3(cx,cy,cz)+0.5),vec3(1.0),vec3(257.0)));
 int n=cell.x*c.x+cell.y*c.y+cell.z*c.z;
 uint s=uint(clamp(floor(seed+0.5),0.0,65535.0));
 vec3 w=fract(q),t=w;vec3 dw=vec3(1.0);if(interp>=1.5)dw=30.0*t*t*(t-1.0)*(t-1.0);else if(interp>=0.5)dw=6.0*t*(1.0-t);
 if(interp>=1.5)w=w*w*w*(w*(6.0*w-15.0)+10.0); else if(interp>=0.5)w=w*w*(3.0-2.0*w);
 float a=mix(maker_clvn_hash(n,s),maker_clvn_hash(n+c.x,s),w.x);
 float b=mix(maker_clvn_hash(n+c.y,s),maker_clvn_hash(n+c.y+c.x,s),w.x);
 float d=mix(maker_clvn_hash(n+c.z,s),maker_clvn_hash(n+c.z+c.x,s),w.x);
 float e=mix(maker_clvn_hash(n+c.z+c.y,s),maker_clvn_hash(n+c.z+c.y+c.x,s),w.x);
 float v=clamp(mix(mix(a,b,w.y),mix(d,e,w.y),w.z),0.0,1.0);
 float dx=mix(mix(maker_clvn_hash(n+c.x,s)-maker_clvn_hash(n,s),maker_clvn_hash(n+c.y+c.x,s)-maker_clvn_hash(n+c.y,s),w.y),mix(maker_clvn_hash(n+c.z+c.x,s)-maker_clvn_hash(n+c.z,s),maker_clvn_hash(n+c.z+c.y+c.x,s)-maker_clvn_hash(n+c.z+c.y,s),w.y),w.z);vec3 g=vec3(dx,mix(b-a,e-d,w.z),mix(d,e,w.y)-mix(a,b,w.y))*dw*freq*clamp(mult,-16.0,16.0);g*=vec3(lessThan(abs(raw),vec3(1e6)))*vec3(lessThan(abs(p),vec3(1e6)));return MakerCLVN(v,2.0*v-1.0,g);
}
// Equilateral triangular lattice: inverse basis of (1,0), (1/2,sqrt(3)/2).
vec2 maker_tri_grid(vec2 p){return vec2(p.x-0.577350269189626*p.y,1.154700538379252*p.y);}
vec3 maker_tri_weights(vec2 f){return (f.x+f.y<=1.0)?vec3(1.0-f.x-f.y,f.x,f.y):vec3(f.x+f.y-1.0,1.0-f.x,1.0-f.y);}
uint maker_tri_hash(ivec2 cell,uint seed){uvec2 q=uvec2(cell);uint h=(q.x*0x9e3779b9u)^(q.y*0x85ebca6bu)^seed;h^=h>>16;h*=0x7feb352du;h^=h>>15;h*=0x846ca68bu;h^=h>>16;return h;}
float maker_tri_vertex(ivec2 cell,uint seed){return float(maker_tri_hash(cell,seed)&0x00ffffffu)*(1.0/16777215.0);}
float maker_tri_field(vec2 p,float scale,float seed){vec2 q=maker_tri_grid(p*max(scale,0.0001));ivec2 cell=ivec2(floor(q));vec2 f=fract(q);uint s=uint(max(seed,0.0));vec3 w=maker_tri_weights(f);if(f.x+f.y<=1.0){return dot(w,vec3(maker_tri_vertex(cell,s),maker_tri_vertex(cell+ivec2(1,0),s),maker_tri_vertex(cell+ivec2(0,1),s)));}return dot(w,vec3(maker_tri_vertex(cell+ivec2(1,1),s),maker_tri_vertex(cell+ivec2(0,1),s),maker_tri_vertex(cell+ivec2(1,0),s)));}

struct MakerTopology_hopf_fibration_coordinate_field_3d {vec3 base_direction; float longitude; float colatitude; float fiber_phase; float fiber_phase_valid; float stereographic_radius; float base_radius;};
MakerTopology_hopf_fibration_coordinate_field_3d maker_hopf_fibration_coordinate_field_3d(vec3 position,vec3 center,float scale,float phase_offset){
vec3 x=clamp((position-center)*scale,vec3(-1e6),vec3(1e6));float r2=dot(x,x),den=1.+r2;vec2 a=2.*x.xy/den,b=vec2(2.*x.z,r2-1.)/den;vec3 h=vec3(2.*dot(a,b),2.*(a.y*b.x-a.x*b.y),dot(a,a)-dot(b,b));float lon=length(h.xy)>1e-8?atan(h.y,h.x):0.;float valid=step(1e-6,length(a));float phase=valid>.5?atan(a.y,a.x)+phase_offset:0.;return MakerTopology_hopf_fibration_coordinate_field_3d(h,lon,acos(clamp(h.z,-1.,1.)),phase,valid,sqrt(r2),length(h));
}
struct MakerIBResult { vec2 uv; float inside; float valid; float error; float jac; };
float maker_ib_det(vec2 a,vec2 b){return a.x*b.y-a.y*b.x;}
bool maker_ib_finite(vec2 p){return !any(isnan(p))&&!any(isinf(p));}
MakerIBResult maker_ib_candidate(float u,vec2 x,vec2 e,vec2 f,vec2 g,float orientation,float eps,float interior,float scale){
 MakerIBResult r=MakerIBResult(vec2(0),0.0,0.0,0.0,0.0);
 vec2 axis=f+u*g; float den=dot(axis,axis);
 if(isnan(u)||isinf(u)||abs(u)>1e6||den<eps*eps)return r;
 float v=dot(x-u*e,axis)/den; vec2 uv=vec2(u,v);
 if(!maker_ib_finite(uv)||abs(v)>1e6)return r;
 float j=maker_ib_det(e+v*g,axis); float err=length(u*e+v*axis-x);
 if(j*orientation<=eps||err>eps*max(1.0,length(x))*8.0)return r;
 r.uv=uv; r.valid=1.0; r.inside=all(greaterThanEqual(uv,vec2(-interior)))&&all(lessThanEqual(uv,vec2(1.0+interior)))?1.0:0.0;
 r.error=err*scale; r.jac=j*scale*scale; return r;
}
MakerIBResult maker_ib_solve(vec2 p,vec2 a,vec2 b,vec2 c,vec2 d,float mode,float tolerance,float interior){
 MakerIBResult bad=MakerIBResult(vec2(0),0.0,0.0,0.0,0.0);
 if(!maker_ib_finite(p)||!maker_ib_finite(a)||!maker_ib_finite(b)||!maker_ib_finite(c)||!maker_ib_finite(d))return bad;
 if(max(max(length(a),length(b)),max(max(length(c),length(d)),length(p)))>1e12)return bad;
 float eps=clamp(tolerance,1e-6,1e-3);
 float s=max(max(length(b-a),length(c-b)),max(length(d-c),length(a-d)));
 if(s<1e-12)return bad;
 vec2 e=(b-a)/s,f=(d-a)/s,g=(c-b-d+a)/s,x=(p-a)/s;
 if(!maker_ib_finite(x)||length(x)>1e6)return bad;
 float j0=maker_ib_det(e,f),orient=sign(j0);
 if(abs(j0)<=eps||orient*maker_ib_det(e,f+g)<=eps||orient*maker_ib_det(e+g,f)<=eps||orient*maker_ib_det(e+g,f+g)<=eps)return bad;
 // Eliminate v from x-u*e = v*(f+u*g).
 float qa=-maker_ib_det(e,g),qb=maker_ib_det(x,g)-maker_ib_det(e,f),qc=maker_ib_det(x,f);
 MakerIBResult r=bad;
 if(abs(qa)<=eps*max(abs(qb),1e-6)){
   if(abs(qb)<=eps)return bad;
   r=maker_ib_candidate(-qc/qb,x,e,f,g,orient,eps,interior,s);
 }else{
   float disc=qb*qb-4.0*qa*qc;
   if(disc<0.0)return bad;
   float q=-0.5*(qb+(qb>=0.0?1.0:-1.0)*sqrt(disc));
   MakerIBResult r1=maker_ib_candidate(q/qa,x,e,f,g,orient,eps,interior,s);
   MakerIBResult r2=bad;
   if(abs(q)>1e-20)r2=maker_ib_candidate(qc/q,x,e,f,g,orient,eps,interior,s);
   if(r1.valid>0.5&&r2.valid>0.5&&length(r1.uv-r2.uv)>eps*8.0){
      if(r1.inside==r2.inside)return bad;
      if(r1.inside>r2.inside)r=r1;else r=r2;
   }else {if(r1.valid>0.5)r=r1;else r=r2;}
 }
 if(r.valid<0.5)return bad;
 if(mode>=0.5&&mode<1.5)r.uv=clamp(r.uv,0.0,1.0);
 else if(mode>=1.5&&r.inside<0.5)r.uv=vec2(0);
 return r;
}
struct MakerHeightHit { vec3 hit_position; vec2 surface_xy; vec3 normal; float distance; float mask; };

float maker_callable_15_0(vec3 maker_position);
float maker_field2d_15_1(vec2 p);
float maker_callable_15_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_tri_field((maker_position).xy,u_n15_scale,u_n15_seed);}
float maker_field2d_15_1(vec2 p){return maker_callable_15_0(vec3(p,0.0));}
float maker_height_residual_66(vec3 point) {
    return point.z - maker_field2d_15_1(point.xy);
}

MakerHeightHit maker_height_intersection_66(vec3 origin, vec3 direction,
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

    int count = int(clamp(round(samples),8.0,32.0));
    float lo = near_t;
    float hi = near_t;
    float a = maker_height_residual_66(origin+ray*lo);
    bool found = abs(a) < 1e-5;
    for (int i=1; i<=count && !found; ++i) {
        hi = mix(near_t,far_t,float(i)/float(count));
        float b = maker_height_residual_66(origin+ray*hi);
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

    for (int i=0; i<6 && hi > lo; ++i) {
        float mid = 0.5*(lo+hi);
        float b = maker_height_residual_66(origin+ray*mid);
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
    float gx = maker_field2d_15_1(point.xy+x)-maker_field2d_15_1(point.xy-x);
    float gy = maker_field2d_15_1(point.xy+y)-maker_field2d_15_1(point.xy-y);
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
  float v28_p1=maker_ib_solve(maker_uv,vec2(-1.0,-1.0),vec2(1.0,-1.0),vec2(1.0,1.0),vec2(-1.0,1.0),u_n28_outside,u_n28_tolerance,u_n28_interior).uv.x;
  vec3 v10_p2=maker_clvn_eval(vec3(maker_uv,0.0),0.0,v28_p1,u_n10_frequency,u_n10_cx,u_n10_cy,u_n10_cz,u_n10_seed,u_n10_speed,u_n10_interpolation).gradient;
  vec3 v2_p0=maker_geo_dual(vec3(maker_uv,0.0),vec3(1,0,0),vec3(0,1,0),vec3(0,0,1),u_n2_gap,u_n2_width,u_n2_softness).center;
  MakerHeightHit maker_height_hit_66=maker_height_intersection_66(vec3(0.0,-3.0,2.2),v2_p0,u_n66_height_bound,u_n66_max_distance,u_n66_samples,u_n66_normal_step);
  vec3 v66_p0=maker_height_hit_66.hit_position;
  vec2 v66_p1=maker_height_hit_66.surface_xy;
  vec3 v66_p2=maker_height_hit_66.normal;
  float v66_p3=maker_height_hit_66.distance;
  float v66_p4=maker_height_hit_66.mask;
  vec3 v21_p0=maker_hopf_fibration_coordinate_field_3d(v10_p2,v66_p0,u_n21_scale,u_n21_phase_offset).base_direction;
  fragColor=vec4(clamp(v21_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
