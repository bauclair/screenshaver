// Pass B: solve the five-point discrete Poisson equation -Laplace(psi)=omega
// with two weighted Jacobi sweeps, using the newly transported right-hand side.
float vsfJacobi(ivec2 p,int n,float weight){
    vec4 c=vsfCell(p,n);
    float sum=vsfCell(p+ivec2(1,0),n).g+vsfCell(p-ivec2(1,0),n).g
             +vsfCell(p+ivec2(0,1),n).g+vsfCell(p-ivec2(0,1),n).g;
    float cap=vsfCap((vec2(vsfIndex(p,n))+.5)/float(n));
    return mix(c.g,(sum+c.r)*.25,weight)*cap;
}
void mainImage(out vec4 color,in vec2 pixel){
    int n=vsfSize();
    ivec2 p=ivec2(pixel);color=vec4(0.0);
    if(any(greaterThanEqual(p,ivec2(n))))return;
    vec4 c=vsfCell(p,n);
    float dt=clamp(makerFeedbackStep(),0.0,1.0)*VSF_SPEED;
    if(iFrame==0 || dt<=0.0){color=c;return;}
    float w=clamp(.8*dt,0.0,.95);
    float center=vsfJacobi(p,n,w);
    float sum=vsfJacobi(p+ivec2(1,0),n,w)+vsfJacobi(p-ivec2(1,0),n,w)
             +vsfJacobi(p+ivec2(0,1),n,w)+vsfJacobi(p-ivec2(0,1),n,w);
    float cap=vsfCap((vec2(p)+.5)/float(n));
    float psi=mix(center,(sum+c.r)*.25,w)*cap;
    // Bound the undetermined constant mode and any exceptional state.
    psi=clamp(psi*exp(-.0005*dt),-2.0*float(n),2.0*float(n));
    color=vec4(c.r,psi,c.b,1.0);
}
