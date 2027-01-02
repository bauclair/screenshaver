#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Masked Color Blend — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Geodesic Surface Wave Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":88,"module_id":"screenshaver.compositing.masked_color_blend","name":"Masked Color Blend"},{"id":223,"module_id":"screenshaver.dynamics.geodesic_surface_wave_field_3d","name":"Geodesic Surface Wave Field 3D"}],"connections":[{"from":{"node":88,"id":"color","name":"Blended Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":223,"id":"rgb_buffer","name":"RGB Buffer","ty":"render_buffer_2d"},"to":{"node":88,"id":"rgb_a_buffer","name":"RGB A Buffer","ty":"render_buffer_2d"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0;
vec3 maker_buffer_value_88_0(vec2 p){return texture(iChannel0, p * (float(textureSize(iChannel0,0).y) / vec2(textureSize(iChannel0,0))) + vec2(0.5)).rgb;}
const float u_n88_influence = 1e0;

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
  vec3 v88_p0=mix(maker_buffer_value_88_0(maker_uv),vec3(1.0,0.3,0.1),clamp(maker_uv.x*u_n88_influence,0.0,1.0));
  fragColor=vec4(clamp(v88_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[null,null,null,null],"size":null,"source":"#version 330 core\n/*\n * Created using Screenshaver Maker\n * Download Screenshaver at https://github.com/bauclair/screenshaver\n * GLSL_format: Native\n * Maker modules used to create this shader:\n * Geodesic Surface Wave Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me\n */\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime;\n#define u_resolution (iResolution.xy)\n#define u_time (iTime)\nconst vec2 u_viewport_origin=vec2(0.0);\nconst float u_n223_mode = 0e0;\nconst float u_n223_radius = 1e0;\nconst float u_n223_amplitude = 2e-1;\nconst float u_n223_frequency = 1.3e1;\nconst float u_n223_speed = 2.4e1;\nconst float u_n223_damping = 2.8e-1;\nconst float u_n223_interval = 2e0;\nconst float u_n223_width = 1.3e1;\nconst float u_n223_count = 2e0;\nconst float u_n223_lon1 = -1.05e2;\nconst float u_n223_lat1 = 2.8e1;\nconst float u_n223_phase1 = 0e0;\nconst float u_n223_lon2 = -4.8e1;\nconst float u_n223_lat2 = -1.8e1;\nconst float u_n223_phase2 = 7.5e1;\nconst float u_n223_lon3 = 9.4285706e1;\nconst float u_n223_lat3 = 1.2e1;\nconst float u_n223_phase3 = 1.5e2;\nconst float u_n223_lon4 = 4.2e1;\nconst float u_n223_lat4 = -4.5e1;\nconst float u_n223_phase4 = 2.3e2;\nconst float u_n223_angle_x = 0e0;\nconst float u_n223_angle_y = 0e0;\nconst float u_n223_angle_z = 0e0;\nconst float u_n223_rpm_x = 3.9999995e0;\nconst float u_n223_rpm_y = 2e0;\nconst float u_n223_rpm_z = 0e0;\nconst float u_n223_glow = 9e-1;\nconst vec3 u_n223_base = vec3(6.492302e-1,2.869717e-1,5.3852737e-2);\nconst vec3 u_n223_trough = vec3(6.224833e-1,5.211245e-1,2.9426493e-2);\nconst vec3 u_n223_crest_color = vec3(3.9201307e-1,4.9160177e-1,5.556886e-1);\nconst vec3 u_n223_bg = vec3(2.869717e-1,5.3852737e-2,6.492302e-1);\n\nfloat maker_twisted_ring(vec3 p,float radius,float w,float h,float twists,float fold){\n vec2 q=vec2(length(p.xz)-radius,p.y);float a=atan(p.x,p.z)*twists;\n mat2 r=mat2(cos(a),sin(a),-sin(a),cos(a));q=r*q;q.y=abs(q.y)-fold;\n vec2 d=abs(q)-vec2(w,h);return length(max(d,0.0))+min(max(d.x,d.y),0.0);\n}\nfloat maker_sequential_morph(float a,float b,float c,float d,float time,float hold){\n float t=mod(time,4.0);float f=clamp((fract(t)-hold)/max(1.0-hold,0.001),0.0,1.0);f=f*f*(3.0-2.0*f);\n return t<1.0?mix(a,b,f):t<2.0?mix(b,c,f):t<3.0?mix(c,d,f):mix(d,a,f);\n}\nvec3 maker_rotate_3d(vec3 p,float xy,float yz,float xz){\n mat2 a=mat2(cos(xy),sin(xy),-sin(xy),cos(xy));\n mat2 b=mat2(cos(yz),sin(yz),-sin(yz),cos(yz));\n mat2 c=mat2(cos(xz),sin(xz),-sin(xz),cos(xz));\n p.xy=a*p.xy;p.yz=b*p.yz;p.xz=c*p.xz;return p;\n}\n// Original analytic superposition of great-circle waves on a sphere.\n// The radial residual is zero on the displaced surface; it is not an exact SDF.\nconst float GSW_PI=3.141592653589793;\nconst float GSW_TAU=6.283185307179586;\nstruct MakerGSWConfig {\n    float radius; float amplitude; float frequency; float speed;\n    float damping; float interval; float width; float time;\n    int count; int mode;\n    vec3 angles;\n    vec3 e1; vec3 e2; vec3 e3; vec3 e4;\n    vec4 phase;\n};\nvec3 maker_gsw_emitter(float lon,float lat){\n    lon*=GSW_PI/180.0; lat*=GSW_PI/180.0;\n    return vec3(cos(lat)*cos(lon),sin(lat),cos(lat)*sin(lon));\n}\nMakerGSWConfig maker_gsw_config(float tm,float radius,float amp,float freq,float sp,float damp,float interval,float width,float count,float mode,vec3 degrees,vec3 rpm,vec4 longitude,vec4 latitude,vec4 phase){\n    MakerGSWConfig c;\n    c.radius=max(radius,0.1);c.amplitude=clamp(amp,0.0,0.2)*c.radius;\n    c.frequency=clamp(freq,1.0,18.0);c.speed=sp*GSW_PI/180.0;\n    c.damping=max(damp,0.0);c.interval=max(interval,0.25);c.width=clamp(width,4.0,45.0)*GSW_PI/180.0;\n    c.time=tm;c.count=int(clamp(floor(count+0.5),1.0,4.0));\n    c.mode=int(clamp(floor(mode+0.5),0.0,2.0));\n    c.angles=degrees*(GSW_PI/180.0)+GSW_TAU*fract(tm*rpm/60.0);\n    c.e1=maker_gsw_emitter(longitude.x,latitude.x);c.e2=maker_gsw_emitter(longitude.y,latitude.y);\n    c.e3=maker_gsw_emitter(longitude.z,latitude.z);c.e4=maker_gsw_emitter(longitude.w,latitude.w);\n    c.phase=phase/360.0;\n    return c;\n}\nvec2 maker_gsw_rot(vec2 p,float a){float s=sin(a),c=cos(a);return vec2(c*p.x-s*p.y,s*p.x+c*p.y);}\nvec3 maker_gsw_local(vec3 p,vec3 a){\n    p.xy=maker_gsw_rot(p.xy,-a.z);\n    p.zx=maker_gsw_rot(p.zx,-a.y);\n    p.yz=maker_gsw_rot(p.yz,-a.x);\n    return p;\n}\nstruct MakerGSWSample {float displacement;float intensity;float crest;float interference;float nearest;};\nMakerGSWSample maker_gsw_sample(vec3 p,MakerGSWConfig c){\n    float len=length(p);\n    vec3 d=maker_gsw_local(len>0.00001?p/len:vec3(0.0,1.0,0.0),c.angles);\n    float sum=0.0,energy=0.0,nearest=GSW_PI;\n    for(int i=0;i<4;++i){\n        if(i>=c.count)break;\n        vec3 e=c.e1;float phase=c.phase.x;\n        if(i==1){e=c.e2;phase=c.phase.y;}\n        if(i==2){e=c.e3;phase=c.phase.z;}\n        if(i==3){e=c.e4;phase=c.phase.w;}\n        float theta=acos(clamp(dot(d,e),-1.0,1.0));\n        nearest=min(nearest,theta);\n        // Taper the source and antipode to avoid singular radial gradients.\n        float envelope=exp(-c.damping*theta)*smoothstep(0.0,0.12,theta)*smoothstep(0.0,0.12,GSW_PI-theta);\n        float offset=theta-c.time*c.speed;\n        float w=sin(c.frequency*offset+GSW_TAU*phase);\n        if(c.mode==1){\n            float spacing=max(abs(c.speed)*c.interval,0.30);\n            float gap=abs(fract(offset/spacing+phase+0.5)-0.5)*spacing;\n            float band=min(c.width,0.48*spacing);\n            envelope*=1.0-smoothstep(0.0,band,gap);\n        }else if(c.mode==2){\n            float age=fract(c.time*c.speed/GSW_PI+phase);\n            float front=age*GSW_PI;\n            float delta=theta-front;\n            envelope*=smoothstep(0.0,0.12,age)*(1.0-smoothstep(0.88,1.0,age));\n            envelope*=1.0-smoothstep(0.0,c.width,abs(delta));\n            w=cos(c.frequency*delta);\n        }\n        float v=w*envelope;sum+=v;energy+=v*v;\n    }\n    float inv=1.0/float(c.count);\n    MakerGSWSample s;\n    s.interference=clamp(sum*inv,-1.0,1.0);\n    s.displacement=c.amplitude*s.interference;\n    s.intensity=clamp(energy*inv,0.0,1.0);\n    s.crest=smoothstep(0.06,0.36,s.interference);\n    s.nearest=nearest*180.0/GSW_PI;\n    return s;\n}\nfloat maker_gsw_residual(vec3 p,MakerGSWConfig c){\n    return length(p)-c.radius-maker_gsw_sample(p,c).displacement;\n}\nfloat maker_gsw_distance(vec3 p,MakerGSWConfig c){\n    // Slope bound inside the enclosing annulus. Outside it the enclosing\n    // spheres provide a useful conservative advance. Preserve the zero set.\n    float len=length(p);\n    if(c.amplitude<0.000001)return len-c.radius;\n    float outer=len-c.radius-c.amplitude;\n    float inner=len-c.radius+c.amplitude;\n    float slope=c.frequency+c.damping+25.0;\n    if(c.mode==1)slope+=1.5/min(c.width,0.48*max(abs(c.speed)*c.interval,0.30));\n    if(c.mode==2)slope+=1.5/c.width;\n    float bound=1.0+c.amplitude*slope/max(c.radius-c.amplitude,0.001);\n    float f=maker_gsw_residual(p,c)/bound;\n    return f>=0.0?max(f,outer):min(f,inner);\n}\nvec3 maker_gsw_surface_color(MakerGSWSample s,vec3 base,vec3 trough,vec3 crest){\n    vec3 dark=mix(base,trough,smoothstep(0.02,0.37,-s.interference));\n    return mix(dark,crest,s.crest);\n}\nvec3 maker_gsw_render(vec2 uv,MakerGSWConfig c,vec3 base,vec3 trough,vec3 crest,vec3 bg,float glow){\n    // Orthographic front view; bounded ray interval and first-root refinement.\n    vec3 ro=vec3(uv*2.65*c.radius,-3.0*c.radius);\n    vec3 rd=vec3(0.0,0.0,1.0);\n    float outer=c.radius+c.amplitude+0.002*c.radius;\n    float disc=outer*outer-dot(ro.xy,ro.xy);\n    vec3 background=bg*(0.65+0.35*exp(-1.8*dot(uv,uv)));\n    if(disc<=0.0)return background;\n    float halfspan=sqrt(max(disc,0.0));\n    float lo=-ro.z-halfspan,hi=-ro.z+halfspan;\n    float last=lo;\n    float best=1e9;bool hit=false;\n    float a=lo,b=lo;\n    // A fixed bracket search avoids visibility instability from an overestimated SDF.\n    for(int i=0;i<112;++i){\n        float t=mix(lo,hi,float(i+1)/112.0);\n        float f=maker_gsw_residual(ro+rd*t,c);\n        best=min(best,abs(f));\n        if(f<=0.0){a=last;b=t;hit=true;break;}\n        last=t;\n    }\n    if(!hit)return background+crest*(0.08*glow*exp(-best/max(0.022*c.radius,0.0001)));\n    for(int i=0;i<9;++i){\n        float mid=0.5*(a+b);\n        if(maker_gsw_residual(ro+rd*mid,c)>0.0)a=mid;else b=mid;\n    }\n    vec3 p=ro+rd*(0.5*(a+b));\n    MakerGSWSample s=maker_gsw_sample(p,c);\n    float h=0.0015*c.radius;\n    vec3 x=vec3(h,0.0,0.0),y=vec3(0.0,h,0.0),z=vec3(0.0,0.0,h);\n    vec3 n=normalize(vec3(maker_gsw_residual(p+x,c)-maker_gsw_residual(p-x,c),maker_gsw_residual(p+y,c)-maker_gsw_residual(p-y,c),maker_gsw_residual(p+z,c)-maker_gsw_residual(p-z,c)));\n    vec3 light=normalize(vec3(-0.55,0.8,-1.0));\n    float lambert=max(dot(light,n),0.0);\n    float rim=pow(1.0-clamp(dot(n,-rd),0.0,1.0),2.5);\n    float gloss=pow(max(dot(n,normalize(light-rd)),0.0),32.0);\n    vec3 color=maker_gsw_surface_color(s,base,trough,crest)*(0.43+0.57*lambert);\n    color+=crest*(0.23*rim+glow*(0.27*s.crest+0.12*sqrt(s.intensity)))+vec3(0.1)*gloss;\n    return clamp(color,0.0,1.0);\n}\n\nvoid main(){\n  vec2 maker_uv=(gl_FragCoord.xy-u_viewport_origin-0.5*u_resolution)/max(u_resolution.y,1.0);\n  vec3 v223_p1=maker_gsw_render(maker_uv,maker_gsw_config(u_time,u_n223_radius,u_n223_amplitude,u_n223_frequency,u_n223_speed,u_n223_damping,u_n223_interval,u_n223_width,u_n223_count,u_n223_mode,vec3(u_n223_angle_x,u_n223_angle_y,u_n223_angle_z),vec3(u_n223_rpm_x,u_n223_rpm_y,u_n223_rpm_z),vec4(u_n223_lon1,u_n223_lon2,u_n223_lon3,u_n223_lon4),vec4(u_n223_lat1,u_n223_lat2,u_n223_lat3,u_n223_lat4),vec4(u_n223_phase1,u_n223_phase2,u_n223_phase3,u_n223_phase4)),u_n223_base,u_n223_trough,u_n223_crest_color,u_n223_bg,u_n223_glow);\n  fragColor=vec4(v223_p1,1.0);\n}\n"}],"image":[{"buffer":0,"previous":false},null,null,null],"spatial":true}
