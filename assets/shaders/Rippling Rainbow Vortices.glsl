#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Toroidal Helical Coordinate Warp 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Alternating 3D Cell Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Flow Advected Ink 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":3,"module_id":"screenshaver.coordinates.toroidal_helical_coordinate_warp_3d","name":"Toroidal Helical Coordinate Warp 3D"},{"id":38,"module_id":"screenshaver.color.alternating_3d_cell_color","name":"Alternating 3D Cell Color"},{"id":49,"module_id":"screenshaver.fields.flow_advected_ink_2d","name":"Flow Advected Ink 2D"},{"id":103,"module_id":"screenshaver.geometry.height_field_normal_2d","name":"Height Field Normal 2D"}],"connections":[{"from":{"node":3,"id":"warped_position","name":"Warped Position","ty":"vec3"},"to":{"node":38,"id":"color_a","name":"Color A","ty":"vec3"}},{"from":{"node":38,"id":"color","name":"Cell Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":49,"id":"callable_field","name":"Field 2D","ty":"field2d"},"to":{"node":103,"id":"field","name":"Height Field 2D","ty":"field2d"},"callable_output_id":"density"},{"from":{"node":103,"id":"normal","name":"Normal","ty":"vec3"},"to":{"node":38,"id":"position","name":"Position","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n3_major_radius = 1e0;
const float u_n3_helical_twist_count = 2e0;
const float u_n3_twist_phase = 0e0;
const float u_n3_twist_animation_speed = 5e-1;
const float u_n3_major_angular_flow_speed = 2e-1;
const float u_n3_cross_section_scale = 1e0;
const float u_n3_radial_pulse_amplitude = 0e0;
const float u_n3_radial_pulse_frequency = 1e0;
const float u_n3_radial_pulse_speed = 5e-1;
const float u_n3_warp_strength = 1e0;
const float u_n3_toroidal_axis = 0e0;
const float u_n38_cell_size = 1e0;
const float u_n38_offset_x = 0e0;
const float u_n38_offset_y = 0e0;
const float u_n38_offset_z = 0e0;
const float u_n49_speed = 1e0;
const float u_n49_swirl = 8e-1;
const float u_n49_retention = 9.85e-1;
const float u_n49_width = 2.4e-2;
const float u_n49_phase = 0e0;
const vec3 u_n49_pigment_a = vec3(8.982836e-1,1.3730475e-1,5.050341e-1);
const vec3 u_n49_pigment_b = vec3(2.4287511e-1,2.50755e-1,2.2762157e-1);
const float u_n103_epsilon = 5e-3;
const float u_n103_strength = 1e0;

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
struct MakerB362ToroidalHelicalCoordinateWarp3D {vec3 warped_position;vec2 cross_section_coordinates;vec2 twisted_cross_section;float major_angle;float minor_angle;float tube_radial_distance;float helical_phase;vec3 displacement;};
MakerB362ToroidalHelicalCoordinateWarp3D maker_b362_toroidal_helical_coordinate_warp_3d(vec3 position,vec3 center,float time_offset,float strength_multiplier,float major_radius,float helical_twist_count,float twist_phase,float twist_animation_speed,float major_angular_flow_speed,float cross_section_scale,float radial_pulse_amplitude,float radial_pulse_frequency,float radial_pulse_speed,float warp_strength,float toroidal_axis,float tm){
vec3 p=position-center;if(toroidal_axis>.5)p=toroidal_axis<1.5?p.yzx:p.zxy;float r=length(p.xy),a=r>1e-8?atan(p.y,p.x):0.,t=tm+time_offset;vec2 q=vec2(r-major_radius,p.z);float b=length(q)>1e-8?atan(q.y,q.x):0.,phase=round(helical_twist_count)*a+radians(twist_phase)+t*twist_animation_speed;vec2 v=mat2(cos(phase),sin(phase),-sin(phase),cos(phase))*q*cross_section_scale*(1.+radial_pulse_amplitude*sin(round(radial_pulse_frequency)*a+t*radial_pulse_speed));float ang=a+t*major_angular_flow_speed;vec3 outp=vec3((major_radius+v.x)*vec2(cos(ang),sin(ang)),v.y);if(toroidal_axis>.5)outp=toroidal_axis<1.5?outp.zxy:outp.yzx;vec3 d=(outp+center-position)*clamp(warp_strength*strength_multiplier,0.,1.);return MakerB362ToroidalHelicalCoordinateWarp3D(position+d,q,v,a,b,length(q),phase,d);
}
float maker_cell_parity(vec3 position,float cellSize,vec3 cellOffset){
 vec3 cell=floor(position/max(abs(cellSize),0.0001))+floor(cellOffset);
 float p=mod(mod(cell.x,2.0)+mod(cell.y,2.0)+mod(cell.z,2.0),2.0);
 return p;
}
vec2 maker_ink_sample(sampler2D state, vec2 p) {
    ivec2 size = clamp(textureSize(state, 0), ivec2(1), ivec2(256));
    vec2 uv = p * vec2(u_resolution.y / max(u_resolution.x, 1.0), 1.0) + 0.5;
    vec2 grid = clamp(uv * vec2(size) - 0.5, vec2(0.0), vec2(size - 1));
    ivec2 a = ivec2(grid);
    ivec2 b = min(a + 1, size - 1);
    vec2 f = fract(grid);
    return mix(mix(texelFetch(state, a, 0).rg, texelFetch(state, ivec2(b.x,a.y), 0).rg, f.x),
               mix(texelFetch(state, ivec2(a.x,b.y), 0).rg, texelFetch(state, b, 0).rg, f.x), f.y);
}
vec3 maker_ink_color(vec2 ink, vec3 a, vec3 b) {
    return vec3(0.014, 0.019, 0.037) + (1.0 - exp(-2.3 * (ink.x * a + ink.y * b)));
}
float maker_callable_49_0(vec3 maker_position);
float maker_field2d_49_2(vec2 p);
float maker_callable_49_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return clamp(length(maker_ink_sample(iChannel0, (maker_position).xy)), 0.0, 1.0);}
float maker_field2d_49_2(vec2 p){return maker_callable_49_0(vec3(p,0.0));}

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
  vec3 v103_p0=normalize(vec3(-u_n103_strength*(maker_field2d_49_2(maker_uv+vec2(u_n103_epsilon,0.0))-maker_field2d_49_2(maker_uv-vec2(u_n103_epsilon,0.0)))/(2.0*max(u_n103_epsilon,0.00001)),-u_n103_strength*(maker_field2d_49_2(maker_uv+vec2(0.0,u_n103_epsilon))-maker_field2d_49_2(maker_uv-vec2(0.0,u_n103_epsilon)))/(2.0*max(u_n103_epsilon,0.00001)),1.0));
  vec3 v3_p0=maker_b362_toroidal_helical_coordinate_warp_3d(vec3(maker_uv,0.0),vec3(0.0),0.0,1.0,u_n3_major_radius,u_n3_helical_twist_count,u_n3_twist_phase,u_n3_twist_animation_speed,u_n3_major_angular_flow_speed,u_n3_cross_section_scale,u_n3_radial_pulse_amplitude,u_n3_radial_pulse_frequency,u_n3_radial_pulse_speed,u_n3_warp_strength,u_n3_toroidal_axis,u_time).warped_position;
  vec3 v38_p0=mix(v3_p0,vec3(0.95,0.78,0.35),maker_cell_parity(v103_p0,u_n38_cell_size,vec3(u_n38_offset_x,u_n38_offset_y,u_n38_offset_z)));
  fragColor=vec4(clamp(v38_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[{"buffer":0,"previous":true},null,null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float INK_SPEED=1e0, INK_SWIRL=8e-1, INK_RETENTION=9.85e-1, INK_WIDTH=2.4e-2, INK_PHASE=0e0;\n// Two pigments transported by a periodic, divergence-free flow.\nvec2 inkVelocity(vec2 p, float time) {\n    vec2 q = 6.2831853 * p;\n    float a = q.x + 0.7 * sin(time * 0.43);\n    float b = q.y - time * 0.29;\n    float c = 2.0 * q.x + q.y + time * 0.31;\n    return vec2(sin(a) * cos(b), -cos(a) * sin(b))\n         + INK_SWIRL * 0.32 * vec2(cos(c), -2.0 * cos(c));\n}\n\nvec2 inkRead(vec2 p, ivec2 size) {\n    vec2 cell = fract(p) * vec2(size) - 0.5;\n    ivec2 a = (ivec2(floor(cell)) + size) % size;\n    ivec2 b = (a + 1) % size;\n    vec2 f = fract(cell);\n    return mix(mix(texelFetch(iChannel0, a, 0).rg,\n                   texelFetch(iChannel0, ivec2(b.x, a.y), 0).rg, f.x),\n               mix(texelFetch(iChannel0, ivec2(a.x, b.y), 0).rg,\n                   texelFetch(iChannel0, b, 0).rg, f.x), f.y);\n}\n\nfloat inkEmitter(vec2 p, vec2 center, float angle, float width) {\n    vec2 d = fract(p - center + 0.5) - 0.5;\n    vec2 axis = vec2(cos(angle), sin(angle));\n    vec2 q = vec2(dot(d, axis) * 0.45, dot(d, vec2(-axis.y, axis.x)));\n    return exp(-dot(q, q) / (width * width));\n}\n\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(256));\n    color = vec4(0.0, 0.0, 0.0, 1.0);\n    if (any(greaterThanEqual(ivec2(pixel), size))) return;\n\n    vec2 p = pixel / vec2(size);\n    float dt = makerFeedbackStep();\n    float time = makerFeedbackTime(30.0, 65536.0);\n    float phase = (time + INK_PHASE) * 0.8;\n    vec2 first = vec2(0.5) + 0.23 * vec2(cos(phase), sin(phase * 1.3));\n    vec2 second = vec2(0.5) - 0.24 * vec2(sin(phase * 0.8), cos(phase));\n    vec2 pigment = vec2(inkEmitter(p, first, phase, INK_WIDTH),\n                        inkEmitter(p, second, -phase, INK_WIDTH));\n    if (iFrame == 0) {\n        color.rg = 0.75 * pigment;\n        return;\n    }\n\n    float stepSize = INK_SPEED * 0.012 * dt;\n    vec2 midpoint = p - 0.5 * stepSize * inkVelocity(p, time + INK_PHASE);\n    vec2 departure = p - stepSize * inkVelocity(midpoint, time + INK_PHASE);\n    color.rg = clamp(pow(INK_RETENTION, dt) * inkRead(departure, size) + 0.14 * dt * pigment, 0.0, 1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"}],"image":[{"buffer":0},null,null,null]}
