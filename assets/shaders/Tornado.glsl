#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Tornadic Vortices Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Stereographic Sphere Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Geodesic Surface Wave Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":168,"module_id":"screenshaver.volumetrics.tornadic_vortices_field_3d","name":"Tornadic Vortices Field 3D"},{"id":197,"module_id":"screenshaver.coordinates.stereographic_sphere_projection","name":"Stereographic Sphere Projection"},{"id":206,"module_id":"screenshaver.dynamics.geodesic_surface_wave_field_3d","name":"Geodesic Surface Wave Field 3D"}],"connections":[{"from":{"node":168,"id":"warped","name":"Warped Position","ty":"vec3"},"to":{"node":197,"id":"center","name":"Sphere Center","ty":"vec3"}},{"from":{"node":197,"id":"plane_out","name":"Projected Plane Position","ty":"vec2"},"to":{"node":206,"id":"view_position","name":"View Position","ty":"vec2"}},{"from":{"node":206,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n168_height = 1.0910715e0;
const float u_n168_foot = 5.3720236e-2;
const float u_n168_top = 3.4142858e-1;
const float u_n168_speed = 2.5714288e0;
const float u_n168_lean = 0e0;
const float u_n168_turbulence = 1.00000024e-1;
const float u_n168_count = 3.835714e0;
const float u_n168_scale = 4.6e-2;
const float u_n168_gain = 6.9e-1;
const float u_n168_warp = 8.5e-1;
const float u_n197_radius = 1e0;
const float u_n197_axis = 1e0;
const float u_n197_pole = 0e0;
const float u_n197_plane_scale = 1e0;
const float u_n197_floor = 1e-6;
const float u_n197_cap = 1e4;
const float u_n206_mode = 0e0;
const float u_n206_radius = 1e0;
const float u_n206_amplitude = 4.5e-2;
const float u_n206_frequency = 1.3e1;
const float u_n206_speed = 2.6142857e1;
const float u_n206_damping = 2.8e-1;
const float u_n206_interval = 2e0;
const float u_n206_width = 1.3e1;
const float u_n206_count = 2e0;
const float u_n206_lon1 = -1.05e2;
const float u_n206_lat1 = 2.8e1;
const float u_n206_phase1 = 0e0;
const float u_n206_lon2 = -4.8e1;
const float u_n206_lat2 = -1.8e1;
const float u_n206_phase2 = 7.5e1;
const float u_n206_lon3 = 1.75e2;
const float u_n206_lat3 = 1.2e1;
const float u_n206_phase3 = 1.5e2;
const float u_n206_lon4 = 4.2e1;
const float u_n206_lat4 = -4.5e1;
const float u_n206_phase4 = 2.3e2;
const float u_n206_angle_x = 0e0;
const float u_n206_angle_y = 0e0;
const float u_n206_angle_z = 0e0;
const float u_n206_rpm_x = 0e0;
const float u_n206_rpm_y = 2e0;
const float u_n206_rpm_z = 0e0;
const float u_n206_glow = 1.2511904e0;
const vec3 u_n206_base = vec3(4.134109e-1,7.889514e-1,8.518095e-1);
const vec3 u_n206_trough = vec3(4.9404535e-1,6.481311e-3,7.645268e-1);
const vec3 u_n206_crest_color = vec3(4.3177095e-1,2.270096e-1,2.3570666e-2);
const vec3 u_n206_bg = vec3(6.29767e-1,1.1009428e-1,3.6154705e-1);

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

struct MakerSSP {vec3 sphere;vec2 plane;vec3 normal;float fv;float iv;};
vec3 maker_ssp_pack(vec3 p,float axis){return axis<0.5?p.zxy:(axis<1.5?p.yzx:p);}
vec3 maker_ssp_unpack(vec3 p,float axis){return axis<0.5?p.yzx:(axis<1.5?p.zxy:p);}
MakerSSP maker_ssp(vec2 plane,vec3 sphere,vec3 center,float radius,float axis,float pole,float scale,float eps,float cap){
 MakerSSP r=MakerSSP(vec3(0.0),vec2(0.0),vec3(0.0),0.0,0.0);if(any(isnan(center))||any(isinf(center))||any(greaterThan(abs(center),vec3(1e8))))return r;
 float signp=pole<0.5?1.0:-1.0;
 if(!any(isnan(plane))&&!any(isinf(plane))&&all(lessThanEqual(abs(plane),vec2(1e8)))){vec2 q=plane/scale;float d=dot(q,q);vec3 n=vec3(2.0*q,signp*(d-1.0))/(1.0+d);r.normal=maker_ssp_pack(n,axis);r.sphere=center+radius*r.normal;r.fv=1.0;}
 if(!any(isnan(sphere))&&!any(isinf(sphere))&&all(lessThanEqual(abs(sphere),vec3(1e8)))){vec3 q=maker_ssp_unpack(sphere-center,axis);float l=length(q);if(l>1e-12){q/=l;float den=1.0-signp*q.z;if(den>=eps){vec2 v=scale*q.xy/den;if(length(v)<=cap){r.plane=v;r.iv=1.0;}}}}
 return r;
}
// Original analytic superposition of great-circle waves on a sphere.
// The radial residual is zero on the displaced surface; it is not an exact SDF.
const float GSW_PI=3.141592653589793;
const float GSW_TAU=6.283185307179586;
struct MakerGSWConfig {
    float radius; float amplitude; float frequency; float speed;
    float damping; float interval; float width; float time;
    int count; int mode;
    vec3 angles;
    vec3 e1; vec3 e2; vec3 e3; vec3 e4;
    vec4 phase;
};
vec3 maker_gsw_emitter(float lon,float lat){
    lon*=GSW_PI/180.0; lat*=GSW_PI/180.0;
    return vec3(cos(lat)*cos(lon),sin(lat),cos(lat)*sin(lon));
}
MakerGSWConfig maker_gsw_config(float tm,float radius,float amp,float freq,float sp,float damp,float interval,float width,float count,float mode,vec3 degrees,vec3 rpm,vec4 longitude,vec4 latitude,vec4 phase){
    MakerGSWConfig c;
    c.radius=max(radius,0.1);c.amplitude=clamp(amp,0.0,0.2)*c.radius;
    c.frequency=clamp(freq,1.0,18.0);c.speed=sp*GSW_PI/180.0;
    c.damping=max(damp,0.0);c.interval=max(interval,0.25);c.width=clamp(width,4.0,45.0)*GSW_PI/180.0;
    c.time=tm;c.count=int(clamp(floor(count+0.5),1.0,4.0));
    c.mode=int(clamp(floor(mode+0.5),0.0,2.0));
    c.angles=degrees*(GSW_PI/180.0)+GSW_TAU*fract(tm*rpm/60.0);
    c.e1=maker_gsw_emitter(longitude.x,latitude.x);c.e2=maker_gsw_emitter(longitude.y,latitude.y);
    c.e3=maker_gsw_emitter(longitude.z,latitude.z);c.e4=maker_gsw_emitter(longitude.w,latitude.w);
    c.phase=phase/360.0;
    return c;
}
vec2 maker_gsw_rot(vec2 p,float a){float s=sin(a),c=cos(a);return vec2(c*p.x-s*p.y,s*p.x+c*p.y);}
vec3 maker_gsw_local(vec3 p,vec3 a){
    p.xy=maker_gsw_rot(p.xy,-a.z);
    p.zx=maker_gsw_rot(p.zx,-a.y);
    p.yz=maker_gsw_rot(p.yz,-a.x);
    return p;
}
struct MakerGSWSample {float displacement;float intensity;float crest;float interference;float nearest;};
MakerGSWSample maker_gsw_sample(vec3 p,MakerGSWConfig c){
    float len=length(p);
    vec3 d=maker_gsw_local(len>0.00001?p/len:vec3(0.0,1.0,0.0),c.angles);
    float sum=0.0,energy=0.0,nearest=GSW_PI;
    for(int i=0;i<4;++i){
        if(i>=c.count)break;
        vec3 e=c.e1;float phase=c.phase.x;
        if(i==1){e=c.e2;phase=c.phase.y;}
        if(i==2){e=c.e3;phase=c.phase.z;}
        if(i==3){e=c.e4;phase=c.phase.w;}
        float theta=acos(clamp(dot(d,e),-1.0,1.0));
        nearest=min(nearest,theta);
        // Taper the source and antipode to avoid singular radial gradients.
        float envelope=exp(-c.damping*theta)*smoothstep(0.0,0.12,theta)*smoothstep(0.0,0.12,GSW_PI-theta);
        float offset=theta-c.time*c.speed;
        float w=sin(c.frequency*offset+GSW_TAU*phase);
        if(c.mode==1){
            float spacing=max(abs(c.speed)*c.interval,0.30);
            float gap=abs(fract(offset/spacing+phase+0.5)-0.5)*spacing;
            float band=min(c.width,0.48*spacing);
            envelope*=1.0-smoothstep(0.0,band,gap);
        }else if(c.mode==2){
            float age=fract(c.time*c.speed/GSW_PI+phase);
            float front=age*GSW_PI;
            float delta=theta-front;
            envelope*=smoothstep(0.0,0.12,age)*(1.0-smoothstep(0.88,1.0,age));
            envelope*=1.0-smoothstep(0.0,c.width,abs(delta));
            w=cos(c.frequency*delta);
        }
        float v=w*envelope;sum+=v;energy+=v*v;
    }
    float inv=1.0/float(c.count);
    MakerGSWSample s;
    s.interference=clamp(sum*inv,-1.0,1.0);
    s.displacement=c.amplitude*s.interference;
    s.intensity=clamp(energy*inv,0.0,1.0);
    s.crest=smoothstep(0.06,0.36,s.interference);
    s.nearest=nearest*180.0/GSW_PI;
    return s;
}
float maker_gsw_residual(vec3 p,MakerGSWConfig c){
    return length(p)-c.radius-maker_gsw_sample(p,c).displacement;
}
float maker_gsw_distance(vec3 p,MakerGSWConfig c){
    // Slope bound inside the enclosing annulus. Outside it the enclosing
    // spheres provide a useful conservative advance. Preserve the zero set.
    float len=length(p);
    if(c.amplitude<0.000001)return len-c.radius;
    float outer=len-c.radius-c.amplitude;
    float inner=len-c.radius+c.amplitude;
    float slope=c.frequency+c.damping+25.0;
    if(c.mode==1)slope+=1.5/min(c.width,0.48*max(abs(c.speed)*c.interval,0.30));
    if(c.mode==2)slope+=1.5/c.width;
    float bound=1.0+c.amplitude*slope/max(c.radius-c.amplitude,0.001);
    float f=maker_gsw_residual(p,c)/bound;
    return f>=0.0?max(f,outer):min(f,inner);
}
vec3 maker_gsw_surface_color(MakerGSWSample s,vec3 base,vec3 trough,vec3 crest){
    vec3 dark=mix(base,trough,smoothstep(0.02,0.37,-s.interference));
    return mix(dark,crest,s.crest);
}
vec3 maker_gsw_render(vec2 uv,MakerGSWConfig c,vec3 base,vec3 trough,vec3 crest,vec3 bg,float glow){
    // Orthographic front view; bounded ray interval and first-root refinement.
    vec3 ro=vec3(uv*2.65*c.radius,-3.0*c.radius);
    vec3 rd=vec3(0.0,0.0,1.0);
    float outer=c.radius+c.amplitude+0.002*c.radius;
    float disc=outer*outer-dot(ro.xy,ro.xy);
    vec3 background=bg*(0.65+0.35*exp(-1.8*dot(uv,uv)));
    if(disc<=0.0)return background;
    float halfspan=sqrt(max(disc,0.0));
    float lo=-ro.z-halfspan,hi=-ro.z+halfspan;
    float last=lo;
    float best=1e9;bool hit=false;
    float a=lo,b=lo;
    // A fixed bracket search avoids visibility instability from an overestimated SDF.
    for(int i=0;i<112;++i){
        float t=mix(lo,hi,float(i+1)/112.0);
        float f=maker_gsw_residual(ro+rd*t,c);
        best=min(best,abs(f));
        if(f<=0.0){a=last;b=t;hit=true;break;}
        last=t;
    }
    if(!hit)return background+crest*(0.08*glow*exp(-best/max(0.022*c.radius,0.0001)));
    for(int i=0;i<9;++i){
        float mid=0.5*(a+b);
        if(maker_gsw_residual(ro+rd*mid,c)>0.0)a=mid;else b=mid;
    }
    vec3 p=ro+rd*(0.5*(a+b));
    MakerGSWSample s=maker_gsw_sample(p,c);
    float h=0.0015*c.radius;
    vec3 x=vec3(h,0.0,0.0),y=vec3(0.0,h,0.0),z=vec3(0.0,0.0,h);
    vec3 n=normalize(vec3(maker_gsw_residual(p+x,c)-maker_gsw_residual(p-x,c),maker_gsw_residual(p+y,c)-maker_gsw_residual(p-y,c),maker_gsw_residual(p+z,c)-maker_gsw_residual(p-z,c)));
    vec3 light=normalize(vec3(-0.55,0.8,-1.0));
    float lambert=max(dot(light,n),0.0);
    float rim=pow(1.0-clamp(dot(n,-rd),0.0,1.0),2.5);
    float gloss=pow(max(dot(n,normalize(light-rd)),0.0),32.0);
    vec3 color=maker_gsw_surface_color(s,base,trough,crest)*(0.43+0.57*lambert);
    color+=crest*(0.23*rim+glow*(0.27*s.crest+0.12*sqrt(s.intensity)))+vec3(0.1)*gloss;
    return clamp(color,0.0,1.0);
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
  vec3 v168_p1=maker_tornado_warp(vec3(maker_uv,0.0), u_time, u_n168_height, u_n168_foot, u_n168_top, u_n168_speed, u_n168_lean, u_n168_turbulence, u_n168_warp);
  vec2 v197_p1=maker_ssp(maker_uv,vec3(0.0,-1.0,0.0),v168_p1,u_n197_radius,u_n197_axis,u_n197_pole,u_n197_plane_scale,u_n197_floor,u_n197_cap).plane;
  vec3 v206_p1=maker_gsw_render(v197_p1,maker_gsw_config(u_time,u_n206_radius,u_n206_amplitude,u_n206_frequency,u_n206_speed,u_n206_damping,u_n206_interval,u_n206_width,u_n206_count,u_n206_mode,vec3(u_n206_angle_x,u_n206_angle_y,u_n206_angle_z),vec3(u_n206_rpm_x,u_n206_rpm_y,u_n206_rpm_z),vec4(u_n206_lon1,u_n206_lon2,u_n206_lon3,u_n206_lon4),vec4(u_n206_lat1,u_n206_lat2,u_n206_lat3,u_n206_lat4),vec4(u_n206_phase1,u_n206_phase2,u_n206_phase3,u_n206_phase4)),u_n206_base,u_n206_trough,u_n206_crest_color,u_n206_bg,u_n206_glow);
  fragColor=vec4(clamp(v206_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
