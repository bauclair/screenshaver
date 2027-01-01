    // Reproduce the original 32-chord rebase and serial recurrence. Direct
    // sin/cos at every vertex changes the original floating-point path.
    int i=int(gl_FragCoord.x);
    if(i>=count){fragColor=vec4(0.0);return;}
    int base=(i/32)*32;
    float id=float(base);
    float target=mod(factor*id+offset,n);
    if(mapping>=0.5)target=mod(floor(target+0.5),n);
    src=maker_cweb_unit(tau*id/n);dst=maker_cweb_unit(tau*target/n);
    for(int k=0;k<31;++k){
        if(base+k>=i)break;
        src=maker_cweb_rotate(src,sourceStep);
        dst=maker_cweb_rotate(dst,targetStep);
    }
    id=float(i);
    target=mod(factor*id+offset,n);
    if(mapping>=0.5)target=mod(floor(target+0.5),n);
    vec2 s=src,d=mapping>=0.5?maker_cweb_unit(tau*target/n):dst;
    fragColor=vec4(maker_cweb_rotate(s*scale,rot),maker_cweb_rotate(d*scale,rot));
