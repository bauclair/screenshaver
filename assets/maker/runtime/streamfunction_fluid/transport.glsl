// Pass A: semi-Lagrangian transport of vorticity and a passive scalar, independent
// of visualization. Monotone interpolation reduces numerical diffusion; renewable tracers sustain visible circulation.
void mainImage(out vec4 color,in vec2 pixel){
    int n=vsfSize();
    ivec2 p=ivec2(pixel);
    color=vec4(0.0);
    if(any(greaterThanEqual(p,ivec2(n))))return;
    vec4 current=vsfCell(p,n);
    if(iFrame==0 || current.a<0.5){color=vsfInit(p,n);return;}
    float dt=clamp(makerFeedbackStep(),0.0,1.0)*VSF_SPEED;
    if(dt<=0.0){color=current;return;}
    vec2 uv=(vec2(p)+.5)/float(n);
    float cap=vsfCap(uv);
    vec2 velocity=vsfVelocity(p,n);
    vec2 midpoint=vec2(p)-0.5*dt*velocity;
    vec2 departure=vec2(p)-dt*vsfLinearVelocity(midpoint,n);
    vec2 moved=vsfAdvected(departure,n,VSF_SHARPNESS);
    vec4 N=vsfCell(p+ivec2(0,1),n),S=vsfCell(p-ivec2(0,1),n);
    vec4 E=vsfCell(p+ivec2(1,0),n),W=vsfCell(p-ivec2(1,0),n);
    vec4 avg=(N+S+E+W)*.25;
    float t=makerFeedbackTime(30.0,4096.0);
    vec2 q=6.28318530718*uv;
    float phase=float(VSF_SEED)*.013;
    float drive=sin(q.x*2.0+q.y-t*.29+phase)*cos(q.y*3.0+t*.13)
               +.45*sin(q.x*5.0-q.y*2.0+t*.47+phase);
    float omega=mix(moved.x,avg.r,clamp(VSF_VISCOSITY*dt,0.0,.45));
    omega=omega*exp(-VSF_DISSIPATION*dt)+dt*cap*(.012*VSF_TURBULENCE*drive
              -.16*VSF_BUOYANCY*(E.b-W.b));
    float dye=mix(moved.y,avg.b,clamp(VSF_DIFFUSION*dt,0.0,.45));
    // Two smoothly moving, oppositely colored tracers plus weak broad replenishment.
    // No user input is needed, and the source positions are seeded and continuous.
    vec2 centerA=vec2(.5+.28*cos(t*.18+phase),.5+.26*sin(t*.13+phase));
    vec2 centerB=vec2(.5+.31*cos(t*.15+phase+2.6),.5+.27*sin(t*.19+phase+2.1));
    vec2 da=uv-centerA,db=uv-centerB;
    da.x-=floor(da.x+.5);db.x-=floor(db.x+.5);
    if(VSF_BOUNDARY==0){da.y-=floor(da.y+.5);db.y-=floor(db.y+.5);}
    float injectA=exp(-dot(da,da)*90.0),injectB=exp(-dot(db,db)*110.0);
    float renew=clamp(VSF_RENEWAL*dt,0.0,2.0);
    dye=mix(dye,.08,clamp(.095*renew*injectA,0.0,.25));
    dye=mix(dye,.92,clamp(.095*renew*injectB,0.0,.25));
    float replenish=.5+.34*sin(q.x*2.0-q.y*3.0+t*.11+phase);
    dye=mix(dye,replenish,clamp(renew*.012,0.0,.035));
    color=vec4(clamp(omega,-2.0,2.0)*cap,current.g,mix(.5,clamp(dye,0.0,1.0),cap),1.0);
}
