#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cassini Oval Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polygonal Conformal Mapping 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Poincaré Disk Tiling 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":133,"module_id":"screenshaver.geometry.cassini_oval_accumulation_2d","name":"Cassini Oval Accumulation 2D"},{"id":151,"module_id":"screenshaver.coordinates.deep_fbm_domain_warp","name":"Deep FBM Domain Warp"},{"id":177,"module_id":"screenshaver.coordinates.polygonal_conformal_mapping_2d","name":"Polygonal Conformal Mapping 2D"},{"id":179,"module_id":"screenshaver.patterns.poincare_disk_tiling_2d","name":"Poincaré Disk Tiling 2D"}],"connections":[{"from":{"node":133,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":151,"id":"position","name":"Position","ty":"vec2"},"to":{"node":133,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":177,"id":"transformed","name":"Transformed","ty":"vec2"},"to":{"node":133,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":179,"id":"local","name":"Folded Coordinates","ty":"vec2"},"to":{"node":177,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n133_focal_radius = 6.387499e-1;
const float u_n133_layers = 1.6e1;
const float u_n133_layer_step = 2.8541666e-2;
const float u_n133_rotation_step = 2.2071429e-1;
const float u_n133_width = 4e-3;
const float u_n133_softness = 3e-3;
const float u_n133_hue = 5.2e-1;
const float u_n133_hue_step = 8.5e-2;
const float u_n133_fade = 1e0;
const float u_n151_strength = 1.5e0;
const float u_n151_speed = 3e-1;
const float u_n151_octaves = 4e0;
const float u_n177_scale = 1e0;
const float u_n177_sides = 4e0;
const float u_n179_radius = 4.8392856e-1;
const float u_n179_preset = 0e0;
const float u_n179_p_order = 7e0;
const float u_n179_q_order = 3e0;
const float u_n179_display = 0e0;
const float u_n179_iterations = 2.2e1;
const float u_n179_spin = 7e0;
const float u_n179_stroke = 9e-1;
const vec3 u_n179_interior = vec3(1.8548582e-2,4.408576e-1,1.0820804e-2);
const vec3 u_n179_accent = vec3(7.383646e-1,2.6661912e-3,4.8583543e-1);
const vec3 u_n179_ink = vec3(9.0619314e-1,8.056416e-1,5.321236e-1);
const vec3 u_n179_background = vec3(3.246113e-1,6.4311826e-1,7.7093863e-1);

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
    for (int i=0; i<16; ++i) {
        if (i>=n) break;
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

#if __VERSION__ < 130
float maker_fbm_cell(ivec2 cell) {
  vec2 grid = mod(vec2(cell), vec2(4093.0));
  vec3 p = fract(vec3(grid.x, grid.y, grid.x) * vec3(0.1031, 0.1030, 0.0973)
                 + vec3(0.31, 0.57, 0.73));
  p += dot(p, p.yzx + 19.19);
  return fract((p.x + p.y) * p.z);
}
#else
uint maker_fbm_mixbits(uint v){
  v^=v>>16;
  v*=0x7feb352du;
  v^=v>>15;
  v*=0x846ca68bu;
  return v^(v>>16);
}
float maker_fbm_cell(ivec2 cell){
  uint h=maker_fbm_mixbits(uint(cell.x)*0x9e3779b9u ^ uint(cell.y)*0x85ebca6bu);
  return float(h & 0x00ffffffu)/16777215.0;
}
#endif
float maker_fbm_value(vec2 p){
  ivec2 cell=ivec2(floor(p));
  vec2 f=fract(p);
  vec2 w=f*f*(3.0-2.0*f);
  float bottom=mix(maker_fbm_cell(cell),maker_fbm_cell(cell+ivec2(1,0)),w.x);
  float top=mix(maker_fbm_cell(cell+ivec2(0,1)),maker_fbm_cell(cell+ivec2(1,1)),w.x);
  return mix(bottom,top,w.y);
}
float maker_warp_fbm(vec2 p,int steps){
  float amp=1.0,sum=0.0,norm=0.0;
  for(int k=0;k<8;k++){
    if(k>=steps)break;
    sum+=amp*maker_fbm_value(p);
    norm+=amp;
    p=p*2.0+vec2(7.0,-3.0);
    amp*=0.55;
  }
  return sum/max(norm,0.0001);
}
vec2 maker_warp_pair(vec2 p,int steps,float t){
  return vec2(maker_warp_fbm(p+vec2(13.0,2.0)+t*vec2(0.2,-0.1),steps),
              maker_warp_fbm(p+vec2(-4.0,17.0)+t*vec2(-0.13,0.19),steps))-0.5;
}
vec2 maker_warp_independent(vec2 p,float speed,float strength,float oct){
  int steps=int(clamp(floor(oct+0.5),1.0,8.0));
  float t=u_time*speed;
  vec2 first=maker_warp_pair(p,steps,t);
  return p+strength*(first+0.5*maker_warp_pair(p+strength*first,steps,t+1.0));
}
struct MakerKPolygon {vec2 transformed;float local_scale;float boundary_proximity;float validity;};
vec2 maker_k_poly_mul(vec2 a,vec2 b){return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);}
MakerKPolygon maker_k_polygonal_conformal_mapping_2d(vec2 position,float scale,float sides){
 vec2 z=position*scale;float r=length(z);if(any(isnan(z))||any(isinf(z))||r>.95)return MakerKPolygon(vec2(0),0.,0.,0.);
 int n=int(clamp(floor(sides+.5),3.,12.));vec2 zn=vec2(1,0);for(int j=0;j<12;j++){if(j>=n)break;zn=maker_k_poly_mul(zn,z);}
 vec2 power=vec2(1,0),sum=power;float a=2./float(n),coef=1.;
 for(int k=1;k<24;k++){coef*= (a+float(k-1))/float(k);power=maker_k_poly_mul(power,zn);sum+=coef*power/(1.+float(n*k));}
 return MakerKPolygon(maker_k_poly_mul(z,sum),scale*pow(max(length(vec2(1,0)-zn),1e-6),-a),1.-r,1.);
}
#if __VERSION__ < 130
vec2 maker_isf_poincare_disk_tiling_2d_orders(int index) {
    if (index == 0) return vec2(7,3);
    if (index == 1) return vec2(5,4);
    if (index == 2) return vec2(4,5);
    if (index == 3) return vec2(3,7);
    return vec2(8,3);
}
struct MakerPoincareDisk {
    vec3 color;
    float edge_mask;
    float disk_mask;
    vec2 local;
};

MakerPoincareDisk maker_poincare_disk(vec2 position, vec2 center, float time,
        float radius, float preset, float p_order, float q_order, float display_mode,
        float iterations, float spin, float stroke,
        vec3 interior, vec3 accent, vec3 ink, vec3 background) {
    radius = max(radius, 0.001);
    vec2 disk = (position-center)/radius;
    float pixel = 1.0/(max(u_resolution.y,1.0)*radius);
    float r = length(disk);
    float diskMask = 1.0-smoothstep(1.0-0.65*pixel,1.0+0.65*pixel,r);
    if (diskMask <= 0.0) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    int choice = int(clamp(floor(preset+0.5),0.0,5.0));
    
    vec2 order = choice==5 ? clamp(floor(vec2(p_order,q_order)+0.5),3.0,12.0)
                          : maker_isf_poincare_disk_tiling_2d_orders(min(choice,4));
    const float pi = 3.14159265359;
    float wedge = pi/order.x;
    float cosB = cos(pi/order.y);
    float sinA = sin(wedge);
    float discriminant = cosB*cosB-sinA*sinA;
    vec3 rim = mix(interior,ink,0.45);
    if (discriminant <= 0.000001) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    // The side mirror is a circle that meets the disk boundary orthogonally.
    float mirrorCenter = cosB/sqrt(discriminant);
    float mirrorRadius = sinA/sqrt(discriminant);
    vec2 circle = vec2(mirrorCenter,0.0);
    float fadeStart = clamp(1.0-9.0*pixel,0.65,0.965);
    float fadeEnd = clamp(fadeStart+max(4.0*pixel,0.015),fadeStart+0.001,0.995);
    float detail = 1.0-smoothstep(fadeStart,fadeEnd,r);
    if (detail <= 0.0) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float heading = r>0.0 ? atan(disk.y,disk.x) : 0.0;
    heading -= radians(mod(time*spin,360.0));
    vec2 z = r*vec2(cos(heading),sin(heading));
    float dilation = 1.0;
    float parity = 0.0;
    bool found = false;
    int limit = int(clamp(floor(iterations+0.5),4.0,32.0));
    for (int i=0; i<32; ++i) {
        if (i>=limit) break;
        float lengthZ = length(z);
        float angle = lengthZ>0.0 ? atan(z.y,z.x) : 0.0;
        // Collapse rotations and the two radial mirrors into one sector fold.
        float wrapped = mod(angle+wedge,2.0*wedge)-wedge;
        if (wrapped<0.0) parity = 1.0-parity;
        z = lengthZ*vec2(cos(wrapped),abs(sin(wrapped)));
        vec2 delta = z-circle;
        float dist2 = dot(delta,delta);
        if (dist2 >= mirrorRadius*mirrorRadius) {
            found = true;
            break;
        }
        float factor = (mirrorRadius*mirrorRadius)/max(dist2,1e-10);
        z = circle+delta*factor;
        dilation *= factor;
        parity = 1.0-parity;
    }
    if (!found) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float polygonEdge = max(length(z-circle)-mirrorRadius,0.0);
    bool chambers = display_mode>=0.5;
    float chamberEdge = min(z.y,dot(z,vec2(sinA,-cos(wedge))));
    float edge = chambers ? min(polygonEdge,chamberEdge) : polygonEdge;
    // Convert the folded distance to a first-order screen-space distance.
    float edgePixels = edge/max(dilation*pixel,1e-7);
    float coverage = 1.0-smoothstep(max(0.0,stroke-0.65),stroke+0.65,edgePixels);
    float blend = chambers ? parity : 1.0-smoothstep(0.0,mirrorCenter-mirrorRadius,polygonEdge);
    vec3 fill = mix(interior,accent,blend);
    vec3 pattern = mix(fill,ink,coverage);
    return MakerPoincareDisk(mix(background,mix(rim,pattern,detail),diskMask),
                             coverage*detail*diskMask,diskMask,z);
}
#else
struct MakerPoincareDisk {
    vec3 color;
    float edge_mask;
    float disk_mask;
    vec2 local;
};

MakerPoincareDisk maker_poincare_disk(vec2 position, vec2 center, float time,
        float radius, float preset, float p_order, float q_order, float display_mode,
        float iterations, float spin, float stroke,
        vec3 interior, vec3 accent, vec3 ink, vec3 background) {
    radius = max(radius, 0.001);
    vec2 disk = (position-center)/radius;
    float pixel = 1.0/(max(u_resolution.y,1.0)*radius);
    float r = length(disk);
    float diskMask = 1.0-smoothstep(1.0-0.65*pixel,1.0+0.65*pixel,r);
    if (diskMask <= 0.0) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    int choice = int(clamp(floor(preset+0.5),0.0,5.0));
    const vec2 orders[5] = vec2[5](vec2(7,3),vec2(5,4),vec2(4,5),vec2(3,7),vec2(8,3));
    vec2 order = choice==5 ? clamp(floor(vec2(p_order,q_order)+0.5),3.0,12.0)
                          : orders[min(choice,4)];
    const float pi = 3.14159265359;
    float wedge = pi/order.x;
    float cosB = cos(pi/order.y);
    float sinA = sin(wedge);
    float discriminant = cosB*cosB-sinA*sinA;
    vec3 rim = mix(interior,ink,0.45);
    if (discriminant <= 0.000001) return MakerPoincareDisk(background,0.0,0.0,vec2(0.0));

    // The side mirror is a circle that meets the disk boundary orthogonally.
    float mirrorCenter = cosB/sqrt(discriminant);
    float mirrorRadius = sinA/sqrt(discriminant);
    vec2 circle = vec2(mirrorCenter,0.0);
    float fadeStart = clamp(1.0-9.0*pixel,0.65,0.965);
    float fadeEnd = clamp(fadeStart+max(4.0*pixel,0.015),fadeStart+0.001,0.995);
    float detail = 1.0-smoothstep(fadeStart,fadeEnd,r);
    if (detail <= 0.0) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float heading = r>0.0 ? atan(disk.y,disk.x) : 0.0;
    heading -= radians(mod(time*spin,360.0));
    vec2 z = r*vec2(cos(heading),sin(heading));
    float dilation = 1.0;
    float parity = 0.0;
    bool found = false;
    int limit = int(clamp(floor(iterations+0.5),4.0,32.0));
    for (int i=0; i<32; ++i) {
        if (i>=limit) break;
        float lengthZ = length(z);
        float angle = lengthZ>0.0 ? atan(z.y,z.x) : 0.0;
        // Collapse rotations and the two radial mirrors into one sector fold.
        float wrapped = mod(angle+wedge,2.0*wedge)-wedge;
        if (wrapped<0.0) parity = 1.0-parity;
        z = lengthZ*vec2(cos(wrapped),abs(sin(wrapped)));
        vec2 delta = z-circle;
        float dist2 = dot(delta,delta);
        if (dist2 >= mirrorRadius*mirrorRadius) {
            found = true;
            break;
        }
        float factor = (mirrorRadius*mirrorRadius)/max(dist2,1e-10);
        z = circle+delta*factor;
        dilation *= factor;
        parity = 1.0-parity;
    }
    if (!found) return MakerPoincareDisk(mix(background,rim,diskMask),0.0,diskMask,vec2(0.0));

    float polygonEdge = max(length(z-circle)-mirrorRadius,0.0);
    bool chambers = display_mode>=0.5;
    float chamberEdge = min(z.y,dot(z,vec2(sinA,-cos(wedge))));
    float edge = chambers ? min(polygonEdge,chamberEdge) : polygonEdge;
    // Convert the folded distance to a first-order screen-space distance.
    float edgePixels = edge/max(dilation*pixel,1e-7);
    float coverage = 1.0-smoothstep(max(0.0,stroke-0.65),stroke+0.65,edgePixels);
    float blend = chambers ? parity : 1.0-smoothstep(0.0,mirrorCenter-mirrorRadius,polygonEdge);
    vec3 fill = mix(interior,accent,blend);
    vec3 pattern = mix(fill,ink,coverage);
    return MakerPoincareDisk(mix(background,mix(rim,pattern,detail),diskMask),
                             coverage*detail*diskMask,diskMask,z);
}
#endif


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
  vec2 v179_p3=maker_poincare_disk(maker_uv, vec2(0.0), u_time, u_n179_radius, u_n179_preset, u_n179_p_order, u_n179_q_order, u_n179_display, u_n179_iterations, u_n179_spin, u_n179_stroke, u_n179_interior, u_n179_accent, u_n179_ink, u_n179_background).local;
  vec2 v177_p0=maker_k_polygonal_conformal_mapping_2d(v179_p3,u_n177_scale,u_n177_sides).transformed;
  vec2 v151_p0=maker_warp_independent(maker_uv,u_n151_speed,u_n151_strength,u_n151_octaves);
  vec3 v133_p0=maker_cassini_accum(v177_p0,v151_p0,0.99 + 0.18*sin(u_time*0.48),u_time*0.14,u_n133_focal_radius,u_n133_layers,u_n133_layer_step,u_n133_rotation_step,u_n133_width,u_n133_softness,u_n133_hue,u_n133_hue_step,u_n133_fade).rgb;
  fragColor=vec4(clamp(v133_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
