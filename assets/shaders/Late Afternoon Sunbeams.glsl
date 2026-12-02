#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cosine Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Staggered Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Radial Ray Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n172_frequency = 1e0;
const vec3 u_n172_color = vec3(5.6116545e-1,3.6541316e-1,1.1755652e-1);
const vec3 u_n172_color_2 = vec3(8.558468e-1,8.5198873e-1,2.986779e-1);
const vec3 u_n172_color_3 = vec3(3.336568e-1,7.595807e-2,2.1655826e-1);
const vec3 u_n172_color_4 = vec3(5.786888e-1,9.915575e-1,9.1565186e-1);
const vec3 u_n172_color_5 = vec3(5.3707284e-1,1.7707509e-1,3.861747e-1);
const float u_n172_animation_speed = 0e0;
const float u_n212_cell_width = 2.5e-1;
const float u_n212_cell_height = 2.5e-1;
const float u_n212_row_offset = 5e-1;
const float u_n212_stagger_axis = 0e0;
const float u_n212_stagger_mode = 0e0;
const float u_n212_random_seed = 0e0;
const float u_n235_density = 1.8e1;
const float u_n235_irregularity = 6.5e-1;
const float u_n235_speed = 7e-1;
const float u_n235_reach = 3.5e-1;
const float u_n235_sharpness = 1e1;
const float u_n235_distribution = 0e0;
const float u_n235_ray_count = 0e0;
const float u_n235_angular_width = 0e0;
const float u_n235_angular_softness = 0e0;
const float u_n235_angular_offset = 0e0;
const float u_n235_velocity_variation = 0e0;
const float u_n235_width_taper = 0e0;
const float u_n235_intensity_variation = 0e0;
const float u_n235_seed = 0e0;
const float u_n235_accumulation = 0e0;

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
vec3 screenshaver_cosine_palette_five(float phase, vec3 c1, vec3 c2, vec3 c3, vec3 c4, vec3 c5) {
    float scaled = fract(phase) * 5.0;
    float segment = floor(scaled);
    float local = fract(scaled);
    float blend = 0.5 - 0.5 * cos(3.141592653589793 * local);
    if (segment < 1.0) return mix(c1, c2, blend);
    if (segment < 2.0) return mix(c2, c3, blend);
    if (segment < 3.0) return mix(c3, c4, blend);
    if (segment < 4.0) return mix(c4, c5, blend);
    return mix(c5, c1, blend);
}
vec2 maker_bokeh_grid_cell(vec2 p,vec2 size,float offset){
 vec2 s=max(abs(size),vec2(0.0001));
 float row=floor(p.y/s.y+0.5);
 float shift=mod(row,2.0)*offset*s.x;
 return vec2(floor((p.x-shift)/s.x+0.5),row);
}
vec2 maker_bokeh_grid_local(vec2 p,vec2 size,float offset){
 vec2 s=max(abs(size),vec2(0.0001));
 vec2 cell=maker_bokeh_grid_cell(p,s,offset);
 float shift=mod(cell.y,2.0)*offset*s.x;
 return p-vec2(cell.x*s.x+shift,cell.y*s.y);
}
float maker_stagger_shift(float i,float mode,float seed){
 if(mode<0.5)return mod(i,2.0);
 uint h=uint(mod(i,1048576.0))+uint(clamp(floor(seed+0.5),0.0,65535.0))*747796405u;
 h=(h^(h>>16u))*2246822519u;h=(h^(h>>13u))*3266489917u;h^=h>>16u;
 return float(h>>8u)/16777216.0;
}
vec2 maker_stagger_extended(vec2 p,vec2 size,float offset,float axis,float mode,float seed,bool local){
 if(axis<0.5&&mode<0.5)return local?maker_bokeh_grid_local(p,size,offset):maker_bokeh_grid_cell(p,size,offset);
 bool flip=axis>=0.5;vec2 q=flip?p.yx:p;vec2 s=max(abs(flip?size.yx:size),vec2(0.0001));
 float row=floor(q.y/s.y+0.5);float shift=maker_stagger_shift(row,mode,seed)*offset*s.x;
 vec2 cell=vec2(floor((q.x-shift)/s.x+0.5),row);vec2 v=local?q-vec2(cell.x*s.x+shift,cell.y*s.y):cell;return flip?v.yx:v;
}
vec2 maker_stagger_progressive(vec2 p,vec2 size,float offset,float axis,float mode,float seed,bool local){
 if(mode<1.5)return maker_stagger_extended(p,size,offset,axis,mode,seed,local);
 bool flip=axis>=0.5;
 vec2 q=flip?p.yx:p;
 vec2 s=max(abs(flip?size.yx:size),vec2(0.0001));
 float row=floor(q.y/s.y+0.5);
 float shift=fract(row*offset)*s.x;
 vec2 cell=vec2(floor((q.x-shift)/s.x+0.5),row);
 vec2 v=local?q-vec2(cell.x*s.x+shift,cell.y*s.y):cell;
 return flip?v.yx:v;
}
float maker_procedural_radial_rays(vec2 position,float time,float density,float irregularity,float speed,float reach,float sharpness){
  vec2 p=position-vec2(0.5);
  float radius=length(p);
  float angle=atan(p.y,p.x);
  float phase=time*speed;
  float n=max(density,1.0);
  float w=angle*n;
  // Independent angular harmonic design; no sampled noise or source-shader formulas.
  float perturb=(0.18*sin(w*0.73+phase*0.41)+0.11*sin(w*1.37-phase*0.29)+0.07*cos(w*2.11+phase*0.17));
  float carrier=0.5+0.5*cos(w+irregularity*perturb*5.0+phase*0.23);
  float beam=pow(max(carrier,0.0),max(sharpness,1.0));
  float envelope=exp(-radius/max(reach,0.001));
  float core=1.0-smoothstep(0.0,0.025,radius);
  return clamp(beam*envelope*(1.0-0.35*core),0.0,1.0);
}
struct MakerRays406 {float field;float dominant_index;float maximum_response;float normalized_response;};
MakerRays406 maker_rays406(vec2 position,float time,float density,float irregularity,float speed,float reach,float sharpness,float distribution,float ray_count,float angular_width,float angular_softness,float angular_offset,float velocity_variation,float width_taper,float intensity_variation,float seed,float accumulation){if(distribution<.5){float v=maker_procedural_radial_rays(position,time,density,irregularity,speed,reach,sharpness);return MakerRays406(v,-1.,v,v);}vec2 p=position-vec2(.5);float r=length(p),a=r>1e-8?atan(p.y,p.x):0.,w=angular_width/(1.+width_taper*r),env=exp(-r/max(reach,.001));int n=int(clamp(floor(ray_count+.5),1.,64.));float sum=0.,peak=0.,idx=0.;if(distribution<1.5){float q=(a-angular_offset-time*speed)*float(n)/6.2831853;idx=mod(floor(q+.5),float(n));peak=(1.-smoothstep(w,w+angular_softness,abs(fract(q+.5)-.5)*6.2831853/float(n)))*env;return MakerRays406(peak,idx,peak,peak);}for(int i=0;i<64;i++){if(i>=n)break;float k=float(i)+seed*17.3;float h=fract(sin(k*127.1)*43758.5453),v=fract(sin(k*311.7)*43758.5453),j=fract(sin(k*91.7)*43758.5453);float ph=6.2831853*h+angular_offset+time*(speed+velocity_variation*(2.*v-1.));float delta=abs(mod(a-ph+3.14159265,6.2831853)-3.14159265);float m=(1.-smoothstep(w,w+angular_softness,delta))*env*mix(1.,j,intensity_variation);sum+=m;if(m>peak){peak=m;idx=float(i);}}return MakerRays406(accumulation<.5?sum:(accumulation<1.5?sum/float(n):peak),idx,peak,sum/float(n));}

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
  vec2 v212_p0=maker_stagger_progressive(maker_uv,vec2(u_n212_cell_width,u_n212_cell_height),u_n212_row_offset,u_n212_stagger_axis,u_n212_stagger_mode,u_n212_random_seed,true);
  float v235_p0=maker_rays406(v212_p0,u_time,u_n235_density,u_n235_irregularity,u_n235_speed,u_n235_reach,u_n235_sharpness,u_n235_distribution,u_n235_ray_count,u_n235_angular_width,u_n235_angular_softness,u_n235_angular_offset,u_n235_velocity_variation,u_n235_width_taper,u_n235_intensity_variation,u_n235_seed,u_n235_accumulation).field;
  vec3 v172_p0=screenshaver_cosine_palette_five((v235_p0)*(u_n172_frequency)+u_time*(u_n172_animation_speed), u_n172_color, u_n172_color_2, u_n172_color_3, u_n172_color_4, u_n172_color_5);
  fragColor=vec4(clamp(v172_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
