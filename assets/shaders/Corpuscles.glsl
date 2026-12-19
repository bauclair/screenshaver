#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multiscale Harmonic Recurrence Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Organic Coordinate Mutation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cosine Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Superformula Surface Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":11,"module_id":"screenshaver.fields.multiscale_harmonic_recurrence_field_3d","name":"Multiscale Harmonic Recurrence Field 3D"},{"id":12,"module_id":"screenshaver.coordinates.organic_coordinate_mutation_3d","name":"Organic Coordinate Mutation 3D"},{"id":13,"module_id":"screenshaver.color.cosine_palette","name":"Cosine Palette"},{"id":35,"module_id":"screenshaver.geometry.superformula_surface_field_3d","name":"Superformula Surface Field 3D"}],"connections":[{"from":{"node":11,"id":"final_sine_vector","name":"Final Sine Vector","ty":"vec3"},"to":{"node":35,"id":"center","name":"Center","ty":"vec3"}},{"from":{"node":12,"id":"mutated","name":"Mutated Position","ty":"vec3"},"to":{"node":35,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":13,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":35,"id":"radial_residual","name":"Radial Residual","ty":"float"},"to":{"node":13,"id":"value","name":"Value","ty":"float"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n11_harmonic_levels = 5.529412e0;
const float u_n11_initial_frequency = 7.3395723e-1;
const float u_n11_animation_speed = -1.0427807e-1;
const float u_n11_harmonic_decay = 5e-1;
const float u_n11_coupling_strength = 1.0080214e0;
const float u_n11_response_gain = 1e0;
const float u_n11_response_profile = 0e0;
const float u_n11_accumulation_mode = 0e0;
const float u_n12_strength = 2.5e-1;
const float u_n12_frequency = 3e0;
const float u_n12_speed = 3e-1;
const float u_n12_phase = 0e0;
const float u_n13_frequency = 1e0;
const vec3 u_n13_color = vec3(9.2038125e-1,6.7135525e-1,3.7583163e-1);
const vec3 u_n13_color_2 = vec3(1.3248278e-1,6.6149515e-1,9.456275e-1);
const vec3 u_n13_color_3 = vec3(3.3510527e-1,2.5138512e-1,1.2011212e-1);
const vec3 u_n13_color_4 = vec3(1.7488042e-1,8.5520893e-1,5.276296e-1);
const vec3 u_n13_color_5 = vec3(4.2806602e-1,6.9385874e-1,3.916993e-1);
const float u_n13_animation_speed = 0e0;
const float u_n35_lon_symmetry = 4e0;
const float u_n35_lon_a = 1e0;
const float u_n35_lon_b = 1e0;
const float u_n35_lon_n1 = 1e0;
const float u_n35_lon_n2 = 2e0;
const float u_n35_lon_n3 = 2e0;
const float u_n35_lat_symmetry = 4e0;
const float u_n35_lat_a = 1e0;
const float u_n35_lat_b = 1.0116072e0;
const float u_n35_lat_n1 = 1e0;
const float u_n35_lat_n2 = 2e0;
const float u_n35_lat_n3 = 2e0;
const float u_n35_radius = 1e0;
const float u_n35_longitude_rotation = 0e0;
const float u_n35_contour_width = 2e-2;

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
struct MakerB354MultiscaleHarmonicRecurrenceField3D {float accumulated_field;float normalized_field;float peak_response;vec3 final_cosine_vector;vec3 final_sine_vector;float mean_response;};
MakerB354MultiscaleHarmonicRecurrenceField3D maker_b354_multiscale_harmonic_recurrence_field_3d(vec3 position,float time_offset,float frequency_multiplier,float strength_multiplier,float harmonic_levels,float initial_frequency,float animation_speed,float harmonic_decay,float coupling_strength,float response_gain,float response_profile,float accumulation_mode,float tm){
vec3 p=position*initial_frequency*frequency_multiplier+vec3((tm+time_offset)*animation_speed),s=sin(p),c=cos(p);float w=1.,sumv=0.,weights=0.,peak=0.;int n=int(clamp(round(harmonic_levels),1.,12.));for(int j=0;j<12;j++){if(j>=n)break;float v=response_profile<.5?length(s)/sqrt(3.):(response_profile<1.5?abs(s.x*s.y*s.z):abs(dot(s,c.yzx))/3.);sumv+=w*v;weights+=w;peak=max(peak,w*v);if(j+1<n){vec3 ns=2.*s*c,nc=c*c-s*s,ph=coupling_strength*s.yzx; s=ns*cos(ph)+nc*sin(ph);c=nc*cos(ph)-ns*sin(ph);vec3 normv=inversesqrt(max(s*s+c*c,vec3(1e-8)));s*=normv;c*=normv;}w*=harmonic_decay;}float m=sumv/max(weights,1e-8),g=response_gain*strength_multiplier;return MakerB354MultiscaleHarmonicRecurrenceField3D(g*(accumulation_mode<.5?m:(accumulation_mode<1.5?sumv:peak)),m,g*peak,c,s,g*m);
}
vec3 maker_bio_mutate(vec3 p,float strength,float frequency,float speed,float phase){
 vec3 q=p*max(frequency,0.001);float t=u_time*speed+phase;
 vec3 w=vec3(sin(q.y+0.61*q.z+t),sin(q.z-0.73*q.x+0.8*t),sin(q.x+0.47*q.y-0.6*t));
 return p+strength*w;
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
float maker_sf412b(float t,float m,float a,float b,float n1,float n2,float n3){float v=m*t*.25;float s=pow(abs(cos(v))/a,n2)+pow(abs(sin(v))/b,n3);return exp(clamp(-log(max(s,1e-12))/n1,-6.907755,6.907755));}
struct MakerShape1 {float radial_residual; float target_radius; float interior_mask; float longitude; float latitude; float contour;};
MakerShape1 maker_superformula_surface_field_3d(vec3 position,vec3 center,float lon_symmetry,float lon_a,float lon_b,float lon_n1,float lon_n2,float lon_n3,float lat_symmetry,float lat_a,float lat_b,float lat_n1,float lat_n2,float lat_n3,float radius,float longitude_rotation,float contour_width){
vec3 q=clamp(position-center,vec3(-1e6),vec3(1e6));float r=length(q),h=length(q.xy);float lon=h>1e-8?atan(q.y,q.x)-longitude_rotation:0.;lon=mod(lon+3.14159265,6.2831853)-3.14159265;float lat=r>1e-8?atan(q.z,h):0.;float a=maker_sf412b(lon,lon_symmetry,lon_a,lon_b,lon_n1,lon_n2,lon_n3),b=maker_sf412b(lat,lat_symmetry,lat_a,lat_b,lat_n1,lat_n2,lat_n3);float target=radius*clamp(a*b,.001,1000.),d=r-target;return MakerShape1(d,target,step(d,0.),lon,lat,1.-smoothstep(0.,contour_width,abs(d)));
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
  vec3 v12_p0=maker_bio_mutate(vec3(maker_uv,0.0),u_n12_strength,u_n12_frequency,u_n12_speed,u_n12_phase);
  vec3 v11_p4=maker_b354_multiscale_harmonic_recurrence_field_3d(vec3(maker_uv,0.0),0.0,1.0,1.0,u_n11_harmonic_levels,u_n11_initial_frequency,u_n11_animation_speed,u_n11_harmonic_decay,u_n11_coupling_strength,u_n11_response_gain,u_n11_response_profile,u_n11_accumulation_mode,u_time).final_sine_vector;
  float v35_p0=maker_superformula_surface_field_3d(v12_p0,v11_p4,u_n35_lon_symmetry,u_n35_lon_a,u_n35_lon_b,u_n35_lon_n1,u_n35_lon_n2,u_n35_lon_n3,u_n35_lat_symmetry,u_n35_lat_a,u_n35_lat_b,u_n35_lat_n1,u_n35_lat_n2,u_n35_lat_n3,u_n35_radius,u_n35_longitude_rotation,u_n35_contour_width).radial_residual;
  vec3 v13_p0=screenshaver_cosine_palette_five((v35_p0)*(u_n13_frequency)+u_time*(u_n13_animation_speed), u_n13_color, u_n13_color_2, u_n13_color_3, u_n13_color_4, u_n13_color_5);
  fragColor=vec4(clamp(v13_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
