// Refracted light transport: a stratified parallel ray bundle, one pixel per ray.
// The source field is evaluated in object-local coordinates, not at the receiver.
vec3 maker_rc_rx(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(p.x,c*p.y-s*p.z,s*p.y+c*p.z);}
vec3 maker_rc_ry(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(c*p.x+s*p.z,p.y,-s*p.x+c*p.z);}
vec3 maker_rc_rz(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(c*p.x-s*p.y,s*p.x+c*p.y,p.z);}
float maker_rc_preset(vec3 q,float bound){
    if(u_nID_shape<0.5)return length(q)-bound*.55;
    if(u_nID_shape<1.5){
        vec3 c=vec3(0.0,.46*bound,0.0);
        return max(length(q+c),length(q-c))-.88*bound;
    }
    float theta=abs(q.x)+abs(q.z)>1e-8?atan(q.z,q.x):0.0;
    vec2 v=vec2(length(q.xz)-bound*(.53+.065*cos(3.0*theta)),q.y-bound*.075*sin(3.0*theta));
    return length(v)-bound*.19;
}
float maker_rc_field(vec3 p){
    vec3 angle=radians(mod(vec3(u_nID_rotation_x,u_nID_rotation_y,u_nID_rotation_z)
        +mod(u_time*vec3(u_nID_spin_x,u_nID_spin_y,u_nID_spin_z)*6.0,360.0),360.0));
    vec3 q=maker_rc_rz(p,-angle.z);
    q=maker_rc_ry(q,-angle.y);q=maker_rc_rx(q,-angle.x);
    float source=MAKER_RC_GEOMETRY;
    // Enclose the finite refractor so tracing remains bounded.
    return max(source,length(q)-u_nID_object_bound*.98);
}
bool maker_rc_finite(float d){return abs(d)<1e8;}
vec3 maker_rc_normal(vec3 p,float e){
    vec3 h=vec3(e,0,0);
    vec3 n=vec3(maker_rc_field(p+h.xyy)-maker_rc_field(p-h.xyy),
        maker_rc_field(p+h.yxy)-maker_rc_field(p-h.yxy),
        maker_rc_field(p+h.yyx)-maker_rc_field(p-h.yyx));
    float r=length(n);
    return r>1e-9&&maker_rc_finite(r)?n/r:vec3(0.0);
}
// March a signed field on a bounded interval. If a step changes sign,
// refine its crossing rather than accepting a point on the far side.
bool maker_rc_intersect(vec3 ro,vec3 rd,float t0,float t1,float side,float eps,out float hit){
    float t=t0, previous=t0;
    float old=side*maker_rc_field(ro+rd*t);
    hit=t;
    if(!maker_rc_finite(old)||old<-eps)return false;
    for(int k=0;k<64;k++){
        if(k>=int(clamp(floor(u_nID_steps+.5),16.,64.)))break;
        float d=side*maker_rc_field(ro+rd*t);
        if(!maker_rc_finite(d))return false;
        if(d<=eps){
            if(d<0.0&&old>=0.0&&t>previous){
                float a=previous,b=t;
                for(int j=0;j<6;j++){
                    float m=.5*(a+b);
                    float dm=side*maker_rc_field(ro+rd*m);
                    if(!maker_rc_finite(dm))return false;
                    if(dm>0.0)a=m;else b=m;
                }
                t=.5*(a+b);
            }
            hit=t;
            return true;
        }
        previous=t;old=d;
        t+=max(d*clamp(u_nID_relax,.2,.95),eps*.6);
        if(t>t1)return false;
    }
    return false;
}
float maker_rc_fresnel(float cosine,float n){
    float r=(n-1.0)/(n+1.0);r*=r;
    return r+(1.0-r)*pow(1.0-clamp(cosine,0.0,1.0),5.0);
}
vec4 maker_rc_trace(ivec2 cell){
    if(any(lessThan(cell,ivec2(0)))||any(greaterThanEqual(cell,ivec2(2*MRC_GRID))))return vec4(0.0);
    ivec2 block=cell/MRC_GRID;
    int band=block.x+2*block.y;
    if(band>=MRC_BANDS)return vec4(0.0);
    ivec2 rayCell=cell-block*MRC_GRID;
    // Stable stratification breaks coherent grid bands without temporal noise.
    vec2 c=vec2(rayCell);
    vec2 jitter=fract(sin(vec2(dot(c,vec2(53.17,91.73)),dot(c,vec2(29.91,71.11))))*vec2(4375.91,7283.13))-.5;
    vec2 grid=(c+.5+.65*jitter)/float(MRC_GRID)*2.0-1.0;
    float az=radians(u_nID_light_azimuth),el=radians(u_nID_light_elevation);
    // Elevation is the light's angle above the horizontal plane.
    vec3 light=-vec3(cos(el)*sin(az),sin(el),cos(el)*cos(az));
    vec3 refAxis=abs(light.y)>.97?vec3(1,0,0):vec3(0,1,0);
    vec3 tangent=normalize(cross(light,refAxis)),bitangent=normalize(cross(light,tangent));
    float bound=max(u_nID_object_bound,.1);
    vec3 origin=-light*(bound+.15)+(tangent*grid.x+bitangent*grid.y)*MRC_APERTURE;
    float b=dot(origin,light),disc=b*b-dot(origin,origin)+bound*bound;
    if(disc<=0.0)return vec4(0.0);
    float root=sqrt(disc),nearT=max(-b-root,0.0),farT=-b+root;
    float eps=max(u_nID_epsilon,.0001);
    float entry;
    if(!maker_rc_intersect(origin,light,nearT,farT,1.0,eps,entry))return vec4(0.0);
    vec3 p=origin+light*entry;
    vec3 n=maker_rc_normal(p,eps*.8);
    float cosEntry=-dot(light,n);
    if(cosEntry<=.001)return vec4(0.0);
    float wavelengthOffset=MRC_BANDS==1?0.0:float(band-1)*u_nID_dispersion*.5;
    float ior=clamp(u_nID_ior+wavelengthOffset,1.001,3.0);
    vec3 rayInside=refract(light,n,1.0/ior);
    if(dot(rayInside,rayInside)<.5)return vec4(0.0);
    rayInside=normalize(rayInside);
    // Bias across the interface and verify entry before seeking exit.
    vec3 start=p+rayInside*(eps*5.0);
    float s=maker_rc_field(start);
    if(!maker_rc_finite(s)||s>=0.0)return vec4(0.0);
    float exitT;
    if(!maker_rc_intersect(start,rayInside,0.0,2.0*bound+eps,-1.0,eps,exitT))return vec4(0.0);
    vec3 exitP=start+exitT*rayInside;
    vec3 exitN=maker_rc_normal(exitP,eps*.8);
    float cosExit=dot(exitN,rayInside);
    if(cosExit<=.001)return vec4(0.0);
    vec3 outgoing=refract(rayInside,-exitN,ior);
    // No secondary reflection path in this bounded single-transmission model.
    if(dot(outgoing,outgoing)<.5)return vec4(0.0);
    outgoing=normalize(outgoing);
    float tx=radians(u_nID_receiver_x),tz=radians(u_nID_receiver_z);
    vec3 normal=maker_rc_rz(maker_rc_rx(vec3(0,1,0),tx),tz);
    vec3 axisU=maker_rc_rz(maker_rc_rx(vec3(1,0,0),tx),tz);
    vec3 axisV=maker_rc_rz(maker_rc_rx(vec3(0,0,1),tx),tz);
    vec3 planeOrigin=-normal*u_nID_receiver_distance;
    float denom=dot(outgoing,normal);
    if(denom>=-.0001)return vec4(0.0);
    float travel=dot(planeOrigin-exitP,normal)/denom;
    if(travel<=0.0||travel>60.0)return vec4(0.0);
    vec3 receiver=exitP+travel*outgoing-planeOrigin;
    vec2 xy=vec2(dot(receiver,axisU),dot(receiver,axisV));
    if(any(greaterThan(abs(xy),vec2(MRC_HALF+MRC_MAX_R))))return vec4(0.0);
    float weight=(1.0-maker_rc_fresnel(cosEntry,ior))*(1.0-maker_rc_fresnel(cosExit,ior));
    weight*=exp(-max(u_nID_absorption,0.0)*(exitT+eps*5.0));
    return vec4(xy,clamp(weight,0.0,1.0),1.0);
}
