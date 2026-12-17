// Independent bounded, depth-aware aperture gather. Buffer RGB is scene color,
// A is positive linear ray distance. Integer fetches prevent depth interpolation.
vec4 maker_dof_read(sampler2D scene, vec2 pixel, ivec2 dims) {
    return texelFetch(scene, clamp(ivec2(floor(pixel)),ivec2(0),dims-1),0);
}
float maker_dof_coc(float z,float focus,float aperture,float radius) {
    return radius*clamp(aperture*(z-focus)/max(z,0.0001),-1.0,1.0);
}
vec2 maker_dof_offset(float i,float count,float blades,float angle,float aspect) {
    // Stratified radial area samples, with a deterministic irrational azimuth.
    float r=sqrt((i+0.5)/count);
    float theta=6.28318530718*fract(i*0.7548776662466927);
    float n=floor(blades+0.5);
    if(n>=3.0) {
        float sector=6.28318530718/n;
        r*=cos(0.5*sector)/cos(mod(theta-angle+0.5*sector,sector)-0.5*sector);
    }
    return r*vec2(cos(theta),sin(theta))*vec2(min(aspect,1.0),min(1.0/aspect,1.0));
}
float maker_dof_weight(vec4 s,float distance,float centerZ,float focus,float aperture,float radius,float tolerance) {
    float footprint=abs(maker_dof_coc(s.a,focus,aperture,radius));
    float coverage=1.0-smoothstep(max(footprint-0.65,0.0),footprint+0.65,distance);
    // A farther tap must not wash out a foreground edge.
    float occlusion=1.0-smoothstep(tolerance,2.0*tolerance,max(s.a-centerZ,0.0));
    return coverage*occlusion;
}
vec3 maker_dof_resolve(sampler2D scene,vec2 uv,float focus,float aperture,float maxRadius,
                       float blades,float rotation,float aspect,float samples,float chromatic,float edgeTolerance) {
    ivec2 dims=textureSize(scene,0);
    vec2 pixel=uv*vec2(dims);
    vec4 center=maker_dof_read(scene,pixel,dims);
    float f=max(focus,0.05),a=clamp(aperture,0.0,4.0),r=clamp(maxRadius,0.0,48.0);
    if(a<=0.0||r<=0.0)return center.rgb;
    float z=max(center.a,0.0001);
    float coc=abs(maker_dof_coc(z,f,a,r));
    float tolerance=max(edgeTolerance*f,0.0001);
    float angle=rotation*0.017453292519943295;
    int n=int(clamp(floor(samples+0.5),8.0,48.0));
    vec3 sum=center.rgb,weights=vec3(1.0);
    vec3 foreground=vec3(0.0);float foregroundWeight=0.0;
    float spread=r*min(a*4.0,1.0);
    float ch=clamp(chromatic,0.0,0.25);
    for(int i=0;i<48;++i) {
        if(i>=n)break;
        vec2 off=maker_dof_offset(float(i),float(n),blades,angle,clamp(aspect,0.5,2.0));
        if(coc>0.5) {
            vec2 d=off*coc;
            vec4 g=maker_dof_read(scene,pixel+d,dims);
            float wg=maker_dof_weight(g,length(d),z,f,a,r,tolerance);
            vec3 col=g.rgb,w=vec3(wg);
            if(ch>0.0) {
                vec2 dr=d*(1.0+ch),db=d*(1.0-ch);
                vec4 red=maker_dof_read(scene,pixel+dr,dims);
                vec4 blue=maker_dof_read(scene,pixel+db,dims);
                col=vec3(red.r,g.g,blue.b);
                w=vec3(maker_dof_weight(red,length(dr)/(1.0+ch),z,f,a,r,tolerance),wg,
                       maker_dof_weight(blue,length(db)/(1.0-ch),z,f,a,r,tolerance));
            }
            sum+=col*w;weights+=w;
        }
        // A separate wide gather lets out-of-focus foreground spill over an
        // in-focus background without blurring the background through it.
        vec2 fd=off*spread;
        vec4 nearTap=maker_dof_read(scene,pixel+fd,dims);
        float nearCoc=-maker_dof_coc(nearTap.a,f,a,r);
        float wNear=(1.0-smoothstep(max(nearCoc-0.65,0.0),max(nearCoc+0.65,0.65),length(fd)))
            *smoothstep(tolerance,2.0*tolerance,z-nearTap.a)*smoothstep(0.5,1.5,nearCoc);
        foreground+=nearTap.rgb*wNear;foregroundWeight+=wNear;
    }
    vec3 result=sum/max(weights,vec3(1e-6));
    float coverage=clamp(foregroundWeight/float(n)*1.65,0.0,1.0);
    return mix(result,foreground/max(foregroundWeight,1e-6),coverage);
}
