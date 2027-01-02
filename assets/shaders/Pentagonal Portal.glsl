#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Stereographic Sphere Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Generalized Ruled Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Pursuit Polygon Color Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Phong and Blinn–Phong Specular Response — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rectangular Tunnel Intersection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Soft Interference Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":22,"module_id":"screenshaver.coordinates.stereographic_sphere_projection","name":"Stereographic Sphere Projection"},{"id":100,"module_id":"screenshaver.geometry.height_field_normal_2d","name":"Height Field Normal 2D"},{"id":157,"module_id":"screenshaver.fields.generalized_ruled_surface_mapping_3d","name":"Generalized Ruled Surface Mapping 3D"},{"id":202,"module_id":"screenshaver.geometry.pursuit_polygon_color_accumulation_2d","name":"Pursuit Polygon Color Accumulation 2D"},{"id":290,"module_id":"screenshaver.lighting.phong_blinn_phong_specular_response","name":"Phong and Blinn–Phong Specular Response"},{"id":453,"module_id":"screenshaver.geometry.rectangular_tunnel_intersection","name":"Rectangular Tunnel Intersection"},{"id":538,"module_id":"screenshaver.fields.soft_interference_field","name":"Soft Interference Field"}],"connections":[{"from":{"node":22,"id":"plane_out","name":"Projected Plane Position","ty":"vec2"},"to":{"node":100,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":100,"id":"gradient","name":"Gradient","ty":"vec2"},"to":{"node":157,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":157,"id":"point","name":"Point","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":202,"id":"color","name":"Color","ty":"vec3"},"to":{"node":453,"id":"direction","name":"Ray Direction","ty":"vec3"}},{"from":{"node":290,"id":"reflection","name":"Reflection Direction","ty":"vec3"},"to":{"node":453,"id":"origin","name":"Ray Origin","ty":"vec3"}},{"from":{"node":453,"id":"hit_position","name":"Hit Position","ty":"vec3"},"to":{"node":22,"id":"center","name":"Sphere Center","ty":"vec3"}},{"from":{"node":538,"id":"callable_field","name":"Field 2D","ty":"field2d"},"to":{"node":100,"id":"field","name":"Height Field 2D","ty":"field2d"},"callable_output_id":"field"}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n22_radius = 1e0;
const float u_n22_axis = 1e0;
const float u_n22_pole = 0e0;
const float u_n22_plane_scale = 1e0;
const float u_n22_floor = 1e-6;
const float u_n22_cap = 1e4;
const float u_n100_epsilon = 5e-3;
const float u_n100_strength = 1e0;
const float u_n157_radius_a = 1e0;
const float u_n157_radius_b = 7e-1;
const float u_n157_height = 1e0;
const float u_n157_twist = 1.5e0;
const float u_n157_pitch = 0e0;
const float u_n202_radius = 6.2e-1;
const float u_n202_sides = 5e0;
const float u_n202_layers = 1.2e1;
const float u_n202_width = 5e-3;
const float u_n202_softness = 3e-3;
const float u_n202_hue = 4e-2;
const float u_n202_hue_step = 1.6e-1;
const float u_n202_fade = 8.8e-1;
const float u_n202_glow = 1.8e-1;
const float u_n290_model = 0e0;
const float u_n290_shininess = 3.2e1;
const float u_n290_specular_strength = 1e0;
const float u_n290_diffuse_strength = 1e0;
const float u_n453_half_width = 1.35e0;
const float u_n453_half_height = 8.2e-1;
const float u_n538_frequency = 1e0;
const float u_n538_distortion = 2.2e-1;
const float u_n538_speed = 1e0;
const float u_n538_phase = 0e0;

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
struct MakerY_generalized_ruled_surface_mapping_3d{vec3 point;vec3 normal;float area_scale;float valid;};
MakerY_generalized_ruled_surface_mapping_3d maker_y_generalized_ruled_surface_mapping_3d(vec2 position,float radius_a,float radius_b,float height,float twist,float pitch){
float t=position.x*6.28318530718,v=position.y;vec3 a=vec3(radius_a*cos(t),radius_a*sin(t),pitch*position.x);vec3 b=vec3(radius_b*cos(t+twist),radius_b*sin(t+twist),height+pitch*position.x);vec3 da=vec3(-radius_a*sin(t)*6.28318530718,radius_a*cos(t)*6.28318530718,pitch);vec3 db=vec3(-radius_b*sin(t+twist)*6.28318530718,radius_b*cos(t+twist)*6.28318530718,pitch);vec3 n=cross(mix(da,db,v),b-a);float area=length(n);return MakerY_generalized_ruled_surface_mapping_3d(mix(a,b,v),n/max(area,1e-8),area,area>1e-8?1.:0.);
}
vec4 maker_pursuit_color_accum(vec2 position, vec2 center, float rotation, float pursuit,
        float radius, float sides, float layers, float width, float softness,
        float hue, float hue_step, float fade, float glow) {
    float sector = 6.28318530718/clamp(round(sides),3.0,16.0);
    float half_sector = 0.5*sector;
    float signed_sine = (pursuit < 0.0 ? -1.0 : 1.0)*sin(sector);
    vec2 step_value = mix(vec2(1,0),vec2(cos(sector),signed_sine),clamp(abs(pursuit),0.0,1.0));
    float shrink = length(step_value);
    float step_angle = atan(step_value.y,step_value.x);
    float current_radius = max(radius,0.001);
    vec2 p = position-center;
    float r = length(p);
    float angle = r>1e-8 ? atan(p.y,p.x) : 0.0;
    float relative = angle-rotation;
    float apothem_factor = cos(half_sector);
    float edge_factor = sin(half_sector);
    int count = int(clamp(round(layers),1.0,24.0));
    vec3 rgb = vec3(0);
    float mask = 0.0;
    float weight = 1.0;
    for (int layer=0; layer<24; ++layer) {
        if (layer>=count) break;
        float local = mod(relative,sector)-half_sector;
        float normal = r*cos(local)-current_radius*apothem_factor;
        float along = max(abs(r*sin(local))-current_radius*edge_factor,0.0);
        float d = length(vec2(normal,along));
        float stroke = 1.0-smoothstep(width,width+max(softness,1e-5),d);
        float halo = clamp(glow,0.0,1.0)*exp(-d/max(width*4.0,0.001));
        float h = hue+float(layer)*hue_step;
        vec3 tint = clamp(abs(fract(vec3(h)+vec3(0,0.666667,0.333333))*6.0-3.0)-1.0,0.0,1.0);
        rgb += weight*(stroke+halo)*tint;
        mask = max(mask,stroke);
        current_radius *= shrink;
        relative -= step_angle;
        weight *= clamp(fade,0.0,1.0);
    }
    return vec4(rgb,mask);
}

vec3 maker_phong_unit(vec3 v){
    if(any(isnan(v)) || any(isinf(v))) return vec3(0.0);
    float s=max(max(abs(v.x),abs(v.y)),abs(v.z));
    if(s<1e-20) return vec3(0.0);
    vec3 u=v/s;
    return u*inversesqrt(dot(u,u));
}
vec3 maker_phong_reflection(vec3 normal,vec3 light){
    vec3 n=maker_phong_unit(normal), l=maker_phong_unit(light);
    if(dot(n,n)<0.5 || dot(l,l)<0.5) return vec3(0.0);
    return reflect(-l,n);
}
vec2 maker_phong_response(vec3 normal,vec3 light,vec3 view,float model,float shininess,float ss,float ds){
    vec3 n=maker_phong_unit(normal), l=maker_phong_unit(light), v=maker_phong_unit(view);
    float nl=clamp(dot(n,l),0.0,1.0);
    float diffuse=nl*max(ds,0.0);
    if(nl<=0.0 || dot(n,v)<=0.0) return vec2(0.0,diffuse);
    float base=model<0.5 ? dot(reflect(-l,n),v) : dot(n,maker_phong_unit(l+v));
    float spec=pow(clamp(base,0.0,1.0),clamp(shininess,1.0,256.0))*max(ss,0.0);
    return vec2(spec,diffuse);
}
vec4 maker_tunnel_hit(vec3 ro,vec3 rd,float hw,float hh){
 float best=1000000.0;float wall=-1.0;float eps=0.00001;
 float w=max(hw,0.00001),h=max(hh,0.00001);
 if(rd.y< -eps){float t=(-h-ro.y)/rd.y;vec3 p=ro+rd*t;if(t>eps&&t<best&&abs(p.x)<=w+eps){best=t;wall=0.0;}}
 if(rd.y> eps){float t=( h-ro.y)/rd.y;vec3 p=ro+rd*t;if(t>eps&&t<best&&abs(p.x)<=w+eps){best=t;wall=1.0;}}
 if(rd.x< -eps){float t=(-w-ro.x)/rd.x;vec3 p=ro+rd*t;if(t>eps&&t<best&&abs(p.y)<=h+eps){best=t;wall=2.0;}}
 if(rd.x> eps){float t=( w-ro.x)/rd.x;vec3 p=ro+rd*t;if(t>eps&&t<best&&abs(p.y)<=h+eps){best=t;wall=3.0;}}
 return vec4(best,wall,wall>=0.0?1.0:0.0,0.0);
}
vec3 maker_tunnel_hit_position(vec3 ro,vec3 rd,float hw,float hh){vec4 h=maker_tunnel_hit(ro,rd,hw,hh);return h.z>0.5?ro+rd*h.x:ro;}
float maker_soft_interference_field(vec2 p,float frequency,float distortion,float speed,float phase){
 vec2 q=p*max(frequency,0.0001);
 float t=u_time*speed;
 q.x+=distortion*sin(q.y*1.35+t*0.31+phase);
 q.y+=distortion*0.83*sin(q.x*1.10-t*0.27+phase*1.3);
 float a=sin(q.x*1.55+q.y*0.72+t*0.34+phase);
 float b=sin(q.y*1.82-q.x*0.48-t*0.29+phase*1.7);
 float c=sin((q.x+q.y)*0.91+t*0.21-phase*0.8);
 return (a+b+c)/3.0;
}
float maker_callable_538_0(vec3 maker_position);
float maker_field2d_538_1(vec2 p);
float maker_callable_538_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_soft_interference_field((maker_position).xy,u_n538_frequency,u_n538_distortion,u_n538_speed,u_n538_phase);}
float maker_field2d_538_1(vec2 p){return maker_callable_538_0(vec3(p,0.0));}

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
  vec3 v290_p2=maker_phong_reflection(vec3(0.0,0.0,1.0),vec3(0.5,0.5,1.0));
  vec3 v202_p0=maker_pursuit_color_accum(maker_uv,vec2(0.0),u_time * 0.18,0.18,u_n202_radius,u_n202_sides,u_n202_layers,u_n202_width,u_n202_softness,u_n202_hue,u_n202_hue_step,u_n202_fade,u_n202_glow).rgb;
  vec3 v453_p0=maker_tunnel_hit_position(v290_p2,v202_p0,u_n453_half_width,u_n453_half_height);
  vec2 v22_p1=maker_ssp(maker_uv,vec3(0.0,-1.0,0.0),v453_p0,u_n22_radius,u_n22_axis,u_n22_pole,u_n22_plane_scale,u_n22_floor,u_n22_cap).plane;
  vec2 v100_p1=vec2((maker_field2d_538_1(v22_p1+vec2(u_n100_epsilon,0.0))-maker_field2d_538_1(v22_p1-vec2(u_n100_epsilon,0.0)))/(2.0*max(u_n100_epsilon,0.00001)),(maker_field2d_538_1(v22_p1+vec2(0.0,u_n100_epsilon))-maker_field2d_538_1(v22_p1-vec2(0.0,u_n100_epsilon)))/(2.0*max(u_n100_epsilon,0.00001)));
  vec3 v157_p0=maker_y_generalized_ruled_surface_mapping_3d(v100_p1,u_n157_radius_a,u_n157_radius_b,u_n157_height,u_n157_twist,u_n157_pitch).point;
  fragColor=vec4(clamp(v157_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
