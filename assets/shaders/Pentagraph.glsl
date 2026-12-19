#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radial Normalization Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Pursuit Polygon Color Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n175_depth = 1.2e0;
const float u_n175_radius = 1e0;
const float u_n175_blend = 1e0;
const float u_n175_restriction_mode = 0e0;
const float u_n175_radial_offset = 0e0;
const float u_n446_radius = 6.2e-1;
const float u_n446_sides = 5e0;
const float u_n446_layers = 2.4e1;
const float u_n446_width = 2.435484e-3;
const float u_n446_softness = 3.8580645e-3;
const float u_n446_hue = 4e-2;
const float u_n446_hue_step = 1.6e-1;
const float u_n446_fade = 9.445161e-1;
const float u_n446_glow = 1e0;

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
struct MakerRNW { vec2 warped; float original_radius; float warped_radius; float factor; };
MakerRNW maker_rnw_eval(vec2 pos,vec2 center,float dm,float depth,float radius,float blend,float mode,float offset){
 if(any(isnan(pos))||any(isinf(pos))||any(isnan(center))||any(isinf(center))||isnan(dm)||isinf(dm))return MakerRNW(vec2(0.0),0.0,0.0,0.0);
 center=clamp(center,vec2(-1e6),vec2(1e6));
 vec2 q=clamp(pos,vec2(-1e6),vec2(1e6))-center;
 float h=depth*clamp(dm,0.0001,100.0), r=length(q);
 float factor=mix(1.0,radius/sqrt(dot(q,q)+h*h),blend);
 vec2 w=q*factor;
 if(mode>.5){float target=mode<1.5?min(r,radius):mode<2.5?max(r,radius):mode<3.5?radius:clamp(r+offset,0.,radius);float outR=mix(r,target,blend);w=(r>1e-8?q/r:vec2(1.,0.))*outR;factor=r>1e-8?outR/r:0.;}
 return MakerRNW(center+w,r,length(w),factor);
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
  vec2 v175_p0=maker_rnw_eval(maker_uv,vec2(0.0),1.0,u_n175_depth,u_n175_radius,u_n175_blend,u_n175_restriction_mode,u_n175_radial_offset).warped;
  vec3 v446_p0=maker_pursuit_color_accum(v175_p0,vec2(0.0),u_time * 0.18,0.18,u_n446_radius,u_n446_sides,u_n446_layers,u_n446_width,u_n446_softness,u_n446_hue,u_n446_hue_step,u_n446_fade,u_n446_glow).rgb;
  fragColor=vec4(clamp(v446_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
