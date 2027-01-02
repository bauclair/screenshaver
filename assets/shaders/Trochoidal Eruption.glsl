#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polyomino Tiling Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Kaleidoscopic Sector Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Moving Source Wavefront Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Reflection-Axis Distance Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":12,"module_id":"screenshaver.patterns.polyomino_tiling_field_2d","name":"Polyomino Tiling Field 2D"},{"id":44,"module_id":"screenshaver.coordinates.kaleidoscopic_sector_fold","name":"Kaleidoscopic Sector Fold"},{"id":61,"module_id":"screenshaver.dynamics.moving_source_wavefront_accumulation_2d","name":"Moving Source Wavefront Accumulation 2D"},{"id":109,"module_id":"screenshaver.coordinates.reflection_axis_distance_coordinates_2d","name":"Reflection-Axis Distance Coordinates 2D"}],"connections":[{"from":{"node":12,"id":"local","name":"Piece Local Coordinates","ty":"vec2"},"to":{"node":61,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":44,"id":"folded","name":"Folded Position","ty":"vec2"},"to":{"node":12,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":61,"id":"color","name":"Accumulated Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":109,"id":"folded_coordinates","name":"Folded Coordinates","ty":"vec2"},"to":{"node":61,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n12_layout = 2e0;
const float u_n12_pentomino_style = 0e0;
const float u_n12_randomize = 0e0;
const float u_n12_interval = 5e0;
const float u_n12_scale = 1.7e1;
const float u_n12_seed = 0e0;
const float u_n12_width = 6.5e-2;
const vec3 u_n12_color_a = vec3(2.2653197e-1,3.8946077e-1,7.376297e-1);
const vec3 u_n12_color_b = vec3(7.0916486e-1,7.4470794e-1,3.6083603e-1);
const vec3 u_n12_grout = vec3(7.1128386e-1,8.1868505e-1,1.044035e-1);
const float u_n44_sectors = 3.2e1;
const float u_n44_rotation = 0e0;
const float u_n44_speed = 0e0;
const float u_n44_scale = 1e0;
const float u_n44_symmetry_mode = 0e0;
const float u_n44_angular_smoothing = 0e0;
const float u_n44_smoothing_profile = 0e0;
const float u_n61_mode = 1e0;
const float u_n61_amplitude = 3.2e-1;
const float u_n61_aspect = 7e-1;
const float u_n61_path_frequency = 4e-1;
const float u_n61_harmonic_ratio = 2e0;
const float u_n61_path_phase = 0e0;
const float u_n61_path_rotation = 2.5e1;
const float u_n61_emission_rate = 8e0;
const float u_n61_max_fronts = 2.4e1;
const float u_n61_lifetime = 2.2e0;
const float u_n61_expansion = 2.8e-1;
const float u_n61_initial_radius = 2.5e-2;
const float u_n61_core_width = 1.2e-2;
const float u_n61_halo_width = 4.5e-2;
const float u_n61_halo_strength = 4e-1;
const float u_n61_attack = 8e-2;
const float u_n61_release = 4e-1;
const float u_n61_gain = 1e0;
const vec3 u_n61_young_color = vec3(1.19497836e-1,2.6006365e-1,6.2626827e-1);
const vec3 u_n61_middle_color = vec3(5.151725e-1,7.315725e-2,5.9793496e-1);
const vec3 u_n61_old_color = vec3(5.331601e-1,1.5326658e-1,6.317669e-1);
const float u_n109_orientation = -8.0212204e1;
const float u_n109_axis_offset = 0e0;
const float u_n109_reflection_displacement = 0e0;
const float u_n109_distance_scale = 1e0;
const float u_n109_distance_exponent = 1e0;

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

vec2 maker_kaleidoscopic_sector_fold(vec2 p,float sectors,float rotation,float speed,float scale,float mode,float angular_smoothing,float smoothing_profile){
 float n=clamp(floor(sectors+0.5),2.0,32.0);
 float sector=6.28318530718/n;
 if(dot(p,p)==0.0) return vec2(0.0);
 float angle=atan(p.y,p.x)-rotation-u_time*speed;
 float folded=abs(mod(angle+0.5*sector,sector)-0.5*sector);
 if(mode<.5 && angular_smoothing>0.){float k=sector*clamp(angular_smoothing,0.,.24);float a=folded;float b=.5*sector-a;if(a<k)folded=smoothing_profile<.5?.5*k+.5*a*a/k:k*(sqrt(1.+a*a/(k*k))*1.41421356237-1.);else if(b<k)folded=.5*sector-(smoothing_profile<.5?.5*k+.5*b*b/k:k*(sqrt(1.+b*b/(k*k))*1.41421356237-1.));}
 if(mode>=0.5) folded=mod(angle+0.5*sector,sector)-0.5*sector;
 return vec2(cos(folded),sin(folded))*length(p)*max(scale,0.0001);
}
// Independent analytical emission history. No buffers or texture sampling.
struct MakerMswf2Result {
    vec3 color;
    float intensity;
    float core;
    float halo;
    float mask;
    float mean_age;
    float nearest;
};

bool maker_mswf2_valid(vec2 p, float t) {
#if __VERSION__ >= 130
    if (any(isnan(p)) || isnan(t)) return false;
#endif
    return all(lessThanEqual(abs(p),vec2(1e5))) && abs(t)<=1e6;
}

vec2 maker_mswf2_path(vec2 center, float t, float mode, float amplitude,
                      float aspect, float frequency, float ratio,
                      float phase, float rotation) {
    const float tau=6.283185307179586;
    float cycles=t*clamp(frequency,-4.0,4.0);
    float a=tau*fract(cycles)+radians(clamp(phase,-180.0,180.0));
    float x=cos(a), y=sin(a);
    if (mode>=2.5) {
        y=0.0;
    } else if (mode>=1.5) {
        // Reduce X and Y phases separately, so noninteger ratios remain continuous.
        y=clamp(aspect,0.1,3.0)*sin(tau*fract(cycles*clamp(ratio,0.25,8.0))+radians(clamp(phase,-180.0,180.0)));
    } else if (mode>=0.5) {
        y*=clamp(aspect,0.1,3.0);
    }
    float angle=radians(clamp(rotation,-180.0,180.0));
    float c=cos(angle), s=sin(angle);
    return center+clamp(amplitude,0.0,2.0)*vec2(c*x-s*y,s*x+c*y);
}

vec2 maker_mswf2_source(vec2 center, float t, float mode, float amplitude,
                        float aspect, float frequency, float ratio, float phase,
                        float rotation) {
    if (!maker_mswf2_valid(center,t)) return vec2(0.0);
    return maker_mswf2_path(center,t,mode,amplitude,aspect,frequency,ratio,phase,rotation);
}

float maker_mswf2_profile(float distanceToFront, float halfWidth) {
    // Compact polynomial with zero value and slope at the support boundary.
    float x=clamp(distanceToFront/max(halfWidth,0.0001),0.0,1.0);
    return (1.0-x)*(1.0-x)*(1.0+2.0*x);
}

vec3 maker_mswf2_tint(float phase,vec3 young,vec3 middle,vec3 old) {
    if (phase<0.5) return mix(young,middle,smoothstep(0.0,0.5,phase));
    return mix(middle,old,smoothstep(0.5,1.0,phase));
}

MakerMswf2Result maker_mswf2_sample(vec2 p,vec2 center,float t,
    float mode,float amplitude,float aspect,float pathFrequency,float ratio,
    float pathPhase,float pathRotation,float emissionRate,float maxFronts,
    float life,float expansion,float initialRadius,float coreWidth,float haloWidth,
    float haloStrength,float attack,float release,float gain,
    vec3 youngColor,vec3 middleColor,vec3 oldColor) {
    MakerMswf2Result result=MakerMswf2Result(vec3(0.0),0.0,0.0,0.0,0.0,0.0,-1.0);
    if (!maker_mswf2_valid(p,t)||!maker_mswf2_valid(center,t)) return result;
    float rate=clamp(emissionRate,0.25,32.0);
    int count=int(clamp(floor(maxFronts+0.5),1.0,48.0));
    // Age window is shortened when the emission-rate/count budget is exhausted.
    // The oldest active event therefore fades before it leaves the bounded loop.
    float duration=min(clamp(life,0.05,12.0),float(count)/rate);
    float ticks=t*rate;
    float eventIndex=floor(ticks);
    float partial=fract(ticks);
    float core=max(clamp(coreWidth,0.001,0.2),0.001);
    float haloExtra=clamp(haloWidth,0.0,0.35);
    float haloReach=core+haloExtra;
    float haloGain=clamp(haloStrength,0.0,4.0);
    float attackFraction=clamp(attack,0.01,0.5);
    float releaseFraction=clamp(release,0.01,0.95);
    float ageSum=0.0;
    float weightSum=0.0;
    float localGain=clamp(gain,0.0,8.0);
    for (int i=0;i<48;++i) {
        if (i>=count) break;
        float age=(partial+float(i))/rate;
        if (age>=duration) break;
        float normalizedAge=age/duration;
        // Quantized birth time, not the present emitter position.
        float emittedAt=(eventIndex-float(i))/rate;
        vec2 emittedCenter=maker_mswf2_path(center,emittedAt,mode,amplitude,
            aspect,pathFrequency,ratio,pathPhase,pathRotation);
        float radius=clamp(initialRadius,0.0,1.0)+age*clamp(expansion,0.0,3.0);
        float distanceToFront=abs(length(p-emittedCenter)-radius);
        if (result.nearest<0.0||distanceToFront<result.nearest) result.nearest=distanceToFront;
        float envelope=smoothstep(0.0,attackFraction,normalizedAge)*
            (1.0-smoothstep(1.0-releaseFraction,1.0,normalizedAge));
        float coreProfile=maker_mswf2_profile(distanceToFront,core);
        float haloProfile=haloExtra>0.0?maker_mswf2_profile(distanceToFront,haloReach)*haloGain:0.0;
        float cw=envelope*coreProfile;
        float hw=envelope*haloProfile;
        float weight=cw+hw;
        result.core+=cw*localGain;
        result.halo+=hw*localGain;
        result.mask=max(result.mask,cw);
        result.color+=clamp(maker_mswf2_tint(normalizedAge,youngColor,middleColor,oldColor),vec3(0.0),vec3(1.0))*weight*localGain;
        ageSum+=normalizedAge*weight;
        weightSum+=weight;
    }
    result.intensity=result.core+result.halo;
    result.mean_age=weightSum>0.0?ageSum/weightSum:0.0;
    return result;
}

struct MakerReflectResult{vec2 reflected;vec2 folded;float signed_axis;float separation;float modulated;};
MakerReflectResult maker_reflection_axis_distance_coordinates_2d(vec2 p,vec2 c,float t,float angle,float offset,float shift,float scale,float exponent){float a=radians(angle);vec2 n=vec2(-sin(a),cos(a));float d=dot(p-c,n)-offset;vec2 r=p+n*(shift-2.0*d);float s=length(r-p);return MakerReflectResult(r,p+n*(abs(d)-d),d,s,pow(max(s*scale,0.0),exponent));}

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
  vec2 v109_p1=maker_reflection_axis_distance_coordinates_2d(maker_uv,vec2(0.0),0.0,u_n109_orientation,u_n109_axis_offset,u_n109_reflection_displacement,u_n109_distance_scale,u_n109_distance_exponent).folded;
  vec2 v44_p0=maker_kaleidoscopic_sector_fold(maker_uv,u_n44_sectors,u_n44_rotation,u_n44_speed,u_n44_scale,u_n44_symmetry_mode,u_n44_angular_smoothing,u_n44_smoothing_profile);
  vec2 v12_p1=maker_polyomino_sample(v44_p0, u_n12_scale, u_n12_layout, u_n12_seed, u_n12_pentomino_style, u_n12_randomize, u_n12_interval, u_time).zw;
  vec3 v61_p0=maker_mswf2_sample(v109_p1,v12_p1,u_time,u_n61_mode,u_n61_amplitude,u_n61_aspect,u_n61_path_frequency,u_n61_harmonic_ratio,u_n61_path_phase,u_n61_path_rotation,u_n61_emission_rate,u_n61_max_fronts,u_n61_lifetime,u_n61_expansion,u_n61_initial_radius,u_n61_core_width,u_n61_halo_width,u_n61_halo_strength,u_n61_attack,u_n61_release,u_n61_gain,u_n61_young_color,u_n61_middle_color,u_n61_old_color).color;
  fragColor=vec4(clamp(v61_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
