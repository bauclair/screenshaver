#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deformed Grid Surface 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Archimedean Tiling Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Pursuit Polygon Color Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Dislocated Polygon Stack Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Stereographic Sphere Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":39,"module_id":"screenshaver.geometry.deformed_grid_surface_3d","name":"Deformed Grid Surface 3D"},{"id":61,"module_id":"screenshaver.coordinates.archimedean_tiling_coordinates_2d","name":"Archimedean Tiling Coordinates 2D"},{"id":123,"module_id":"screenshaver.geometry.pursuit_polygon_color_accumulation_2d","name":"Pursuit Polygon Color Accumulation 2D"},{"id":135,"module_id":"screenshaver.geometry.dislocated_polygon_stack_field_3d","name":"Dislocated Polygon Stack Field 3D"},{"id":181,"module_id":"screenshaver.coordinates.stereographic_sphere_projection","name":"Stereographic Sphere Projection"}],"connections":[{"from":{"node":39,"id":"uv","name":"Surface UV","ty":"vec2"},"to":{"node":123,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":61,"id":"tile_center","name":"Tile Center","ty":"vec2"},"to":{"node":181,"id":"plane","name":"Plane Position","ty":"vec2"}},{"from":{"node":123,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":135,"id":"layer_center","name":"Nearest Layer Center","ty":"vec3"},"to":{"node":181,"id":"center","name":"Sphere Center","ty":"vec3"}},{"from":{"node":181,"id":"sphere_out","name":"Projected Sphere Position","ty":"vec3"},"to":{"node":39,"id":"origin","name":"Ray Origin","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n39_deformation = 1e0;
const float u_n39_half_width = 1e0;
const float u_n39_strength = 3.6e-1;
const float u_n39_grid_density = 1.8e1;
const float u_n39_frequency = 1e0;
const float u_n39_line_width = 4.5e-2;
const float u_n39_wave_speed = 1e0;
const vec3 u_n39_surface_color = vec3(2.7644622e-1,6.3854885e-1,1.2675236e-1);
const vec3 u_n39_line_color = vec3(4.1060576e-1,8.3957654e-1,3.3052334e-1);
const float u_n39_rotation_rate_x = 0e0;
const float u_n39_rotation_rate_y = 0e0;
const float u_n39_rotation_rate_z = 0e0;
const float u_n61_tile_size = 2e-1;
const float u_n61_family = 0e0;
const float u_n123_radius = 6.2e-1;
const float u_n123_sides = 5e0;
const float u_n123_layers = 1.2e1;
const float u_n123_width = 5e-3;
const float u_n123_softness = 3e-3;
const float u_n123_hue = 5.4e-1;
const float u_n123_hue_step = 1.6e-1;
const float u_n123_fade = 8.8e-1;
const float u_n123_glow = 4.676344e-1;
const float u_n135_sides = 6e0;
const float u_n135_layers = 6e0;
const float u_n135_radius = 5.8e-1;
const float u_n135_scale_ratio = 8.6e-1;
const float u_n135_offset_x = 7.5e-2;
const float u_n135_offset_y = 2.5e-2;
const float u_n135_offset_z = 1.8e-1;
const float u_n135_offset_decay = 8.8e-1;
const float u_n135_mode = 0e0;
const float u_n135_phase_step = 4.5e1;
const float u_n135_offset_spin = 5e0;
const float u_n135_angle_x = 0e0;
const float u_n135_angle_y = 0e0;
const float u_n135_angle_z = 0e0;
const float u_n135_angle_step_x = 9e0;
const float u_n135_angle_step_y = 1.4e1;
const float u_n135_angle_step_z = 1.8e1;
const float u_n135_spin_x = 8e0;
const float u_n135_spin_y = -1.2e1;
const float u_n135_spin_z = 9e0;
const float u_n135_connect = 0e0;
const float u_n135_tube_radius = 1.8e-2;
const float u_n135_proximity_width = 2.5e-2;
const float u_n135_fade = 9.3e-1;
const float u_n181_radius = 1e0;
const float u_n181_axis = 1e0;
const float u_n181_pole = 0e0;
const float u_n181_plane_scale = 1e0;
const float u_n181_floor = 1e-6;
const float u_n181_cap = 1e4;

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
struct MakerGridHit { vec3 hit_position; vec2 surface_xy; vec3 normal; float distance; float mask; };
struct MakerGridResult { vec3 color; float grid_mask; vec3 normal; vec2 uv; vec3 position; float mask; };

struct MakerG_archimedean_tiling_coordinates_2d {vec2 local; vec2 tile_center; float boundary; float sides; float tile_random;};
MakerG_archimedean_tiling_coordinates_2d maker_archimedean_tiling_coordinates_2d(vec2 position,vec2 center,float tile_size,float family){
vec2 p=(position-center)/tile_size;vec2 o;float e,sides;if(family<.5){vec2 cell=floor(p+.5);vec2 v=p-cell;float cut=1./(2.+sqrt(2.));vec2 corner=cell+vec2(v.x>=0.? .5:-.5,v.y>=0.? .5:-.5);vec2 w=p-corner;if(abs(w.x)+abs(w.y)<cut){o=corner;e=(cut-abs(w.x)-abs(w.y))/sqrt(2.);sides=4.;}else{o=cell;e=min(.5-max(abs(v.x),abs(v.y)),(1.-cut-abs(v.x)-abs(v.y))/sqrt(2.));sides=8.;}}else{vec2 a=vec2(1.,0.),b=vec2(.5,.86602540378);vec2 t=vec2(p.x-p.y/sqrt(3.),p.y/b.y);vec2 k=floor(t);vec2 v=fract(t);vec2 h=k.x*a+k.y*b;vec2 verts[3];if(v.x+v.y<=1.){verts[0]=h;verts[1]=h+a;verts[2]=h+b;}else{verts[0]=h+a+b;verts[1]=h+b;verts[2]=h+a;}float nearest=1e20;vec2 h0=verts[0];for(int i=0;i<3;i++){float dist=length(p-verts[i]);if(dist<nearest){nearest=dist;h0=verts[i];}}vec2 w=p-h0;float m=0.;for(int i=0;i<3;i++){float ang=(float(i)+.5)*1.0471975512;m=max(m,abs(dot(w,vec2(cos(ang),sin(ang)))));}if(m<=.43301270189){o=h0;e=.43301270189-m;sides=6.;}else{o=(verts[0]+verts[1]+verts[2])/3.;e=1e20;for(int i=0;i<3;i++){vec2 dir=normalize(o-verts[i]);e=min(e,dot(p-verts[i],dir)-.43301270189);}sides=3.;}}return MakerG_archimedean_tiling_coordinates_2d(p-o,o*tile_size+center,max(e,0.)*tile_size,sides,fract(sin(dot(o,vec2(12.9898,78.233)))*43758.5453));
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


struct maker_suite_dislocated_polygon_stack_field_3d_Result {float distance;float layer_index;float layer_progress;float mask;float proximity;vec3 layer_center;float feature;float accumulated;};
vec2 maker_suite_dislocated_polygon_stack_field_3d_rot2(vec2 q,float a){float c=cos(a),s=sin(a);return vec2(c*q.x-s*q.y,s*q.x+c*q.y);}
vec3 maker_suite_dislocated_polygon_stack_field_3d_rotate(vec3 q,vec3 a){
 q.yz=maker_suite_dislocated_polygon_stack_field_3d_rot2(q.yz,a.x);q.xz=maker_suite_dislocated_polygon_stack_field_3d_rot2(q.xz,-a.y);q.xy=maker_suite_dislocated_polygon_stack_field_3d_rot2(q.xy,a.z);return q;
}
vec3 maker_suite_dislocated_polygon_stack_field_3d_inverse(vec3 q,vec3 a){
 q.xy=maker_suite_dislocated_polygon_stack_field_3d_rot2(q.xy,-a.z);q.xz=maker_suite_dislocated_polygon_stack_field_3d_rot2(q.xz,a.y);q.yz=maker_suite_dislocated_polygon_stack_field_3d_rot2(q.yz,-a.x);return q;
}
vec3 maker_suite_dislocated_polygon_stack_field_3d_drift(vec3 v,float mode,float phase,float phase_step,int k){
 float a=phase+float(k)*phase_step;
 if(mode<.5)return vec3(maker_suite_dislocated_polygon_stack_field_3d_rot2(v.xy,phase),v.z);
 if(mode<1.5)return vec3(maker_suite_dislocated_polygon_stack_field_3d_rot2(v.xy,a),v.z);
 if(mode<2.5)return vec3(v.x,v.y*sin(a),v.z*cos(a));
 return vec3(maker_suite_dislocated_polygon_stack_field_3d_rot2(v.xy,phase),v.z)*(mod(float(k),2.0)<.5?1.:-1.);
}
float maker_suite_dislocated_polygon_stack_field_3d_seg(vec3 p,vec3 a,vec3 b){vec3 v=b-a;return length(p-a-v*clamp(dot(p-a,v)/max(dot(v,v),1e-14),0.,1.));}
bool maker_suite_dislocated_polygon_stack_field_3d_valid(vec3 p,vec3 anchor,float t,vec3 modulation){
#if __VERSION__ >= 130
 if(any(isnan(p))||any(isnan(anchor))||isnan(t)||any(isnan(modulation))||any(isinf(p))||any(isinf(anchor))||isinf(t)||any(isinf(modulation)))return false;
#endif
 return all(lessThanEqual(abs(p),vec3(1e4)))&&all(lessThanEqual(abs(anchor),vec3(1e4)))&&abs(t)<=1e6&&all(lessThanEqual(abs(modulation),vec3(1e4)));
}
maker_suite_dislocated_polygon_stack_field_3d_Result maker_suite_dislocated_polygon_stack_field_3d_invalid(){return maker_suite_dislocated_polygon_stack_field_3d_Result(1e6,-1.,0.,0.,0.,vec3(0.),0.,0.);}

vec3 maker_suite_dislocated_polygon_stack_field_3d_vertex(int i,int sides,float r,vec3 c,vec3 a){
 float t=6.28318530718*float(i)/float(sides);
 return c+maker_suite_dislocated_polygon_stack_field_3d_rotate(vec3(r*cos(t),r*sin(t),0.),a);
}
float maker_suite_dislocated_polygon_stack_field_3d_outline(vec3 q,float r,int sides){
 float sector=6.28318530718/float(sides),rho=length(q.xy);
 float t=rho>1e-10?atan(q.y,q.x):0.;
 float local=mod(t,sector)-.5*sector;
 float normal=rho*cos(local)-r*cos(.5*sector);
 float along=max(abs(rho*sin(local))-r*sin(.5*sector),0.);
 return length(vec3(normal,along,q.z));
}
maker_suite_dislocated_polygon_stack_field_3d_Result maker_suite_dislocated_polygon_stack_field_3d_eval(vec3 position, vec3 anchor, float time, vec3 offset_modulation, float sides, float layers, float radius, float scale_ratio, float offset_x, float offset_y, float offset_z, float offset_decay, float mode, float phase_step, float offset_spin, float angle_x, float angle_y, float angle_z, float angle_step_x, float angle_step_y, float angle_step_z, float spin_x, float spin_y, float spin_z, float connect, float tube_radius, float proximity_width, float fade){

 if(!maker_suite_dislocated_polygon_stack_field_3d_valid(position,anchor,time,offset_modulation)) return maker_suite_dislocated_polygon_stack_field_3d_invalid();
 int n=int(clamp(floor(layers+.5),1.,16.));
 vec3 c=anchor,step_value=clamp(vec3(offset_x,offset_y,offset_z)+offset_modulation,vec3(-2.),vec3(2.));
 float r=max(radius,.02),sc=clamp(scale_ratio,.25,1.),dec=clamp(offset_decay,0.,1.),w=1.;
 vec3 a=radians(mod(vec3(angle_x,angle_y,angle_z)+time*vec3(spin_x,spin_y,spin_z),360.));
 vec3 astep=radians(vec3(angle_step_x,angle_step_y,angle_step_z));
 float ph=radians(mod(time*offset_spin,360.)),ps=radians(phase_step);
 float best=1e20,idx=0.,feature=0.,sum=0.;vec3 bc=c;

 int sides_i=int(clamp(floor(sides+.5),3.,16.));
 for(int k=0;k<16;k++){
  if(k>=n)break;

 vec3 nc=c+maker_suite_dislocated_polygon_stack_field_3d_drift(step_value,mode,ph,ps,k),na=a+astep;
 float nr=max(r*sc,1e-5);

  float d=maker_suite_dislocated_polygon_stack_field_3d_outline(maker_suite_dislocated_polygon_stack_field_3d_inverse(position-c,a),r,sides_i)-tube_radius,conn=0.;
  if(connect>.5&&k+1<n){
   // Corresponding vertices of independently transformed successive cross-sections.
   for(int j=0;j<16;j++){
    if(j>=sides_i)break;
    float sd=maker_suite_dislocated_polygon_stack_field_3d_seg(position,maker_suite_dislocated_polygon_stack_field_3d_vertex(j,sides_i,r,c,a),maker_suite_dislocated_polygon_stack_field_3d_vertex(j,sides_i,nr,nc,na))-tube_radius;
    if(sd<d){d=sd;conn=1.;}
   }
  }
  if(d<best){best=d;idx=float(k);bc=c;feature=conn;}
  sum+=w*exp(-max(d,0.)/max(proximity_width,.001));

 c=nc;r=nr;a=na;step_value*=dec;w*=clamp(fade,0.,1.);

 }
 return maker_suite_dislocated_polygon_stack_field_3d_Result(best,idx,idx/max(float(n-1),1.),step(best,0.),exp(-max(best,0.)/max(proximity_width,.001)),bc,feature,sum);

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
float maker_grid_preset_39(vec2 uv) {
    float mode=u_n39_deformation;
    float scale=u_n39_frequency;
    float phase=u_time*u_n39_wave_speed;
    if (mode<0.5) return 0.0;
    if (mode<1.5) return 0.64*sin(6.0*scale*uv.x+phase)*cos(5.0*scale*uv.y-0.7*phase);
    if (mode<2.5) {
        float radius=length(uv);
        return 0.83*cos(12.0*scale*radius-phase)*exp(-0.8*radius);
    }
    if (mode<3.5) {
        float x=uv.x*cos(phase)+uv.y*sin(phase);
        return 1.0-cos(clamp(x*scale,-1.5,1.5));
    }
    if (mode<4.5) {
        // Vary the crosswise slope along the length of the sheet.
        return uv.x*sin(1.1*scale*uv.y+phase);
    }
    if (mode<5.5) {
        // A circular paraboloid has a parabolic cross section.
        return 0.5*dot(uv,uv)*(scale*scale/(1.0+scale*scale));
    }
    // Use opposing hyperbolic profiles along X and Y to form a saddle.
    vec2 scaled = uv*scale;
    vec2 profile = sqrt(1.0+scaled*scaled)-1.0;
    return (profile.x-profile.y)/max(sqrt(1.0+scale*scale)-1.0,0.0001);
}

float maker_grid_sample_39(vec2 xy) {
    vec2 uv = xy / u_n39_half_width;
    return u_n39_strength * clamp(maker_grid_preset_39(uv), -1.0, 1.0);
}
float maker_grid_height_residual_39(vec3 point) {
    return point.z - maker_grid_sample_39(point.xy);
}

MakerGridHit maker_grid_height_intersection_39(vec3 origin, vec3 direction,
        float height_bound, float max_distance, float samples, float normal_step) {
    float travel = max(max_distance,0.001);
    MakerGridHit miss = MakerGridHit(vec3(0),vec2(0),vec3(0,0,1),travel,0.0);
    float direction_length = length(direction);
    if (direction_length < 1e-7) return miss;
    vec3 ray = direction/direction_length;
    float bound = max(height_bound,0.001);
    float near_t = 0.0;
    float far_t = travel;
    if (abs(ray.z) < 1e-7) {
        if (abs(origin.z) > bound) return miss;
    } else {
        vec2 slab = (vec2(-bound,bound)-origin.z)/ray.z;
        near_t = max(0.0,min(slab.x,slab.y));
        far_t = min(travel,max(slab.x,slab.y));
        if (far_t < near_t) return miss;
    }

    int count = int(clamp(floor(clamp(samples,8.0,32.0)+0.5),8.0,32.0));
    float lo = near_t;
    float hi = near_t;
    float a = maker_grid_height_residual_39(origin+ray*lo);
    bool found = abs(a) < 1e-5;
    for (int i=1; i<=32; ++i) {
        if (i>count || found) break;
        hi = mix(near_t,far_t,float(i)/float(count));
        float b = maker_grid_height_residual_39(origin+ray*hi);
        if (abs(b) < 1e-5) {
            lo = hi;
            found = true;
        } else if ((a < 0.0) != (b < 0.0)) {
            found = true;
        } else {
            lo = hi;
            a = b;
        }
    }
    if (!found) return miss;

    for (int i=0; i<6; ++i) {
        if (hi <= lo) break;
        float mid = 0.5*(lo+hi);
        float b = maker_grid_height_residual_39(origin+ray*mid);
        if ((a < 0.0) == (b < 0.0)) {
            lo = mid;
            a = b;
        } else {
            hi = mid;
        }
    }
    float distance = 0.5*(lo+hi);
    vec3 point = origin+ray*distance;
    float dx = max(normal_step,0.0001);
    vec2 x = vec2(dx,0), y = vec2(0,dx);
    float gx = maker_grid_sample_39(point.xy+x)-maker_grid_sample_39(point.xy-x);
    float gy = maker_grid_sample_39(point.xy+y)-maker_grid_sample_39(point.xy-y);
    return MakerGridHit(point,point.xy,normalize(vec3(-gx,-gy,2.0*dx)),distance,1.0);
}


bool maker_grid_clip_39(float origin,float direction,float bound,inout float lo,inout float hi) {
    if (abs(direction)<1e-7) return abs(origin)<=bound;
    vec2 ends=(vec2(-bound,bound)-origin)/direction;
    lo=max(lo,min(ends.x,ends.y));
    hi=min(hi,max(ends.x,ends.y));
    return hi>=lo;
}

// Local-to-world, with X applied first, then Y and Z.
mat3 maker_grid_rotation_39(vec3 rate) {
    vec3 angle=radians(mod(rate*u_time,360.0));
    vec3 c=cos(angle), s=sin(angle);
    return mat3(
        vec3(c.z*c.y,s.z*c.y,-s.y),
        vec3(c.z*s.y*s.x-s.z*c.x,s.z*s.y*s.x+c.z*c.x,c.y*s.x),
        vec3(c.z*s.y*c.x+s.z*s.x,s.z*s.y*c.x-c.z*s.x,c.y*c.x));
}

// Two-sided ray/triangle test returning barycentric coordinates and travel.
vec3 maker_grid_triangle_39(vec3 origin,vec3 ray,vec3 a,vec3 b,vec3 c) {
    vec3 ab=b-a, ac=c-a;
    vec3 h=cross(ray,ac);
    float determinant=dot(ab,h);
    if (abs(determinant)<1e-10) return vec3(-1.0);
    vec3 fromA=origin-a;
    vec3 q=cross(fromA,ab);
    vec3 hit=vec3(dot(fromA,h),dot(ray,q),dot(ac,q))/determinant;
    if (hit.x<-1e-6 || hit.y<-1e-6 || hit.x+hit.y>1.0+1e-6 || hit.z<0.0) return vec3(-1.0);
    return hit;
}

vec3 maker_grid_mobius_offset_39(float angle,float phase) {
    float twist=0.5*angle+phase;
    return vec3(cos(angle)*cos(twist),sin(angle)*cos(twist),sin(twist));
}

MakerGridHit maker_grid_mobius_39(vec3 origin,vec3 ray,float width) {
    MakerGridHit result=MakerGridHit(vec3(0),vec2(0),vec3(0,0,1),20.0,0.0);
    float radius=0.74*width;
    float halfBand=width*(0.19+0.13*clamp(u_n39_strength,0.0,1.5));
    float closest=max(0.0,-dot(origin,ray));
    vec3 fromCenter=origin+closest*ray;
    if (dot(fromCenter,fromCenter)>(radius+halfBand)*(radius+halfBand)) return result;

    const float tau=6.28318530718;
    const int segments=48;
    float phase=mod(u_time*u_n39_wave_speed,tau);
    vec3 center=vec3(radius,0,0);
    vec3 across=halfBand*maker_grid_mobius_offset_39(0.0,phase);
    vec3 a=center-across,b=center+across;
    vec2 uv=vec2(0.0);
    for(int i=0;i<segments;++i) {
        float angle=tau*float(i+1)/float(segments);
        center=radius*vec3(cos(angle),sin(angle),0.0);
        across=halfBand*maker_grid_mobius_offset_39(angle,phase);
        vec3 c=center-across,d=center+across;
        vec3 hit=maker_grid_triangle_39(origin,ray,a,b,c);
        if(hit.z>=0.0 && hit.z<result.distance) {
            result.distance=hit.z;
            uv=vec2((float(i)+hit.y)/float(segments),hit.x);
            result.mask=1.0;
        }
        hit=maker_grid_triangle_39(origin,ray,b,d,c);
        if(hit.z>=0.0 && hit.z<result.distance) {
            result.distance=hit.z;
            uv=vec2((float(i)+hit.x+hit.y)/float(segments),1.0-hit.y);
            result.mask=1.0;
        }
        a=c;b=d;
    }
    if(result.mask<0.5) return result;
    float angle=tau*uv.x, twist=0.5*angle+phase;
    float acrossDistance=(2.0*uv.y-1.0)*halfBand;
    vec3 e=vec3(cos(angle),sin(angle),0.0);
    vec3 tangent=vec3(-e.y,e.x,0.0);
    vec3 acrossDirection=maker_grid_mobius_offset_39(angle,phase);
    vec3 along=(radius+acrossDistance*cos(twist))*tangent
              +0.5*acrossDistance*vec3(-e.xy*sin(twist),cos(twist));
    vec3 normal=normalize(cross(along,acrossDirection));
    result.normal=dot(normal,ray)>0.0?-normal:normal;
    result.hit_position=origin+ray*result.distance;
    result.surface_xy=width*(2.0*clamp(uv,0.0,1.0)-1.0);
    return result;
}

MakerGridResult maker_grid_render_39(vec3 origin,vec3 direction) {
    MakerGridResult miss=MakerGridResult(vec3(0),0.0,vec3(0,0,1),vec2(0),vec3(0),0.0);
    float magnitude=length(direction);
    if (magnitude<1e-7) return miss;
    vec3 ray=direction/magnitude;
    vec3 rate=vec3(u_n39_rotation_rate_x,u_n39_rotation_rate_y,u_n39_rotation_rate_z);
    bool rotates=any(notEqual(rate,vec3(0.0)));
    mat3 rotation=mat3(1.0);
    if (rotates) {
        rotation=maker_grid_rotation_39(rate);
        // Rotate the ray into the grid's local coordinates without transpose(),
        // keeping the same shader compatible with GLSL ES 1.00.
        origin=vec3(dot(rotation[0],origin),dot(rotation[1],origin),dot(rotation[2],origin));
        ray=vec3(dot(rotation[0],ray),dot(rotation[1],ray),dot(rotation[2],ray));
    }
    float width=u_n39_half_width;
    MakerGridHit hit;
    if (!false && u_n39_deformation>=6.5) {
        hit=maker_grid_mobius_39(origin,ray,width);
    } else {
        float lo=0.0, hi=20.0;
        if (!maker_grid_clip_39(origin.x,ray.x,width,lo,hi)) return miss;
        if (!maker_grid_clip_39(origin.y,ray.y,width,lo,hi)) return miss;
        hit=maker_grid_height_intersection_39(origin+ray*lo,ray,
            u_n39_strength+0.001,hi-lo,32.0,0.005);
    }
    if (hit.mask<0.5 || any(greaterThan(abs(hit.surface_xy),vec2(width+0.0001)))) return miss;
    vec2 uv=clamp(hit.surface_xy/width*0.5+0.5,0.0,1.0);
    float cells=floor(u_n39_grid_density+0.5);
    vec2 lattice=uv*cells;
    vec2 distanceToLine=abs(fract(lattice+0.5)-0.5);
    float edgeDistance=min(distanceToLine.x,distanceToLine.y);
    float aa=clamp(cells/max(u_resolution.y,1.0)*0.6,0.008,0.20);
    float ink=1.0-smoothstep(max(0.0,u_n39_line_width-aa),u_n39_line_width+aa,edgeDistance);
    if (rotates) {
        hit.normal=rotation*hit.normal;
        hit.hit_position=rotation*hit.hit_position;
    }
    float diffuse=0.25+0.75*max(0.0,dot(hit.normal,normalize(vec3(-0.4,-0.5,1.0))));
    vec3 color=mix(u_n39_surface_color*diffuse,u_n39_line_color,ink);
    return MakerGridResult(color,ink,hit.normal,uv,hit.hit_position,1.0);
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
  vec2 v61_p1=maker_archimedean_tiling_coordinates_2d(vec2(0.0),vec2(0.0),u_n61_tile_size,u_n61_family).tile_center;
  vec3 v135_p5=maker_suite_dislocated_polygon_stack_field_3d_eval(vec3(maker_uv,0.0),vec3(0.0),u_time,vec3(0.0),u_n135_sides,u_n135_layers,u_n135_radius,u_n135_scale_ratio,u_n135_offset_x,u_n135_offset_y,u_n135_offset_z,u_n135_offset_decay,u_n135_mode,u_n135_phase_step,u_n135_offset_spin,u_n135_angle_x,u_n135_angle_y,u_n135_angle_z,u_n135_angle_step_x,u_n135_angle_step_y,u_n135_angle_step_z,u_n135_spin_x,u_n135_spin_y,u_n135_spin_z,u_n135_connect,u_n135_tube_radius,u_n135_proximity_width,u_n135_fade).layer_center;
  vec3 v181_p0=maker_ssp(v61_p1,vec3(0.0,-1.0,0.0),v135_p5,u_n181_radius,u_n181_axis,u_n181_pole,u_n181_plane_scale,u_n181_floor,u_n181_cap).sphere;
  MakerGridResult maker_grid_result_39=maker_grid_render_39(v181_p0,normalize(vec3(maker_uv.x,1.0+0.65*maker_uv.y,-0.82+0.76*maker_uv.y)));
  vec3 v39_p0=maker_grid_result_39.color;
  float v39_p1=maker_grid_result_39.grid_mask;
  vec3 v39_p2=maker_grid_result_39.normal;
  vec2 v39_p3=maker_grid_result_39.uv;
  vec3 v39_p4=maker_grid_result_39.position;
  float v39_p5=maker_grid_result_39.mask;
  vec3 v123_p0=maker_pursuit_color_accum(v39_p3,vec2(0.0),u_time * 0.18,0.18,u_n123_radius,u_n123_sides,u_n123_layers,u_n123_width,u_n123_softness,u_n123_hue,u_n123_hue_step,u_n123_fade,u_n123_glow).rgb;
  fragColor=vec4(clamp(v123_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
