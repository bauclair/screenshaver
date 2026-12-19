#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Oblique Periodic Lattice Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Log Polar Mapping — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Moving Source Wavefront Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":12,"module_id":"screenshaver.coordinates.oblique_periodic_lattice_coordinates_2d","name":"Oblique Periodic Lattice Coordinates 2D"},{"id":55,"module_id":"screenshaver.coordinates.log_polar_mapping","name":"Log Polar Mapping"},{"id":135,"module_id":"screenshaver.dynamics.moving_source_wavefront_accumulation_2d","name":"Moving Source Wavefront Accumulation 2D"}],"connections":[{"from":{"node":12,"id":"local","name":"Local Coordinates","ty":"vec2"},"to":{"node":135,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":55,"id":"polar","name":"Log Radius / Angle","ty":"vec2"},"to":{"node":12,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":135,"id":"color","name":"Accumulated Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n12_sx = 1e0;
const float u_n12_sy = 1e0;
const float u_n12_xy = 5e-1;
const float u_n12_yx = 5e-1;
const float u_n12_px = 1e0;
const float u_n12_py = 1e0;
const float u_n12_rotation = 0e0;
const float u_n12_mode = 0e0;
const float u_n55_radius_floor = 1e-3;
const float u_n135_mode = 1e0;
const float u_n135_amplitude = 3.2e-1;
const float u_n135_aspect = 7e-1;
const float u_n135_path_frequency = 4e-1;
const float u_n135_harmonic_ratio = 2e0;
const float u_n135_path_phase = 0e0;
const float u_n135_path_rotation = 2.5e1;
const float u_n135_emission_rate = 8e0;
const float u_n135_max_fronts = 2.4e1;
const float u_n135_lifetime = 9.002771e0;
const float u_n135_expansion = 2.8e-1;
const float u_n135_initial_radius = 2.5e-2;
const float u_n135_core_width = 1.2e-2;
const float u_n135_halo_width = 4.5e-2;
const float u_n135_halo_strength = 4e-1;
const float u_n135_attack = 8e-2;
const float u_n135_release = 4e-1;
const float u_n135_gain = 1e0;
const vec3 u_n135_young_color = vec3(2.9057178e-1,7.881165e-1,1.2324687e-1);
const vec3 u_n135_middle_color = vec3(6.3220024e-1,7.594871e-2,3.711435e-1);
const vec3 u_n135_old_color = vec3(3.4756678e-1,8.767601e-1,9.625533e-1);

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
vec2 maker_log_polar(vec2 p,float radius_floor){float r=max(length(p),max(radius_floor,0.000001));return vec2(log(r),atan(p.y,p.x));}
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
  vec2 v55_p0=maker_log_polar(maker_uv,u_n55_radius_floor);
  vec2 v12_p0=maker_opl_eval(v55_p0,vec2(0.0),vec2(0.0),u_n12_sx,u_n12_sy,u_n12_xy,u_n12_yx,u_n12_px,u_n12_py,u_n12_rotation,u_n12_mode).local;
  vec3 v135_p0=maker_mswf2_sample(maker_uv,v12_p0,u_time,u_n135_mode,u_n135_amplitude,u_n135_aspect,u_n135_path_frequency,u_n135_harmonic_ratio,u_n135_path_phase,u_n135_path_rotation,u_n135_emission_rate,u_n135_max_fronts,u_n135_lifetime,u_n135_expansion,u_n135_initial_radius,u_n135_core_width,u_n135_halo_width,u_n135_halo_strength,u_n135_attack,u_n135_release,u_n135_gain,u_n135_young_color,u_n135_middle_color,u_n135_old_color).color;
  fragColor=vec4(clamp(v135_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
