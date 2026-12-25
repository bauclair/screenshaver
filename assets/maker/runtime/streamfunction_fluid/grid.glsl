// Shared numerical domain. State = (vorticity, streamfunction, tracer, initialized).
// The spherical-map mode is a planar strip with periodic longitude and faded caps;
// it is not a metric-correct spherical Navier-Stokes solver.
int vsfSize(){return max(1,min(VSF_GRID,min(int(iResolution.x),int(iResolution.y))));}
ivec2 vsfIndex(ivec2 p,int n){
    p.x=(p.x%n+n)%n;
    p.y=VSF_BOUNDARY==0?(p.y%n+n)%n:clamp(p.y,0,n-1);
    return p;
}
vec4 vsfCell(ivec2 p,int n){return texelFetch(iChannel0,vsfIndex(p,n),0);}
float vsfCap(vec2 uv){
    return VSF_BOUNDARY==0?1.0:smoothstep(0.0,0.075,min(uv.y,1.0-uv.y));
}
float vsfInitPsi(ivec2 p,int n){
    vec2 uv=(vec2(vsfIndex(p,n))+.5)/float(n);
    vec2 q=6.28318530718*uv;
    float s=float(VSF_SEED)*0.01745329252;
    float psi=float(n)*(.075*sin(q.x*2.0+s)*cos(q.y*2.0-s)
                       +.045*cos(q.x*3.0-q.y+s*1.31)
                       +.024*sin(q.x+3.0*q.y-s*.7));
    return psi*vsfCap(uv);
}
vec4 vsfInit(ivec2 p,int n){
    vec2 uv=(vec2(p)+.5)/float(n);
    float psi=vsfInitPsi(p,n);
    float omega=4.0*psi-vsfInitPsi(p+ivec2(1,0),n)-vsfInitPsi(p-ivec2(1,0),n)
                      -vsfInitPsi(p+ivec2(0,1),n)-vsfInitPsi(p-ivec2(0,1),n);
    float s=float(VSF_SEED)*0.0361;
    vec2 q=6.28318530718*uv;
    float dye=.5+.25*sin(3.0*q.x+s+sin(2.0*q.y-s))+.18*cos(4.0*q.y+q.x+s);
    return vec4(clamp(omega,-2.0,2.0),psi,mix(.5,dye,vsfCap(uv)),1.0);
}
vec2 vsfVelocity(ivec2 p,int n){
    float a=vsfCell(p+ivec2(0,1),n).g-vsfCell(p-ivec2(0,1),n).g;
    float b=vsfCell(p-ivec2(1,0),n).g-vsfCell(p+ivec2(1,0),n).g;
    vec2 v=.5*vec2(a,b);
    if(VSF_BOUNDARY!=0) v*=vsfCap((vec2(vsfIndex(p,n))+.5)/float(n));
    return v*min(1.0,2.5/max(length(v),1e-5));
}
// Monotone cubic Hermite reconstruction: minmod-limited adjacent slopes,
// rather than the overshooting cubic convolution used by many fluid shaders.
vec2 vsfSlope(vec2 a,vec2 b){
    return .5*(sign(a)+sign(b))*min(abs(a),abs(b));
}
vec2 vsfCubic(vec2 a,vec2 b,vec2 c,vec2 d,float t){
    vec2 m0=vsfSlope(b-a,c-b),m1=vsfSlope(c-b,d-c);
    float t2=t*t,t3=t2*t;
    return (2.0*t3-3.0*t2+1.0)*b+(t3-2.0*t2+t)*m0
          +(-2.0*t3+3.0*t2)*c+(t3-t2)*m1;
}
vec2 vsfAdvected(vec2 cell,int n,float sharpness){
    ivec2 p=ivec2(floor(cell));vec2 f=fract(cell);
    vec2 rows[4];
    for(int j=0;j<4;j++){
        ivec2 q=p+ivec2(0,j-1);
        vec2 a=vsfCell(q-ivec2(1,0),n).rb,b=vsfCell(q,n).rb;
        vec2 c=vsfCell(q+ivec2(1,0),n).rb,d=vsfCell(q+ivec2(2,0),n).rb;
        rows[j]=mix(mix(b,c,f.x),vsfCubic(a,b,c,d,f.x),sharpness);
    }
    return mix(mix(rows[1],rows[2],f.y),vsfCubic(rows[0],rows[1],rows[2],rows[3],f.y),sharpness);
}
vec2 vsfLinearVelocity(vec2 cell,int n){
    ivec2 p=ivec2(floor(cell));vec2 f=fract(cell);
    return mix(mix(vsfVelocity(p,n),vsfVelocity(p+ivec2(1,0),n),f.x),
               mix(vsfVelocity(p+ivec2(0,1),n),vsfVelocity(p+ivec2(1,1),n),f.x),f.y);
}
