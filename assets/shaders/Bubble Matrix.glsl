#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rotated Harmonic Fractal Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Envelope-Modulated Wave Ribbon 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Harmonic Radial Curve Accumulation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Cell Envelope 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n47_layers = 6e0;
const float u_n47_initial_frequency = 2e0;
const float u_n47_frequency_progression = 2e0;
const float u_n47_amplitude_decay = 5e-1;
const float u_n47_rotation_per_layer = 3.5e1;
const float u_n47_animation_speed = -2.4404764e-1;
const float u_n47_secondary_field_offset_x = 1.5e0;
const float u_n47_secondary_field_offset_y = 2.5e0;
const float u_n47_secondary_frequency_ratio = 1e0;
const float u_n47_harmonic_profile = 0e0;
const float u_n47_response_mode = 0e0;
const float u_n47_normalization = 0e0;
const float u_n68_ribbon_length = 2e0;
const float u_n68_amplitude = 2e-1;
const float u_n68_frequency = 3e0;
const float u_n68_animation_speed = 5e-1;
const float u_n68_orientation = 0e0;
const float u_n68_center_width = 1e-2;
const float u_n68_end_width = 4e-2;
const float u_n68_edge_softness = 2e-2;
const float u_n68_amplitude_taper = 1.5e0;
const float u_n68_opacity_taper = 1e0;
const float u_n68_glow_strength = 2e-1;
const float u_n68_envelope_profile = 0e0;
const float u_n77_radius = 4.5e-1;
const float u_n77_amplitude = 2e-1;
const float u_n77_frequency = 5e0;
const float u_n77_phase = 0e0;
const float u_n77_speed = -4.285711e-2;
const float u_n77_width = 1.2e-2;
const float u_n77_softness = 8e-3;
const float u_n77_count = 1.2e1;
const float u_n77_spacing = -5.412135e-1;
const float u_n77_hue_cycles = 1e0;
const float u_n77_gain = 6e-1;
const float u_n97_x_frequency = 4e0;
const float u_n97_y_frequency = 4e0;
const float u_n97_x_exponent = 1e0;
const float u_n97_y_exponent = 1e0;
const float u_n97_rotation = 0e0;
const float u_n97_envelope_function = 0e0;
const float u_n97_axis_combination = 0e0;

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
struct MakerB362RotatedHarmonicFractalField2D {float signed_harmonic_field;float normalized_field;vec2 harmonic_displacement;float peak_response;float mean_response;vec2 final_coordinates;};
MakerB362RotatedHarmonicFractalField2D maker_b362_rotated_harmonic_fractal_field_2d(vec2 position,float time_offset,float frequency_multiplier,float layers,float initial_frequency,float frequency_progression,float amplitude_decay,float rotation_per_layer,float animation_speed,float secondary_field_offset_x,float secondary_field_offset_y,float secondary_frequency_ratio,float harmonic_profile,float response_mode,float normalization,float tm){
vec2 p=position*initial_frequency*frequency_multiplier+vec2((tm+time_offset)*animation_speed),q=p*secondary_frequency_ratio+vec2(secondary_field_offset_x,secondary_field_offset_y),s=vec2(0.);float a=radians(rotation_per_layer),w=1.,ws=0.,peak=0.;mat2 m=mat2(cos(a),sin(a),-sin(a),cos(a));int n=int(clamp(round(layers),1.,12.));for(int j=0;j<12;j++){if(j>=n)break;vec2 x=sin(p),y=sin(q),v=harmonic_profile<.5?vec2(x.x*x.y,y.x*y.y):(harmonic_profile<1.5?.5*vec2(x.x+x.y,y.x+y.y):.5*vec2(x.x-x.y,y.x-y.y));if(response_mode>.5)v=response_mode<1.5?abs(v):1.-abs(v);s+=w*v;ws+=w;peak=max(peak,abs(v.x));if(j+1<n){p=m*p*frequency_progression;q=m*q*frequency_progression;}w*=amplitude_decay;}vec2 meanv=s/max(ws,1e-8),outv=normalization<.5?meanv:s;return MakerB362RotatedHarmonicFractalField2D(outv.x,response_mode<.5?.5+.5*meanv.x:meanv.x,outv,peak,meanv.x,p);
}
struct MakerB340EnvelopeModulatedWaveRibbon2D {float ribbon_mask;float glow_mask;float combined_intensity;float centerline_height;float envelope;float local_width;float centerline_distance;};
MakerB340EnvelopeModulatedWaveRibbon2D maker_b340_envelope_modulated_wave_ribbon_2d(vec2 position,vec2 center,float time_offset,float phase_offset,float amplitude_multiplier,float ribbon_length,float amplitude,float frequency,float animation_speed,float orientation,float center_width,float end_width,float edge_softness,float amplitude_taper,float opacity_taper,float glow_strength,float envelope_profile,float tm){
float a=radians(orientation);vec2 p=transpose(mat2(cos(a),sin(a),-sin(a),cos(a)))*(position-center);float x=clamp(p.x/max(ribbon_length,.05)+.5,0.,1.);float z=2.*x-1.;float e=envelope_profile<.5?max(0.,cos(1.5707963*z)):(envelope_profile<1.5?max(0.,1.-z*z):max(0.,(exp(-4.*z*z)-exp(-4.))/(1.-exp(-4.))));float y=amplitude*amplitude_multiplier*pow(e,amplitude_taper)*sin(6.2831853*(frequency*x-animation_speed*(tm+time_offset))+phase_offset);float w=mix(end_width,center_width,e),d=abs(p.y-y),opacity=pow(e,opacity_taper)*step(abs(p.x),ribbon_length*.5);float m=opacity*(1.-smoothstep(w,w+max(edge_softness,.0001),d));float g=opacity*exp(-max(0.,d-w)/max(edge_softness,.0001))*glow_strength;return MakerB340EnvelopeModulatedWaveRibbon2D(m,g,m+g,y,e,w,d);
}
vec3 maker_harmonic_radial_accumulate(vec2 q,float radius,float amplitude,float frequency,float phase,float width,float softness,float count,float spacing,float hueCycles,float gain){
 float r=length(q);
 float theta=r>1e-7?atan(q.y,q.x):0.0;
 float harmonic=floor(frequency+0.5)*theta;
 int n=int(clamp(floor(count+0.5),1.0,64.0));
 vec3 total=vec3(0.0);
 for(int k=0;k<64;++k){
  if(k>=n)break;
  float target=max(0.0,radius+amplitude*cos(harmonic+phase+float(k)*spacing));
  float weight=1.0-smoothstep(max(width,0.0),max(width,0.0)+max(softness,1e-5),abs(r-target));
  float hue=fract(float(k)/float(n)*hueCycles);
  vec3 rgb=clamp(abs(fract(vec3(hue)+vec3(0.0,0.6666667,0.3333333))*6.0-3.0)-1.0,0.0,1.0);
  total+=weight*rgb;
 }
 return total*max(gain,0.0);
}
struct MakerB303PeriodicCellEnvelope2D {float envelope;float inverse_envelope;vec2 local_coordinates;vec2 cell_index;float boundary_distance;};
MakerB303PeriodicCellEnvelope2D maker_b303_periodic_cell_envelope_2d(vec2 position,vec2 phase_offset,float frequency_multiplier,float x_frequency,float y_frequency,float x_exponent,float y_exponent,float rotation,float envelope_function,float axis_combination,float tm){
if(any(isnan(position))||any(isinf(position))||any(isnan(phase_offset))||any(isinf(phase_offset))||isnan(frequency_multiplier)||isinf(frequency_multiplier)||isnan(x_frequency)||isinf(x_frequency)||isnan(y_frequency)||isinf(y_frequency)||isnan(x_exponent)||isinf(x_exponent)||isnan(y_exponent)||isinf(y_exponent)||isnan(rotation)||isinf(rotation)||isnan(envelope_function)||isinf(envelope_function)||isnan(axis_combination)||isinf(axis_combination))return MakerB303PeriodicCellEnvelope2D(float(0.0),float(0.0),vec2(0.0),vec2(0.0),float(0.0));
float a=radians(rotation);vec2 q=mat2(cos(a),sin(a),-sin(a),cos(a))*clamp(position,-1e5,1e5)*vec2(x_frequency,y_frequency)*clamp(frequency_multiplier,-16.,16.)+clamp(phase_offset,-1e5,1e5);vec2 f=fract(q),v=envelope_function<.5?4.*f*(1.-f):sin(3.14159265*f);v=pow(clamp(v,0.,1.),vec2(x_exponent,y_exponent));float e=axis_combination<.5?v.x*v.y:axis_combination<1.5?min(v.x,v.y):max(v.x,v.y);vec2 b=min(f,1.-f);return MakerB303PeriodicCellEnvelope2D(e,1.-e,f,floor(q),min(b.x,b.y));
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
  float v97_p0=maker_b303_periodic_cell_envelope_2d(maker_uv,vec2(0.0),1.0,u_n97_x_frequency,u_n97_y_frequency,u_n97_x_exponent,u_n97_y_exponent,u_n97_rotation,u_n97_envelope_function,u_n97_axis_combination,u_time).envelope;
  float v68_p3=maker_b340_envelope_modulated_wave_ribbon_2d(maker_uv,vec2(0.0),0.0,0.0,1.0,u_n68_ribbon_length,u_n68_amplitude,u_n68_frequency,u_n68_animation_speed,u_n68_orientation,u_n68_center_width,u_n68_end_width,u_n68_edge_softness,u_n68_amplitude_taper,u_n68_opacity_taper,u_n68_glow_strength,u_n68_envelope_profile,u_time).centerline_height;
  vec2 v47_p2=maker_b362_rotated_harmonic_fractal_field_2d(maker_uv,v97_p0,v68_p3,u_n47_layers,u_n47_initial_frequency,u_n47_frequency_progression,u_n47_amplitude_decay,u_n47_rotation_per_layer,u_n47_animation_speed,u_n47_secondary_field_offset_x,u_n47_secondary_field_offset_y,u_n47_secondary_frequency_ratio,u_n47_harmonic_profile,u_n47_response_mode,u_n47_normalization,u_time).harmonic_displacement;
  vec3 v77_p0=maker_harmonic_radial_accumulate(v47_p2,u_n77_radius,u_n77_amplitude,u_n77_frequency,u_n77_phase+u_time*u_n77_speed,u_n77_width,u_n77_softness,u_n77_count,u_n77_spacing,u_n77_hue_cycles,u_n77_gain);
  fragColor=vec4(clamp(v77_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
