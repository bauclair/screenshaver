// Integrate compact normalized irradiance footprints, rather than rasterizing
// projected ray triangles. Each source ray carries its incident sample area.
float maker_rc_neighbor(ivec2 p,ivec2 axis,ivec2 base,vec2 pos){
    float sum=0.0,count=0.0;
    for(int k=-1;k<=1;k+=2){
        ivec2 q=p+k*axis;
        if(any(lessThan(q,ivec2(0)))||any(greaterThanEqual(q,ivec2(MRC_GRID))))continue;
        vec4 n=texelFetch(iChannel0,base+q,0);
        if(n.w<.5)continue;
        float d=length(n.xy-pos);
        // Reject footprint growth across large discontinuities.
        if(d<=MRC_MAX_R*2.0){sum+=d;count+=1.0;}
    }
    return count>0.0?sum/count:MRC_PITCH;
}
vec4 maker_rc_gather(ivec2 cell){
    if(any(greaterThanEqual(cell,ivec2(MRC_MAP))))return vec4(0.0);
    vec2 p=((vec2(cell)+.5)/float(MRC_MAP)*2.0-1.0)*MRC_HALF;
    vec3 energy=vec3(0.0);
    float coverage=0.0;
    for(int band=0;band<3;band++){
        if(band>=MRC_BANDS)break;
        ivec2 atlas=ivec2(band-band/2*2,band/2);
        ivec2 base=atlas*MRC_GRID;
        float total=0.0;
        for(int j=0;j<8;j++){
            if(j>=MRC_TILES)break;
            for(int i=0;i<8;i++){
                if(i>=MRC_TILES)break;
                ivec2 tile=ivec2(i,j);
                vec4 box=texelFetch(iChannel1,atlas*MRC_TILES+tile,0);
                if(any(lessThan(p,box.xy))||any(greaterThan(p,box.zw)))continue;
                for(int v=0;v<8;v++)for(int u=0;u<8;u++){
                    ivec2 ray=tile*8+ivec2(u,v);
                    vec4 h=texelFetch(iChannel0,base+ray,0);
                    if(h.w<.5)continue;
                    vec2 delta=p-h.xy;
                    float d2=dot(delta,delta);
                    if(d2>=MRC_MAX_R*MRC_MAX_R)continue;
                    float dx=maker_rc_neighbor(ray,ivec2(1,0),base,h.xy);
                    float dy=maker_rc_neighbor(ray,ivec2(0,1),base,h.xy);
                    float radius=clamp(.85*sqrt(max(dx*dy,0.0)),MRC_MIN_R,MRC_MAX_R);
                    float q=d2/(radius*radius);
                    if(q>=1.0)continue;
                    float k=(1.0-q)*(1.0-q);
                    // Integral of (1-r^2/R^2)^2 over the disc is pi R^2/3.
                    total+=h.z*MRC_PITCH*MRC_PITCH*3.0*k/(3.14159265359*radius*radius);
                    coverage+=k;
                }
            }
        }
        if(MRC_BANDS==1)energy=vec3(total);
        else if(band==0)energy.r=total;
        else if(band==1)energy.g=total;
        else energy.b=total;
    }
    return vec4(energy,1.0-exp(-coverage/float(MRC_BANDS)));
}
