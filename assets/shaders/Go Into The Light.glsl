#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Distance-Attenuated Point Lighting — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Mirror Tile 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Ferrofluid Spike Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rayleigh Spectral Scattering Response — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":48,"module_id":"screenshaver.lighting.distance_attenuated_point_light","name":"Distance-Attenuated Point Lighting"},{"id":75,"module_id":"screenshaver.coordinates.periodic_mirror_tile_3d","name":"Periodic Mirror Tile 3D"},{"id":82,"module_id":"screenshaver.fields.ferrofluid_spike_field_2d","name":"Ferrofluid Spike Field 2D"},{"id":123,"module_id":"screenshaver.fields.rayleigh_spectral_scattering_response","name":"Rayleigh Spectral Scattering Response"}],"connections":[{"from":{"node":48,"id":"color","name":"Lit Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":75,"id":"tiled","name":"Mirrored Position","ty":"vec3"},"to":{"node":48,"id":"light_position","name":"Light Position","ty":"vec3"}},{"from":{"node":82,"id":"color","name":"Color","ty":"vec3"},"to":{"node":48,"id":"light_color","name":"Light Color","ty":"vec3"}},{"from":{"node":82,"id":"mask","name":"Mask","ty":"float"},"to":{"node":123,"id":"scattering_cosine","name":"Scattering Cosine","ty":"float"}},{"from":{"node":123,"id":"color","name":"Color","ty":"vec3"},"to":{"node":48,"id":"albedo","name":"Surface Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n48_intensity = 4e0;
const float u_n48_ambient = 0e0;
const float u_n48_softening = 1e0;
const float u_n48_emission_mode = 0e0;
const float u_n48_inner_cone = 2e1;
const float u_n48_outer_cone = 4.5e1;
const float u_n75_period_x = 1e0;
const float u_n75_period_y = 1e0;
const float u_n75_period_z = 1e0;
const float u_n75_phase = 0e0;
const float u_n82_radius = 3.4e-1;
const float u_n82_spikes = 4e1;
const float u_n82_height = 5.3625e-1;
const float u_n82_speed = 2.2619047e0;
const vec3 u_n82_fluid = vec3(6.966997e-1,5.1377404e-1,1.765437e-1);
const vec3 u_n82_background = vec3(1.4683367e-1,5.3097075e-1,4.8947975e-1);
const float u_n82_shine = 1e0;
const float u_n123_strength = 1.1530055e0;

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
vec3 maker_point_light_diffuse(vec3 p,vec3 n,vec3 albedo,vec3 lp,vec3 lc,float intensity,float ambient,float soften){vec3 v=lp-p;float r2=dot(v,v);float inv= inversesqrt(max(r2,1e-10));float cosine=max(dot(normalize(n+vec3(1e-8)),v*inv),0.0);float attenuation=1.0/(r2+soften*soften);return albedo*(vec3(max(ambient,0.0))+lc*(max(intensity,0.0)*cosine*attenuation));}
float maker_point_cone(vec3 p,vec3 lp,vec3 dir,float mode,float inner,float outer){if(mode<0.5)return 1.0;vec3 v=p-lp;float l=length(v),d=length(dir);if(l<1e-8||d<1e-8)return 0.0;float a=cos(radians(min(inner,outer))),b=cos(radians(max(inner,outer))),c=dot(v/l,dir/d);return a-b<1e-7?step(a,c):smoothstep(b,a,c);}
vec3 maker_bcc_mirror_tile(vec3 p,vec3 period,float phase){
 vec3 w=max(period,vec3(0.0001));
 vec3 u=(p+vec3(phase))/w;
 return w*(1.0-abs(2.0*fract(0.5*u)-1.0));
}
// Returns signed coverage field and its angular radius derivative.
vec2 maker_ferrofluid_profile(float angle, float t, float count, float radius, float height) {
    float second = count + 8.0;
    float third = count + 20.0;
    vec3 phase = vec3(count, second, third) * angle + vec3(1.1*t, 1.3 - 0.8*t, 1.7*t);
    vec3 wave = vec3(cos(phase.x), cos(phase.y), sin(phase.z));
    vec3 derivative = vec3(-count*sin(phase.x), -second*sin(phase.y), third*cos(phase.z));
    vec3 weights = vec3(0.6, 0.275, 0.125);
    float amplitude = radius * height;
    return vec2(radius + amplitude * dot(weights, wave), amplitude * dot(weights, derivative));
}

vec4 maker_ferrofluid_sample(vec2 p, float t, float radius, float spikes, float height,
                             vec3 fluid, vec3 background, float shine, float pixel) {
    float r = length(p);
    vec2 radial = r > 0.00001 ? p / r : vec2(1.0, 0.0);
    vec2 tangent = vec2(-radial.y, radial.x);
    float angle = abs(radial.x) < 0.00001 ? sign(radial.y) * 1.57079632679 : atan(radial.y, radial.x);
    vec2 profile = maker_ferrofluid_profile(angle, t, floor(spikes + 0.5), radius, height);
    float d = profile.x - r;
    float slope = profile.y / max(r, 0.25 * radius);
    vec2 normal = normalize(radial - slope * tangent);
    float edge_distance = d * inversesqrt(1.0 + slope*slope);
    float mask = smoothstep(-pixel, pixel, edge_distance);
    vec2 light = vec2(cos(0.7*t), sin(0.7*t));
    float spec = pow(max(dot(normal, light), 0.0), 18.0);
    float rim = exp(-abs(edge_distance) * 35.0);
    // Keep the core uniform so the polar direction is invisible at the center.
    float edge_light = smoothstep(0.25, 0.90, r / profile.x);
    vec3 metallic = fluid + shine * (vec3(0.2275, 0.4225, 0.52) * spec * edge_light
                                     + vec3(0.12, 0.28, 0.38) * rim * edge_light);
    return vec4(mix(background, metallic, mask), mask);
}

struct MakerAC_rayleigh_spectral_scattering_response{vec3 color;float phase_function;float polarization_degree;};
MakerAC_rayleigh_spectral_scattering_response maker_ac_rayleigh_spectral_scattering_response(float scattering_cosine,vec3 light_color,float strength){
float m=clamp(scattering_cosine,-1.,1.);float a=1.+m*m;vec3 ratio=530./vec3(650.,530.,450.);vec3 k=ratio*ratio;k*=k;return MakerAC_rayleigh_spectral_scattering_response(max(light_color,vec3(0.))*k*strength*a*.5,0.0596831037*a,(1.-m*m)/a);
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
  vec3 v82_p0=maker_ferrofluid_sample(maker_uv, (u_time) * u_n82_speed, u_n82_radius, u_n82_spikes, u_n82_height, u_n82_fluid, u_n82_background, u_n82_shine, 1.5 / max(u_resolution.y, 1.0)).rgb;
  float v82_p1=maker_ferrofluid_sample(maker_uv, (u_time) * u_n82_speed, u_n82_radius, u_n82_spikes, u_n82_height, u_n82_fluid, u_n82_background, u_n82_shine, 1.5 / max(u_resolution.y, 1.0)).a;
  vec3 v123_p0=maker_ac_rayleigh_spectral_scattering_response(v82_p1,vec3(1.0),u_n123_strength).color;
  vec3 v75_p0=maker_bcc_mirror_tile(vec3(maker_uv,0.35),vec3(u_n75_period_x,u_n75_period_y,u_n75_period_z),u_n75_phase);
  vec3 v48_p0=maker_point_light_diffuse(vec3(0.0),vec3(0.0,0.0,1.0),v123_p0,v75_p0,v82_p0,(u_n48_intensity*maker_point_cone(vec3(0.0),v75_p0,vec3(0.0,0.0,-1.0),u_n48_emission_mode,u_n48_inner_cone,u_n48_outer_cone)),u_n48_ambient,u_n48_softening);
  fragColor=vec4(clamp(v48_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
