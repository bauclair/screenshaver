#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Ray Intersection 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spiral Wave Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Angular Wave Background — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polar Coordinate Mapping 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":126,"module_id":"screenshaver.geometry.height_field_ray_intersection_3d","name":"Height Field Ray Intersection 3D"},{"id":130,"module_id":"screenshaver.fields.spiral_wave_field_2d","name":"Spiral Wave Field 2D"},{"id":150,"module_id":"screenshaver.color.angular_wave_background","name":"Angular Wave Background"},{"id":160,"module_id":"screenshaver.coordinates.polar_coordinate_mapping_2d","name":"Polar Coordinate Mapping 2D"}],"connections":[{"from":{"node":126,"id":"normal","name":"Surface Normal","ty":"vec3"},"to":{"node":150,"id":"direction","name":"Direction","ty":"vec3"}},{"from":{"node":130,"id":"callable_field","name":"Field 2D","ty":"field2d"},"to":{"node":126,"id":"height_field","name":"Height Field 2D","ty":"field2d"},"callable_output_id":"wave"},{"from":{"node":150,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":160,"id":"wrapped_sample_position","name":"Wrapped 3D Sample Position","ty":"vec3"},"to":{"node":126,"id":"origin","name":"Ray Origin","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n126_height_bound = 1.5e0;
const float u_n126_max_distance = 1.6e1;
const float u_n126_samples = 3.2e1;
const float u_n126_normal_step = 8e-3;
const float u_n130_radial = 2.4e1;
const float u_n130_angular = 6e0;
const float u_n130_winding = 0e0;
const float u_n130_speed = 1e0;
const float u_n130_offset = 0e0;
const float u_n130_profile = 0e0;
const float u_n130_width = 2e-1;
const float u_n130_softness = 8e-2;
const float u_n130_band_mode = 0e0;
const float u_n150_speed = 1e0;
const float u_n150_scale = 1e0;
const vec3 u_n150_color_a = vec3(8.2119715e-1,9.459476e-2,6.5295124e-1);
const vec3 u_n150_color_b = vec3(3.3214994e-2,4.0483066e-1,2.2286469e-1);
const vec3 u_n150_color_c = vec3(8.8362515e-1,5.019813e-1,2.0331934e-1);
const vec3 u_n150_color_d = vec3(8.8701886e-1,1.4436623e-1,7.714526e-1);
const float u_n160_center_x = 0e0;
const float u_n160_center_y = 0e0;
const float u_n160_radial_scale = 1e0;
const float u_n160_angular_scale = 1e0;
const float u_n160_radial_speed = 0e0;
const float u_n160_angular_speed = 0e0;
const float u_n160_angular_offset = 0e0;
const float u_n160_radial_mapping = 0e0;
const float u_n160_radius_floor = 1e-2;
const float u_n160_radial_exponent = 1e0;
const float u_n160_angular_mapping = 0e0;
const float u_n160_center_fade = 1e-1;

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
struct MakerHeightHit { vec3 hit_position; vec2 surface_xy; vec3 normal; float distance; float mask; };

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
float maker_linear_polar_angle(vec2 v){
 if(dot(v,v)<1e-16)return 0.0;
 if(v.x==0.0)return sign(v.y)*1.5707963267948966;
 return atan(v.y,v.x);
}
vec2 maker_linear_polar_direction(vec2 v){float r=length(v);return r<1e-8?vec2(1.0,0.0):v/r;}
vec2 maker_linear_polar_map(vec2 v,float t,float rs,float ascale,float rv,float av,float offset){
 return vec2(rs*length(v)-rv*t,ascale*maker_linear_polar_angle(v)-av*t+radians(offset));
}
vec2 maker_extended_polar_map(vec2 v,float t,float rs,float ascale,float rv,float av,float offset,float rm,float eps,float exponent,float am){
 if(rm<0.5 && am<0.5)return maker_linear_polar_map(v,t,rs,ascale,rv,av,offset);
 float r=length(v), a=maker_linear_polar_angle(v);
 if(rm>=0.5 && rm<1.5)r=1.0/max(r,max(eps,0.0001));
 else if(rm>=1.5 && rm<2.5)r=log(1.0+r);
 else if(rm>=2.5)r=pow(r,max(exponent,0.1));
 if(am>=0.5)a=mod(a+1.5707963267948966,3.141592653589793)-1.5707963267948966;
 return vec2(rs*r-rv*t,ascale*a-av*t+radians(offset));
}
vec3 maker_wrapped_polar_sample(vec2 v, float t, float radialScale, float radialSpeed,
    float angularSpeed, float angularOffset, float radialMapping, float radiusFloor,
    float exponent, float centerFade) {
    float r = length(v);
    float fade = smoothstep(0.0, max(centerFade, 0.0001), r);
    vec2 direction = v / max(r, 1e-8);
    float rotation = radians(angularOffset) - angularSpeed * t;
    float c = cos(rotation);
    float s = sin(rotation);
    vec2 ring = mat2(c, s, -s, c) * direction * fade;
    float z = maker_extended_polar_map(v, t, radialScale, 1.0, radialSpeed,
        0.0, 0.0, radialMapping, radiusFloor, exponent, 0.0).x;
    return vec3(ring, z);
}
float maker_callable_130_0(vec3 maker_position);
float maker_field2d_130_3(vec2 p);
float maker_callable_130_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_spiral_profile((maker_spiral_phase((maker_position).xy,u_time,u_n130_radial,u_n130_angular,u_n130_winding,u_n130_speed,u_n130_offset)+(0.0)),u_n130_profile);}
float maker_field2d_130_3(vec2 p){return maker_callable_130_0(vec3(p,0.0));}
float maker_height_residual_126(vec3 point) {
    return point.z - maker_field2d_130_3(point.xy);
}

MakerHeightHit maker_height_intersection_126(vec3 origin, vec3 direction,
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
    float a = maker_height_residual_126(origin+ray*lo);
    bool found = abs(a) < 1e-5;
    for (int i=1; i<=32; ++i) {
        if (i>count || found) break;
        hi = mix(near_t,far_t,float(i)/float(count));
        float b = maker_height_residual_126(origin+ray*hi);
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
        float b = maker_height_residual_126(origin+ray*mid);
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
    float gx = maker_field2d_130_3(point.xy+x)-maker_field2d_130_3(point.xy-x);
    float gy = maker_field2d_130_3(point.xy+y)-maker_field2d_130_3(point.xy-y);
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
  vec3 v160_p6=maker_wrapped_polar_sample((maker_uv-vec2(u_n160_center_x,u_n160_center_y)),u_time,u_n160_radial_scale,u_n160_radial_speed,u_n160_angular_speed,u_n160_angular_offset,u_n160_radial_mapping,u_n160_radius_floor,u_n160_radial_exponent,u_n160_center_fade);
  MakerHeightHit maker_height_hit_126=maker_height_intersection_126(v160_p6,normalize(vec3(maker_uv.x,1.0+0.5*maker_uv.y,maker_uv.y-0.58)),u_n126_height_bound,u_n126_max_distance,u_n126_samples,u_n126_normal_step);
  vec3 v126_p0=maker_height_hit_126.hit_position;
  vec2 v126_p1=maker_height_hit_126.surface_xy;
  vec3 v126_p2=maker_height_hit_126.normal;
  float v126_p3=maker_height_hit_126.distance;
  float v126_p4=maker_height_hit_126.mask;
  vec3 v150_p0=maker_angular_waves(v126_p2,u_time*u_n150_speed,u_n150_scale,u_n150_color_a,u_n150_color_b,u_n150_color_c,u_n150_color_d);
  fragColor=vec4(clamp(v150_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
