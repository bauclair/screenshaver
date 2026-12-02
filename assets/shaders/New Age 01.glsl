#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Oklab and OKLCH Color Conversion — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Sine RGB — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Harmonic Revolution Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Independently Scrolling Cell Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Joukowski Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Chebyshev Voronoi Edge Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Scalar Value Noise 1D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n28_direction = 0e0;
const float u_n28_rgb_encoding = 0e0;
const float u_n28_gamut_policy = 0e0;
const float u_n31_frequency = 3e0;
const float u_n31_brightness = 9.75e-1;
const float u_n31_phase = 0e0;
const float u_n31_channel_mode = 0e0;
const float u_n31_wave_response = 2e0;
const float u_n31_red_x_frequency = 1e0;
const float u_n31_red_y_frequency = 0e0;
const float u_n31_red_phase = 0e0;
const float u_n31_red_gain = 1e0;
const float u_n31_red_bias = 0e0;
const float u_n31_green_x_frequency = 0e0;
const float u_n31_green_y_frequency = 1e0;
const float u_n31_green_phase = 0e0;
const float u_n31_green_gain = 1e0;
const float u_n31_green_bias = 0e0;
const float u_n31_blue_x_frequency = 1e0;
const float u_n31_blue_y_frequency = 1e0;
const float u_n31_blue_phase = 0e0;
const float u_n31_blue_gain = 1e0;
const float u_n31_blue_bias = 0e0;
const float u_n86_major_radius = 1.5e0;
const float u_n86_radial_amplitude = 2.5e-1;
const float u_n86_radial_lobes = 3e0;
const float u_n86_axial_amplitude = 4e-1;
const float u_n86_axial_lobes = 3e0;
const float u_n86_radial_phase = 0e0;
const float u_n86_axial_phase = 0e0;
const float u_n86_cross_section_twists = 2e0;
const float u_n86_revolution_speed = 2.5e-1;
const float u_n86_twist_animation_speed = 0e0;
const float u_n86_rotation_axis = 1e0;
const float u_n94_width = 1.5e-1;
const float u_n94_cell_length = 2e-1;
const float u_n94_speed = 2.5e-1;
const float u_n94_variation = 5e-1;
const float u_n94_phase_variation = 1e0;
const float u_n94_seed = 1e0;
const float u_n94_axis = 1e0;
const float u_n94_direction = 0e0;
const float u_n104_scale = 1e0;
const float u_n104_radius = 2e-1;
const float u_n173_density = 5e0;
const float u_n173_jitter = 6.5e-1;
const float u_n173_motion = 0e0;
const float u_n173_speed = 7e-1;
const float u_n173_width = 1.2e-1;
const float u_n447_frequency = 8e0;
const float u_n447_amplitude = 1e0;
const float u_n447_phase = 0e0;
const float u_n447_speed = 0e0;
const float u_n447_seed = 1e0;
const float u_n447_interpolation = 1e0;
const float u_n447_interpolation_exponent = 1e0;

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
struct MakerJ_oklab_oklch_color_conversion {vec3 converted; vec3 lab; vec3 lch; vec3 rgb; float gamut_mask; float valid;};
MakerJ_oklab_oklch_color_conversion maker_oklab_oklch_color_conversion(vec3 components,float direction,float rgb_encoding,float gamut_policy){
if(any(isnan(components))||any(isinf(components))||any(greaterThan(abs(components),vec3(1e4))))return MakerJ_oklab_oklch_color_conversion(vec3(0.),vec3(0.),vec3(0.),vec3(0.),0.,0.);bool forward=direction<.5||(direction>1.5&&direction<2.5);vec3 rgb=components,lab; if(forward){if(rgb_encoding>.5){vec3 a=abs(rgb);rgb=sign(rgb)*mix(a/12.92,pow((a+.055)/1.055,vec3(2.4)),greaterThan(a,vec3(.04045)));}vec3 lms=mat3(.4122214708,.2119034982,.0883024619,.5363325363,.6806995451,.2817188376,.0514459929,.1073969566,.6299787005)*rgb;lms=sign(lms)*pow(abs(lms),vec3(1./3.));lab=mat3(.2104542553,1.9779984951,.0259040371,.7936177850,-2.4285922050,.7827717662,-.0040720468,.4505937099,-.8086757660)*lms;}else{lab=components;if(direction>2.5)lab=vec3(components.x,components.y*cos(components.z),components.y*sin(components.z));vec3 lms=mat3(1.,1.,1.,.3963377774,-.1055613458,-.0894841775,.2158037573,-.0638541728,-1.2914855480)*lab;lms=lms*lms*lms;rgb=mat3(4.0767416621,-1.2684380046,-.0041960863,-3.3077115913,2.6097574011,-.7034186147,.2309699292,-.3413193965,1.7076147010)*lms;}vec3 lch=vec3(lab.x,length(lab.yz),length(lab.yz)>1e-7?mod(atan(lab.z,lab.y)+6.28318530718,6.28318530718):0.);float gamut=all(greaterThanEqual(rgb,vec3(-1e-6)))&&all(lessThanEqual(rgb,vec3(1.000001)))?1.:0.;if(gamut_policy>.5)rgb=clamp(rgb,0.,1.);if(rgb_encoding>.5){vec3 a=abs(rgb);rgb=sign(rgb)*mix(12.92*a,1.055*pow(a,vec3(1./2.4))-.055,greaterThan(a,vec3(.0031308)));}vec3 converted=forward?(direction<.5?lab:lch):rgb;return MakerJ_oklab_oklch_color_conversion(converted,lab,lch,rgb,gamut,1.);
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

struct MakerB336HarmonicRevolutionCoordinates3D {vec2 cross_section_coordinates;vec3 transformed_position;float angular_coordinate;float centerline_radius;float centerline_height;float twist_angle;};
MakerB336HarmonicRevolutionCoordinates3D maker_b336_harmonic_revolution_coordinates_3d(vec3 position,vec3 center,float time_offset,float scale_multiplier,float major_radius,float radial_amplitude,float radial_lobes,float axial_amplitude,float axial_lobes,float radial_phase,float axial_phase,float cross_section_twists,float revolution_speed,float twist_animation_speed,float rotation_axis,float tm){
vec3 p=position-center;if(rotation_axis<.5)p=p.yzx;else if(rotation_axis<1.5)p=p.zxy;float t=tm+time_offset;float a=length(p.xy)>1e-8?atan(p.y,p.x):0.;float b=a-t*revolution_speed;float s=max(abs(scale_multiplier),.0001);float r=max(.0001,(major_radius+radial_amplitude*cos(round(radial_lobes)*b+radians(radial_phase)))*s);float h=axial_amplitude*s*sin(round(axial_lobes)*b+radians(axial_phase));float tw=round(cross_section_twists)*b+t*twist_animation_speed;vec2 q=vec2(length(p.xy)-r,p.z-h);q=mat2(cos(tw),sin(tw),-sin(tw),cos(tw))*q;return MakerB336HarmonicRevolutionCoordinates3D(q,vec3(q,a),a,r,h,tw);
}
struct MakerB296IndependentlyScrollingCellCoordinates2D {vec2 local;vec2 cell;vec2 scrolled;float strip;float strip_speed;float random_value;};
MakerB296IndependentlyScrollingCellCoordinates2D maker_b296_independently_scrolling_cell_coordinates_2d(vec2 position,vec2 center,float time_offset,float speed_multiplier,float width,float cell_length,float speed,float variation,float phase_variation,float seed,float axis,float direction){
if((any(isnan(position))||any(isinf(position)))||(any(isnan(center))||any(isinf(center)))||(isnan(time_offset)||isinf(time_offset))||(isnan(speed_multiplier)||isinf(speed_multiplier))||(isnan(width)||isinf(width))||(isnan(cell_length)||isinf(cell_length))||(isnan(speed)||isinf(speed))||(isnan(variation)||isinf(variation))||(isnan(phase_variation)||isinf(phase_variation))||(isnan(seed)||isinf(seed))||(isnan(axis)||isinf(axis))||(isnan(direction)||isinf(direction)))return MakerB296IndependentlyScrollingCellCoordinates2D(vec2(0.0),vec2(0.0),vec2(0.0),0.0,0.0,0.0);
vec2 q=clamp(position,-1e5,1e5)-clamp(center,-1e5,1e5); bool horizontal=axis<.5; if(horizontal)q=q.yx; float strip=floor(q.x/width); uint h=uint(int(strip)+300000000)^uint(round(seed)); h^=h>>16u;h*=0x7feb352du;h^=h>>15u;h*=0x846ca68bu;h^=h>>16u;float r=float(h&0xffffffu)/16777216.;float phase=float((h>>8u)&0xffffffu)/16777216.;float v=speed*clamp(speed_multiplier,-100.,100.)*(1.+variation*(2.*r-1.));if(direction>.5&&direction<1.5)v*=mod(strip,2.)<.5?1.:-1.;else if(direction>1.5)v*=r<.5?-1.:1.;q.y=clamp(q.y-v*clamp(time_offset,-1e6,1e6)+phase*phase_variation*cell_length,-1e7,1e7);vec2 dim=vec2(width,cell_length),cell=floor(q/dim),local=(fract(q/dim)-.5)*dim;return MakerB296IndependentlyScrollingCellCoordinates2D(horizontal?local.yx:local,horizontal?cell.yx:cell,horizontal?q.yx:q,strip,v,r);
}
struct MakerJ_joukowski_coordinate_transformation_2d {vec2 transformed; vec2 derivative; float local_scale; float valid;};
MakerJ_joukowski_coordinate_transformation_2d maker_joukowski_coordinate_transformation_2d(vec2 position,vec2 center,float scale,float radius){
vec2 z=(position-center)*scale;float d=dot(z,z),a=radius*radius;if(any(isnan(z))||any(isinf(z))||d>1e12)return MakerJ_joukowski_coordinate_transformation_2d(vec2(0.),vec2(0.),0.,0.);if(a==0.)return MakerJ_joukowski_coordinate_transformation_2d(z,vec2(scale,0.),scale,1.);if(d<1e-12)return MakerJ_joukowski_coordinate_transformation_2d(vec2(0.),vec2(0.),0.,0.);vec2 inv=vec2(z.x,-z.y)/d;vec2 deriv=scale*(vec2(1.,0.)-a*vec2(inv.x*inv.x-inv.y*inv.y,2.*inv.x*inv.y));return MakerJ_joukowski_coordinate_transformation_2d(z+a*inv,deriv,length(deriv),1.);
}
vec2 maker_cv2_hash(vec2 cell) {
    vec2 a = vec2(dot(cell, vec2(19.19, 83.17)), dot(cell, vec2(47.23, 11.71)));
    return fract(sin(a) * vec2(15427.37, 9237.13));
}
struct MakerCV388 {vec2 distances;vec2 feature;vec2 cell;};
MakerCV388 maker_cv2_full(vec2 position, float density, float jitter, float motion, float speed) {
    vec2 q = position * max(density, 0.001);
    vec2 base = floor(q);
    vec2 f = fract(q);
    vec2 feature=vec2(0.0),winner=base;
    float first = 1e6;
    float second = 1e6;
    float j = clamp(jitter, 0.0, 1.0);
    float a = clamp(motion, 0.0, 1.0) * 0.22;
    for (int y = -1; y <= 1; ++y) {
        for (int x = -1; x <= 1; ++x) {
            vec2 cellOffset = vec2(float(x), float(y));
            vec2 h = maker_cv2_hash(base + cellOffset);
            vec2 phase = 6.28318530718 * h;
            vec2 drift = a * sin(vec2(u_time * speed) + phase);
            vec2 site = cellOffset + vec2(0.5) + j * (h - vec2(0.5)) + drift;
            vec2 delta = abs(site - f);
            float d = max(delta.x, delta.y);
            if (d < first) { second = first; first = d; feature=base+site;winner=base+cellOffset; }
            else if (d < second) { second = d; }
        }
    }
    return MakerCV388(vec2(first,second),feature,winner);
}

vec2 maker_cv2_f12(vec2 p,float d,float j,float m,float s){return maker_cv2_full(p,d,j,m,s).distances;}
float maker_svn1_corner(int cell, uint seed) {
    uint h = uint(cell + 1000001) ^ (seed * 747796405u);
    h ^= h >> 16u; h *= 2246822519u;
    h ^= h >> 13u; h *= 3266489917u; h ^= h >> 16u;
    return float(h & 16777215u) / 16777215.0;
}
vec3 maker_svn1_eval(float v, float offset, float multiplier, float frequency, float amplitude, float phase, float speed, float seed, float interpolation, float exponent) {
    if (isnan(v)||isinf(v)||isnan(offset)||isinf(offset)||isnan(multiplier)||isinf(multiplier)||isnan(u_time)||isinf(u_time)) return vec3(0.0);
    float k = frequency * clamp(multiplier,-16.0,16.0);
    float t = clamp(u_time,-1e6,1e6)+clamp(offset,-1e6,1e6);
    float raw = clamp(v,-1e20,1e20)*k + phase + speed*t;
    float x = clamp(raw,-1e6,1e6);
    int i = int(floor(x)); float f = fract(x);
    uint s = uint(clamp(floor(seed+0.5),0.0,65535.0));
    float a = maker_svn1_corner(i,s), b = maker_svn1_corner(i+1,s);
    float w = f, dw = 1.0;
    if (interpolation >= 1.5) { w=f*f*f*(f*(6.0*f-15.0)+10.0); dw=30.0*f*f*(f-1.0)*(f-1.0); }
    else if (interpolation >= 0.5) { w=f*f*(3.0-2.0*f); dw=6.0*f*(1.0-f); }
    if (exponent > 1.0) { dw *= exponent * pow(max(w,0.0),exponent-1.0); w=pow(max(w,0.0),exponent); }
    float n = clamp(mix(a,b,w),0.0,1.0);
    float derivative = (abs(raw)<1e6 && abs(v)<1e20) ? amplitude*(b-a)*dw*k : 0.0;
    return vec3(amplitude*n,amplitude*(2.0*n-1.0),derivative);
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
  vec2 v173_p4=maker_cv2_full(maker_uv,u_n173_density,u_n173_jitter,u_n173_motion,u_n173_speed).feature/max(u_n173_density,0.001);
  vec2 v94_p2=maker_b296_independently_scrolling_cell_coordinates_2d(maker_uv,v173_p4,u_time,1.0,u_n94_width,u_n94_cell_length,u_n94_speed,u_n94_variation,u_n94_phase_variation,u_n94_seed,u_n94_axis,u_n94_direction).scrolled;
  vec3 v28_p0=maker_oklab_oklch_color_conversion(vec3(0.5),u_n28_direction,u_n28_rgb_encoding,u_n28_gamut_policy).converted;
  float v447_p2=maker_svn1_eval(0.0,0.0,1.0,u_n447_frequency,u_n447_amplitude,u_n447_phase,u_n447_speed,u_n447_seed,u_n447_interpolation,u_n447_interpolation_exponent).z;
  vec2 v86_p0=maker_b336_harmonic_revolution_coordinates_3d(v28_p0,vec3(0.0),0.0,v447_p2,u_n86_major_radius,u_n86_radial_amplitude,u_n86_radial_lobes,u_n86_axial_amplitude,u_n86_axial_lobes,u_n86_radial_phase,u_n86_axial_phase,u_n86_cross_section_twists,u_n86_revolution_speed,u_n86_twist_animation_speed,u_n86_rotation_axis,u_time).cross_section_coordinates;
  vec2 v104_p0=maker_joukowski_coordinate_transformation_2d(v94_p2,v86_p0,u_n104_scale,u_n104_radius).transformed;
  vec3 v31_p0=maker_sine_rgb_modes(v104_p0,u_n31_frequency,u_n31_brightness,u_n31_phase,u_n31_channel_mode,u_n31_wave_response,vec2(u_n31_red_x_frequency,u_n31_red_y_frequency),vec2(u_n31_green_x_frequency,u_n31_green_y_frequency),vec2(u_n31_blue_x_frequency,u_n31_blue_y_frequency),vec3(u_n31_red_phase,u_n31_green_phase,u_n31_blue_phase),vec3(u_n31_red_gain,u_n31_green_gain,u_n31_blue_gain),vec3(u_n31_red_bias,u_n31_green_bias,u_n31_blue_bias));
  fragColor=vec4(clamp(v31_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
