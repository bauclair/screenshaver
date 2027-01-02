#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spirographic Gear Curve Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Poincaré Disk Tiling 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":74,"module_id":"screenshaver.geometry.spirographic_gear_curve_field_3d","name":"Spirographic Gear Curve Field 3D"},{"id":83,"module_id":"screenshaver.patterns.poincare_disk_tiling_2d","name":"Poincaré Disk Tiling 2D"}],"connections":[{"from":{"node":83,"id":"local","name":"Folded Coordinates","ty":"vec2"},"to":{"node":74,"id":"view_position","name":"View Position","ty":"vec2"}},{"from":{"node":74,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n74_family = 0e0;
const float u_n74_fixed_teeth = 6e1;
const float u_n74_rolling_teeth = 2.4e1;
const float u_n74_radius = 4.3e-1;
const float u_n74_pen_count = 2e0;
const float u_n74_offset = 1.12e0;
const float u_n74_offset_step = -2.4e-1;
const float u_n74_pen_step = 2.2e1;
const float u_n74_pen_rpm = 0e0;
const float u_n74_offset_mod = 0e0;
const float u_n74_tilt = 5e1;
const float u_n74_tilt_mod = 1.8e1;
const float u_n74_tilt_lobes = 1e0;
const float u_n74_lift = 1.4e-1;
const float u_n74_lift_lobes = 2e0;
const float u_n74_shape_speed = 8e-2;
const float u_n74_pulse = 0e0;
const float u_n74_pulse_rate = 2e-1;
const float u_n74_trace_mode = 0e0;
const float u_n74_trace_speed = 1.5e-1;
const float u_n74_trail_length = 5e-1;
const float u_n74_segments = 3.2e1;
const float u_n74_tube = 5.5e-3;
const float u_n74_tube_scale = 7.8e-1;
const float u_n74_tube_pulse = 0e0;
const float u_n74_angle_x = 2.4e1;
const float u_n74_angle_y = -1.8e1;
const float u_n74_angle_z = 0e0;
const float u_n74_rpm_x = 1e0;
const float u_n74_rpm_y = -1.5e0;
const float u_n74_rpm_z = 2e0;
const float u_n74_palette_cycles = 2e0;
const float u_n74_palette_speed = 3.5e-2;
const vec3 u_n74_c0 = vec3(1.0786161e-1,8.329439e-2,6.335934e-1);
const vec3 u_n74_c1 = vec3(3.4670115e-2,6.878389e-1,2.535975e-2);
const vec3 u_n74_c2 = vec3(5.792087e-1,6.665985e-2,2.7060509e-2);
const vec3 u_n74_c3 = vec3(5.0685167e-2,6.450984e-1,7.567909e-1);
const float u_n74_glow = 4.3166667e-1;
const float u_n74_glow_width = 1.508631e-2;
const float u_n83_radius = 1.2e0;
const float u_n83_preset = 0e0;
const float u_n83_p_order = 7e0;
const float u_n83_q_order = 3e0;
const float u_n83_display = 0e0;
const float u_n83_iterations = 2.2e1;
const float u_n83_spin = 3.5713196e-2;
const float u_n83_stroke = 4e0;
const vec3 u_n83_interior = vec3(3.670523e-1,9.917993e-2,7.283606e-1);
const vec3 u_n83_accent = vec3(3.8034195e-1,2.4860229e-1,1.0968578e-1);
const vec3 u_n83_ink = vec3(1.7133829e-1,1.2989265e-1,5.5675125e-1);
const vec3 u_n83_background = vec3(3.6831343e-1,2.0316923e-1,7.44165e-1);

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
// Spatial gear roulette: fundamental motif, exact discrete rotation group,
// sampled capsule union. Stateless; no feedback or arbitrary float-period closure.
const float MAKER_SG3_PI=3.141592653589793;
const float MAKER_SG3_TAU=6.283185307179586;
const float MAKER_SG3_MISS=1e10;
struct MakerSG3Config {
    int count; int inverse; int pens; int steps; int mode;
    float ratio; float outside; float sector; float scale; float carrier;
    float offset; float offsetStep; float offsetMod; float clock;
    float tilt; float tiltMod; float tiltLobes; float lift; float liftLobes; float shapePhase;
    float penStep; float penSpin; float tube; float tubeScale; float tubePulse;
    float drawEnd; float trailStart; float trailEnd;
    float paletteCycles; float palettePhase;
    vec3 angles; vec3 c0; vec3 c1; vec3 c2; vec3 c3;
};
struct MakerSG3Field {
    float distance; vec3 surface_color; float centerline; float progress;
    float pen_index; vec3 closest; vec3 tangent;
};
struct MakerSG3Nearest { float d2; float progress; vec3 point; vec3 tangent; };
struct MakerSG3Render {float front; float frontCoverage; vec3 frontColor;
    float dominant; float coverage; vec3 dominantColor; float glow; vec3 glowColor;};
vec2 maker_sg3_unit(float a){return vec2(cos(a),sin(a));}
vec2 maker_sg3_rot2(vec2 p,float a){
    vec2 v=maker_sg3_unit(a);return vec2(v.x*p.x-v.y*p.y,v.y*p.x+v.x*p.y);
}
vec3 maker_sg3_z(vec3 p,float a){return vec3(maker_sg3_rot2(p.xy,a),p.z);}
vec3 maker_sg3_forward(vec3 p,vec3 a){
    p.yz=maker_sg3_rot2(p.yz,a.x);
    p.zx=maker_sg3_rot2(p.zx,a.y);
    p.xy=maker_sg3_rot2(p.xy,a.z);return p;
}
vec3 maker_sg3_inverse(vec3 p,vec3 a){
    p.xy=maker_sg3_rot2(p.xy,-a.z);
    p.zx=maker_sg3_rot2(p.zx,-a.y);
    p.yz=maker_sg3_rot2(p.yz,-a.x);return p;
}
float maker_sg3_angle(vec2 p){return dot(p,p)>1e-16?atan(p.y,p.x):0.0;}
void maker_sg3_group(int fixedGear,int rollingGear,out int count,out int inverse){
    int a=fixedGear,b=rollingGear,x=0,y=1;
    for(int i=0;i<16;i++){
        if(b==0)break;
        int q=a/b,r=a-q*b,z=x-q*y;a=b;b=r;x=y;y=z;
    }
    count=fixedGear/a;inverse=int(mod(float(x),float(count)));
}
MakerSG3Config maker_sg3_config(float time,float family,float fixedTeeth,float rollingTeeth,
    float radius,float penCount,float offset,float offsetStep,float penStep,float penRpm,
    float offsetMod,float tilt,float tiltMod,float tiltLobes,float lift,float liftLobes,float shapeSpeed,
    float pulse,float pulseRate,float traceMode,float traceSpeed,float trailLength,float segments,
    float tube,float tubeScale,float tubePulse,float angleX,float angleY,float angleZ,
    float rpmX,float rpmY,float rpmZ,float paletteCycles,float paletteSpeed,vec3 c0,vec3 c1,vec3 c2,vec3 c3){
    MakerSG3Config c;
    int fixedGear=int(floor(clamp(fixedTeeth,12.0,128.0)+0.5));
    int rollingGear=int(floor(clamp(rollingTeeth,6.0,128.0)+0.5));
    c.outside=family>=0.5?1.0:-1.0;
    if(c.outside<0.0 && rollingGear>=fixedGear)rollingGear=fixedGear-1;
    maker_sg3_group(fixedGear,rollingGear,c.count,c.inverse);
    c.ratio=float(rollingGear)/float(fixedGear);
    c.sector=MAKER_SG3_TAU/float(c.count);
    c.pens=int(floor(clamp(penCount,1.0,4.0)+0.5));
    c.steps=int(floor(clamp(segments,24.0,128.0)+0.5));
    c.tiltLobes=floor(clamp(tiltLobes,1.0,8.0)+0.5);c.liftLobes=floor(clamp(liftLobes,1.0,8.0)+0.5);
    // Prevent poor sampling at high exterior gear ratios or fast spatial lobes.
    float harmonic=max(1.0,abs(c.ratio+c.outside));
    if(abs(tiltMod)>0.001)harmonic=max(harmonic,c.ratio+1.0+c.tiltLobes);
    if(lift>0.0001)harmonic=max(harmonic,c.liftLobes);
    int minimum=int(ceil(min(128.0,12.0*harmonic)));
    if(c.steps<minimum)c.steps=minimum;
    c.steps=max(24,c.steps-c.steps/8);
    c.clock=MAKER_SG3_TAU*fract(time*pulseRate);
    c.carrier=1.0+c.outside*c.ratio;
    float maxOffset=clamp(offset+max(0.0,offsetStep*float(c.pens-1))+offsetMod,0.0,2.5);
    c.scale=radius*(1.0+clamp(pulse,0.0,0.35)*sin(c.clock))/max(c.carrier+c.ratio*maxOffset+lift,1e-5);
    c.offset=offset;c.offsetStep=offsetStep;c.offsetMod=offsetMod;
    c.penStep=radians(penStep);c.penSpin=MAKER_SG3_TAU*fract(time*penRpm/60.0);
    c.tilt=radians(tilt);c.tiltMod=radians(tiltMod);c.lift=lift;
    c.shapePhase=MAKER_SG3_TAU*fract(time*shapeSpeed);
    c.tube=max(tube,0.0001);c.tubeScale=clamp(tubeScale,0.2,1.0);c.tubePulse=clamp(tubePulse,0.0,0.5);
    c.mode=int(floor(clamp(traceMode,0.0,2.0)+0.5));
    c.drawEnd=1.0-abs(2.0*fract(time*traceSpeed+0.5)-1.0);
    c.trailEnd=fract(time*traceSpeed);c.trailStart=c.trailEnd-clamp(trailLength,0.02,1.0);
    if(traceSpeed<0.0){
        c.trailStart=c.trailEnd;c.trailEnd+=clamp(trailLength,0.02,1.0);
        if(c.trailEnd>1.0){c.trailStart-=1.0;c.trailEnd-=1.0;}
    }
    // One RPM is precisely one turn per 60 seconds. X then Y then Z.
    c.angles=MAKER_SG3_TAU*fract(vec3(angleX,angleY,angleZ)/360.0+time*vec3(rpmX,rpmY,rpmZ)/60.0);
    c.paletteCycles=floor(clamp(paletteCycles,0.0,8.0)+0.5);c.palettePhase=fract(time*paletteSpeed);
    c.c0=c0;c.c1=c1;c.c2=c2;c.c3=c3;
    return c;
}
float maker_sg3_pen_angle(MakerSG3Config c,int pen){
    return float(pen)*c.penStep+(mod(float(pen),2.0)<0.5?c.penSpin:-c.penSpin);
}
float maker_sg3_pen_radius(MakerSG3Config c,int pen){
    return c.tube*pow(c.tubeScale,float(pen))*(1.0+c.tubePulse*sin(c.clock+float(pen)*1.618));
}
float maker_sg3_pen_offset(MakerSG3Config c,int pen){
    return -c.outside*c.ratio*c.scale*clamp(c.offset+c.offsetStep*float(pen)+c.offsetMod*sin(c.clock+float(pen)*1.618),0.0,2.5);
}
vec3 maker_sg3_point(MakerSG3Config c,float u,float b){
    // The rolling plane tilts around the local radial direction.
    // Tilt=0 and lift=0 recover the planar gear roulette; tilt=90 and
    // no modulation/lift recover a toroidal curve. Every harmonic is
    // integer in motif space, so the motif repeats without a seam.
    float v=u>=1.0?0.0:u;
    float theta=MAKER_SG3_TAU*c.ratio*u;
    float psi=MAKER_SG3_TAU*c.outside*v;
    float beta=c.tilt+c.tiltMod*sin(MAKER_SG3_TAU*c.tiltLobes*v+c.shapePhase);
    float axial=c.scale*c.lift*sin(MAKER_SG3_TAU*c.liftLobes*v+c.shapePhase);
    vec2 xy=maker_sg3_rot2(vec2(c.scale*c.carrier+b*cos(psi),b*sin(psi)*cos(beta)),theta);
    return vec3(xy,b*sin(psi)*sin(beta)+axial);
}
float maker_sg3_progress(MakerSG3Config c,float k,float u){
    float j=mod(mod(k,float(c.count))*float(c.inverse),float(c.count));
    return fract((j+u)/float(c.count));
}
vec3 maker_sg3_palette(MakerSG3Config c,float progress,int pen){
    float q=fract(c.paletteCycles*progress+c.palettePhase+float(pen)/float(c.pens))*4.0;
    float f=fract(q);
    if(q<1.0)return mix(c.c0,c.c1,f);
    if(q<2.0)return mix(c.c1,c.c2,f);
    if(q<3.0)return mix(c.c2,c.c3,f);
    return mix(c.c3,c.c0,f);
}
// Clip the stable sampled segment to a visible motif interval. The negative
// traveling speed selects the opposite side of the head, including wraparound.
bool maker_sg3_clip(MakerSG3Config c,int part,vec3 a,vec3 b,float u0,float u1,
    out vec3 aa,out vec3 bb,out float v0,out float v1){
    float lo=0.0,hi=1.0;
    if(c.mode==0){if(part>0)return false;}
    else if(c.mode==1){if(part>0)return false;hi=c.drawEnd;}
    else if(part==0){lo=c.trailStart;hi=c.trailEnd;}
    else {if(c.trailStart>=0.0)return false;lo=c.trailStart+1.0;hi=1.0;}
    v0=max(u0,lo);v1=min(u1,hi);
    if(v1<=v0)return false;
    aa=mix(a,b,(v0-u0)/(u1-u0));bb=mix(a,b,(v1-u0)/(u1-u0));return true;
}
void maker_sg3_candidate(MakerSG3Config c,vec3 p,vec3 a,vec3 b,float v0,float v1,float k,inout MakerSG3Nearest best){
    float ang=c.sector*k;vec3 q=maker_sg3_z(p,-ang),e=b-a;
    float ee=dot(e,e),s=clamp(dot(q-a,e)/max(ee,1e-16),0.0,1.0);
    vec3 cp=a+s*e,d=q-cp;float d2=dot(d,d);
    if(d2<best.d2){
        best.d2=d2;best.progress=maker_sg3_progress(c,k,mix(v0,v1,s));
        best.point=maker_sg3_z(cp,ang);
        best.tangent=ee>1e-16?maker_sg3_z(e*inversesqrt(ee),ang):vec3(1,0,0);
    }
}
// Exact nearest sampled segment across its discrete rotated replicas. A sphere
// enclosing the segment proves that replicas outside the angular interval
// cannot improve the current best. In the axial degeneracy use all replicas.
void maker_sg3_segment(MakerSG3Config c,vec3 p,float rho,float theta,vec3 a,vec3 b,
    float v0,float v1,inout MakerSG3Nearest best){
    vec3 mid=0.5*(a+b);float halfLen=0.5*length(b-a);
    float mr=length(mid.xy),dz=p.z-mid.z;
    float minMid=sqrt((rho-mr)*(rho-mr)+dz*dz);
    float gap=max(minMid-halfLen,0.0);
    if(gap*gap>best.d2+1e-9)return;
    if(c.count==1||rho<1e-8){maker_sg3_candidate(c,p,a,b,v0,v1,0.0,best);return;}
    float delta=theta-maker_sg3_angle(mid.xy);
    float nearK=floor(delta/c.sector+0.5);
    maker_sg3_candidate(c,p,a,b,v0,v1,nearK,best);
    float start=nearK,stop=nearK+float(c.count-1);
    if(mr>1e-8){
        float reach=sqrt(max(best.d2,0.0))+halfLen+2e-6;
        // Use a cancellation-resistant form of the cosine law.
        float chord=(reach*reach-minMid*minMid)/max(2.0*rho*mr,1e-16);
        float alpha=acos(clamp(1.0-chord,-1.0,1.0));
        start=ceil((delta-alpha)/c.sector-1e-5);
        stop=floor((delta+alpha)/c.sector+1e-5);
    }
    for(int i=0;i<128;i++){
        if(i>=c.count)break;
        float k=start+float(i);if(k>stop)break;
        if(abs(k-nearK)>0.1)maker_sg3_candidate(c,p,a,b,v0,v1,k,best);
    }
}
MakerSG3Field maker_sg3_field(vec3 position,vec3 center,MakerSG3Config c){
    vec3 local=maker_sg3_inverse(position-center,c.angles);
    float rho=length(local.xy);
    MakerSG3Field result=MakerSG3Field(MAKER_SG3_MISS,vec3(0),MAKER_SG3_MISS,0.0,0.0,center,vec3(1,0,0));
    for(int pen=0;pen<4;pen++){
        if(pen>=c.pens)break;
        float spin=maker_sg3_pen_angle(c,pen),b=maker_sg3_pen_offset(c,pen),tube=maker_sg3_pen_radius(c,pen);
        vec3 p=maker_sg3_z(local,-spin);float theta=maker_sg3_angle(p.xy);
        MakerSG3Nearest best=MakerSG3Nearest(MAKER_SG3_MISS*MAKER_SG3_MISS,0.0,vec3(0),vec3(1,0,0));
        vec3 prev=maker_sg3_point(c,0.0,b);
        bool prevReady=true;
        for(int s=0;s<128;s++){
            if(s>=c.steps)break;
            float u0=float(s)/float(c.steps),u1=float(s+1)/float(c.steps);
            if(c.mode!=0){
                bool absent=c.mode==1
                    ? min(u1,c.drawEnd)<=max(u0,0.0)
                    : min(u1,c.trailEnd)<=max(u0,c.trailStart)
                        &&(c.trailStart>=0.0||min(u1,1.0)<=max(u0,c.trailStart+1.0));
                if(absent){prevReady=false;continue;}
            }
            if(!prevReady){prev=maker_sg3_point(c,u0,b);prevReady=true;}
            vec3 next=maker_sg3_point(c,u1,b);
            for(int part=0;part<2;part++){
                vec3 a1,b1;float v0,v1;
                if(maker_sg3_clip(c,part,prev,next,u0,u1,a1,b1,v0,v1))
                    maker_sg3_segment(c,p,rho,theta,a1,b1,v0,v1,best);
            }
            prev=next;
        }
        if(best.d2>=MAKER_SG3_MISS*MAKER_SG3_MISS)continue;
        float d=sqrt(best.d2);
        result.centerline=min(result.centerline,d);
        if(d-tube<result.distance){
            result.distance=d-tube;result.progress=best.progress;result.pen_index=float(pen);
            result.closest=center+maker_sg3_forward(maker_sg3_z(best.point,spin),c.angles);
            result.tangent=maker_sg3_forward(maker_sg3_z(best.tangent,spin),c.angles);
            result.surface_color=maker_sg3_palette(c,result.progress,pen);
        }
    }
    if(result.distance>=MAKER_SG3_MISS){
        result.distance=length(local)+1.0;result.centerline=result.distance;
    }
    return result;
}
// Orthographic ray from outside the object: finite capsule side and end spheres.
float maker_sg3_sphere_hit(vec3 ro,vec3 rd,vec3 c,float r){
    vec3 o=ro-c;float t=-dot(o,rd);vec3 v=o+t*rd;
    float h=r*r-dot(v,v);
    if(h<0.0)return MAKER_SG3_MISS;
    float hit=t-sqrt(max(h,0.0));return hit>=0.0?hit:MAKER_SG3_MISS;
}
float maker_sg3_capsule_hit(vec3 ro,vec3 rd,vec3 a,vec3 b,float r){
    vec3 e=b-a,o=ro-a;float ee=dot(e,e);
    float hit=min(maker_sg3_sphere_hit(ro,rd,a,r),maker_sg3_sphere_hit(ro,rd,b,r));
    if(ee<1e-16)return hit;
    float len=sqrt(ee);vec3 axis=e/len;
    vec3 v=rd-axis*dot(rd,axis),w=o-axis*dot(o,axis);
    float vv=dot(v,v);
    if(vv>1e-12){
        float t=-dot(w,v)/vv;vec3 x=w+t*v;
        float h=r*r-dot(x,x);
        if(h>=0.0){
            float entry=t-sqrt(max(h,0.0)/vv);
            float z=dot(o+rd*entry,axis);
            if(entry>=0.0&&z>=0.0&&z<=len)hit=min(hit,entry);
        }
    }
    return hit;
}
vec3 maker_sg3_shade(vec3 color,vec3 n,vec3 rd,vec3 light){
    float diffuse=max(dot(n,light),0.0);
    float spec=pow(max(dot(n,normalize(light-rd)),0.0),28.0);
    return clamp(color*(0.24+0.76*diffuse)+vec3(0.24)*spec,0.0,1.0);
}
void maker_sg3_render_candidate(MakerSG3Config c,vec3 ro,vec3 rd,vec3 light,
    vec3 a,vec3 b,float v0,float v1,float k,float tube,float aa,float glow,float glowWidth,
    int pen,inout MakerSG3Render result){
    float ang=c.sector*k;a=maker_sg3_z(a,ang);b=maker_sg3_z(b,ang);
    vec3 o=a-ro,e=b-a;
    float t0=dot(o,rd),te=dot(e,rd);
    vec3 o2=o-rd*t0,e2=e-rd*te;
    float e22=dot(e2,e2);
    float h=e22>1e-16?clamp(-dot(o2,e2)/e22,0.0,1.0):(te>0.0?0.0:1.0);
    vec3 near=o2+h*e2;float d2=dot(near,near);
    float outer=tube+aa+(glow>0.0?4.0*glowWidth:0.0);
    if(d2>outer*outer)return;
    float d=sqrt(d2);
    float coverage=1.0-smoothstep(-aa,aa,d-tube);
    if(glow>0.0&&d>tube){
        float halo=glow*exp(-(d-tube)/max(glowWidth,1e-5))*(1.0-smoothstep(3.0*glowWidth,4.0*glowWidth,d-tube));
        if(halo>result.glow){
            result.glow=halo;result.glowColor=maker_sg3_palette(c,maker_sg3_progress(c,k,mix(v0,v1,h)),pen);
        }
    }
    if(coverage<=0.0)return;
    float hit=d<=tube?maker_sg3_capsule_hit(ro,rd,a,b,tube):MAKER_SG3_MISS;
    vec3 normal;
    if(hit<MAKER_SG3_MISS){
        vec3 cp=ro+rd*hit-a;float ee=dot(e,e);
        h=clamp(dot(cp,e)/max(ee,1e-16),0.0,1.0);
        vec3 n=cp-e*h;normal=dot(n,n)>1e-16?normalize(n):-rd;
    }else{
        hit=t0+h*te;normal=d>1e-8?-near/d:-rd;
    }
    if(hit<result.front||coverage>result.coverage||(coverage==result.coverage&&hit<result.dominant)){
        vec3 color=maker_sg3_shade(maker_sg3_palette(c,maker_sg3_progress(c,k,mix(v0,v1,h)),pen),normal,rd,light);
        if(hit<result.front){result.front=hit;result.frontCoverage=coverage;result.frontColor=color;}
        if(coverage>result.coverage||(coverage==result.coverage&&hit<result.dominant)){
            result.coverage=coverage;result.dominant=hit;result.dominantColor=color;
        }
    }
}
void maker_sg3_render_interval(MakerSG3Config c,vec3 ro,vec3 rd,vec3 light,
    vec3 a,vec3 b,float v0,float v1,float lo,float hi,float tube,float aa,float glow,float glowWidth,
    int pen,inout MakerSG3Render result){
    float first=ceil(lo/c.sector-1e-5),last=floor(hi/c.sector+1e-5);
    for(int i=0;i<128;i++){
        if(i>=c.count)break;
        float k=first+float(i);if(k>last)break;
        maker_sg3_render_candidate(c,ro,rd,light,a,b,v0,v1,k,tube,aa,glow,glowWidth,pen,result);
    }
}
// A segment's enclosing sphere projected on the stronger view axis gives
// two short angular intervals. Enumerate only replicas that can cover this ray.
void maker_sg3_render_segment(MakerSG3Config c,vec3 ro,vec3 rd,vec3 light,vec3 screenAxis,
    vec3 a,vec3 b,float v0,float v1,float tube,float aa,float glow,float glowWidth,
    int pen,inout MakerSG3Render result){
    vec3 mid=0.5*(a+b);
    float bound=0.5*length(b-a)+tube+aa+(glow>0.0?4.0*glowWidth:0.0)+2e-6;
    float amp=length(mid.xy)*length(screenAxis.xy);
    float target=dot(ro,screenAxis)-screenAxis.z*mid.z;
    if(abs(target)>amp+bound)return;
    float delta=maker_sg3_angle(screenAxis.xy)-maker_sg3_angle(mid.xy);
    if(amp<1e-8||bound>=amp+abs(target)){
        maker_sg3_render_interval(c,ro,rd,light,a,b,v0,v1,0.0,MAKER_SG3_TAU-c.sector*0.5,tube,aa,glow,glowWidth,pen,result);return;
    }
    float low=acos(clamp((target+bound)/amp,-1.0,1.0));
    float high=acos(clamp((target-bound)/amp,-1.0,1.0));
    maker_sg3_render_interval(c,ro,rd,light,a,b,v0,v1,delta+low,delta+high,tube,aa,glow,glowWidth,pen,result);
    maker_sg3_render_interval(c,ro,rd,light,a,b,v0,v1,delta-high,delta-low,tube,aa,glow,glowWidth,pen,result);
}
vec3 maker_sg3_render(vec2 view,vec3 center,MakerSG3Config c,float radius,float pulse,
    float glow,float glowWidth,float pixelSize){
    float aa=max(pixelSize*0.5,1e-6);
    float bound=radius*(1.0+clamp(pulse,0.0,0.35))+c.tube*(1.0+c.tubePulse)+4.0*glowWidth+aa;
    vec2 q=view-center.xy;
    if(dot(q,q)>bound*bound)return vec3(0);
    vec3 ro=maker_sg3_inverse(vec3(q,bound+0.2),c.angles);
    vec3 rd=maker_sg3_inverse(vec3(0,0,-1),c.angles);
    vec3 light=maker_sg3_inverse(normalize(vec3(-0.45,0.8,0.65)),c.angles);
    vec3 vx=maker_sg3_inverse(vec3(1,0,0),c.angles),vy=maker_sg3_inverse(vec3(0,1,0),c.angles);
    vec3 axis=dot(vx.xy,vx.xy)>=dot(vy.xy,vy.xy)?vx:vy;
    MakerSG3Render result=MakerSG3Render(MAKER_SG3_MISS,0.0,vec3(0),MAKER_SG3_MISS,0.0,vec3(0),0.0,vec3(0));
    for(int pen=0;pen<4;pen++){
        if(pen>=c.pens)break;
        float spin=maker_sg3_pen_angle(c,pen),b=maker_sg3_pen_offset(c,pen),tube=maker_sg3_pen_radius(c,pen);
        vec3 prev=maker_sg3_z(maker_sg3_point(c,0.0,b),spin);
        bool prevReady=true;
        for(int s=0;s<128;s++){
            if(s>=c.steps)break;
            float u0=float(s)/float(c.steps),u1=float(s+1)/float(c.steps);
            if(c.mode!=0){
                bool absent=c.mode==1
                    ? min(u1,c.drawEnd)<=max(u0,0.0)
                    : min(u1,c.trailEnd)<=max(u0,c.trailStart)
                        &&(c.trailStart>=0.0||min(u1,1.0)<=max(u0,c.trailStart+1.0));
                if(absent){prevReady=false;continue;}
            }
            if(!prevReady){prev=maker_sg3_z(maker_sg3_point(c,u0,b),spin);prevReady=true;}
            vec3 next=maker_sg3_z(maker_sg3_point(c,u1,b),spin);
            maker_sg3_render_segment(c,ro,rd,light,axis,prev,next,u0,u1,tube,aa,glow,glowWidth,pen,result);
            prev=next;
        }
    }
    vec3 surface=mix(result.dominantColor,result.frontColor,result.frontCoverage/max(result.coverage,1e-6))*result.coverage;
    return clamp(surface+(1.0-result.coverage)*result.glow*result.glowColor,0.0,1.0);
}

#if __VERSION__ < 130
vec2 maker_isf_poincare_disk_tiling_2d_orders(int index) {
    if (index == 0) return vec2(7,3);
    if (index == 1) return vec2(5,4);
    if (index == 2) return vec2(4,5);
    if (index == 3) return vec2(3,7);
    return vec2(8,3);
}
struct MakerPoincareDisk {
    vec3 color;
    float edge_mask;
    float disk_mask;
    vec2 local;
};

MakerPoincareDisk maker_poincare_disk(vec2 position, vec2 center, float time,
        float radius, float preset, float p_order, float q_order, float display_mode,
        float iterations, float spin, float stroke,
        vec3 interior, vec3 accent, vec3 ink, vec3 background) {
    radius = max(radius, 0.001);
    vec2 disk = (position-center)/radius;
    float pixel = 1.0/(max(u_resolution.y,1.0)*radius);
    float r = length(disk);
    float diskMask = 1.0-smoothstep(1.0-0.65*pixel,1.0+0.65*pixel,r);
    if (diskMask <= 0.0) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    int choice = int(clamp(floor(preset+0.5),0.0,5.0));
    
    vec2 order = choice==5 ? clamp(floor(vec2(p_order,q_order)+0.5),3.0,12.0)
                          : maker_isf_poincare_disk_tiling_2d_orders(min(choice,4));
    const float pi = 3.14159265359;
    float wedge = pi/order.x;
    float cosB = cos(pi/order.y);
    float sinA = sin(wedge);
    float discriminant = cosB*cosB-sinA*sinA;
    vec3 rim = mix(interior,ink,0.45);
    if (discriminant <= 0.000001) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    // The side mirror is a circle that meets the disk boundary orthogonally.
    float mirrorCenter = cosB/sqrt(discriminant);
    float mirrorRadius = sinA/sqrt(discriminant);
    vec2 circle = vec2(mirrorCenter,0.0);
    float fadeStart = clamp(1.0-9.0*pixel,0.65,0.965);
    float fadeEnd = clamp(fadeStart+max(4.0*pixel,0.015),fadeStart+0.001,0.995);
    float detail = 1.0-smoothstep(fadeStart,fadeEnd,r);
    if (detail <= 0.0) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float heading = r>0.0 ? atan(disk.y,disk.x) : 0.0;
    heading -= radians(mod(time*spin,360.0));
    vec2 z = r*vec2(cos(heading),sin(heading));
    float dilation = 1.0;
    float parity = 0.0;
    bool found = false;
    int limit = int(clamp(floor(iterations+0.5),4.0,32.0));
    for (int i=0; i<32; ++i) {
        if (i>=limit) break;
        float lengthZ = length(z);
        float angle = lengthZ>0.0 ? atan(z.y,z.x) : 0.0;
        // Collapse rotations and the two radial mirrors into one sector fold.
        float wrapped = mod(angle+wedge,2.0*wedge)-wedge;
        if (wrapped<0.0) parity = 1.0-parity;
        z = lengthZ*vec2(cos(wrapped),abs(sin(wrapped)));
        vec2 delta = z-circle;
        float dist2 = dot(delta,delta);
        if (dist2 >= mirrorRadius*mirrorRadius) {
            found = true;
            break;
        }
        float factor = (mirrorRadius*mirrorRadius)/max(dist2,1e-10);
        z = circle+delta*factor;
        dilation *= factor;
        parity = 1.0-parity;
    }
    if (!found) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float polygonEdge = max(length(z-circle)-mirrorRadius,0.0);
    bool chambers = display_mode>=0.5;
    float chamberEdge = min(z.y,dot(z,vec2(sinA,-cos(wedge))));
    float edge = chambers ? min(polygonEdge,chamberEdge) : polygonEdge;
    // Convert the folded distance to a first-order screen-space distance.
    float edgePixels = edge/max(dilation*pixel,1e-7);
    float coverage = 1.0-smoothstep(max(0.0,stroke-0.65),stroke+0.65,edgePixels);
    float blend = chambers ? parity : 1.0-smoothstep(0.0,mirrorCenter-mirrorRadius,polygonEdge);
    vec3 fill = mix(interior,accent,blend);
    vec3 pattern = mix(fill,ink,coverage);
    return MakerPoincareDisk(mix(background,mix(rim,pattern,detail),diskMask),
                             coverage*detail*diskMask,diskMask,z);
}
#else
struct MakerPoincareDisk {
    vec3 color;
    float edge_mask;
    float disk_mask;
    vec2 local;
};

MakerPoincareDisk maker_poincare_disk(vec2 position, vec2 center, float time,
        float radius, float preset, float p_order, float q_order, float display_mode,
        float iterations, float spin, float stroke,
        vec3 interior, vec3 accent, vec3 ink, vec3 background) {
    radius = max(radius, 0.001);
    vec2 disk = (position-center)/radius;
    float pixel = 1.0/(max(u_resolution.y,1.0)*radius);
    float r = length(disk);
    float diskMask = 1.0-smoothstep(1.0-0.65*pixel,1.0+0.65*pixel,r);
    if (diskMask <= 0.0) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    int choice = int(clamp(floor(preset+0.5),0.0,5.0));
    const vec2 orders[5] = vec2[5](vec2(7,3),vec2(5,4),vec2(4,5),vec2(3,7),vec2(8,3));
    vec2 order = choice==5 ? clamp(floor(vec2(p_order,q_order)+0.5),3.0,12.0)
                          : orders[min(choice,4)];
    const float pi = 3.14159265359;
    float wedge = pi/order.x;
    float cosB = cos(pi/order.y);
    float sinA = sin(wedge);
    float discriminant = cosB*cosB-sinA*sinA;
    vec3 rim = mix(interior,ink,0.45);
    if (discriminant <= 0.000001) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    // The side mirror is a circle that meets the disk boundary orthogonally.
    float mirrorCenter = cosB/sqrt(discriminant);
    float mirrorRadius = sinA/sqrt(discriminant);
    vec2 circle = vec2(mirrorCenter,0.0);
    float fadeStart = clamp(1.0-9.0*pixel,0.65,0.965);
    float fadeEnd = clamp(fadeStart+max(4.0*pixel,0.015),fadeStart+0.001,0.995);
    float detail = 1.0-smoothstep(fadeStart,fadeEnd,r);
    if (detail <= 0.0) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float heading = r>0.0 ? atan(disk.y,disk.x) : 0.0;
    heading -= radians(mod(time*spin,360.0));
    vec2 z = r*vec2(cos(heading),sin(heading));
    float dilation = 1.0;
    float parity = 0.0;
    bool found = false;
    int limit = int(clamp(floor(iterations+0.5),4.0,32.0));
    for (int i=0; i<32; ++i) {
        if (i>=limit) break;
        float lengthZ = length(z);
        float angle = lengthZ>0.0 ? atan(z.y,z.x) : 0.0;
        // Collapse rotations and the two radial mirrors into one sector fold.
        float wrapped = mod(angle+wedge,2.0*wedge)-wedge;
        if (wrapped<0.0) parity = 1.0-parity;
        z = lengthZ*vec2(cos(wrapped),abs(sin(wrapped)));
        vec2 delta = z-circle;
        float dist2 = dot(delta,delta);
        if (dist2 >= mirrorRadius*mirrorRadius) {
            found = true;
            break;
        }
        float factor = (mirrorRadius*mirrorRadius)/max(dist2,1e-10);
        z = circle+delta*factor;
        dilation *= factor;
        parity = 1.0-parity;
    }
    if (!found) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float polygonEdge = max(length(z-circle)-mirrorRadius,0.0);
    bool chambers = display_mode>=0.5;
    float chamberEdge = min(z.y,dot(z,vec2(sinA,-cos(wedge))));
    float edge = chambers ? min(polygonEdge,chamberEdge) : polygonEdge;
    // Convert the folded distance to a first-order screen-space distance.
    float edgePixels = edge/max(dilation*pixel,1e-7);
    float coverage = 1.0-smoothstep(max(0.0,stroke-0.65),stroke+0.65,edgePixels);
    float blend = chambers ? parity : 1.0-smoothstep(0.0,mirrorCenter-mirrorRadius,polygonEdge);
    vec3 fill = mix(interior,accent,blend);
    vec3 pattern = mix(fill,ink,coverage);
    return MakerPoincareDisk(mix(background,mix(rim,pattern,detail),diskMask),
                             coverage*detail*diskMask,diskMask,z);
}
#endif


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
  vec2 v83_p3=maker_poincare_disk(maker_uv, vec2(0.0), u_time, u_n83_radius, u_n83_preset, u_n83_p_order, u_n83_q_order, u_n83_display, u_n83_iterations, u_n83_spin, u_n83_stroke, u_n83_interior, u_n83_accent, u_n83_ink, u_n83_background).local;
  vec3 v74_p1=maker_sg3_render(v83_p3,vec3(0.0),maker_sg3_config(u_time,u_n74_family,u_n74_fixed_teeth,u_n74_rolling_teeth,u_n74_radius,u_n74_pen_count,u_n74_offset,u_n74_offset_step,u_n74_pen_step,u_n74_pen_rpm,u_n74_offset_mod,u_n74_tilt,u_n74_tilt_mod,u_n74_tilt_lobes,u_n74_lift,u_n74_lift_lobes,u_n74_shape_speed,u_n74_pulse,u_n74_pulse_rate,u_n74_trace_mode,u_n74_trace_speed,u_n74_trail_length,u_n74_segments,u_n74_tube,u_n74_tube_scale,u_n74_tube_pulse,u_n74_angle_x,u_n74_angle_y,u_n74_angle_z,u_n74_rpm_x,u_n74_rpm_y,u_n74_rpm_z,u_n74_palette_cycles,u_n74_palette_speed,u_n74_c0,u_n74_c1,u_n74_c2,u_n74_c3),u_n74_radius,u_n74_pulse,u_n74_glow,u_n74_glow_width,1.0/max(u_resolution.y,1.0));
  fragColor=vec4(clamp(v74_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
