#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Smooth HSV Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Sinusoidal Wave Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Animated Layered Particle Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n200_iterations = 7e0;
const float u_n200_frequency = 2.5e0;
const float u_n200_amplitude = 1.2e-1;
const float u_n200_speed = 5e-1;
const float u_n200_phase_offset = 6.5e-1;
const float u_n217_layers = 4e0;
const float u_n217_grid_density = 6e0;
const float u_n217_radius = 2.2e-1;
const float u_n217_softness = 6e-2;
const float u_n217_drift = 2.5e-1;
const float u_n217_sway = 1.5e-1;
const float u_n217_seed = 2e0;
const float u_n217_opacity = 8e-1;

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
vec3 maker_smooth_hsv_color(float hue,float saturation,float value){
    float h=fract(hue)*6.0;
    vec3 phase=mod(vec3(h,h+4.0,h+2.0),6.0);
    vec3 rgb=clamp(2.0-abs(phase-3.0),0.0,1.0);
    rgb=rgb*rgb*(3.0-2.0*rgb);
    return clamp(value,0.0,1.0)*mix(vec3(1.0),rgb,clamp(saturation,0.0,1.0));
}
vec2 maker_iterative_sinusoidal_wave_fold(vec2 p,float time,float iterations,float frequency,float amplitude,float speed,float phase_offset){vec2 q=p;int count=clamp(int(floor(iterations+0.5)),1,8);float t=time*speed;for(int j=0;j<8;j++){if(j>=count)break;float layer=float(j)+1.0;float fx=frequency*(1.0+0.38*layer);float fy=frequency*(1.0+0.27*layer);float wave=sin(q.x*fx+t+layer*phase_offset)*cos(q.y*fy-t*0.7+layer*0.43);q.y+=amplitude*wave/(1.0+0.24*layer);}return q;}
float maker_layer_hash(vec2 p){vec2 q=fract(p*vec2(0.1031,0.11369));q+=dot(q,q.yx+vec2(19.19));return fract((q.x+q.y)*q.x);}float maker_layer_particles(vec2 uv,float layers,float gridDensity,float radius,float softness,float drift,float sway,float seed,float opacity){float result=0.0;for(int layer=0;layer<8;++layer){if(float(layer)>=clamp(floor(layers+0.5),1.0,8.0))break;float depth=float(layer)+1.0;float scale=max(gridDensity,0.1)*(0.55+depth*0.3);vec2 p=uv*scale; p.y+=u_time*drift/(0.5+depth*0.4);p.x+=sin(u_time*0.37+depth*2.1)*sway;vec2 cell=floor(p);vec2 local=fract(p);float h=maker_layer_hash(cell+vec2(seed+depth*13.0));vec2 center=vec2(0.2+0.6*h,0.2+0.6*maker_layer_hash(cell.yx+vec2(seed+depth*17.0)));float d=length(local-center);float r=clamp(radius,0.02,0.48)*(0.65+0.35*h)/(0.7+0.15*depth);float edge=max(softness,0.0001);float disc=1.0-smoothstep(r,r+edge,d);float visible=step(0.25,maker_layer_hash(cell+vec2(seed+depth*23.0)));result+=disc*visible/(0.65+depth*0.4);}return clamp(result*clamp(opacity,0.0,1.0),0.0,1.0);}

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
  vec2 v200_p0=maker_iterative_sinusoidal_wave_fold(maker_uv,u_time,u_n200_iterations,u_n200_frequency,u_n200_amplitude,u_n200_speed,u_n200_phase_offset);
  float v217_p0=maker_layer_particles(v200_p0,u_n217_layers,u_n217_grid_density,u_n217_radius,u_n217_softness,u_n217_drift,u_n217_sway,u_n217_seed,u_n217_opacity);
  vec3 v182_p0=maker_smooth_hsv_color(maker_uv.x,1.0,v217_p0);
  fragColor=vec4(clamp(v182_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
