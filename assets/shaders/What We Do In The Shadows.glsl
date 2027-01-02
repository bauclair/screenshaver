#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Analytical Spherical Lens 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Curvature Shading — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hierarchical Voxel Subdivision Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Axial Harmonic Tube Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Angular Wave Background — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":20,"module_id":"screenshaver.geometry.analytical_spherical_lens_3d","name":"Analytical Spherical Lens 3D"},{"id":31,"module_id":"screenshaver.lighting.curvature_shading","name":"Curvature Shading"},{"id":33,"module_id":"screenshaver.geometry.hierarchical_voxel_subdivision_field_3d","name":"Hierarchical Voxel Subdivision Field 3D"},{"id":54,"module_id":"screenshaver.geometry.axial_harmonic_tube_field_3d","name":"Axial Harmonic Tube Field 3D"},{"id":110,"module_id":"screenshaver.color.angular_wave_background","name":"Angular Wave Background"}],"connections":[{"from":{"node":20,"id":"exit_position","name":"Exit Position","ty":"vec3"},"to":{"node":54,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":31,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":33,"id":"center","name":"Cell Center","ty":"vec3"},"to":{"node":54,"id":"center","name":"Center","ty":"vec3"}},{"from":{"node":54,"id":"implicit_tube_field","name":"Implicit Tube Field","ty":"float"},"to":{"node":31,"id":"curvature","name":"Curvature","ty":"float"}},{"from":{"node":110,"id":"color","name":"Color","ty":"vec3"},"to":{"node":31,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n20_radius = 1e0;
const float u_n20_exterior = 1e0;
const float u_n20_interior = 1.5e0;
const float u_n31_strength = 1e0;
const float u_n31_edge_width = 2e-1;
const float u_n33_size = 1.6e0;
const float u_n33_min_depth = 1e0;
const float u_n33_max_depth = 3e0;
const float u_n33_gap = 9e-2;
const float u_n33_rounding = 8e-2;
const float u_n33_seed = 7e0;
const float u_n33_probability = 8.6e-1;
const float u_n33_multiplier = 8.2e-1;
const float u_n33_occupancy = 7.8e-1;
const float u_n33_rate = 0e0;
const float u_n33_rot_x = 2.5e1;
const float u_n33_rot_y = 3e1;
const float u_n33_rot_z = 0e0;
const float u_n33_speed_x = 8e0;
const float u_n33_speed_y = -1.2e1;
const float u_n33_speed_z = 4e0;
const vec3 u_n33_base = vec3(4.5367002e-1,7.0165753e-1,2.154469e-1);
const vec3 u_n33_accent = vec3(7.557158e-1,9.816559e-1,5.868578e-1);
const float u_n54_axis = 0e0;
const float u_n54_amplitude_x = 3e-1;
const float u_n54_amplitude_y = 3e-1;
const float u_n54_frequency_x = 3e0;
const float u_n54_frequency_y = 3e0;
const float u_n54_phase_difference = 9e1;
const float u_n54_speed = 5e-1;
const float u_n54_radius = 1e-1;
const float u_n54_half_extent = 1e0;
const float u_n110_speed = 1e0;
const float u_n110_scale = 1e0;
const vec3 u_n110_color_a = vec3(9.967091e-1,9.9605155e-1,2.1885462e-1);
const vec3 u_n110_color_b = vec3(3.9890078e-1,8.069301e-1,3.0117792e-1);
const vec3 u_n110_color_c = vec3(6.4407605e-1,1.3445561e-2,4.2521527e-1);
const vec3 u_n110_color_d = vec3(2.1213257e-1,5.9402853e-1,4.4712922e-1);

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
vec3 maker_sl3_unit(vec3 v){if(any(isnan(v))||any(isinf(v)))return vec3(0.0);float m=max(max(abs(v.x),abs(v.y)),abs(v.z));if(m==0.0)return vec3(0.0);v/=m;return v*inversesqrt(dot(v,v));}
struct MakerSL3Result {vec3 direction;vec3 exit_pos;vec3 entry_pos;float travel;float hit;float transmission;};
vec3 maker_sl3_bend(vec3 d,vec3 n,float eta){float c=clamp(-dot(d,n),0.0,1.0);float k=1.0-eta*eta*(1.0-c*c);if(k<0.0)return vec3(0.0);return maker_sl3_unit(eta*d+(eta*c-sqrt(k))*n);}
MakerSL3Result maker_sl3_eval(vec3 o,vec3 d,vec3 center,float radius,float ext,float interior){
 MakerSL3Result r=MakerSL3Result(vec3(0.0),vec3(0.0),vec3(0.0),0.0,0.0,0.0);
 if(any(isnan(o))||any(isinf(o))||any(isnan(center))||any(isinf(center)))return r;
 d=maker_sl3_unit(d);if(dot(d,d)==0.0)return r;
 vec3 v=o-center;if(any(greaterThan(abs(v),vec3(1e7))))return r;
 float b=dot(v,d);vec3 perp=v-b*d;float h2=radius*radius-dot(perp,perp);if(h2<0.0)return r;
 float h=sqrt(h2);float nearT=-b-h;float farT=-b+h;if(farT<0.0)return r;
 bool inside=dot(v,v)<radius*radius;vec3 entry;vec3 internal=d;
 if(inside){entry=v;}else{if(nearT<0.0)return r;entry=perp-h*d;}
 r.hit=1.0;r.entry_pos=center+entry;
 if(!inside){vec3 n=maker_sl3_unit(entry);internal=maker_sl3_bend(d,n,ext/interior);if(dot(internal,internal)==0.0)return r;}
 float t;if(inside){t=farT;}else{t=max(0.0,-2.0*dot(entry,internal));}
 vec3 exitLocal=entry+t*internal; r.exit_pos=center+exitLocal;r.travel=t;
 vec3 nout=maker_sl3_unit(exitLocal);r.direction=maker_sl3_bend(internal,-nout,interior/ext);
 if(dot(r.direction,r.direction)>0.0)r.transmission=1.0;return r;
}
// Finite, deterministic octree; no expanded voxel array or unbounded recursion.
struct maker_hvox_Config {
    float halfSize;
    int minDepth;
    int maxDepth;
    float gap;
    float rounding;
    float seed;
    float probability;
    float multiplier;
    float occupancy;
    float offset;
    float band;
    int shell;
};
struct maker_hvox_Leaf {
    vec3 center;
    float halfSize;
    int level;
    bool filled;
    float randomValue;
};

maker_hvox_Config maker_hvox_config(float size,float minDepth,float maxDepth,float gap,float rounding,
                    float seed,float probability,float multiplier,float occupancy,
                    float offset,float band,float shell,float rate,float time) {
    int mx=int(clamp(floor(maxDepth+0.5),0.0,4.0));
    int mn=int(clamp(floor(minDepth+0.5),0.0,float(mx)));
    // Optional, deliberately stepped level-of-detail animation. Spatial hash
    // values never change with time, so stationary leaves do not randomly flash.
    if (abs(rate)>1e-6) {
        float phase=fract(time*rate);
        float cycle=0.5-0.5*cos(6.28318530718*phase);
        mx=mn+int(floor(cycle*(float(mx-mn)+0.99999)));
    }
    return maker_hvox_Config(0.5*max(size,0.05),mn,mx,clamp(gap,0.0,0.65),
          clamp(rounding,0.0,0.6),clamp(floor(seed+0.5),0.0,65535.0),
          clamp(probability,0.0,1.0),clamp(multiplier,0.0,2.0),
          clamp(occupancy,0.0,1.0),offset,max(band,1.0),int(shell>=0.5));
}

// Hash integer cell coordinates using exact-range float modular arithmetic:
// operands remain below 2^24 and do not use time or trigonometric hashing.
float maker_hvox_hash(vec3 c,float h,int level,maker_hvox_Config cfg,float salt) {
    vec3 index=floor((c+cfg.halfSize)/(2.0*h));
    float x=mod(dot(index,vec3(37.0,211.0,1237.0))+cfg.seed*67.0+float(level)*4913.0+salt,65521.0);
    x=mod(x*251.0+13.0,65521.0);
    float y=mod(x,251.0);
    x=mod(x*173.0+y*y*11.0+97.0,65521.0);
    x=mod(x*241.0+73.0,65521.0);
    return x/65521.0;
}

vec3 maker_hvox_inverse(vec3 p,vec3 angle) {
    vec3 a=radians(angle),c=cos(a),s=sin(a);
    p.xy=vec2(c.z*p.x+s.z*p.y,-s.z*p.x+c.z*p.y);
    p.xz=vec2(c.y*p.x-s.y*p.z,s.y*p.x+c.y*p.z);
    p.yz=vec2(c.x*p.y+s.x*p.z,-s.x*p.y+c.x*p.z);
    return p;
}
vec3 maker_hvox_forward(vec3 p,vec3 angle) {
    vec3 a=radians(angle),c=cos(a),s=sin(a);
    p.yz=vec2(c.x*p.y-s.x*p.z,s.x*p.y+c.x*p.z);
    p.xz=vec2(c.y*p.x+s.y*p.z,-s.y*p.x+c.y*p.z);
    p.xy=vec2(c.z*p.x-s.z*p.y,s.z*p.x+c.z*p.y);
    return p;
}
float maker_hvox_box(vec3 local,float halfSize) {
    vec3 q=abs(local)-halfSize;
    return length(max(q,0.0))+min(max(q.x,max(q.y,q.z)),0.0);
}
float maker_hvox_roundBox(vec3 local,float h,maker_hvox_Config cfg) {
    float outer=h*(1.0-cfg.gap);
    float r=outer*cfg.rounding;
    return maker_hvox_box(local,outer-r)-r;
}
vec3 maker_hvox_normal(vec3 p,float h,maker_hvox_Config cfg) {
    float core=h*(1.0-cfg.gap)*(1.0-cfg.rounding);
    vec3 q=abs(p)-core;
    vec3 n=max(q,0.0)*sign(p);
    if (dot(n,n)>1e-18) return normalize(n);
    if (q.x>=q.y && q.x>=q.z) return vec3(p.x<0.0?-1.0:1.0,0,0);
    if (q.y>=q.z) return vec3(0,p.y<0.0?-1.0:1.0,0);
    return vec3(0,0,p.z<0.0?-1.0:1.0);
}

// -1 = empty, 0 = occupied leaf, 1 = split into eight equal children.
int maker_hvox_classify(vec3 c,float h,int level,maker_hvox_Config cfg) {

    if (level<cfg.maxDepth) {
        if (level<cfg.minDepth) return 1;
        float chance=level==0?cfg.probability:
            clamp(cfg.probability*pow(cfg.multiplier,float(level)),0.0,1.0);
        if (maker_hvox_hash(c,h,level,cfg,17.0)<chance) return 1;
    }
    return maker_hvox_hash(c,h,level,cfg,1103.0)<cfg.occupancy?0:-1;

}
vec3 maker_hvox_sign3(vec3 p) {
    return vec3(p.x>=0.0?1.0:-1.0,p.y>=0.0?1.0:-1.0,p.z>=0.0?1.0:-1.0);
}
vec3 maker_hvox_octant(int i) {
    float j=float(i);
    return vec3(mod(j,2.0),mod(floor(j/2.0),2.0),floor(j/4.0))*2.0-1.0;
}
maker_hvox_Leaf maker_hvox_locate(vec3 p,maker_hvox_Config cfg) {
    vec3 c=vec3(0);float h=cfg.halfSize;
    if (any(greaterThan(abs(p),vec3(h)))) return maker_hvox_Leaf(c,0.0,-1,false,0.0);
    for (int level=0;level<=4;++level) {
        int state=maker_hvox_classify(c,h,level,cfg);
        if (state!=1 || level>=cfg.maxDepth)
            return maker_hvox_Leaf(c,h,level,state==0,maker_hvox_hash(c,h,level,cfg,3001.0));
        h*=0.5;
        c+=h*maker_hvox_sign3(p-c);
    }
    return maker_hvox_Leaf(c,h,4,false,0.0);
}
maker_hvox_Leaf maker_hvox_query(vec3 p,maker_hvox_Config cfg,vec3 angle) {
    maker_hvox_Leaf l=maker_hvox_locate(maker_hvox_inverse(p,angle),cfg);
    l.center=maker_hvox_forward(l.center,angle);
    return l;
}
float maker_hvox_mask(vec3 p,maker_hvox_Config cfg,vec3 angle) {
    vec3 local=maker_hvox_inverse(p,angle);
    maker_hvox_Leaf l=maker_hvox_locate(local,cfg);
    return l.filled && maker_hvox_roundBox(local-l.center,l.halfSize,cfg)<=0.0?1.0:0.0;
}

// Exact outside-distance to the finite union of rounded occupied leaves.
// Iterative depth-first branch and bound: depth 4 needs at most 29 stack
// entries and at most 1+8+64+512+4096 = 4681 visits, including empty nodes.
float maker_hvox_distance(vec3 p,maker_hvox_Config cfg,vec3 angle) {
    vec3 q=maker_hvox_inverse(p,angle);
    vec4 stack[29];
    int levels[29];
    stack[0]=vec4(0.0,0.0,0.0,cfg.halfSize);levels[0]=0;
    int top=1;
    float best=1e6;
    for (int visit=0;visit<4681;++visit) {
        if (top<=0) break;
        --top;
        vec4 cell=stack[top];int level=levels[top];
        // Signed distance to an enclosing cube is a lower bound on
        // the distance to any descendant union inside that cube.
        if (maker_hvox_box(q-cell.xyz,cell.w)>best) continue;
        int state=maker_hvox_classify(cell.xyz,cell.w,level,cfg);
        if (state<0) continue;
        if (state==0) {
            best=min(best,maker_hvox_roundBox(q-cell.xyz,cell.w,cfg));
        } else if (level<cfg.maxDepth && top<=21) {
            float h=cell.w*0.5;
            vec3 nearest=maker_hvox_sign3(q-cell.xyz);
            // Push nearest octant last, to visit it first.
            for (int j=7;j>=0;--j) {
                stack[top]=vec4(cell.xyz-h*nearest*maker_hvox_octant(j),h);
                levels[top]=level+1;++top;
            }
        }
    }
    return best;
}

// Parallel-safe slab intersection. Rays on a slab face are included.
bool maker_hvox_intersect(vec3 ro,vec3 rd,vec3 c,float h,out float enter,out float leave) {
    vec3 q=ro-c;enter=-1e6;leave=1e6;
    for (int axis=0;axis<3;++axis) {
        if (abs(rd[axis])<1e-10) {
            if (abs(q[axis])>h) return false;
        } else {
            float a=(-h-q[axis])/rd[axis],b=(h-q[axis])/rd[axis];
            enter=max(enter,min(a,b));leave=min(leave,max(a,b));
        }
    }
    return leave>=max(enter,0.0);
}

// A rounded box is intersected inside its enclosing AABB using the exact
// rounded-box distance. Bounded 24 refinement steps; ordinary boxes
// use the exact slab entry. Tangential rounding is an approximation.
float maker_hvox_hit(vec3 ro,vec3 rd,maker_hvox_Leaf l,maker_hvox_Config cfg,float start) {
    float a,b;
    if (!maker_hvox_intersect(ro,rd,l.center,l.halfSize*(1.0-cfg.gap),a,b)) return 1e6;
    float t=max(a,start);
    if (t>b) return 1e6;
    if (cfg.rounding<=1e-6) return t;
    float eps=max(l.halfSize*0.00015,1e-6);
    for (int i=0;i<24;++i) {
        if (t>b) break;
        float d=maker_hvox_roundBox(ro+rd*t-l.center,l.halfSize,cfg);
        if (d<=eps) return t;
        t+=max(d,eps);
    }
    return 1e6;
}

vec3 maker_hvox_render(vec2 uv,maker_hvox_Config cfg,vec3 angle,vec3 base,vec3 accent) {
    // Orthographic camera scaled to the whole bounded root.
    vec3 ro=maker_hvox_inverse(vec3(uv*cfg.halfSize*4.0,cfg.halfSize*3.0),angle);
    vec3 rd=normalize(maker_hvox_inverse(vec3(0,0,-1),angle));
    float entry,exitT;
    if (!maker_hvox_intersect(ro,rd,vec3(0),cfg.halfSize,entry,exitT)) return vec3(0);
    float t=max(entry,0.0),count=exp2(float(cfg.maxDepth));
    float width=2.0*cfg.halfSize/count;
    vec3 p=ro+rd*t;
    vec3 s=sign(rd);
    vec3 index=clamp(floor((p+cfg.halfSize)/width+s*1e-5),0.0,count-1.0);
    vec3 nextT=vec3(1e6),delta=vec3(1e6);
    for (int axis=0;axis<3;++axis) {
        if (abs(rd[axis])>=1e-10) {
            float boundary=-cfg.halfSize+(index[axis]+(rd[axis]>0.0?1.0:0.0))*width;
            nextT[axis]=(boundary-ro[axis])/rd[axis];
            delta[axis]=width/abs(rd[axis]);
        }
    }
    // DDA through the finest possible lattice: <= 46 cell visits at depth 4.
    // Each fine cell locates its true, potentially much larger adaptive leaf.
    // A straight ray stays in a leaf over one contiguous interval.
    for (int step=0;step<49;++step) {
        if (t>exitT || any(lessThan(index,vec3(0))) || any(greaterThanEqual(index,vec3(count)))) break;
        vec3 samplePosition=-cfg.halfSize+(index+0.5)*width;
        maker_hvox_Leaf l=maker_hvox_locate(samplePosition,cfg);
        if (l.filled) {
            float hit=maker_hvox_hit(ro,rd,l,cfg,t);
            if (hit<1e6 && hit<=exitT+1e-5*cfg.halfSize) {
                vec3 normal=maker_hvox_forward(maker_hvox_normal(ro+rd*hit-l.center,l.halfSize,cfg),angle);
                float diffuse=max(dot(normal,normalize(vec3(-0.45,0.7,0.65))),0.0);
                float detail=0.65*float(l.level)/max(float(cfg.maxDepth),1.0)+0.35*l.randomValue;
                vec3 c=mix(base,accent,detail);
                float spec=pow(max(dot(normal,normalize(vec3(-0.45,0.7,1.65))),0.0),24.0);
                return clamp(c*(0.24+0.76*diffuse)+0.18*spec,0.0,1.0);
            }
        }
        float crossing=min(nextT.x,min(nextT.y,nextT.z));
        if (crossing>=exitT) break;
        for (int axis=0;axis<3;++axis) {
            // Exact simultaneous ties advance all relevant axes. Avoid a
            // wide tie tolerance that could skip a narrow occupied voxel.
            if (nextT[axis]<=crossing) {index[axis]+=s[axis];nextT[axis]+=delta[axis];}
        }
        t=max(t,crossing);
    }
    return vec3(0);
}

struct MakerTubeResult{float field;float safe_distance;vec3 centerline;float transverse;float axial;};
MakerTubeResult maker_axial_harmonic_tube_field_3d(vec3 p,vec3 c,float t,float axis,float ax,float ay,float fx,float fy,float phase,float speed,float radius,float extent){vec3 q=p-c;if(axis>.5&&axis<1.5)q=q.yzx;else if(axis>=1.5)q=q.zxy;float z=q.z,tm=(u_time+t)*speed;vec2 h=vec2(ax*sin(fx*z+tm),ay*sin(fy*z+tm+radians(phase)));float d=length(q.xy-h),cap=abs(z)-extent;float f=max(d-radius,cap);float lip=sqrt(1.0+ax*ax*fx*fx+ay*ay*fy*fy);vec3 cl=vec3(h,z);if(axis>.5&&axis<1.5)cl=cl.zxy;else if(axis>=1.5)cl=cl.yzx;return MakerTubeResult(f,max((d-radius)/lip,cap),cl+c,d,z);}
vec3 maker_angular_waves(vec3 direction,float time,float frequency,vec3 a,vec3 b,vec3 c,vec3 d){
 vec3 ray=normalize(direction);
 float angle=atan(ray.x,ray.z)*frequency;
 float k=clamp(ray.y*0.5+0.5,0.0,1.0);
 float mask=1.0-smoothstep(0.5,0.8,k);
 float w1=sin(angle*2.0+time)*sin(angle*10.0+time)*sin(angle*4.0);
 float w2=sin(angle*10.0+time+10.0)*sin(angle*2.0+time+10.0)*sin(angle*6.0+10.0);
 float w3=sin(angle*5.0+time+20.0)*sin(angle*3.0+time+30.0)*sin(angle*8.0+20.0);
 float w4=sin(angle*3.0+time+30.0)*sin(angle*5.0+time+20.0)*sin(angle*10.0+30.0);
 return max(vec3(0.0),vec3(1.0-k)+mask*(w1*a+w2*b+w3*c+w4*d));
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
  vec3 v110_p0=maker_angular_waves(normalize(vec3(maker_uv,1.0)),u_time*u_n110_speed,u_n110_scale,u_n110_color_a,u_n110_color_b,u_n110_color_c,u_n110_color_d);
  vec3 v20_p1=maker_sl3_eval(vec3(0,0,-4),normalize(vec3(maker_uv,1.5)),vec3(0.0),u_n20_radius,u_n20_exterior,u_n20_interior).exit_pos;
  vec3 v33_p5=maker_hvox_query(vec3(maker_uv,0.0),maker_hvox_config(u_n33_size,u_n33_min_depth,u_n33_max_depth,u_n33_gap,u_n33_rounding,u_n33_seed,u_n33_probability,u_n33_multiplier,u_n33_occupancy,0.0,1.0,0.0, u_n33_rate,u_time),vec3(u_n33_rot_x+u_n33_speed_x*u_time,u_n33_rot_y+u_n33_speed_y*u_time,u_n33_rot_z+u_n33_speed_z*u_time)).center;
  float v54_p0=maker_axial_harmonic_tube_field_3d(v20_p1,v33_p5,0.0,u_n54_axis,u_n54_amplitude_x,u_n54_amplitude_y,u_n54_frequency_x,u_n54_frequency_y,u_n54_phase_difference,u_n54_speed,u_n54_radius,u_n54_half_extent).field;
  vec3 v31_p0=(v110_p0 * (1.0 - clamp(abs(v54_p0) * u_n31_strength / max(u_n31_edge_width,0.001),0.0,1.0)));
  fragColor=vec4(clamp(v31_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
