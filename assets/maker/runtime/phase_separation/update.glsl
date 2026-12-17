// Conserved scalar phase field: explicit Cahn-Hilliard gradient flow.
// One update evaluates the five-point Laplacian of chemical potential.
// Unit grid spacing; periodic or no-flux boundaries, no fluid velocity solver.
uint maker_ps_hash(uvec2 p){
    uint h=(p.x+PS_SEED*97u)*1597334677u+(p.y+PS_SEED*13u)*3812015801u;
    h=(h^(h>>16u))*2246822519u;
    h=(h^(h>>13u))*3266489917u;
    return h^(h>>16u);
}
float maker_ps_rand(ivec2 p){return float(maker_ps_hash(uvec2(p))>>8u)*(1.0/16777216.0);}
ivec2 maker_ps_address(ivec2 p,ivec2 n){
    return PS_BOUNDARY==0?(p%n+n)%n:clamp(p,ivec2(0),n-1);
}
float maker_ps_phi(ivec2 p,ivec2 n){
    return texelFetch(iChannel0,maker_ps_address(p,n),0).r;
}
float maker_ps_mu(ivec2 p,ivec2 n){
    p=maker_ps_address(p,n);
    float s=maker_ps_phi(p,n);
    float lap=maker_ps_phi(p+ivec2(1,0),n)+maker_ps_phi(p-ivec2(1,0),n)
             +maker_ps_phi(p+ivec2(0,1),n)+maker_ps_phi(p-ivec2(0,1),n)-4.0*s;
    return PS_SEPARATION*(s*s*s-s)-PS_INTERFACE*lap;
}
float maker_ps_init(ivec2 p,ivec2 n){
    // Periodic correlated seed noise helps the unstable long wavelengths emerge.
    ivec2 tile=p/4, m=max((n+3)/4,ivec2(1));
    vec2 f=fract(vec2(p)/4.0);f=f*f*(3.0-2.0*f);
    float a=maker_ps_rand(tile),b=maker_ps_rand(maker_ps_address(tile+ivec2(1,0),m));
    float c=maker_ps_rand(maker_ps_address(tile+ivec2(0,1),m)),d=maker_ps_rand(maker_ps_address(tile+ivec2(1),m));
    float smoothNoise=mix(mix(a,b,f.x),mix(c,d,f.x),f.y)*2.0-1.0;
    float smallNoise=maker_ps_rand(p+ivec2(831,379))*2.0-1.0;
    return clamp(PS_BIAS+PS_NOISE*(.8*smoothNoise+.2*smallNoise),-1.0,1.0);
}
void mainImage(out vec4 color,in vec2 pixel){
    ivec2 n=min(ivec2(PS_GRID),ivec2(iResolution.xy)),p=ivec2(pixel);
    if(any(greaterThanEqual(p,n))){color=vec4(0);return;}
    if(iFrame==0){color=vec4(maker_ps_init(p,n),0.0,0.0,1.0);return;}
    float phi=maker_ps_phi(p,n),mu=maker_ps_mu(p,n);
    float lapMu=maker_ps_mu(p+ivec2(1,0),n)+maker_ps_mu(p-ivec2(1,0),n)
               +maker_ps_mu(p+ivec2(0,1),n)+maker_ps_mu(p-ivec2(0,1),n)-4.0*mu;
    // dt <= .016, beta <= 1.2, kappa <= 1.0, M <= 1.0.
    float next=phi+.016*PS_MOBILITY*PS_SPEED*makerFeedbackStep()*lapMu;
    // An emergency finite bound only; normal stable evolution conserves mean phi.
    if(!(abs(next)<=1.35))next=clamp(phi,-1.35,1.35);
    color=vec4(next,0.0,0.0,1.0);
}
