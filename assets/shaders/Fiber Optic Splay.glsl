#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Fiber Optic Splay 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":2,"module_id":"screenshaver.fields.fiber_optic_splay_2d","name":"Fiber Optic Splay 2D"}],"connections":[{"from":{"node":2,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n2_splay = 2.482143e0;
const float u_n2_count = 5e2;
const float u_n2_spread = 5.36875e-1;
const float u_n2_height = 4.5428568e-1;
const float u_n2_sway = 2.3809522e-3;
const float u_n2_color_mode = 7e0;
const vec3 u_n2_color_a = vec3(4e-2,6.3e-1,1e0);
const vec3 u_n2_color_b = vec3(1e0,9e-2,5e-1);
const float u_n2_speed = 4.714285e-1;
const float u_n2_width = 3.6407737e-3;
const float u_n2_shaft = 2.1928571e-1;
const float u_n2_tip_size = 2e-3;
const float u_n2_tip_light = 4e0;
const float u_n2_glow = 1.5035714e0;
const float u_n2_halo = 1.165774e-2;
const float u_n2_fade_palette = 0e0;
const float u_n2_change_style = 0e0;
const float u_n2_flash_style = 0e0;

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
vec3 maker_fiber_2_tip_sample(vec2 p);
float maker_fiber_2_random(float index) {
    float n = fract(index * 0.1031);
    n *= n + 33.33;
    return fract(n * (n + n));
}

float maker_fiber_2_droop(float angle) {
    return sin(angle) * (0.65 - 0.35 * cos(angle));
}

vec4 maker_fiber_2_art(vec2 p, float time, vec3 tint, vec4 shape, vec4 motion,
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
        unbent -= (unbent + gravity * maker_fiber_2_droop(unbent) - (angle - swirl))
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
        float random = maker_fiber_2_random(index + 1.0);
        float f = (index + 0.5 + (random - 0.5) * 0.72) / count;
        float theta = mix(-arc, arc, f);
        // Project points on a sphere. A fiber nearer the view axis has a
        // shorter projection, so tips fill the disk as well as its perimeter.
        float z = 2.0 * maker_fiber_2_random(index + 71.0) - 1.0;
        float lengthScale = mix(mix(0.72, 1.0, random),
                                sqrt(max(0.016, 1.0 - z * z)), sphere);
        float angularBend = bend + 0.52 * maker_fiber_2_droop(theta);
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
            float event = maker_fiber_2_random(index * 7.37 + mod(interval, 4096.0) * 13.19 + 2.0);
            float spark = smoothstep(0.0, 0.075, offset)
                        * (1.0 - smoothstep(0.09, 0.38, offset))
                        * step(0.38, event);
            pulse = mix(0.21, 1.0, spark);
            strandColor = mix(colorA, colorB, spark * 0.65);
            if (motion.x > 6.5) {
                // Hold one hue for the duration of each strand's flash.
                float hue = maker_fiber_2_random(index * 11.73 + mod(interval, 4096.0) * 19.31 + 51.0);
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
                vec3 pattern = max(vec3(0.0), maker_fiber_2_tip_sample(uv));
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

vec3 maker_fiber_2_tip_sample(vec2 p){return vec3(0.0);}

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
  vec3 v2_p0=maker_fiber_2_art(maker_uv, u_time, vec3(1.0), vec4(u_n2_count, u_n2_splay, u_n2_spread, u_n2_height), vec4(u_n2_color_mode, u_n2_speed, u_n2_sway, u_n2_glow), vec4(u_n2_width, u_n2_shaft, u_n2_tip_light, u_n2_halo), u_n2_tip_size, u_n2_color_a, u_n2_color_b, vec3(u_n2_fade_palette, u_n2_change_style, u_n2_flash_style)).rgb;
  fragColor=vec4(clamp(v2_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
