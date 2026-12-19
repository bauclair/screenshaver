#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * RGB Intensity-to-Alpha Decomposition — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Pursuit Polygon Color Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Animated Polygon Sector Mask — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":8,"module_id":"screenshaver.compositing.rgb_intensity_to_alpha_decomposition","name":"RGB Intensity-to-Alpha Decomposition"},{"id":38,"module_id":"screenshaver.geometry.pursuit_polygon_color_accumulation_2d","name":"Pursuit Polygon Color Accumulation 2D"},{"id":56,"module_id":"screenshaver.geometry.animated_polygon_sector_mask","name":"Animated Polygon Sector Mask"}],"connections":[{"from":{"node":8,"id":"foreground_color","name":"Foreground Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":38,"id":"color","name":"Color","ty":"vec3"},"to":{"node":8,"id":"input_color","name":"Input Color","ty":"vec3"}},{"from":{"node":56,"id":"sector_uv","name":"Sector Coordinates","ty":"vec2"},"to":{"node":38,"id":"center","name":"Center","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n8_intensity_metric = 0e0;
const float u_n8_alpha_scale = 1e0;
const float u_n8_minimum_intensity = 1e-5;
const float u_n8_hdr_handling = 0e0;
const float u_n8_alpha_limit = 1e0;
const float u_n38_radius = 6.2e-1;
const float u_n38_sides = 5e0;
const float u_n38_layers = 1.2e1;
const float u_n38_width = 5e-3;
const float u_n38_softness = 3e-3;
const float u_n38_hue = 4e-2;
const float u_n38_hue_step = 1.6e-1;
const float u_n38_fade = 8.8e-1;
const float u_n38_glow = 1.8e-1;
const float u_n56_sectors = 1.2e1;
const float u_n56_radius = 7e-1;
const float u_n56_opening = 7.5e-1;
const float u_n56_pulse = 2e-1;
const float u_n56_speed = 1e0;
const float u_n56_rotation = 0e0;
const float u_n56_feather = 8e-3;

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
struct MakerB336RgbIntensityToAlphaDecomposition {vec3 foreground_color;float alpha;vec3 premultiplied_color;float source_intensity;};
MakerB336RgbIntensityToAlphaDecomposition maker_b336_rgb_intensity_to_alpha_decomposition(vec3 input_color,float alpha_multiplier,float intensity_metric,float alpha_scale,float minimum_intensity,float hdr_handling,float alpha_limit,float tm){
vec3 c=max(input_color,vec3(0.));if(hdr_handling>.5)c=min(c,vec3(1.));float m=intensity_metric<.5?max(c.r,max(c.g,c.b)):(intensity_metric<1.5?dot(c,vec3(.2126,.7152,.0722)):dot(c,vec3(1./3.)));float a=clamp(m*alpha_scale*max(alpha_multiplier,0.),0.,alpha_limit);if(m<=minimum_intensity||a<=1e-8)return MakerB336RgbIntensityToAlphaDecomposition(vec3(0.),0.,vec3(0.),m);vec3 fg=c/a;if(hdr_handling>.5)fg=clamp(fg,0.,1.);return MakerB336RgbIntensityToAlphaDecomposition(fg,a,fg*a,m);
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
    for (int layer=0; layer<count; ++layer) {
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
  vec2 v56_p1=maker_polygon_iris(maker_uv,u_n56_sectors,u_n56_radius,u_n56_opening,u_n56_pulse,u_n56_speed,u_n56_rotation,u_n56_feather).yz;
  vec3 v38_p0=maker_pursuit_color_accum(maker_uv,v56_p1,u_time * 0.18,0.18,u_n38_radius,u_n38_sides,u_n38_layers,u_n38_width,u_n38_softness,u_n38_hue,u_n38_hue_step,u_n38_fade,u_n38_glow).rgb;
  vec3 v8_p0=maker_b336_rgb_intensity_to_alpha_decomposition(v38_p0,1.0,u_n8_intensity_metric,u_n8_alpha_scale,u_n8_minimum_intensity,u_n8_hdr_handling,u_n8_alpha_limit,u_time).foreground_color;
  fragColor=vec4(clamp(v8_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
