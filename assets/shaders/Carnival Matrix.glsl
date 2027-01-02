#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spirographic Gear Curve Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * RGB Transfer Function — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Axially Modulated Coordinate Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Modulated Periodic Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":51,"module_id":"screenshaver.geometry.spirographic_gear_curve_field_2d","name":"Spirographic Gear Curve Field 2D"},{"id":98,"module_id":"screenshaver.color.rgb_transfer_function","name":"RGB Transfer Function"},{"id":99,"module_id":"screenshaver.coordinates.axially_modulated_coordinate_warp_2d","name":"Axially Modulated Coordinate Warp 2D"},{"id":154,"module_id":"screenshaver.coordinates.modulated_periodic_coordinates_2d","name":"Modulated Periodic Coordinates 2D"}],"connections":[{"from":{"node":51,"id":"color","name":"Color","ty":"vec3"},"to":{"node":98,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":98,"id":"converted","name":"Converted Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":99,"id":"displacement","name":"Displacement","ty":"vec2"},"to":{"node":154,"id":"phase_offset","name":"Phase Offset","ty":"vec2"}},{"from":{"node":154,"id":"local","name":"Local Coordinate","ty":"vec2"},"to":{"node":51,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n51_family = 0e0;
const float u_n51_fixed_teeth = 7.2e1;
const float u_n51_rolling_teeth = 3e1;
const float u_n51_radius = 1.7136905e-1;
const float u_n51_pen_count = 2.330357e0;
const float u_n51_offset = 9.6e-1;
const float u_n51_offset_step = -2e-1;
const float u_n51_orientation = -8.357143e1;
const float u_n51_phase_step = 3.5357143e1;
const float u_n51_speed = -2.6285713e1;
const float u_n51_counter_rotate = 1e0;
const float u_n51_offset_mod = 0e0;
const float u_n51_pulse = 1.15625e-1;
const float u_n51_pulse_rate = 2.952381e-1;
const float u_n51_trace_mode = 2e0;
const float u_n51_trace_speed = 1.5e-1;
const float u_n51_trail_length = 1e0;
const float u_n51_samples = 4e1;
const float u_n51_width = 1.8e-3;
const float u_n51_softness = 1.5e-3;
const float u_n51_glow = 3.6833334e-1;
const float u_n51_glow_width = 6.0732146e-3;
const float u_n51_intensity = 2.3e0;
const float u_n51_opacity = 8.5e-1;
const float u_n51_palette_cycles = 1.5e0;
const float u_n51_palette_speed = -7.1428716e-4;
const vec3 u_n51_c0 = vec3(7.347873e-2,4.0741885e-1,4.952523e-2);
const vec3 u_n51_c1 = vec3(5.7523467e-2,1.7304063e-2,6.0989755e-1);
const vec3 u_n51_c2 = vec3(7.650188e-1,6.0843647e-2,8.7056406e-2);
const vec3 u_n51_c3 = vec3(4.1375875e-2,3.758367e-1,6.776439e-1);
const float u_n98_mode = 0e0;
const float u_n98_gamma = 2.2e0;
const float u_n98_range = 0e0;
const float u_n99_orientation = -1.4539636e0;
const float u_n99_reference_length = 1e0;
const float u_n99_scale_profile = 0e0;
const float u_n99_scale_strength = -6.8870485e-3;
const float u_n99_scale_exponent = 2e0;
const float u_n99_minimum_scale = 5e-2;
const float u_n99_maximum_scale = 8e0;
const float u_n99_harmonic_amplitude = 1e-1;
const float u_n99_harmonic_frequency = 4e0;
const float u_n99_animation_speed = 1e0;
const float u_n99_axial_envelope = 0e0;
const float u_n154_x_frequency = 3e0;
const float u_n154_y_frequency = 3e0;
const float u_n154_x_phase = 0e0;
const float u_n154_y_phase = 0e0;
const float u_n154_convention = 0e0;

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
// Closed circular gear roulette, using a sampled fundamental motif and its
// exact rotation group. Segment distances include the nearest replica, not
// merely the nearest sampled vertex.
struct MakerSpiroResult { vec3 color; float mask; float distance; float progress; };
const float MAKER_SPIRO_TAU = 6.283185307179586;
vec2 maker_spiro_unit(float a) { return vec2(cos(a), sin(a)); }
vec2 maker_spiro_rot(vec2 p, float a) {
    vec2 u = maker_spiro_unit(a);
    return vec2(u.x*p.x-u.y*p.y,u.y*p.x+u.x*p.y);
}
float maker_spiro_angle(vec2 p) {
    return dot(p,p)>1e-16 ? atan(p.y,p.x) : 0.0;
}
// Extended Euclid: rolling/g * inverse = 1 mod fixed/g.
void maker_spiro_group(int fixedGear, int rollingGear, out int count, out int inverse) {
    int a=fixedGear, b=rollingGear, x=0, y=1;
    for(int k=0;k<16;k++) {
        if(b==0) break;
        int q=a/b, r=a-q*b, z=x-q*y;
        a=b; b=r; x=y; y=z;
    }
    count=fixedGear/a;
    inverse=int(mod(float(x),float(count)));
}
void maker_spiro_candidate(vec2 p, vec2 a, vec2 e, float invLen,
    float sector, float k, int count, int inverse, float u0, float u1,
    inout float best, inout float progress) {
    vec2 q=maker_spiro_rot(p,-sector*k);
    float h=clamp(dot(q-a,e)*invLen,0.0,1.0);
    vec2 delta=q-a-e*h;
    float d=dot(delta,delta);
    if(d<best) {
        best=d;
        float j=mod(mod(k,float(count))*float(inverse),float(count));
        progress=fract((j+mix(u0,u1,h))/float(count));
    }
}
void maker_spiro_pair(vec2 p, vec2 a, vec2 e,float invLen,float sector,
    float k,int count,int inverse,float u0,float u1,inout float best,inout float progress) {
    float lo=floor(k);
    maker_spiro_candidate(p,a,e,invLen,sector,lo,count,inverse,u0,u1,best,progress);
    maker_spiro_candidate(p,a,e,invLen,sector,lo+1.0,count,inverse,u0,u1,best,progress);
}
void maker_spiro_segment(vec2 p,float rho,float theta,vec2 a,vec2 b,
    float sector,int count,int inverse,float u0,float u1,inout float best,inout float progress) {
    vec2 e=b-a;
    float ee=dot(e,e), invLen=1.0/max(ee,1e-16);
    float inner=length(a+e*clamp(-dot(a,e)*invLen,0.0,1.0));
    float outer=max(length(a),length(b));
    float gap=max(max(inner-rho,rho-outer),0.0);
    if(gap*gap>best) return;
    if(count<=4) {
        for(int k=0;k<4;k++) {
            if(k>=count) break;
            maker_spiro_candidate(p,a,e,invLen,sector,float(k),count,inverse,u0,u1,best,progress);
        }
        return;
    }
    if(rho<1e-8) {
        maker_spiro_candidate(p,a,e,invLen,sector,0.0,count,inverse,u0,u1,best,progress);
        return;
    }
    // Minima on the query circle occur at endpoint alignments or where
    // the supporting line intersects (or is tangent-nearest to) the circle.
    // Check the two discrete rotations enclosing each such orientation.
    maker_spiro_pair(p,a,e,invLen,sector,(theta-maker_spiro_angle(a))/sector,count,inverse,u0,u1,best,progress);
    if(ee<1e-16) return;
    maker_spiro_pair(p,a,e,invLen,sector,(theta-maker_spiro_angle(b))/sector,count,inverse,u0,u1,best,progress);
    vec2 normal=vec2(-e.y,e.x)*inversesqrt(ee);
    float offset=dot(a,normal)/rho;
    float angle=maker_spiro_angle(normal);
    float alpha=acos(clamp(offset,-1.0,1.0));
    maker_spiro_pair(p,a,e,invLen,sector,(theta-angle-alpha)/sector,count,inverse,u0,u1,best,progress);
    if(abs(offset)<1.0)
        maker_spiro_pair(p,a,e,invLen,sector,(theta-angle+alpha)/sector,count,inverse,u0,u1,best,progress);
}
vec2 maker_spiro_point(float u,float ratio,float outside,float a,float b) {
    return a*maker_spiro_unit(MAKER_SPIRO_TAU*ratio*u)
        + b*maker_spiro_unit(MAKER_SPIRO_TAU*(ratio+outside)*u);
}
void maker_spiro_clip(vec2 p,float rho,float theta,vec2 a,vec2 b,
    float sector,int count,int inverse,float u0,float u1,float lo,float hi,
    inout float best,inout float progress) {
    float l=max(u0,lo), h=min(u1,hi);
    if(h<=l) return;
    float w=1.0/(u1-u0);
    maker_spiro_segment(p,rho,theta,mix(a,b,(l-u0)*w),mix(a,b,(h-u0)*w),
        sector,count,inverse,l,h,best,progress);
}
vec3 maker_spiro_palette(float t,vec3 c0,vec3 c1,vec3 c2,vec3 c3) {
    float x=fract(t)*4.0, f=fract(x);
    if(x<1.0) return mix(c0,c1,f);
    if(x<2.0) return mix(c1,c2,f);
    if(x<3.0) return mix(c2,c3,f);
    return mix(c3,c0,f);
}
MakerSpiroResult maker_spiro_eval(vec2 position,vec2 center,float time,
    float family,float fixedTeeth,float rollingTeeth,float radius,
    float penCount,float offset,float offsetStep,float orientation,float phaseStep,
    float speed,float counterRotate,float offsetMod,float pulse,float pulseRate,
    float traceMode,float traceSpeed,float trailLength,float samples,
    float width,float softness,float glow,float glowWidth,float intensity,float opacity,
    float paletteCycles,float paletteSpeed,vec3 c0,vec3 c1,vec3 c2,vec3 c3) {
    int fixedGear=int(floor(clamp(fixedTeeth,12.0,128.0)+0.5));
    int rollingGear=int(floor(clamp(rollingTeeth,6.0,128.0)+0.5));
    float outside=family>=0.5?1.0:-1.0;
    if(outside<0.0 && rollingGear>=fixedGear) rollingGear=fixedGear-1;
    int count,inverse;
    maker_spiro_group(fixedGear,rollingGear,count,inverse);
    float ratio=float(rollingGear)/float(fixedGear);
    float sector=MAKER_SPIRO_TAU/float(count);
    int pens=int(floor(clamp(penCount,1.0,4.0)+0.5));
    int steps=int(floor(clamp(samples,24.0,192.0)+0.5));
    int minimumSteps=int(ceil(16.0*abs(ratio+outside)));
    if(steps<minimumSteps) steps=minimumSteps;
    // The outer envelope, including all pens, fits the selected radius.
    float maxOffset=clamp(offset+max(0.0,offsetStep*float(pens-1))+offsetMod,0.0,2.5);
    float carrier=1.0+outside*ratio;
    float clock=MAKER_SPIRO_TAU*fract(time*pulseRate);
    float scale=radius*(1.0+pulse*sin(clock))/max(carrier+ratio*maxOffset,1e-5);
    float a=carrier*scale;
    vec2 q=position-center;
    float rho=length(q);
    float theta=maker_spiro_angle(q);
    float cycle=fract(time*traceSpeed+0.5);
    float drawEnd=1.0-abs(2.0*cycle-1.0);
    float trailEnd=fract(time*traceSpeed);
    float trailStart=trailEnd-clamp(trailLength,0.02,1.0);
    // A negative trace speed reverses the traveling trail, including its tail.
    if(traceSpeed<0.0) {
        trailStart=trailEnd;
        trailEnd+=clamp(trailLength,0.02,1.0);
        if(trailEnd>1.0) { trailStart-=1.0; trailEnd-=1.0; }
    }
    vec3 pigment=vec3(0.0);
    float energy=0.0, mask=0.0, bestAll=1e20, progressAll=0.0;
    float invSteps=1.0/float(steps);
    for(int pen=0;pen<4;pen++) {
        if(pen>=pens || (pen>0 && opacity<=0.0)) break;
        float fi=float(pen);
        float spin=counterRotate>=0.5&&mod(fi,2.0)>0.5?-1.0:1.0;
        float angle=MAKER_SPIRO_TAU*fract((orientation+fi*phaseStep+spin*speed*time)/360.0);
        vec2 p=maker_spiro_rot(q,-angle);
        float localTheta=theta-angle;
        float dOffset=clamp(offset+offsetStep*fi+offsetMod*sin(clock+fi*1.618),0.0,2.5);
        float b=-outside*ratio*dOffset*scale;
        float best=1e20, progress=0.0;
        vec2 prev=maker_spiro_point(0.0,ratio,outside,a,b);
        for(int s=0;s<192;s++) {
            if(s>=steps) break;
            float u0=float(s)*invSteps, u1=float(s+1)*invSteps;
            vec2 next=maker_spiro_point(u1,ratio,outside,a,b);
            if(traceMode<0.5) {
                maker_spiro_segment(p,rho,localTheta,prev,next,sector,count,inverse,u0,u1,best,progress);
            } else if(traceMode<1.5) {
                maker_spiro_clip(p,rho,localTheta,prev,next,sector,count,inverse,u0,u1,0.0,drawEnd,best,progress);
            } else {
                maker_spiro_clip(p,rho,localTheta,prev,next,sector,count,inverse,u0,u1,trailStart,trailEnd,best,progress);
                if(trailStart<0.0)
                    maker_spiro_clip(p,rho,localTheta,prev,next,sector,count,inverse,u0,u1,trailStart+1.0,1.0,best,progress);
            }
            prev=next;
        }
        if(best<bestAll) { bestAll=best; progressAll=progress; }
        float d=sqrt(best);
        float core=1.0-smoothstep(width,width+max(softness,1e-5),d);
        float halo=glow*exp(-max(d-width,0.0)/max(glowWidth,1e-5));
        float layerFade=pen==0?1.0:pow(clamp(opacity,0.0,1.0),fi);
        float weight=(core+halo)*layerFade;
        // Cyclic colors sourced from the spatial phase, avoiding unstable
        // phase jumps when two branches cross or exchange nearest distance.
        float hue=paletteCycles*(rho/max(radius,1e-5))+localTheta/MAKER_SPIRO_TAU
            + fi/max(float(pens),1.0)+time*paletteSpeed;
        pigment+=weight*maker_spiro_palette(hue,c0,c1,c2,c3);
        energy+=weight;
        mask=1.0-(1.0-mask)*(1.0-core*layerFade);
    }
    // Bounded, hue-preserving overlap response, not additive clipping.
    vec3 color=clamp(pigment/max(energy,1e-6)*(1.0-exp(-intensity*energy)),0.0,1.0);
    // When fully erased, return a finite distance beyond the envelope.
    float distance=bestAll<1e19?sqrt(bestAll):rho+radius+1.0;
    return MakerSpiroResult(color,clamp(mask,0.0,1.0),distance,progressAll);
}

float maker_rgbtf_channel(float x,float m,float g,float r){if(isnan(x)||isinf(x))return 0.0;x=r<0.5?clamp(x,0.0,1.0):clamp(x,-10000.0,10000.0);float a=abs(x),v=a;if(m<0.5)v=a<=0.0031308?12.92*a:1.055*pow(a,1.0/2.4)-0.055;else if(m<1.5)v=a<=0.04045?a/12.92:pow((a+0.055)/1.055,2.4);else if(m<2.5)v=pow(a,1.0/g);else if(m<3.5)v=pow(a,g);return sign(x)*min(v,1e20);}
vec3 maker_rgbtf(vec3 c,float m,float g,float r){return vec3(maker_rgbtf_channel(c.x,m,g,r),maker_rgbtf_channel(c.y,m,g,r),maker_rgbtf_channel(c.z,m,g,r));}
struct Maker4061 {vec2 warped; vec2 displacement; float longitudinal; float transverse; float applied_scale; float harmonic_displacement;};
Maker4061 maker_axially_modulated_coordinate_warp_2d(vec2 position,vec2 center,float time_offset,float scale_multiplier,float displacement_multiplier,float orientation,float reference_length,float scale_profile,float scale_strength,float scale_exponent,float minimum_scale,float maximum_scale,float harmonic_amplitude,float harmonic_frequency,float animation_speed,float axial_envelope){
vec2 a=vec2(sin(orientation),cos(orientation)),b=vec2(a.y,-a.x),q=position-center;float y=dot(q,a),x=dot(q,b),h=clamp(y/reference_length,-100.,100.);float k=scale_strength*clamp(scale_multiplier,-100.,100.);float s=1.+k*h;if(scale_profile>.5&&scale_profile<1.5)s=1.+k*sign(h)*pow(abs(h),scale_exponent);else if(scale_profile>1.5&&scale_profile<2.5)s=exp(clamp(k*h,-20.,20.));else if(scale_profile>2.5)s=1./max(abs(1.+k*h),minimum_scale);s=clamp(s,minimum_scale,maximum_scale);float e=axial_envelope<.5?1.:(axial_envelope<1.5?clamp(h,0.,1.):smoothstep(0.,1.,h));float d=harmonic_amplitude*clamp(displacement_multiplier,-100.,100.)*e*sin(h*harmonic_frequency+(u_time+time_offset)*animation_speed);vec2 w=center+a*y+b*(x*s+d);return Maker4061(w,w-position,y,x,s,d);
}
struct MakerMPC2 {vec2 local;vec2 normalized;vec2 cell;vec2 frequency;float distance;};
MakerMPC2 maker_mpc2(vec2 p,float mult,vec2 am,vec2 phase,float fx,float fy,float px,float py,float mode){
 if(any(isnan(p))||any(isinf(p)))p=vec2(0.0);
 if(isnan(mult)||isinf(mult))mult=1.0;
 if(any(isnan(am))||any(isinf(am)))am=vec2(1.0);
 if(any(isnan(phase))||any(isinf(phase)))phase=vec2(0.0);
 vec2 freq=clamp(vec2(fx,fy)*clamp(mult,0.0,1000.0)*clamp(am,vec2(0.0),vec2(1000.0)),vec2(0.001),vec2(10000.0));
 vec2 t=clamp(clamp(p,vec2(-1e6),vec2(1e6))*freq-clamp(phase,vec2(-1e6),vec2(1e6))-vec2(px,py),vec2(-1e6),vec2(1e6));
 vec2 cell=floor(t),u=t-cell,centered=u-0.5;
 vec2 local=mode<0.5?centered:u;
 return MakerMPC2(local/freq,local,cell,freq,length(centered/freq));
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
  vec2 v99_p1=maker_axially_modulated_coordinate_warp_2d(maker_uv,vec2(0.5),0.0,1.0,1.0,u_n99_orientation,u_n99_reference_length,u_n99_scale_profile,u_n99_scale_strength,u_n99_scale_exponent,u_n99_minimum_scale,u_n99_maximum_scale,u_n99_harmonic_amplitude,u_n99_harmonic_frequency,u_n99_animation_speed,u_n99_axial_envelope).displacement;
  vec2 v154_p0=maker_mpc2(maker_uv,1.0,vec2(1.0),v99_p1,u_n154_x_frequency,u_n154_y_frequency,u_n154_x_phase,u_n154_y_phase,u_n154_convention).local;
  vec3 v51_p0=maker_spiro_eval(v154_p0,vec2(0.0),u_time,u_n51_family,u_n51_fixed_teeth,u_n51_rolling_teeth,u_n51_radius,u_n51_pen_count,u_n51_offset,u_n51_offset_step,u_n51_orientation,u_n51_phase_step,u_n51_speed,u_n51_counter_rotate,u_n51_offset_mod,u_n51_pulse,u_n51_pulse_rate,u_n51_trace_mode,u_n51_trace_speed,u_n51_trail_length,u_n51_samples,u_n51_width,u_n51_softness,u_n51_glow,u_n51_glow_width,u_n51_intensity,u_n51_opacity,u_n51_palette_cycles,u_n51_palette_speed,u_n51_c0,u_n51_c1,u_n51_c2,u_n51_c3).color;
  vec3 v98_p0=maker_rgbtf(v51_p0,u_n98_mode,u_n98_gamma,u_n98_range);
  fragColor=vec4(clamp(v98_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
