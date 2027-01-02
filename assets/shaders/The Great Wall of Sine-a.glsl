#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Marbling Tine and Comb Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Oblique Periodic Lattice Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Joukowski Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Moving Source Wavefront Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":88,"module_id":"screenshaver.coordinates.marbling_tine_and_comb_warp_2d","name":"Marbling Tine and Comb Warp 2D"},{"id":102,"module_id":"screenshaver.coordinates.oblique_periodic_lattice_coordinates_2d","name":"Oblique Periodic Lattice Coordinates 2D"},{"id":146,"module_id":"screenshaver.coordinates.joukowski_coordinate_transformation_2d","name":"Joukowski Coordinate Transformation 2D"},{"id":151,"module_id":"screenshaver.dynamics.moving_source_wavefront_accumulation_2d","name":"Moving Source Wavefront Accumulation 2D"}],"connections":[{"from":{"node":88,"id":"warped","name":"Warped Position","ty":"vec2"},"to":{"node":102,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":102,"id":"transformed","name":"Transformed Coordinates","ty":"vec2"},"to":{"node":151,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":146,"id":"transformed","name":"Transformed","ty":"vec2"},"to":{"node":102,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":151,"id":"color","name":"Accumulated Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n88_mode = 1e0;
const float u_n88_direction = 0e0;
const float u_n88_orientation = 9e1;
const float u_n88_length = 2.8e-1;
const float u_n88_strength = 1e0;
const float u_n88_spacing = 1.2e-1;
const float u_n88_width = 9e-2;
const float u_n88_profile = 0e0;
const float u_n88_offset = 5e-1;
const float u_n88_secondary = -6.5e-1;
const float u_n88_bend_amplitude = 9e-2;
const float u_n88_bend_frequency = 2e0;
const float u_n88_bend_phase = 0e0;
const float u_n88_speed = 0e0;
const float u_n102_sx = 1e0;
const float u_n102_sy = 1e0;
const float u_n102_xy = 5e-1;
const float u_n102_yx = 5e-1;
const float u_n102_px = 1e0;
const float u_n102_py = 1e0;
const float u_n102_rotation = 0e0;
const float u_n102_mode = 0e0;
const float u_n146_scale = 1e0;
const float u_n146_radius = 2e-1;
const float u_n151_mode = 1e0;
const float u_n151_amplitude = 3.2e-1;
const float u_n151_aspect = 7e-1;
const float u_n151_path_frequency = 4e-1;
const float u_n151_harmonic_ratio = 2e0;
const float u_n151_path_phase = 0e0;
const float u_n151_path_rotation = 2.5e1;
const float u_n151_emission_rate = 8e0;
const float u_n151_max_fronts = 2.4e1;
const float u_n151_lifetime = 2.2e0;
const float u_n151_expansion = 2.8e-1;
const float u_n151_initial_radius = 2.5e-2;
const float u_n151_core_width = 1.2e-2;
const float u_n151_halo_width = 4.5e-2;
const float u_n151_halo_strength = 4e-1;
const float u_n151_attack = 8e-2;
const float u_n151_release = 4e-1;
const float u_n151_gain = 1e0;
const vec3 u_n151_young_color = vec3(6.6968954e-1,9.670204e-2,5.6529284e-1);
const vec3 u_n151_middle_color = vec3(1.3891266e-1,2.8880972e-1,7.752628e-1);
const vec3 u_n151_old_color = vec3(4.1968063e-2,3.4086484e-1,9.760987e-1);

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
// Area-preserving shear composed with an optional invertible sinusoidal bend.
// The stroke field depends only on the transverse coordinate in bent space.
struct MakerMarbleCombResult {
    vec2 warped;
    vec2 displacement;
    float influence;
};

bool maker_mcomb_valid(vec2 p,float t) {
#if __VERSION__ >= 130
    if(any(isnan(p))||isnan(t)) return false;
#endif
    return all(lessThanEqual(abs(p),vec2(1e5))) && abs(t)<=1e6;
}

float maker_mcomb_profile(float distanceToTine,float width,float profile) {
    float x=clamp(abs(distanceToTine)/max(width,0.0001),0.0,1.0);
    float y=1.0-x;
    float q=1.0-x*x;
    if(profile>=1.5) return q*q;
    if(profile>=0.5) return exp(-4.0*x*x)*q*q;
    return y*y*(1.0+2.0*x);
}

vec2 maker_mcomb_row(float v,float spacing,float width,float profile,float alternating) {
    // With support radius <= 2 spacings, the five nearest indices suffice.
    float s=max(spacing,0.005);
    float w=min(width,2.0*s);
    float nearest=floor(v/s+0.5);
    float total=0.0,weight=0.0;
    for(int i=-2;i<=2;++i) {
        float index=nearest+float(i);
        float response=maker_mcomb_profile(v-index*s,w,profile);
        total+=response*(alternating>0.5?(mod(index,2.0)<0.5?1.0:-1.0):1.0);
        weight+=response;
    }
    return vec2(total,weight);
}

float maker_mcomb_bend(float u,float amplitude,float frequency,float phase) {
    return amplitude*sin(6.283185307179586*fract(u*frequency)+radians(phase));
}

MakerMarbleCombResult maker_mcomb_eval(vec2 p,vec2 center,float t,float progress,
    float mode,float direction,float orientation,float lengthRaw,float strength,
    float spacingRaw,float widthRaw,float profile,float offset,float secondary,
    float bendAmplitude,float bendFrequency,float bendPhase,float speed) {
    MakerMarbleCombResult result=MakerMarbleCombResult(vec2(0.0),vec2(0.0),0.0);
    if(!maker_mcomb_valid(p,t)||!maker_mcomb_valid(center,t)) return result;
#if __VERSION__ >= 130
    if(isnan(progress)) return result;
#endif
    float angle=radians(clamp(orientation,-180.0,180.0));
    vec2 axis=vec2(cos(angle),sin(angle)),normal=vec2(-axis.y,axis.x);
    vec2 q=p-center;
    float u=dot(q,axis),v=dot(q,normal);
    float spacing=clamp(spacingRaw,0.005,1.0);
    float width=clamp(widthRaw,0.001,1.0);
    float amp=clamp(bendAmplitude,0.0,1.0);
    float freq=clamp(bendFrequency,0.0,12.0);
    float ph=clamp(bendPhase,-180.0,180.0);
    bool curved=mode>=3.5;
    float flatV=v-(curved?maker_mcomb_bend(u,amp,freq,ph):0.0);
    vec2 response=vec2(0.0);
    if(mode<0.5||(mode>=3.5&&mode<4.5)) {
        response=vec2(maker_mcomb_profile(flatV,width,profile));
    } else if(mode>=2.5&&mode<3.5) {
        vec2 first=maker_mcomb_row(flatV,spacing,width,profile,0.0);
        vec2 second=maker_mcomb_row(flatV-clamp(offset,0.0,1.0)*spacing,spacing,width,profile,0.0);
        float s=clamp(secondary,-2.0,2.0);
        response=vec2(first.x+s*second.x,first.y+abs(s)*second.y);
    } else {
        response=maker_mcomb_row(flatV,spacing,width,profile,(mode>=1.5&&mode<2.5)?1.0:0.0);
    }
    float animation=1.0;
    if(abs(speed)>0.0) animation=0.5-0.5*cos(6.283185307179586*fract(t*clamp(abs(speed),0.0,2.0)));
    float travel=clamp(lengthRaw,0.0,2.0)*clamp(strength,-2.0,2.0)*clamp(progress,0.0,1.0)*animation;
    float targetU=u+(direction<0.5?-1.0:1.0)*travel*response.x;
    float targetV=flatV+(curved?maker_mcomb_bend(targetU,amp,freq,ph):0.0);
    result.warped=center+axis*targetU+normal*targetV;
    result.displacement=result.warped-p;
    result.influence=clamp(response.y,0.0,1.0);
    return result;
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
struct MakerJ_joukowski_coordinate_transformation_2d {vec2 transformed; vec2 derivative; float local_scale; float valid;};
MakerJ_joukowski_coordinate_transformation_2d maker_joukowski_coordinate_transformation_2d(vec2 position,vec2 center,float scale,float radius){
vec2 z=(position-center)*scale;float d=dot(z,z),a=radius*radius;if(any(isnan(z))||any(isinf(z))||d>1e12)return MakerJ_joukowski_coordinate_transformation_2d(vec2(0.),vec2(0.),0.,0.);if(a==0.)return MakerJ_joukowski_coordinate_transformation_2d(z,vec2(scale,0.),scale,1.);if(d<1e-12)return MakerJ_joukowski_coordinate_transformation_2d(vec2(0.),vec2(0.),0.,0.);vec2 inv=vec2(z.x,-z.y)/d;vec2 deriv=scale*(vec2(1.,0.)-a*vec2(inv.x*inv.x-inv.y*inv.y,2.*inv.x*inv.y));return MakerJ_joukowski_coordinate_transformation_2d(z+a*inv,deriv,length(deriv),1.);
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
  vec2 v146_p0=maker_joukowski_coordinate_transformation_2d(maker_uv-vec2(0.5),vec2(0.),u_n146_scale,u_n146_radius).transformed;
  vec2 v88_p0=maker_mcomb_eval(maker_uv,vec2(0.0),u_time,1.0,u_n88_mode,u_n88_direction,u_n88_orientation,u_n88_length,u_n88_strength,u_n88_spacing,u_n88_width,u_n88_profile,u_n88_offset,u_n88_secondary,u_n88_bend_amplitude,u_n88_bend_frequency,u_n88_bend_phase,u_n88_speed).warped;
  vec2 v102_p2=maker_opl_eval(v146_p0,v88_p0,vec2(0.0),u_n102_sx,u_n102_sy,u_n102_xy,u_n102_yx,u_n102_px,u_n102_py,u_n102_rotation,u_n102_mode).transformed;
  vec3 v151_p0=maker_mswf2_sample(v102_p2,vec2(0.0),u_time,u_n151_mode,u_n151_amplitude,u_n151_aspect,u_n151_path_frequency,u_n151_harmonic_ratio,u_n151_path_phase,u_n151_path_rotation,u_n151_emission_rate,u_n151_max_fronts,u_n151_lifetime,u_n151_expansion,u_n151_initial_radius,u_n151_core_width,u_n151_halo_width,u_n151_halo_strength,u_n151_attack,u_n151_release,u_n151_gain,u_n151_young_color,u_n151_middle_color,u_n151_old_color).color;
  fragColor=vec4(clamp(v151_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
