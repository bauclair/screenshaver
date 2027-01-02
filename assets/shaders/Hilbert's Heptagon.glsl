#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spiral Wave Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Saturation-Preserving RGB Interpolation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deforming Hilbert Curve 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Pursuit Polygon Color Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Ray Intersection 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":22,"module_id":"screenshaver.fields.spiral_wave_field_2d","name":"Spiral Wave Field 2D"},{"id":67,"module_id":"screenshaver.compositing.saturation_preserving_rgb_interpolation","name":"Saturation-Preserving RGB Interpolation"},{"id":157,"module_id":"screenshaver.geometry.deforming_hilbert_curve_3d","name":"Deforming Hilbert Curve 3D"},{"id":173,"module_id":"screenshaver.geometry.pursuit_polygon_color_accumulation_2d","name":"Pursuit Polygon Color Accumulation 2D"},{"id":189,"module_id":"screenshaver.geometry.height_field_ray_intersection_3d","name":"Height Field Ray Intersection 3D"}],"connections":[{"from":{"node":22,"id":"callable_field","name":"Field 2D","ty":"field2d"},"to":{"node":189,"id":"height_field","name":"Height Field 2D","ty":"field2d"},"callable_output_id":"wave"},{"from":{"node":67,"id":"color","name":"Blended Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":157,"id":"progress","name":"Curve Progress","ty":"float"},"to":{"node":67,"id":"blend","name":"Blend Factor","ty":"float"}},{"from":{"node":173,"id":"color","name":"Color","ty":"vec3"},"to":{"node":67,"id":"color_a","name":"Color A","ty":"vec3"}},{"from":{"node":189,"id":"mask","name":"Hit Mask","ty":"float"},"to":{"node":173,"id":"pursuit","name":"Pursuit Fraction","ty":"float"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n22_radial = 2.4e1;
const float u_n22_angular = 6e0;
const float u_n22_winding = 0e0;
const float u_n22_speed = 1e0;
const float u_n22_offset = 0e0;
const float u_n22_profile = 0e0;
const float u_n22_width = 2e-1;
const float u_n22_softness = 8e-2;
const float u_n22_band_mode = 0e0;
const float u_n67_strength = 1e0;
const float u_n67_target = 0e0;
const float u_n67_brightness = 0e0;
const float u_n67_response = 0e0;
const float u_n157_form = 0e0;
const float u_n157_order = 2e0;
const float u_n157_interval = 3.004762e0;
const float u_n157_spin = 5.9999996e1;
const float u_n157_pitch = 2e1;
const float u_n157_scale = 6.0714287e-1;
const float u_n157_thickness = 1.0125e-2;
const vec3 u_n157_a = vec3(4.463026e-1,9.89497e-1,3.7814123e-3);
const vec3 u_n157_b = vec3(2.0231164e-1,9.052584e-1,3.8019806e-1);
const vec3 u_n157_background = vec3(1.5424238e-1,2.7230945e-1,8.2175606e-1);
const float u_n173_radius = 4.8056453e-1;
const float u_n173_sides = 6.998925e0;
const float u_n173_layers = 1.2e1;
const float u_n173_width = 2.862903e-3;
const float u_n173_softness = 3e-3;
const float u_n173_hue = 4e-2;
const float u_n173_hue_step = 1.6e-1;
const float u_n173_fade = 4.666668e-2;
const float u_n173_glow = 1e0;
const float u_n189_height_bound = 1.5e0;
const float u_n189_max_distance = 1.6e1;
const float u_n189_samples = 3.2e1;
const float u_n189_normal_step = 8e-3;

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
float maker_spiral_phase(vec2 p,float t,float radial,float angular,float winding,float speed,float offset){
 float r=length(p);
 float theta=r>1e-7?atan(p.y,p.x):0.0;
 float arms=floor(max(angular,0.0)+0.5);
 return radial*r+(winding<0.5?arms:-arms)*theta+speed*t+offset;
}
float maker_spiral_profile(float phase,float profile){
 if(profile<0.5)return 0.5+0.5*sin(phase);
 if(profile<1.5)return 0.5+0.5*cos(phase);
 if(profile<2.5)return 1.0-abs(2.0*fract(phase/6.28318530718)-1.0);
 return abs(sin(phase));
}
float maker_spiral_mask(float wave,float width,float softness){
 float d=1.0-clamp(wave,0.0,1.0);
 return 1.0-smoothstep(width,width+max(softness,1e-5),d);
}
float maker_spiral_band(float wave, float profile, float width, float softness, float mode) {
    if (mode < 0.5) {
        return maker_spiral_mask(wave, width, softness);
    }
    // The legacy Wave output is normalized. Restore the signed profiles'
    // zero level; for rectified sine the trough is already zero.
    float distance_to_zero = profile < 2.5 ? abs(2.0 * wave - 1.0) : wave;
    return 1.0 - smoothstep(width, width + max(softness, 1e-5), distance_to_zero);
}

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
#if __VERSION__ < 130
// Extract the four interleaved bits and perform XOR on four-bit coordinates.
int maker_hilbert_gather(int v) {
    return v-2*(v/2)+2*(v/8-2*(v/16))+4*(v/64-2*(v/128))+8*(v/512-2*(v/1024));
}
int maker_hilbert_xor(int a,int b) {
    vec4 weights=vec4(1,2,4,8);
    return int(dot(abs(mod(floor(float(a)/weights),2.0)-mod(floor(float(b)/weights),2.0)),weights));
}
ivec3 maker_hilbert_cell(int index,int side) {
    ivec3 cell=ivec3(maker_hilbert_gather(index/4),maker_hilbert_gather(index/2),maker_hilbert_gather(index));
    int carry=cell.z/2;
    cell.z=maker_hilbert_xor(cell.z,cell.y);
    cell.y=maker_hilbert_xor(cell.y,cell.x);
    cell.x=maker_hilbert_xor(cell.x,carry);
    int bit=2;
    for(int level=0;level<3;++level) {
        if(bit>=side) break;
        for(int axis=2;axis>=0;--axis) {
            int value=cell[axis];
            if(value/bit-2*(value/(2*bit))!=0) {
                cell.x=maker_hilbert_xor(cell.x,bit-1);
            } else {
                int mixed=maker_hilbert_xor(cell.x,value);
                int delta=mixed-bit*(mixed/bit);
                cell.x=maker_hilbert_xor(cell.x,delta);
                cell[axis]=maker_hilbert_xor(cell[axis],delta);
            }
        }
        bit*=2;
    }
    return cell;
}
#else
int maker_hilbert_gather(int value) {
    return (value&1) | ((value>>2)&2) | ((value>>4)&4) | ((value>>6)&8);
}

ivec3 maker_hilbert_cell(int index,int side) {
    // Untranspose the interleaved index, undo Gray coding, then undo the
    // orientation exchange at each scale. No large vertex table is needed.
    ivec3 cell=ivec3(maker_hilbert_gather(index>>2),
                     maker_hilbert_gather(index>>1),maker_hilbert_gather(index));
    int carry=cell.z>>1;
    cell.z^=cell.y;
    cell.y^=cell.x;
    cell.x^=carry;
    for(int bit=2;bit<side;bit*=2) {
        for(int axis=2;axis>=0;--axis) {
            if((cell[axis]&bit)!=0) cell.x^=bit-1;
            else {
                int delta=(cell.x^cell[axis])&(bit-1);
                cell.x^=delta;
                cell[axis]^=delta;
            }
        }
    }
    return cell;
}

#endif

vec2 maker_hilbert_rotate(vec2 p,float angle) {
    float c=cos(angle),s=sin(angle);
    return mat2(c,s,-s,c)*p;
}

vec3 maker_hilbert_shape(vec3 p,int shape) {
    vec3 q=2.0*p;
    if(shape==0) return p;
    if(shape==1) {
        vec3 a=q.yzx*q.yzx,b=q.zxy*q.zxy;
        return p*sqrt(max(vec3(0.0),1.0-0.5*(a+b)+a*b/3.0));
    }
    if(shape==2) {
        vec2 twist=maker_hilbert_rotate(p.xz,1.30*q.y);
        return vec3(twist.x,p.y,twist.y);
    }
    if(shape==3) return vec3(p.xz*(0.40+0.60*q.y*q.y),p.y).xzy;
    return vec3(p.x,0.42*p.y+0.13*sin(3.5*q.x)*cos(3.5*q.z),p.z);
}

struct MakerHilbertView {
    int shapeA;
    int shapeB;
    float blend;
    vec2 yawCS;
    vec2 pitchCS;
    float scale;
};

vec3 maker_hilbert_project(vec3 p,MakerHilbertView view) {
    vec3 a=maker_hilbert_shape(p,view.shapeA);
    if (view.blend>0.0 && view.shapeA!=view.shapeB) {
        p=mix(a,maker_hilbert_shape(p,view.shapeB),view.blend);
    } else {
        p=a;
    }
    vec2 y=view.yawCS, x=view.pitchCS;
    p.xz=mat2(y.x,y.y,-y.y,y.x)*p.xz;
    p.yz=mat2(x.x,x.y,-x.y,x.x)*p.yz;
    return p*view.scale;
}

MakerHilbertView maker_hilbert_view(float time,float form,float morphInterval,
                                   float spin,float pitch,float scale) {
    int selected=int(clamp(floor(form+0.5),0.0,5.0));
    int shapeA=selected>0?selected-1:0,shapeB=shapeA;
    float blend=0.0;
    if(selected==0) {
        float phase=mod(max(time,0.0)/morphInterval,5.0);
        shapeA=int(floor(phase));
        shapeB=shapeA==4?0:shapeA+1;
        blend=smoothstep(0.20,0.96,fract(phase));
    }
    float yaw=0.63+radians(mod(time*spin,360.0));
    float tilt=radians(pitch);
    return MakerHilbertView(shapeA,shapeB,blend,vec2(cos(yaw),sin(yaw)),
                                          vec2(cos(tilt),sin(tilt)),scale);
}

struct MakerHilbertResult {
    vec3 color;
    float mask;
    float depth;
    float progress;
};

MakerHilbertResult maker_hilbert_curve(vec2 position,vec2 center,float time,
        float orderValue,float form,float morphInterval,float spin,float pitch,float scale,
        float thickness,vec3 colorA,vec3 colorB,vec3 background) {
    int order=int(clamp(floor(orderValue+0.5),1.0,4.0));
#if __VERSION__ < 130
    int side=int(exp2(float(order)));
#else
    int side=1<<order;
#endif
    int count=side*side*side;
    MakerHilbertView view=maker_hilbert_view(time,form,morphInterval,spin,pitch,scale);
    vec2 p=position-center;
    float aa=0.73/max(u_resolution.y,1.0);
    float radius=thickness*scale;
    float coverage=0.0, front=-1e10, curveProgress=0.0;
    vec3 ink=vec3(0.0);
    float invSide=1.0/float(side);
    float stretchBound=view.shapeA==0 && (view.shapeB==0 || view.blend==0.0)?1.0:3.4;
    float groupBound=1.87*stretchBound*invSide*scale+radius+aa;
    float macroBound=3.60*stretchBound*invSide*scale+radius+aa;
    for(int block=0;block<4096;block+=64) {
        if(block>=count) break;
        if(order==4) {
            ivec3 first=maker_hilbert_cell(block,side);
            vec3 blockCenter=(vec3(first/4*4)+2.0)*invSide-0.5;
            vec3 projectedBlock=maker_hilbert_project(blockCenter,view);
            vec2 delta=p-projectedBlock.xy;
            // A 4x4x4 block and its outgoing bridge fit within 3.60 cells.
            if(dot(delta,delta)>macroBound*macroBound || projectedBlock.z+macroBound<front) continue;
        }
        for(int offset=0;offset<64;offset+=8) {
            int group=block+offset;
            if(group>=count) break;
            ivec3 first=maker_hilbert_cell(group,side);
            vec3 centerOfGroup=(vec3(first/2*2)+1.0)*invSide-0.5;
            // The eight vertices share one octant at this scale. Include the
            // one-edge bridge to the next group in the conservative bound.
            vec3 projectedCenter=maker_hilbert_project(centerOfGroup,view);
            if(dot(p-projectedCenter.xy,p-projectedCenter.xy)>groupBound*groupBound || projectedCenter.z+groupBound<front) continue;
            vec3 a=maker_hilbert_project((vec3(first)+0.5)*invSide-0.5,view);
            for(int j=0;j<8;++j) {
                int index=group+j;
                if(index>=count-1) break;
                ivec3 next=maker_hilbert_cell(index+1,side);
                vec3 b=maker_hilbert_project((vec3(next)+0.5)*invSide-0.5,view);
                vec2 delta=b.xy-a.xy;
                float fraction=clamp(dot(p-a.xy,delta)/max(dot(delta,delta),1e-10),0.0,1.0);
                vec2 offset=p-mix(a.xy,b.xy,fraction);
                float d2=dot(offset,offset);
                if(d2<(radius+aa)*(radius+aa)) {
                    float depth=mix(a.z,b.z,fraction);
                    float d=sqrt(d2);
                    float visible=1.0-smoothstep(max(0.0,radius-aa),radius+aa,d);
                    float tube=sqrt(max(0.0,1.0-d2/max(radius*radius,1e-10)));
                    float z=depth+radius*tube;
                    if(z>front) {
                        front=z;
                        coverage=visible;
                        curveProgress=(float(index)+fraction)/float(count-1);
                        float sheen=0.71+0.32*tube+0.14*clamp(offset.y/radius,-1.0,1.0);
                        float light=0.79+0.24*clamp(0.5+depth/scale,0.0,1.0);
                        ink=mix(colorA,colorB,curveProgress)*sheen*light;
                    }
                }
                a=b;
            }
        }
    }
    float depth=coverage>0.0?clamp(0.5+0.62*front/scale,0.0,1.0):0.0;
    return MakerHilbertResult(mix(background,ink,coverage),coverage,depth,curveProgress);
}

vec4 maker_pursuit_color_accum(vec2 position, vec2 center, float rotation, float pursuit,
        float radius, float sides, float layers, float width, float softness,
        float hue, float hue_step, float fade, float glow) {
    float sector = 6.28318530718/clamp(round(sides),3.0,16.0);
    float half_sector = 0.5*sector;
    float signed_sine = (pursuit < 0.0 ? -1.0 : 1.0)*sin(sector);
    vec2 step_value = mix(vec2(1,0),vec2(cos(sector),signed_sine),clamp(abs(pursuit),0.0,1.0));
    float shrink = length(step_value);
    float step_angle = atan(step_value.y,step_value.x);
    float current_radius = max(radius,0.001);
    vec2 p = position-center;
    float r = length(p);
    float angle = r>1e-8 ? atan(p.y,p.x) : 0.0;
    float relative = angle-rotation;
    float apothem_factor = cos(half_sector);
    float edge_factor = sin(half_sector);
    int count = int(clamp(round(layers),1.0,24.0));
    vec3 rgb = vec3(0);
    float mask = 0.0;
    float weight = 1.0;
    for (int layer=0; layer<24; ++layer) {
        if (layer>=count) break;
        float local = mod(relative,sector)-half_sector;
        float normal = r*cos(local)-current_radius*apothem_factor;
        float along = max(abs(r*sin(local))-current_radius*edge_factor,0.0);
        float d = length(vec2(normal,along));
        float stroke = 1.0-smoothstep(width,width+max(softness,1e-5),d);
        float halo = clamp(glow,0.0,1.0)*exp(-d/max(width*4.0,0.001));
        float h = hue+float(layer)*hue_step;
        vec3 tint = clamp(abs(fract(vec3(h)+vec3(0,0.666667,0.333333))*6.0-3.0)-1.0,0.0,1.0);
        rgb += weight*(stroke+halo)*tint;
        mask = max(mask,stroke);
        current_radius *= shrink;
        relative -= step_angle;
        weight *= clamp(fade,0.0,1.0);
    }
    return vec4(rgb,mask);
}

struct MakerHeightHit { vec3 hit_position; vec2 surface_xy; vec3 normal; float distance; float mask; };

float maker_callable_22_0(vec3 maker_position);
float maker_field2d_22_3(vec2 p);
float maker_callable_22_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_spiral_profile((maker_spiral_phase((maker_position).xy,u_time,u_n22_radial,u_n22_angular,u_n22_winding,u_n22_speed,u_n22_offset)+(0.0)),u_n22_profile);}
float maker_field2d_22_3(vec2 p){return maker_callable_22_0(vec3(p,0.0));}
float maker_height_residual_189(vec3 point) {
    return point.z - maker_field2d_22_3(point.xy);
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
    float gx = maker_field2d_22_3(point.xy+x)-maker_field2d_22_3(point.xy-x);
    float gy = maker_field2d_22_3(point.xy+y)-maker_field2d_22_3(point.xy-y);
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
  vec3 v173_p0=maker_pursuit_color_accum(maker_uv,vec2(0.0),u_time * 0.18,v189_p4,u_n173_radius,u_n173_sides,u_n173_layers,u_n173_width,u_n173_softness,u_n173_hue,u_n173_hue_step,u_n173_fade,u_n173_glow).rgb;
  float v157_p2=maker_hilbert_curve(maker_uv, vec2(0.0), u_time, u_n157_order, u_n157_form, u_n157_interval, u_n157_spin, u_n157_pitch, u_n157_scale, u_n157_thickness, u_n157_a, u_n157_b, u_n157_background).progress;
  vec3 v67_p0=maker_spi(v173_p0,vec3(0.0,0.0,1.0),v157_p2,u_n67_strength,u_n67_target,u_n67_brightness,u_n67_response).color;
  fragColor=vec4(clamp(v67_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
