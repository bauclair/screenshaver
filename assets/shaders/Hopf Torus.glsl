#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hopf Fibration Fiber Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":3,"module_id":"screenshaver.geometry.hopf_fibration_fiber_field_3d","name":"Hopf Fibration Fiber Field 3D"}],"connections":[{"from":{"node":3,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n3_count = 1.8e1;
const float u_n3_layout = 1e0;
const float u_n3_latitude_min = 1.005e2;
const float u_n3_latitude_max = 1.2167262e2;
const float u_n3_extent = 5.35e-1;
const float u_n3_phase = 2.5714287e1;
const float u_n3_projection_speed = 4.857143e1;
const float u_n3_tube = 1.4229168e-2;
const float u_n3_pulse_speed = -1.8785715e0;
const float u_n3_pulse_strength = 1e0;
const float u_n3_angle_x = 5.7714287e1;
const float u_n3_angle_y = 3.6e2;
const float u_n3_angle_z = -3.48e2;
const float u_n3_rpm_x = 4.1714287e0;
const float u_n3_rpm_y = 2e0;
const float u_n3_rpm_z = 0e0;
const vec3 u_n3_color_a = vec3(1.23800755e-1,6.9165623e-1,3.174479e-1);
const vec3 u_n3_color_b = vec3(6.468118e-2,2.2316515e-2,6.748986e-1);
const vec3 u_n3_pulse_color = vec3(5.3846943e-1,4.7796994e-2,6.4027786e-2);
const vec3 u_n3_background = vec3(0e0,0e0,0e0);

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
// Finite fibers of the Hopf map, stereographically projected from S^3.
// For eta=half base colatitude and base azimuth phi the projected fiber is
// the exact circle C+R*(e*cos(t)+f*sin(t)). No sampled curve approximation.
const float maker_hf_tau=6.28318530718;
struct MakerHFCircle {vec3 center;vec3 e;vec3 f;vec3 normal;float radius;};
struct MakerHFSpec {int count;float low;float high;float scale;float phase;float tube;float layoutMode;};
mat3 maker_hf_rotation(vec3 deg,vec3 rpm,float time){
    vec3 a=radians(mod(deg+360.0*fract(rpm*time/60.0),360.0));
    vec3 c=cos(a),s=sin(a);
    return mat3(c.z,s.z,0,-s.z,c.z,0,0,0,1)*mat3(c.y,0,-s.y,0,1,0,s.y,0,c.y)*mat3(1,0,0,0,c.x,s.x,0,-s.x,c.x);
}
vec3 maker_hf_inverse(mat3 m,vec3 v){return vec3(dot(m[0],v),dot(m[1],v),dot(m[2],v));}
MakerHFSpec maker_hf_setup(float time,float count,float layoutMode,float latitude_min,float latitude_max,float extent,float phase,float projection_speed,float tube){
    float low=radians(0.5*clamp(min(latitude_min,latitude_max),5.0,130.0));
    float high=radians(0.5*clamp(max(latitude_min,latitude_max),5.0,130.0));
    // The chart excludes the projection pole: cos(eta)>=cos(65 deg).
    // The largest centerline extent is exactly scale*(1+sin(high))/cos(high).
    float r=max(extent,0.001),scale=r*cos(high)/(1.0+sin(high));
    return MakerHFSpec(int(clamp(floor(count+0.5),2.0,24.0)),low,high,scale,
        maker_hf_tau*fract(phase/360.0+projection_speed*time/360.0),clamp(tube,0.0005,0.08)*r,layoutMode);
}
MakerHFCircle maker_hf_circle(MakerHFSpec s,int i){
    float idx=float(i),n=float(s.count),eta,phi;
    if(s.layoutMode<0.5){
        // Uniform colatitude cap area sampling, golden-angle azimuth.
        float h=mix(cos(2.0*s.low),cos(2.0*s.high),(idx+0.5)/n);
        eta=0.5*acos(clamp(h,-1.0,1.0));phi=idx*2.39996322973;
    }else if(s.layoutMode<1.5){
        eta=0.5*(s.low+s.high);phi=maker_hf_tau*idx/n;
    }else{
        int bands=min(s.count,3),band=i-(i/bands)*bands;
        int actual=(s.count-1-band)/bands+1;
        eta=mix(s.low,s.high,float(band)/float(max(bands-1,1)));
        phi=maker_hf_tau*(float(i/bands)+0.35*float(band))/float(max(actual,1));
    }
    phi+=s.phase;
    float si=sin(eta),co=cos(eta),sp=sin(phi),cp=cos(phi);
    vec3 e=vec3(sp,cp,0),f=vec3(-co*cp,co*sp,-si);
    float r=s.scale/co;
    return MakerHFCircle(e*(r*si),e,f,cross(e,f),r);
}
float maker_hf_circle_distance(vec3 p,MakerHFCircle c){
    vec3 q=p-c.center;
    float height=dot(q,c.normal);
    vec2 v=vec2(dot(q,c.e),dot(q,c.f));
    return length(vec2(length(v)-c.radius,height));
}
struct MakerHFField {float distance;float centerline;float index;float phase;vec3 nearest;};
MakerHFField maker_hf_field(vec3 position,vec3 center,MakerHFSpec s,mat3 rotation){
    vec3 p=maker_hf_inverse(rotation,position-center);
    float best=1e10,idx=0.0,phase=0.0;
    vec3 nearest=vec3(0.0);
    for(int i=0;i<24;i++){
        if(i>=s.count)break;
        MakerHFCircle c=maker_hf_circle(s,i);
        vec3 q=p-c.center;
        vec2 v=vec2(dot(q,c.e),dot(q,c.f));
        float r=length(v);
        float d=length(vec2(r-c.radius,dot(q,c.normal)));
        if(d<best){
            best=d;idx=float(i);
            vec2 unit=r>1e-8?v/r:vec2(1,0);
            nearest=c.center+c.radius*(unit.x*c.e+unit.y*c.f);
            phase=fract(atan(unit.y,unit.x)/maker_hf_tau);
        }
    }
    return MakerHFField(best-s.tube,best,idx,phase,center+rotation*nearest);
}
struct MakerHFRender {vec3 color;float mask;vec3 normal;float surface_z;float fiber_index;};
// Orthographic ray in local space. Intersect the torus bounding sphere and
// its plane slab before tracing. Point-to-circle minus tube is an exact SDF
// outside each fiber. The per-fiber interval and step caps are independent.
float maker_hf_hit(vec3 ro,vec3 rd,MakerHFCircle c,float tube,float limit){
    vec3 o=ro-c.center;float outer=c.radius+tube;
    float b=dot(o,rd),h=b*b-dot(o,o)+outer*outer;
    if(h<0.0)return limit;
    float root=sqrt(h),lo=max(0.0,-b-root),hi=min(limit,-b+root);
    float y=dot(o,c.normal),dy=dot(rd,c.normal);
    if(abs(dy)<1e-7){if(abs(y)>tube)return limit;}
    else{
        float a=(-tube-y)/dy,z=(tube-y)/dy;
        lo=max(lo,min(a,z));hi=min(hi,max(a,z));
    }
    if(lo>hi)return limit;
    // Remove the central sphere of the hole when the ray traverses it.
    // A torus has no points with distance from its center < R-tube.
    float inner=max(c.radius-tube,0.0),disc=b*b-dot(o,o)+inner*inner;
    float hole0=1e10,hole1=1e10;
    if(disc>0.0){float v=sqrt(disc);hole0=-b-v;hole1=-b+v;}
    float t=lo,eps=max(0.000015,tube*0.015);
    for(int j=0;j<32;j++){
        if(t>hi)break;
        if(t>hole0&&t<hole1){t=hole1;if(t>hi)break;}
        float d=maker_hf_circle_distance(ro+rd*t,c)-tube;
        if(d<=eps)return t;
        t+=max(d,eps);
    }
    return limit;
}
MakerHFRender maker_hf_render(vec2 view,vec3 center,MakerHFSpec s,mat3 rotation,float extent,float time,float pulse_speed,float pulse_strength,vec3 color_a,vec3 color_b,vec3 pulse_color,vec3 background){
    MakerHFRender miss=MakerHFRender(background,0.0,vec3(0.0),0.0,-1.0);
    float bound=max(extent,0.001)+s.tube;
    vec2 xy=view-center.xy;
    if(dot(xy,xy)>bound*bound)return miss;
    vec3 ro=maker_hf_inverse(rotation,vec3(xy,2.0*bound)),rd=maker_hf_inverse(rotation,vec3(0,0,-1));
    float best=4.0*bound;int index=-1;
    // Trace each fiber separately; other fibers can shorten its interval.
    MakerHFCircle winner=maker_hf_circle(s,0);
    for(int i=0;i<24;i++){
        if(i>=s.count)break;
        MakerHFCircle circle=maker_hf_circle(s,i);
        float hit=maker_hf_hit(ro,rd,circle,s.tube,best);
        if(hit<best){best=hit;index=i;winner=circle;}
    }
    if(index<0)return miss;
    vec3 p=ro+rd*best,q=p-winner.center;
    vec2 v=vec2(dot(q,winner.e),dot(q,winner.f));
    vec2 uv=v/max(length(v),1e-8);
    vec3 radial=uv.x*winner.e+uv.y*winner.f;
    vec3 normal=normalize(rotation*(q-winner.radius*radial));
    vec3 base=mix(color_a,color_b,float(index)/float(max(s.count-1,1)));
    float pulse=0.5+0.5*cos(3.0*atan(uv.y,uv.x)-maker_hf_tau*fract(time*pulse_speed)+float(index)*0.71);
    pulse*=pulse; pulse*=pulse;
    vec3 light=normalize(vec3(-0.55,0.7,1.0));
    float diff=max(dot(normal,light),0.0),spec=pow(max(dot(normal,normalize(light+vec3(0,0,1))),0.0),36.0);
    vec3 rgb=base*(0.30+0.70*diff)+vec3(0.24*spec)+pulse_color*pulse*clamp(pulse_strength,0.0,1.0)*0.75;
    return MakerHFRender(clamp(rgb,0.0,1.0),1.0,normal,center.z+2.0*bound-best,float(index));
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
  vec3 v3_p1=maker_hf_render(maker_uv,vec3(0.0),maker_hf_setup(u_time,u_n3_count,u_n3_layout,u_n3_latitude_min,u_n3_latitude_max,u_n3_extent,u_n3_phase,u_n3_projection_speed,u_n3_tube),maker_hf_rotation(vec3(u_n3_angle_x,u_n3_angle_y,u_n3_angle_z),vec3(u_n3_rpm_x,u_n3_rpm_y,u_n3_rpm_z),u_time),u_n3_extent,u_time,u_n3_pulse_speed,u_n3_pulse_strength,u_n3_color_a,u_n3_color_b,u_n3_pulse_color,u_n3_background).color;
  fragColor=vec4(clamp(v3_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
