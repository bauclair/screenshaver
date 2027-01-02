#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Generalized Curvilinear Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Harmonic Radial Curve Accumulation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * RGB-to-Vector Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Stochastic Maze Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":16,"module_id":"screenshaver.coordinates.generalized_curvilinear_coordinates_2d","name":"Generalized Curvilinear Coordinates 2D"},{"id":19,"module_id":"screenshaver.fields.harmonic_radial_curve_accumulation","name":"Harmonic Radial Curve Accumulation"},{"id":21,"module_id":"screenshaver.coordinates.rgb_to_vector_transformation_2d","name":"RGB-to-Vector Transformation 2D"},{"id":126,"module_id":"screenshaver.patterns.stochastic_maze_field_2d","name":"Stochastic Maze Field 2D"}],"connections":[{"from":{"node":16,"id":"second","name":"Second","ty":"float"},"to":{"node":126,"id":"time","name":"Time","ty":"float"}},{"from":{"node":19,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":21,"id":"displacement","name":"Displacement","ty":"vec2"},"to":{"node":19,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":126,"id":"color","name":"Color","ty":"vec3"},"to":{"node":21,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n16_family = 0e0;
const float u_n16_focal_distance = 2e-1;
const float u_n19_radius = 4.1228572e-1;
const float u_n19_amplitude = 2e-1;
const float u_n19_frequency = 5e0;
const float u_n19_phase = 0e0;
const float u_n19_speed = 3e-1;
const float u_n19_width = 1.2e-2;
const float u_n19_softness = 8e-3;
const float u_n19_count = 1.2e1;
const float u_n19_spacing = 5e-1;
const float u_n19_hue_cycles = 1e0;
const float u_n19_gain = 6e-1;
const float u_n21_x_red = 1e0;
const float u_n21_x_green = 0e0;
const float u_n21_x_blue = 0e0;
const float u_n21_y_red = 0e0;
const float u_n21_y_green = 1e0;
const float u_n21_y_blue = 0e0;
const float u_n21_x_bias = -5e-1;
const float u_n21_y_bias = -5e-1;
const float u_n21_strength = 1e0;
const float u_n21_maximum_displacement = 1e0;
const float u_n21_limiting_mode = 0e0;
const float u_n126_columns = 2.1e1;
const float u_n126_rows = 1.4604167e1;
const float u_n126_speed = 3.6e-1;
const float u_n126_seed = 0e0;
const float u_n126_bias = 5e-1;
const float u_n126_width = 7.9e-2;
const vec3 u_n126_wall_color = vec3(3.9701715e-1,4.7473422e-1,4.5254564e-1);
const vec3 u_n126_floor_color = vec3(6.059167e-1,8.1940264e-1,7.862857e-1);
const vec3 u_n126_background = vec3(4.658655e-1,8.3616227e-1,2.59651e-1);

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
struct MakerJ_generalized_curvilinear_coordinates_2d {vec2 coordinates; float first; float second; float metric_scale; float valid;};
MakerJ_generalized_curvilinear_coordinates_2d maker_generalized_curvilinear_coordinates_2d(vec2 position,float family,float focal_distance){
vec2 p=position;float a=focal_distance;vec2 q;float h;float valid=1.;if(any(isnan(p))||any(isinf(p))||length(p)>1e5)return MakerJ_generalized_curvilinear_coordinates_2d(vec2(0.),0.,0.,0.,0.);if(family<.5){float l=length(p+vec2(a,0.)),r=length(p-vec2(a,0.));q=vec2(acosh(max(1.,(l+r)/(2.*a))),acos(clamp((l-r)/(2.*a),-1.,1.)));if(p.y<0.)q.y=-q.y;h=a*length(vec2(sinh(q.x),sin(q.y)));}else if(family<1.5){float r=length(p);q=vec2(sqrt(max(0.,r+p.x)),sqrt(max(0.,r-p.x))*(p.y<0.?-1.:1.));h=length(q);}else{vec2 l=p+vec2(a,0.),r=p-vec2(a,0.);float dl=length(l),dr=length(r);if(min(dl,dr)<1e-8)return MakerJ_generalized_curvilinear_coordinates_2d(vec2(0.),0.,0.,0.,0.);q=vec2(log(dl/dr),atan(l.y,l.x)-atan(r.y,r.x));q.y=mod(q.y+3.14159265,6.2831853)-3.14159265;h=dl*dr/(2.*a);}if(h<1e-8)valid=0.;return MakerJ_generalized_curvilinear_coordinates_2d(q,q.x,q.y,h,valid);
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
struct MakerB383RgbToVectorTransformation2D{vec2 displacement;float horizontal_displacement;float vertical_displacement;float magnitude;};
MakerB383RgbToVectorTransformation2D maker_b383_rgb_to_vector_transformation_2d(vec3 color,float strength_multiplier,float x_red,float x_green,float x_blue,float y_red,float y_green,float y_blue,float x_bias,float y_bias,float strength,float maximum_displacement,float limiting_mode){
vec3 v=clamp(color,-1e6,1e6);if(any(isnan(v)))v=vec3(0.0);float s=clamp(strength_multiplier,-100.0,100.0);if(isnan(s))s=0.0;vec2 d=(vec2(dot(v,vec3(x_red,x_green,x_blue)),dot(v,vec3(y_red,y_green,y_blue)))+vec2(x_bias,y_bias))*strength*s;float l=length(d);if(limiting_mode>1.5)d=clamp(d,-maximum_displacement,maximum_displacement);else if(limiting_mode>0.5&&l>maximum_displacement)d*=maximum_displacement/max(l,1e-20);return MakerB383RgbToVectorTransformation2D(d,d.x,d.y,length(d));
}
#if __VERSION__ < 130
float maker_maze_random(ivec2 p, float seed) {
    vec3 q=fract(vec3(vec2(p),seed)*vec3(0.1031,0.1030,0.0973));
    q+=dot(q,q.yzx+19.19);
    return fract((q.x+q.y)*q.z);
}

// Each round swaps disjoint pairs of ranks. The resulting permutation
// gives each eligible cell one exclusive time slot, with no shared state.
int maker_maze_rank(int index, int count, float seed, float sweep) {
    float key=seed+sweep*0.618033989;
    for (int roundIndex=0; roundIndex<5; ++roundIndex) {
        int pivot=int(floor(maker_maze_random(ivec2(roundIndex,-1),key)*float(count)));
        int partner=(pivot+count-index)-count*((pivot+count-index)/count);
        if (maker_maze_random(ivec2(min(index,partner),roundIndex),key)>=0.5) index=partner;
    }
    return index;
}

vec2 maker_maze_parent(ivec2 cell, float seed, float sweep, float bias) {
    float base=maker_maze_random(cell,seed);
    // At equal bias every turn changes direction. Other biases retain
    // their requested share of vertical parents and may leave a slot idle.
    float pair=floor(sweep*0.5);
    float offset=pair==0.0 || bias==0.5 ? 0.0
                 : maker_maze_random(ivec2(int(pair),-41),seed);
    float vertical=step(1.0-bias,fract(base+offset+0.5*mod(sweep,2.0)));
    return vec2(1.0-vertical,vertical);
}

vec2 maker_maze_doors(ivec2 cell, ivec2 dims, ivec2 root,
                      float seed, float event, float phase, float bias) {
    if (cell.x==root.x) return vec2(0.0,cell.y==root.y?0.0:1.0);
    if (cell.y==root.y) return vec2(1.0,0.0);
    if (event==0.0 && phase<=0.0) return maker_maze_parent(cell,seed,0.0,bias);
    int count=(dims.x-1)*(dims.y-1);
    ivec2 compactCell=cell-ivec2(cell.x>root.x?1:0,cell.y>root.y?1:0);
    float sweep=floor(event/float(count));
    int slot=int(mod(event,float(count)));
    int rank=maker_maze_rank(compactCell.x+compactCell.y*(dims.x-1),count,seed,sweep);
    if (rank<slot) return maker_maze_parent(cell,seed,sweep+1.0,bias);
    vec2 before=maker_maze_parent(cell,seed,sweep,bias);
    if (rank>slot) return before;
    // The new arm opens fully before the old arm begins closing. Each
    // cell always has a complete path to a point closer to the root.
    vec2 after=maker_maze_parent(cell,seed,sweep+1.0,bias);
    float openNew=smoothstep(0.04,0.46,phase);
    float closeOld=smoothstep(0.53,0.95,phase);
    return max(before*(1.0-closeOld),after*openNew);
}

float maker_maze_join_door(ivec2 a, ivec2 b, ivec2 dims, ivec2 root, bool horizontal,
                           float seed, float epoch,float phase,float bias) {
    if (any(lessThan(b,ivec2(0))) || any(greaterThanEqual(b,dims))) {
        bool entrance=(a==ivec2(0)) && b.y==-1;
        bool exit=(a==dims-1) && b.y==dims.y;
        return (entrance||exit)?1.0:0.0;
    }
    ivec2 fromRootA=ivec2(abs(vec2(a-root))), fromRootB=ivec2(abs(vec2(b-root)));
    ivec2 child=fromRootA.x+fromRootA.y>fromRootB.x+fromRootB.y?a:b;
    vec2 doors=maker_maze_doors(child,dims,root,seed,epoch,phase,bias);
    return horizontal?doors.x:doors.y;
}

#else
uint maker_maze_hash(ivec2 p, uint seed) {
    uint value = uint(p.x)*1597334677u ^ uint(p.y)*3812015801u ^ seed*277803737u;
    value = (value^(value>>16u))*2246822519u;
    value = (value^(value>>13u))*3266489917u;
    return value^(value>>16u);
}

float maker_maze_random(ivec2 p, uint seed) {
    return float(maker_maze_hash(p,seed)>>8u)/16777216.0;
}

// Each round swaps disjoint pairs of ranks. The resulting permutation
// gives each eligible cell one exclusive time slot, with no shared state.
int maker_maze_rank(int index, int count, uint seed, uint sweep) {
    uint key=seed+sweep*1664525u;
    for (int roundIndex=0; roundIndex<5; ++roundIndex) {
        int pivot=int(maker_maze_hash(ivec2(roundIndex,-1),key)%uint(count));
        int partner=(pivot+count-index)%count;
        if ((maker_maze_hash(ivec2(min(index,partner),roundIndex),key)&1u)!=0u) index=partner;
    }
    return index;
}

vec2 maker_maze_parent(ivec2 cell, uint seed, uint sweep, float bias) {
    float base=maker_maze_random(cell,seed);
    // At equal bias every turn changes direction. Other biases retain
    // their requested share of vertical parents and may leave a slot idle.
    uint pair=sweep/2u;
    float offset=pair==0u || bias==0.5 ? 0.0
                 : maker_maze_random(ivec2(int(pair),-41),seed);
    float vertical=step(1.0-bias,fract(base+offset+0.5*float(sweep&1u)));
    return vec2(1.0-vertical,vertical);
}

vec2 maker_maze_doors(ivec2 cell, ivec2 dims, ivec2 root,
                      uint seed, uint event, float phase, float bias) {
    if (cell.x==root.x) return vec2(0.0,cell.y==root.y?0.0:1.0);
    if (cell.y==root.y) return vec2(1.0,0.0);
    if (event==0u && phase<=0.0) return maker_maze_parent(cell,seed,0u,bias);
    int count=(dims.x-1)*(dims.y-1);
    ivec2 compactCell=cell-ivec2(cell.x>root.x?1:0,cell.y>root.y?1:0);
    uint sweep=event/uint(count);
    int slot=int(event%uint(count));
    int rank=maker_maze_rank(compactCell.x+compactCell.y*(dims.x-1),count,seed,sweep);
    if (rank<slot) return maker_maze_parent(cell,seed,sweep+1u,bias);
    vec2 before=maker_maze_parent(cell,seed,sweep,bias);
    if (rank>slot) return before;
    // The new arm opens fully before the old arm begins closing. Each
    // cell always has a complete path to a point closer to the root.
    vec2 after=maker_maze_parent(cell,seed,sweep+1u,bias);
    float openNew=smoothstep(0.04,0.46,phase);
    float closeOld=smoothstep(0.53,0.95,phase);
    return max(before*(1.0-closeOld),after*openNew);
}

float maker_maze_join_door(ivec2 a, ivec2 b, ivec2 dims, ivec2 root, bool horizontal,
                           uint seed, uint epoch,float phase,float bias) {
    if (any(lessThan(b,ivec2(0))) || any(greaterThanEqual(b,dims))) {
        bool entrance=(a==ivec2(0)) && b.y==-1;
        bool exit=(a==dims-1) && b.y==dims.y;
        return (entrance||exit)?1.0:0.0;
    }
    ivec2 fromRootA=abs(a-root), fromRootB=abs(b-root);
    ivec2 child=fromRootA.x+fromRootA.y>fromRootB.x+fromRootB.y?a:b;
    vec2 doors=maker_maze_doors(child,dims,root,seed,epoch,phase,bias);
    return horizontal?doors.x:doors.y;
}

#endif
// Distance to the remaining wall segments on either side of a centered opening.
float maker_maze_wall_distance(float perpendicular,float along,float opening) {
    float gap=max(0.0,0.46*opening-abs(along-0.5));
    return length(vec2(perpendicular,gap));
}

struct MakerMazeResult {
    float wallMask;
    float boardMask;
    float distance;
    vec3 color;
};

MakerMazeResult maker_maze(vec2 position, vec2 center, float time,
                           float columns, float rows, float speed, float seedValue,
                           float verticalBias,float wallWidth,
                           vec3 wallColor,vec3 floorColor,vec3 background) {
    ivec2 dims=ivec2(clamp(floor(vec2(columns,rows)+0.5),vec2(3.0),vec2(80.0)));
    vec2 viewport=max(u_resolution,vec2(1.0));
    float cellSize=0.90*min((viewport.x/viewport.y)/float(dims.x),1.0/float(dims.y));
    vec2 grid=(position-center)/cellSize+0.5*vec2(dims);
    float aa=0.65/max(viewport.y*cellSize,1.0);
    vec2 bound=min(grid,vec2(dims)-grid);
    float board=smoothstep(-aa,aa,min(bound.x,bound.y));
    if (board<=0.0) return MakerMazeResult(0.0,0.0,cellSize,background);

    vec2 nearest=clamp(grid,vec2(0.0),vec2(dims));
    ivec2 cell=clamp(ivec2(floor(nearest)),ivec2(0),dims-1);
    vec2 uv=nearest-vec2(cell);
    // A single event is active across the whole maze.
    float clock=max(0.0,time)*speed;
    float phase=fract(clock);
#if __VERSION__ < 130
    float epoch=min(floor(clock),16777215.0);
    float seed=floor(seedValue+0.5);
#else
    uint epoch=uint(min(floor(clock),16777215.0));
    uint seed=uint(floor(seedValue+0.5));
#endif
    ivec2 root=(dims-1)/2;
    float w=maker_maze_join_door(cell,cell+ivec2(-1,0),dims,root,true,seed,epoch,phase,verticalBias);
    float e=maker_maze_join_door(cell,cell+ivec2( 1,0),dims,root,true,seed,epoch,phase,verticalBias);
    float s=maker_maze_join_door(cell,cell+ivec2(0,-1),dims,root,false,seed,epoch,phase,verticalBias);
    float n=maker_maze_join_door(cell,cell+ivec2(0, 1),dims,root,false,seed,epoch,phase,verticalBias);
    float distance=min(min(maker_maze_wall_distance(uv.x,uv.y,w),maker_maze_wall_distance(1.0-uv.x,uv.y,e)),
                       min(maker_maze_wall_distance(uv.y,uv.x,s),maker_maze_wall_distance(1.0-uv.y,uv.x,n)));
    distance=length(vec2(distance,length(grid-nearest)));
    float wall=1.0-smoothstep(max(0.0,wallWidth-aa),wallWidth+aa,distance);
    float edge=exp(-13.0*max(0.0,distance-wallWidth))*(1.0-wall);
    float panelLight=0.72+0.30*exp(-2.4*dot((position-center),(position-center)));
    vec3 tint=floorColor*panelLight+0.18*edge*wallColor;
    vec3 rgb=mix(background,mix(tint,wallColor,wall),board);
    return MakerMazeResult(wall*board,board,distance*cellSize,rgb);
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
  float v16_p2=maker_generalized_curvilinear_coordinates_2d(maker_uv-vec2(0.5),u_n16_family,u_n16_focal_distance).second;
  vec3 v126_p3=maker_maze(maker_uv, vec2(0.0), v16_p2, u_n126_columns, u_n126_rows, u_n126_speed, u_n126_seed, u_n126_bias, u_n126_width, u_n126_wall_color, u_n126_floor_color, u_n126_background).color;
  vec2 v21_p0=maker_b383_rgb_to_vector_transformation_2d(v126_p3,1.0,u_n21_x_red,u_n21_x_green,u_n21_x_blue,u_n21_y_red,u_n21_y_green,u_n21_y_blue,u_n21_x_bias,u_n21_y_bias,u_n21_strength,u_n21_maximum_displacement,u_n21_limiting_mode).displacement;
  vec3 v19_p0=maker_harmonic_radial_accumulate(v21_p0,u_n19_radius,u_n19_amplitude,u_n19_frequency,u_n19_phase+u_time*u_n19_speed,u_n19_width,u_n19_softness,u_n19_count,u_n19_spacing,u_n19_hue_cycles,u_n19_gain);
  fragColor=vec4(clamp(v19_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
