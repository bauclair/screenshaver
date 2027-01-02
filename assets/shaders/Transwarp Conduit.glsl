#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Aurora Curtain Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Kaleidoscopic Sector Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Archimedean Tiling Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polygonal Revolution Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":26,"module_id":"screenshaver.fields.aurora_curtain_field_2d","name":"Aurora Curtain Field 2D"},{"id":58,"module_id":"screenshaver.coordinates.kaleidoscopic_sector_fold","name":"Kaleidoscopic Sector Fold"},{"id":120,"module_id":"screenshaver.coordinates.archimedean_tiling_coordinates_2d","name":"Archimedean Tiling Coordinates 2D"},{"id":185,"module_id":"screenshaver.coordinates.polygonal_revolution_coordinates_3d","name":"Polygonal Revolution Coordinates 3D"}],"connections":[{"from":{"node":26,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":58,"id":"folded","name":"Folded Position","ty":"vec2"},"to":{"node":26,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":120,"id":"tile_center","name":"Tile Center","ty":"vec2"},"to":{"node":58,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":185,"id":"cross_section_coordinates","name":"Cross Section Coordinates","ty":"vec2"},"to":{"node":120,"id":"center","name":"Center","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n26_base = -1.9e-1;
const float u_n26_height = 5.6e-1;
const float u_n26_fold = 9.5e-2;
const float u_n26_frequency = 5e0;
const float u_n26_speed = 4.5e-1;
const float u_n26_rays = 1.2e1;
const float u_n26_layers = 2e0;
const float u_n26_softness = 2.8e-2;
const float u_n26_spacing = 8.5e-2;
const vec3 u_n26_rim = vec3(1.9956046e-1,2.5840136e-1,7.394692e-1);
const vec3 u_n26_body = vec3(4.1067392e-1,1.9956046e-1,7.394692e-1);
const vec3 u_n26_crown = vec3(1.9956046e-1,5.283557e-1,7.394692e-1);
const float u_n58_sectors = 1.2e1;
const float u_n58_rotation = 0e0;
const float u_n58_speed = 0e0;
const float u_n58_scale = 1e0;
const float u_n58_symmetry_mode = 0e0;
const float u_n58_angular_smoothing = 0e0;
const float u_n58_smoothing_profile = 0e0;
const float u_n120_tile_size = 2e-1;
const float u_n120_family = 0e0;
const float u_n185_polygon_sides = 6e0;
const float u_n185_major_radius = 1e0;
const float u_n185_orientation = 0e0;
const float u_n185_circular_blend = 0e0;
const float u_n185_cross_section_twist = 0e0;
const float u_n185_twist_animation_speed = 0e0;
const float u_n185_rotation_axis = 2e0;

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
float maker_aurora2_noise(float x) {
    float cell = floor(x);
    float u = fract(x);
    vec2 h = fract(sin(cell + vec2(0.0, 1.0)) * 43758.5453);
    return mix(h.x, h.y, u*u*(3.0-2.0*u));
}

vec4 maker_aurora2_curtains(vec2 p, float time, vec4 shape, vec4 motion, float layerSpacing,
                           vec3 rimColor, vec3 bodyColor, vec3 crownColor) {
    float height = max(shape.y, 0.01);
    float softness = max(motion.w, 0.001);
    float layers = clamp(floor(motion.z + 0.5), 1.0, 4.0);
    vec3 emission = vec3(0.0);
    float coverage = 0.0;
    for (int i = 0; i < 4; ++i) {
        float layer = float(i);
        if (layer >= layers) break;
        float drift = time * motion.x * (1.0 + 0.17 * layer);
        float x = p.x * shape.w + layer * 1.73;
        float fold = sin(x + drift) * (0.66 + 0.16 * sin(x * 0.67 - drift * 0.57))
                   + 0.21 * sin(x * 2.8 - drift * 0.81 + layer);
        float base = shape.x + layer * layerSpacing + shape.z * fold;
        float h = (p.y - base) / height;
        if (h <= -softness || h >= 1.0) continue;
        float envelope = smoothstep(-softness, softness, h)
                       * exp(-2.6 * max(h, 0.0)) * (1.0 - smoothstep(0.55, 1.0, h));
        float rays = maker_aurora2_noise(x * motion.y - drift * 2.1 + layer * 18.31);
        float pleats = 0.55 + 0.45 * cos(x * 4.7 + drift + 1.5 * sin(x * 1.7));
        float energy = envelope * (0.24 + 0.76 * rays * rays)
                     * (0.48 + 0.52 * pleats) / (1.0 + 0.38 * layer);
        vec3 color = mix(rimColor, bodyColor, smoothstep(0.0, 0.19, h));
        color = mix(color, crownColor, smoothstep(0.18, 0.64, h));
        emission += color * energy;
        coverage += energy;
    }
    return vec4(emission, clamp(coverage, 0.0, 1.0));
}

vec2 maker_kaleidoscopic_sector_fold(vec2 p,float sectors,float rotation,float speed,float scale,float mode,float angular_smoothing,float smoothing_profile){
 float n=clamp(floor(sectors+0.5),2.0,32.0);
 float sector=6.28318530718/n;
 if(dot(p,p)==0.0) return vec2(0.0);
 float angle=atan(p.y,p.x)-rotation-u_time*speed;
 float folded=abs(mod(angle+0.5*sector,sector)-0.5*sector);
 if(mode<.5 && angular_smoothing>0.){float k=sector*clamp(angular_smoothing,0.,.24);float a=folded;float b=.5*sector-a;if(a<k)folded=smoothing_profile<.5?.5*k+.5*a*a/k:k*(sqrt(1.+a*a/(k*k))*1.41421356237-1.);else if(b<k)folded=.5*sector-(smoothing_profile<.5?.5*k+.5*b*b/k:k*(sqrt(1.+b*b/(k*k))*1.41421356237-1.));}
 if(mode>=0.5) folded=mod(angle+0.5*sector,sector)-0.5*sector;
 return vec2(cos(folded),sin(folded))*length(p)*max(scale,0.0001);
}
struct MakerG_archimedean_tiling_coordinates_2d {vec2 local; vec2 tile_center; float boundary; float sides; float tile_random;};
MakerG_archimedean_tiling_coordinates_2d maker_archimedean_tiling_coordinates_2d(vec2 position,vec2 center,float tile_size,float family){
vec2 p=(position-center)/tile_size;vec2 o;float e,sides;if(family<.5){vec2 cell=floor(p+.5);vec2 v=p-cell;float cut=1./(2.+sqrt(2.));vec2 corner=cell+vec2(v.x>=0.? .5:-.5,v.y>=0.? .5:-.5);vec2 w=p-corner;if(abs(w.x)+abs(w.y)<cut){o=corner;e=(cut-abs(w.x)-abs(w.y))/sqrt(2.);sides=4.;}else{o=cell;e=min(.5-max(abs(v.x),abs(v.y)),(1.-cut-abs(v.x)-abs(v.y))/sqrt(2.));sides=8.;}}else{vec2 a=vec2(1.,0.),b=vec2(.5,.86602540378);vec2 t=vec2(p.x-p.y/sqrt(3.),p.y/b.y);vec2 k=floor(t);vec2 v=fract(t);vec2 h=k.x*a+k.y*b;vec2 verts[3];if(v.x+v.y<=1.){verts[0]=h;verts[1]=h+a;verts[2]=h+b;}else{verts[0]=h+a+b;verts[1]=h+b;verts[2]=h+a;}float nearest=1e20;vec2 h0=verts[0];for(int i=0;i<3;i++){float dist=length(p-verts[i]);if(dist<nearest){nearest=dist;h0=verts[i];}}vec2 w=p-h0;float m=0.;for(int i=0;i<3;i++){float ang=(float(i)+.5)*1.0471975512;m=max(m,abs(dot(w,vec2(cos(ang),sin(ang)))));}if(m<=.43301270189){o=h0;e=.43301270189-m;sides=6.;}else{o=(verts[0]+verts[1]+verts[2])/3.;e=1e20;for(int i=0;i<3;i++){vec2 dir=normalize(o-verts[i]);e=min(e,dot(p-verts[i],dir)-.43301270189);}sides=3.;}}return MakerG_archimedean_tiling_coordinates_2d(p-o,o*tile_size+center,max(e,0.)*tile_size,sides,fract(sin(dot(o,vec2(12.9898,78.233)))*43758.5453));
}

struct MakerB321PolygonalRevolutionCoordinates3D {vec2 cross_section_coordinates;vec3 transformed_position;float polygonal_radius;float circular_radius;float angular_coordinate;float sector_index;};
MakerB321PolygonalRevolutionCoordinates3D maker_b321_polygonal_revolution_coordinates_3d(vec3 position,vec3 center,float time_offset,float scale_multiplier,float polygon_sides,float major_radius,float orientation,float circular_blend,float cross_section_twist,float twist_animation_speed,float rotation_axis,float tm){
vec3 q=(position-center)*max(0.,scale_multiplier);if(rotation_axis<.5)q=q.yzx;else if(rotation_axis<1.5)q=q.zxy;float r=length(q.xy);float a=r>1e-8?atan(q.y,q.x):0.;float n=clamp(round(polygon_sides),3.,32.);float period=6.283185307/n;float angle=mod(a-radians(orientation),6.283185307);float idx=floor((angle+.5*period)/period);float delta=angle-idx*period;float rp=r*cos(delta);vec2 v=vec2(mix(rp,r,circular_blend)-major_radius,q.z);float t=cross_section_twist*a+twist_animation_speed*(tm+time_offset);v=mat2(cos(t),sin(t),-sin(t),cos(t))*v;return MakerB321PolygonalRevolutionCoordinates3D(v,vec3(v,a),rp,r,a,mod(idx,n));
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
  vec2 v185_p0=maker_b321_polygonal_revolution_coordinates_3d(vec3(maker_uv,0.0),vec3(0),0.0,1.0,u_n185_polygon_sides,u_n185_major_radius,u_n185_orientation,u_n185_circular_blend,u_n185_cross_section_twist,u_n185_twist_animation_speed,u_n185_rotation_axis,u_time).cross_section_coordinates;
  vec2 v120_p1=maker_archimedean_tiling_coordinates_2d(vec2(0.0),v185_p0,u_n120_tile_size,u_n120_family).tile_center;
  vec2 v58_p0=maker_kaleidoscopic_sector_fold(v120_p1,u_n58_sectors,u_n58_rotation,u_n58_speed,u_n58_scale,u_n58_symmetry_mode,u_n58_angular_smoothing,u_n58_smoothing_profile);
  vec3 v26_p0=maker_aurora2_curtains(v58_p0,u_time,vec4(u_n26_base,u_n26_height,u_n26_fold,u_n26_frequency),vec4(u_n26_speed,u_n26_rays,u_n26_layers,u_n26_softness),u_n26_spacing,u_n26_rim,u_n26_body,u_n26_crown).rgb;
  fragColor=vec4(clamp(v26_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
