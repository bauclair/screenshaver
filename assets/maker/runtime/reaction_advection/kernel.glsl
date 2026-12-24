// Bounded, transported excitable-medium model. Both host adapters use this
// kernel and implement sampling of the two independent persistent channels.
float radvHash(vec2 cell){
    vec3 q=fract(vec3(cell.x,cell.y,cell.x+cell.y)*vec3(.1031,.11369,.13787)+RADV_SEED*.00137);
    q+=dot(q,q.yzx+19.19);
    return fract((q.x+q.y)*q.z);
}
vec2 radvPerp(vec2 p){return vec2(-p.y,p.x);}
vec2 radvVortex(vec2 p,vec2 c){
    vec2 q=p-c;return radvPerp(q)/(.09+dot(q,q));
}
vec2 radvVelocity(vec2 p,float time){
    vec2 q=p-.5;
    vec2 v=radvVortex(p,vec2(.5))*RADV_ROTATION;
    if(RADV_FLOW==1) v=RADV_ROTATION*.7*(radvVortex(p,vec2(.31,.47))-radvVortex(p,vec2(.69,.53)));
    if(RADV_FLOW==2) v= q*RADV_RADIAL*2.5;
    if(RADV_FLOW==3) v=-q*RADV_RADIAL*2.5;
    if(RADV_FLOW==4) v=.7*v+q*RADV_RADIAL*2.0;
    if(RADV_FLOW==5){
        vec2 a=6.2831853*p+vec2(.22*time,-.13*time);
        v=RADV_ROTATION*vec2(sin(a.x)*cos(a.y),-cos(a.x)*sin(a.y));
        v+=.38*RADV_RADIAL*vec2(cos(2.0*a.y+a.x),sin(2.0*a.x-a.y));
    }
    return v/max(1.0,length(v));
}
vec2 radvRead(vec2 p);
vec2 radvStep(vec2 p,vec2 texel,float dt,float tick,bool reset){
    // Randomized but spatially coherent excitation patches with refractory
    // wakes. The seed is stable for a given numerical host.
    vec2 cell=floor(p*14.0);vec2 local=fract(p*14.0)-.5;
    float seed=radvHash(cell);
    if(reset){
        float u=step(.67,seed)*(1.0-smoothstep(.25,.48,length(local)));
        float v=.3*step(.59,radvHash(cell+vec2(7,19)))*(1.0-u);
        return vec2(.94*u,v);
    }
    float time=mod(tick/30.0,8192.0);
    float travel=.009*RADV_SPEED*dt;
    vec2 mid=p-.5*travel*radvVelocity(p,time);
    vec2 dep=p-travel*radvVelocity(mid,time);
    vec2 a=radvRead(dep);
    vec2 avg=.25*(radvRead(dep+vec2(texel.x,0))+radvRead(dep-vec2(texel.x,0))
                 +radvRead(dep+vec2(0,texel.y))+radvRead(dep-vec2(0,texel.y)));
    a=mix(a,avg,clamp(RADV_DIFFUSION*4.0*dt,0.0,.96));
    float u=clamp(a.x,0.0,1.0),v=clamp(a.y,0.0,1.0);
    float threshold=(v+RADV_THRESHOLD)/.72;
    // Cubic excitation and a slower refractory recovery; updates are bounded.
    float du=RADV_REACTION*u*(1.0-u)*(u-threshold);
    float dv=RADV_RECOVERY*(u-v);
    vec2 c=.5+.30*vec2(cos(time*.61+RADV_SEED*.013),sin(time*.83));
    vec2 delta=fract(p-c+.5)-.5;
    float moving=exp(-dot(delta,delta)*900.0)*(.55+.45*sin(time*1.8));
    float outer=1.0-smoothstep(.012,.085,min(min(p.x,1.0-p.x),min(p.y,1.0-p.y)));
    float grain=radvHash(cell+floor(tick/60.0)*vec2(13,7));
    float inject=RADV_PERTURBATION*.21*moving+RADV_BOUNDARY*.13*outer*step(.86,grain);
    return clamp(a+dt*vec2(du+inject*(1.0-u),dv),0.0,1.0);
}
