#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Triplanar Projection Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polyomino Tiling Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Circle Arrangement and Intersection Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Sinusoidal Wave Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":10,"module_id":"screenshaver.coordinates.triplanar_projection_coordinates_3d","name":"Triplanar Projection Coordinates 3D"},{"id":63,"module_id":"screenshaver.patterns.polyomino_tiling_field_2d","name":"Polyomino Tiling Field 2D"},{"id":154,"module_id":"screenshaver.geometry.circle_arrangement_intersection_field_2d","name":"Circle Arrangement and Intersection Field 2D"},{"id":162,"module_id":"screenshaver.coordinates.iterative_sinusoidal_wave_fold","name":"Iterative Sinusoidal Wave Fold"}],"connections":[{"from":{"node":10,"id":"xz","name":"XZ Coordinates","ty":"vec2"},"to":{"node":162,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":63,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":154,"id":"distance","name":"Distance","ty":"float"},"to":{"node":10,"id":"scale_multiplier","name":"Scale Multiplier","ty":"float"}},{"from":{"node":162,"id":"position","name":"Position","ty":"vec2"},"to":{"node":63,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n10_scale = 1e0;
const float u_n10_sharpness = 2e0;
const float u_n10_bias = 0e0;
const float u_n10_orientation = 0e0;
const float u_n10_coordinate_weighting = 0e0;
const float u_n63_layout = 2e0;
const float u_n63_pentomino_style = 0e0;
const float u_n63_randomize = 0e0;
const float u_n63_interval = 5e0;
const float u_n63_scale = 4.3541668e1;
const float u_n63_seed = 0e0;
const float u_n63_width = 2.1845236e-2;
const vec3 u_n63_color_a = vec3(8.118993e-2,6.615572e-1,6.645531e-1);
const vec3 u_n63_color_b = vec3(8.118993e-2,3.6987564e-1,6.645531e-1);
const vec3 u_n63_grout = vec3(8.118993e-2,6.645531e-1,3.758674e-1);
const float u_n154_count = 7e0;
const float u_n154_layout_mode = 0e0;
const float u_n154_central = 1e0;
const float u_n154_radius = 2.3e-1;
const float u_n154_spread = 2.3e-1;
const float u_n154_radius_progression = 0e0;
const float u_n154_aspect = 1e0;
const float u_n154_frequency_x = 2e0;
const float u_n154_frequency_y = 3e0;
const float u_n154_angle = 0e0;
const float u_n154_spin = 8e0;
const float u_n154_node_radius = 7e-3;
const float u_n154_half_width = 3.5e-3;
const float u_n154_softness = 2e-3;
const float u_n162_iterations = 7e0;
const float u_n162_frequency = 2.5354166e0;
const float u_n162_amplitude = 1.2e-1;
const float u_n162_speed = 5e-1;
const float u_n162_phase_offset = 6.5e-1;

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
struct MakerTPC { vec2 yz; vec2 xz; vec2 xy; vec3 weights; float wx; float wy; float wz; vec2 blended_coordinates; };
MakerTPC maker_tpc_eval(vec3 p,vec3 n,float sm,float scale,float sharpness,float bias,float orientation,float weighting){
 if(any(isnan(p))||any(isinf(p))||any(isnan(n))||any(isinf(n))||isnan(sm)||isinf(sm))return MakerTPC(vec2(0),vec2(0),vec2(0),vec3(0),0.,0.,0.,vec2(0));
 p=clamp(p,vec3(-1e10),vec3(1e10))*scale*clamp(sm,0.0001,100.0);
 float nm=max(abs(n.x),max(abs(n.y),abs(n.z)));
 n=nm>0.0?normalize(n/nm):vec3(0.0,0.0,1.0);
 vec3 q=max(abs(n)-clamp(bias,0.0,1.0),vec3(0.0));
 float qm=max(q.x,max(q.y,q.z));
 if(qm<=0.0){q=abs(n);qm=max(q.x,max(q.y,q.z));}
 vec3 w=pow(q/qm,vec3(clamp(sharpness,0.1,32.0)));w/=w.x+w.y+w.z;
 vec2 yz=p.yz,xz=p.xz,xy=p.xy;
 if(orientation>=0.5){yz.x*=n.x<0.0?-1.0:1.0;xz.x*=n.y>0.0?-1.0:1.0;xy.x*=n.z<0.0?-1.0:1.0;}
 vec3 cw=w; if(weighting>=0.5){cw=n;if(weighting>=1.5)cw/=abs(n.x)+abs(n.y)+abs(n.z);}
 return MakerTPC(yz,xz,xy,w,w.x,w.y,w.z,yz*cw.x+xz*cw.y+xy*cw.z);
}
#if __VERSION__ < 130
#define MAKER_POLYOMINO_SEED float
float maker_polyomino_hash(ivec2 p, float seed) {
    vec3 q = fract(vec3(vec2(p), seed) * vec3(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 19.19);
    return fract((q.x + q.y) * q.z);
}
float maker_polyomino_packed_owners(int row, bool upper) {
    if (row == 0) return upper ? 819.0 : 2833.0;
    if (row == 1) return upper ? 827.0 : 2993.0;
    if (row == 2) return upper ? 1911.0 : 2849.0;
    if (row == 3) return upper ? 1447.0 : 1825.0;
    if (row == 4) return upper ? 1450.0 : 2594.0;
    if (row == 5) return upper ? 1365.0 : 2598.0;
    if (row == 6) return upper ? 1096.0 : 1638.0;
    if (row == 7) return upper ? 1160.0 : 2454.0;
    if (row == 8) return upper ? 1096.0 : 2201.0;
    if (row == 9) return upper ? 0.0 : 9.0;
    return 0.0;
}
float maker_polyomino_packed_cells(int row, bool upper) {
    if (row == 0) return upper ? 3834.0 : 237111.0;
    if (row == 1) return upper ? 82.0 : 49536.0;
    if (row == 2) return upper ? 2009.0 : 78680.0;
    if (row == 3) return upper ? 709.0 : 41219.0;
    if (row == 4) return upper ? 3439.0 : 171304.0;
    if (row == 5) return upper ? 2269.0 : 96417.0;
    if (row == 6) return upper ? 2469.0 : 174366.0;
    if (row == 7) return upper ? 1104.0 : 86996.0;
    if (row == 8) return upper ? 2995.0 : 186866.0;
    if (row == 9) return upper ? 2865.0 : 179632.0;
    if (row == 10) return upper ? 1814.0 : 112666.0;
    if (row == 11) return upper ? 590.0 : 32903.0;
    return 0.0;
}
int maker_polyomino_unpack(float packedValue, int column, float base) {
    int shift = column - 3*(column/3);
    float divisor = shift == 0 ? 1.0 : (shift == 1 ? base : base*base);
    return int(mod(floor(packedValue / divisor), base));
}
#else
#define MAKER_POLYOMINO_SEED uint
uint maker_polyomino_hash(ivec2 p, uint seed) {
    uint v = uint(p.x) * 1597334677u ^ uint(p.y) * 3812015801u ^ seed * 277803737u;
    v = (v ^ (v >> 16u)) * 2246822519u;
    v = (v ^ (v >> 13u)) * 3266489917u;
    return v ^ (v >> 16u);
}

// Ownership by grid cell, then the five cells for each piece.
const int maker_polyomino_mosaic_owners[60] = int[60](
     1,  1, 11,  3,  3,  3,
     1, 11, 11, 11,  3,  3,
     1,  2, 11,  7,  7,  7,
     1,  2,  7,  7, 10,  5,
     2,  2, 10, 10, 10,  5,
     6,  2, 10,  5,  5,  5,
     6,  6,  6,  8,  4,  4,
     6,  9,  9,  8,  8,  4,
     9,  9,  8,  8,  4,  4,
     9,  0,  0,  0,  0,  0
);
const int maker_polyomino_mosaic_cells[60] = int[60](
    55, 56, 57, 58, 59,
     0,  6, 12, 18,  1,
    24, 13, 19, 25, 31,
     3,  4, 10,  5, 11,
    40, 52, 41, 47, 53,
    33, 34, 23, 29, 35,
    30, 36, 42, 37, 38,
    20, 15, 21, 16, 17,
    50, 39, 45, 51, 46,
    48, 54, 43, 49, 44,
    26, 32, 27, 22, 28,
     7,  2,  8, 14,  9
);

#endif

int maker_polyomino_owner(ivec2 c, ivec2 size, int layoutMode) {
    if (any(lessThan(c, ivec2(0))) || any(greaterThanEqual(c,size))) return -1;
    if (layoutMode == 0) return c.x;
    if (layoutMode == 1) return (c.y == 0 || (c.y == 1 && c.x == 0)) ? 0 : 1;
    if (layoutMode == 2) return ((c.y == 1 && c.x <= 2) || (c.y == 0 && c.x == 0)) ? 0 : 1;
    if (layoutMode == 3) return (c.y < 2 || (c.y == 2 && c.x == 0)) ? 0 : 1;
#if __VERSION__ < 130
    return maker_polyomino_unpack(maker_polyomino_packed_owners(c.y,c.x>=3),c.x,16.0);
#else
    return maker_polyomino_mosaic_owners[c.y * size.x + c.x];
#endif
}

float maker_polyomino_segment_squared(vec2 p, vec2 a, vec2 axis) {
    vec2 d = p-a;
    vec2 q = d-clamp(dot(d,axis),0.0,1.0)*axis;
    return dot(q,q);
}

#if __VERSION__ < 130
int maker_polyomino_shuffle(int stepIndex, float seed) {
    int first = int(floor(maker_polyomino_hash(ivec2(109,17),seed)*5.0));
    int slot = stepIndex - 5*(stepIndex/5);
    if (slot == 0) return first;
    int order[4];
    for (int i=0; i<4; ++i) {
        int index=first+i+1;
        order[i]=index-5*(index/5);
    }
    int group=stepIndex/5;
    for (int i=3; i>0; --i) {
        int j=int(floor(maker_polyomino_hash(ivec2(group,i),seed)*float(i+1)));
        int value=order[i];
        for (int k=0; k<4; ++k) {
            if (k==j) { order[i]=order[k]; order[k]=value; break; }
        }
    }
    for (int i=0; i<4; ++i) { if (i==slot-1) return order[i]; }
    return first;
}

#else
int maker_polyomino_shuffle(int stepIndex, uint seed) {
    // Keep one seeded layout at the start of each group. Shuffle the other
    // four, so each group uses all five without repeating at its boundary.
    int first = int(maker_polyomino_hash(ivec2(109, 17), seed) % 5u);
    int slot = stepIndex % 5;
    if (slot == 0) return first;
    int order[4];
    for (int i=0; i<4; ++i) order[i] = (first + i + 1) % 5;
    int group = stepIndex / 5;
    for (int i=3; i>0; --i) {
        int j = int(maker_polyomino_hash(ivec2(group, i), seed) % uint(i+1));
        int swapValue = order[i];
        order[i] = order[j];
        order[j] = swapValue;
    }
    return order[slot-1];
}

#endif

// x: edge distance in grid cells, y: piece random, zw: normalized piece coordinates.
vec4 maker_polyomino_sample(vec2 position, float cells, float layoutValue, float seed, float pentominoStyle, float randomize, float interval, float time) {
    int layoutMode = int(clamp(floor(layoutValue + 0.5),0.0,3.0));
    if (layoutMode == 3 && pentominoStyle >= 0.5) layoutMode = 4;
    MAKER_POLYOMINO_SEED tileSeed = MAKER_POLYOMINO_SEED(floor(seed+0.5));
    if (randomize >= 0.5) {
        int stepIndex = int(clamp(floor(max(time, 0.0) / max(interval, 0.5)), 0.0, 16777215.0));
        layoutMode = maker_polyomino_shuffle(stepIndex, tileSeed);
#if __VERSION__ < 130
        tileSeed = 65536.0*maker_polyomino_hash(ivec2(stepIndex,173),tileSeed);
#else
        tileSeed = maker_polyomino_hash(ivec2(stepIndex, 173), tileSeed);
#endif
    }
#if __VERSION__ < 130
    ivec2 size = layoutMode==0?ivec2(2,2):(layoutMode==1?ivec2(2,3):(layoutMode==2?ivec2(4,2):(layoutMode==3?ivec2(2,5):ivec2(6,10))));
#else
    const ivec2 blockSizes[5] = ivec2[5](ivec2(2,2),ivec2(2,3),ivec2(4,2),ivec2(2,5),ivec2(6,10));
    ivec2 size = blockSizes[layoutMode];
#endif
    vec2 q = position*cells;
    ivec2 block = ivec2(floor(q/vec2(size)));
    vec2 p = q - vec2(block*size);
#if __VERSION__ < 130
    float key = floor(8.0*maker_polyomino_hash(block,tileSeed));
    if (layoutMode==0 && key>=4.0) p=p.yx;
    if (mod(key,2.0)>=1.0) p.x=float(size.x)-p.x;
    if (mod(floor(0.5*key),2.0)>=1.0) p.y=float(size.y)-p.y;
#else
    uint key = maker_polyomino_hash(block,tileSeed);
    if (layoutMode == 0 && (key & 4u) != 0u) p = p.yx;
    if ((key & 1u) != 0u) p.x = float(size.x)-p.x;
    if ((key & 2u) != 0u) p.y = float(size.y)-p.y;
#endif
    ivec2 cell = clamp(ivec2(floor(p)),ivec2(0),size-1);
    int owner = maker_polyomino_owner(cell,size,layoutMode);
    float edgeSquared = 16.0;
    vec2 lower = vec2(size);
    vec2 upper = vec2(0.0);
    // Scan only this piece's five cells for the mixed mosaic.
    int candidateCount = layoutMode == 4 ? 5 : size.x * size.y;
#if __VERSION__ < 130
    for (int i=0; i<10; ++i) {
        if (i>=candidateCount) break;
        int index = layoutMode==4 ? maker_polyomino_unpack(maker_polyomino_packed_cells(owner,i>=3),i,64.0) : i;
#else
    for (int i=0; i<candidateCount; ++i) {
        int index = layoutMode == 4 ? maker_polyomino_mosaic_cells[owner * 5 + i] : i;
#endif
        ivec2 c = ivec2(index-(index/size.x)*size.x, index / size.x);
        if (layoutMode != 4 && maker_polyomino_owner(c,size,layoutMode) != owner) continue;
        vec2 v = vec2(c);
        lower = min(lower,v);
        upper = max(upper,v+1.0);
        if (maker_polyomino_owner(c-ivec2(1,0),size,layoutMode) != owner)
            edgeSquared = min(edgeSquared,maker_polyomino_segment_squared(p,v,vec2(0.0,1.0)));
        if (maker_polyomino_owner(c+ivec2(1,0),size,layoutMode) != owner)
            edgeSquared = min(edgeSquared,maker_polyomino_segment_squared(p,v+vec2(1.0,0.0),vec2(0.0,1.0)));
        if (maker_polyomino_owner(c-ivec2(0,1),size,layoutMode) != owner)
            edgeSquared = min(edgeSquared,maker_polyomino_segment_squared(p,v,vec2(1.0,0.0)));
        if (maker_polyomino_owner(c+ivec2(0,1),size,layoutMode) != owner)
            edgeSquared = min(edgeSquared,maker_polyomino_segment_squared(p,v+vec2(0.0,1.0),vec2(1.0,0.0)));
    }
#if __VERSION__ < 130
    float randomValue = maker_polyomino_hash(block,tileSeed+float(owner+1)*19.19+key);
#else
    float randomValue = float(maker_polyomino_hash(block,key ^ (uint(owner)+1u)*747796405u) >> 8u)/16777216.0;
#endif
    return vec4(sqrt(edgeSquared),randomValue,clamp((p-lower)/(upper-lower),0.0,1.0));
}

vec3 maker_polyomino_color(vec4 tile, float width, float cells, vec3 a, vec3 b, vec3 grout) {
    float aa = max(0.55*cells/max(u_resolution.y,1.0),0.0001);
    float seam = width > 0.0 ? 1.0-smoothstep(max(0.0,width-aa),width+aa,tile.x) : 0.0;
    vec3 fill = mix(a,b,0.12+0.76*tile.y);
    float glaze = 0.88 + 0.14 * (1.0-tile.w);
    float rim = smoothstep(width,width+0.085,tile.x);
    return mix(fill * glaze * (0.71+0.29*rim),grout,seam);
}

#undef MAKER_POLYOMINO_SEED


vec2 maker_accum_circle_arrangement_intersection_field_2d_rot(vec2 v,float a){float c=cos(a),s=sin(a);return vec2(c*v.x-s*v.y,s*v.x+c*v.y);}
float maker_accum_circle_arrangement_intersection_field_2d_segment(vec2 p,vec2 a,vec2 b,out float t,out vec2 q){vec2 v=b-a;t=clamp(dot(p-a,v)/max(dot(v,v),1e-14),0.,1.);q=a+v*t;return length(p-q);}
bool maker_accum_circle_arrangement_intersection_field_2d_valid(vec2 p,vec2 anchor,float time){
#if __VERSION__ >= 130
 if(any(isnan(p))||any(isinf(p))||any(isnan(anchor))||any(isinf(anchor))||isnan(time)||isinf(time))return false;
#endif
 return all(lessThanEqual(abs(p),vec2(1e4)))&&all(lessThanEqual(abs(anchor),vec2(1e4)))&&abs(time)<=1e6;
}
float maker_accum_circle_arrangement_intersection_field_2d_stroke(float d,float w,float s){return 1.-smoothstep(w,w+max(s,.0001),d);}

struct maker_accum_circle_arrangement_intersection_field_2d_Result{float distance;float line_mask;float coverage;float odd;float node_distance;float node_mask;float exposed;float enclosed;};

maker_accum_circle_arrangement_intersection_field_2d_Result maker_accum_circle_arrangement_intersection_field_2d_eval(vec2 position, vec2 anchor, float time, float count, float layout_mode, float central, float radius, float spread, float radius_progression, float aspect, float frequency_x, float frequency_y, float angle, float spin, float node_radius, float half_width, float softness){

 if(!maker_accum_circle_arrangement_intersection_field_2d_valid(position,anchor,time))return maker_accum_circle_arrangement_intersection_field_2d_Result(1e6,0.,0.,0.,1e6,0.,0.,0.);
 int n=int(clamp(floor(count+.5),1.,24.));int root=central>.5?1:0;
 vec2 centers[24];float radii[24];
 float phase=radians(mod(angle+time*spin,360.)),best=1e6,coverage=0.,node=1e6;int nearest=0;vec2 closest=anchor;
 for(int i=0;i<24;i++){
  if(i>=n)break;
  float f=float(i-root),den=max(float(n-root),1.),t=6.28318530718*f/den;
  vec2 c=vec2(0.);
  if(i>=root){
   if(layout_mode<.5)c=spread*vec2(cos(t),aspect*sin(t));
   else if(layout_mode<1.5){float a=f*2.39996322973;float q=spread*sqrt((f+.5)/den);c=q*vec2(cos(a),aspect*sin(a));}
   else c=spread*vec2(cos(floor(frequency_x+.5)*t),aspect*sin(floor(frequency_y+.5)*t));
  }
  c=anchor+maker_accum_circle_arrangement_intersection_field_2d_rot(c,phase);float r=max(.001,radius*(1.+radius_progression*float(i)/max(float(n-1),1.)));
  centers[i]=c;radii[i]=r;vec2 v=position-c;float rho=length(v),d=abs(rho-r);
  coverage+=step(rho,r);
  if(d<best){best=d;nearest=i;closest=c+r*(rho>1e-8?v/rho:vec2(1.,0.));}
 }
 bool hidden=false;
 for(int i=0;i<24;i++){
  if(i>=n)break;
  if(i!=nearest&&length(closest-centers[i])<radii[i]-1e-6)hidden=true;
  for(int j=0;j<24;j++){
   if(j>=n)break;if(j<=i)continue;
   vec2 v=centers[j]-centers[i];float l=length(v),r=radii[i],s=radii[j];
   if(l<1e-7||l>r+s+1e-6||l<abs(r-s)-1e-6)continue;
   vec2 u=v/l;float x=(l*l+r*r-s*s)/(2.*l);
   float h=sqrt(max(r*r-x*x,0.));vec2 c=centers[i]+x*u,perp=vec2(-u.y,u.x);
   node=min(node,length(position-(c+h*perp)));node=min(node,length(position-(c-h*perp)));
  }
 }
 float m=maker_accum_circle_arrangement_intersection_field_2d_stroke(best,half_width,softness);
 return maker_accum_circle_arrangement_intersection_field_2d_Result(best,m,coverage,mod(coverage,2.),node,maker_accum_circle_arrangement_intersection_field_2d_stroke(node,node_radius,softness),hidden?0.:m,hidden?m:0.);

}

vec2 maker_iterative_sinusoidal_wave_fold(vec2 p,float time,float iterations,float frequency,float amplitude,float speed,float phase_offset){vec2 q=p;int count=clamp(int(floor(iterations+0.5)),1,8);float t=time*speed;for(int j=0;j<8;j++){if(j>=count)break;float layer=float(j)+1.0;float fx=frequency*(1.0+0.38*layer);float fy=frequency*(1.0+0.27*layer);float wave=sin(q.x*fx+t+layer*phase_offset)*cos(q.y*fy-t*0.7+layer*0.43);q.y+=amplitude*wave/(1.0+0.24*layer);}return q;}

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
  float v154_p0=maker_accum_circle_arrangement_intersection_field_2d_eval(maker_uv,vec2(0.0),u_time,u_n154_count,u_n154_layout_mode,u_n154_central,u_n154_radius,u_n154_spread,u_n154_radius_progression,u_n154_aspect,u_n154_frequency_x,u_n154_frequency_y,u_n154_angle,u_n154_spin,u_n154_node_radius,u_n154_half_width,u_n154_softness).distance;
  vec2 v10_p1=maker_tpc_eval(vec3(maker_uv,0.0),vec3(0.0,0.0,1.0),v154_p0,u_n10_scale,u_n10_sharpness,u_n10_bias,u_n10_orientation,u_n10_coordinate_weighting).xz;
  vec2 v162_p0=maker_iterative_sinusoidal_wave_fold(v10_p1,u_time,u_n162_iterations,u_n162_frequency,u_n162_amplitude,u_n162_speed,u_n162_phase_offset);
  vec3 v63_p3=maker_polyomino_color(maker_polyomino_sample(v162_p0, u_n63_scale, u_n63_layout, u_n63_seed, u_n63_pentomino_style, u_n63_randomize, u_n63_interval, u_time), u_n63_width, u_n63_scale, u_n63_color_a, u_n63_color_b, u_n63_grout);
  fragColor=vec4(clamp(v63_p3,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
