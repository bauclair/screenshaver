#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * RGB Intensity-to-Alpha Decomposition — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Turbulent and Ridged Fractal Noise 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Sine RGB — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polygonal Polar Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":8,"module_id":"screenshaver.compositing.rgb_intensity_to_alpha_decomposition","name":"RGB Intensity-to-Alpha Decomposition"},{"id":23,"module_id":"screenshaver.noise.turbulent_ridged_fractal_noise_2d","name":"Turbulent and Ridged Fractal Noise 2D"},{"id":41,"module_id":"screenshaver.color.procedural_sine_rgb","name":"Procedural Sine RGB"},{"id":51,"module_id":"screenshaver.coordinates.polygonal_polar_coordinates_2d","name":"Polygonal Polar Coordinates 2D"}],"connections":[{"from":{"node":8,"id":"foreground_color","name":"Foreground Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":23,"id":"noise","name":"Noise","ty":"float"},"to":{"node":51,"id":"angle_modulation","name":"Angle Modulation","ty":"float"}},{"from":{"node":41,"id":"color","name":"Color","ty":"vec3"},"to":{"node":8,"id":"input_color","name":"Input Color","ty":"vec3"}},{"from":{"node":51,"id":"polar","name":"Polar Coordinates","ty":"vec2"},"to":{"node":41,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n8_intensity_metric = 0e0;
const float u_n8_alpha_scale = 1e0;
const float u_n8_minimum_intensity = 1e-5;
const float u_n8_hdr_handling = 0e0;
const float u_n8_alpha_limit = 1e0;
const float u_n23_frequency = 3e0;
const float u_n23_amplitude = 1e0;
const float u_n23_octaves = 5e0;
const float u_n23_persistence = 5e-1;
const float u_n23_lacunarity = 2e0;
const float u_n23_rotation = 3e1;
const float u_n23_speed = 2e-1;
const float u_n23_direction = 0e0;
const float u_n23_seed = 1e0;
const float u_n23_ridge = 2e0;
const float u_n23_mode = 1e0;
const float u_n41_frequency = 3e0;
const float u_n41_brightness = 9.75e-1;
const float u_n41_phase = 0e0;
const float u_n41_channel_mode = 0e0;
const float u_n41_wave_response = 2e0;
const float u_n41_red_x_frequency = 1e0;
const float u_n41_red_y_frequency = 0e0;
const float u_n41_red_phase = 0e0;
const float u_n41_red_gain = 1e0;
const float u_n41_red_bias = 0e0;
const float u_n41_green_x_frequency = 0e0;
const float u_n41_green_y_frequency = 1e0;
const float u_n41_green_phase = 0e0;
const float u_n41_green_gain = 1e0;
const float u_n41_green_bias = 0e0;
const float u_n41_blue_x_frequency = 1e0;
const float u_n41_blue_y_frequency = 1e0;
const float u_n41_blue_phase = 0e0;
const float u_n41_blue_gain = 1e0;
const float u_n41_blue_bias = 0e0;
const float u_n51_sides = 6e0;
const float u_n51_radial_scale = 1e0;
const float u_n51_orientation = 0e0;
const float u_n51_influence = 1e0;
const float u_n51_normalization = 0e0;
const float u_n51_angular_range = 0e0;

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
struct MakerB336RgbIntensityToAlphaDecomposition {vec3 foreground_color;float alpha;vec3 premultiplied_color;float source_intensity;};
MakerB336RgbIntensityToAlphaDecomposition maker_b336_rgb_intensity_to_alpha_decomposition(vec3 input_color,float alpha_multiplier,float intensity_metric,float alpha_scale,float minimum_intensity,float hdr_handling,float alpha_limit,float tm){
vec3 c=max(input_color,vec3(0.));if(hdr_handling>.5)c=min(c,vec3(1.));float m=intensity_metric<.5?max(c.r,max(c.g,c.b)):(intensity_metric<1.5?dot(c,vec3(.2126,.7152,.0722)):dot(c,vec3(1./3.)));float a=clamp(m*alpha_scale*max(alpha_multiplier,0.),0.,alpha_limit);if(m<=minimum_intensity||a<=1e-8)return MakerB336RgbIntensityToAlphaDecomposition(vec3(0.),0.,vec3(0.),m);vec3 fg=c/a;if(hdr_handling>.5)fg=clamp(fg,0.,1.);return MakerB336RgbIntensityToAlphaDecomposition(fg,a,fg*a,m);
}
uint maker_trfn_hash(uvec2 c,uint seed){uint h=c.x*1664525u+c.y*1013904223u+seed*747796405u;h^=h>>16u;h*=2246822519u;h^=h>>13u;h*=3266489917u;return h^(h>>16u);}
float maker_trfn_corner(uvec2 c,uint seed){return float(maker_trfn_hash(c%65536u,seed)&65535u)/32767.5-1.0;}
float maker_trfn_value(vec2 p,uint seed){vec2 q=mod(p,65536.0);uvec2 c=uvec2(floor(q));vec2 f=fract(q);vec2 w=f*f*f*(f*(6.0*f-15.0)+10.0);return mix(mix(maker_trfn_corner(c,seed),maker_trfn_corner(c+uvec2(1,0),seed),w.x),mix(maker_trfn_corner(c+uvec2(0,1),seed),maker_trfn_corner(c+uvec2(1,1),seed),w.x),w.y);}
vec2 maker_trfn_eval(vec2 p,float offset,float freq,float amp,float oct,float persistence,float lacunarity,float rotation,float speed,float direction,float seed,float ridge,float mode){
 if(any(isnan(p))||any(isinf(p))||isnan(offset)||isinf(offset)||isnan(u_time)||isinf(u_time))return vec2(0.0);
 float t=clamp(u_time+offset,-1e5,1e5);float a=radians(direction);vec2 q=clamp(p,vec2(-1e4),vec2(1e4))+t*speed*vec2(cos(a),sin(a));float r=radians(rotation);mat2 rot=mat2(cos(r),sin(r),-sin(r),cos(r));int count=int(clamp(floor(oct+0.5),1.0,8.0));float total=0.0,weight=1.0,weights=0.0;uint s=uint(clamp(seed,0.0,65535.0));
 for(int i=0;i<8;i++){if(i>=count)break;float n=clamp(maker_trfn_value(q*freq,s+uint(i)*7919u),-1.0,1.0);float v=mode<0.5?n:(mode<1.5?abs(n):pow(max(0.0,1.0-abs(n)),ridge));total+=weight*v;weights+=weight;weight*=persistence;freq=min(4096.0,freq*lacunarity);q=rot*q;}
 float v=total/max(weights,1e-6);return vec2(amp*v,clamp(mode<0.5?0.5+0.5*v:v,0.0,1.0));
}
vec3 maker_sine_color_wheel(vec2 q,float f,float gain,float phase){float a=f*(q.x+0.35*q.y)+phase;float b=f*(q.y-0.25*q.x)+phase;return gain*(vec3(1.0)+sin(vec3(a,b,0.5*(a+b))+vec3(0.0,2.0943951,4.1887902)))*0.5;}
vec3 maker_sine_rgb_modes(vec2 p,float f,float brightness,float phase,float mode,float response,vec2 kr,vec2 kg,vec2 kb,vec3 phases,vec3 gains,vec3 biases){
 if(mode<0.5)return maker_sine_color_wheel(p,f,brightness,phase);
 vec3 wave=sin(f*vec3(dot(kr,p),dot(kg,p),dot(kb,p))+vec3(phase)+radians(phases));
 if(response>=2.5)wave*=wave;
 else if(response>=1.5)wave=abs(wave);
 else if(response>=0.5)wave=0.5+0.5*wave;
 return brightness*(gains*wave+biases);
}

struct MakerPPC { vec2 polar; float polygon_radius; float euclidean_radius; float angle; float sector_angle; };
MakerPPC maker_ppc_eval(vec2 p,vec2 center,float sm,float am,float sides,float scale,float orientation,float influence,float normalization,float angular_range){
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(sm)||isinf(sm)||isnan(am)||isinf(am))return MakerPPC(vec2(0.0),0.0,0.0,0.0,0.0);
 const float pi=3.141592653589793; const float tau=6.283185307179586;
 vec2 q=clamp(p,vec2(-1e10),vec2(1e10))-clamp(center,vec2(-1e10),vec2(1e10));
 float r=length(q)*scale*clamp(sm,0.0001,100.0);
 if(r==0.0)return MakerPPC(vec2(0.0),0.0,0.0,0.0,0.0);
 float a=mod(atan(q.y,q.x)-radians(orientation)-mod(am,tau)+pi,tau)-pi;
 float sector=tau/clamp(floor(sides+0.5),3.0,64.0);
 float local=mod(a+0.5*sector,sector)-0.5*sector;
 float factor=cos(local);
 if(normalization<0.5)factor/=cos(0.5*sector);
 float pr=r*factor;
 float angle=a;
 if(angular_range>=0.5)angle=mod(a,tau);
 if(angular_range>=1.5)angle/=tau;
 return MakerPPC(vec2(mix(r,pr,clamp(influence,0.0,1.0)),angle),pr,r,angle,local);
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
  float v23_p0=maker_trfn_eval(maker_uv,0.0,u_n23_frequency,u_n23_amplitude,u_n23_octaves,u_n23_persistence,u_n23_lacunarity,u_n23_rotation,u_n23_speed,u_n23_direction,u_n23_seed,u_n23_ridge,u_n23_mode).x;
  vec2 v51_p0=maker_ppc_eval(maker_uv,vec2(0.0),1.0,v23_p0,u_n51_sides,u_n51_radial_scale,u_n51_orientation,u_n51_influence,u_n51_normalization,u_n51_angular_range).polar;
  vec3 v41_p0=maker_sine_rgb_modes(v51_p0,u_n41_frequency,u_n41_brightness,u_n41_phase,u_n41_channel_mode,u_n41_wave_response,vec2(u_n41_red_x_frequency,u_n41_red_y_frequency),vec2(u_n41_green_x_frequency,u_n41_green_y_frequency),vec2(u_n41_blue_x_frequency,u_n41_blue_y_frequency),vec3(u_n41_red_phase,u_n41_green_phase,u_n41_blue_phase),vec3(u_n41_red_gain,u_n41_green_gain,u_n41_blue_gain),vec3(u_n41_red_bias,u_n41_green_bias,u_n41_blue_bias));
  vec3 v8_p0=maker_b336_rgb_intensity_to_alpha_decomposition(v41_p0,1.0,u_n8_intensity_metric,u_n8_alpha_scale,u_n8_minimum_intensity,u_n8_hdr_handling,u_n8_alpha_limit,u_time).foreground_color;
  fragColor=vec4(clamp(v8_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
