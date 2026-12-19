#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Animated Layered Particle Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cubehelix Color Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Concentric Ring Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":11,"module_id":"screenshaver.fields.animated_layered_particle_field","name":"Animated Layered Particle Field"},{"id":34,"module_id":"screenshaver.color.cubehelix_color_palette","name":"Cubehelix Color Palette"},{"id":79,"module_id":"screenshaver.coordinates.concentric_ring_coordinates_2d","name":"Concentric Ring Coordinates 2D"}],"connections":[{"from":{"node":11,"id":"density","name":"Particle Density","ty":"float"},"to":{"node":34,"id":"value","name":"Value","ty":"float"}},{"from":{"node":34,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":79,"id":"ring_anchor","name":"Ring Anchor","ty":"vec2"},"to":{"node":11,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n11_layers = 4e0;
const float u_n11_grid_density = 6e0;
const float u_n11_radius = 2.2e-1;
const float u_n11_softness = 6e-2;
const float u_n11_drift = 2.5e-1;
const float u_n11_sway = 1.5e-1;
const float u_n11_seed = 2e0;
const float u_n11_opacity = 8e-1;
const float u_n34_start = 5e-1;
const float u_n34_rotations = -1.5e0;
const float u_n34_hue_strength = 1e0;
const float u_n34_gamma = 1e0;
const float u_n79_spacing = 1e-1;
const float u_n79_first_radius = 0e0;
const float u_n79_selection = 0e0;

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
float maker_layer_hash(vec2 p){vec2 q=fract(p*vec2(0.1031,0.11369));q+=dot(q,q.yx+vec2(19.19));return fract((q.x+q.y)*q.x);}float maker_layer_particles(vec2 uv,float layers,float gridDensity,float radius,float softness,float drift,float sway,float seed,float opacity){float result=0.0;for(int layer=0;layer<8;++layer){if(float(layer)>=clamp(floor(layers+0.5),1.0,8.0))break;float depth=float(layer)+1.0;float scale=max(gridDensity,0.1)*(0.55+depth*0.3);vec2 p=uv*scale; p.y+=u_time*drift/(0.5+depth*0.4);p.x+=sin(u_time*0.37+depth*2.1)*sway;vec2 cell=floor(p);vec2 local=fract(p);float h=maker_layer_hash(cell+vec2(seed+depth*13.0));vec2 center=vec2(0.2+0.6*h,0.2+0.6*maker_layer_hash(cell.yx+vec2(seed+depth*17.0)));float d=length(local-center);float r=clamp(radius,0.02,0.48)*(0.65+0.35*h)/(0.7+0.15*depth);float edge=max(softness,0.0001);float disc=1.0-smoothstep(r,r+edge,d);float visible=step(0.25,maker_layer_hash(cell+vec2(seed+depth*23.0)));result+=disc*visible/(0.65+depth*0.4);}return clamp(result*clamp(opacity,0.0,1.0),0.0,1.0);}
struct MakerAE_cubehelix_color_palette {vec3 color;};
MakerAE_cubehelix_color_palette maker_ae_cubehelix_color_palette(float value,float start,float rotations,float hue_strength,float gamma){float t=pow(clamp(value,0.,1.),gamma),a=hue_strength*t*(1.-t)*.5,h=6.2831853*(start/3.+rotations*clamp(value,0.,1.));return MakerAE_cubehelix_color_palette(clamp(vec3(t)+a*(vec3(-.14861,-.29227,1.97294)*cos(h)+vec3(1.78277,-.90649,0)*sin(h)),0.,1.));
}
struct MakerConcentricRing {float index;float radius;float offset;float normalized;vec2 anchor;float angle;};
MakerConcentricRing maker_concentric_ring(vec2 p,vec2 c,float spacing,float multiplier,float first,float mode){
 float s=clamp(spacing*max(multiplier,0.0),0.0001,10000.0);vec2 q=p-c;float r=length(q),u=(r-first)/s;
 float n=max(0.0,mode<0.5?floor(u+0.5):mode<1.5?floor(u):ceil(u));float rn=first+n*s,d=r-rn;
 vec2 dir=r>1e-8?q/r:vec2(1.0,0.0);float a=dir.x==0.0?sign(dir.y)*1.5707963267948966:atan(dir.y,dir.x);
 return MakerConcentricRing(n,rn,d,d/s,c+rn*dir,a);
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
  vec2 v79_p4=maker_concentric_ring(maker_uv,vec2(0.0),u_n79_spacing,1.0,u_n79_first_radius,u_n79_selection).anchor;
  float v11_p0=maker_layer_particles(v79_p4,u_n11_layers,u_n11_grid_density,u_n11_radius,u_n11_softness,u_n11_drift,u_n11_sway,u_n11_seed,u_n11_opacity);
  vec3 v34_p0=maker_ae_cubehelix_color_palette(v11_p0,u_n34_start,u_n34_rotations,u_n34_hue_strength,u_n34_gamma).color;
  fragColor=vec4(clamp(v34_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
