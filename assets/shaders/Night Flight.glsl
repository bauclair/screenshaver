#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Value Noise 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Saturation-Preserving RGB Interpolation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Reaction–Diffusion Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Ray Intersection 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Directional Environment Plane Response 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":21,"module_id":"screenshaver.noise.value2d","name":"Value Noise 2D"},{"id":67,"module_id":"screenshaver.compositing.saturation_preserving_rgb_interpolation","name":"Saturation-Preserving RGB Interpolation"},{"id":111,"module_id":"screenshaver.fields.reaction_diffusion_field_2d","name":"Reaction–Diffusion Field 2D"},{"id":189,"module_id":"screenshaver.geometry.height_field_ray_intersection_3d","name":"Height Field Ray Intersection 3D"},{"id":207,"module_id":"screenshaver.lighting.directional_environment_plane_response_3d","name":"Directional Environment Plane Response 3D"}],"connections":[{"from":{"node":21,"id":"callable_field","name":"Field 2D","ty":"field2d"},"to":{"node":189,"id":"height_field","name":"Height Field 2D","ty":"field2d"},"callable_output_id":"value"},{"from":{"node":67,"id":"color","name":"Blended Color","ty":"vec3"},"to":{"node":207,"id":"light_color","name":"Light Color","ty":"vec3"}},{"from":{"node":111,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":189,"id":"normal","name":"Surface Normal","ty":"vec3"},"to":{"node":207,"id":"origin","name":"Ray Origin","ty":"vec3"}},{"from":{"node":207,"id":"coordinates","name":"Plane Coordinates","ty":"vec2"},"to":{"node":111,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n21_scale = 4e0;
const float u_n67_strength = 1e0;
const float u_n67_target = 0e0;
const float u_n67_brightness = 0e0;
const float u_n67_response = 1e0;
const float u_n111_feed = 6.3991666e-2;
const float u_n111_kill = 6.49e-2;
const float u_n111_step = 1e0;
const float u_n111_seed = 0e0;
const float u_n189_height_bound = 1.5e0;
const float u_n189_max_distance = 1.6e1;
const float u_n189_samples = 3.2e1;
const float u_n189_normal_step = 8e-3;
const float u_n207_shape = 0e0;
const float u_n207_width = 1e0;
const float u_n207_height = 1e0;
const float u_n207_corner = 2e-1;
const float u_n207_softness = 1e-1;
const float u_n207_falloff = 1e0;
const float u_n207_angular_power = 2e0;
const float u_n207_gain = 1e0;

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
struct MakerSPI {vec3 color;vec3 conventional;float saturation;float loss;};
float maker_spi_sat(vec3 c){float hi=max(c.r,max(c.g,c.b));return (hi-min(c.r,min(c.g,c.b)))/max(hi,1e-8);}
MakerSPI maker_spi(vec3 a,vec3 b,float t,float strength,float target,float brightness,float response){
 if(any(isnan(a))||any(isinf(a))||any(isnan(b))||any(isinf(b))||isnan(t)||isinf(t))return MakerSPI(vec3(0),vec3(0),0.,0.);
 a=clamp(a,0.,1.);b=clamp(b,0.,1.);t=clamp(t,0.,1.);if(response>.5)t=t*t*(3.-2.*t);
 vec3 c=mix(a,b,t);float sat=maker_spi_sat(c),goal=target<.5?mix(maker_spi_sat(a),maker_spi_sat(b),t):max(maker_spi_sat(a),maker_spi_sat(b));float loss=max(0.,goal-sat);vec3 outc=c;
 if(t>0.&&t<1.&&sat>1e-6){float desired=sat+strength*loss;float hi=max(c.r,max(c.g,c.b));vec3 v=vec3(hi)-(vec3(hi)-c)*(desired/sat);
 if(brightness>.5){vec3 weights=vec3(.2126,.7152,.0722);float l=dot(c,weights);vec3 delta=v-vec3(dot(v,weights));float k=1.;for(int i=0;i<3;i++){if(delta[i]>0.)k=min(k,(1.-l)/delta[i]);else if(delta[i]<0.)k=min(k,-l/delta[i]);}v=vec3(l)+k*delta;}outc=clamp(v,0.,1.);}
 return MakerSPI(outc,c,maker_spi_sat(outc),loss);
}
vec2 maker_rd_sample(sampler2D state, vec2 p) {
#ifdef MAKER_ISF_FEEDBACK_PAIR
    return maker_isf_feedback_sample(p);
#else
    ivec2 size = clamp(textureSize(state, 0), ivec2(1), ivec2(256));
    vec2 uv = p * vec2(u_resolution.y / max(u_resolution.x, 1.0), 1.0) + 0.5;
    vec2 grid = clamp(uv * vec2(size) - 0.5, vec2(0.0), vec2(size - 1));
    ivec2 a = ivec2(grid);
    ivec2 b = min(a + 1, size - 1);
    vec2 f = fract(grid);
    return mix(mix(texelFetch(state, a, 0).rg, texelFetch(state, ivec2(b.x,a.y), 0).rg, f.x),
               mix(texelFetch(state, ivec2(a.x,b.y), 0).rg, texelFetch(state, b, 0).rg, f.x), f.y);
#endif
}
float maker_rd_concentration(vec2 uv) { return clamp(uv.y * 3.5, 0.0, 1.0); }
float maker_rd_edge(vec2 uv) { return 1.0 - smoothstep(0.025, 0.11, abs(uv.y - 0.15)); }
vec3 maker_rd_color(vec2 uv) {
    vec3 base = mix(vec3(0.018, 0.031, 0.065), vec3(0.08, 0.73, 0.65), maker_rd_concentration(uv));
    return mix(base, vec3(1.0, 0.68, 0.22), 0.78 * maker_rd_edge(uv));
}
struct MakerHeightHit { vec3 hit_position; vec2 surface_xy; vec3 normal; float distance; float mask; };

struct MakerEnvPlane {vec3 color; float intensity; vec3 position; vec2 coordinates; float distance; float valid;};
MakerEnvPlane maker_env_plane(vec3 o,vec3 d,vec3 c,vec3 n,vec3 rgb,float shape,float w,float h,float corner,float softness,float falloff,float angular_power,float gain){
 MakerEnvPlane miss=MakerEnvPlane(vec3(0),0.,vec3(0),vec2(0),0.,0.);
 if(any(isnan(o))||any(isinf(o))||any(isnan(c))||any(isinf(c))||any(isnan(d))||any(isinf(d))||any(isnan(n))||any(isinf(n))||any(isnan(rgb))||any(isinf(rgb)))return miss;
 float dm=max(abs(d.x),max(abs(d.y),abs(d.z))),nm=max(abs(n.x),max(abs(n.y),abs(n.z)));if(dm<1e-12||nm<1e-12)return miss;
 d=normalize(d/dm);n=normalize(n/nm);float den=dot(d,n);if(abs(den)<1e-6)return miss;
 float t=dot(c-o,n)/den;if(isnan(t)||isinf(t)||t<=0.||t>1e8)return miss;
 vec3 hit=o+t*d;vec3 delta=hit-c;if(any(isnan(delta))||any(isinf(delta)))return miss;
 vec3 axis=abs(n.y)<.99?vec3(0,1,0):vec3(1,0,0);vec3 u=normalize(cross(axis,n)),v=cross(n,u);vec2 q=vec2(dot(delta,u),dot(delta,v));if(any(isnan(q))||any(isinf(q)))return miss;
 vec2 b=max(vec2(w,h),vec2(.001));float s;
 if(shape<.5)s=length(q)-b.x;
 else if(shape<1.5)s=(length(q/b)-1.)*min(b.x,b.y);
 else {float r=clamp(corner,0.,min(b.x,b.y));vec2 z=abs(q)-b+r;s=length(max(z,vec2(0)))+min(max(z.x,z.y),0.)-r;}
 float edge=1.-smoothstep(-max(softness,.001),max(softness,.001),s);float halo=exp(-max(falloff,0.)*max(s,0.));float angular=angular_power<=0.?1.:pow(clamp(abs(den),0.,1.),angular_power);float intensity=gain*edge*halo*angular;
 return MakerEnvPlane(rgb*intensity,intensity,hit,q,t,1.);
}
float maker_callable_21_0(vec3 maker_position);
float maker_field2d_21_1(vec2 p);
float maker_callable_21_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_value_lattice((maker_position).xy*u_n21_scale+vec2(u_time*0.17,-u_time*0.11));}
float maker_field2d_21_1(vec2 p){return maker_callable_21_0(vec3(p,0.0));}
float maker_height_residual_189(vec3 point) {
    return point.z - maker_field2d_21_1(point.xy);
}

MakerHeightHit maker_height_intersection_189(vec3 origin, vec3 direction,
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
    float a = maker_height_residual_189(origin+ray*lo);
    bool found = abs(a) < 1e-5;
    for (int i=1; i<=32; ++i) {
        if (i>count || found) break;
        hi = mix(near_t,far_t,float(i)/float(count));
        float b = maker_height_residual_189(origin+ray*hi);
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
        float b = maker_height_residual_189(origin+ray*mid);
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
    float gx = maker_field2d_21_1(point.xy+x)-maker_field2d_21_1(point.xy-x);
    float gy = maker_field2d_21_1(point.xy+y)-maker_field2d_21_1(point.xy-y);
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
  MakerHeightHit maker_height_hit_189=maker_height_intersection_189(vec3(0.0,-3.0,2.2),normalize(vec3(maker_uv.x,1.0+0.5*maker_uv.y,maker_uv.y-0.58)),u_n189_height_bound,u_n189_max_distance,u_n189_samples,u_n189_normal_step);
  vec3 v189_p0=maker_height_hit_189.hit_position;
  vec2 v189_p1=maker_height_hit_189.surface_xy;
  vec3 v189_p2=maker_height_hit_189.normal;
  float v189_p3=maker_height_hit_189.distance;
  float v189_p4=maker_height_hit_189.mask;
  vec3 v67_p0=maker_spi(vec3(1.0,0.0,0.0),vec3(0.0,0.0,1.0),0.5,u_n67_strength,u_n67_target,u_n67_brightness,u_n67_response).color;
  vec2 v207_p3=maker_env_plane(v189_p2,vec3(0.0,0.0,1.0),vec3(0.0,0.0,3.0),vec3(0.0,0.0,1.0),v67_p0,u_n207_shape,u_n207_width,u_n207_height,u_n207_corner,u_n207_softness,u_n207_falloff,u_n207_angular_power,u_n207_gain).coordinates;
  vec3 v111_p2=maker_rd_color(maker_rd_sample(iChannel0, v207_p3));
  fragColor=vec4(clamp(v111_p2,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[{"buffer":0,"previous":true},null,null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float RD_FEED=6.3991666e-2, RD_KILL=6.49e-2, RD_STEP=1e0;\nconst uint RD_SEED=0u;\n// Gray–Scott concentrations U and V. The active grid occupies the lower\n// left of the feedback texture, keeping the stencil cost bounded at 4K.\nivec2 rdGrid(ivec2 dimensions) {\n    return clamp(dimensions, ivec2(1), ivec2(256));\n}\n\nuint rdHash(uvec2 p) {\n    uint n = p.x * 1664525u + p.y * 1013904223u + RD_SEED * 747796405u;\n    n = (n ^ (n >> 16u)) * 2246822519u;\n    return n ^ (n >> 13u);\n}\n\nvec2 rdRead(ivec2 pixel, ivec2 size) {\n    return texelFetch(iChannel0, clamp(pixel, ivec2(0), size - 1), 0).rg;\n}\n\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 cell = ivec2(pixel);\n    ivec2 size = rdGrid(ivec2(iResolution.xy));\n    color = vec4(0.0, 0.0, 0.0, 1.0);\n    if (any(greaterThanEqual(cell, size))) return;\n\n    if (iFrame == 0) {\n        vec2 region = (vec2(cell) + 0.5) / vec2(size) * 8.0;\n        uint h = rdHash(uvec2(floor(region)));\n        vec2 offset = vec2(float(h & 255u), float((h >> 8u) & 255u)) / 255.0;\n        float radius = 0.10 + 0.10 * float((h >> 16u) & 255u) / 255.0;\n        float seed = 1.0 - smoothstep(radius, radius + 0.035,\n                                     length(fract(region) - (0.25 + 0.5 * offset)));\n        color.rg = mix(vec2(1.0, 0.0), vec2(0.50, 0.26), seed);\n        return;\n    }\n\n    vec2 uv = rdRead(cell, size);\n    vec2 laplacian = 0.25 * (\n        rdRead(cell + ivec2(1, 0), size) + rdRead(cell - ivec2(1, 0), size) +\n        rdRead(cell + ivec2(0, 1), size) + rdRead(cell - ivec2(0, 1), size)\n    ) - uv;\n    float reaction = uv.x * uv.y * uv.y;\n    vec2 delta = vec2(0.64, 0.32) * laplacian +\n        vec2(-reaction + RD_FEED * (1.0 - uv.x), reaction - (RD_FEED + RD_KILL) * uv.y);\n    color.rg = clamp(uv + makerFeedbackStep() * RD_STEP * delta, 0.0, 1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"}],"image":[{"buffer":0},null,null,null]}
