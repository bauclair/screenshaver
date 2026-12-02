#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Sine RGB — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hexagonal Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Log Polar Mapping — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * 2D Rotation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n18_frequency = 3.11875e0;
const float u_n18_brightness = 9.75e-1;
const float u_n18_phase = -9.648893e-1;
const float u_n18_channel_mode = 0e0;
const float u_n18_wave_response = 0e0;
const float u_n18_red_x_frequency = 0e0;
const float u_n18_red_y_frequency = 0e0;
const float u_n18_red_phase = 0e0;
const float u_n18_red_gain = 0e0;
const float u_n18_red_bias = 0e0;
const float u_n18_green_x_frequency = 0e0;
const float u_n18_green_y_frequency = 0e0;
const float u_n18_green_phase = 0e0;
const float u_n18_green_gain = 0e0;
const float u_n18_green_bias = 0e0;
const float u_n18_blue_x_frequency = 0e0;
const float u_n18_blue_y_frequency = 0e0;
const float u_n18_blue_phase = 0e0;
const float u_n18_blue_gain = 0e0;
const float u_n18_blue_bias = 0e0;
const float u_n38_radius = 2.029759e-1;
const float u_n43_radius_floor = 1e-3;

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
vec3 maker_sine_color_wheel(vec2 q,float f,float gain,float phase){float a=f*(q.x+0.35*q.y)+phase;float b=f*(q.y-0.25*q.x)+phase;return gain*(vec3(1.0)+sin(vec3(a,b,0.5*(a+b))+vec3(0.0,2.0943951,4.1887902)))*0.5;}
vec3 maker_sine_rgb_modes(vec2 p,float f,float brightness,float phase,float mode,float response,vec2 kr,vec2 kg,vec2 kb,vec3 phases,vec3 gains,vec3 biases){
 if(mode<0.5)return maker_sine_color_wheel(p,f,brightness,phase);
 vec3 wave=sin(f*vec3(dot(kr,p),dot(kg,p),dot(kb,p))+vec3(phase)+radians(phases));
 if(response>=2.5)wave*=wave;
 else if(response>=1.5)wave=abs(wave);
 else if(response>=0.5)wave=0.5+0.5*wave;
 return brightness*(gains*wave+biases);
}

vec2 maker_hex_axial_cell(vec2 p,float radius){
 float s=max(abs(radius),0.0001);
 vec2 a=vec2((0.5773502691896258*p.x-0.3333333333333333*p.y)/s,0.6666666666666666*p.y/s);
 vec3 c=vec3(a.x,-a.x-a.y,a.y);
 vec3 rounded=floor(c+0.5);
 vec3 err=abs(rounded-c);
 if(err.x>err.y && err.x>err.z)rounded.x=-rounded.y-rounded.z;
 else if(err.y>err.z)rounded.y=-rounded.x-rounded.z;
 else rounded.z=-rounded.x-rounded.y;
 return vec2(rounded.x,rounded.z);
}
vec2 maker_hex_center(vec2 cell,float radius){
 float s=max(abs(radius),0.0001);
 return s*vec2(1.7320508075688772*(cell.x+0.5*cell.y),1.5*cell.y);
}
vec3 maker_hex_continuous_cube(vec2 p,float radius){
 float scale=max(abs(radius),0.0001);
 float q=(p.x/sqrt(3.0)-p.y/3.0)/scale;
 float r=(2.0*p.y/3.0)/scale;
 return vec3(q,r,-q-r);
}
float maker_hex_effective_radius(float radius,float frequency){
 return max(max(abs(radius),0.0001)/max(frequency,1e-20),0.0001);
}
vec2 maker_hex_modulated_cell(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 return maker_hex_axial_cell(p,maker_hex_effective_radius(radius,frequency));
}
vec2 maker_hex_modulated_center(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 float r=maker_hex_effective_radius(radius,frequency);
 return maker_hex_center(maker_hex_axial_cell(p,r),r);
}
vec3 maker_hex_modulated_cube(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec3(0.0);
 return maker_hex_continuous_cube(p,maker_hex_effective_radius(radius,frequency));
}
vec2 maker_log_polar(vec2 p,float radius_floor){float r=max(length(p),max(radius_floor,0.000001));return vec2(log(r),atan(p.y,p.x));}
vec2 maker_rotate_2d(vec2 v, float angle) {
    float c = cos(angle);
    float s = sin(angle);
    return vec2(c * v.x - s * v.y, s * v.x + c * v.y);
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
  vec2 v43_p0=maker_log_polar(maker_uv,u_n43_radius_floor);
  vec2 v38_p2=maker_hex_modulated_center(v43_p0,u_n38_radius,1.0);
  vec2 v162_p0=maker_rotate_2d(v38_p2,u_time);
  vec3 v18_p0=maker_sine_rgb_modes(v162_p0,u_n18_frequency,u_n18_brightness,u_n18_phase,u_n18_channel_mode,u_n18_wave_response,vec2(u_n18_red_x_frequency,u_n18_red_y_frequency),vec2(u_n18_green_x_frequency,u_n18_green_y_frequency),vec2(u_n18_blue_x_frequency,u_n18_blue_y_frequency),vec3(u_n18_red_phase,u_n18_green_phase,u_n18_blue_phase),vec3(u_n18_red_gain,u_n18_green_gain,u_n18_blue_gain),vec3(u_n18_red_bias,u_n18_green_bias,u_n18_blue_bias));
  fragColor=vec4(clamp(v18_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
