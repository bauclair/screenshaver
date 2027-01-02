#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Jitterbug Polyhedral Transformation Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":2,"module_id":"screenshaver.geometry.jitterbug_polyhedral_transformation_field_3d","name":"Jitterbug Polyhedral Transformation Field 3D"}],"connections":[{"from":{"node":2,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n2_motion = 1e0;
const float u_n2_fold = 2.9693878e1;
const float u_n2_phase = 1.2857147e1;
const float u_n2_speed = 1.57959175e1;
const float u_n2_size = 3.7e-1;
const float u_n2_separation = 2.1938774e-1;
const float u_n2_mode = 3e0;
const float u_n2_tube = 2.1778062e-2;
const float u_n2_vertex = 1.1690816e-1;
const float u_n2_angle_x = 2.7e1;
const float u_n2_angle_y = -1.8e1;
const float u_n2_angle_z = -6.414286e1;
const float u_n2_rpm_x = 8.459184e0;
const float u_n2_rpm_y = -4.234694e0;
const float u_n2_rpm_z = 6.734694e0;
const vec3 u_n2_color_a = vec3(6.796137e-1,1.5326518e-1,4.6066883e-1);
const vec3 u_n2_color_b = vec3(3.5410285e-2,7.134324e-1,5.580395e-2);
const vec3 u_n2_edge_color = vec3(6.741989e-2,6.764104e-1,7.5753725e-1);
const vec3 u_n2_joint_color = vec3(7.232673e-1,3.4916937e-1,6.860596e-2);
const vec3 u_n2_background = vec3(0e0,0e0,0e0);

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
// Eight rigid equilateral triangles move about the body diagonals of a cube.
// At the cuboctahedral pose their vertices are permutations of (+/-1,+/-1,0).
// Rotate alternating octants in opposite senses and translate their centers
// by cos(alpha); the paired vertices remain coincident in coordinate planes.
const float maker_jb_tau=6.28318530718;
struct MakerJBSpec {float ca;float sa;float size;float separation;float fold;};
MakerJBSpec maker_jb_setup(float motion,float fold,float phase,float speed,float time,float size,float separation){
    float angle=clamp(fold,0.0,60.0);
    if(motion>0.5)angle=30.0-30.0*cos(maker_jb_tau*fract(phase/360.0+speed*time/60.0));
    return MakerJBSpec(cos(radians(angle)),sin(radians(angle)),max(size,0.001)*0.707106781187,clamp(separation,0.0,0.5),angle);
}
mat3 maker_jb_rotation(vec3 deg,vec3 rpm,float time){
    vec3 a=radians(mod(deg+360.0*fract(rpm*time/60.0),360.0));
    vec3 c=cos(a),s=sin(a);
    return mat3(c.z,s.z,0,-s.z,c.z,0,0,0,1)*mat3(c.y,0,-s.y,0,1,0,s.y,0,c.y)*mat3(1,0,0,0,c.x,s.x,0,-s.x,c.x);
}
vec3 maker_jb_inverse(mat3 m,vec3 v){return vec3(dot(m[0],v),dot(m[1],v),dot(m[2],v));}
struct MakerJBTriangle {vec3 a;vec3 b;vec3 c;vec3 normal;float parity;};
MakerJBTriangle maker_jb_triangle(MakerJBSpec s,int i){
    vec3 octant=2.0*vec3(mod(float(i),2.0),mod(float(i/2),2.0),float(i/4))-1.0;
    float parity=octant.x*octant.y*octant.z;
    vec3 n=octant*0.57735026919;
    vec3 a=vec3(octant.xy,0.0),b=vec3(octant.x,0.0,octant.z),c=vec3(0.0,octant.yz);
    vec3 gap=n*s.separation;
    // n cross the face center is zero, so this formula includes translation
    // and local rotation without separately calculating the center.
    a=s.size*(s.ca*a+parity*s.sa*cross(n,a)+gap);
    b=s.size*(s.ca*b+parity*s.sa*cross(n,b)+gap);
    c=s.size*(s.ca*c+parity*s.sa*cross(n,c)+gap);
    // Maintain outward winding for all octants.
    if(dot(cross(b-a,c-a),n)<0.0){vec3 swap=b;b=c;c=swap;}
    return MakerJBTriangle(a,b,c,n,parity);
}
float maker_jb_seg(vec3 p,vec3 a,vec3 b){
    vec3 d=b-a;return length(p-a-d*clamp(dot(p-a,d)/max(dot(d,d),1e-12),0.0,1.0));
}
float maker_jb_distance(vec3 position,vec3 center,MakerJBSpec s,mat3 rotation,float mode,float tube,float vertex){
    vec3 p=maker_jb_inverse(rotation,position-center);
    float r=max(tube,0.0001)*s.size,d=1e10;
    for(int i=0;i<8;i++){
        MakerJBTriangle t=maker_jb_triangle(s,i);
        d=min(d,min(maker_jb_seg(p,t.a,t.b),min(maker_jb_seg(p,t.b,t.c),maker_jb_seg(p,t.c,t.a)))-r);
        if(mode>2.5)d=min(d,min(length(p-t.a),min(length(p-t.b),length(p-t.c)))-max(r,vertex*s.size));
    }
    return d;
}
struct MakerJBHit {float z;vec3 normal;vec3 color;float mask;float face;};
void maker_jb_take(float z,vec3 n,vec3 color,float face,inout MakerJBHit hit){
    if(z>hit.z)hit=MakerJBHit(z,n,color,1.0,face);
}
float maker_jb_cross(vec2 a,vec2 b){return a.x*b.y-a.y*b.x;}
void maker_jb_face(vec2 p,vec3 a,vec3 b,vec3 c,vec3 n,vec3 color,float face,inout MakerJBHit h){
    vec2 v=b.xy-a.xy,w=c.xy-a.xy,d=p-a.xy;
    float det=maker_jb_cross(v,w);
    if(abs(det)<1e-10)return;
    vec2 uv=vec2(maker_jb_cross(d,w),maker_jb_cross(v,d))/det;
    if(min(uv.x,uv.y)<-1e-6||uv.x+uv.y>1.000001)return;
    maker_jb_take(a.z+uv.x*(b.z-a.z)+uv.y*(c.z-a.z),n.z<0.0?-n:n,color,face,h);
}
void maker_jb_ball(vec2 p,vec3 c,float r,vec3 color,float face,inout MakerJBHit h){
    vec2 d=p-c.xy;float disc=r*r-dot(d,d);
    if(disc<0.0)return;
    float z=sqrt(disc);maker_jb_take(c.z+z,vec3(d,z)/max(r,1e-8),color,face,h);
}
void maker_jb_tube(vec2 p,vec3 a,vec3 b,float r,vec3 color,float face,inout MakerJBHit h){
    vec3 v=b-a;vec2 d=p-a.xy;
    float ax=dot(v.xy,v.xy),length2=dot(v,v),u=ax>1e-12?dot(d,v.xy)/ax:0.0;
    vec2 close=d-v.xy*clamp(u,0.0,1.0);
    if(dot(close,close)>r*r)return;
    if(ax>1e-12&&length2>1e-12){
        vec2 perp=d-u*v.xy;float disc=r*r-dot(perp,perp);
        if(disc>=0.0){
            float dz=sqrt(disc*length2/ax),z=a.z+u*v.z+dz;
            float t=u+dz*v.z/length2;
            if(t>=0.0&&t<=1.0)maker_jb_take(z,normalize(vec3(p,z)-a-t*v),color,face,h);
        }
    }
    maker_jb_ball(p,a,r,color,face,h);maker_jb_ball(p,b,r,color,face,h);
}
struct MakerJBRender {vec3 color;float mask;vec3 normal;float surface_z;float face_index;};
MakerJBRender maker_jb_render(vec2 view,vec3 center,MakerJBSpec s,mat3 rotation,float mode,float tube,float vertex,
    vec3 color_a,vec3 color_b,vec3 edge_color,vec3 joint_color,vec3 background){
    MakerJBRender miss=MakerJBRender(background,0.0,vec3(0),0.0,-1.0);
    vec2 p=view-center.xy;
    float r=max(tube,0.0001)*s.size,v=max(r,vertex*s.size);
    float bound=s.size*(1.414214+s.separation)+v;
    if(dot(p,p)>bound*bound)return miss;
    MakerJBHit h=MakerJBHit(-1e10,vec3(0),vec3(0),0.0,-1.0);
    bool faces=mode<0.5||(mode>1.5&&mode<2.5),edges=mode>0.5,balls=mode>2.5;
    for(int i=0;i<8;i++){
        MakerJBTriangle t=maker_jb_triangle(s,i);
        vec3 a=rotation*t.a,b=rotation*t.b,c=rotation*t.c;
        float id=float(i);
        if(faces)maker_jb_face(p,a,b,c,rotation*t.normal,t.parity>0.0?color_a:color_b,id,h);
        if(edges){
            maker_jb_tube(p,a,b,r,edge_color,id,h);
            maker_jb_tube(p,b,c,r,edge_color,id,h);
            maker_jb_tube(p,c,a,r,edge_color,id,h);
        }
        if(balls){
            maker_jb_ball(p,a,v+1e-6,joint_color,id,h);
            maker_jb_ball(p,b,v+1e-6,joint_color,id,h);
            maker_jb_ball(p,c,v+1e-6,joint_color,id,h);
        }
    }
    if(h.mask<0.5)return miss;
    vec3 light=normalize(vec3(-0.45,0.75,1.0));
    float diff=max(dot(h.normal,light),0.0),spec=pow(max(dot(h.normal,normalize(light+vec3(0,0,1))),0.0),30.0);
    return MakerJBRender(clamp(h.color*(0.30+0.70*diff)+0.22*spec,0.0,1.0),1.0,h.normal,h.z+center.z,h.face);
}
// Existing Maker indexed mesh atlas: exactly 8 flat triangles, 24 vertices.
// Solid facets only; tubes and joints are provided by the direct/field paths.
vec3 maker_jb_vertex(MakerJBTriangle tri,int v){return v==0?tri.a:(v==1?tri.b:tri.c);}
vec4 maker_jb_atlas(MakerJBSpec s,mat3 rotation,vec3 center,int slot){
    if(slot<338){
        bool normal=slot>=169;int i=normal?slot-169:slot;
        if(i>=24)return vec4(0);
        MakerJBTriangle t=maker_jb_triangle(s,i/3);
        return vec4(normal?rotation*t.normal:center+rotation*maker_jb_vertex(t,i-(i/3)*3),1.0);
    }
    if(slot<626){
        int i=slot-338;
        if(i>=8)return vec4(0);
        return vec4(float(3*i),float(3*i+1),float(3*i+2),1.0);
    }
    if(slot==626){
        vec2 lo=vec2(1e20),hi=vec2(-1e20);
        for(int i=0;i<8;i++){
            MakerJBTriangle t=maker_jb_triangle(s,i);
            vec2 a=(center+rotation*t.a).xy,b=(center+rotation*t.b).xy,c=(center+rotation*t.c).xy;
            lo=min(lo,min(a,min(b,c)));hi=max(hi,max(a,max(b,c)));
        }
        return vec4(lo,hi);
    }
    if(slot<642)return vec4(1e20,1e20,-1e20,-1e20);
    return vec4(0);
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
  vec3 v2_p1=maker_jb_render(maker_uv,vec3(0.0),maker_jb_setup(u_n2_motion,u_n2_fold,u_n2_phase,u_n2_speed,u_time,u_n2_size,u_n2_separation),maker_jb_rotation(vec3(u_n2_angle_x,u_n2_angle_y,u_n2_angle_z),vec3(u_n2_rpm_x,u_n2_rpm_y,u_n2_rpm_z),u_time),u_n2_mode,u_n2_tube,u_n2_vertex,u_n2_color_a,u_n2_color_b,u_n2_edge_color,u_n2_joint_color,u_n2_background).color;
  fragColor=vec4(clamp(v2_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
