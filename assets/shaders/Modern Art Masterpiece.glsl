#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Look-at Camera Direction — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Generalized Enneper Surface Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Geodesic Surface Wave Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polar Coordinate Mapping 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Tangent and Normal Envelope Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":77,"module_id":"screenshaver.camera.look_at_camera_direction","name":"Look-at Camera Direction"},{"id":96,"module_id":"screenshaver.geometry.generalized_enneper_surface_field_3d","name":"Generalized Enneper Surface Field 3D"},{"id":118,"module_id":"screenshaver.dynamics.geodesic_surface_wave_field_3d","name":"Geodesic Surface Wave Field 3D"},{"id":160,"module_id":"screenshaver.coordinates.polar_coordinate_mapping_2d","name":"Polar Coordinate Mapping 2D"},{"id":186,"module_id":"screenshaver.geometry.tangent_normal_envelope_accumulation_2d","name":"Tangent and Normal Envelope Accumulation 2D"}],"connections":[{"from":{"node":77,"id":"eye_position","name":"Eye Position","ty":"vec3"},"to":{"node":118,"id":"position","name":"Position","ty":"vec3"}},{"from":{"node":96,"id":"uv","name":"Surface Coordinates","ty":"vec2"},"to":{"node":186,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":118,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":160,"id":"polar","name":"Polar Coordinates","ty":"vec2"},"to":{"node":96,"id":"view_position","name":"View Position","ty":"vec2"}},{"from":{"node":160,"id":"wrapped_sample_position","name":"Wrapped 3D Sample Position","ty":"vec3"},"to":{"node":77,"id":"eye","name":"Eye","ty":"vec3"}},{"from":{"node":186,"id":"closest","name":"Closest Point","ty":"vec2"},"to":{"node":118,"id":"view_position","name":"View Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n77_fov = 6e1;
const float u_n77_aspect = 1.7777778e0;
const float u_n96_order = 2e0;
const float u_n96_size = 7.5e-1;
const float u_n96_extent = 1.22e0;
const float u_n96_thickness = 1.2e-2;
const float u_n96_height_scale = 1e0;
const float u_n96_rim = 1.2e-2;
const float u_n96_radial = 1e1;
const float u_n96_angular = 3e1;
const float u_n96_grid_width = 5.2e-2;
const float u_n96_grid_strength = 7e-1;
const float u_n96_quality = 9.6e1;
const float u_n96_angle_x = 3.3e1;
const float u_n96_angle_y = 0e0;
const float u_n96_angle_z = 1.8e1;
const float u_n96_rpm_x = 0e0;
const float u_n96_rpm_y = 2e0;
const float u_n96_rpm_z = 1e0;
const vec3 u_n96_front = vec3(7.243041e-1,5.330443e-1,2.8573096e-1);
const vec3 u_n96_back = vec3(9.13279e-1,3.7240842e-1,2.1452537e-1);
const vec3 u_n96_grid = vec3(2.8527647e-1,9.078299e-1,1.4509887e-1);
const vec3 u_n96_rim_color = vec3(1.2764849e-1,8.165604e-1,5.022767e-1);
const vec3 u_n96_bg = vec3(5.5032206e-1,5.81081e-1,8.006222e-1);
const float u_n118_mode = 0e0;
const float u_n118_radius = 1e0;
const float u_n118_amplitude = 4.5e-2;
const float u_n118_frequency = 1.3e1;
const float u_n118_speed = 2.4e1;
const float u_n118_damping = 2.8e-1;
const float u_n118_interval = 2e0;
const float u_n118_width = 1.3e1;
const float u_n118_count = 2e0;
const float u_n118_lon1 = -1.05e2;
const float u_n118_lat1 = 2.8e1;
const float u_n118_phase1 = 0e0;
const float u_n118_lon2 = -4.8e1;
const float u_n118_lat2 = -1.8e1;
const float u_n118_phase2 = 7.5e1;
const float u_n118_lon3 = 1.75e2;
const float u_n118_lat3 = 1.2e1;
const float u_n118_phase3 = 1.5e2;
const float u_n118_lon4 = 4.2e1;
const float u_n118_lat4 = -4.5e1;
const float u_n118_phase4 = 2.3e2;
const float u_n118_angle_x = 0e0;
const float u_n118_angle_y = 0e0;
const float u_n118_angle_z = 0e0;
const float u_n118_rpm_x = 0e0;
const float u_n118_rpm_y = 2e0;
const float u_n118_rpm_z = 0e0;
const float u_n118_glow = 9e-1;
const vec3 u_n118_base = vec3(2.530483e-1,9.15989e-2,5.366403e-1);
const vec3 u_n118_trough = vec3(2.0220387e-1,7.582762e-1,1.790281e-1);
const vec3 u_n118_crest_color = vec3(7.793963e-2,4.1595936e-1,3.363946e-1);
const vec3 u_n118_bg = vec3(5.8808136e-1,6.113816e-1,1.9456309e-1);
const float u_n160_center_x = 0e0;
const float u_n160_center_y = 0e0;
const float u_n160_radial_scale = 1e0;
const float u_n160_angular_scale = 1e0;
const float u_n160_radial_speed = 0e0;
const float u_n160_angular_speed = 0e0;
const float u_n160_angular_offset = 0e0;
const float u_n160_radial_mapping = 0e0;
const float u_n160_radius_floor = 1e-2;
const float u_n160_radial_exponent = 1e0;
const float u_n160_angular_mapping = 0e0;
const float u_n160_center_fade = 1e-1;
const float u_n186_family = 0e0;
const float u_n186_mode = 0e0;
const float u_n186_extent = 0e0;
const float u_n186_count = 4.8e1;
const float u_n186_radius = 2.5e-1;
const float u_n186_aspect = 7.5e-1;
const float u_n186_lobes = 5e0;
const float u_n186_strength = 2.5e-1;
const float u_n186_frequency_x = 2e0;
const float u_n186_frequency_y = 3e0;
const float u_n186_segment_length = 5e-1;
const float u_n186_length_variation = 1.5e-1;
const float u_n186_angle = 0e0;
const float u_n186_spin = 6e0;
const float u_n186_orientation_offset = 0e0;
const float u_n186_sampling_speed = 1.2e1;
const float u_n186_half_width = 3.5e-3;
const float u_n186_softness = 2e-3;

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
vec3 maker_look_at_camera_direction(vec3 eye,vec3 target,vec3 up,vec2 uv,float fov,float aspect){
 vec3 forward=target-eye;
 if(dot(forward,forward)<1e-10)forward=vec3(0.0,0.0,-1.0);
 forward=normalize(forward);
 vec3 upDir=dot(up,up)>1e-10?normalize(up):vec3(0.0,1.0,0.0);
 if(abs(dot(forward,upDir))>0.999)upDir=abs(forward.y)<0.9?vec3(0.0,1.0,0.0):vec3(1.0,0.0,0.0);
 vec3 right=normalize(cross(forward,upDir));
 vec3 cameraUp=cross(right,forward);
 float lens=tan(radians(clamp(fov,5.0,150.0))*0.5);
 vec2 screen=(uv*2.0-1.0)*vec2(clamp(aspect,0.25,4.0),1.0)*lens;
 return normalize(forward+right*screen.x+cameraUp*screen.y);
}
// Independent generalized Enneper evaluation from polynomial Weierstrass data.
struct MakerEnneperConfig {int order;float size;float extent;float stretch;float unit;float thickness;float rim;vec3 angle;float radial;float angular;float grid_width;float grid_strength;vec3 front;vec3 back;vec3 grid;vec3 edge;};
struct MakerEnneperSample {vec3 point;vec3 du;vec3 dv;};
struct MakerEnneperField {float distance;float boundary;vec3 normal;float grid_mask;float side;vec2 uv;vec3 surface_color;};
vec2 maker_genenn_cm(vec2 a,vec2 b){return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);}
vec2 maker_genenn_r2(vec2 p,float a){float c=cos(a),s=sin(a);return vec2(c*p.x-s*p.y,s*p.x+c*p.y);}
vec3 maker_genenn_rot(vec3 p,vec3 a){p.yz=maker_genenn_r2(p.yz,a.x);p.xz=maker_genenn_r2(p.xz,-a.y);p.xy=maker_genenn_r2(p.xy,a.z);return p;}
vec3 maker_genenn_inv(vec3 p,vec3 a){p.xy=maker_genenn_r2(p.xy,-a.z);p.xz=maker_genenn_r2(p.xz,a.y);p.yz=maker_genenn_r2(p.yz,-a.x);return p;}
MakerEnneperConfig maker_genenn_config(float time,float order,float size,float extent,float stretch,float thickness,float rim,float radial,float angular,float grid_width,float grid_strength,vec3 angle,vec3 rpm,vec3 front,vec3 back,vec3 grid,vec3 edge){
 int m=int(clamp(floor(order+0.5),1.0,4.0));float r=clamp(extent,.6,1.6),h=clamp(stretch,.35,1.8);float n=float(2*m+1);
 float reach=r+pow(r,n)/n;
 float scale=max(size,.15)/max(reach*max(1.0,h),.001);
 return MakerEnneperConfig(m,size,r,h,scale,thickness*size,rim*size,radians(mod(angle+6.0*rpm*time,360.0)),radial,angular,grid_width,grid_strength,front,back,grid,edge);
}
MakerEnneperSample maker_genenn_map(vec2 w,MakerEnneperConfig c){
 vec2 wm=vec2(1,0);for(int j=0;j<4;++j){if(j>=c.order)break;wm=maker_genenn_cm(wm,w);}
 vec2 w2m=maker_genenn_cm(wm,wm),high=maker_genenn_cm(w2m,w),mid=maker_genenn_cm(wm,w);
 vec2 xy=w-vec2(high.x,-high.y)/float(2*c.order+1);
 vec3 p=vec3(xy,2.0*mid.x/float(c.order+1)*c.stretch)*c.unit;
 vec3 du=vec3(1.0-w2m.x,w2m.y,2.0*wm.x*c.stretch)*c.unit;
 vec3 dv=vec3(w2m.y,1.0+w2m.x,-2.0*wm.y*c.stretch)*c.unit;
 return MakerEnneperSample(p,du,dv);
}
vec2 maker_genenn_disk(vec2 w,float r){return w*min(1.0,r/max(length(w),1e-8));}
vec2 maker_genenn_refine(vec3 p,vec2 w,MakerEnneperConfig c){
 for(int k=0;k<5;++k){
    MakerEnneperSample s=maker_genenn_map(w,c);vec3 d=p-s.point;
    float a=dot(s.du,s.du)+1e-10,b=dot(s.du,s.dv),e=dot(s.dv,s.dv)+1e-10;
    vec2 g=vec2(dot(d,s.du),dot(d,s.dv));vec2 stepw=vec2(e*g.x-b*g.y,a*g.y-b*g.x)/max(a*e-b*b,1e-16);
    stepw*=min(1.0,.28*c.extent/max(length(stepw),1e-8));
    vec2 q=maker_genenn_disk(w+stepw,c.extent);
    vec3 delta=p-maker_genenn_map(q,c).point;
    if(dot(delta,delta)>dot(d,d))q=maker_genenn_disk(w+.25*stepw,c.extent);
    delta=p-maker_genenn_map(q,c).point;
    if(dot(delta,delta)<dot(d,d))w=q;
 }
 return w;
}
vec2 maker_genenn_rim(vec3 p,vec2 w,MakerEnneperConfig c){
 float a=dot(w,w)>1e-12?atan(w.y,w.x):0.0;
 for(int j=0;j<5;++j){
    w=c.extent*vec2(cos(a),sin(a));MakerEnneperSample s=maker_genenn_map(w,c);vec3 d=p-s.point;
    vec3 tangent=-w.y*s.du+w.x*s.dv;
    float stepAngle=clamp(dot(d,tangent)/max(dot(tangent,tangent),1e-12),-.35,.35);
    vec2 q=c.extent*vec2(cos(a+stepAngle),sin(a+stepAngle));
    vec3 err=p-maker_genenn_map(q,c).point;
    if(dot(err,err)<dot(d,d))a+=stepAngle;else a+=.2*stepAngle;
 }
 return c.extent*vec2(cos(a),sin(a));
}
float maker_genenn_grid(vec2 w,MakerEnneperConfig c){
 float r=length(w)/c.extent;float angle=dot(w,w)>1e-12?atan(w.y,w.x):0.0;
 float vr=r*floor(c.radial+0.5),va=angle*floor(c.angular+0.5)/6.28318530718;
 float dr=abs(fract(vr+0.5)-0.5),da=abs(fract(va+0.5)-0.5);
 float aa=.018;float radial=1.0-smoothstep(c.grid_width,c.grid_width+aa,dr);
 float angular=(1.0-smoothstep(c.grid_width,c.grid_width+aa,da))*smoothstep(.025,.08,r);
 return max(radial,angular);
}
MakerEnneperField maker_genenn_local(vec3 p,MakerEnneperConfig c){
 // Every parameter circle obeys a radial ellipsoid identity. Invert the
 // monotone radius equation, then test the finitely many height branches.
 vec3 v=p/c.unit;v.z/=c.stretch;
 float k=float(c.order+1),n=float(2*c.order+1);
 float rho=sqrt(dot(v.xy,v.xy)+(k*k/n)*v.z*v.z);
 float lo=0.0,hi=c.extent;
 for(int j=0;j<14;++j){float r=.5*(lo+hi);if(r+pow(r,n)/n<rho)lo=r;else hi=r;}
 float r=.5*(lo+hi);
 float theta=acos(clamp(v.z*k/max(2.0*pow(max(r,1e-6),k),1e-12),-1.0,1.0));
 float best=1e30,nearRim=1e30;vec2 w=vec2(0),edgew=vec2(c.extent,0);
 for(int j=0;j<10;++j){
   if(j>=2*(c.order+1))break;
   float branch=floor(float(j)*.5),sgn=mod(float(j),2.0)<.5?1.0:-1.0;
   float a=(6.28318530718*branch+sgn*theta)/k;
   vec2 direction=vec2(cos(a),sin(a)),candidate=r*direction,edge=c.extent*direction;
   vec3 d=p-maker_genenn_map(candidate,c).point;float e=dot(d,d);
   if(e<best){best=e;w=candidate;}
   if(c.rim>0.0){d=p-maker_genenn_map(edge,c).point;e=dot(d,d);if(e<nearRim){nearRim=e;edgew=edge;}}
 }
 w=maker_genenn_refine(p,w,c);
 MakerEnneperSample s=maker_genenn_map(w,c);vec3 delta=p-s.point;
 vec3 normal=normalize(cross(s.du,s.dv));
 float side=step(0.0,dot(delta,normal)),dist=length(delta)-c.thickness;
 // Refine the boundary independently; samples use the selected height branches.
 if(c.rim<=0.0){float a=dot(w,w)>1e-12?atan(w.y,w.x):0.0;edgew=c.extent*vec2(cos(a),sin(a));}
 edgew=maker_genenn_rim(p,edgew,c);
 vec3 ed=p-maker_genenn_map(edgew,c).point;float boundary=length(ed);
 float g=maker_genenn_grid(w,c);
 vec3 rgb=mix(mix(c.back,c.front,side),c.grid,g*c.grid_strength);
 if(c.rim>0.0&&boundary-c.rim<dist){dist=boundary-c.rim;normal=length(ed)>1e-8?normalize(ed):normal;rgb=c.edge;}
 return MakerEnneperField(dist,boundary,normal,g,side,w/c.extent,rgb);
}
MakerEnneperField maker_genenn_field(vec3 p,vec3 anchor,MakerEnneperConfig c){
 MakerEnneperField f=maker_genenn_local(maker_genenn_inv(p-anchor,c.angle),c);
 f.normal=maker_genenn_rot(f.normal,c.angle);return f;
}
vec3 maker_genenn_render(vec2 uv,vec3 anchor,MakerEnneperConfig c,float steps,vec3 bg,float resolution){
 // Camera is object-centered and orthographic; field anchor is retained for
 // spatial composition, while direct rendering frames the object itself.
 vec3 ray=vec3(0,0,-1),origin=vec3(uv*c.size*2.38,2.0*c.size);
 vec3 o=maker_genenn_inv(origin,c.angle),d=maker_genenn_inv(ray,c.angle);
 float bound=c.size*1.12+max(c.rim,c.thickness);
 float b=dot(o,d),disc=b*b-dot(o,o)+bound*bound;
 if(disc<0.0)return bg;
 float t=max(0.0,-b-sqrt(disc)),end=-b+sqrt(disc);
 float eps=max(c.size*.0015,c.size*1.15/max(resolution,1.0));
 for(int j=0;j<128;++j){
    if(float(j)>=steps||t>end)break;
    MakerEnneperField f=maker_genenn_local(o+t*d,c);
    if(f.distance<eps){
       vec3 n=maker_genenn_rot(f.normal,c.angle);if(dot(n,ray)>0.0)n=-n;
       vec3 l=normalize(vec3(-.5,.7,.8));float nd=max(dot(n,l),0.0);
       float spec=pow(max(dot(n,normalize(l-ray)),0.0),44.0);
       vec3 rgb=f.surface_color*(.27+.73*nd)+.28*spec;
       return clamp(rgb,0.0,1.0);
    }
    t+=clamp(f.distance*.57,eps*.5,c.size*.075);
 }
 return bg;
}

// Original analytic superposition of great-circle waves on a sphere.
// The radial residual is zero on the displaced surface; it is not an exact SDF.
const float GSW_PI=3.141592653589793;
const float GSW_TAU=6.283185307179586;
struct MakerGSWConfig {
    float radius; float amplitude; float frequency; float speed;
    float damping; float interval; float width; float time;
    int count; int mode;
    vec3 angles;
    vec3 e1; vec3 e2; vec3 e3; vec3 e4;
    vec4 phase;
};
vec3 maker_gsw_emitter(float lon,float lat){
    lon*=GSW_PI/180.0; lat*=GSW_PI/180.0;
    return vec3(cos(lat)*cos(lon),sin(lat),cos(lat)*sin(lon));
}
MakerGSWConfig maker_gsw_config(float tm,float radius,float amp,float freq,float sp,float damp,float interval,float width,float count,float mode,vec3 degrees,vec3 rpm,vec4 longitude,vec4 latitude,vec4 phase){
    MakerGSWConfig c;
    c.radius=max(radius,0.1);c.amplitude=clamp(amp,0.0,0.2)*c.radius;
    c.frequency=clamp(freq,1.0,18.0);c.speed=sp*GSW_PI/180.0;
    c.damping=max(damp,0.0);c.interval=max(interval,0.25);c.width=clamp(width,4.0,45.0)*GSW_PI/180.0;
    c.time=tm;c.count=int(clamp(floor(count+0.5),1.0,4.0));
    c.mode=int(clamp(floor(mode+0.5),0.0,2.0));
    c.angles=degrees*(GSW_PI/180.0)+GSW_TAU*fract(tm*rpm/60.0);
    c.e1=maker_gsw_emitter(longitude.x,latitude.x);c.e2=maker_gsw_emitter(longitude.y,latitude.y);
    c.e3=maker_gsw_emitter(longitude.z,latitude.z);c.e4=maker_gsw_emitter(longitude.w,latitude.w);
    c.phase=phase/360.0;
    return c;
}
vec2 maker_gsw_rot(vec2 p,float a){float s=sin(a),c=cos(a);return vec2(c*p.x-s*p.y,s*p.x+c*p.y);}
vec3 maker_gsw_local(vec3 p,vec3 a){
    p.xy=maker_gsw_rot(p.xy,-a.z);
    p.zx=maker_gsw_rot(p.zx,-a.y);
    p.yz=maker_gsw_rot(p.yz,-a.x);
    return p;
}
struct MakerGSWSample {float displacement;float intensity;float crest;float interference;float nearest;};
MakerGSWSample maker_gsw_sample(vec3 p,MakerGSWConfig c){
    float len=length(p);
    vec3 d=maker_gsw_local(len>0.00001?p/len:vec3(0.0,1.0,0.0),c.angles);
    float sum=0.0,energy=0.0,nearest=GSW_PI;
    for(int i=0;i<4;++i){
        if(i>=c.count)break;
        vec3 e=c.e1;float phase=c.phase.x;
        if(i==1){e=c.e2;phase=c.phase.y;}
        if(i==2){e=c.e3;phase=c.phase.z;}
        if(i==3){e=c.e4;phase=c.phase.w;}
        float theta=acos(clamp(dot(d,e),-1.0,1.0));
        nearest=min(nearest,theta);
        // Taper the source and antipode to avoid singular radial gradients.
        float envelope=exp(-c.damping*theta)*smoothstep(0.0,0.12,theta)*smoothstep(0.0,0.12,GSW_PI-theta);
        float offset=theta-c.time*c.speed;
        float w=sin(c.frequency*offset+GSW_TAU*phase);
        if(c.mode==1){
            float spacing=max(abs(c.speed)*c.interval,0.30);
            float gap=abs(fract(offset/spacing+phase+0.5)-0.5)*spacing;
            float band=min(c.width,0.48*spacing);
            envelope*=1.0-smoothstep(0.0,band,gap);
        }else if(c.mode==2){
            float age=fract(c.time*c.speed/GSW_PI+phase);
            float front=age*GSW_PI;
            float delta=theta-front;
            envelope*=smoothstep(0.0,0.12,age)*(1.0-smoothstep(0.88,1.0,age));
            envelope*=1.0-smoothstep(0.0,c.width,abs(delta));
            w=cos(c.frequency*delta);
        }
        float v=w*envelope;sum+=v;energy+=v*v;
    }
    float inv=1.0/float(c.count);
    MakerGSWSample s;
    s.interference=clamp(sum*inv,-1.0,1.0);
    s.displacement=c.amplitude*s.interference;
    s.intensity=clamp(energy*inv,0.0,1.0);
    s.crest=smoothstep(0.06,0.36,s.interference);
    s.nearest=nearest*180.0/GSW_PI;
    return s;
}
float maker_gsw_residual(vec3 p,MakerGSWConfig c){
    return length(p)-c.radius-maker_gsw_sample(p,c).displacement;
}
float maker_gsw_distance(vec3 p,MakerGSWConfig c){
    // Slope bound inside the enclosing annulus. Outside it the enclosing
    // spheres provide a useful conservative advance. Preserve the zero set.
    float len=length(p);
    if(c.amplitude<0.000001)return len-c.radius;
    float outer=len-c.radius-c.amplitude;
    float inner=len-c.radius+c.amplitude;
    float slope=c.frequency+c.damping+25.0;
    if(c.mode==1)slope+=1.5/min(c.width,0.48*max(abs(c.speed)*c.interval,0.30));
    if(c.mode==2)slope+=1.5/c.width;
    float bound=1.0+c.amplitude*slope/max(c.radius-c.amplitude,0.001);
    float f=maker_gsw_residual(p,c)/bound;
    return f>=0.0?max(f,outer):min(f,inner);
}
vec3 maker_gsw_surface_color(MakerGSWSample s,vec3 base,vec3 trough,vec3 crest){
    vec3 dark=mix(base,trough,smoothstep(0.02,0.37,-s.interference));
    return mix(dark,crest,s.crest);
}
vec3 maker_gsw_render(vec2 uv,MakerGSWConfig c,vec3 base,vec3 trough,vec3 crest,vec3 bg,float glow){
    // Orthographic front view; bounded ray interval and first-root refinement.
    vec3 ro=vec3(uv*2.65*c.radius,-3.0*c.radius);
    vec3 rd=vec3(0.0,0.0,1.0);
    float outer=c.radius+c.amplitude+0.002*c.radius;
    float disc=outer*outer-dot(ro.xy,ro.xy);
    vec3 background=bg*(0.65+0.35*exp(-1.8*dot(uv,uv)));
    if(disc<=0.0)return background;
    float halfspan=sqrt(max(disc,0.0));
    float lo=-ro.z-halfspan,hi=-ro.z+halfspan;
    float last=lo;
    float best=1e9;bool hit=false;
    float a=lo,b=lo;
    // A fixed bracket search avoids visibility instability from an overestimated SDF.
    for(int i=0;i<112;++i){
        float t=mix(lo,hi,float(i+1)/112.0);
        float f=maker_gsw_residual(ro+rd*t,c);
        best=min(best,abs(f));
        if(f<=0.0){a=last;b=t;hit=true;break;}
        last=t;
    }
    if(!hit)return background+crest*(0.08*glow*exp(-best/max(0.022*c.radius,0.0001)));
    for(int i=0;i<9;++i){
        float mid=0.5*(a+b);
        if(maker_gsw_residual(ro+rd*mid,c)>0.0)a=mid;else b=mid;
    }
    vec3 p=ro+rd*(0.5*(a+b));
    MakerGSWSample s=maker_gsw_sample(p,c);
    float h=0.0015*c.radius;
    vec3 x=vec3(h,0.0,0.0),y=vec3(0.0,h,0.0),z=vec3(0.0,0.0,h);
    vec3 n=normalize(vec3(maker_gsw_residual(p+x,c)-maker_gsw_residual(p-x,c),maker_gsw_residual(p+y,c)-maker_gsw_residual(p-y,c),maker_gsw_residual(p+z,c)-maker_gsw_residual(p-z,c)));
    vec3 light=normalize(vec3(-0.55,0.8,-1.0));
    float lambert=max(dot(light,n),0.0);
    float rim=pow(1.0-clamp(dot(n,-rd),0.0,1.0),2.5);
    float gloss=pow(max(dot(n,normalize(light-rd)),0.0),32.0);
    vec3 color=maker_gsw_surface_color(s,base,trough,crest)*(0.43+0.57*lambert);
    color+=crest*(0.23*rim+glow*(0.27*s.crest+0.12*sqrt(s.intensity)))+vec3(0.1)*gloss;
    return clamp(color,0.0,1.0);
}

float maker_linear_polar_angle(vec2 v){
 if(dot(v,v)<1e-16)return 0.0;
 if(v.x==0.0)return sign(v.y)*1.5707963267948966;
 return atan(v.y,v.x);
}
vec2 maker_linear_polar_direction(vec2 v){float r=length(v);return r<1e-8?vec2(1.0,0.0):v/r;}
vec2 maker_linear_polar_map(vec2 v,float t,float rs,float ascale,float rv,float av,float offset){
 return vec2(rs*length(v)-rv*t,ascale*maker_linear_polar_angle(v)-av*t+radians(offset));
}
vec2 maker_extended_polar_map(vec2 v,float t,float rs,float ascale,float rv,float av,float offset,float rm,float eps,float exponent,float am){
 if(rm<0.5 && am<0.5)return maker_linear_polar_map(v,t,rs,ascale,rv,av,offset);
 float r=length(v), a=maker_linear_polar_angle(v);
 if(rm>=0.5 && rm<1.5)r=1.0/max(r,max(eps,0.0001));
 else if(rm>=1.5 && rm<2.5)r=log(1.0+r);
 else if(rm>=2.5)r=pow(r,max(exponent,0.1));
 if(am>=0.5)a=mod(a+1.5707963267948966,3.141592653589793)-1.5707963267948966;
 return vec2(rs*r-rv*t,ascale*a-av*t+radians(offset));
}
vec3 maker_wrapped_polar_sample(vec2 v, float t, float radialScale, float radialSpeed,
    float angularSpeed, float angularOffset, float radialMapping, float radiusFloor,
    float exponent, float centerFade) {
    float r = length(v);
    float fade = smoothstep(0.0, max(centerFade, 0.0001), r);
    vec2 direction = v / max(r, 1e-8);
    float rotation = radians(angularOffset) - angularSpeed * t;
    float c = cos(rotation);
    float s = sin(rotation);
    vec2 ring = mat2(c, s, -s, c) * direction * fade;
    float z = maker_extended_polar_map(v, t, radialScale, 1.0, radialSpeed,
        0.0, 0.0, radialMapping, radiusFloor, exponent, 0.0).x;
    return vec3(ring, z);
}

vec2 maker_accum_tangent_normal_envelope_accumulation_2d_rot(vec2 v,float a){float c=cos(a),s=sin(a);return vec2(c*v.x-s*v.y,s*v.x+c*v.y);}
float maker_accum_tangent_normal_envelope_accumulation_2d_segment(vec2 p,vec2 a,vec2 b,out float t,out vec2 q){vec2 v=b-a;t=clamp(dot(p-a,v)/max(dot(v,v),1e-14),0.,1.);q=a+v*t;return length(p-q);}
bool maker_accum_tangent_normal_envelope_accumulation_2d_valid(vec2 p,vec2 anchor,float time){
#if __VERSION__ >= 130
 if(any(isnan(p))||any(isinf(p))||any(isnan(anchor))||any(isinf(anchor))||isnan(time)||isinf(time))return false;
#endif
 return all(lessThanEqual(abs(p),vec2(1e4)))&&all(lessThanEqual(abs(anchor),vec2(1e4)))&&abs(time)<=1e6;
}
float maker_accum_tangent_normal_envelope_accumulation_2d_stroke(float d,float w,float s){return 1.-smoothstep(w,w+max(s,.0001),d);}

struct maker_accum_tangent_normal_envelope_accumulation_2d_Result{float distance;float line_mask;float accumulated;float normalized;float sample_index;float progress;vec2 closest;vec2 direction;};
void maker_accum_tangent_normal_envelope_accumulation_2d_curve(float t,float family,float r,float aspect,float m,float strength,float fx,float fy,out vec2 p,out vec2 v){
 float c=cos(t),s=sin(t);
 if(family<.5){p=r*vec2(c,aspect*s);v=r*vec2(-s,aspect*c);}
 else if(family<1.5){float rr=r*(1.+strength*cos(m*t)),dr=-r*strength*m*sin(m*t);p=rr*vec2(c,aspect*s);v=vec2(c,aspect*s)*dr+rr*vec2(-s,aspect*c);}
 else{p=r*vec2(cos(fx*t),aspect*sin(fy*t));v=r*vec2(-fx*sin(fx*t),aspect*fy*cos(fy*t));}
}

maker_accum_tangent_normal_envelope_accumulation_2d_Result maker_accum_tangent_normal_envelope_accumulation_2d_eval(vec2 position, vec2 anchor, float time, float family, float mode, float extent, float count, float radius, float aspect, float lobes, float strength, float frequency_x, float frequency_y, float segment_length, float length_variation, float angle, float spin, float orientation_offset, float sampling_speed, float half_width, float softness){

 if(!maker_accum_tangent_normal_envelope_accumulation_2d_valid(position,anchor,time))return maker_accum_tangent_normal_envelope_accumulation_2d_Result(1e6,0.,0.,0.,-1.,0.,anchor,vec2(0.));
 int n=int(clamp(floor(count+.5),2.,96.));float a=radians(mod(angle+spin*time,360.)),phase=radians(mod(sampling_speed*time,360.));
 float best=1e6,total=0.,peak=0.,idx=-1.,tested=0.;vec2 bc=anchor,bd=vec2(0.);
 for(int i=0;i<96;i++){
  if(i>=n)break;
  float t=6.28318530718*float(i)/float(n)+phase;vec2 p,v;
  maker_accum_tangent_normal_envelope_accumulation_2d_curve(t,family,radius,aspect,floor(lobes+.5),strength,floor(frequency_x+.5),floor(frequency_y+.5),p,v);
  if(length(v)<1e-7)continue;
  p=anchor+maker_accum_tangent_normal_envelope_accumulation_2d_rot(p,a);v=maker_accum_tangent_normal_envelope_accumulation_2d_rot(normalize(v),a+radians(orientation_offset));
  float len=segment_length*(1.+length_variation*cos(3.*t+phase));
  for(int j=0;j<2;j++){
   if(mode<1.5&&j>0)break;
   vec2 dir=(mode>.5&&mode<1.5)||j==1?vec2(-v.y,v.x):v;
   vec2 x=p,y=p;
   if(extent<.5){x-=dir*.5*len;y+=dir*.5*len;}else if(extent<1.5)y+=dir*len;else x-=dir*len;
   float frac;vec2 q;float d=maker_accum_tangent_normal_envelope_accumulation_2d_segment(position,x,y,frac,q),m=maker_accum_tangent_normal_envelope_accumulation_2d_stroke(d,half_width,softness);
   total+=m;peak=max(peak,m);tested+=1.;
   if(d<best){best=d;idx=float(i);bc=q;bd=dir;}
  }
 }
 return maker_accum_tangent_normal_envelope_accumulation_2d_Result(best,peak,total,total/max(tested,1.),idx,max(idx,0.)/float(n-1),bc,bd);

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
  vec2 v160_p0=maker_extended_polar_map((maker_uv-vec2(u_n160_center_x,u_n160_center_y)),u_time,u_n160_radial_scale,u_n160_angular_scale,u_n160_radial_speed,u_n160_angular_speed,u_n160_angular_offset,u_n160_radial_mapping,u_n160_radius_floor,u_n160_radial_exponent,u_n160_angular_mapping);
  vec3 v160_p6=maker_wrapped_polar_sample((maker_uv-vec2(u_n160_center_x,u_n160_center_y)),u_time,u_n160_radial_scale,u_n160_radial_speed,u_n160_angular_speed,u_n160_angular_offset,u_n160_radial_mapping,u_n160_radius_floor,u_n160_radial_exponent,u_n160_center_fade);
  vec3 v77_p1=v160_p6;
  vec2 v96_p6=maker_genenn_field(vec3(maker_uv,0.0),vec3(0.0),maker_genenn_config(u_time,u_n96_order,u_n96_size,u_n96_extent,u_n96_height_scale,u_n96_thickness,u_n96_rim,u_n96_radial,u_n96_angular,u_n96_grid_width,u_n96_grid_strength,vec3(u_n96_angle_x,u_n96_angle_y,u_n96_angle_z),vec3(u_n96_rpm_x,u_n96_rpm_y,u_n96_rpm_z),u_n96_front,u_n96_back,u_n96_grid,u_n96_rim_color)).uv;
  vec2 v186_p6=maker_accum_tangent_normal_envelope_accumulation_2d_eval(v96_p6,vec2(0.0),u_time,u_n186_family,u_n186_mode,u_n186_extent,u_n186_count,u_n186_radius,u_n186_aspect,u_n186_lobes,u_n186_strength,u_n186_frequency_x,u_n186_frequency_y,u_n186_segment_length,u_n186_length_variation,u_n186_angle,u_n186_spin,u_n186_orientation_offset,u_n186_sampling_speed,u_n186_half_width,u_n186_softness).closest;
  vec3 v118_p1=maker_gsw_render(v186_p6,maker_gsw_config(u_time,u_n118_radius,u_n118_amplitude,u_n118_frequency,u_n118_speed,u_n118_damping,u_n118_interval,u_n118_width,u_n118_count,u_n118_mode,vec3(u_n118_angle_x,u_n118_angle_y,u_n118_angle_z),vec3(u_n118_rpm_x,u_n118_rpm_y,u_n118_rpm_z),vec4(u_n118_lon1,u_n118_lon2,u_n118_lon3,u_n118_lon4),vec4(u_n118_lat1,u_n118_lat2,u_n118_lat3,u_n118_lat4),vec4(u_n118_phase1,u_n118_phase2,u_n118_phase3,u_n118_phase4)),u_n118_base,u_n118_trough,u_n118_crest_color,u_n118_bg,u_n118_glow);
  fragColor=vec4(clamp(v118_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
