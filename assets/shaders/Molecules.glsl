#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Parametric Harmonic RGB Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Independent Floating Particle Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":63,"module_id":"screenshaver.color.parametric_harmonic_rgb_palette","name":"Parametric Harmonic RGB Palette"},{"id":87,"module_id":"screenshaver.fields.independent_floating_particle_field_2d","name":"Independent Floating Particle Field 2D"}],"connections":[{"from":{"node":63,"id":"raw","name":"Raw Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":87,"id":"combined","name":"Combined Intensity","ty":"float"},"to":{"node":63,"id":"index","name":"Palette Index","ty":"float"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n63_red_bias = 5e-1;
const float u_n63_green_bias = 5e-1;
const float u_n63_blue_bias = 5e-1;
const float u_n63_red_amplitude = 5e-1;
const float u_n63_green_amplitude = 5e-1;
const float u_n63_blue_amplitude = 5e-1;
const float u_n63_red_frequency = 1e0;
const float u_n63_green_frequency = 1e0;
const float u_n63_blue_frequency = 1e0;
const float u_n63_red_phase = 0e0;
const float u_n63_green_phase = 1.2e2;
const float u_n63_blue_phase = 2.4e2;
const float u_n63_speed = 0e0;
const float u_n63_wave = 0e0;
const float u_n63_mode = 0e0;
const float u_n87_count = 2.3660446e2;
const float u_n87_extent_x = 7.9214483e-1;
const float u_n87_extent_y = 8.3454037e-1;
const float u_n87_radius_min = 3.7799444e-2;
const float u_n87_radius_max = 3.6119778e-2;
const float u_n87_speed = -1.6601668e-1;
const float u_n87_variation = 5.947075e-1;
const float u_n87_sway = 6.785515e-2;
const float u_n87_frequency = 6.935933e-1;
const float u_n87_softness = 2.5e-1;
const float u_n87_glow = 5e-1;
const float u_n87_falloff = 2e0;
const float u_n87_seed = 1e0;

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
struct MakerB296ParametricHarmonicRgbPalette {vec3 color;vec3 raw;float luminance;};
MakerB296ParametricHarmonicRgbPalette maker_b296_parametric_harmonic_rgb_palette(float index,float time_offset,float frequency_multiplier,float red_bias,float green_bias,float blue_bias,float red_amplitude,float green_amplitude,float blue_amplitude,float red_frequency,float green_frequency,float blue_frequency,float red_phase,float green_phase,float blue_phase,float speed,float wave,float mode){
if((isnan(index)||isinf(index))||(isnan(time_offset)||isinf(time_offset))||(isnan(frequency_multiplier)||isinf(frequency_multiplier))||(isnan(red_bias)||isinf(red_bias))||(isnan(green_bias)||isinf(green_bias))||(isnan(blue_bias)||isinf(blue_bias))||(isnan(red_amplitude)||isinf(red_amplitude))||(isnan(green_amplitude)||isinf(green_amplitude))||(isnan(blue_amplitude)||isinf(blue_amplitude))||(isnan(red_frequency)||isinf(red_frequency))||(isnan(green_frequency)||isinf(green_frequency))||(isnan(blue_frequency)||isinf(blue_frequency))||(isnan(red_phase)||isinf(red_phase))||(isnan(green_phase)||isinf(green_phase))||(isnan(blue_phase)||isinf(blue_phase))||(isnan(speed)||isinf(speed))||(isnan(wave)||isinf(wave))||(isnan(mode)||isinf(mode)))return MakerB296ParametricHarmonicRgbPalette(vec3(0.0),vec3(0.0),0.0);
float t=clamp(index,-1e5,1e5)+clamp(time_offset,-1e6,1e6)*speed;vec3 a=vec3(red_bias,green_bias,blue_bias),b=vec3(red_amplitude,green_amplitude,blue_amplitude),f=vec3(red_frequency,green_frequency,blue_frequency),ph=vec3(red_phase,green_phase,blue_phase)/360.;vec3 angle=6.283185307*fract(f*t*clamp(frequency_multiplier,-32.,32.)+ph);vec3 raw=a+b*(wave<.5?cos(angle):sin(angle));vec3 color=mode<.5?clamp(raw,0.,1.):(mode<1.5?max(raw,0.):raw);return MakerB296ParametricHarmonicRgbPalette(color,raw,dot(color,vec3(.2126,.7152,.0722)));
}
uint maker_ifp_hash(uint x){x ^= x >> 16u; x *= 0x7feb352du; x ^= x >> 15u; x *= 0x846ca68bu; return x ^ (x >> 16u);}
float maker_ifp_random(uint x){return float(maker_ifp_hash(x)>>8u)*(1.0/16777216.0);}
vec2 maker_ifp_evaluate(vec2 p,float t,float count,float ex,float ey,float rmin,float rmax,float speed,float variation,float sway,float frequency,float softness,float glow,float falloff,float seed,int mode){
 vec2 halfExtent=max(vec2(ex,ey),vec2(0.1)); vec2 span=2.0*halfExtent;
 float lo=max(min(rmin,rmax),0.001), hi=max(max(rmin,rmax),lo);
 int n=int(clamp(floor(count+0.5),1.0,256.0)); uint s=uint(clamp(floor(seed+0.5),0.0,1000.0));
 vec2 total=vec2(0.0);
 for(int i=0;i<256;++i){if(i>=n)break;
  uint k=uint(i)*8u+s*2048u;
  float v=speed*(1.0+clamp(variation,0.0,1.0)*(2.0*maker_ifp_random(k+2u)-1.0));
  float phase=6.28318530718*maker_ifp_random(k+3u);
  vec2 center=vec2(maker_ifp_random(k),maker_ifp_random(k+1u))*span-halfExtent;
  center.y+=t*v;
  center.x+=sway*sin(6.28318530718*frequency*t+phase);
  vec2 delta=mod(p-center+halfExtent,span)-halfExtent;
  float r=mix(lo,hi,maker_ifp_random(k+4u)); float q=dot(delta,delta)/(r*r);
  if(mode!=1 && q<1.0){float inner=1.0-clamp(softness,0.01,1.0);total.x+=1.0-smoothstep(inner,1.0,sqrt(q));}
  if(mode!=0 && glow>0.0){float denom=abs(falloff-2.0)<0.0001?q:pow(max(q,0.0),0.5*clamp(falloff,0.5,8.0));total.y+=glow/(1.0+denom);}
 }return total;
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
  float v87_p2=dot(maker_ifp_evaluate(maker_uv,u_time,u_n87_count,u_n87_extent_x,u_n87_extent_y,u_n87_radius_min,u_n87_radius_max,u_n87_speed,u_n87_variation,u_n87_sway,u_n87_frequency,u_n87_softness,u_n87_glow,u_n87_falloff,u_n87_seed,2),vec2(1.0));
  vec3 v63_p1=maker_b296_parametric_harmonic_rgb_palette(v87_p2,u_time,1.0,u_n63_red_bias,u_n63_green_bias,u_n63_blue_bias,u_n63_red_amplitude,u_n63_green_amplitude,u_n63_blue_amplitude,u_n63_red_frequency,u_n63_green_frequency,u_n63_blue_frequency,u_n63_red_phase,u_n63_green_phase,u_n63_blue_phase,u_n63_speed,u_n63_wave,u_n63_mode).raw;
  fragColor=vec4(clamp(v63_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
