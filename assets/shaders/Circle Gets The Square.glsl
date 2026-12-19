#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cassini Oval Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rectangular Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Angular Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":45,"module_id":"screenshaver.geometry.cassini_oval_accumulation_2d","name":"Cassini Oval Accumulation 2D"},{"id":54,"module_id":"screenshaver.coordinates.rectangular_grid_coordinates_2d","name":"Rectangular Grid Coordinates 2D"},{"id":109,"module_id":"screenshaver.coordinates.radially_modulated_angular_warp_2d","name":"Radially Modulated Angular Warp 2D"}],"connections":[{"from":{"node":45,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":54,"id":"local","name":"Local Position","ty":"vec2"},"to":{"node":109,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":109,"id":"warped_position","name":"Warped Position","ty":"vec2"},"to":{"node":45,"id":"center","name":"Center","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n45_focal_radius = 3.6e-1;
const float u_n45_layers = 9e0;
const float u_n45_layer_step = 6.5e-2;
const float u_n45_rotation_step = 6e-2;
const float u_n45_width = 4e-3;
const float u_n45_softness = 3e-3;
const float u_n45_hue = 5.2e-1;
const float u_n45_hue_step = 8.5e-2;
const float u_n45_fade = 9.1e-1;
const float u_n54_cell_width = 1e-1;
const float u_n54_cell_height = 1e-1;
const float u_n54_gap_x = 1e-1;
const float u_n54_gap_y = 1e-1;
const float u_n54_softness = 1e-2;
const float u_n54_offset_x = 0e0;
const float u_n54_offset_y = 0e0;
const float u_n109_amplitude = 3.5e1;
const float u_n109_primary_frequency = 1.8e1;
const float u_n109_secondary_frequency = 5e0;
const float u_n109_primary_speed = 1e0;
const float u_n109_secondary_speed = -2e0;
const float u_n109_reference_radius = 1e0;
const float u_n109_exponent = 1.8e0;
const float u_n109_phase = 0e0;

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
vec4 maker_cassini_accum(vec2 position, vec2 center, float shape, float rotation,
        float focal_radius, float layers, float layer_step, float rotation_step,
        float width, float softness, float hue, float hue_step, float fade) {
    float a = max(focal_radius,0.001);
    vec2 p = (position-center)/a;
    float r2 = dot(p,p);
    float root = r2+1.0;
    vec2 q = vec2(dot(p,vec2(cos(rotation),sin(rotation))),
                  dot(p,vec2(-sin(rotation),cos(rotation))));
    vec2 turn = vec2(cos(rotation_step),sin(rotation_step));
    int n = int(clamp(round(layers),1.0,16.0));
    vec3 color = vec3(0);
    float mask = 0.0;
    float weight = 1.0;
    for (int i=0; i<n; ++i) {
        float b = clamp(shape+(float(i)-0.5*float(n-1))*layer_step,0.12,4.0);
        float b2 = b*b;
        float residual = abs(root*root-4.0*q.x*q.x-b2*b2);
        vec2 gradient = 4.0*q*vec2(r2-1.0,root);
        float slope = max(length(gradient),max(2.0*sqrt(residual),1e-5));
        float distance = a*residual/slope;
        float line = 1.0-smoothstep(width,width+max(softness,1e-5),distance);
        float h = hue+float(i)*hue_step;
        vec3 tint = clamp(abs(fract(vec3(h)+vec3(0,0.666667,0.333333))*6.0-3.0)-1.0,0.0,1.0);
        color += weight*line*tint;
        mask = max(mask,line);
        q = vec2(q.x*turn.x+q.y*turn.y,q.y*turn.x-q.x*turn.y);
        weight *= clamp(fade,0.0,1.0);
    }
    return vec4(color,mask);
}

vec2 maker_rect_grid_size(vec2 s){return max(abs(s),vec2(0.001));}
vec2 maker_rect_grid_index(vec2 p,vec2 s,vec2 o){return floor((p-o)/maker_rect_grid_size(s));}
vec2 maker_rect_grid_center(vec2 p,vec2 s,vec2 o){return o+maker_rect_grid_size(s)*(maker_rect_grid_index(p,s,o)+0.5);}
float maker_rect_grid_axis(float x,float gap,float soft){
 gap=clamp(gap,0.0,1.0); if(gap<=0.0)return 1.0; if(gap>=1.0)return 0.0;
 float margin=0.5*(1.0-gap)-abs(x-0.5);
 float w=min(max(soft,0.0),0.5*(1.0-gap));
 return w<=0.0?step(0.0,margin):smoothstep(0.0,w,margin);
}
float maker_rect_grid_mask(vec2 p,vec2 s,vec2 o,vec2 gap,float soft){
 vec2 q=fract((p-o)/maker_rect_grid_size(s));
 return maker_rect_grid_axis(q.x,gap.x,soft)*maker_rect_grid_axis(q.y,gap.y,soft);
}
struct MakerPolarWarp {vec2 warped_position; vec2 polar_coordinates; float angular_displacement; float radius; float radial_envelope;};
MakerPolarWarp maker_polar_warp(vec2 p,vec2 c,float offset,float amp,float k,float q,float s1,float s2,float ref_r,float exponent,float phase,float tm){
 if(any(isnan(c))||any(isinf(c))) c=vec2(0.0); c=clamp(c,vec2(-1e8),vec2(1e8));
 if(any(isnan(p))||any(isinf(p))) p=c;
 vec2 v=clamp(p-c,vec2(-1e8),vec2(1e8)); float r=length(v);
 float t=tm+offset; if(isnan(t)||isinf(t)) t=0.0; t=clamp(t,-1e8,1e8);
 float env=pow(clamp(1.0-r/max(ref_r,0.001),0.0,1.0),max(exponent,0.1));
 float delta=radians(amp)*env*sin(k*r*sin(q*r+s1*t)+s2*t+radians(phase));
 float a=cos(delta),b=sin(delta); vec2 w=mat2(a,b,-b,a)*v;
 float theta=r>0.0?atan(w.y,w.x):0.0;
 return MakerPolarWarp(c+w,vec2(theta,r),delta,r,env);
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
  vec2 v54_p0=(maker_uv-maker_rect_grid_center(maker_uv,vec2(u_n54_cell_width,u_n54_cell_height),vec2(u_n54_offset_x,u_n54_offset_y)));
  vec2 v109_p0=maker_polar_warp(v54_p0,vec2(0.0),0.0,u_n109_amplitude,u_n109_primary_frequency,u_n109_secondary_frequency,u_n109_primary_speed,u_n109_secondary_speed,u_n109_reference_radius,u_n109_exponent,u_n109_phase,u_time).warped_position;
  vec3 v45_p0=maker_cassini_accum(maker_uv,v109_p0,0.99 + 0.18*sin(u_time*0.48),u_time*0.14,u_n45_focal_radius,u_n45_layers,u_n45_layer_step,u_n45_rotation_step,u_n45_width,u_n45_softness,u_n45_hue,u_n45_hue_step,u_n45_fade).rgb;
  fragColor=vec4(clamp(v45_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
