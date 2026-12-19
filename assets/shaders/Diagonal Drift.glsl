#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hopf Fibration Coordinate Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * SDF Twisted Ring — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Symmetric Primitive Array Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multiscale Power-Fold Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cubehelix Color Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * 3D Grid Ray Step — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":21,"module_id":"screenshaver.coordinates.hopf_fibration_coordinate_field_3d","name":"Hopf Fibration Coordinate Field 3D"},{"id":30,"module_id":"screenshaver.geometry.sdf_twisted_ring","name":"SDF Twisted Ring"},{"id":32,"module_id":"screenshaver.coordinates.symmetric_primitive_array_coordinates_3d","name":"Symmetric Primitive Array Coordinates 3D"},{"id":35,"module_id":"screenshaver.fields.multiscale_power_fold_field_3d","name":"Multiscale Power-Fold Field 3D"},{"id":47,"module_id":"screenshaver.color.cubehelix_color_palette","name":"Cubehelix Color Palette"},{"id":106,"module_id":"screenshaver.geometry.grid_ray_step_3d","name":"3D Grid Ray Step"}],"connections":[{"from":{"node":21,"id":"base_radius","name":"Base Radius","ty":"float"},"to":{"node":32,"id":"angle_modulation","name":"Angle Modulation","ty":"float"}},{"from":{"node":30,"id":"distance","name":"Distance","ty":"float"},"to":{"node":47,"id":"value","name":"Value","ty":"float"}},{"from":{"node":32,"id":"local","name":"Local Position","ty":"vec3"},"to":{"node":30,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":35,"id":"folded_radius","name":"Folded Radius","ty":"float"},"to":{"node":32,"id":"radius_modulation","name":"Radius Modulation","ty":"float"}},{"from":{"node":47,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":106,"id":"cell","name":"Entered Cell","ty":"vec3"},"to":{"node":32,"id":"center","name":"Center","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n21_scale = 1e0;
const float u_n21_phase_offset = 0e0;
const float u_n30_major_radius = 1.5e0;
const float u_n30_half_width = 2e-1;
const float u_n30_half_height = 3e-1;
const float u_n30_twists = 8e0;
const float u_n30_fold = 3e-1;
const float u_n32_count = 4e0;
const float u_n32_radius = 1e0;
const float u_n32_orientation = 0e0;
const float u_n32_local_rotation = 0e0;
const float u_n32_plane = 0e0;
const float u_n32_mode = 0e0;
const float u_n35_layer_count = 4e0;
const float u_n35_cell_period = 2e0;
const float u_n35_power_exponent = 4e0;
const float u_n35_initial_frequency = 1e0;
const float u_n35_frequency_progression = 1.5e0;
const float u_n35_amplitude_decay = 8e-1;
const float u_n35_field_radius = 5e-1;
const float u_n35_response_strength = 1e0;
const float u_n35_animation_speed = 2.6785713e-1;
const float u_n35_component_combination = 0e0;
const float u_n35_layer_combination = 0e0;
const float u_n47_start = 5e-1;
const float u_n47_rotations = -1.5e0;
const float u_n47_hue_strength = 1e0;
const float u_n47_gamma = 1e0;
const float u_n106_cell_size = 1e0;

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
struct MakerTopology_hopf_fibration_coordinate_field_3d {vec3 base_direction; float longitude; float colatitude; float fiber_phase; float fiber_phase_valid; float stereographic_radius; float base_radius;};
MakerTopology_hopf_fibration_coordinate_field_3d maker_hopf_fibration_coordinate_field_3d(vec3 position,vec3 center,float scale,float phase_offset){
vec3 x=clamp((position-center)*scale,vec3(-1e6),vec3(1e6));float r2=dot(x,x),den=1.+r2;vec2 a=2.*x.xy/den,b=vec2(2.*x.z,r2-1.)/den;vec3 h=vec3(2.*dot(a,b),2.*(a.y*b.x-a.x*b.y),dot(a,a)-dot(b,b));float lon=length(h.xy)>1e-8?atan(h.y,h.x):0.;float valid=step(1e-6,length(a));float phase=valid>.5?atan(a.y,a.x)+phase_offset:0.;return MakerTopology_hopf_fibration_coordinate_field_3d(h,lon,acos(clamp(h.z,-1.,1.)),phase,valid,sqrt(r2),length(h));
}
struct MakerSPAResult { vec3 local; float index; float normalized; float angle; };
vec2 maker_spa_rotate(vec2 p,float a){float s=sin(a),c=cos(a);return vec2(c*p.x-s*p.y,s*p.x+c*p.y);}
MakerSPAResult maker_spa_eval(vec3 p,vec3 c,float rm,float am,float count,float radius,float orientation,float local_rotation,float plane,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(c))||any(isinf(c))||isnan(rm)||isinf(rm)||isnan(am)||isinf(am))return MakerSPAResult(vec3(0.0),0.0,0.0,0.0);
 vec3 q=clamp(p,vec3(-1e10),vec3(1e10))-clamp(c,vec3(-1e10),vec3(1e10));
 vec2 v=plane<0.5?q.xy:(plane<1.5?q.xz:q.yz);
 float tau=6.283185307179586;float n=clamp(floor(count+0.5),1.0,64.0);float spacing=tau/n;
 float origin=mod(radians(orientation)+mod(am,tau),tau);
 float idx=dot(v,v)>0.0?mod(floor(mod(atan(v.y,v.x)-origin,tau)/spacing+0.5),n):0.0;
 float angle=mod(origin+idx*spacing,tau);
 float r=clamp(radius+rm,0.0,10000.0);
 vec2 local=v-r*vec2(cos(angle),sin(angle));
 local=maker_spa_rotate(local,-radians(local_rotation)-(mode<0.5?angle:0.0));
 vec3 result=plane<0.5?vec3(local,q.z):(plane<1.5?vec3(local.x,q.y,local.y):vec3(q.x,local));
 return MakerSPAResult(result,idx,n>1.0?idx/(n-1.0):0.0,angle);
}
struct MakerB344MultiscalePowerFoldField3D {float scalar_field;vec3 folded_coordinates;float dominant_layer;float folded_radius;float mean_response;float peak_response;};
MakerB344MultiscalePowerFoldField3D maker_b344_multiscale_power_fold_field_3d(vec3 position,vec3 center,float scale_multiplier,float time_offset,float layer_count,float cell_period,float power_exponent,float initial_frequency,float frequency_progression,float amplitude_decay,float field_radius,float response_strength,float animation_speed,float component_combination,float layer_combination,float tm){
int n=int(clamp(round(layer_count),1.,12.));float period=max(cell_period,.05),freq=initial_frequency,amp=1.,sumv=0.,peak=-1e20,low=1e20,idx=0.;vec3 best=vec3(0.);for(int j=0;j<12;j++){if(j>=n)break;vec3 q=2.*(fract((position-center)*scale_multiplier*freq/period+vec3(.5+animation_speed*(tm+time_offset)))-.5);vec3 v=pow(abs(q),vec3(power_exponent));float c=component_combination<.5?max(v.x,max(v.y,v.z)):(component_combination<1.5?min(v.x,min(v.y,v.z)):(v.x+v.y+v.z)/3.);float r=(c-field_radius)*amp*response_strength;sumv+=r;low=min(low,r);if(r>peak){peak=r;idx=float(j);best=sign(q)*v;}freq=min(freq*frequency_progression,1e6);amp*=amplitude_decay;}return MakerB344MultiscalePowerFoldField3D(layer_combination<.5?peak:(layer_combination<1.5?low:sumv),best,idx,length(best),sumv/float(n),peak);
}
struct MakerAE_cubehelix_color_palette {vec3 color;};
MakerAE_cubehelix_color_palette maker_ae_cubehelix_color_palette(float value,float start,float rotations,float hue_strength,float gamma){float t=pow(clamp(value,0.,1.),gamma),a=hue_strength*t*(1.-t)*.5,h=6.2831853*(start/3.+rotations*clamp(value,0.,1.));return MakerAE_cubehelix_color_palette(clamp(vec3(t)+a*(vec3(-.14861,-.29227,1.97294)*cos(h)+vec3(1.78277,-.90649,0)*sin(h)),0.,1.));
}
vec4 maker_grid_ray_step(vec3 p,vec3 d,float cellSize){float s=max(cellSize,0.00001);vec3 c=floor(p/s);if(dot(d,d)<1e-12)return vec4(c,-1.0);vec3 edge=vec3(d.x>0.0?c.x+1.0:c.x,d.y>0.0?c.y+1.0:c.y,d.z>0.0?c.z+1.0:c.z)*s;vec3 t=vec3(d.x==0.0?1e30:(edge.x-p.x)/d.x,d.y==0.0?1e30:(edge.y-p.y)/d.y,d.z==0.0?1e30:(edge.z-p.z)/d.z);t=max(t,vec3(0.0));float dt=min(t.x,min(t.y,t.z));vec3 delta=vec3(t.x<=dt+1e-6?sign(d.x):0.0,t.y<=dt+1e-6?sign(d.y):0.0,t.z<=dt+1e-6?sign(d.z):0.0);return vec4(c+delta,dt);}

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
  vec3 v106_p1=maker_grid_ray_step(vec3(0.1,0.2,0.3),normalize(vec3(1.0,0.4,0.3)),u_n106_cell_size).xyz;
  float v35_p3=maker_b344_multiscale_power_fold_field_3d(vec3(maker_uv,0.0),vec3(0.0),1.0,0.0,u_n35_layer_count,u_n35_cell_period,u_n35_power_exponent,u_n35_initial_frequency,u_n35_frequency_progression,u_n35_amplitude_decay,u_n35_field_radius,u_n35_response_strength,u_n35_animation_speed,u_n35_component_combination,u_n35_layer_combination,u_time).folded_radius;
  float v21_p6=maker_hopf_fibration_coordinate_field_3d(vec3(maker_uv-vec2(0.5),0.0),vec3(0.0),u_n21_scale,u_n21_phase_offset).base_radius;
  vec3 v32_p0=maker_spa_eval(vec3(0.0),v106_p1,v35_p3,v21_p6,u_n32_count,u_n32_radius,u_n32_orientation,u_n32_local_rotation,u_n32_plane,u_n32_mode).local;
  float v30_p0=maker_twisted_ring(v32_p0,u_n30_major_radius,u_n30_half_width,u_n30_half_height,u_n30_twists,u_n30_fold);
  vec3 v47_p0=maker_ae_cubehelix_color_palette(v30_p0,u_n47_start,u_n47_rotations,u_n47_hue_strength,u_n47_gamma).color;
  fragColor=vec4(clamp(v47_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
