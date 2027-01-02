#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Tornadic Vortices Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Moving Source Wavefront Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Toroidal Helical Coordinate Warp 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":45,"module_id":"screenshaver.volumetrics.tornadic_vortices_field_3d","name":"Tornadic Vortices Field 3D"},{"id":61,"module_id":"screenshaver.dynamics.moving_source_wavefront_accumulation_2d","name":"Moving Source Wavefront Accumulation 2D"},{"id":89,"module_id":"screenshaver.coordinates.toroidal_helical_coordinate_warp_3d","name":"Toroidal Helical Coordinate Warp 3D"}],"connections":[{"from":{"node":45,"id":"warped","name":"Warped Position","ty":"vec3"},"to":{"node":89,"id":"center","name":"Center","ty":"vec3"}},{"from":{"node":61,"id":"color","name":"Accumulated Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":89,"id":"twisted_cross_section","name":"Twisted Cross Section","ty":"vec2"},"to":{"node":61,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n45_height = 1e0;
const float u_n45_foot = 9.5e-2;
const float u_n45_top = 3.8e-1;
const float u_n45_speed = 1e0;
const float u_n45_lean = 7.2e-2;
const float u_n45_turbulence = 8.5e-1;
const float u_n45_count = 4e0;
const float u_n45_scale = 4.6e-2;
const float u_n45_gain = 6.9e-1;
const float u_n45_warp = 8.5e-1;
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
const vec3 u_n61_young_color = vec3(5.8293235e-1,1.379817e-1,4.068148e-2);
const vec3 u_n61_middle_color = vec3(4.5832768e-2,1.1753291e-2,5.0464195e-1);
const vec3 u_n61_old_color = vec3(2.681923e-2,7.650505e-1,7.589344e-2);
const float u_n89_major_radius = 1e0;
const float u_n89_helical_twist_count = 2e0;
const float u_n89_twist_phase = 0e0;
const float u_n89_twist_animation_speed = 5e-1;
const float u_n89_major_angular_flow_speed = 2e-1;
const float u_n89_cross_section_scale = 1e0;
const float u_n89_radial_pulse_amplitude = 0e0;
const float u_n89_radial_pulse_frequency = 1e0;
const float u_n89_radial_pulse_speed = 5e-1;
const float u_n89_warp_strength = 1e0;
const float u_n89_toroidal_axis = 0e0;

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
#if __VERSION__ < 130
float maker_tornado_hash(ivec3 cell) {
    vec3 q = fract(vec3(cell) * vec3(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 19.19);
    return fract((q.x + q.y) * q.z);
}
#else
float maker_tornado_hash(ivec3 cell) {
    uvec3 u = uvec3(cell);
    uint k = u.x * 1597334677u ^ u.y * 3812015801u ^ u.z * 2798796415u;
    k = (k ^ (k >> 16u)) * 2246822519u;
    return float(k >> 8u) / 16777216.0;
}
#endif

float maker_tornado_noise(vec3 p) {
    ivec3 i = ivec3(floor(p));
    vec3 f = fract(p);
    f = f*f*(3.0-2.0*f);
    float a = mix(maker_tornado_hash(i), maker_tornado_hash(i+ivec3(1,0,0)), f.x);
    float b = mix(maker_tornado_hash(i+ivec3(0,1,0)), maker_tornado_hash(i+ivec3(1,1,0)), f.x);
    float c = mix(maker_tornado_hash(i+ivec3(0,0,1)), maker_tornado_hash(i+ivec3(1,0,1)), f.x);
    float d = mix(maker_tornado_hash(i+ivec3(0,1,1)), maker_tornado_hash(i+ivec3(1,1,1)), f.x);
    return mix(mix(a,b,f.y), mix(c,d,f.y), f.z);
}

vec2 maker_tornado_rotate(vec2 p, float a) {
    float c = cos(a), s = sin(a);
    return mat2(c,s,-s,c)*p;
}

vec2 maker_tornado_center(float h, float t, float lean) {
    return lean * vec2(sin(4.7*h + 0.24*t), cos(3.4*h - 0.29*t)) * (0.32 + 0.68*h);
}

float maker_tornado_radius(float h, float foot, float top) {
    return mix(foot,top,smoothstep(0.02,0.94,h));
}

float maker_tornado_density(vec3 p, float time, float height, float foot, float top,
                            float speed, float lean, float turbulence,
                            float countValue, float subScale, float subGain) {
    float h = p.y / height + 0.5;
    if (h <= 0.0 || h >= 1.0) return 0.0;
    float t = time * speed;
    float nominal = maker_tornado_radius(h, foot, top);
    vec2 q = p.xz - maker_tornado_center(h,t,lean);
    float bound = nominal * 1.45 + subScale * 2.2 + 0.055;
    float radiusSquared = dot(q,q);
    if (radiusSquared > bound*bound) return 0.0;

    vec2 rotating = maker_tornado_rotate(q, t * (1.35 - 0.55*h) - h*4.4);
    vec3 samplePoint = vec3(rotating * 12.0, 5.0*h - 0.26*t);
    float broad = maker_tornado_noise(samplePoint);
    float detail = maker_tornado_noise(2.17*samplePoint + vec3(7.1,3.2,11.5));
    q += 0.045 * turbulence * vec2(broad - 0.5, detail - 0.5);
    float r = length(q);
    float angle = abs(q.x) < 0.000001 ? sign(q.y)*1.570796327 : atan(q.y,q.x);
    float radius = nominal * (1.0 + turbulence * (0.33*(broad - 0.5) + 0.13*(detail - 0.5)));
    float width = 0.025 + 0.17 * nominal;
    float band = (r-radius) / width;
    float ribbons = 0.58 + 0.42*cos(7.0*angle + 10.0*h - (2.8 - 0.8*h)*t + 4.5*broad);
    float primary = exp(-band*band) * mix(0.88, ribbons, turbulence*0.82);
    float smaller = 0.0;
    int count = int(clamp(floor(countValue + 0.5),0.0,8.0));
    if (subGain > 0.0 && count > 0) {
        for (int i=0; i<8; ++i) {
            if (i >= count) break;
            float index = float(i);
            float phase = 6.2831853 * index / float(count) + 3.2*h - 2.1*t
                        + 0.16*sin(11.0*h + index*2.9);
            vec2 axis = vec2(cos(phase),sin(phase));
            vec2 s = q - axis * nominal * (0.79 + 0.19*sin(index*4.37 + 4.0*h));
            float subRadius = subScale * (0.64 + 0.29*h + 0.13*sin(t*1.3 + index*3.7));
            float subBand = (length(s)-subRadius) / max(0.007,0.53*subRadius);
            float breakup = 0.48 + 0.52*smoothstep(0.06,0.91,detail + 0.22*sin(index*2.45 + 12.0*h));
            smaller += exp(-subBand*subBand) * breakup;
        }
    }
    float vertical = smoothstep(0.0,0.12,h) * (1.0-smoothstep(0.82,1.0,h));
    float radialFade = 1.0-smoothstep(0.86*bound,bound,sqrt(radiusSquared));
    return 2.0 * vertical * radialFade * (primary + subGain*smaller) * mix(0.78,1.27,detail);
}

vec3 maker_tornado_warp(vec3 p, float time, float height, float foot, float top,
                        float speed, float lean, float turbulence, float amount) {
    float h = p.y / height + 0.5;
    if (h <= 0.0 || h >= 1.0 || amount == 0.0) return p;
    float t = time * speed;
    vec2 center = maker_tornado_center(h,t,lean);
    vec2 q = p.xz - center;
    float r = length(q);
    float radius = maker_tornado_radius(h,foot,top);
    float envelope = smoothstep(0.0,0.14,h) * (1.0-smoothstep(0.83,1.0,h))
                   * (1.0-smoothstep(radius,radius*2.0 + 0.04,r));
    if (envelope <= 0.0) return p;
    float wobble = maker_tornado_noise(vec3(q*10.0,4.8*h-0.22*t))-0.5;
    float k = amount * envelope;
    vec2 twisted = maker_tornado_rotate(q, k * (4.4*h + 1.45*sin(2.6*h-1.3*t) + 1.1*turbulence*wobble));
    vec2 horizontal = twisted * mix(1.0, clamp(0.23/radius,0.44,2.9), k) + center * (1.0-k);
    return vec3(horizontal.x,p.y,horizontal.y);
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

struct MakerB362ToroidalHelicalCoordinateWarp3D {vec3 warped_position;vec2 cross_section_coordinates;vec2 twisted_cross_section;float major_angle;float minor_angle;float tube_radial_distance;float helical_phase;vec3 displacement;};
MakerB362ToroidalHelicalCoordinateWarp3D maker_b362_toroidal_helical_coordinate_warp_3d(vec3 position,vec3 center,float time_offset,float strength_multiplier,float major_radius,float helical_twist_count,float twist_phase,float twist_animation_speed,float major_angular_flow_speed,float cross_section_scale,float radial_pulse_amplitude,float radial_pulse_frequency,float radial_pulse_speed,float warp_strength,float toroidal_axis,float tm){
vec3 p=position-center;if(toroidal_axis>.5)p=toroidal_axis<1.5?p.yzx:p.zxy;float r=length(p.xy),a=r>1e-8?atan(p.y,p.x):0.,t=tm+time_offset;vec2 q=vec2(r-major_radius,p.z);float b=length(q)>1e-8?atan(q.y,q.x):0.,phase=round(helical_twist_count)*a+radians(twist_phase)+t*twist_animation_speed;vec2 v=mat2(cos(phase),sin(phase),-sin(phase),cos(phase))*q*cross_section_scale*(1.+radial_pulse_amplitude*sin(round(radial_pulse_frequency)*a+t*radial_pulse_speed));float ang=a+t*major_angular_flow_speed;vec3 outp=vec3((major_radius+v.x)*vec2(cos(ang),sin(ang)),v.y);if(toroidal_axis>.5)outp=toroidal_axis<1.5?outp.zxy:outp.yzx;vec3 d=(outp+center-position)*clamp(warp_strength*strength_multiplier,0.,1.);return MakerB362ToroidalHelicalCoordinateWarp3D(position+d,q,v,a,b,length(q),phase,d);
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
  vec3 v45_p1=maker_tornado_warp(vec3(maker_uv,0.0), u_time, u_n45_height, u_n45_foot, u_n45_top, u_n45_speed, u_n45_lean, u_n45_turbulence, u_n45_warp);
  vec2 v89_p2=maker_b362_toroidal_helical_coordinate_warp_3d(vec3(maker_uv,0.0),v45_p1,0.0,1.0,u_n89_major_radius,u_n89_helical_twist_count,u_n89_twist_phase,u_n89_twist_animation_speed,u_n89_major_angular_flow_speed,u_n89_cross_section_scale,u_n89_radial_pulse_amplitude,u_n89_radial_pulse_frequency,u_n89_radial_pulse_speed,u_n89_warp_strength,u_n89_toroidal_axis,u_time).twisted_cross_section;
  vec3 v61_p0=maker_mswf2_sample(v89_p2,vec2(0.0),u_time,u_n61_mode,u_n61_amplitude,u_n61_aspect,u_n61_path_frequency,u_n61_harmonic_ratio,u_n61_path_phase,u_n61_path_rotation,u_n61_emission_rate,u_n61_max_fronts,u_n61_lifetime,u_n61_expansion,u_n61_initial_radius,u_n61_core_width,u_n61_halo_width,u_n61_halo_strength,u_n61_attack,u_n61_release,u_n61_gain,u_n61_young_color,u_n61_middle_color,u_n61_old_color).color;
  fragColor=vec4(clamp(v61_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
