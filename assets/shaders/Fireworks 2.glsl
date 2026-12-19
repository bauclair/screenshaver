#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Animated Polygon Sector Mask — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Trochoidal Curve Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":86,"module_id":"screenshaver.geometry.animated_polygon_sector_mask","name":"Animated Polygon Sector Mask"},{"id":262,"module_id":"screenshaver.geometry.trochoidal_curve_accumulation_2d","name":"Trochoidal Curve Accumulation 2D"}],"connections":[{"from":{"node":86,"id":"sector_uv","name":"Sector Coordinates","ty":"vec2"},"to":{"node":262,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":262,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n86_sectors = 1.2e1;
const float u_n86_radius = 7e-1;
const float u_n86_opening = 7.5e-1;
const float u_n86_pulse = 2e-1;
const float u_n86_speed = 1e0;
const float u_n86_rotation = 0e0;
const float u_n86_feather = 8e-3;
const float u_n262_radius = 8.403779e-1;
const float u_n262_ratio = 5e0;
const float u_n262_outside = 0e0;
const float u_n262_offset = 1.4413953e0;
const float u_n262_offset_step = 3.339535e-1;
const float u_n262_layers = 4.1744184e0;
const float u_n262_samples = 7.2e1;
const float u_n262_scale_step = 9.2e-1;
const float u_n262_rotation_step = -2.6196513e0;
const float u_n262_width = 4.5377905e-3;
const float u_n262_softness = 3e-3;
const float u_n262_hue = 4e-2;
const float u_n262_hue_step = 1.6e-1;
const float u_n262_fade = 8.8e-1;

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
// Independently designed polar-sector iris mask; no source-shader expressions reused.
vec4 maker_polygon_iris(vec2 p,float sectors,float radius,float opening,float pulse,float speed,float rotation,float feather){
 float count=clamp(floor(sectors+0.5),3.0,32.0);
 float tau=6.283185307179586;
 float wedge=tau/count;
 float angle=atan(p.y,p.x)-rotation;
 float sectorIndex=mod(floor((angle+0.5*wedge)/wedge),count);
 float localAngle=mod(angle+0.5*wedge,wedge)-0.5*wedge;
 float phase=0.5+0.5*sin(u_time*speed);
 float animated=clamp(opening+pulse*(2.0*phase-1.0),0.02,1.0);
 float halfWidth=0.5*wedge*animated;
 float edge=max(feather,0.0001);
 float radial=length(p);
 // A radial taper makes the aperture read as a polygonal shutter rather than a ring of rectangles.
 float taperedWidth=halfWidth*clamp(1.0-0.22*radial/max(radius,0.0001),0.15,1.0);
 float angularDistance=(abs(localAngle)-taperedWidth)*max(radial,0.025);
 float angularMask=1.0-smoothstep(-edge,edge,angularDistance);
 float radialMask=1.0-smoothstep(max(radius-edge,0.0),radius+edge,radial);
 float mask=clamp(angularMask*radialMask,0.0,1.0);
 vec2 sectorUV=vec2(localAngle/max(halfWidth,0.0001)*0.5+0.5,radial/max(radius,0.0001));
 return vec4(mask,sectorUV,sectorIndex);
}
vec2 maker_trochoid_product(vec2 a, vec2 b) {
    return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);
}

vec4 maker_trochoid_accum(vec2 position, vec2 center, float rotation, float radius,
        float ratio, float outside, float offset, float offset_step, float layers,
        float samples, float scale_step, float rotation_step, float width, float softness,
        float hue, float hue_step, float fade) {
    float k = clamp(round(ratio),2.0,8.0);
    int count = int(clamp(round(layers),1.0,6.0));
    int segments = int(clamp(round(samples),32.0,96.0));
    float dt = 6.28318530718/float(segments);
    float sign_roll = outside >= 0.5 ? 1.0 : -1.0;
    float spin = (1.0+sign_roll*k)*dt;
    vec2 orbit_step = vec2(cos(dt),sin(dt));
    vec2 wheel_step = vec2(cos(spin),sin(spin));
    float best_scale = max(radius,0.001);
    vec3 rgb = vec3(0);
    float mask = 0.0;
    float weight = 1.0;
    for (int layer=0; layer<count; ++layer) {
        float a = rotation+float(layer)*rotation_step;
        vec2 p = maker_trochoid_product(position-center,vec2(cos(a),-sin(a)));
        float r = best_scale/k;
        float orbit_radius = best_scale+sign_roll*r;
        float pen_radius = -sign_roll*r*clamp(offset+float(layer)*offset_step,0.0,2.5);
        // The complete curve lies within these radial bounds.
        float bound = width+max(softness,1e-5);
        float radial = length(p);
        float inner = orbit_radius*cos(0.5*dt)-abs(pen_radius)-bound;
        float outer = orbit_radius+abs(pen_radius)+bound;
        if (radial >= inner && radial <= outer) {
            vec2 orbit = vec2(1,0), wheel = vec2(1,0);
            vec2 first = vec2(orbit_radius+pen_radius,0);
            vec2 previous = first;
            float nearest = 1e30;
            for (int s=1; s<=segments; ++s) {
                orbit = maker_trochoid_product(orbit,orbit_step);
                wheel = maker_trochoid_product(wheel,wheel_step);
                vec2 point = s==segments ? first : orbit_radius*orbit+pen_radius*wheel;
                vec2 delta = point-previous;
                float t = clamp(dot(p-previous,delta)/max(dot(delta,delta),1e-12),0.0,1.0);
                vec2 error = p-previous-t*delta;
                nearest = min(nearest,dot(error,error));
                previous = point;
            }
            float stroke = 1.0-smoothstep(width,bound,sqrt(nearest));
            float h = hue+float(layer)*hue_step;
            vec3 tint = clamp(abs(fract(vec3(h)+vec3(0,0.666667,0.333333))*6.0-3.0)-1.0,0.0,1.0);
            rgb += weight*stroke*tint;
            mask = max(mask,stroke);
        }
        best_scale *= clamp(scale_step,0.5,1.2);
        weight *= clamp(fade,0.0,1.0);
    }
    return vec4(rgb,mask);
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
  vec2 v86_p1=maker_polygon_iris(maker_uv,u_n86_sectors,u_n86_radius,u_n86_opening,u_n86_pulse,u_n86_speed,u_n86_rotation,u_n86_feather).yz;
  vec3 v262_p0=maker_trochoid_accum(v86_p1,vec2(0.0),u_time * 0.18,u_n262_radius,u_n262_ratio,u_n262_outside,u_n262_offset,u_n262_offset_step,u_n262_layers,u_n262_samples,u_n262_scale_step,u_n262_rotation_step,u_n262_width,u_n262_softness,u_n262_hue,u_n262_hue_step,u_n262_fade).rgb;
  fragColor=vec4(clamp(v262_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
