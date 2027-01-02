#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Möbius Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radial Surface Runoff and Droplet Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Mosaic Tiling Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hyperbolic Model Conversion 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":77,"module_id":"screenshaver.coordinates.mobius_coordinate_transformation_2d","name":"Möbius Coordinate Transformation 2D"},{"id":116,"module_id":"screenshaver.dynamics.radial_surface_runoff_droplet_field_2d","name":"Radial Surface Runoff and Droplet Field 2D"},{"id":138,"module_id":"screenshaver.patterns.mosaic_tiling_field_2d","name":"Mosaic Tiling Field 2D"},{"id":194,"module_id":"screenshaver.coordinates.hyperbolic_model_conversion_2d","name":"Hyperbolic Model Conversion 2D"}],"connections":[{"from":{"node":77,"id":"transformed","name":"Transformed Position","ty":"vec2"},"to":{"node":138,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":116,"id":"velocity","name":"Flow Velocity","ty":"vec2"},"to":{"node":194,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":138,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":194,"id":"klein","name":"Klein","ty":"vec2"},"to":{"node":138,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n77_a_real = 1e0;
const float u_n77_a_imaginary = 0e0;
const float u_n77_b_real = 0e0;
const float u_n77_b_imaginary = 0e0;
const float u_n77_c_real = 0e0;
const float u_n77_c_imaginary = 0e0;
const float u_n77_d_real = 1e0;
const float u_n77_d_imaginary = 0e0;
const float u_n77_denominator_floor = 1e-6;
const float u_n77_maximum_output = 1e4;
const float u_n116_mode = 0e0;
const float u_n116_extent = 4.7214288e-1;
const float u_n116_pool = 2.5e-2;
const float u_n116_count = 1.2e1;
const float u_n116_width = 2.4e-2;
const float u_n116_taper = 5.5e-1;
const float u_n116_twist = 2.2e-1;
const float u_n116_meander = 8.9744896e-1;
const float u_n116_variation = 2.8e-1;
const float u_n116_spacing = 1.15e-1;
const float u_n116_speed = 1.5e-1;
const float u_n116_pulse = 8e-1;
const float u_n116_sheet = 1.5e-1;
const float u_n116_drops = 3e0;
const float u_n116_reach = 1.3e-1;
const float u_n116_drop_radius = 2.2e-2;
const float u_n116_elongation = 1.5e0;
const float u_n116_height_scale = 2.4e-2;
const float u_n116_seed = 3.7e1;
const float u_n116_rotation = 0e0;
const float u_n116_rpm = 0e0;
const float u_n116_gloss = 5.5e-1;
const float u_n116_refraction = 3.5e-2;
const float u_n116_exposure = 1.45e0;
const vec3 u_n116_liquid = vec3(7.967733e-2,9.1877705e-1,8.7753996e-2);
const vec3 u_n116_drop_color = vec3(2.796812e-1,2.3425871e-1,1.6921537e-1);
const vec3 u_n116_highlight = vec3(8.658372e-1,5.966923e-1,8.7726986e-1);
const vec3 u_n116_background = vec3(3.3947545e-1,1.0612215e-2,6.212455e-2);
const float u_n138_tile_style = 3e0;
const float u_n138_arrangement = 0e0;
const float u_n138_spokes = 1.2e1;
const float u_n138_outer_shape = 4e0;
const float u_n138_scale = 1.9e1;
const float u_n138_tile_aspect = 1.7e0;
const float u_n138_size = 4.3e-1;
const float u_n138_outer_aspect = 1.6e0;
const float u_n138_sides = 6e0;
const float u_n138_irregularity = 7e-1;
const float u_n138_angle = 0e0;
const float u_n138_speed = 8e0;
const float u_n138_seed = 0e0;
const float u_n138_grout = 4.6e-2;
const float u_n138_relief = 6e-1;
const vec3 u_n138_a = vec3(1.2922749e-2,2.0119105e-1,6.670492e-1);
const vec3 u_n138_b = vec3(3.320907e-1,8.5958564e-1,3.3269957e-1);
const vec3 u_n138_joint = vec3(7.259346e-2,3.3892182e-1,1.9927943e-1);
const vec3 u_n138_background = vec3(7.083519e-1,8.9226586e-1,1.9564058e-1);
const float u_n194_input_model = 0e0;
const float u_n194_scale = 1e0;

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
struct MakerMobiusResult {vec2 p;float mag;float angle;float scale;float valid;};
vec2 maker_mobius_mul(vec2 a,vec2 b){return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);}
vec2 maker_mobius_coeff(vec2 a,vec2 fallback){return all(isnan(a))?fallback:a;}
MakerMobiusResult maker_mobius(vec2 z,vec2 a,vec2 b,vec2 c,vec2 d,float ar,float ai,float br,float bi,float cr,float ci,float dr,float di,float eps,float cap){
 MakerMobiusResult bad=MakerMobiusResult(vec2(0.0),0.0,0.0,0.0,0.0);
 a=maker_mobius_coeff(a,vec2(ar,ai));b=maker_mobius_coeff(b,vec2(br,bi));c=maker_mobius_coeff(c,vec2(cr,ci));d=maker_mobius_coeff(d,vec2(dr,di));
 if(any(isnan(z))||any(isinf(z))||any(isnan(a))||any(isinf(a))||any(isnan(b))||any(isinf(b))||any(isnan(c))||any(isinf(c))||any(isnan(d))||any(isinf(d)))return bad;
 if(any(greaterThan(abs(z),vec2(1e8))))return bad;
 float s=max(max(max(abs(a.x),abs(a.y)),max(abs(b.x),abs(b.y))),max(max(abs(c.x),abs(c.y)),max(abs(d.x),abs(d.y))));
 if(s<1e-30)return bad;a/=s;b/=s;c/=s;d/=s;
 vec2 det=maker_mobius_mul(a,d)-maker_mobius_mul(b,c);float dm=length(det);if(dm<=1e-12)return bad;
 vec2 den=maker_mobius_mul(c,z)+d;float dn=length(den);if(dn<eps)return bad;
 vec2 num=maker_mobius_mul(a,z)+b;vec2 p=maker_mobius_mul(num,vec2(den.x,-den.y)/dn)/dn;
 float m=length(p);float sc=dm/(dn*dn);float valid=1.0;
 if(m>cap){p*=cap/m;m=cap;valid=0.0;}if(sc>cap){sc=cap;valid=0.0;}
 return MakerMobiusResult(p,m,m>0.0?atan(p.y,p.x):0.0,sc,valid);
}
// Independent radial surface-flow model. Angular cells describe advected
// rivulets; a local radial train lookup finds nearby detached droplets.
// All profiles have analytic spatial gradients, without finite differences.
struct MakerRsrParams {
    float mode;float extent;float pool;float count;float width;float taper;
    float twist;float meander;float variation;float spacing;float speed;
    float pulse;float sheet;float drops;float reach;float drop_radius;
    float elongation;float height_scale;float seed;
};
struct MakerRsrAccum {float height;vec2 gradient;float wet;float runoff;float droplet;};
struct MakerRsrResult {
    float height;float wetness;float runoff_mask;float droplet_mask;
    vec3 normal;vec2 velocity;vec2 refracted;vec3 color;
};
MakerRsrParams maker_rsr_params(float mode,float extent,float pool,float count,float width,float taper,
        float twist,float meander,float variation,float spacing,float speed,float pulse,float sheet,
        float drops,float reach,float drop_radius,float elongation,float height_scale,float seed){
    extent=clamp(extent,0.12,1.6);
    return MakerRsrParams(mode,extent,clamp(pool,0.025,0.72*extent),clamp(floor(count+0.5),3.0,28.0),
        clamp(width,0.002,0.12),clamp(taper,0.2,1.5),clamp(twist,-0.8,0.8),clamp(meander,0.0,1.0),
        clamp(variation,0.0,0.65),clamp(spacing,0.025,0.55),clamp(speed,-1.5,1.5),clamp(pulse,0.0,1.0),
        clamp(sheet,0.0,1.0),clamp(floor(drops+0.5),1.0,5.0),clamp(reach,0.04,0.65),
        clamp(drop_radius,0.003,0.08),clamp(elongation,1.0,3.0),clamp(height_scale,0.0,0.15),floor(seed+0.5));
}
float maker_rsr_hash(float cell,float seed){
    float x=fract(cell*0.1031+seed*0.01713+0.1367);
    x*=x+19.19;x*=x+x;return fract(x);
}
// Value and derivative of cubic step. Widths are strictly positive.
vec2 maker_rsr_step(float a,float b,float x){
    float inv=1.0/max(b-a,1e-6),u=clamp((x-a)*inv,0.0,1.0);
    return vec2(u*u*(3.0-2.0*u),6.0*u*(1.0-u)*inv);
}
vec2 maker_rsr_mul(vec2 a,vec2 b){return vec2(a.x*b.x,a.y*b.x+a.x*b.y);}
vec2 maker_rsr_fall(float a,float b,float x){vec2 s=maker_rsr_step(a,b,x);return vec2(1.0-s.x,-s.y);}
float maker_rsr_wrap(float x){return x-6.28318530718*floor(x/6.28318530718+0.5);}
vec2 maker_rsr_rotate(vec2 p,float c,float s){return vec2(c*p.x-s*p.y,s*p.x+c*p.y);}
// Angle and radial derivative of a single sector's winding centerline.
vec2 maker_rsr_angle(float k,float h,float r,float time,MakerRsrParams g){
    float pitch=6.28318530718/g.count;
    float bend_rate=6.28318530718*g.twist/g.extent;
    float meander_rate=6.28318530718*1.6/g.extent;
    float ph=6.28318530718*fract(1.6*r/g.extent-0.8*g.speed*time/g.extent+h);
    float amp=0.23*pitch*g.meander;
    return vec2((k+0.5)*pitch+bend_rate*r+amp*sin(ph),bend_rate+amp*meander_rate*cos(ph));
}
float maker_rsr_tip(float h,MakerRsrParams g){return g.pool+(g.extent-g.pool)*(1.0-g.variation*h);}
vec2 maker_rsr_wave(float r,float h,float time,MakerRsrParams g){
    float ph=6.28318530718*fract((r-g.pool-g.speed*time)/g.spacing+0.43*h);
    float wave=0.5+0.5*cos(ph),dw=-3.14159265359*sin(ph)/g.spacing;
    if(g.mode>=0.5&&g.mode<1.5)return vec2(mix(1.0,0.06+0.94*wave*wave,g.pulse),g.pulse*1.88*wave*dw);
    return vec2(mix(1.0,0.72+0.28*wave,g.pulse),g.pulse*0.28*dw);
}
void maker_rsr_pool(float r,vec2 radial,float time,MakerRsrParams g,inout MakerRsrAccum a){
    vec2 cover=maker_rsr_fall(g.pool*0.69,g.pool,r);
    float u=clamp(r/g.pool,0.0,1.0);
    vec2 dome=vec2((1.0-u*u)*(1.0-u*u),-4.0*u*(1.0-u*u)/g.pool);
    a.height+=0.58*cover.x+0.34*dome.x;
    a.gradient+=radial*(0.58*cover.y+0.34*dome.y);
    a.wet=max(a.wet,cover.x);
    // A thin connecting sheet of wet surface, independent of thick fingers.
    if(g.sheet>0.0){
        vec2 start=maker_rsr_step(g.pool*0.4,g.pool,r);
        vec2 end=maker_rsr_fall(g.pool,g.extent,r);
        vec2 w=maker_rsr_wave(r,0.0,time,g);
        vec2 film=maker_rsr_mul(maker_rsr_mul(start,end),w)*g.sheet*0.26;
        a.height+=film.x;a.gradient+=film.y*radial;
        a.wet=max(a.wet,clamp(film.x*1.7,0.0,1.0));
    }
}
void maker_rsr_rivulet(float k,float h,float r,float angle,vec2 radial,vec2 tangent,float time,
        MakerRsrParams g,inout MakerRsrAccum a){
    float tip=maker_rsr_tip(h,g);
    if(r<=g.pool*0.42||r>=tip)return;
    float span=max(tip-g.pool,0.01),f=clamp((r-g.pool)/span,0.0,1.0);
    float pitch=6.28318530718/g.count;
    float width=g.width*mix(1.0,g.taper,f)*(0.8+0.2*maker_rsr_hash(k,g.seed+31.0));
    float dw=g.width*(g.taper-1.0)*((r>g.pool&&r<tip)?1.0/span:0.0)*(0.8+0.2*maker_rsr_hash(k,g.seed+31.0));
    // Keep fingers narrower than the angular cell, even for a dense pattern.
    if(width>0.29*r*pitch){width=0.29*r*pitch;dw=0.29*pitch;}
    width=max(width,1e-6);
    vec2 path=maker_rsr_angle(k,h,r,time,g);
    float da=maker_rsr_wrap(angle-path.x),lateral=r*da,u=lateral/width;
    if(abs(u)>=1.0)return;
    float bump=1.0-u*u,shape=bump*bump,dshape=-4.0*u*bump;
    float ur=(da-r*path.y-u*dw)/width,ut=1.0/width;
    float fade=min(0.055,0.24*span);
    vec2 envelope=maker_rsr_mul(maker_rsr_step(g.pool*0.42,g.pool*0.94,r),maker_rsr_fall(tip-fade,tip,r));
    vec2 wave=maker_rsr_wave(r,h,time,g);
    vec2 thickness=maker_rsr_mul(envelope,wave)*(0.65+0.35*(1.0-h));
    float profile=shape*thickness.x;
    a.height+=profile;
    a.gradient+=radial*(dshape*ur*thickness.x+shape*thickness.y)+tangent*(dshape*ut*thickness.x);
    float wet=shape*envelope.x*(g.mode>=0.5&&g.mode<1.5?max(0.16,wave.x):1.0);
    a.runoff=max(a.runoff,wet);a.wet=max(a.wet,wet);
}
void maker_rsr_drop(float k,float h,float slot,vec2 p,float time,MakerRsrParams g,inout MakerRsrAccum a){
    float tip=maker_rsr_tip(h,g),pitch=6.28318530718/g.count;
    float age=fract(g.speed*time/g.reach+h+slot/g.drops);
    float rd=tip+g.reach*age;
    float envelope=maker_rsr_step(0.0,0.14,age).x*maker_rsr_fall(0.82,1.0,age).x;
    float radius=g.drop_radius*envelope*(0.72+0.28*maker_rsr_hash(k*7.0+slot,g.seed+53.0));
    // Limit the radial semi-axis to a fraction of train spacing and angular
    // pitch. Bounds also account for the winding change over a droplet.
    float max_turn=abs(6.28318530718*g.twist/g.extent)+0.23*pitch*g.meander*6.28318530718*1.6/g.extent;
    float major=min(radius*g.elongation,min(0.43*g.reach/g.drops,min(0.25*pitch*rd,0.24*pitch/max(max_turn,0.001))));
    if(major<0.00004)return;
    float minor=major/g.elongation;
    float th=maker_rsr_angle(k,h,rd,time,g).x;
    vec2 er=vec2(cos(th),sin(th)),et=vec2(-er.y,er.x),q=p-rd*er;
    float u=dot(q,er)/major,v=dot(q,et)/minor;
    float t=1.0-u*u-v*v;
    if(t<=0.0)return;
    float profile=t*t,weight=0.72*envelope;
    a.height+=profile*weight;
    a.gradient+=-4.0*t*weight*(u*er/major+v*et/minor);
    a.droplet=max(a.droplet,profile*envelope);
    a.wet=max(a.wet,profile*envelope);
}
MakerRsrAccum maker_rsr_surface(vec2 p,float time,MakerRsrParams g){
    MakerRsrAccum a=MakerRsrAccum(0.0,vec2(0.0),0.0,0.0,0.0);
    float r=length(p);
    if(r>g.extent+(g.mode>=1.5?g.reach+g.drop_radius*g.elongation:0.0))return a;
    vec2 radial=r>1e-6?p/r:vec2(1.0,0.0),tangent=vec2(-radial.y,radial.x);
    maker_rsr_pool(r,r>1e-6?radial:vec2(0.0),time,g,a);
    if(r<=g.pool*0.42)return a;
    float angle=atan(radial.y,radial.x),pitch=6.28318530718/g.count;
    float cell=floor((angle-6.28318530718*g.twist*r/g.extent)/pitch);
    for(int i=0;i<3;++i){
        float k=mod(cell+float(i)-1.0,g.count),h=maker_rsr_hash(k,g.seed);
        maker_rsr_rivulet(k,h,r,angle,radial,tangent,time,g,a);
        if(g.mode>=1.5){
            float tip=maker_rsr_tip(h,g),age=(r-tip)/g.reach;
            if(age>=-0.5&&age<=1.5){
                // Locate the nearest periodic train slot without sweeping
                // every droplet. Neighbors cover the wrapped radial boundary.
                float nearest=floor((age-fract(g.speed*time/g.reach+h))*g.drops+0.5);
                // For 1 or 2 droplets avoid evaluating the same wrapped slot twice.
                for(int j=0;j<3;++j){
                    if(float(j)>=min(g.drops,3.0))break;
                    float slot=mod(nearest+float(j)-(g.drops>=3.0?1.0:0.0),g.drops);
                    maker_rsr_drop(k,h,slot,p,time,g,a);
                }
            }
        }
    }
    return a;
}
MakerRsrResult maker_rsr_eval(vec2 position,vec2 center,float time,float source_strength,
        float orientation,float rpm,MakerRsrParams g,float gloss,float refraction,float exposure,
        vec3 liquid,vec3 drop_color,vec3 highlight,vec3 background){
    MakerRsrResult res=MakerRsrResult(0.0,0.0,0.0,0.0,vec3(0.0,0.0,1.0),vec2(0.0),position,clamp(background,0.0,1.0));
    if(!(all(lessThanEqual(abs(position-center),vec2(10000.0)))&&abs(time)<1e7))return res;
    float strength=clamp(source_strength,0.0,2.0);
    if(strength<=0.0)return res;
    float theta=radians(orientation)+6.28318530718*fract(rpm*time/60.0),c=cos(theta),s=sin(theta);
    vec2 p=maker_rsr_rotate(position-center,c,-s);
    MakerRsrAccum a=maker_rsr_surface(p,time,g);
    res.height=a.height*g.height_scale*strength;
    res.wetness=clamp(a.wet*strength,0.0,1.0);
    res.runoff_mask=clamp(a.runoff*strength,0.0,1.0);
    res.droplet_mask=clamp(a.droplet*strength,0.0,1.0);
    vec2 grad=maker_rsr_rotate(a.gradient,c,s)*g.height_scale*strength;
    res.normal=normalize(vec3(-grad,1.0));
    float r=length(p);
    if(r>1e-6&&res.wetness>0.0){
        vec2 er=p/r,et=vec2(-er.y,er.x);
        float pitch=6.28318530718/g.count;
        float cell=mod(floor((atan(er.y,er.x)-6.28318530718*g.twist*r/g.extent)/pitch),g.count);
        float slope=maker_rsr_angle(cell,maker_rsr_hash(cell,g.seed),r,time,g).y;
        res.velocity=maker_rsr_rotate(g.speed*(er+r*slope*et),c,s)*res.wetness;
    }
    res.refracted=position+res.normal.xy*refraction*res.wetness;
    if(res.wetness<=0.0)return res;
    vec3 n=res.normal,l=normalize(vec3(-0.50,0.65,0.68)),l2=normalize(vec3(0.7,-0.3,0.5));
    float facing=max(dot(n,l),0.0),rim=pow(1.0-clamp(n.z,0.0,1.0),2.0);
    float spec=pow(max(dot(reflect(-l,n),vec3(0.0,0.0,1.0)),0.0),mix(12.0,96.0,gloss));
    float soft=pow(max(dot(reflect(-l2,n),vec3(0.0,0.0,1.0)),0.0),12.0);
    vec3 tint=mix(liquid,drop_color,clamp(res.droplet_mask*1.6,0.0,1.0));
    vec3 film=max(tint,0.0)*(0.15+0.64*facing+0.55*rim)+max(highlight,0.0)*(1.85*spec+0.35*soft+0.18*rim);
    float alpha=1.0-pow(1.0-res.wetness,1.7);
    res.color=mix(res.color,1.0-exp(-film*max(exposure,0.0)),alpha);
    return res;
}

struct MakerMosaicTile {
    vec2 local;
    float edge;
    vec2 id;
};

vec2 maker_mosaic_turn(vec2 p, float angle) {
    float c = cos(angle), s = sin(angle);
    return mat2(c,s,-s,c)*p;
}

#if __VERSION__ < 130
#define MAKER_MOSAIC_SEED float
vec2 maker_mosaic_jitter(ivec2 p, float seed) {
    vec3 q = fract(vec3(vec2(p), seed) * vec3(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 19.19);
    return fract((q.xx + q.yz) * q.zy) - 0.5;
}
#else
#define MAKER_MOSAIC_SEED uint
uint maker_mosaic_hash(ivec2 p, uint seed) {
    uint v = uint(p.x)*1597334677u ^ uint(p.y)*3812015801u ^ seed*277803737u;
    v = (v^(v>>16u))*2246822519u;
    v = (v^(v>>13u))*3266489917u;
    return v^(v>>16u);
}

vec2 maker_mosaic_jitter(ivec2 p, uint seed) {
    uint bits = maker_mosaic_hash(p,seed);
    return vec2(float(bits & 65535u),float(bits>>16u))/65535.0 - 0.5;
}

#endif

MakerMosaicTile maker_mosaic_tile(vec2 p, float style, float aspect, MAKER_MOSAIC_SEED seed) {
    int mode = int(clamp(floor(style+0.5),0.0,6.0));
    const float root3 = 1.732050808;
    if (mode == 2) {
        vec2 lattice = vec2(p.x-p.y/root3,2.0*p.y/root3);
        vec2 id = floor(lattice), f = fract(lattice);
        bool upper = f.x+f.y>1.0;
        vec2 bary = upper ? 1.0-f : f;
        float edge = 0.5*root3*min(min(bary.x,bary.y),1.0-bary.x-bary.y);
        return MakerMosaicTile(bary,edge,vec2(id.x*2.0+float(upper),id.y));
    }
    if (mode == 3) {
        vec2 size = vec2(1.0,root3);
        vec2 a = (floor(p/size+0.5))*size;
        vec2 b = (floor(p/size))*size+0.5*size;
        vec2 nearest = dot(p-a,p-a)<dot(p-b,p-b)?a:b;
        vec2 q = p-nearest;
        float edge = 0.5-max(abs(q.x),dot(abs(q),vec2(0.5,0.5*root3)));
        return MakerMosaicTile(q+0.5,edge,round(nearest*2.0/size));
    }
    if (mode == 5) {
        float radius = length(p);
        float ring = floor(radius);
        float angle = (abs(p.x)<0.000001 ? sign(p.y)*1.570796327 : atan(p.y,p.x))/6.283185307;
        float f = fract(radius);
        float edge = ring==0.0 ? 1.0-f : min(f,1.0-f);
        return MakerMosaicTile(vec2(fract(angle),f),edge,vec2(ring,0.0));
    }
    if (mode == 6) {
        ivec2 cell = ivec2(floor(p));
        ivec2 owner = cell;
        vec2 closest = vec2(0.0);
        float minimum = 1e10;
        for (int y=-1; y<=1; ++y) for (int x=-1; x<=1; ++x) {
            ivec2 id = cell+ivec2(x,y);
            vec2 center = vec2(id)+0.5+0.56*maker_mosaic_jitter(id,seed);
            float d = dot(p-center,p-center);
            if (d < minimum) { minimum=d; closest=center; owner=id; }
        }
        float edge = 2.0;
        for (int y=-2; y<=2; ++y) for (int x=-2; x<=2; ++x) {
            if (x==0 && y==0) continue;
            ivec2 id=owner+ivec2(x,y);
            vec2 center = vec2(id)+0.5+0.56*maker_mosaic_jitter(id,seed);
            vec2 delta = center-closest;
            edge=min(edge,dot(0.5*(center+closest)-p,normalize(delta)));
        }
        return MakerMosaicTile(clamp(p-closest+0.5,0.0,1.0),max(edge,0.0),vec2(owner));
    }
    vec2 size = mode==1 ? vec2(aspect,1.0) : vec2(1.0);
    vec2 grid = p/size;
    vec2 uv = fract(grid);
    vec2 q = abs(uv-0.5)*size;
    float edge = mode==4 ? 0.46-length(q) : min(0.5*size.x-q.x,0.5*size.y-q.y);
    return MakerMosaicTile(uv,edge,floor(grid));
}

// Rings increase the tile count with radius, while radial spokes keep the
// same angles from row to row. Each piece uses a rigid local coordinate frame.
MakerMosaicTile maker_mosaic_polar_tile(vec2 p, float style, float aspect, MAKER_MOSAIC_SEED seed,
                                      float arrangement, float spokeCount, float grout) {
    const float tau = 6.283185307;
    float r = length(p);
    float row = floor(r);
    float radius = row + 0.5;
    bool radial = arrangement >= 1.5;
    float slots = radial ? clamp(floor(spokeCount + 0.5),3.0,48.0)
                         : max(3.0, floor(tau*radius+0.5));
    float interval = tau/slots;
    float stagger = radial ? 0.0 : 0.5*mod(row,2.0);
    float angle = abs(p.x) < 0.000001 ? sign(p.y)*1.570796327 : atan(p.y,p.x);
    float slot = floor(angle/interval-stagger+0.5);
    float heading = (slot+stagger)*interval;
    vec2 normal = vec2(cos(heading),sin(heading));
    vec2 tangent = vec2(-normal.y,normal.x);
    vec2 d = p-radius*normal;
    vec2 q = vec2(dot(d,tangent),dot(d,normal));
    vec2 id = vec2(mod(slot,slots),row);
    // Leave clearance at the inner corners so stamps from adjacent sectors
    // cannot cross. In the radial mode the gaps widen toward the outside.
    int mode = int(clamp(floor(style+0.5),0.0,6.0));
    if (mode == 5) mode = 0; // A legacy ring graph can select a new arrangement.
    float fit = min(0.44, 0.88*radius*sin(0.5*interval)/(1.0+sin(0.5*interval)));
    fit *= 1.0 - 2.0*grout;
    vec2 limit = fit * (mode == 1 ? vec2(min(aspect,1.0),min(1.0/aspect,1.0)) : vec2(1.0));
    float edge = min(limit.x-abs(q.x),limit.y-abs(q.y));
    if (mode == 2) {
        edge = min(q.y+0.5*fit, 0.5*(fit-q.y)-0.8660254*abs(q.x));
    } else if (mode == 3) {
        edge = min(0.8660254*fit-abs(q.y),0.8660254*fit-dot(abs(q),vec2(0.8660254,0.5)));
    } else if (mode == 4) {
        edge = fit-length(q);
    } else if (mode == 6) {
#if __VERSION__ < 130
        float turn = (maker_mosaic_jitter(ivec2(id),seed).x + 0.5)*tau;
#else
        uint bits = maker_mosaic_hash(ivec2(id),seed);
        float turn = float(bits & 65535u)/65535.0*tau;
#endif
        edge = fit;
        for (int i=0; i<6; ++i) {
            float a = turn+tau*float(i)/6.0;
#if __VERSION__ < 130
            float side = 0.59+0.26*(maker_mosaic_jitter(ivec2(id),seed+float(i)+1.0).y+0.5);
#else
            float side = 0.59+0.26*float((bits >> uint(5*i)) & 31u)/31.0;
#endif
            edge = min(edge,fit*side-dot(q,vec2(cos(a),sin(a))));
        }
    }
    return MakerMosaicTile(clamp(q/(2.0*limit)+0.5,0.0,1.0),edge,id);
}

// x = signed distance to the outer silhouette, y = tile coverage,
// z = tile edge distance in input units, w = stable tile random.
// Select one child of a Robinson triangle at each level. The two halves of
// each rhomb share a base, so the base is omitted from the edge distance.
float maker_mosaic_penrose_side(vec2 a, vec2 b, vec2 p) {
    vec2 u = b-a, v = p-a;
    return u.x*v.y-u.y*v.x;
}

bool maker_mosaic_penrose_same_side(vec2 a, vec2 b, vec2 p, vec2 reference) {
    return (maker_mosaic_penrose_side(a,b,p) >= 0.0)
        == (maker_mosaic_penrose_side(a,b,reference) >= 0.0);
}

MakerMosaicTile maker_mosaic_penrose(vec2 p, MAKER_MOSAIC_SEED seed, out bool wide) {
    const float sector = 0.6283185307;
    const float ratio = 0.61803398875;
    // phi^14 produces unit rhomb edges after fourteen subdivisions.
    const float radius = 842.99881376;
    p += 4.0*(maker_mosaic_jitter(ivec2(0),seed) + 0.5);
    float heading = dot(p,p) > 0.0 ? atan(p.y,p.x) : 0.0;
    float wedge = floor(heading/sector+0.5);
    vec2 a = vec2(0.0);
    vec2 b = radius*vec2(cos((wedge-0.5)*sector),sin((wedge-0.5)*sector));
    vec2 c = radius*vec2(cos((wedge+0.5)*sector),sin((wedge+0.5)*sector));
    if (mod(wedge,2.0) == 0.0) { vec2 swapPoint=b; b=c; c=swapPoint; }
    wide = false;
    for (int level=0; level<14; ++level) {
        vec2 nextA, nextB, nextC;
        bool nextWide;
        if (!wide) {
            vec2 cut = mix(a,b,ratio);
            // The wide child has its 108-degree apex at the cut.
            // Keep the oriented base order for its next subdivision.
            nextWide = maker_mosaic_penrose_same_side(c,cut,p,a);
            nextA = nextWide ? cut : c;
            nextB = nextWide ? c : cut;
            nextC = nextWide ? a : b;
        } else {
            vec2 left = mix(b,a,ratio);
            vec2 right = mix(b,c,ratio);
            if (maker_mosaic_penrose_same_side(left,right,p,b)) {
                nextA=left; nextB=right; nextC=b; nextWide=true;
            } else if (maker_mosaic_penrose_same_side(a,right,p,c)) {
                nextA=right; nextB=c; nextC=a; nextWide=true;
            } else {
                nextA=right; nextB=left; nextC=a; nextWide=false;
            }
        }
        a=nextA; b=nextB; c=nextC; wide=nextWide;
    }
    vec2 center = (b+c)*0.5;
    vec2 diagonal = c-b;
    if (diagonal.x < -0.001 || (abs(diagonal.x)<=0.001 && diagonal.y<0.0)) diagonal = -diagonal;
    vec2 across = normalize(diagonal);
    vec2 normal = vec2(-across.y,across.x);
    vec2 delta = p-center;
    vec2 diamond = vec2(dot(delta,across)/(0.5*length(diagonal)),
                        dot(delta,normal)/max(abs(dot(a-center,normal)),0.0001));
    vec2 local = 0.5+0.5*vec2(diamond.x+diamond.y,diamond.x-diamond.y);
    float edge = abs(maker_mosaic_penrose_side(a,b,p))/length(b-a);
    edge = min(edge,abs(maker_mosaic_penrose_side(a,c,p))/length(c-a));
    // Outside the finite seed patch there is no tile. The patch comfortably
    // contains the normal preview and every built-in mosaic outline.
    if (dot(p,vec2(cos(wedge*sector),sin(wedge*sector))) > radius*cos(0.5*sector)) edge = -1.0;
    return MakerMosaicTile(clamp(local,0.0,1.0),edge,floor(center*16.0+vec2(0.41,0.29)));
}

vec4 maker_mosaic_masks(vec2 p, MakerMosaicTile tile, float scale, float shape, float size,
                        float aspect, float sideCount, float irregularity, float grout, MAKER_MOSAIC_SEED seed) {
    int mode = int(clamp(floor(shape+0.5),0.0,5.0));
    float edge = 1.0;
    if (mode==1 || mode==2) {
        vec2 limit = size*(mode==1 ? vec2(1.0) : vec2(aspect,1.0));
        vec2 q = abs(p)-limit;
        edge = -(length(max(q,0.0))+min(max(q.x,q.y),0.0));
    } else if (mode>=3) {
        float a = abs(p.x)<0.000001 ? sign(p.y)*1.570796327 : atan(p.y,p.x);
        float r = length(p);
        if (mode==3) {
            float sector = 6.283185307/clamp(floor(sideCount+0.5),3.0,16.0);
            float folded = mod(a+0.5*sector,sector)-0.5*sector;
            edge = size*cos(0.5*sector)-r*cos(folded);
        } else if (mode==4) {
            edge = size-r;
        } else {
#if __VERSION__ < 130
            float phase = mod(seed,8192.0)*0.037;
#else
            float phase = float(seed%8192u)*0.037;
#endif
            float wave = 0.48*cos(3.0*a+phase)+0.32*sin(5.0*a-1.4*phase)+0.20*cos(8.0*a+0.7*phase);
            edge = size*(1.0+irregularity*0.44*wave)-r;
        }
    }
    float aa = 0.70/max(u_resolution.y,1.0);
    float outer = smoothstep(-aa,aa,edge);
    float piece = smoothstep(grout-aa*scale,grout+aa*scale,tile.edge);
#if __VERSION__ < 130
    float randomValue = maker_mosaic_jitter(ivec2(tile.id),seed).x + 0.5;
#else
    float randomValue = float(maker_mosaic_hash(ivec2(tile.id),seed)>>8u)/16777216.0;
#endif
    return vec4(outer,outer*piece,tile.edge/scale,randomValue);
}

vec3 maker_mosaic_color(vec4 state, MakerMosaicTile tile, float grout, float relief,
                          vec3 colorA, vec3 colorB, vec3 joint, vec3 background, float pigmentMix, bool penrose) {
    vec3 pigment = mix(colorA,colorB,pigmentMix);
    float bevel = 1.0-smoothstep(grout,grout+0.12,tile.edge);
    float light = clamp(0.74+0.34*tile.local.y+relief*bevel*(tile.local.x-0.5)*1.4,0.30,1.35);
    if (penrose) light = mix(1.0,light,relief);
    return background*(1.0-state.x)+joint*max(0.0,state.x-state.y)+pigment*light*state.y;
}

struct MakerMosaicResult {
    float distance;
    vec2 local;
    float randomValue;
    float tileMask;
    float mosaicMask;
    vec3 color;
};

MakerMosaicResult maker_mosaic_evaluate(vec2 position, vec2 center, float time,
        float tileStyle, float arrangement, float spokes, float outerShape, float cells, float tileAspect,
        float size, float outerAspect, float sides, float irregularity,
        float angle, float speed, float seedValue, float grout, float relief,
        vec3 colorA, vec3 colorB, vec3 joint, vec3 background) {
    // Inverse coordinate rotation turns the visible tiles and silhouette together.
    float degrees = angle + mod(time * speed, 360.0);
    vec2 p = maker_mosaic_turn(position-center,-radians(degrees));
    MAKER_MOSAIC_SEED seed = MAKER_MOSAIC_SEED(floor(seedValue+0.5));
    MakerMosaicTile tile;
    bool penrose = arrangement >= 2.5;
    bool wide = false;
    if (penrose) {
        tile = maker_mosaic_penrose(p*cells,seed,wide);
    } else if (arrangement < 0.5) {
        tile = maker_mosaic_tile(p*cells,tileStyle,tileAspect,seed);
    } else {
        tile = maker_mosaic_polar_tile(p*cells,tileStyle,tileAspect,seed,arrangement,spokes,grout);
    }
    float inset = (penrose || arrangement < 0.5) ? grout : 0.0;
    vec4 masks = maker_mosaic_masks(p,tile,cells,outerShape,size,outerAspect,sides,irregularity,inset,seed);
    float pigmentMix = penrose ? float(wide) : smoothstep(0.0,1.0,masks.w);
    return MakerMosaicResult(masks.z,tile.local,masks.w,masks.y,masks.x,
                     maker_mosaic_color(masks,tile,inset,relief,colorA,colorB,joint,background,pigmentMix,penrose));
}

#undef MAKER_MOSAIC_SEED

struct MakerKHyper {vec2 poincare;vec2 klein;vec2 half_plane;vec2 hyperboloid_spatial;float origin_distance;float validity;};
MakerKHyper maker_k_hyperbolic_model_conversion_2d(vec2 position,float input_model,float scale){
 MakerKHyper bad=MakerKHyper(vec2(0),vec2(0),vec2(0),vec2(0),0.,0.);
 vec2 z=position*scale; if(any(isnan(z))||any(isinf(z))||length(z)>1000.)return bad;
 vec2 h;float w;float q=dot(z,z);
 if(input_model<1.5){if(q>=.9999)return bad;if(input_model<.5){h=2.*z/(1.-q);w=(1.+q)/(1.-q);}else{w=inversesqrt(1.-q);h=z*w;}}
 else if(input_model<2.5){if(z.y<.0001)return bad;h=vec2(z.x/z.y,(q-1.)/(2.*z.y));w=(q+1.)/(2.*z.y);}
 else{h=z;w=sqrt(1.+q);}
 vec2 p=h/(w+1.);float den=dot(p-vec2(0,1),p-vec2(0,1));if(den<1e-8)return bad;
 return MakerKHyper(p,h/w,vec2(2.*p.x,1.-dot(p,p))/den,h,asinh(length(h)),1.);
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
  vec2 v116_p5=maker_rsr_eval(maker_uv,vec2(0.0),u_time,1.0,u_n116_rotation,u_n116_rpm,maker_rsr_params(u_n116_mode,u_n116_extent,u_n116_pool,u_n116_count,u_n116_width,u_n116_taper,u_n116_twist,u_n116_meander,u_n116_variation,u_n116_spacing,u_n116_speed,u_n116_pulse,u_n116_sheet,u_n116_drops,u_n116_reach,u_n116_drop_radius,u_n116_elongation,u_n116_height_scale,u_n116_seed),u_n116_gloss,u_n116_refraction,u_n116_exposure,u_n116_liquid,u_n116_drop_color,u_n116_highlight,u_n116_background).velocity;
  vec2 v194_p1=maker_k_hyperbolic_model_conversion_2d(v116_p5,u_n194_input_model,u_n194_scale).klein;
  vec2 v77_p0=maker_mobius(maker_uv,vec2(u_n77_a_real, u_n77_a_imaginary),vec2(u_n77_b_real, u_n77_b_imaginary),vec2(u_n77_c_real, u_n77_c_imaginary),vec2(u_n77_d_real, u_n77_d_imaginary),u_n77_a_real,u_n77_a_imaginary,u_n77_b_real,u_n77_b_imaginary,u_n77_c_real,u_n77_c_imaginary,u_n77_d_real,u_n77_d_imaginary,u_n77_denominator_floor,u_n77_maximum_output).p;
  vec3 v138_p5=maker_mosaic_evaluate(v194_p1, v77_p0, u_time, u_n138_tile_style, u_n138_arrangement, u_n138_spokes, u_n138_outer_shape, u_n138_scale, u_n138_tile_aspect, u_n138_size, u_n138_outer_aspect, u_n138_sides, u_n138_irregularity, u_n138_angle, u_n138_speed, u_n138_seed, u_n138_grout, u_n138_relief, u_n138_a, u_n138_b, u_n138_joint, u_n138_background).color;
  fragColor=vec4(clamp(v138_p5,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
