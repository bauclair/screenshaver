#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Mosaic Tiling Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Harmonic Radial Curve Accumulation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":3,"module_id":"screenshaver.patterns.mosaic_tiling_field_2d","name":"Mosaic Tiling Field 2D"},{"id":4,"module_id":"screenshaver.fields.harmonic_radial_curve_accumulation","name":"Harmonic Radial Curve Accumulation"}],"connections":[{"from":{"node":3,"id":"local","name":"Tile Local Coordinates","ty":"vec2"},"to":{"node":4,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":4,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n3_tile_style = 4e0;
const float u_n3_arrangement = 1e0;
const float u_n3_spokes = 1.9633928e1;
const float u_n3_outer_shape = 0e0;
const float u_n3_scale = 5.291666e0;
const float u_n3_tile_aspect = 2.4808035e0;
const float u_n3_size = 4.3e-1;
const float u_n3_outer_aspect = 1.6630952e0;
const float u_n3_sides = 6e0;
const float u_n3_irregularity = 7e-1;
const float u_n3_angle = 0e0;
const float u_n3_speed = 6.9285717e0;
const float u_n3_seed = 0e0;
const float u_n3_grout = 0e0;
const float u_n3_relief = 9.910714e-1;
const vec3 u_n3_a = vec3(2.8e-2,2.9e-1,3.6e-1);
const vec3 u_n3_b = vec3(9.6e-1,4.9e-1,1.8e-1);
const vec3 u_n3_joint = vec3(5.4e-2,4.8e-2,4.9e-2);
const vec3 u_n3_background = vec3(1.3e-2,1.7e-2,2.7e-2);
const float u_n4_radius = 7.298834e-1;
const float u_n4_amplitude = 5.3819245e-1;
const float u_n4_frequency = 2.4693878e0;
const float u_n4_phase = 0e0;
const float u_n4_speed = 3.874636e-1;
const float u_n4_width = 2.7664723e-2;
const float u_n4_softness = 1e-3;
const float u_n4_count = 1.2e1;
const float u_n4_spacing = 5e-1;
const float u_n4_hue_cycles = 1e0;
const float u_n4_gain = 7.399417e-1;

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

MakerMosaicTile maker_mosaic_tile(vec2 p, float style, float aspect, uint seed) {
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
MakerMosaicTile maker_mosaic_polar_tile(vec2 p, float style, float aspect, uint seed,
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
        uint bits = maker_mosaic_hash(ivec2(id),seed);
        float turn = float(bits & 65535u)/65535.0*tau;
        edge = fit;
        for (int i=0; i<6; ++i) {
            float a = turn+tau*float(i)/6.0;
            float side = 0.59+0.26*float((bits >> uint(5*i)) & 31u)/31.0;
            edge = min(edge,fit*side-dot(q,vec2(cos(a),sin(a))));
        }
    }
    return MakerMosaicTile(clamp(q/(2.0*limit)+0.5,0.0,1.0),edge,id);
}

// x = signed distance to the outer silhouette, y = tile coverage,
// z = tile edge distance in input units, w = stable tile random.
vec4 maker_mosaic_masks(vec2 p, MakerMosaicTile tile, float scale, float shape, float size,
                        float aspect, float sideCount, float irregularity, float grout, uint seed) {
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
            float phase = float(seed%8192u)*0.037;
            float wave = 0.48*cos(3.0*a+phase)+0.32*sin(5.0*a-1.4*phase)+0.20*cos(8.0*a+0.7*phase);
            edge = size*(1.0+irregularity*0.44*wave)-r;
        }
    }
    float aa = 0.70/max(u_resolution.y,1.0);
    float outer = smoothstep(-aa,aa,edge);
    float piece = smoothstep(grout-aa*scale,grout+aa*scale,tile.edge);
    float randomValue = float(maker_mosaic_hash(ivec2(tile.id),seed)>>8u)/16777216.0;
    return vec4(outer,outer*piece,tile.edge/scale,randomValue);
}

vec3 maker_mosaic_color(vec4 state, MakerMosaicTile tile, float grout, float relief,
                          vec3 colorA, vec3 colorB, vec3 joint, vec3 background) {
    vec3 pigment = mix(colorA,colorB,smoothstep(0.0,1.0,state.w));
    float bevel = 1.0-smoothstep(grout,grout+0.12,tile.edge);
    float light = clamp(0.74+0.34*tile.local.y+relief*bevel*(tile.local.x-0.5)*1.4,0.30,1.35);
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
    uint seed = uint(seedValue+0.5);
    MakerMosaicTile tile = arrangement < 0.5
        ? maker_mosaic_tile(p*cells,tileStyle,tileAspect,seed)
        : maker_mosaic_polar_tile(p*cells,tileStyle,tileAspect,seed,arrangement,spokes,grout);
    float inset = arrangement < 0.5 ? grout : 0.0;
    vec4 masks = maker_mosaic_masks(p,tile,cells,outerShape,size,outerAspect,sides,irregularity,inset,seed);
    return MakerMosaicResult(masks.z,tile.local,masks.w,masks.y,masks.x,
                     maker_mosaic_color(masks,tile,inset,relief,colorA,colorB,joint,background));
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
  vec2 v3_p1=maker_mosaic_evaluate(maker_uv, vec2(0.0), u_time, u_n3_tile_style, u_n3_arrangement, u_n3_spokes, u_n3_outer_shape, u_n3_scale, u_n3_tile_aspect, u_n3_size, u_n3_outer_aspect, u_n3_sides, u_n3_irregularity, u_n3_angle, u_n3_speed, u_n3_seed, u_n3_grout, u_n3_relief, u_n3_a, u_n3_b, u_n3_joint, u_n3_background).local;
  vec3 v4_p0=maker_harmonic_radial_accumulate(v3_p1,u_n4_radius,u_n4_amplitude,u_n4_frequency,u_n4_phase+u_time*u_n4_speed,u_n4_width,u_n4_softness,u_n4_count,u_n4_spacing,u_n4_hue_cycles,u_n4_gain);
  fragColor=vec4(clamp(v4_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
