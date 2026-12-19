#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Mosaic Tiling Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Poincaré Disk Tiling 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":46,"module_id":"screenshaver.patterns.mosaic_tiling_field_2d","name":"Mosaic Tiling Field 2D"},{"id":93,"module_id":"screenshaver.patterns.poincare_disk_tiling_2d","name":"Poincaré Disk Tiling 2D"}],"connections":[{"from":{"node":46,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":93,"id":"local","name":"Folded Coordinates","ty":"vec2"},"to":{"node":46,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n46_tile_style = 3e0;
const float u_n46_arrangement = 0e0;
const float u_n46_spokes = 1.2e1;
const float u_n46_outer_shape = 4e0;
const float u_n46_scale = 1.9e1;
const float u_n46_tile_aspect = 1.7e0;
const float u_n46_size = 4.3e-1;
const float u_n46_outer_aspect = 1.6e0;
const float u_n46_sides = 6e0;
const float u_n46_irregularity = 7e-1;
const float u_n46_angle = 0e0;
const float u_n46_speed = 8e0;
const float u_n46_seed = 0e0;
const float u_n46_grout = 4.6e-2;
const float u_n46_relief = 6e-1;
const vec3 u_n46_a = vec3(2.744674e-1,2.5217554e-1,1.6173436e-1);
const vec3 u_n46_b = vec3(6.464706e-1,4.667731e-1,9.006912e-1);
const vec3 u_n46_joint = vec3(8.102682e-1,3.4700304e-1,4.1304252e-1);
const vec3 u_n46_background = vec3(7.921202e-1,3.604649e-1,2.4675061e-1);
const float u_n93_radius = 4.5e-1;
const float u_n93_preset = 0e0;
const float u_n93_p_order = 7e0;
const float u_n93_q_order = 3e0;
const float u_n93_display = 0e0;
const float u_n93_iterations = 2.2e1;
const float u_n93_spin = 7e0;
const float u_n93_stroke = 9e-1;
const vec3 u_n93_interior = vec3(5.3104883e-1,5.241093e-1,6.726095e-1);
const vec3 u_n93_accent = vec3(6.735429e-1,1.4816324e-1,3.7270248e-1);
const vec3 u_n93_ink = vec3(5.4275495e-1,3.1741998e-1,7.2493637e-1);
const vec3 u_n93_background = vec3(9.682861e-1,8.201852e-1,9.9685305e-1);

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
struct MakerMosaicTile {
    vec2 local;
    float edge;
    vec2 id;
};

vec2 maker_mosaic_turn(vec2 p, float angle) {
    float c = cos(angle), s = sin(angle);
    return mat2(c,s,-s,c)*p;
}

#if __VERSION__ < 130
#define MAKER_MOSAIC_SEED float
vec2 maker_mosaic_jitter(ivec2 p, float seed) {
    vec3 q = fract(vec3(vec2(p), seed) * vec3(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 19.19);
    return fract((q.xx + q.yz) * q.zy) - 0.5;
}
#else
#define MAKER_MOSAIC_SEED uint
uint maker_mosaic_hash(ivec2 p, uint seed) {
    uint v = uint(p.x)*1597334677u ^ uint(p.y)*3812015801u ^ seed*277803737u;
    v = (v^(v>>16u))*2246822519u;
    v = (v^(v>>13u))*3266489917u;
    return v^(v>>16u);
}

vec2 maker_mosaic_jitter(ivec2 p, uint seed) {
    uint bits = maker_mosaic_hash(p,seed);
    return vec2(float(bits & 65535u),float(bits>>16u))/65535.0 - 0.5;
}

#endif

MakerMosaicTile maker_mosaic_tile(vec2 p, float style, float aspect, MAKER_MOSAIC_SEED seed) {
    int mode = int(clamp(floor(style+0.5),0.0,6.0));
    const float root3 = 1.732050808;
    if (mode == 2) {
        vec2 lattice = vec2(p.x-p.y/root3,2.0*p.y/root3);
        vec2 id = floor(lattice), f = fract(lattice);
        bool upper = f.x+f.y>1.0;
        vec2 bary = upper ? 1.0-f : f;
        float edge = 0.5*root3*min(min(bary.x,bary.y),1.0-bary.x-bary.y);
        return MakerMosaicTile(bary,edge,vec2(id.x*2.0+float(upper),id.y));
    }
    if (mode == 3) {
        vec2 size = vec2(1.0,root3);
        vec2 a = (floor(p/size+0.5))*size;
        vec2 b = (floor(p/size))*size+0.5*size;
        vec2 nearest = dot(p-a,p-a)<dot(p-b,p-b)?a:b;
        vec2 q = p-nearest;
        float edge = 0.5-max(abs(q.x),dot(abs(q),vec2(0.5,0.5*root3)));
        return MakerMosaicTile(q+0.5,edge,round(nearest*2.0/size));
    }
    if (mode == 5) {
        float radius = length(p);
        float ring = floor(radius);
        float angle = (abs(p.x)<0.000001 ? sign(p.y)*1.570796327 : atan(p.y,p.x))/6.283185307;
        float f = fract(radius);
        float edge = ring==0.0 ? 1.0-f : min(f,1.0-f);
        return MakerMosaicTile(vec2(fract(angle),f),edge,vec2(ring,0.0));
    }
    if (mode == 6) {
        ivec2 cell = ivec2(floor(p));
        ivec2 owner = cell;
        vec2 closest = vec2(0.0);
        float minimum = 1e10;
        for (int y=-1; y<=1; ++y) for (int x=-1; x<=1; ++x) {
            ivec2 id = cell+ivec2(x,y);
            vec2 center = vec2(id)+0.5+0.56*maker_mosaic_jitter(id,seed);
            float d = dot(p-center,p-center);
            if (d < minimum) { minimum=d; closest=center; owner=id; }
        }
        float edge = 2.0;
        for (int y=-2; y<=2; ++y) for (int x=-2; x<=2; ++x) {
            if (x==0 && y==0) continue;
            ivec2 id=owner+ivec2(x,y);
            vec2 center = vec2(id)+0.5+0.56*maker_mosaic_jitter(id,seed);
            vec2 delta = center-closest;
            edge=min(edge,dot(0.5*(center+closest)-p,normalize(delta)));
        }
        return MakerMosaicTile(clamp(p-closest+0.5,0.0,1.0),max(edge,0.0),vec2(owner));
    }
    vec2 size = mode==1 ? vec2(aspect,1.0) : vec2(1.0);
    vec2 grid = p/size;
    vec2 uv = fract(grid);
    vec2 q = abs(uv-0.5)*size;
    float edge = mode==4 ? 0.46-length(q) : min(0.5*size.x-q.x,0.5*size.y-q.y);
    return MakerMosaicTile(uv,edge,floor(grid));
}

// Rings increase the tile count with radius, while radial spokes keep the
// same angles from row to row. Each piece uses a rigid local coordinate frame.
MakerMosaicTile maker_mosaic_polar_tile(vec2 p, float style, float aspect, MAKER_MOSAIC_SEED seed,
                                      float arrangement, float spokeCount, float grout) {
    const float tau = 6.283185307;
    float r = length(p);
    float row = floor(r);
    float radius = row + 0.5;
    bool radial = arrangement >= 1.5;
    float slots = radial ? clamp(floor(spokeCount + 0.5),3.0,48.0)
                         : max(3.0, floor(tau*radius+0.5));
    float interval = tau/slots;
    float stagger = radial ? 0.0 : 0.5*mod(row,2.0);
    float angle = abs(p.x) < 0.000001 ? sign(p.y)*1.570796327 : atan(p.y,p.x);
    float slot = floor(angle/interval-stagger+0.5);
    float heading = (slot+stagger)*interval;
    vec2 normal = vec2(cos(heading),sin(heading));
    vec2 tangent = vec2(-normal.y,normal.x);
    vec2 d = p-radius*normal;
    vec2 q = vec2(dot(d,tangent),dot(d,normal));
    vec2 id = vec2(mod(slot,slots),row);
    // Leave clearance at the inner corners so stamps from adjacent sectors
    // cannot cross. In the radial mode the gaps widen toward the outside.
    int mode = int(clamp(floor(style+0.5),0.0,6.0));
    if (mode == 5) mode = 0; // A legacy ring graph can select a new arrangement.
    float fit = min(0.44, 0.88*radius*sin(0.5*interval)/(1.0+sin(0.5*interval)));
    fit *= 1.0 - 2.0*grout;
    vec2 limit = fit * (mode == 1 ? vec2(min(aspect,1.0),min(1.0/aspect,1.0)) : vec2(1.0));
    float edge = min(limit.x-abs(q.x),limit.y-abs(q.y));
    if (mode == 2) {
        edge = min(q.y+0.5*fit, 0.5*(fit-q.y)-0.8660254*abs(q.x));
    } else if (mode == 3) {
        edge = min(0.8660254*fit-abs(q.y),0.8660254*fit-dot(abs(q),vec2(0.8660254,0.5)));
    } else if (mode == 4) {
        edge = fit-length(q);
    } else if (mode == 6) {
#if __VERSION__ < 130
        float turn = (maker_mosaic_jitter(ivec2(id),seed).x + 0.5)*tau;
#else
        uint bits = maker_mosaic_hash(ivec2(id),seed);
        float turn = float(bits & 65535u)/65535.0*tau;
#endif
        edge = fit;
        for (int i=0; i<6; ++i) {
            float a = turn+tau*float(i)/6.0;
#if __VERSION__ < 130
            float side = 0.59+0.26*(maker_mosaic_jitter(ivec2(id),seed+float(i)+1.0).y+0.5);
#else
            float side = 0.59+0.26*float((bits >> uint(5*i)) & 31u)/31.0;
#endif
            edge = min(edge,fit*side-dot(q,vec2(cos(a),sin(a))));
        }
    }
    return MakerMosaicTile(clamp(q/(2.0*limit)+0.5,0.0,1.0),edge,id);
}

// x = signed distance to the outer silhouette, y = tile coverage,
// z = tile edge distance in input units, w = stable tile random.
// Select one child of a Robinson triangle at each level. The two halves of
// each rhomb share a base, so the base is omitted from the edge distance.
float maker_mosaic_penrose_side(vec2 a, vec2 b, vec2 p) {
    vec2 u = b-a, v = p-a;
    return u.x*v.y-u.y*v.x;
}

bool maker_mosaic_penrose_same_side(vec2 a, vec2 b, vec2 p, vec2 reference) {
    return (maker_mosaic_penrose_side(a,b,p) >= 0.0)
        == (maker_mosaic_penrose_side(a,b,reference) >= 0.0);
}

MakerMosaicTile maker_mosaic_penrose(vec2 p, MAKER_MOSAIC_SEED seed, out bool wide) {
    const float sector = 0.6283185307;
    const float ratio = 0.61803398875;
    // phi^14 produces unit rhomb edges after fourteen subdivisions.
    const float radius = 842.99881376;
    p += 4.0*(maker_mosaic_jitter(ivec2(0),seed) + 0.5);
    float heading = dot(p,p) > 0.0 ? atan(p.y,p.x) : 0.0;
    float wedge = floor(heading/sector+0.5);
    vec2 a = vec2(0.0);
    vec2 b = radius*vec2(cos((wedge-0.5)*sector),sin((wedge-0.5)*sector));
    vec2 c = radius*vec2(cos((wedge+0.5)*sector),sin((wedge+0.5)*sector));
    if (mod(wedge,2.0) == 0.0) { vec2 swapPoint=b; b=c; c=swapPoint; }
    wide = false;
    for (int level=0; level<14; ++level) {
        vec2 nextA, nextB, nextC;
        bool nextWide;
        if (!wide) {
            vec2 cut = mix(a,b,ratio);
            // The wide child has its 108-degree apex at the cut.
            // Keep the oriented base order for its next subdivision.
            nextWide = maker_mosaic_penrose_same_side(c,cut,p,a);
            nextA = nextWide ? cut : c;
            nextB = nextWide ? c : cut;
            nextC = nextWide ? a : b;
        } else {
            vec2 left = mix(b,a,ratio);
            vec2 right = mix(b,c,ratio);
            if (maker_mosaic_penrose_same_side(left,right,p,b)) {
                nextA=left; nextB=right; nextC=b; nextWide=true;
            } else if (maker_mosaic_penrose_same_side(a,right,p,c)) {
                nextA=right; nextB=c; nextC=a; nextWide=true;
            } else {
                nextA=right; nextB=left; nextC=a; nextWide=false;
            }
        }
        a=nextA; b=nextB; c=nextC; wide=nextWide;
    }
    vec2 center = (b+c)*0.5;
    vec2 diagonal = c-b;
    if (diagonal.x < -0.001 || (abs(diagonal.x)<=0.001 && diagonal.y<0.0)) diagonal = -diagonal;
    vec2 across = normalize(diagonal);
    vec2 normal = vec2(-across.y,across.x);
    vec2 delta = p-center;
    vec2 diamond = vec2(dot(delta,across)/(0.5*length(diagonal)),
                        dot(delta,normal)/max(abs(dot(a-center,normal)),0.0001));
    vec2 local = 0.5+0.5*vec2(diamond.x+diamond.y,diamond.x-diamond.y);
    float edge = abs(maker_mosaic_penrose_side(a,b,p))/length(b-a);
    edge = min(edge,abs(maker_mosaic_penrose_side(a,c,p))/length(c-a));
    // Outside the finite seed patch there is no tile. The patch comfortably
    // contains the normal preview and every built-in mosaic outline.
    if (dot(p,vec2(cos(wedge*sector),sin(wedge*sector))) > radius*cos(0.5*sector)) edge = -1.0;
    return MakerMosaicTile(clamp(local,0.0,1.0),edge,floor(center*16.0+vec2(0.41,0.29)));
}

vec4 maker_mosaic_masks(vec2 p, MakerMosaicTile tile, float scale, float shape, float size,
                        float aspect, float sideCount, float irregularity, float grout, MAKER_MOSAIC_SEED seed) {
    int mode = int(clamp(floor(shape+0.5),0.0,5.0));
    float edge = 1.0;
    if (mode==1 || mode==2) {
        vec2 limit = size*(mode==1 ? vec2(1.0) : vec2(aspect,1.0));
        vec2 q = abs(p)-limit;
        edge = -(length(max(q,0.0))+min(max(q.x,q.y),0.0));
    } else if (mode>=3) {
        float a = abs(p.x)<0.000001 ? sign(p.y)*1.570796327 : atan(p.y,p.x);
        float r = length(p);
        if (mode==3) {
            float sector = 6.283185307/clamp(floor(sideCount+0.5),3.0,16.0);
            float folded = mod(a+0.5*sector,sector)-0.5*sector;
            edge = size*cos(0.5*sector)-r*cos(folded);
        } else if (mode==4) {
            edge = size-r;
        } else {
#if __VERSION__ < 130
            float phase = mod(seed,8192.0)*0.037;
#else
            float phase = float(seed%8192u)*0.037;
#endif
            float wave = 0.48*cos(3.0*a+phase)+0.32*sin(5.0*a-1.4*phase)+0.20*cos(8.0*a+0.7*phase);
            edge = size*(1.0+irregularity*0.44*wave)-r;
        }
    }
    float aa = 0.70/max(u_resolution.y,1.0);
    float outer = smoothstep(-aa,aa,edge);
    float piece = smoothstep(grout-aa*scale,grout+aa*scale,tile.edge);
#if __VERSION__ < 130
    float randomValue = maker_mosaic_jitter(ivec2(tile.id),seed).x + 0.5;
#else
    float randomValue = float(maker_mosaic_hash(ivec2(tile.id),seed)>>8u)/16777216.0;
#endif
    return vec4(outer,outer*piece,tile.edge/scale,randomValue);
}

vec3 maker_mosaic_color(vec4 state, MakerMosaicTile tile, float grout, float relief,
                          vec3 colorA, vec3 colorB, vec3 joint, vec3 background, float pigmentMix, bool penrose) {
    vec3 pigment = mix(colorA,colorB,pigmentMix);
    float bevel = 1.0-smoothstep(grout,grout+0.12,tile.edge);
    float light = clamp(0.74+0.34*tile.local.y+relief*bevel*(tile.local.x-0.5)*1.4,0.30,1.35);
    if (penrose) light = mix(1.0,light,relief);
    return background*(1.0-state.x)+joint*max(0.0,state.x-state.y)+pigment*light*state.y;
}

struct MakerMosaicResult {
    float distance;
    vec2 local;
    float randomValue;
    float tileMask;
    float mosaicMask;
    vec3 color;
};

MakerMosaicResult maker_mosaic_evaluate(vec2 position, vec2 center, float time,
        float tileStyle, float arrangement, float spokes, float outerShape, float cells, float tileAspect,
        float size, float outerAspect, float sides, float irregularity,
        float angle, float speed, float seedValue, float grout, float relief,
        vec3 colorA, vec3 colorB, vec3 joint, vec3 background) {
    // Inverse coordinate rotation turns the visible tiles and silhouette together.
    float degrees = angle + mod(time * speed, 360.0);
    vec2 p = maker_mosaic_turn(position-center,-radians(degrees));
    MAKER_MOSAIC_SEED seed = MAKER_MOSAIC_SEED(floor(seedValue+0.5));
    MakerMosaicTile tile;
    bool penrose = arrangement >= 2.5;
    bool wide = false;
    if (penrose) {
        tile = maker_mosaic_penrose(p*cells,seed,wide);
    } else if (arrangement < 0.5) {
        tile = maker_mosaic_tile(p*cells,tileStyle,tileAspect,seed);
    } else {
        tile = maker_mosaic_polar_tile(p*cells,tileStyle,tileAspect,seed,arrangement,spokes,grout);
    }
    float inset = (penrose || arrangement < 0.5) ? grout : 0.0;
    vec4 masks = maker_mosaic_masks(p,tile,cells,outerShape,size,outerAspect,sides,irregularity,inset,seed);
    float pigmentMix = penrose ? float(wide) : smoothstep(0.0,1.0,masks.w);
    return MakerMosaicResult(masks.z,tile.local,masks.w,masks.y,masks.x,
                     maker_mosaic_color(masks,tile,inset,relief,colorA,colorB,joint,background,pigmentMix,penrose));
}

#undef MAKER_MOSAIC_SEED

#if __VERSION__ < 130
vec2 maker_isf_poincare_disk_tiling_2d_orders(int index) {
    if (index == 0) return vec2(7,3);
    if (index == 1) return vec2(5,4);
    if (index == 2) return vec2(4,5);
    if (index == 3) return vec2(3,7);
    return vec2(8,3);
}
struct MakerPoincareDisk {
    vec3 color;
    float edge_mask;
    float disk_mask;
    vec2 local;
};

MakerPoincareDisk maker_poincare_disk(vec2 position, vec2 center, float time,
        float radius, float preset, float p_order, float q_order, float display_mode,
        float iterations, float spin, float stroke,
        vec3 interior, vec3 accent, vec3 ink, vec3 background) {
    radius = max(radius, 0.001);
    vec2 disk = (position-center)/radius;
    float pixel = 1.0/(max(u_resolution.y,1.0)*radius);
    float r = length(disk);
    float diskMask = 1.0-smoothstep(1.0-0.65*pixel,1.0+0.65*pixel,r);
    if (diskMask <= 0.0) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    int choice = int(clamp(floor(preset+0.5),0.0,5.0));
    
    vec2 order = choice==5 ? clamp(floor(vec2(p_order,q_order)+0.5),3.0,12.0)
                          : maker_isf_poincare_disk_tiling_2d_orders(min(choice,4));
    const float pi = 3.14159265359;
    float wedge = pi/order.x;
    float cosB = cos(pi/order.y);
    float sinA = sin(wedge);
    float discriminant = cosB*cosB-sinA*sinA;
    vec3 rim = mix(interior,ink,0.45);
    if (discriminant <= 0.000001) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    // The side mirror is a circle that meets the disk boundary orthogonally.
    float mirrorCenter = cosB/sqrt(discriminant);
    float mirrorRadius = sinA/sqrt(discriminant);
    vec2 circle = vec2(mirrorCenter,0.0);
    float fadeStart = clamp(1.0-9.0*pixel,0.65,0.965);
    float fadeEnd = clamp(fadeStart+max(4.0*pixel,0.015),fadeStart+0.001,0.995);
    float detail = 1.0-smoothstep(fadeStart,fadeEnd,r);
    if (detail <= 0.0) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float heading = r>0.0 ? atan(disk.y,disk.x) : 0.0;
    heading -= radians(mod(time*spin,360.0));
    vec2 z = r*vec2(cos(heading),sin(heading));
    float dilation = 1.0;
    float parity = 0.0;
    bool found = false;
    int limit = int(clamp(floor(iterations+0.5),4.0,32.0));
    for (int i=0; i<32; ++i) {
        if (i>=limit) break;
        float lengthZ = length(z);
        float angle = lengthZ>0.0 ? atan(z.y,z.x) : 0.0;
        // Collapse rotations and the two radial mirrors into one sector fold.
        float wrapped = mod(angle+wedge,2.0*wedge)-wedge;
        if (wrapped<0.0) parity = 1.0-parity;
        z = lengthZ*vec2(cos(wrapped),abs(sin(wrapped)));
        vec2 delta = z-circle;
        float dist2 = dot(delta,delta);
        if (dist2 >= mirrorRadius*mirrorRadius) {
            found = true;
            break;
        }
        float factor = (mirrorRadius*mirrorRadius)/max(dist2,1e-10);
        z = circle+delta*factor;
        dilation *= factor;
        parity = 1.0-parity;
    }
    if (!found) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float polygonEdge = max(length(z-circle)-mirrorRadius,0.0);
    bool chambers = display_mode>=0.5;
    float chamberEdge = min(z.y,dot(z,vec2(sinA,-cos(wedge))));
    float edge = chambers ? min(polygonEdge,chamberEdge) : polygonEdge;
    // Convert the folded distance to a first-order screen-space distance.
    float edgePixels = edge/max(dilation*pixel,1e-7);
    float coverage = 1.0-smoothstep(max(0.0,stroke-0.65),stroke+0.65,edgePixels);
    float blend = chambers ? parity : 1.0-smoothstep(0.0,mirrorCenter-mirrorRadius,polygonEdge);
    vec3 fill = mix(interior,accent,blend);
    vec3 pattern = mix(fill,ink,coverage);
    return MakerPoincareDisk(mix(background,mix(rim,pattern,detail),diskMask),
                             coverage*detail*diskMask,diskMask,z);
}
#else
struct MakerPoincareDisk {
    vec3 color;
    float edge_mask;
    float disk_mask;
    vec2 local;
};

MakerPoincareDisk maker_poincare_disk(vec2 position, vec2 center, float time,
        float radius, float preset, float p_order, float q_order, float display_mode,
        float iterations, float spin, float stroke,
        vec3 interior, vec3 accent, vec3 ink, vec3 background) {
    radius = max(radius, 0.001);
    vec2 disk = (position-center)/radius;
    float pixel = 1.0/(max(u_resolution.y,1.0)*radius);
    float r = length(disk);
    float diskMask = 1.0-smoothstep(1.0-0.65*pixel,1.0+0.65*pixel,r);
    if (diskMask <= 0.0) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    int choice = int(clamp(floor(preset+0.5),0.0,5.0));
    const vec2 orders[5] = vec2[5](vec2(7,3),vec2(5,4),vec2(4,5),vec2(3,7),vec2(8,3));
    vec2 order = choice==5 ? clamp(floor(vec2(p_order,q_order)+0.5),3.0,12.0)
                          : orders[min(choice,4)];
    const float pi = 3.14159265359;
    float wedge = pi/order.x;
    float cosB = cos(pi/order.y);
    float sinA = sin(wedge);
    float discriminant = cosB*cosB-sinA*sinA;
    vec3 rim = mix(interior,ink,0.45);
    if (discriminant <= 0.000001) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    // The side mirror is a circle that meets the disk boundary orthogonally.
    float mirrorCenter = cosB/sqrt(discriminant);
    float mirrorRadius = sinA/sqrt(discriminant);
    vec2 circle = vec2(mirrorCenter,0.0);
    float fadeStart = clamp(1.0-9.0*pixel,0.65,0.965);
    float fadeEnd = clamp(fadeStart+max(4.0*pixel,0.015),fadeStart+0.001,0.995);
    float detail = 1.0-smoothstep(fadeStart,fadeEnd,r);
    if (detail <= 0.0) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float heading = r>0.0 ? atan(disk.y,disk.x) : 0.0;
    heading -= radians(mod(time*spin,360.0));
    vec2 z = r*vec2(cos(heading),sin(heading));
    float dilation = 1.0;
    float parity = 0.0;
    bool found = false;
    int limit = int(clamp(floor(iterations+0.5),4.0,32.0));
    for (int i=0; i<32; ++i) {
        if (i>=limit) break;
        float lengthZ = length(z);
        float angle = lengthZ>0.0 ? atan(z.y,z.x) : 0.0;
        // Collapse rotations and the two radial mirrors into one sector fold.
        float wrapped = mod(angle+wedge,2.0*wedge)-wedge;
        if (wrapped<0.0) parity = 1.0-parity;
        z = lengthZ*vec2(cos(wrapped),abs(sin(wrapped)));
        vec2 delta = z-circle;
        float dist2 = dot(delta,delta);
        if (dist2 >= mirrorRadius*mirrorRadius) {
            found = true;
            break;
        }
        float factor = (mirrorRadius*mirrorRadius)/max(dist2,1e-10);
        z = circle+delta*factor;
        dilation *= factor;
        parity = 1.0-parity;
    }
    if (!found) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float polygonEdge = max(length(z-circle)-mirrorRadius,0.0);
    bool chambers = display_mode>=0.5;
    float chamberEdge = min(z.y,dot(z,vec2(sinA,-cos(wedge))));
    float edge = chambers ? min(polygonEdge,chamberEdge) : polygonEdge;
    // Convert the folded distance to a first-order screen-space distance.
    float edgePixels = edge/max(dilation*pixel,1e-7);
    float coverage = 1.0-smoothstep(max(0.0,stroke-0.65),stroke+0.65,edgePixels);
    float blend = chambers ? parity : 1.0-smoothstep(0.0,mirrorCenter-mirrorRadius,polygonEdge);
    vec3 fill = mix(interior,accent,blend);
    vec3 pattern = mix(fill,ink,coverage);
    return MakerPoincareDisk(mix(background,mix(rim,pattern,detail),diskMask),
                             coverage*detail*diskMask,diskMask,z);
}
#endif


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
  vec2 v93_p3=maker_poincare_disk(maker_uv, vec2(0.0), u_time, u_n93_radius, u_n93_preset, u_n93_p_order, u_n93_q_order, u_n93_display, u_n93_iterations, u_n93_spin, u_n93_stroke, u_n93_interior, u_n93_accent, u_n93_ink, u_n93_background).local;
  vec3 v46_p5=maker_mosaic_evaluate(v93_p3, vec2(0.0), u_time, u_n46_tile_style, u_n46_arrangement, u_n46_spokes, u_n46_outer_shape, u_n46_scale, u_n46_tile_aspect, u_n46_size, u_n46_outer_aspect, u_n46_sides, u_n46_irregularity, u_n46_angle, u_n46_speed, u_n46_seed, u_n46_grout, u_n46_relief, u_n46_a, u_n46_b, u_n46_joint, u_n46_background).color;
  fragColor=vec4(clamp(v46_p5,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
