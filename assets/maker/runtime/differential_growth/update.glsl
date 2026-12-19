// Ordered differential growth, shared by the planar and spatial modules.
// RGBA32F state: metadata at slot 0, then a contiguous ordered vertex array.
// RGB = position, A = deterministic material coordinate. 16 x 13 slots.
const int DG_CAPACITY = 192;
const int DG_INITIAL = 20;
const int DG_WIDTH = 16;
const int DG_HEIGHT = 13;

ivec2 dgAddress(int slot) { return ivec2(slot % DG_WIDTH, slot / DG_WIDTH); }
vec4 dgRead(int slot) { return texelFetch(iChannel0, dgAddress(slot), 0); }
vec4 dgVertex(int i) { return dgRead(i + 1); }

// Stable integer hashing; no time-dependent random input.
float dgRandom(uint x) {
    x ^= x >> 16u; x *= 0x7feb352du; x ^= x >> 15u;
    x *= 0x846ca68bu; x ^= x >> 16u;
    return float(x & 0x00ffffffu) / 16777216.0;
}
int dgNext(int i, int n) { return i + 1 < n ? i + 1 : 0; }
bool dgClosed() { return DG_SHAPE != 1; }
vec4 dgSeedVertex(int i) {
    float s = float(i) / float(DG_INITIAL - (dgClosed() ? 0 : 1));
    float a = s * 6.28318530718;
    float phase = 6.28318530718 * dgRandom(DG_SEED + 17u);
    float extent = min(DG_SEED_RADIUS, DG_CONFINEMENT * 0.72);
    vec3 p;
    if (DG_SHAPE == 1) {
        p = vec3(extent * (2.0 * s - 1.0), extent * 0.11 * sin(6.2831853*s+phase), 0.0);
        if (DG_SPATIAL) p.z = 0.24*extent*sin(9.424778*s+phase);
    } else {
        float warp = DG_SHAPE == 2 ? 0.22 : 0.045;
        float radius = extent * (1.0 + warp * sin(3.0*a + phase));
        p = vec3(radius*cos(a), radius*sin(a), 0.0);
        if (DG_SPATIAL) p.z = extent * (DG_SHAPE == 2 ? 0.6 : 0.24) * sin(3.0*a+phase);
    }
    return vec4(p,s);
}

vec3 dgSpring(vec3 p, vec3 neighbor, float rest) {
    vec3 d = neighbor-p;
    float len = length(d);
    return d * ((len-rest)/max(len, 1e-6));
}

// Advance all existing vertices from the same previous state (Jacobi update).
// Repulsion excludes the two connected neighbors, not spatially adjacent vertices.
vec4 dgRelax(int i, int n, float dt) {
    vec4 old = dgVertex(i);
    vec3 p = old.xyz, spring = vec3(0.0), smoothForce = vec3(0.0);
    bool hasPrev = dgClosed() || i > 0;
    bool hasNext = dgClosed() || i < n-1;
    int previous = i > 0 ? i-1 : n-1, next = dgNext(i,n);
    float rest = DG_SPACING * (1.0 + DG_IRREGULARITY * 0.35 * sin(old.w*69.0 + float(DG_SEED % 971u)));
    if (hasPrev) spring += dgSpring(p, dgVertex(previous).xyz, rest);
    if (hasNext) spring += dgSpring(p, dgVertex(next).xyz, rest);
    if (hasPrev && hasNext) smoothForce = 0.5*(dgVertex(previous).xyz + dgVertex(next).xyz)-p;

    vec3 repel = vec3(0.0);
    for (int j=0; j<DG_CAPACITY; ++j) {
        if (j>=n) break;
        if (j==i || (hasPrev && j==previous) || (hasNext && j==next)) continue;
        vec3 d = p-dgVertex(j).xyz;
        float d2=dot(d,d);
        if (d2>=DG_REACH*DG_REACH) continue;
        float len=sqrt(d2);
        // Deterministic opposite directions at coincident vertices.
        if (len<1e-6) {
            float angle=6.2831853*dgRandom(uint(min(i,j))+DG_SEED+uint(max(i,j))*197u);
            d=vec3(cos(angle),sin(angle),0.0)*(i<j?1.0:-1.0);
        } else d/=len;
        float weight=1.0-len/DG_REACH;
        repel+=d*(DG_REACH*weight*weight);
    }
    // Fixed bound on displacement; confinement provides space pressure.
    vec3 force=0.54*spring+DG_SMOOTH*smoothForce+DG_REPEL*repel;
    vec3 move=dt*0.26*force;
    // Limit spatial motion to less than half the default tube radius per
    // step. The planar simulation retains its original displacement bound.
    float maxMove=(DG_SPATIAL ? 0.0045 : 0.012) * dt;
    move*=min(1.0,maxMove/max(length(move),1e-6));
    vec3 q=p+move;
    if (!DG_SPATIAL) q.z=0.0;
    q*=min(1.0,DG_CONFINEMENT/max(length(q),1e-6));
    return vec4(q,old.w);
}

int dgChooseEdge(int n) {
    float best=-1.0;
    int index=0;
    int edges=n-(dgClosed()?0:1);
    for (int i=0;i<DG_CAPACITY;++i) {
        if (i>=edges) break;
        vec4 a=dgVertex(i), b=dgVertex(dgNext(i,n));
        float score=length(b.xyz-a.xyz)*(1.0+DG_IRREGULARITY*0.5*
            dgRandom(uint(i)+DG_SEED+uint(n)*237u));
        if (score>best) { best=score; index=i; }
    }
    return index;
}
vec4 dgInsert(int edge,int n,float dt) {
    if (DG_SPATIAL) {
        // Split the edge at the midpoint of the same relaxed endpoints that
        // the other fragments write this step. The two new capsules have
        // exactly the same union as the unsplit relaxed capsule. Irregular
        // spacing and edge selection still develop organic folds naturally.
        vec4 a=dgRelax(edge,n,dt),b=dgRelax(dgNext(edge,n),n,dt);
        return vec4(0.5*(a.xyz+b.xyz),0.5*(a.w+(edge==n-1?1.0:b.w)));
    }
    vec4 a=dgVertex(edge), b=dgVertex(dgNext(edge,n));
    vec3 tangent=b.xyz-a.xyz;
    float l=length(tangent);
    tangent=l>1e-6?tangent/l:vec3(1.0,0.0,0.0);
    vec3 normal=vec3(-tangent.y,tangent.x,0.0);
    if (DG_SPATIAL) {
        vec3 refAxis=abs(tangent.z)<0.9?vec3(0,0,1):vec3(0,1,0);
        normal=normalize(cross(refAxis,tangent));
        float phi=6.2831853*dgRandom(uint(n)*127u+DG_SEED+3u);
        normal=normal*cos(phi)+cross(tangent,normal)*sin(phi);
    }
    float jitter=(dgRandom(uint(n)*53u+DG_SEED+9u)*2.0-1.0);
    vec3 q=0.5*(a.xyz+b.xyz)+normal*jitter*DG_SPACING*(0.14+0.45*DG_IRREGULARITY);
    q*=min(1.0,DG_CONFINEMENT/max(length(q),1e-6));
    float coord=0.5*(a.w+(edge==n-1?1.0:b.w));
    return vec4(q,coord);
}

void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 cell=ivec2(pixel);
    if (any(greaterThanEqual(cell,ivec2(DG_WIDTH,DG_HEIGHT)))) { color=vec4(0.0); return; }
    int slot=cell.y*DG_WIDTH+cell.x;
    vec4 meta=dgRead(0);
    // Metadata holds count, fractional insertion credit, mature age, magic.
    bool init=iFrame==0 || meta.w!=625.0;
    if (!init && DG_HOLD>0.0 && meta.x>=float(DG_LIMIT) && meta.z>=DG_HOLD) init=true;
    if (init) {
        color=slot==0?vec4(float(DG_INITIAL),0,0,625):
            (slot<=DG_INITIAL?dgSeedVertex(slot-1):vec4(0));
        return;
    }
    int n=clamp(int(meta.x+0.5),DG_INITIAL,DG_LIMIT);
    float dt=clamp(makerFeedbackStep(),0.0,1.0);
    float credit=meta.y+DG_RATE*dt;
    bool insert=n<DG_LIMIT && credit>=1.0;
    int nNext=n+(insert?1:0);
    if (slot==0) {
        color=vec4(float(nNext),nNext==DG_LIMIT?0.0:clamp(credit-(insert?1.0:0.0),0.0,1.0),
            n==DG_LIMIT?min(meta.z+dt,1e6):0.0,625.0);
        return;
    }
    int i=slot-1;
    if (i>=nNext) { color=vec4(0); return; }
    if (insert) {
        int edge=dgChooseEdge(n);
        if (i==edge+1) { color=dgInsert(edge,n,dt); return; }
        if (i>edge+1) i--;
    }
    color=dgRelax(i,n,dt);
}
