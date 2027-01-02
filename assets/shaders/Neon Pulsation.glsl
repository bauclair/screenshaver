#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polyomino Tiling Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * RGB Intensity-to-Alpha Decomposition — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Circle Inversion Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Moving Source Wavefront Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":63,"module_id":"screenshaver.patterns.polyomino_tiling_field_2d","name":"Polyomino Tiling Field 2D"},{"id":82,"module_id":"screenshaver.compositing.rgb_intensity_to_alpha_decomposition","name":"RGB Intensity-to-Alpha Decomposition"},{"id":134,"module_id":"screenshaver.coordinates.circle_inversion_coordinates_2d","name":"Circle Inversion Coordinates 2D"},{"id":151,"module_id":"screenshaver.dynamics.moving_source_wavefront_accumulation_2d","name":"Moving Source Wavefront Accumulation 2D"}],"connections":[{"from":{"node":63,"id":"local","name":"Piece Local Coordinates","ty":"vec2"},"to":{"node":151,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":82,"id":"premultiplied_color","name":"Premultiplied Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":134,"id":"inverted","name":"Inverted Position","ty":"vec2"},"to":{"node":63,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":151,"id":"color","name":"Accumulated Color","ty":"vec3"},"to":{"node":82,"id":"input_color","name":"Input Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n63_layout = 2e0;
const float u_n63_pentomino_style = 0e0;
const float u_n63_randomize = 0e0;
const float u_n63_interval = 5e0;
const float u_n63_scale = 2e0;
const float u_n63_seed = 0e0;
const float u_n63_width = 6.5e-2;
const vec3 u_n63_color_a = vec3(5.7443297e-1,1.531108e-1,6.118614e-1);
const vec3 u_n63_color_b = vec3(6.096934e-1,7.701088e-1,1.9920081e-1);
const vec3 u_n63_grout = vec3(5.848143e-1,2.598961e-1,1.0115564e-1);
const float u_n82_intensity_metric = 0e0;
const float u_n82_alpha_scale = 1e0;
const float u_n82_minimum_intensity = 1e-5;
const float u_n82_hdr_handling = 0e0;
const float u_n82_alpha_limit = 1e0;
const float u_n134_radius = 1e0;
const float u_n134_minimum_radius = 1e-3;
const float u_n134_maximum_distance = 1e3;
const float u_n134_mode = 0e0;
const float u_n151_mode = 0e0;
const float u_n151_amplitude = 1.0252897e0;
const float u_n151_aspect = 7e-1;
const float u_n151_path_frequency = 8.433249e-1;
const float u_n151_harmonic_ratio = 2e0;
const float u_n151_path_phase = -9.06801e-1;
const float u_n151_path_rotation = 2.5e1;
const float u_n151_emission_rate = 8e0;
const float u_n151_max_fronts = 7.54408e0;
const float u_n151_lifetime = 4.036146e0;
const float u_n151_expansion = 7.2584385e-1;
const float u_n151_initial_radius = 2.5e-2;
const float u_n151_core_width = 1.2e-2;
const float u_n151_halo_width = 1.8253149e-1;
const float u_n151_halo_strength = 1.1153653e0;
const float u_n151_attack = 1.5775818e-1;
const float u_n151_release = 5.9889174e-1;
const float u_n151_gain = 2.188917e0;
const vec3 u_n151_young_color = vec3(1.124118e-1,2.0591225e-1,7.8055155e-1);
const vec3 u_n151_middle_color = vec3(3.5298106e-1,1.124118e-1,7.8055155e-1);
const vec3 u_n151_old_color = vec3(1.124118e-1,5.3998196e-1,7.8055155e-1);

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

struct MakerB336RgbIntensityToAlphaDecomposition {vec3 foreground_color;float alpha;vec3 premultiplied_color;float source_intensity;};
MakerB336RgbIntensityToAlphaDecomposition maker_b336_rgb_intensity_to_alpha_decomposition(vec3 input_color,float alpha_multiplier,float intensity_metric,float alpha_scale,float minimum_intensity,float hdr_handling,float alpha_limit,float tm){
vec3 c=max(input_color,vec3(0.));if(hdr_handling>.5)c=min(c,vec3(1.));float m=intensity_metric<.5?max(c.r,max(c.g,c.b)):(intensity_metric<1.5?dot(c,vec3(.2126,.7152,.0722)):dot(c,vec3(1./3.)));float a=clamp(m*alpha_scale*max(alpha_multiplier,0.),0.,alpha_limit);if(m<=minimum_intensity||a<=1e-8)return MakerB336RgbIntensityToAlphaDecomposition(vec3(0.),0.,vec3(0.),m);vec3 fg=c/a;if(hdr_handling>.5)fg=clamp(fg,0.,1.);return MakerB336RgbIntensityToAlphaDecomposition(fg,a,fg*a,m);
}
struct MakerCIResult { vec2 inverted; float original_radius; float inverted_radius; float magnification; float validity; };
MakerCIResult maker_ci_eval(vec2 p,vec2 c,float multiplier,float radius,float minimum_radius,float maximum_distance,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(c))||any(isinf(c))||isnan(multiplier)||isinf(multiplier))return MakerCIResult(vec2(0),0.,0.,0.,0.);
 vec2 q=clamp(p,vec2(-1e10),vec2(1e10))-clamp(c,vec2(-1e10),vec2(1e10));float r=length(q);float R=radius*clamp(multiplier,0.0001,100.0);float m=minimum_radius;
 float k=R*R/(mode<0.5?max(r*r,m*m):r*r+m*m);float d=r*k;float bounded=min(d,maximum_distance);vec2 v=r>0.?q/r*bounded:vec2(0.);float valid=mode<0.5&&r>=m&&d<=maximum_distance&&multiplier>=0.0001&&multiplier<=100.&&all(equal(p,clamp(p,vec2(-1e10),vec2(1e10))))&&all(equal(c,clamp(c,vec2(-1e10),vec2(1e10))))?1.:0.;
 return MakerCIResult(clamp(c,vec2(-1e10),vec2(1e10))+v,r,bounded,k,valid);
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
  vec2 v134_p0=maker_ci_eval(maker_uv,vec2(0.0),1.0,u_n134_radius,u_n134_minimum_radius,u_n134_maximum_distance,u_n134_mode).inverted;
  vec2 v63_p1=maker_polyomino_sample(v134_p0, u_n63_scale, u_n63_layout, u_n63_seed, u_n63_pentomino_style, u_n63_randomize, u_n63_interval, u_time).zw;
  vec3 v151_p0=maker_mswf2_sample(maker_uv,v63_p1,u_time,u_n151_mode,u_n151_amplitude,u_n151_aspect,u_n151_path_frequency,u_n151_harmonic_ratio,u_n151_path_phase,u_n151_path_rotation,u_n151_emission_rate,u_n151_max_fronts,u_n151_lifetime,u_n151_expansion,u_n151_initial_radius,u_n151_core_width,u_n151_halo_width,u_n151_halo_strength,u_n151_attack,u_n151_release,u_n151_gain,u_n151_young_color,u_n151_middle_color,u_n151_old_color).color;
  vec3 v82_p2=maker_b336_rgb_intensity_to_alpha_decomposition(v151_p0,1.0,u_n82_intensity_metric,u_n82_alpha_scale,u_n82_minimum_intensity,u_n82_hdr_handling,u_n82_alpha_limit,u_time).premultiplied_color;
  fragColor=vec4(clamp(v82_p2,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
