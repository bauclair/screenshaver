#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Stereographic Sphere Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Vector Alignment Rotation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Fiber Optic Splay 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Two-Bone Joint Solver 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":27,"module_id":"screenshaver.coordinates.stereographic_sphere_projection","name":"Stereographic Sphere Projection"},{"id":29,"module_id":"screenshaver.coordinates.vector_alignment_rotation_3d","name":"Vector Alignment Rotation 3D"},{"id":61,"module_id":"screenshaver.fields.fiber_optic_splay_2d","name":"Fiber Optic Splay 2D"},{"id":74,"module_id":"screenshaver.geometry.two_bone_joint_solver_3d","name":"Two-Bone Joint Solver 3D"}],"connections":[{"from":{"node":27,"id":"plane_out","name":"Projected Plane Position","ty":"vec2"},"to":{"node":61,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":29,"id":"rotated","name":"Rotated Position","ty":"vec3"},"to":{"node":74,"id":"target_position","name":"Target Position","ty":"vec3"}},{"from":{"node":61,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":74,"id":"second_bone_direction","name":"Second Bone Direction","ty":"vec3"},"to":{"node":27,"id":"sphere","name":"Sphere Position","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n27_radius = 3.1548302e1;
const float u_n27_axis = 1e0;
const float u_n27_pole = 0e0;
const float u_n27_plane_scale = 1e0;
const float u_n27_floor = 1e-6;
const float u_n27_cap = 1e4;
const float u_n61_splay = 2.8839285e0;
const float u_n61_count = 1.8004762e2;
const float u_n61_spread = 6.8e-1;
const float u_n61_height = 7.221429e-1;
const float u_n61_sway = 0e0;
const float u_n61_color_mode = 7e0;
const vec3 u_n61_color_a = vec3(6.1488554e-2,7.847067e-2,7.648728e-1);
const vec3 u_n61_color_b = vec3(5.981368e-1,2.6636818e-1,6.4261544e-1);
const float u_n61_speed = -4.8095238e-1;
const float u_n61_width = 7.7098208e-3;
const float u_n61_shaft = 2e0;
const float u_n61_tip_size = 1.1380953e-2;
const float u_n61_tip_light = 4e0;
const float u_n61_glow = 1.8339286e0;
const float u_n61_halo = 9.29762e-3;
const float u_n61_fade_palette = 0e0;
const float u_n61_change_style = 0e0;
const float u_n61_flash_style = 0e0;
const float u_n74_first_length = 7.5e-1;
const float u_n74_second_length = 6.5e-1;
const float u_n74_bend_orientation = 0e0;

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
struct MakerSSP {vec3 sphere;vec2 plane;vec3 normal;float fv;float iv;};
vec3 maker_ssp_pack(vec3 p,float axis){return axis<0.5?p.zxy:(axis<1.5?p.yzx:p);}
vec3 maker_ssp_unpack(vec3 p,float axis){return axis<0.5?p.yzx:(axis<1.5?p.zxy:p);}
MakerSSP maker_ssp(vec2 plane,vec3 sphere,vec3 center,float radius,float axis,float pole,float scale,float eps,float cap){
 MakerSSP r=MakerSSP(vec3(0.0),vec2(0.0),vec3(0.0),0.0,0.0);if(any(isnan(center))||any(isinf(center))||any(greaterThan(abs(center),vec3(1e8))))return r;
 float signp=pole<0.5?1.0:-1.0;
 if(!any(isnan(plane))&&!any(isinf(plane))&&all(lessThanEqual(abs(plane),vec2(1e8)))){vec2 q=plane/scale;float d=dot(q,q);vec3 n=vec3(2.0*q,signp*(d-1.0))/(1.0+d);r.normal=maker_ssp_pack(n,axis);r.sphere=center+radius*r.normal;r.fv=1.0;}
 if(!any(isnan(sphere))&&!any(isinf(sphere))&&all(lessThanEqual(abs(sphere),vec3(1e8)))){vec3 q=maker_ssp_unpack(sphere-center,axis);float l=length(q);if(l>1e-12){q/=l;float den=1.0-signp*q.z;if(den>=eps){vec2 v=scale*q.xy/den;if(length(v)<=cap){r.plane=v;r.iv=1.0;}}}}
 return r;
}
vec3 maker_align_vector_quaternion(vec3 p, vec3 sourceDir, vec3 targetDir) {
    float aLen=length(sourceDir), bLen=length(targetDir);
    if(aLen<=1e-8 || bLen<=1e-8) return p;
    vec3 a=sourceDir/aLen, b=targetDir/bLen;
    vec3 axis=cross(a,b);
    float s=length(axis), c=clamp(dot(a,b),-1.0,1.0);
    if(s<=1e-7) {
        if(c>=0.0) return p;
        vec3 basis=abs(a.x)<=abs(a.y) && abs(a.x)<=abs(a.z) ? vec3(1,0,0) : (abs(a.y)<=abs(a.z) ? vec3(0,1,0) : vec3(0,0,1));
        vec3 u=normalize(cross(a,basis));
        return 2.0*u*dot(u,p)-p;
    }
    float halfAngle=0.5*atan(s,c);
    vec3 q=axis/s*sin(halfAngle);
    return p+2.0*cross(q,cross(q,p)+cos(halfAngle)*p);
}
vec3 maker_fiber_61_tip_sample(vec2 p);
float maker_fiber_61_random(float index) {
    float n = fract(index * 0.1031);
    n *= n + 33.33;
    return fract(n * (n + n));
}

float maker_fiber_61_droop(float angle) {
    return sin(angle) * (0.65 - 0.35 * cos(angle));
}

vec4 maker_fiber_61_art(vec2 p, float time, vec3 tint, vec4 shape, vec4 motion,
                     vec4 light, float tipSize, vec3 colorA, vec3 colorB, vec3 styles) {
    const float tau = 6.28318530718;
    float count = clamp(floor(shape.x + 0.5), 4.0, 500.0);
    float sphere = clamp(shape.y / 3.0, 0.0, 1.0);
    float aa = 0.75 / max(u_resolution.y, 1.0);
    float shaftWidth = max(light.x * min(1.0, sqrt(56.0 / count)), aa);
    float haloWidth = max(light.w, aa);
    float height = shape.w;
    vec2 scale = mix(vec2(shape.z, height), vec2(mix(0.30, 0.47, clamp(height / 0.78, 0.0, 1.0))), sphere);
    p.y += (1.0 - sphere) * min(0.34, 0.57 * height);
    float stampRadius = (false ? 4.0 : 1.0) * tipSize;
    float margin = stampRadius + 2.5 * max(shaftWidth, haloWidth) + 2.0 * aa;
    if (any(greaterThan(abs(p), scale + margin))) return vec4(0.0);

    float phase = time * motion.y;
    vec2 q = p / scale;
    float radius = length(q);
    float bend = sin(phase * 2.1) * motion.z * 3.0;
    float swirl = bend * min(radius, 1.0);
    float angle = radius > 0.00001 ? atan(q.x, q.y) : 0.0;
    float gravity = 0.52 * min(radius, 1.0);
    // Invert the angular bend before selecting neighboring fibers.
    float unbent = angle - swirl;
    for (int iteration = 0; iteration < 3; ++iteration) {
        float c = cos(unbent);
        float derivative = 0.65 * c - 0.35 * cos(2.0 * unbent);
        unbent -= (unbent + gravity * maker_fiber_61_droop(unbent) - (angle - swirl))
                / (1.0 + gravity * derivative);
    }
    float arc = mix(0.78, 0.5 * tau, sphere);
    float stepAngle = 2.0 * arc / count;
    // Unwrap across the seam as the arc approaches a full circle.
    float relative = mod(unbent + 0.5 * tau, tau) - 0.5 * tau;
    float center = clamp(floor((relative + arc) / stepAngle), 0.0, count - 1.0);
    float wrap = step(0.90, sphere);
    float window = min(floor(count * 0.5),
                       ceil(1.5 + margin / max(0.001, radius * min(scale.x, scale.y) * stepAngle)));
    float stride = max(1.0, ceil((window - 8.0) / 12.0));
    vec3 emission = vec3(0.0);
    float coverage = 0.0;
    int sampledTips = 0;
    // Sample 17 neighboring fibers exactly and sample wider halo contributions
    // at increasing intervals. Even at 500 strands, the loop has 41 iterations.
    for (int strand = 0; strand < 41; ++strand) {
        float order = float(strand);
        float slot = floor((order + 1.0) * 0.5) * (2.0 * mod(order, 2.0) - 1.0);
        float distanceSlot = abs(slot);
        float offset = sign(slot) * (min(distanceSlot, 8.0)
                                     + max(distanceSlot - 8.0, 0.0) * stride);
        float index = center + offset;
        if (abs(offset) > window || (wrap > 0.5 && offset >= ceil(count * 0.5))) continue;
        if (wrap > 0.5) index = mod(index, count);
        if (index < 0.0 || index >= count) continue;
        float random = maker_fiber_61_random(index + 1.0);
        float f = (index + 0.5 + (random - 0.5) * 0.72) / count;
        float theta = mix(-arc, arc, f);
        // Project points on a sphere. A fiber nearer the view axis has a
        // shorter projection, so tips fill the disk as well as its perimeter.
        float z = 2.0 * maker_fiber_61_random(index + 71.0) - 1.0;
        float lengthScale = mix(mix(0.72, 1.0, random),
                                sqrt(max(0.016, 1.0 - z * z)), sphere);
        float angularBend = bend + 0.52 * maker_fiber_61_droop(theta);
        float endAngle = theta + angularBend * lengthScale;
        vec2 tipPosition = scale * lengthScale * vec2(sin(endAngle), cos(endAngle));
        float along = min(radius, lengthScale);
        float t = along / lengthScale;
        float shaftAngle = theta + angularBend * along;
        vec2 direction = vec2(sin(shaftAngle), cos(shaftAngle));
        vec2 shaftPosition = scale * along * direction;
        vec2 tangent = scale * (direction
                     + along * angularBend * vec2(direction.y, -direction.x));
        vec2 residual = p - shaftPosition;
        float correction = clamp(dot(residual, tangent) / dot(tangent, tangent),
                                 -along, lengthScale - along);
        float distanceToShaft = length(residual - correction * tangent);
        float distanceToTip = length(p - tipPosition);
        if (distanceToShaft > margin && distanceToTip > margin) continue;

        vec3 strandColor = colorA;
        float pulse = 1.0;
        if (motion.x > 0.5 && motion.x < 1.5) {
            // A and B alternate globally with either a fade or a hard switch.
            float cycle = fract(0.6 * phase);
            float blend = styles.y < 0.5 ? 0.5 - 0.5 * cos(6.2831853 * cycle)
                                         : step(0.5, cycle);
            strandColor = mix(colorA, colorB, blend);
        } else if (motion.x > 1.5 && motion.x < 2.5) {
            float hue = 6.2831853 * fract(0.10 * phase);
            strandColor = styles.x < 0.5
                ? 0.52 + 0.48 * cos(vec3(0.0, 4.1887902, 2.0943951) + hue)
                : mix(colorA, colorB, 0.5 - 0.5 * cos(hue));
        } else if (motion.x > 2.5 && motion.x < 3.5) {
            // Advance in strand order so the light travels across the splay.
            float travel = fract(f - 0.55 * phase + 0.5) - 0.5;
            float head = 1.0 - smoothstep(0.025, 0.18, abs(travel));
            strandColor = mix(colorA, colorB, head);
            pulse = mix(0.18, 1.0, head);
        } else if (motion.x > 3.5 && motion.x < 4.5) {
            float cycle = fract(0.85 * phase);
            pulse = styles.z < 0.5 ? 0.5 + 0.5 * cos(6.2831853 * cycle)
                                   : 1.0 - step(0.34, cycle);
            pulse = mix(0.035, 1.0, pulse);
        } else if ((motion.x > 4.5 && motion.x < 5.5) || motion.x > 6.5) {
            float clock = abs(phase) * mix(0.8, 1.55, random) + random * 23.0;
            float interval = floor(clock);
            float offset = fract(clock);
            float event = maker_fiber_61_random(index * 7.37 + mod(interval, 4096.0) * 13.19 + 2.0);
            float spark = smoothstep(0.0, 0.075, offset)
                        * (1.0 - smoothstep(0.09, 0.38, offset))
                        * step(0.38, event);
            pulse = mix(0.21, 1.0, spark);
            strandColor = mix(colorA, colorB, spark * 0.65);
            if (motion.x > 6.5) {
                // Hold one hue for the duration of each strand's flash.
                float hue = maker_fiber_61_random(index * 11.73 + mod(interval, 4096.0) * 19.31 + 51.0);
                vec3 spectrum = 0.52 + 0.48 * cos(vec3(0.0, 4.1887902, 2.0943951) + tau * hue);
                strandColor = mix(vec3(0.28), spectrum, spark);
            }
        } else if (motion.x > 5.5) {
            // Display the full spectrum across the strand order at once.
            strandColor = 0.52 + 0.48 * cos(vec3(0.0, 4.1887902, 2.0943951)
                                        + tau * (f - 0.22 * phase));
        }
        float shaft = 1.0 - smoothstep(0.15 * shaftWidth, shaftWidth + aa, distanceToShaft);
        float tip = 0.0;
        float tipHalo = 0.0;
        if (false) {
            if (distanceToTip < stampRadius && sampledTips < 6) {
                ++sampledTips;
                vec2 uv = 0.75 * (p - tipPosition) / stampRadius;
                vec3 pattern = max(vec3(0.0), maker_fiber_61_tip_sample(uv));
                // Max-channel coverage keeps saturated red, green and blue equally visible.
                float shapeMask = clamp(max(pattern.r, max(pattern.g, pattern.b)), 0.0, 1.0);
                tip = shapeMask * (1.0 - smoothstep(0.88 * stampRadius, stampRadius, distanceToTip));
                tipHalo = 0.35 * tip;
            }
        } else {
            tip = 1.0 - smoothstep(0.24 * tipSize, tipSize + aa, distanceToTip);
            tipHalo = exp(-2.0 * distanceToTip / (tipSize + haloWidth));
        }
        float halo = tipHalo + 0.11 * light.y * exp(-2.0 * distanceToShaft / haloWidth);
        float intensity = pulse * (light.y * shaft * mix(0.36, 0.82, t)
                                 + light.z * tip);
        intensity += pulse * motion.w * halo;
        float densityGain = min(1.0, sqrt(48.0 / count));
        intensity *= densityGain;
        emission += strandColor * intensity;
        coverage += intensity;
    }
    return vec4(vec3(1.0) - exp(-max(tint, vec3(0.0)) * emission),
                1.0 - exp(-coverage));
}

struct MakerJoint {vec3 joint;vec3 end;vec3 first;vec3 second;float reachable;float error;};
MakerJoint maker_joint(vec3 p,vec3 target,vec3 bend,float a,float b,float mode){a=clamp(a,0.001,20.0);b=clamp(b,0.001,20.0);vec3 delta=target-p;float raw=length(delta),l=clamp(raw,abs(a-b),a+b);vec3 u=raw>1e-8?delta/raw:vec3(1,0,0);vec3 n=bend-u*dot(bend,u);if(length(n)<1e-8){vec3 axis=abs(u.y)<0.9?vec3(0,1,0):vec3(0,0,1);n=axis-u*dot(axis,u);}n=normalize(n)*(mode<0.5?1.0:-1.0);float x=l>1e-8?0.5*(l+(a-b)*(a+b)/l):0.0;float h=sqrt(max(0.0,a*a-x*x));vec3 j=p+x*u+h*n,e=p+l*u;return MakerJoint(j,e,normalize(j-p),normalize(e-j),raw>=abs(a-b)&&raw<=a+b?1.0:0.0,length(e-target));}
vec3 maker_fiber_61_tip_sample(vec2 p){return vec3(0.0);}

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
  vec3 v29_p0=maker_align_vector_quaternion(vec3(maker_uv,0.0),vec3(0.0,0.0,1.0),vec3(0.0,1.0,0.0));
  vec3 v74_p3=maker_joint(vec3(0.0),v29_p0,vec3(0.0,1.0,0.0),u_n74_first_length*1.0,u_n74_second_length*1.0,u_n74_bend_orientation).second;
  vec2 v27_p1=maker_ssp(maker_uv,v74_p3,vec3(0.0),u_n27_radius,u_n27_axis,u_n27_pole,u_n27_plane_scale,u_n27_floor,u_n27_cap).plane;
  vec3 v61_p0=maker_fiber_61_art(v27_p1, u_time, vec3(1.0), vec4(u_n61_count, u_n61_splay, u_n61_spread, u_n61_height), vec4(u_n61_color_mode, u_n61_speed, u_n61_sway, u_n61_glow), vec4(u_n61_width, u_n61_shaft, u_n61_tip_light, u_n61_halo), u_n61_tip_size, u_n61_color_a, u_n61_color_b, vec3(u_n61_fade_palette, u_n61_change_style, u_n61_flash_style)).rgb;
  fragColor=vec4(clamp(v61_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
