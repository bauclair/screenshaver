#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Masked Color Blend — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Radial Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Bilinear Surface Intersection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n22_influence = 1e0;
const float u_n49_frequency = 2e0;
const float u_n49_rotation = 3.5e-1;
const float u_n49_decay = 7.2e-1;
const float u_n75_epsilon = 5e-3;
const float u_n75_strength = 1e0;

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
float maker_iterative_radial_field(vec2 p,float t,float frequency,float rotation,float decay){float v=0.0;float weight=0.5;float total=0.0;float d=clamp(decay,0.1,0.95);for(int i=0;i<8;i++){float angle=rotation+0.07*t;float c=cos(angle),s=sin(angle);p=vec2(c*p.x-s*p.y,s*p.x+c*p.y);p=abs(fract(p*0.5+0.5)*2.0-1.0);float ring=0.5+0.5*cos(length(p)*frequency*6.28318530718);v+=weight*ring;total+=weight;p=p*1.37-vec2(0.41,0.23);weight*=d;}return clamp(v/max(total,0.00001),0.0,1.0);}
// Independent ray/bilinear-patch intersection by projection onto the plane
// perpendicular to the ray's dominant component. Returns normal, (t,u,v), hit.
mat3 maker_bilinear_patch_hit(vec3 ro,vec3 rd,vec3 p00,vec3 p10,vec3 p01,vec3 p11){
 mat3 miss=mat3(vec3(0.0),vec3(-1.0,0.0,0.0),vec3(0.0));
 float dd=dot(rd,rd);if(dd<1e-12)return miss;
 vec3 ab=p10-p00,ac=p01-p00,tw=p11-p10-p01+p00;
 int axis=0;if(abs(rd.y)>abs(rd.x))axis=1;if(abs(rd.z)>abs(rd[axis]))axis=2;
 int j=(axis+1)%3,k=(axis+2)%3;
 // Project a point into two ray-invariant coordinates.
 vec2 q=vec2(ro[j]-p00[j]-rd[j]*(ro[axis]-p00[axis])/rd[axis],
             ro[k]-p00[k]-rd[k]*(ro[axis]-p00[axis])/rd[axis]);
 vec2 b=vec2(ab[j]-rd[j]*ab[axis]/rd[axis],ab[k]-rd[k]*ab[axis]/rd[axis]);
 vec2 c=vec2(ac[j]-rd[j]*ac[axis]/rd[axis],ac[k]-rd[k]*ac[axis]/rd[axis]);
 vec2 d=vec2(tw[j]-rd[j]*tw[axis]/rd[axis],tw[k]-rd[k]*tw[axis]/rd[axis]);
 // q = b*u + c*v + d*u*v. Eliminating u gives a quadratic in v.
 float aa=-(c.x*d.y-c.y*d.x);
 float bb=q.x*d.y-q.y*d.x-(c.x*b.y-c.y*b.x);
 float cc=q.x*b.y-q.y*b.x;
 float roots[2];int count=0;
 if(abs(aa)<1e-10){if(abs(bb)<1e-10)return miss;roots[0]=-cc/bb;count=1;}
 else {float disc=bb*bb-4.0*aa*cc;if(disc<0.0)return miss;
  float s=sqrt(max(disc,0.0));roots[0]=(-bb-s)/(2.0*aa);roots[1]=(-bb+s)/(2.0*aa);count=2;}
 float best=1e30;vec3 bestN=vec3(0.0);vec2 bestUV=vec2(0.0);
 for(int i=0;i<2;i++){if(i>=count)break;float v=roots[i];if(v< -1e-5||v>1.00001)continue;
  vec2 basis=b+d*v;float denom=dot(basis,basis);if(denom<1e-14)continue;
  float u=dot(q-c*v,basis)/denom;if(u< -1e-5||u>1.00001)continue;
  u=clamp(u,0.0,1.0);v=clamp(v,0.0,1.0);
  vec3 point=p00+ab*u+ac*v+tw*(u*v);
  float t=dot(point-ro,rd)/dd;if(t<=1e-5||t>=best)continue;
  vec3 du=ab+tw*v,dv=ac+tw*u,n=cross(du,dv);
  float n2=dot(n,n);if(n2<1e-14)continue;
  if(length(cross(point-ro,rd))>1e-3*max(1.0,length(point-ro))*sqrt(dd))continue;
  best=t;bestN=n*inversesqrt(n2);bestUV=vec2(u,v);
 }
 if(best==1e30)return miss;
 return mat3(bestN,vec3(best,bestUV),vec3(1.0,0.0,0.0));
}
float maker_callable_49_0(vec3 maker_position);
float maker_field2d_49_1(vec2 p);
float maker_callable_49_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_iterative_radial_field((maker_position).xy,u_time,u_n49_frequency,u_n49_rotation,u_n49_decay);}
float maker_field2d_49_1(vec2 p){return maker_callable_49_0(vec3(p,0.0));}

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
  vec3 v75_p0=normalize(vec3(-u_n75_strength*(maker_field2d_49_1(maker_uv+vec2(u_n75_epsilon,0.0))-maker_field2d_49_1(maker_uv-vec2(u_n75_epsilon,0.0)))/(2.0*max(u_n75_epsilon,0.00001)),-u_n75_strength*(maker_field2d_49_1(maker_uv+vec2(0.0,u_n75_epsilon))-maker_field2d_49_1(maker_uv-vec2(0.0,u_n75_epsilon)))/(2.0*max(u_n75_epsilon,0.00001)),1.0));
  vec3 v69_p1=maker_bilinear_patch_hit(v75_p0,normalize(vec3(maker_uv,1.5)),vec3(-1.0,-1.0,0.0),vec3(1.0,-1.0,0.0),vec3(-1.0,1.0,0.0),vec3(1.0,1.0,0.5))[0];
  vec3 v22_p0=mix(v69_p1,vec3(1.0,0.3,0.1),clamp(maker_uv.x*u_n22_influence,0.0,1.0));
  fragColor=vec4(clamp(v22_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
