#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cassini Oval Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Fibonacci Sphere Point Distribution — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hexagonal Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Equirectangular Spherical Coordinates — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":14,"module_id":"screenshaver.geometry.cassini_oval_accumulation_2d","name":"Cassini Oval Accumulation 2D"},{"id":19,"module_id":"screenshaver.geometry.fibonacci_sphere_point_distribution","name":"Fibonacci Sphere Point Distribution"},{"id":23,"module_id":"screenshaver.coordinates.hexagonal_grid_coordinates_2d","name":"Hexagonal Grid Coordinates 2D"},{"id":26,"module_id":"screenshaver.coordinates.equirectangular_spherical_coordinates","name":"Equirectangular Spherical Coordinates"}],"connections":[{"from":{"node":14,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":19,"id":"direction","name":"Unit Direction","ty":"vec3"},"to":{"node":26,"id":"direction","name":"Direction","ty":"vec3"}},{"from":{"node":23,"id":"local","name":"Local Position","ty":"vec2"},"to":{"node":14,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":26,"id":"equirectangular_uv","name":"Equirectangular Uv","ty":"vec2"},"to":{"node":14,"id":"center","name":"Center","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n14_focal_radius = 3.6e-1;
const float u_n14_layers = 9e0;
const float u_n14_layer_step = 6.5e-2;
const float u_n14_rotation_step = 6e-2;
const float u_n14_width = 4e-3;
const float u_n14_softness = 3e-3;
const float u_n14_hue = 5.2e-1;
const float u_n14_hue_step = 8.5e-2;
const float u_n14_fade = 9.1e-1;
const float u_n19_radius = 1e0;
const float u_n19_angular_offset = 0e0;
const float u_n19_animation_speed = 0e0;
const float u_n23_radius = 2e-1;
const float u_n26_polar_axis = 0e0;
const float u_n26_longitude_offset = 0e0;
const float u_n26_latitude_orientation = 0e0;
const float u_n26_horizontal_orientation = 0e0;
const float u_n26_seam_offset = 0e0;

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
vec4 maker_cassini_accum(vec2 position, vec2 center, float shape, float rotation,
        float focal_radius, float layers, float layer_step, float rotation_step,
        float width, float softness, float hue, float hue_step, float fade) {
    float a = max(focal_radius,0.001);
    vec2 p = (position-center)/a;
    float r2 = dot(p,p);
    float root = r2+1.0;
    vec2 q = vec2(dot(p,vec2(cos(rotation),sin(rotation))),
                  dot(p,vec2(-sin(rotation),cos(rotation))));
    vec2 turn = vec2(cos(rotation_step),sin(rotation_step));
    int n = int(clamp(round(layers),1.0,16.0));
    vec3 color = vec3(0);
    float mask = 0.0;
    float weight = 1.0;
    for (int i=0; i<n; ++i) {
        float b = clamp(shape+(float(i)-0.5*float(n-1))*layer_step,0.12,4.0);
        float b2 = b*b;
        float residual = abs(root*root-4.0*q.x*q.x-b2*b2);
        vec2 gradient = 4.0*q*vec2(r2-1.0,root);
        float slope = max(length(gradient),max(2.0*sqrt(residual),1e-5));
        float distance = a*residual/slope;
        float line = 1.0-smoothstep(width,width+max(softness,1e-5),distance);
        float h = hue+float(i)*hue_step;
        vec3 tint = clamp(abs(fract(vec3(h)+vec3(0,0.666667,0.333333))*6.0-3.0)-1.0,0.0,1.0);
        color += weight*line*tint;
        mask = max(mask,line);
        q = vec2(q.x*turn.x+q.y*turn.y,q.y*turn.x-q.x*turn.y);
        weight *= clamp(fade,0.0,1.0);
    }
    return vec4(color,mask);
}

vec3 maker_fib_point(float index,float count,float angle){
 float n=clamp(floor(count+0.5),1.0,4096.0);
 float i=clamp(floor(index+0.5),0.0,n-1.0);
 float y=1.0-2.0*(i+0.5)/n;
 float r=sqrt(max(0.0,1.0-y*y));
 float a=mod(i*2.399963229728653+angle,6.283185307179586);
 return vec3(r*cos(a),y,r*sin(a));
}
vec2 maker_hex_axial_cell(vec2 p,float radius){
 float s=max(abs(radius),0.0001);
 vec2 a=vec2((0.5773502691896258*p.x-0.3333333333333333*p.y)/s,0.6666666666666666*p.y/s);
 vec3 c=vec3(a.x,-a.x-a.y,a.y);
 vec3 rounded=floor(c+0.5);
 vec3 err=abs(rounded-c);
 if(err.x>err.y && err.x>err.z)rounded.x=-rounded.y-rounded.z;
 else if(err.y>err.z)rounded.y=-rounded.x-rounded.z;
 else rounded.z=-rounded.x-rounded.y;
 return vec2(rounded.x,rounded.z);
}
vec2 maker_hex_center(vec2 cell,float radius){
 float s=max(abs(radius),0.0001);
 return s*vec2(1.7320508075688772*(cell.x+0.5*cell.y),1.5*cell.y);
}
vec3 maker_hex_continuous_cube(vec2 p,float radius){
 float scale=max(abs(radius),0.0001);
 float q=(p.x/sqrt(3.0)-p.y/3.0)/scale;
 float r=(2.0*p.y/3.0)/scale;
 return vec3(q,r,-q-r);
}
float maker_hex_effective_radius(float radius,float frequency){
 return max(max(abs(radius),0.0001)/max(frequency,1e-20),0.0001);
}
vec2 maker_hex_modulated_cell(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 return maker_hex_axial_cell(p,maker_hex_effective_radius(radius,frequency));
}
vec2 maker_hex_modulated_center(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 float r=maker_hex_effective_radius(radius,frequency);
 return maker_hex_center(maker_hex_axial_cell(p,r),r);
}
vec3 maker_hex_modulated_cube(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec3(0.0);
 return maker_hex_continuous_cube(p,maker_hex_effective_radius(radius,frequency));
}
struct MakerB383EquirectangularSphericalCoordinates{vec3 spherical_direction;vec2 equirectangular_uv;float longitude;float latitude;float direction_validity;};
MakerB383EquirectangularSphericalCoordinates maker_b383_equirectangular_spherical_coordinates(vec2 uv,vec3 direction,float polar_axis,float longitude_offset,float latitude_orientation,float horizontal_orientation,float seam_offset){
float pi=3.14159265359,tau=2.0*pi;float signx=horizontal_orientation<0.5?1.0:-1.0;vec2 u=uv;if(any(isnan(u))||any(isinf(u)))u=vec2(0.0);float a=tau*(signx*(fract(u.x)-seam_offset))+radians(longitude_offset);float b=pi*clamp(u.y,0.0,1.0);if(latitude_orientation>0.5)b=pi-b;vec3 q=vec3(cos(a)*sin(b),cos(b),sin(a)*sin(b));vec3 d=direction;if(any(isnan(d))||any(isinf(d)))d=vec3(0.0);float mx=max(abs(d.x),max(abs(d.y),abs(d.z)));float valid=mx>0.0?1.0:0.0;d=valid>0.0?normalize(d/mx):vec3(0.0,1.0,0.0);if(polar_axis>1.5){q=q.zxy;d=d.yzx;}else if(polar_axis>0.5){q=q.yzx;d=d.zxy;}float lon=length(d.xz)>1e-6?atan(d.z,d.x):0.0;float lat=asin(clamp(d.y,-1.0,1.0));float v=0.5-lat/pi;if(latitude_orientation>0.5)v=1.0-v;return MakerB383EquirectangularSphericalCoordinates(q,vec2(fract(signx*(lon-radians(longitude_offset))/tau+seam_offset),v),lon,lat,valid);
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
  vec2 v23_p0=(maker_uv-maker_hex_modulated_center(maker_uv,u_n23_radius,1.0));
  vec3 v19_p1=maker_fib_point(0.0,256.0,radians(u_n19_angular_offset+u_n19_animation_speed*u_time));
  vec2 v26_p1=maker_b383_equirectangular_spherical_coordinates(maker_uv,v19_p1,u_n26_polar_axis,u_n26_longitude_offset,u_n26_latitude_orientation,u_n26_horizontal_orientation,u_n26_seam_offset).equirectangular_uv;
  vec3 v14_p0=maker_cassini_accum(v23_p0,v26_p1,0.99 + 0.18*sin(u_time*0.48),u_time*0.14,u_n14_focal_radius,u_n14_layers,u_n14_layer_step,u_n14_rotation_step,u_n14_width,u_n14_softness,u_n14_hue,u_n14_hue_step,u_n14_fade).rgb;
  fragColor=vec4(clamp(v14_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
