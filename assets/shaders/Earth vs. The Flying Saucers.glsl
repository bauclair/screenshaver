#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Coordinate Fold 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Traveling Segment Pulse Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Birefringent Retardation Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Angular Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Oblique Periodic Lattice Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":11,"module_id":"screenshaver.coordinates.iterative_coordinate_fold_2d","name":"Iterative Coordinate Fold 2D"},{"id":20,"module_id":"screenshaver.fields.traveling_segment_pulse_field_2d","name":"Traveling Segment Pulse Field 2D"},{"id":42,"module_id":"screenshaver.lighting.birefringent_retardation_color","name":"Birefringent Retardation Color"},{"id":69,"module_id":"screenshaver.coordinates.radially_modulated_angular_warp_2d","name":"Radially Modulated Angular Warp 2D"},{"id":119,"module_id":"screenshaver.coordinates.oblique_periodic_lattice_coordinates_2d","name":"Oblique Periodic Lattice Coordinates 2D"}],"connections":[{"from":{"node":11,"id":"folded","name":"Folded Position","ty":"vec2"},"to":{"node":42,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":20,"id":"pulse_position","name":"Pulse Position","ty":"vec2"},"to":{"node":119,"id":"phase","name":"Phase Offset","ty":"vec2"}},{"from":{"node":42,"id":"retardation_color","name":"Retardation Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":69,"id":"warped_position","name":"Warped Position","ty":"vec2"},"to":{"node":11,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":119,"id":"local","name":"Local Coordinates","ty":"vec2"},"to":{"node":11,"id":"center","name":"Fold Center","ty":"vec2"}},{"from":{"node":119,"id":"local","name":"Local Coordinates","ty":"vec2"},"to":{"node":69,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n11_iterations = 6e0;
const float u_n11_iteration_scale = 1.5e0;
const float u_n11_rotation = 1.5e1;
const float u_n11_speed = 2e-1;
const float u_n11_fold_mode = 2e0;
const float u_n11_period = 1e0;
const float u_n11_symmetry = 0e0;
const float u_n11_sectors = 6e0;
const float u_n11_twist = 0e0;
const float u_n11_frequency = 3e0;
const float u_n11_response = 0e0;
const float u_n11_width = 1e-1;
const float u_n11_exponent = 2e0;
const float u_n11_gain = 1e0;
const float u_n20_line_width = 2.5e-2;
const float u_n20_pulse_length = 2.5e-1;
const float u_n20_travel_speed = 5e-1;
const float u_n20_pulse_count = 1e0;
const float u_n20_base_intensity = 1e-1;
const float u_n20_pulse_intensity_scale = 1e0;
const float u_n20_edge_softness = 1e-2;
const float u_n20_travel_mode = 0e0;
const float u_n20_pulse_profile = 0e0;
const float u_n42_thickness_nm = 1.2e4;
const float u_n42_thickness_gradient = 1e0;
const float u_n42_birefringence = 3.5e-2;
const float u_n42_axis_angle = 4.5e1;
const float u_n42_axis_gradient = 9e1;
const float u_n42_analyzer_angle = 9e1;
const float u_n42_red_nm = 6.5e2;
const float u_n42_green_nm = 5.3e2;
const float u_n42_blue_nm = 4.5e2;
const float u_n69_amplitude = 3.5e1;
const float u_n69_primary_frequency = 1.8e1;
const float u_n69_secondary_frequency = 5e0;
const float u_n69_primary_speed = 1e0;
const float u_n69_secondary_speed = -2e0;
const float u_n69_reference_radius = 1e0;
const float u_n69_exponent = 1.8e0;
const float u_n69_phase = 0e0;
const float u_n119_sx = 1e0;
const float u_n119_sy = 1e0;
const float u_n119_xy = 5e-1;
const float u_n119_yx = 5e-1;
const float u_n119_px = 1e0;
const float u_n119_py = 1e0;
const float u_n119_rotation = 0e0;
const float u_n119_mode = 0e0;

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
struct MakerFold2DResult { vec2 folded; float final_radius; float minimum_radius; float mean_radius; float accumulated_response; };
MakerFold2DResult maker_iterative_coordinate_fold_2d(vec2 p,float t,vec2 center,float iterations,float scale,float rotation,float speed,float foldMode,float period,float symmetry,float sectors,float twist,float frequency,float response,float width,float exponent,float gain){
 MakerFold2DResult result=MakerFold2DResult(vec2(0.0),0.0,0.0,0.0,0.0);
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(t)||isinf(t)) return result;
 center=clamp(center,vec2(-1000000.0),vec2(1000000.0));
 vec2 q=clamp(p-center,vec2(-1000000.0),vec2(1000000.0));
 int count=int(clamp(floor(iterations+0.5),1.0,24.0));
 float cell=clamp(period,0.1,5.0), wedge=6.28318530718/clamp(floor(sectors+0.5),2.0,24.0);
 float base=radians(rotation)+mod(t,6.28318530718/max(abs(speed),0.000001))*speed;
 float smallest=2000000.0,total=0.0,acc=0.0,r=0.0;
 for(int i=0;i<24;++i){
  if(i>=count) break;
  float a=base+twist*sin(length(q)*frequency);
  float c=cos(a),s=sin(a);
  q=clamp(scale*vec2(c*q.x-s*q.y,s*q.x+c*q.y),vec2(-1000000.0),vec2(1000000.0));
  if(foldMode>=0.5&&foldMode<1.5) q=abs(q);
  else if(foldMode>=1.5&&foldMode<2.5) q=mod(q+0.5*cell,cell)-0.5*cell;
  else if(foldMode>=2.5) q=0.5*cell-abs(mod(q+0.5*cell,2.0*cell)-cell);
  r=length(q);
  if(symmetry>=0.5&&r>0.0){
   float phi=mod(atan(q.y,q.x)+0.5*wedge,wedge)-0.5*wedge;
   if(symmetry>=1.5) phi=abs(phi);
   q=r*vec2(cos(phi),sin(phi));
  }
  smallest=min(smallest,r); total+=r;
  float x=r/max(width,0.001), e=clamp(exponent,0.25,8.0);
  float v=pow(min(x,10000.0),e);
  if(response<0.5) acc+=exp(-min(v,80.0));
  else if(response<1.5) acc+=1.0/(1.0+v);
  else acc+=exp(-min(0.5*min(v,20.0)*min(v,20.0),80.0));
 }
 return MakerFold2DResult(q+center,r,smallest,total/float(count),acc/float(count)*clamp(gain,0.0,10.0));
}
struct MakerB336TravelingSegmentPulseField2D {float pulse_intensity;float segment_mask;float pulse_mask;float segment_fraction;float segment_distance;vec2 pulse_position;};
MakerB336TravelingSegmentPulseField2D maker_b336_traveling_segment_pulse_field_2d(vec2 position,vec2 start_point,vec2 end_point,float time_offset,float phase_offset,float width_multiplier,float line_width,float pulse_length,float travel_speed,float pulse_count,float base_intensity,float pulse_intensity_scale,float edge_softness,float travel_mode,float pulse_profile,float tm){
vec2 e=end_point-start_point;float l=dot(e,e);float s=l>1e-12?clamp(dot(position-start_point,e)/l,0.,1.):0.;float d=length(position-start_point-s*e);float w=line_width*abs(width_multiplier);float mask=edge_softness>0.?1.-smoothstep(w,w+edge_softness,d):step(d,w);float t=(tm+time_offset)*travel_speed+phase_offset;float n=clamp(round(pulse_count),1.,16.);float p=travel_mode<.5?fract(t):(travel_mode<1.5?1.-fract(t):(travel_mode<2.5?1.-abs(2.*fract(t*.5)-1.):clamp(t,0.,1.)));float best=1e30,cp=p;for(int i=0;i<16;i++){if(float(i)>=n)break;float q=travel_mode>2.5?p-float(i)/n:fract(p+float(i)/n);float v=abs(s-q);if(v<best){best=v;cp=q;}}float x=best/max(pulse_length*.5,1e-6);float a=pulse_profile<.5?1.-smoothstep(0.,1.,x):(pulse_profile<1.5?exp(-4.*x*x):(pulse_profile<2.5?max(0.,1.-x):exp(-4.*x)));if(travel_mode>2.5&&(t<0.||t>1.))a=0.;return MakerB336TravelingSegmentPulseField2D(mask*(base_intensity+pulse_intensity_scale*a),mask,mask*a,s,d,start_point+clamp(cp,0.,1.)*e);
}
struct MakerN_birefringent_retardation_color {vec3 retardation_color;float intensity;float optical_path_difference;float valid;};
MakerN_birefringent_retardation_color maker_n_birefringent_retardation_color(vec2 position,float thickness_nm,float thickness_gradient,float birefringence,float axis_angle,float axis_gradient,float analyzer_angle,float red_nm,float green_nm,float blue_nm){
if(any(isnan(position))||any(isinf(position)))return MakerN_birefringent_retardation_color(vec3(0),0.,0.,0.);
vec2 p=clamp(position,vec2(-100),vec2(100));float t=thickness_nm*clamp(1.+p.x*thickness_gradient,0.,4.);float opd=t*birefringence;float theta=radians(axis_angle+p.y*axis_gradient);float beta=radians(analyzer_angle);float a=cos(theta)*cos(beta-theta);float b=-sin(theta)*sin(beta-theta);vec3 phase=6.2831853*opd/max(vec3(red_nm,green_nm,blue_nm),vec3(1));vec3 v=clamp(vec3(a*a+b*b)+2.*a*b*cos(phase),0.,1.);return MakerN_birefringent_retardation_color(v,dot(v,vec3(.2126,.7152,.0722)),opd,1.);
}
struct MakerPolarWarp {vec2 warped_position; vec2 polar_coordinates; float angular_displacement; float radius; float radial_envelope;};
MakerPolarWarp maker_polar_warp(vec2 p,vec2 c,float offset,float amp,float k,float q,float s1,float s2,float ref_r,float exponent,float phase,float tm){
 if(any(isnan(c))||any(isinf(c))) c=vec2(0.0); c=clamp(c,vec2(-1e8),vec2(1e8));
 if(any(isnan(p))||any(isinf(p))) p=c;
 vec2 v=clamp(p-c,vec2(-1e8),vec2(1e8)); float r=length(v);
 float t=tm+offset; if(isnan(t)||isinf(t)) t=0.0; t=clamp(t,-1e8,1e8);
 float env=pow(clamp(1.0-r/max(ref_r,0.001),0.0,1.0),max(exponent,0.1));
 float delta=radians(amp)*env*sin(k*r*sin(q*r+s1*t)+s2*t+radians(phase));
 float a=cos(delta),b=sin(delta); vec2 w=mat2(a,b,-b,a)*v;
 float theta=r>0.0?atan(w.y,w.x):0.0;
 return MakerPolarWarp(c+w,vec2(theta,r),delta,r,env);
}
struct MakerOPL { vec2 local; vec2 cell; vec2 transformed; float radius; float boundary; };
MakerOPL maker_opl_eval(vec2 p,vec2 center,vec2 phase,float sx,float sy,float xy,float yx,float px,float py,float rotation,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||any(isnan(phase))||any(isinf(phase)))return MakerOPL(vec2(0.0),vec2(0.0),vec2(0.0),0.0,0.0);
 vec2 q=clamp(p,vec2(-1e6),vec2(1e6))-clamp(center,vec2(-1e6),vec2(1e6));
 float a=radians(rotation), c=cos(a), s=sin(a);
 q=vec2(c*q.x-s*q.y,s*q.x+c*q.y);
 vec2 t=clamp(vec2(sx*q.x+xy*q.y,yx*q.x+sy*q.y)+clamp(phase,vec2(-1e6),vec2(1e6)),vec2(-1e5),vec2(1e5));
 vec2 period=max(vec2(px,py),vec2(0.01));
 vec2 u=t/period+vec2(mode<0.5||mode>=1.5?0.5:0.0);
 vec2 cell=floor(u), f=fract(u), centered=(f-0.5)*period;
 vec2 local=centered;
 if(mode>=0.5&&mode<1.5)local=f*period;
 else if(mode>=1.5)local=centered*(1.0-2.0*mod(cell,2.0));
 vec2 b=min(f,1.0-f)*period;
 return MakerOPL(local,cell,t,length(centered),min(b.x,b.y));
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
  vec2 v20_p5=maker_b336_traveling_segment_pulse_field_2d(maker_uv,vec2(-0.5,0.0),vec2(0.5,0.0),0.0,0.0,1.0,u_n20_line_width,u_n20_pulse_length,u_n20_travel_speed,u_n20_pulse_count,u_n20_base_intensity,u_n20_pulse_intensity_scale,u_n20_edge_softness,u_n20_travel_mode,u_n20_pulse_profile,u_time).pulse_position;
  vec2 v119_p0=maker_opl_eval(maker_uv,vec2(0.0),v20_p5,u_n119_sx,u_n119_sy,u_n119_xy,u_n119_yx,u_n119_px,u_n119_py,u_n119_rotation,u_n119_mode).local;
  vec2 v69_p0=maker_polar_warp(v119_p0,vec2(0.0),0.0,u_n69_amplitude,u_n69_primary_frequency,u_n69_secondary_frequency,u_n69_primary_speed,u_n69_secondary_speed,u_n69_reference_radius,u_n69_exponent,u_n69_phase,u_time).warped_position;
  vec2 v11_p0=maker_iterative_coordinate_fold_2d(v69_p0,u_time,v119_p0,u_n11_iterations,u_n11_iteration_scale,u_n11_rotation,u_n11_speed,u_n11_fold_mode,u_n11_period,u_n11_symmetry,u_n11_sectors,u_n11_twist,u_n11_frequency,u_n11_response,u_n11_width,u_n11_exponent,u_n11_gain).folded;
  vec3 v42_p0=maker_n_birefringent_retardation_color(v11_p0,u_n42_thickness_nm,u_n42_thickness_gradient,u_n42_birefringence,u_n42_axis_angle,u_n42_axis_gradient,u_n42_analyzer_angle,u_n42_red_nm,u_n42_green_nm,u_n42_blue_nm).retardation_color;
  fragColor=vec4(clamp(v42_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
