#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Oblique Periodic Lattice Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Coordinate Fold 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * RGB Channel Remap — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Moving Source Wavefront Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rectangular Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":11,"module_id":"screenshaver.coordinates.oblique_periodic_lattice_coordinates_2d","name":"Oblique Periodic Lattice Coordinates 2D"},{"id":18,"module_id":"screenshaver.coordinates.iterative_coordinate_fold_2d","name":"Iterative Coordinate Fold 2D"},{"id":30,"module_id":"screenshaver.color.rgb_channel_remap","name":"RGB Channel Remap"},{"id":61,"module_id":"screenshaver.dynamics.moving_source_wavefront_accumulation_2d","name":"Moving Source Wavefront Accumulation 2D"},{"id":67,"module_id":"screenshaver.coordinates.rectangular_grid_coordinates_2d","name":"Rectangular Grid Coordinates 2D"}],"connections":[{"from":{"node":11,"id":"transformed","name":"Transformed Coordinates","ty":"vec2"},"to":{"node":61,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":18,"id":"folded","name":"Folded Position","ty":"vec2"},"to":{"node":61,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":30,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":61,"id":"color","name":"Accumulated Color","ty":"vec3"},"to":{"node":30,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":67,"id":"center","name":"Cell Center","ty":"vec2"},"to":{"node":18,"id":"center","name":"Fold Center","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n11_sx = 1e0;
const float u_n11_sy = 1e0;
const float u_n11_xy = 5e-1;
const float u_n11_yx = 5e-1;
const float u_n11_px = 1e0;
const float u_n11_py = 1e0;
const float u_n11_rotation = 0e0;
const float u_n11_mode = 0e0;
const float u_n18_iterations = 6e0;
const float u_n18_iteration_scale = 1.5e0;
const float u_n18_rotation = 1.5e1;
const float u_n18_speed = 2e-1;
const float u_n18_fold_mode = 2e0;
const float u_n18_period = 1e0;
const float u_n18_symmetry = 0e0;
const float u_n18_sectors = 6e0;
const float u_n18_twist = 0e0;
const float u_n18_frequency = 3e0;
const float u_n18_response = 0e0;
const float u_n18_width = 1e-1;
const float u_n18_exponent = 2e0;
const float u_n18_gain = 1e0;
const vec3 u_n30_red = vec3(1.8976927e-1,1.5955636e-1,6.530494e-1);
const vec3 u_n30_green = vec3(4.3651554e-1,1.5955636e-1,6.530494e-1);
const vec3 u_n30_blue = vec3(1.5955636e-1,3.7609e-1,6.530494e-1);
const float u_n30_intensity = 1e0;
const float u_n61_mode = 1e0;
const float u_n61_amplitude = 3.2e-1;
const float u_n61_aspect = 7e-1;
const float u_n61_path_frequency = 4e-1;
const float u_n61_harmonic_ratio = 2e0;
const float u_n61_path_phase = 0e0;
const float u_n61_path_rotation = 2.5e1;
const float u_n61_emission_rate = 8e0;
const float u_n61_max_fronts = 2.4e1;
const float u_n61_lifetime = 2.2e0;
const float u_n61_expansion = 2.8e-1;
const float u_n61_initial_radius = 2.5e-2;
const float u_n61_core_width = 1.2e-2;
const float u_n61_halo_width = 4.5e-2;
const float u_n61_halo_strength = 4e-1;
const float u_n61_attack = 8e-2;
const float u_n61_release = 4e-1;
const float u_n61_gain = 1e0;
const vec3 u_n61_young_color = vec3(5.321019e-1,5.321019e-1,5.321019e-1);
const vec3 u_n61_middle_color = vec3(3.2942834e-1,3.2942834e-1,3.2942834e-1);
const vec3 u_n61_old_color = vec3(1.2675476e-1,1.2675476e-1,1.2675476e-1);
const float u_n67_cell_width = 1e-1;
const float u_n67_cell_height = 1e-1;
const float u_n67_gap_x = 1e-1;
const float u_n67_gap_y = 1e-1;
const float u_n67_softness = 1e-2;
const float u_n67_offset_x = 0e0;
const float u_n67_offset_y = 0e0;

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
// Independent analytical emission history. No buffers or texture sampling.
struct MakerMswf2Result {
    vec3 color;
    float intensity;
    float core;
    float halo;
    float mask;
    float mean_age;
    float nearest;
};

bool maker_mswf2_valid(vec2 p, float t) {
#if __VERSION__ >= 130
    if (any(isnan(p)) || isnan(t)) return false;
#endif
    return all(lessThanEqual(abs(p),vec2(1e5))) && abs(t)<=1e6;
}

vec2 maker_mswf2_path(vec2 center, float t, float mode, float amplitude,
                      float aspect, float frequency, float ratio,
                      float phase, float rotation) {
    const float tau=6.283185307179586;
    float cycles=t*clamp(frequency,-4.0,4.0);
    float a=tau*fract(cycles)+radians(clamp(phase,-180.0,180.0));
    float x=cos(a), y=sin(a);
    if (mode>=2.5) {
        y=0.0;
    } else if (mode>=1.5) {
        // Reduce X and Y phases separately, so noninteger ratios remain continuous.
        y=clamp(aspect,0.1,3.0)*sin(tau*fract(cycles*clamp(ratio,0.25,8.0))+radians(clamp(phase,-180.0,180.0)));
    } else if (mode>=0.5) {
        y*=clamp(aspect,0.1,3.0);
    }
    float angle=radians(clamp(rotation,-180.0,180.0));
    float c=cos(angle), s=sin(angle);
    return center+clamp(amplitude,0.0,2.0)*vec2(c*x-s*y,s*x+c*y);
}

vec2 maker_mswf2_source(vec2 center, float t, float mode, float amplitude,
                        float aspect, float frequency, float ratio, float phase,
                        float rotation) {
    if (!maker_mswf2_valid(center,t)) return vec2(0.0);
    return maker_mswf2_path(center,t,mode,amplitude,aspect,frequency,ratio,phase,rotation);
}

float maker_mswf2_profile(float distanceToFront, float halfWidth) {
    // Compact polynomial with zero value and slope at the support boundary.
    float x=clamp(distanceToFront/max(halfWidth,0.0001),0.0,1.0);
    return (1.0-x)*(1.0-x)*(1.0+2.0*x);
}

vec3 maker_mswf2_tint(float phase,vec3 young,vec3 middle,vec3 old) {
    if (phase<0.5) return mix(young,middle,smoothstep(0.0,0.5,phase));
    return mix(middle,old,smoothstep(0.5,1.0,phase));
}

MakerMswf2Result maker_mswf2_sample(vec2 p,vec2 center,float t,
    float mode,float amplitude,float aspect,float pathFrequency,float ratio,
    float pathPhase,float pathRotation,float emissionRate,float maxFronts,
    float life,float expansion,float initialRadius,float coreWidth,float haloWidth,
    float haloStrength,float attack,float release,float gain,
    vec3 youngColor,vec3 middleColor,vec3 oldColor) {
    MakerMswf2Result result=MakerMswf2Result(vec3(0.0),0.0,0.0,0.0,0.0,0.0,-1.0);
    if (!maker_mswf2_valid(p,t)||!maker_mswf2_valid(center,t)) return result;
    float rate=clamp(emissionRate,0.25,32.0);
    int count=int(clamp(floor(maxFronts+0.5),1.0,48.0));
    // Age window is shortened when the emission-rate/count budget is exhausted.
    // The oldest active event therefore fades before it leaves the bounded loop.
    float duration=min(clamp(life,0.05,12.0),float(count)/rate);
    float ticks=t*rate;
    float eventIndex=floor(ticks);
    float partial=fract(ticks);
    float core=max(clamp(coreWidth,0.001,0.2),0.001);
    float haloExtra=clamp(haloWidth,0.0,0.35);
    float haloReach=core+haloExtra;
    float haloGain=clamp(haloStrength,0.0,4.0);
    float attackFraction=clamp(attack,0.01,0.5);
    float releaseFraction=clamp(release,0.01,0.95);
    float ageSum=0.0;
    float weightSum=0.0;
    float localGain=clamp(gain,0.0,8.0);
    for (int i=0;i<48;++i) {
        if (i>=count) break;
        float age=(partial+float(i))/rate;
        if (age>=duration) break;
        float normalizedAge=age/duration;
        // Quantized birth time, not the present emitter position.
        float emittedAt=(eventIndex-float(i))/rate;
        vec2 emittedCenter=maker_mswf2_path(center,emittedAt,mode,amplitude,
            aspect,pathFrequency,ratio,pathPhase,pathRotation);
        float radius=clamp(initialRadius,0.0,1.0)+age*clamp(expansion,0.0,3.0);
        float distanceToFront=abs(length(p-emittedCenter)-radius);
        if (result.nearest<0.0||distanceToFront<result.nearest) result.nearest=distanceToFront;
        float envelope=smoothstep(0.0,attackFraction,normalizedAge)*
            (1.0-smoothstep(1.0-releaseFraction,1.0,normalizedAge));
        float coreProfile=maker_mswf2_profile(distanceToFront,core);
        float haloProfile=haloExtra>0.0?maker_mswf2_profile(distanceToFront,haloReach)*haloGain:0.0;
        float cw=envelope*coreProfile;
        float hw=envelope*haloProfile;
        float weight=cw+hw;
        result.core+=cw*localGain;
        result.halo+=hw*localGain;
        result.mask=max(result.mask,cw);
        result.color+=clamp(maker_mswf2_tint(normalizedAge,youngColor,middleColor,oldColor),vec3(0.0),vec3(1.0))*weight*localGain;
        ageSum+=normalizedAge*weight;
        weightSum+=weight;
    }
    result.intensity=result.core+result.halo;
    result.mean_age=weightSum>0.0?ageSum/weightSum:0.0;
    return result;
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
  vec2 v11_p2=maker_opl_eval(maker_uv,vec2(0.0),vec2(0.0),u_n11_sx,u_n11_sy,u_n11_xy,u_n11_yx,u_n11_px,u_n11_py,u_n11_rotation,u_n11_mode).transformed;
  vec2 v67_p2=maker_rect_grid_center(maker_uv,vec2(u_n67_cell_width,u_n67_cell_height),vec2(u_n67_offset_x,u_n67_offset_y));
  vec2 v18_p0=maker_iterative_coordinate_fold_2d(maker_uv,u_time,v67_p2,u_n18_iterations,u_n18_iteration_scale,u_n18_rotation,u_n18_speed,u_n18_fold_mode,u_n18_period,u_n18_symmetry,u_n18_sectors,u_n18_twist,u_n18_frequency,u_n18_response,u_n18_width,u_n18_exponent,u_n18_gain).folded;
  vec3 v61_p0=maker_mswf2_sample(v11_p2,v18_p0,u_time,u_n61_mode,u_n61_amplitude,u_n61_aspect,u_n61_path_frequency,u_n61_harmonic_ratio,u_n61_path_phase,u_n61_path_rotation,u_n61_emission_rate,u_n61_max_fronts,u_n61_lifetime,u_n61_expansion,u_n61_initial_radius,u_n61_core_width,u_n61_halo_width,u_n61_halo_strength,u_n61_attack,u_n61_release,u_n61_gain,u_n61_young_color,u_n61_middle_color,u_n61_old_color).color;
  vec3 v30_p0=(u_n30_intensity*((v61_p0).r*u_n30_red+(v61_p0).g*u_n30_green+(v61_p0).b*u_n30_blue));
  fragColor=vec4(clamp(v30_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
