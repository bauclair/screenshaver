#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Randomized Cell Transform 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Surface Shading 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n67_jitter_x = 1.5e-1;
const float u_n67_jitter_y = 1.5e-1;
const float u_n67_rotation_range = 1.8e2;
const float u_n67_rotation_offset = 0e0;
const float u_n67_rotation_speed = 9e1;
const float u_n67_speed_variation = 0e0;
const float u_n67_seed = 1e0;
const float u_n67_translation_mode = 0e0;
const float u_n67_motion_frequency = 5e-1;
const float u_n67_frequency_variation = 5e-1;
const float u_n67_axis_phase_mode = 0e0;
const float u_n67_motion_amplitude_multiplier = 1e0;
const float u_n199_radius = 5e-1;
const float u_n199_edge_softness = 2.5e-2;
const float u_n199_ambient = 2.2e-1;
const float u_n199_diffuse = 8e-1;
const vec3 u_n199_base_color = vec3(6.00187e-1,6.5489954e-1,3.6998945e-1);
const vec3 u_n199_highlight_color = vec3(4.4697627e-1,7.700841e-2,1.9234487e-1);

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
uint maker_rct_hash(uint x){x^=x>>16u;x*=0x7feb352du;x^=x>>15u;x*=0x846ca68bu;return x^(x>>16u);}
float maker_rct_unit(uint x){return float(maker_rct_hash(x)>>8u)/16777216.0;}
vec4 maker_rct_samples(vec2 cell,float seed){
 ivec2 i=ivec2(floor(clamp(cell,vec2(-1000000000.0),vec2(1000000000.0))));
 uint h=maker_rct_hash(uint(i.x)^maker_rct_hash(uint(i.y)^0x9e3779b9u)^maker_rct_hash(uint(floor(clamp(seed,0.0,1000.0)+0.5))));
 return vec4(maker_rct_unit(h^0x243f6a88u),maker_rct_unit(h^0x85a308d3u),maker_rct_unit(h^0x13198a2eu),maker_rct_unit(h^0x03707344u));
}
float maker_rct_angle(vec4 r,float t,float range_deg,float offset_deg,float speed_deg,float variation){
 return radians(offset_deg+(2.0*r.z-1.0)*range_deg+t*speed_deg*(1.0+(2.0*r.w-1.0)*clamp(variation,0.0,1.0)));
}
vec2 maker_rct_inverse(vec2 p,vec2 d,float a){vec2 q=p-d;float c=cos(a),s=sin(a);return vec2(c*q.x+s*q.y,-s*q.x+c*q.y);}
vec2 maker_rct_translation(vec2 cell,float seed,float t,vec2 jitter,float mode,float freq,float variation,float phaseMode,float amp){
 vec4 r=maker_rct_samples(cell,seed);vec2 base=(r.xy*2.0-1.0)*jitter;
 if(mode<0.5)return base;
 vec4 q=maker_rct_samples(cell+vec2(17.0,31.0),seed);
 vec2 phase=q.xy;if(phaseMode>=0.5)phase.y=phase.x;
 vec2 f=freq*(1.0+(2.0*q.zw-1.0)*clamp(variation,0.0,1.0));
 vec2 motion=jitter*amp*sin(6.28318530718*(f*t+phase));
 return mode<1.5?motion:base+motion;
}
vec4 maker_sphere_disc_shade(vec2 p,vec2 center,vec3 light,float radius,float softness,float ambient,float diffuse,vec3 baseColor,vec3 highlightColor){float r=max(radius,0.0001);vec2 q=(p-center)/r;float rr=dot(q,q);float mask=1.0-smoothstep(1.0,1.0+max(softness,0.0001)/r,length(q));vec3 n=normalize(vec3(q,sqrt(max(1.0-rr,0.0))));vec3 l=normalize(light+vec3(0.00001));float d=max(dot(n,l),0.0);float amount=clamp(ambient+diffuse*d,0.0,1.0);return vec4(mix(baseColor,highlightColor,amount),mask);}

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
  vec2 v67_p0=(maker_rct_inverse(maker_uv,maker_rct_translation(vec2(0.0),u_n67_seed,u_time,vec2(u_n67_jitter_x,u_n67_jitter_y),u_n67_translation_mode,u_n67_motion_frequency,u_n67_frequency_variation,u_n67_axis_phase_mode,u_n67_motion_amplitude_multiplier),(maker_rct_angle(maker_rct_samples(vec2(0.0),u_n67_seed),u_time,u_n67_rotation_range,u_n67_rotation_offset,u_n67_rotation_speed,u_n67_speed_variation)+0.0))/clamp(1.0,0.001,100.0));
  vec3 v199_p0=maker_sphere_disc_shade(v67_p0,vec2(0.0),vec3(-0.4,0.6,1.0),u_n199_radius,u_n199_edge_softness,u_n199_ambient,u_n199_diffuse,u_n199_base_color,u_n199_highlight_color).rgb;
  fragColor=vec4(clamp(v199_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
