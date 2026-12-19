#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Mirror Tile 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multiscale Power-Fold Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Inversion 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n166_period_x = 1e0;
const float u_n166_period_y = 1e0;
const float u_n166_period_z = 1e0;
const float u_n166_phase = 0e0;
const float u_n296_layer_count = 4e0;
const float u_n296_cell_period = 2e0;
const float u_n296_power_exponent = 4e0;
const float u_n296_initial_frequency = 1e0;
const float u_n296_frequency_progression = 1.5e0;
const float u_n296_amplitude_decay = 8e-1;
const float u_n296_field_radius = 5e-1;
const float u_n296_response_strength = 1e0;
const float u_n296_animation_speed = 5.982143e-1;
const float u_n296_component_combination = 2e0;
const float u_n296_layer_combination = 0e0;
const float u_n478_radius = 3.188988e-1;
const float u_n478_center_x = 0e0;
const float u_n478_center_y = 0e0;
const float u_n478_center_z = 0e0;
const float u_n478_minimum_radius = 9.405059e-2;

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
vec3 maker_bcc_mirror_tile(vec3 p,vec3 period,float phase){
 vec3 w=max(period,vec3(0.0001));
 vec3 u=(p+vec3(phase))/w;
 return w*(1.0-abs(2.0*fract(0.5*u)-1.0));
}
struct MakerB344MultiscalePowerFoldField3D {float scalar_field;vec3 folded_coordinates;float dominant_layer;float folded_radius;float mean_response;float peak_response;};
MakerB344MultiscalePowerFoldField3D maker_b344_multiscale_power_fold_field_3d(vec3 position,vec3 center,float scale_multiplier,float time_offset,float layer_count,float cell_period,float power_exponent,float initial_frequency,float frequency_progression,float amplitude_decay,float field_radius,float response_strength,float animation_speed,float component_combination,float layer_combination,float tm){
int n=int(clamp(round(layer_count),1.,12.));float period=max(cell_period,.05),freq=initial_frequency,amp=1.,sumv=0.,peak=-1e20,low=1e20,idx=0.;vec3 best=vec3(0.);for(int j=0;j<12;j++){if(j>=n)break;vec3 q=2.*(fract((position-center)*scale_multiplier*freq/period+vec3(.5+animation_speed*(tm+time_offset)))-.5);vec3 v=pow(abs(q),vec3(power_exponent));float c=component_combination<.5?max(v.x,max(v.y,v.z)):(component_combination<1.5?min(v.x,min(v.y,v.z)):(v.x+v.y+v.z)/3.);float r=(c-field_radius)*amp*response_strength;sumv+=r;low=min(low,r);if(r>peak){peak=r;idx=float(j);best=sign(q)*v;}freq=min(freq*frequency_progression,1e6);amp*=amplitude_decay;}return MakerB344MultiscalePowerFoldField3D(layer_combination<.5?peak:(layer_combination<1.5?low:sumv),best,idx,length(best),sumv/float(n),peak);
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
  vec3 v478_p0=(vec3(u_n478_center_x,u_n478_center_y,u_n478_center_z) + (max(u_n478_radius,0.001)*max(u_n478_radius,0.001)) * ((vec3(maker_uv,0.0))-vec3(u_n478_center_x,u_n478_center_y,u_n478_center_z)) / max(dot(((vec3(maker_uv,0.0))-vec3(u_n478_center_x,u_n478_center_y,u_n478_center_z)),((vec3(maker_uv,0.0))-vec3(u_n478_center_x,u_n478_center_y,u_n478_center_z))),max(u_n478_minimum_radius,0.001)*max(u_n478_minimum_radius,0.001)));
  vec3 v166_p0=maker_bcc_mirror_tile(vec3(maker_uv,0.35),vec3(u_n166_period_x,u_n166_period_y,u_n166_period_z),u_n166_phase);
  vec3 v296_p1=maker_b344_multiscale_power_fold_field_3d(v478_p0,v166_p0,1.0,0.0,u_n296_layer_count,u_n296_cell_period,u_n296_power_exponent,u_n296_initial_frequency,u_n296_frequency_progression,u_n296_amplitude_decay,u_n296_field_radius,u_n296_response_strength,u_n296_animation_speed,u_n296_component_combination,u_n296_layer_combination,u_time).folded_coordinates;
  fragColor=vec4(clamp(v296_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
