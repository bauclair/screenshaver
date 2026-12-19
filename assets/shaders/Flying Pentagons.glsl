#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Vortex Vector Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Pursuit Polygon Color Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":19,"module_id":"screenshaver.fields.periodic_vortex_vector_field_2d","name":"Periodic Vortex Vector Field 2D"},{"id":33,"module_id":"screenshaver.geometry.pursuit_polygon_color_accumulation_2d","name":"Pursuit Polygon Color Accumulation 2D"}],"connections":[{"from":{"node":19,"id":"vector","name":"Vector","ty":"vec2"},"to":{"node":33,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":33,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n19_fx = 2e0;
const float u_n19_fy = 2e0;
const float u_n19_sx = 3e-1;
const float u_n19_sy = -2e-1;
const float u_n19_px = 0e0;
const float u_n19_py = 0e0;
const float u_n19_orientation = 0e0;
const float u_n19_rotation = 0e0;
const float u_n19_rotation_speed = 0e0;
const float u_n19_strength = 1e0;
const float u_n19_displacement = 2.5e-1;
const float u_n19_mode = 0e0;
const float u_n33_radius = 6.2e-1;
const float u_n33_sides = 5e0;
const float u_n33_layers = 1.2e1;
const float u_n33_width = 5e-3;
const float u_n33_softness = 3e-3;
const float u_n33_hue = 4e-2;
const float u_n33_hue_step = 1.6e-1;
const float u_n33_fade = 8.8e-1;
const float u_n33_glow = 1.8e-1;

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
struct MakerPVFResult { vec2 v; float magnitude; vec2 direction; float potential; vec2 displaced; };
mat2 maker_pvf_rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
MakerPVFResult maker_pvf_eval(vec2 p,float offset,vec2 phase,float fx,float fy,float sx,float sy,float px,float py,float orientation,float rotation,float rotation_speed,float strength,float displacement,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(offset)||isinf(offset)||isnan(u_time)||isinf(u_time))return MakerPVFResult(vec2(0),0.0,vec2(0),0.0,vec2(0));
 p=clamp(p,vec2(-1e4),vec2(1e4));float t=clamp(u_time+offset,-1e5,1e5);mat2 r=maker_pvf_rot(radians(orientation));vec2 q=transpose(r)*p;vec2 k=vec2(fx,fy);vec2 a=k*q+vec2(sx,sy)*t+radians(vec2(px,py))+clamp(phase,vec2(-1e5),vec2(1e5));vec2 s=sin(a),c=cos(a);vec2 v=vec2(fy*s.x*c.y,-fx*c.x*s.y);float m=length(v);if(mode>=0.5)v=mode<1.5?(m>1e-6?v/m:vec2(0)):v/sqrt(1.0+m*m);v=r*maker_pvf_rot(radians(rotation+rotation_speed*t))*v*strength;m=length(v);return MakerPVFResult(v,m,m>1e-6?v/m:vec2(0),s.x*s.y,p+v*displacement);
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
  vec2 v19_p0=maker_pvf_eval(maker_uv,0.0,vec2(0.0),u_n19_fx,u_n19_fy,u_n19_sx,u_n19_sy,u_n19_px,u_n19_py,u_n19_orientation,u_n19_rotation,u_n19_rotation_speed,u_n19_strength,u_n19_displacement,u_n19_mode).v;
  vec3 v33_p0=maker_pursuit_color_accum(v19_p0,vec2(0.0),u_time * 0.18,0.18,u_n33_radius,u_n33_sides,u_n33_layers,u_n33_width,u_n33_softness,u_n33_hue,u_n33_hue_step,u_n33_fade,u_n33_glow).rgb;
  fragColor=vec4(clamp(v33_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
