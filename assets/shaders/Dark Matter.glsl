#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Shoreline Foam and Wave Break Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Dominant Weighted Color Selector — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Filamentary Nebula Density Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Voxel Cell Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":74,"module_id":"screenshaver.environment.shoreline_foam_wave_break_field_2d","name":"Shoreline Foam and Wave Break Field 2D"},{"id":106,"module_id":"screenshaver.compositing.dominant_weighted_color_selector","name":"Dominant Weighted Color Selector"},{"id":137,"module_id":"screenshaver.volumetrics.filamentary_nebula_density_field_3d","name":"Filamentary Nebula Density Field 3D"},{"id":190,"module_id":"screenshaver.coordinates.voxel_cell_coordinates_3d","name":"Voxel Cell Coordinates 3D"}],"connections":[{"from":{"node":74,"id":"color","name":"Color","ty":"vec3"},"to":{"node":106,"id":"color_c","name":"Color C","ty":"vec3"}},{"from":{"node":106,"id":"weighted_color","name":"Weighted Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":137,"id":"emission","name":"Emission Color","ty":"vec3"},"to":{"node":106,"id":"color_a","name":"Color A","ty":"vec3"}},{"from":{"node":190,"id":"local_coordinates","name":"Local Coordinates","ty":"vec3"},"to":{"node":106,"id":"color_b","name":"Color B","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n74_spacing = 1.6e-1;
const float u_n74_speed = 4.4e-1;
const float u_n74_breaker = 1.5e-1;
const float u_n74_break_width = 1.3e-1;
const float u_n74_runup = 8e-2;
const float u_n74_wet = 1.3e-1;
const float u_n74_crest = 1.6e-1;
const float u_n74_foam = 8.4e-1;
const float u_n74_detail = 2.5e1;
const float u_n74_seed = 1.7e1;
const vec3 u_n74_deep = vec3(8.5547006e-1,3.6491522e-1,7.763262e-1);
const vec3 u_n74_shallow = vec3(4.5324737e-1,4.2282733e-1,6.9986135e-2);
const vec3 u_n74_sand = vec3(7.672224e-1,2.6361877e-1,5.3716546e-1);
const vec3 u_n74_wet_color = vec3(8.15575e-1,5.9407735e-1,2.673721e-1);
const vec3 u_n74_foam_color = vec3(3.8144282e-1,3.6462468e-1,5.4333085e-1);
const vec3 u_n106_default_color_a = vec3(9.912538e-1,2.924286e-1,8.984952e-1);
const float u_n106_default_weight_a = 1e0;
const vec3 u_n106_default_color_b = vec3(1.7770995e-1,6.366357e-1,2.9404163e-1);
const float u_n106_default_weight_b = 0e0;
const vec3 u_n106_default_color_c = vec3(2.4550049e-1,2.2910678e-1,8.4208477e-1);
const float u_n106_default_weight_c = 0e0;
const float u_n137_radius_x = 1.35e0;
const float u_n137_radius_y = 1.05e0;
const float u_n137_radius_z = 1e0;
const float u_n137_detail = 4.7e0;
const float u_n137_fold = 1.3e0;
const float u_n137_ridge = 8e-1;
const float u_n137_cavities = 4.5e-1;
const float u_n137_dust_gain = 1.6e0;
const float u_n137_gain = 2.2e0;
const float u_n137_drift = 2.5e-1;
const float u_n137_seed = 4.1e1;
const vec3 u_n137_cool = vec3(4.9779642e-1,5.100003e-1,2.4368674e-2);
const vec3 u_n137_warm = vec3(2.4368674e-2,4.9779648e-1,5.100003e-1);
const vec3 u_n137_dust_tint = vec3(5.100003e-1,2.4368674e-2,4.9779624e-1);
const float u_n190_cell_width = 1e0;
const float u_n190_cell_height = 1e0;
const float u_n190_cell_depth = 1e0;
const float u_n190_sampling_position = 0e0;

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

struct MakerShore{vec3 color;float foam;float wet;float water;float crest;float height;};
float maker_shore_hash(vec2 p,float seed){
 p=mod(p,289.0);float n=mod(dot(p,vec2(47,131))+mod(seed,289.0)*17.0,289.0);return fract(mod(n*(19.0*n+7.0),289.0)/289.0);
}
float maker_shore_noise(vec2 p,float seed){
 vec2 i=floor(p),f=fract(p);f=f*f*(3.0-2.0*f);
 return mix(mix(maker_shore_hash(i,seed),maker_shore_hash(i+vec2(1,0),seed),f.x),mix(maker_shore_hash(i+vec2(0,1),seed),maker_shore_hash(i+vec2(1,1),seed),f.x),f.y);
}
MakerShore maker_shore_eval(vec2 p,float shore,vec2 n,float time,float spacing,float speed,float breaker,float breakWidth,float runup,float wetWidth,float crestWidth,float foamGain,float detail,float seed,vec3 deep,vec3 shallow,vec3 sand,vec3 wetColor,vec3 foamColor){
 n=length(n)>1e-6?normalize(n):vec2(0,1);vec2 tangent=vec2(n.y,-n.x);
 float along=dot(p,tangent),d=shore;
 float broad=maker_shore_noise(vec2(along*6.0,.29*time*speed),seed);
 float surge=.5+.5*cos(6.2831853*(speed*time*.53+.12*sin(5.0*along)));
 float reach=runup*(.20+.8*surge)*(.75+.25*broad);
 float water=smoothstep(-reach-.009,-reach+.009,d);
 float wet=(1.0-smoothstep(-.006,wetWidth,max(-d,0.0)))*(1.0-water);
 // Compressed waves approach the shoreline as time increases.
 float dd=max(d,0.0);float waveDistance=dd+.11*log(1.0+dd/.035);
 float phase=waveDistance/max(spacing,.005)+time*speed+.33*(broad-.5)+.07*sin(22.0*along);
 float crest=1.0-smoothstep(crestWidth*.16,crestWidth,abs(fract(phase+.5)-.5));
 float breakZone=exp(-pow((d-breaker)/max(breakWidth,.005),2.0))*water;
 float fleck=maker_shore_noise(vec2(along*detail,dd*detail*.72+time*speed*2.0),seed+47.0);
 float mesh=maker_shore_noise(vec2(along*detail*1.8,dd*detail*2.0+time*speed*3.2),seed+93.0);
 float froth=smoothstep(.19,.76,.60*fleck+.40*mesh);
 float edge=exp(-pow((d+reach)/.012,2.0))*smoothstep(.18,.62,fleck);
 float foam=clamp(foamGain*(breakZone*crest*(.34+.66*froth)+.68*edge),0.0,1.0);
 float height=.5+.5*cos(6.2831853*phase);
 vec3 waterColor=mix(shallow,deep,smoothstep(.02,max(.24,breaker+breakWidth*2.8),d));
 waterColor*=.87+.20*height+.08*fleck;
 vec3 ground=mix(sand,wetColor,wet)*(.89+.18*mesh);
 vec3 result=mix(ground,waterColor,water);result=mix(result,foamColor,foam);
 return MakerShore(result,foam,wet,water,crest*water,height*water);
}

vec3 maker_dominant_default_color(vec3 value, vec3 fallback) { return any(isnan(value)) ? fallback : value; }
float maker_dominant_default_weight(float value, float fallback) { return isnan(value) ? fallback : value; }
struct MakerDominantColor { vec3 color; float weight; float index; };
MakerDominantColor maker_dominant_color(vec3 a,float wa,vec3 b,float wb,vec3 c,float wc) {
    if (wa>=wb && wa>=wc) return MakerDominantColor(a,wa,0.0);
    if (wb>=wc) return MakerDominantColor(b,wb,1.0);
    return MakerDominantColor(c,wc,2.0);
}

float maker_neb_hash(vec3 p,float seed){
    // Hash lattice coordinates, not time. Periodic integer arithmetic avoids
    // precision loss and discontinuities when smoothly advecting the domain.
    p=mod(p,289.0);
    float n=mod(dot(p,vec3(11.0,47.0,131.0))+mod(seed,289.0)*17.0,289.0);
    n=mod(n*(n*19.0+7.0),289.0);
    return fract(n/289.0);
}
float maker_neb_noise(vec3 p,float seed){
    vec3 i=floor(p),f=fract(p);f=f*f*(3.0-2.0*f);
    float a=mix(maker_neb_hash(i,seed),maker_neb_hash(i+vec3(1,0,0),seed),f.x);
    float b=mix(maker_neb_hash(i+vec3(0,1,0),seed),maker_neb_hash(i+vec3(1,1,0),seed),f.x);
    float c=mix(maker_neb_hash(i+vec3(0,0,1),seed),maker_neb_hash(i+vec3(1,0,1),seed),f.x);
    float d=mix(maker_neb_hash(i+vec3(0,1,1),seed),maker_neb_hash(i+vec3(1,1,1),seed),f.x);
    return mix(mix(a,b,f.y),mix(c,d,f.y),f.z);
}
float maker_neb_fbm(vec3 p,float seed){
    float a=maker_neb_noise(p,seed),b=maker_neb_noise(p*2.07+vec3(17.3,9.1,5.7),seed+31.0);
    float c=maker_neb_noise(p*4.21+vec3(4.7,21.4,11.2),seed+59.0);
    return (a*0.57+b*0.28+c*0.15);
}

struct MakerNebula {float density;float gas;float dust;vec3 emission;vec3 absorption;};
MakerNebula maker_neb_eval(vec3 p,vec3 center,float time,float mult,float rx,float ry,float rz,
 float detail,float fold,float ridge,float cavities,float dustGain,float gain,float drift,float seed,
 vec3 cool,vec3 warm,vec3 dustTint){
    vec3 q=(p-center)/max(vec3(rx,ry,rz),vec3(0.02));
    float rad=length(q);
    if(rad>=1.12)return MakerNebula(0.0,0.0,0.0,vec3(0.0),vec3(1.0));
    float envelope=1.0-smoothstep(0.65,1.12,rad);
    vec3 s=q*detail;
    float theta=time*drift;
    // Continuous domain deformation: no random re-seeding or frame steps.
    s+=fold*vec3(sin(1.21*s.y+theta),sin(1.08*s.z-theta*0.71),sin(1.17*s.x+theta*0.43));
    float n=maker_neb_fbm(s+vec3(0.0,0.0,theta*.22),seed);
    float broad=maker_neb_noise(s*.46+vec3(7.0,9.0,2.0),seed+97.0);
    float lane=abs(n-0.51-0.12*(broad-0.5));
    float filament=1.0-smoothstep(0.018,0.16,lane);
    float diffuse=smoothstep(0.38,0.73,n);
    float cavity=mix(1.0,smoothstep(0.27,0.63,broad),clamp(cavities,0.0,1.0));
    float gas=envelope*cavity*mix(diffuse,filament,clamp(ridge,0.0,1.0));
    float dust=envelope*max(dustGain,0.0)*smoothstep(0.47,0.8,broad)*(1.0-smoothstep(0.03,0.19,lane+0.07));
    gas*=max(gain,0.0)*max(mult,0.0);dust*=max(mult,0.0);
    float total=gas+dust,inv=1.0/max(total,1e-6);
    vec3 emission=mix(cool,warm,smoothstep(0.38,0.69,broad))*gas*inv*(0.65+0.85*filament);
    vec3 absorption=mix(vec3(0.12,0.12,0.12),max(dustTint,vec3(0.0)),dust*inv);
    return MakerNebula(min(total,64.0),min(gas,64.0),min(dust,64.0),emission,absorption);
}

struct MakerB340VoxelCellCoordinates3D {vec3 cell_center;vec3 cell_identifier;vec3 local_coordinates;vec3 normalized_coordinates;vec3 quantization_displacement;float boundary_distance;};
MakerB340VoxelCellCoordinates3D maker_b340_voxel_cell_coordinates_3d(vec3 position,vec3 grid_origin,float scale_multiplier,float cell_width,float cell_height,float cell_depth,float sampling_position,float tm){
vec3 s=max(vec3(cell_width,cell_height,cell_depth)*abs(scale_multiplier),vec3(.0001));vec3 q=(position-grid_origin)/s,i=floor(q),f=fract(q),c=grid_origin+s*(i+.5);vec3 samplep=grid_origin+s*(i+(sampling_position<.5?.5:(sampling_position<1.5?0.:1.)));vec3 b=min(f,1.-f)*s;return MakerB340VoxelCellCoordinates3D(c,i,(f-.5)*s,f,samplep-position,min(b.x,min(b.y,b.z)));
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
  vec3 v137_p3=maker_neb_eval(vec3(maker_uv,0.0),vec3(0.0),u_time,1.0,u_n137_radius_x,u_n137_radius_y,u_n137_radius_z,u_n137_detail,u_n137_fold,u_n137_ridge,u_n137_cavities,u_n137_dust_gain,u_n137_gain,u_n137_drift,u_n137_seed,u_n137_cool,u_n137_warm,u_n137_dust_tint).emission;
  vec3 v190_p2=maker_b340_voxel_cell_coordinates_3d(vec3(maker_uv,0.0),vec3(0.0),1.0,u_n190_cell_width,u_n190_cell_height,u_n190_cell_depth,u_n190_sampling_position,u_time).local_coordinates;
  vec3 v74_p0=maker_shore_eval(maker_uv,maker_uv.y-.08*sin(6.0*maker_uv.x)-.018*sin(17.0*maker_uv.x),vec2(0.0,1.0),u_time,u_n74_spacing,u_n74_speed,u_n74_breaker,u_n74_break_width,u_n74_runup,u_n74_wet,u_n74_crest,u_n74_foam,u_n74_detail,u_n74_seed,u_n74_deep,u_n74_shallow,u_n74_sand,u_n74_wet_color,u_n74_foam_color).color;
  vec3 v106_p1=(maker_dominant_color(maker_dominant_default_color(v137_p3,u_n106_default_color_a),maker_dominant_default_weight(u_n106_default_weight_a,u_n106_default_weight_a),maker_dominant_default_color(v190_p2,u_n106_default_color_b),maker_dominant_default_weight(u_n106_default_weight_b,u_n106_default_weight_b),maker_dominant_default_color(v74_p0,u_n106_default_color_c),maker_dominant_default_weight(u_n106_default_weight_c,u_n106_default_weight_c)).color*maker_dominant_color(maker_dominant_default_color(v137_p3,u_n106_default_color_a),maker_dominant_default_weight(u_n106_default_weight_a,u_n106_default_weight_a),maker_dominant_default_color(v190_p2,u_n106_default_color_b),maker_dominant_default_weight(u_n106_default_weight_b,u_n106_default_weight_b),maker_dominant_default_color(v74_p0,u_n106_default_color_c),maker_dominant_default_weight(u_n106_default_weight_c,u_n106_default_weight_c)).weight);
  fragColor=vec4(clamp(v106_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
