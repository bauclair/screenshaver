#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Angular Wave Background — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Triplanar Projection Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Generalized Ruled Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Dielectric Refraction Direction 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n35_speed = 2.1458335e0;
const float u_n35_scale = 1e0;
const vec3 u_n35_color_a = vec3(3.085281e-1,8.8588953e-1,3.8076726e-1);
const vec3 u_n35_color_b = vec3(4.773282e-1,8.569026e-1,5.0563335e-2);
const vec3 u_n35_color_c = vec3(6.6802096e-1,1.5834323e-1,9.581857e-1);
const vec3 u_n35_color_d = vec3(2.3737493e-1,7.588593e-1,9.656612e-2);
const float u_n199_scale = 8.5795593e-1;
const float u_n199_sharpness = 2.0453124e0;
const float u_n199_bias = 5.3977273e-2;
const float u_n199_orientation = 1e0;
const float u_n199_coordinate_weighting = 2e0;
const float u_n254_radius_a = 1.0737838e0;
const float u_n254_radius_b = 3.6270267e-1;
const float u_n254_height = 8.1027025e-1;
const float u_n254_twist = 1.3301892e0;
const float u_n254_pitch = -1.2864865e0;
const float u_n396_exterior = 9.1327435e-1;
const float u_n396_interior = 1.5578171e0;
const float u_n396_mode = 2e0;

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
vec3 maker_angular_waves(vec3 direction,float time,float frequency,vec3 a,vec3 b,vec3 c,vec3 d){
 vec3 ray=normalize(direction);
 float angle=atan(ray.x,ray.z)*frequency;
 float k=clamp(ray.y*0.5+0.5,0.0,1.0);
 float mask=1.0-smoothstep(0.5,0.8,k);
 float w1=sin(angle*2.0+time)*sin(angle*10.0+time)*sin(angle*4.0);
 float w2=sin(angle*10.0+time+10.0)*sin(angle*2.0+time+10.0)*sin(angle*6.0+10.0);
 float w3=sin(angle*5.0+time+20.0)*sin(angle*3.0+time+30.0)*sin(angle*8.0+20.0);
 float w4=sin(angle*3.0+time+30.0)*sin(angle*5.0+time+20.0)*sin(angle*10.0+30.0);
 return max(vec3(0.0),vec3(1.0-k)+mask*(w1*a+w2*b+w3*c+w4*d));
}
struct MakerTPC { vec2 yz; vec2 xz; vec2 xy; vec3 weights; float wx; float wy; float wz; vec2 blended_coordinates; };
MakerTPC maker_tpc_eval(vec3 p,vec3 n,float sm,float scale,float sharpness,float bias,float orientation,float weighting){
 if(any(isnan(p))||any(isinf(p))||any(isnan(n))||any(isinf(n))||isnan(sm)||isinf(sm))return MakerTPC(vec2(0),vec2(0),vec2(0),vec3(0),0.,0.,0.,vec2(0));
 p=clamp(p,vec3(-1e10),vec3(1e10))*scale*clamp(sm,0.0001,100.0);
 float nm=max(abs(n.x),max(abs(n.y),abs(n.z)));
 n=nm>0.0?normalize(n/nm):vec3(0.0,0.0,1.0);
 vec3 q=max(abs(n)-clamp(bias,0.0,1.0),vec3(0.0));
 float qm=max(q.x,max(q.y,q.z));
 if(qm<=0.0){q=abs(n);qm=max(q.x,max(q.y,q.z));}
 vec3 w=pow(q/qm,vec3(clamp(sharpness,0.1,32.0)));w/=w.x+w.y+w.z;
 vec2 yz=p.yz,xz=p.xz,xy=p.xy;
 if(orientation>=0.5){yz.x*=n.x<0.0?-1.0:1.0;xz.x*=n.y>0.0?-1.0:1.0;xy.x*=n.z<0.0?-1.0:1.0;}
 vec3 cw=w; if(weighting>=0.5){cw=n;if(weighting>=1.5)cw/=abs(n.x)+abs(n.y)+abs(n.z);}
 return MakerTPC(yz,xz,xy,w,w.x,w.y,w.z,yz*cw.x+xz*cw.y+xy*cw.z);
}
struct MakerY_generalized_ruled_surface_mapping_3d{vec3 point;vec3 normal;float area_scale;float valid;};
MakerY_generalized_ruled_surface_mapping_3d maker_y_generalized_ruled_surface_mapping_3d(vec2 position,float radius_a,float radius_b,float height,float twist,float pitch){
float t=position.x*6.28318530718,v=position.y;vec3 a=vec3(radius_a*cos(t),radius_a*sin(t),pitch*position.x);vec3 b=vec3(radius_b*cos(t+twist),radius_b*sin(t+twist),height+pitch*position.x);vec3 da=vec3(-radius_a*sin(t)*6.28318530718,radius_a*cos(t)*6.28318530718,pitch);vec3 db=vec3(-radius_b*sin(t+twist)*6.28318530718,radius_b*cos(t+twist)*6.28318530718,pitch);vec3 n=cross(mix(da,db,v),b-a);float area=length(n);return MakerY_generalized_ruled_surface_mapping_3d(mix(a,b,v),n/max(area,1e-8),area,area>1e-8?1.:0.);
}
vec3 maker_dr3_unit(vec3 v){if(any(isnan(v))||any(isinf(v)))return vec3(0.0);float m=max(max(abs(v.x),abs(v.y)),abs(v.z));if(m==0.0)return vec3(0.0);v/=m;return v*inversesqrt(dot(v,v));}
vec4 maker_dr3_eval(vec3 d,vec3 n,float ext,float interior,float mode){d=maker_dr3_unit(d);n=maker_dr3_unit(n);if(dot(d,d)==0.0||dot(n,n)==0.0)return vec4(0.0);bool entering=mode<0.5?dot(d,n)<=0.0:mode<1.5; if(dot(d,n)>0.0)n=-n;float eta=entering?ext/interior:interior/ext;float c=clamp(-dot(d,n),0.0,1.0);float k=1.0-eta*eta*(1.0-c*c);if(k<0.0)return vec4(0.0,0.0,0.0,1.0);return vec4(maker_dr3_unit(eta*d+(eta*c-sqrt(k))*n),0.0);}
vec3 maker_dr3_reflect(vec3 d,vec3 n){d=maker_dr3_unit(d);n=maker_dr3_unit(n);if(dot(n,n)==0.0)return vec3(0.0);return reflect(d,n);}
vec3 maker_dr3_effective(vec3 d,vec3 n,float a,float b,float m){vec4 r=maker_dr3_eval(d,n,a,b,m);return r.w>0.5?maker_dr3_reflect(d,n):r.xyz;}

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
  vec2 v199_p0=maker_tpc_eval(vec3(maker_uv,0.0),vec3(0.0,0.0,1.0),1.0,u_n199_scale,u_n199_sharpness,u_n199_bias,u_n199_orientation,u_n199_coordinate_weighting).yz;
  vec3 v254_p1=maker_y_generalized_ruled_surface_mapping_3d(v199_p0,u_n254_radius_a,u_n254_radius_b,u_n254_height,u_n254_twist,u_n254_pitch).normal;
  vec3 v396_p3=maker_dr3_effective(normalize(vec3(maker_uv,1.0)),v254_p1,u_n396_exterior,u_n396_interior,u_n396_mode);
  vec3 v35_p0=maker_angular_waves(v396_p3,u_time*u_n35_speed,u_n35_scale,u_n35_color_a,u_n35_color_b,u_n35_color_c,u_n35_color_d);
  fragColor=vec4(clamp(v35_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
