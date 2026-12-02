#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Sine RGB — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Component-Wise Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Depth-Gated Axis Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Product Harmonic Coordinate Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rectangular Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Four-Dimensional Rotation Transformation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n31_frequency = 5.73125e0;
const float u_n31_brightness = 1.3410714e0;
const float u_n31_phase = 7.1057737e-1;
const float u_n31_channel_mode = 0e0;
const float u_n31_wave_response = 2e0;
const float u_n31_red_x_frequency = 1e0;
const float u_n31_red_y_frequency = 7.1428573e-1;
const float u_n31_red_phase = 7.285715e1;
const float u_n31_red_gain = 1.4315476e0;
const float u_n31_red_bias = -7.380952e-1;
const float u_n31_green_x_frequency = 2.0238094e0;
const float u_n31_green_y_frequency = 1e0;
const float u_n31_green_phase = 0e0;
const float u_n31_green_gain = 1e0;
const float u_n31_green_bias = 0e0;
const float u_n31_blue_x_frequency = 1e0;
const float u_n31_blue_y_frequency = 1e0;
const float u_n31_blue_phase = 0e0;
const float u_n31_blue_gain = 1.1636904e0;
const float u_n31_blue_bias = 0e0;
const float u_n65_x_operator = 0e0;
const float u_n65_y_operator = 0e0;
const float u_n65_input_scale = 1e0;
const float u_n65_input_offset = 0e0;
const float u_n65_period = 1.6458683e0;
const float u_n65_clamp_min = -2.0526316e0;
const float u_n65_clamp_max = -1.6315789e0;
const float u_n65_exponent = 1e0;
const float u_n65_output_scale = 1.2392344e0;
const float u_n78_x_amplitude = 4.392857e-1;
const float u_n78_y_amplitude = 3.857143e-1;
const float u_n78_frequency = 1.9892857e0;
const float u_n78_speed = 5.7142854e-2;
const float u_n78_start_depth = 0e0;
const float u_n78_fade_depth = 1e0;
const float u_n78_phase_offset = 1.57e0;
const float u_n127_iterations = 7.6549864e0;
const float u_n127_strength = 8.9218326e-2;
const float u_n127_base_frequency = 1e0;
const float u_n127_frequency_exponent = 2.12938e0;
const float u_n127_amplitude_decay_exponent = 8.625337e-2;
const float u_n127_animation_speed = -1.1172507e0;
const float u_n127_x_phase = -9.509434e1;
const float u_n127_y_phase = 1.4749326e2;
const float u_n127_displacement_axis = 2e0;
const float u_n127_harmonic_combination = 1e0;
const float u_n136_cell_width = 1e-3;
const float u_n136_cell_height = 1e-3;
const float u_n136_gap_x = 5.8333334e-2;
const float u_n136_gap_y = 2.1011904e-1;
const float u_n136_softness = 0e0;
const float u_n136_offset_x = 0e0;
const float u_n136_offset_y = -7.1428573e-1;
const float u_n314_fourth_coordinate = -1.3740457e0;
const float u_n314_angle_xy = -1.3007634e2;
const float u_n314_angle_xz = -1.08091606e2;
const float u_n314_angle_xw = -1.832061e0;
const float u_n314_angle_yz = -1.4656488e1;
const float u_n314_angle_yw = -2.3816793e1;
const float u_n314_angle_zw = 2.0152672e1;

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

float maker_component_op(float x,float op,float period,float lo,float hi,float exponent){if(op<.5)return x;if(op<1.5)return floor(x);if(op<2.5)return fract(x);if(op<3.5)return abs(x);if(op<4.5)return sin(x);if(op<5.5)return cos(x);if(op<6.5){float c=cos(x);return sin(x)/(c<0.0?-max(abs(c),.01):max(abs(c),.01));}if(op<7.5)return atan(x);if(op<8.5)return mod(x,max(period,.001));if(op<9.5)return clamp(x,min(lo,hi),max(lo,hi));if(op>=10.5){if(op<11.5)return log(max(x,1e-6));if(op<12.5)return log2(max(x,1e-6));if(op<13.5)return sign(x)*log(1.0+abs(x));if(op<14.5)return exp(clamp(x,-40.0,40.0));return exp2(clamp(x,-40.0,40.0));}return sign(x)*pow(min(abs(x),10000.0),exponent);}
vec2 maker_component_wise_coordinate_transformation_2d(vec2 p,vec2 c,float t,float ox,float oy,float scale,float offset,float period,float lo,float hi,float exponent,float outscale){vec2 q=(p-c)*scale+offset;return c+outscale*vec2(maker_component_op(q.x,ox,period,lo,hi,exponent),maker_component_op(q.y,oy,period,lo,hi,exponent));}
vec3 maker_depth_gated_axis_warp(vec3 p,float ax,float ay,float freq,float speed,float start,float fade,float phase){
    float depth=p.z-start;
    float gate=smoothstep(0.0,max(fade,0.001),depth);
    float theta=depth*freq+u_time*speed;
    vec2 shift=vec2(sin(theta),sin(theta+phase))*vec2(ax,ay)*gate;
    return vec3(p.xy+shift,p.z);
}

struct MakerB330ProductHarmonicCoordinateWarp2D {vec2 warped_position;vec2 displacement;float displacement_magnitude;};
MakerB330ProductHarmonicCoordinateWarp2D maker_b330_product_harmonic_coordinate_warp_2d(vec2 position,float strength_multiplier,float time_offset,float iterations,float strength,float base_frequency,float frequency_exponent,float amplitude_decay_exponent,float animation_speed,float x_phase,float y_phase,float displacement_axis,float harmonic_combination,float tm){
vec2 q=position;float t=(tm+time_offset)*animation_speed;for(int i=0;i<16;i++){if(i>=int(round(iterations)))break;float k=float(i+1);float fr=min(base_frequency*pow(k,frequency_exponent),4096.);float a=strength*clamp(strength_multiplier,-4.,4.)/pow(k,amplitude_decay_exponent);vec2 arg=q*fr+vec2(radians(x_phase)+t,radians(y_phase)-t);float v=(harmonic_combination>1.5?cos(arg.x):sin(arg.x))*(harmonic_combination>.5?cos(arg.y):sin(arg.y));if(displacement_axis<.5||(abs(displacement_axis-2.)<.5&&i%2==0))q.x+=a*v;else if(displacement_axis>2.5)q+=vec2(a*v);else q.y+=a*v;}return MakerB330ProductHarmonicCoordinateWarp2D(q,q-position,length(q-position));
}
vec2 maker_rect_grid_size(vec2 s){return max(abs(s),vec2(0.001));}
vec2 maker_rect_grid_index(vec2 p,vec2 s,vec2 o){return floor((p-o)/maker_rect_grid_size(s));}
vec2 maker_rect_grid_center(vec2 p,vec2 s,vec2 o){return o+maker_rect_grid_size(s)*(maker_rect_grid_index(p,s,o)+0.5);}
float maker_rect_grid_axis(float x,float gap,float soft){
 gap=clamp(gap,0.0,1.0); if(gap<=0.0)return 1.0; if(gap>=1.0)return 0.0;
 float margin=0.5*(1.0-gap)-abs(x-0.5);
 float w=min(max(soft,0.0),0.5*(1.0-gap));
 return w<=0.0?step(0.0,margin):smoothstep(0.0,w,margin);
}
float maker_rect_grid_mask(vec2 p,vec2 s,vec2 o,vec2 gap,float soft){
 vec2 q=fract((p-o)/maker_rect_grid_size(s));
 return maker_rect_grid_axis(q.x,gap.x,soft)*maker_rect_grid_axis(q.y,gap.y,soft);
}
vec2 maker_f429rot(vec2 p,float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c)*p;}
struct MakerShape3 {vec3 rotated; float fourth; float magnitude;};
MakerShape3 maker_four_dimensional_rotation_transformation(vec3 position,vec3 center,float fourth_coordinate,float angle_xy,float angle_xz,float angle_xw,float angle_yz,float angle_yw,float angle_zw){
vec4 q=vec4(position-center,fourth_coordinate);q.xy=maker_f429rot(q.xy,radians(angle_xy));q.xz=maker_f429rot(q.xz,radians(angle_xz));q.xw=maker_f429rot(q.xw,radians(angle_xw));q.yz=maker_f429rot(q.yz,radians(angle_yz));q.yw=maker_f429rot(q.yw,radians(angle_yw));q.zw=maker_f429rot(q.zw,radians(angle_zw));return MakerShape3(q.xyz+center,q.w,length(q));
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
  vec2 v65_p0=maker_component_wise_coordinate_transformation_2d(maker_uv,vec2(0.0),0.0,u_n65_x_operator,u_n65_y_operator,u_n65_input_scale,u_n65_input_offset,u_n65_period,u_n65_clamp_min,u_n65_clamp_max,u_n65_exponent,u_n65_output_scale);
  vec2 v127_p0=maker_b330_product_harmonic_coordinate_warp_2d(v65_p0,1.0,0.0,u_n127_iterations,u_n127_strength,u_n127_base_frequency,u_n127_frequency_exponent,u_n127_amplitude_decay_exponent,u_n127_animation_speed,u_n127_x_phase,u_n127_y_phase,u_n127_displacement_axis,u_n127_harmonic_combination,u_time).warped_position;
  vec2 v136_p2=maker_rect_grid_center(v127_p0,vec2(u_n136_cell_width,u_n136_cell_height),vec2(u_n136_offset_x,u_n136_offset_y));
  vec3 v31_p0=maker_sine_rgb_modes(v136_p2,u_n31_frequency,u_n31_brightness,u_n31_phase,u_n31_channel_mode,u_n31_wave_response,vec2(u_n31_red_x_frequency,u_n31_red_y_frequency),vec2(u_n31_green_x_frequency,u_n31_green_y_frequency),vec2(u_n31_blue_x_frequency,u_n31_blue_y_frequency),vec3(u_n31_red_phase,u_n31_green_phase,u_n31_blue_phase),vec3(u_n31_red_gain,u_n31_green_gain,u_n31_blue_gain),vec3(u_n31_red_bias,u_n31_green_bias,u_n31_blue_bias));
  vec3 v314_p0=maker_four_dimensional_rotation_transformation(v31_p0,vec3(0.0),u_n314_fourth_coordinate,u_n314_angle_xy,u_n314_angle_xz,u_n314_angle_xw,u_n314_angle_yz,u_n314_angle_yw,u_n314_angle_zw).rotated;
  vec3 v78_p0=maker_depth_gated_axis_warp(v314_p0,u_n78_x_amplitude,u_n78_y_amplitude,u_n78_frequency,u_n78_speed,u_n78_start_depth,u_n78_fade_depth,u_n78_phase_offset);
  fragColor=vec4(clamp(v78_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
