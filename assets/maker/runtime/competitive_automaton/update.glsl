// Competitive multi-species outer-totalistic cellular automaton.
// Original implementation; all state samples are exact texels.
uint maker_ca_hash(uvec3 k){
    uint h=k.x*747796405u+k.y*2891336453u+k.z*277803737u+CA_SEED*1597334677u;
    h=(h^(h>>16u))*2246822519u;
    h=(h^(h>>13u))*3266489917u;
    return h^(h>>16u);
}
float maker_ca_random(ivec2 p,uint generation,uint stream){
    return float(maker_ca_hash(uvec3(uvec2(p),generation*19u+stream))>>8u)*(1.0/16777216.0);
}
ivec2 maker_ca_wrap(ivec2 p,ivec2 n){return (p%n+n)%n;}
int maker_ca_species(ivec2 p,ivec2 n){
    if(CA_BOUNDARY==1 && any(notEqual(clamp(p,ivec2(0),n-1),p)))return 0;
    p=CA_BOUNDARY==0?maker_ca_wrap(p,n):clamp(p,ivec2(0),n-1);
    return clamp(int(floor(texelFetch(iChannel0,p,0).r+.5)),0,CA_SPECIES);
}
vec4 maker_ca_init(ivec2 p,ivec2 n){
    vec2 q=(vec2(p)+.5)/vec2(n)-.5;
    float rand=maker_ca_random(p,0u,1u);
    int species=1+int(floor(maker_ca_random(p,0u,2u)*float(CA_SPECIES)));
    if(CA_INIT==1)species=1+min(CA_SPECIES-1,int((q.x+.5)*float(CA_SPECIES)));
    if(CA_INIT==2)species=1+min(CA_SPECIES-1,int(fract(atan(q.y,q.x+1e-7)/6.283185307+1.0)*float(CA_SPECIES)));
    if(CA_INIT==3){
        ivec2 tile=p/max(n/8,ivec2(1));
        species=1+int(floor(maker_ca_random(tile,0u,3u)*float(CA_SPECIES)));
    }
    return vec4(rand<CA_DENSITY?float(species):0.0,0.0,0.0,0.0);
}
void mainImage(out vec4 color,in vec2 pixel){
    ivec2 n=min(ivec2(CA_GRID),ivec2(iResolution.xy));
    ivec2 p=ivec2(pixel);
    if(any(greaterThanEqual(p,n))){color=vec4(0);return;}
    if(iFrame==0){color=maker_ca_init(p,n);return;}
    vec4 old=texelFetch(iChannel0,p,0);
    float credit=old.a+CA_SPEED*makerFeedbackStep();
    if(credit<.999999){color=vec4(old.rgb,credit);return;}
    credit=max(0.0,credit-1.0);
    uint gen=uint(mod(old.b+1.0,65521.0));
    int counts[5];for(int i=0;i<5;++i)counts[i]=0;
    for(int y=-1;y<=1;++y)for(int x=-1;x<=1;++x){
        if(x==0&&y==0)continue;
        counts[maker_ca_species(p+ivec2(x,y),n)]++;
    }
    int population=8-counts[0];
    int self=clamp(int(floor(old.r+.5)),0,CA_SPECIES);
    // Choose a majority species, rotating the starting index deterministically to break ties.
    int start=int(floor(maker_ca_random(p,gen,4u)*float(CA_SPECIES)));
    int winner=1+start;
    for(int i=1;i<4;++i){
        if(i>=CA_SPECIES)break;
        int candidate=1+(start+i)%CA_SPECIES;
        if(counts[candidate]>counts[winner])winner=candidate;
    }
    int next=0;
    int lo=min(CA_SURVIVE_MIN,CA_SURVIVE_MAX),hi=max(CA_SURVIVE_MIN,CA_SURVIVE_MAX);
    if(self!=0 && population>=lo && population<=hi){
        next=self;
        if(winner!=self&&counts[winner]>counts[self]&&maker_ca_random(p,gen,5u)<CA_COMPETITION)next=winner;
    }else if(self==0 && population==CA_BIRTH && population>0){next=winner;}
    if(self==0 && next==0 && maker_ca_random(p,gen,6u)<CA_IMMIGRATION)
        next=1+int(floor(maker_ca_random(p,gen,7u)*float(CA_SPECIES)));
    if(next!=0 && maker_ca_random(p,gen,8u)<CA_MUTATION){
        int shift=1+int(floor(maker_ca_random(p,gen,9u)*float(CA_SPECIES-1)));
        next=1+(next-1+shift)%CA_SPECIES;
    }
    float age=next!=0&&next==self?min(old.g+1.0/64.0,1.0):0.0;
    color=vec4(float(next),age,float(gen),credit);
}
