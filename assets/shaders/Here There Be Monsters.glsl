#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Adaptive Procedural Ray Traversal — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rotating Polygon Face Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Warped Plane Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cubehelix Color Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":5,"module_id":"screenshaver.fields.adaptive_procedural_ray_traversal","name":"Adaptive Procedural Ray Traversal"},{"id":16,"module_id":"screenshaver.coordinates.rotating_polygon_face_coordinates_2d","name":"Rotating Polygon Face Coordinates 2D"},{"id":33,"module_id":"screenshaver.geometry.warped_plane_field","name":"Warped Plane Field"},{"id":95,"module_id":"screenshaver.color.cubehelix_color_palette","name":"Cubehelix Color Palette"}],"connections":[{"from":{"node":5,"id":"intensity","name":"Accumulated Intensity","ty":"float"},"to":{"node":16,"id":"radius_multiplier","name":"Radius Multiplier","ty":"float"}},{"from":{"node":5,"id":"distance","name":"Travelled Distance","ty":"float"},"to":{"node":16,"id":"time_offset","name":"Time Offset","ty":"float"}},{"from":{"node":16,"id":"boundary_distance","name":"Boundary Distance","ty":"float"},"to":{"node":95,"id":"value","name":"Value","ty":"float"}},{"from":{"node":33,"id":"callable_field","name":"Field 3D","ty":"field3d"},"to":{"node":5,"id":"field","name":"Scalar Field","ty":"field3d"},"callable_output_id":"field"},{"from":{"node":95,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n5_max_distance = 1.2e1;
const float u_n5_min_step = 2.5e-2;
const float u_n5_max_step = 2.5e-1;
const float u_n5_response_sharpness = 4e0;
const float u_n5_opacity_gain = 1e0;
const float u_n5_adaptivity = 7.5e-1;
const float u_n5_max_steps = 6.4e1;
const float u_n16_polygon_sides = 5e0;
const float u_n16_radius = 1e0;
const float u_n16_orientation = 0e0;
const float u_n16_rotation_speed = 5e-1;
const float u_n16_axial_coordinate_scale = 1e0;
const float u_n16_edge_softness = 1e-2;
const float u_n33_wave_strength = 1e0;
const float u_n33_cell_strength = 1.5e0;
const float u_n33_cell_center = 5e-1;
const float u_n95_start = 5e-1;
const float u_n95_rotations = -1.5e0;
const float u_n95_hue_strength = 1e0;
const float u_n95_gamma = 1e0;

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
struct MakerB336RotatingPolygonFaceCoordinates2D {vec2 face_coordinates;float face_identifier;float projected_face_width;float face_visibility;float boundary_distance;float face_orientation;};
MakerB336RotatingPolygonFaceCoordinates2D maker_b336_rotating_polygon_face_coordinates_2d(vec2 position,float rotation_offset,float time_offset,float radius_multiplier,float polygon_sides,float radius,float orientation,float rotation_speed,float axial_coordinate_scale,float edge_softness,float tm){
int n=int(clamp(round(polygon_sides),3.,32.));float r=max(.0001,radius*abs(radius_multiplier));float a=radians(orientation)+rotation_offset+(tm+time_offset)*rotation_speed;float best=-1e30,idx=-1.,u=0.,w=0.,ang=0.;for(int i=0;i<32;i++){if(i>=n)break;float b=a+6.28318530718*float(i)/float(n),c=b+6.28318530718/float(n);vec2 p=r*vec2(cos(b),sin(b)),q=r*vec2(cos(c),sin(c));float dx=q.x-p.x;if(abs(dx)<1e-7)continue;float s=(position.x-p.x)/dx;if(s<0.||s>1.)continue;float z=mix(p.y,q.y,s);if(z>best){best=z;idx=float(i);u=s;w=abs(dx);ang=(b+c)*.5;}}float bd=min(u,1.-u)*w;float vis=idx<0.?0.:(edge_softness>0.?smoothstep(0.,edge_softness,bd):1.);return MakerB336RotatingPolygonFaceCoordinates2D(vec2(u,position.y*axial_coordinate_scale),idx,w,vis,bd,ang);
}
struct MakerAE_cubehelix_color_palette {vec3 color;};
MakerAE_cubehelix_color_palette maker_ae_cubehelix_color_palette(float value,float start,float rotations,float hue_strength,float gamma){float t=pow(clamp(value,0.,1.),gamma),a=hue_strength*t*(1.-t)*.5,h=6.2831853*(start/3.+rotations*clamp(value,0.,1.));return MakerAE_cubehelix_color_palette(clamp(vec3(t)+a*(vec3(-.14861,-.29227,1.97294)*cos(h)+vec3(1.78277,-.90649,0)*sin(h)),0.,1.));
}
float maker_callable_33_0(vec3 maker_position);
float maker_callable_33_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return (maker_position.y - u_n33_wave_strength * (0.6*sin(1.3*maker_position.x + 0.4*u_time) + 0.4*cos(0.9*maker_position.z - 0.25*u_time)) + (u_n33_cell_center-0.5)*u_n33_cell_strength);}

void maker_adaptive_traverse_5(vec3 origin,vec3 direction,out float intensity,out float travelled,out vec3 endPosition,out float transmission){
 intensity=0.0;travelled=0.0;endPosition=origin;transmission=1.0;
 float dirLen=length(direction);
 if(dirLen<1e-8)return;
 vec3 ray=direction/dirLen;
 float extent=max(u_n5_max_distance,0.0);
 float low=max(u_n5_min_step,0.0001);
 float high=max(u_n5_max_step,low);
 float adapt=clamp(u_n5_adaptivity,0.0,1.0);
 int limit=int(clamp(floor(u_n5_max_steps+0.5),1.0,96.0));
 for(int k=0;k<96;k++){
  if(k>=limit || travelled>=extent || transmission<0.001)break;
  vec3 sample_position=origin+ray*travelled;
  float sampleValue=maker_callable_33_0(sample_position);
  if(isnan(sampleValue)||isinf(sampleValue))break;
  float response=exp(-min(abs(sampleValue)*max(u_n5_response_sharpness,0.0001),80.0));
  float desired=mix(high,mix(high,low,response),adapt);
  float stride=min(clamp(desired,low,high),extent-travelled);
  if(stride<=0.0)break;
  float alpha=1.0-exp(-min(max(u_n5_opacity_gain,0.0)*response*stride,80.0));
  intensity+=transmission*alpha;
  transmission*=1.0-alpha;
  travelled+=stride;
 }
 endPosition=origin+ray*travelled;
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
  float v5_p0; float v5_p1; vec3 v5_p2; float v5_p3;
  maker_adaptive_traverse_5(vec3(0.0,0.0,-2.0),normalize(vec3(maker_uv,1.5)),v5_p0,v5_p1,v5_p2,v5_p3);
  float v16_p4=maker_b336_rotating_polygon_face_coordinates_2d(maker_uv,0.0,v5_p1,v5_p0,u_n16_polygon_sides,u_n16_radius,u_n16_orientation,u_n16_rotation_speed,u_n16_axial_coordinate_scale,u_n16_edge_softness,u_time).boundary_distance;
  vec3 v95_p0=maker_ae_cubehelix_color_palette(v16_p4,u_n95_start,u_n95_rotations,u_n95_hue_strength,u_n95_gamma).color;
  fragColor=vec4(clamp(v95_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
