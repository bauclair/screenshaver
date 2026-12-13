float maker_height_residual_ID(vec3 point) {
    return point.z - HEIGHT_SAMPLE(point.xy);
}

MakerHeightHit maker_height_intersection_ID(vec3 origin, vec3 direction,
        float height_bound, float max_distance, float samples, float normal_step) {
    float travel = max(max_distance,0.001);
    MakerHeightHit miss = MakerHeightHit(vec3(0),vec2(0),vec3(0,0,1),travel,0.0);
    float direction_length = length(direction);
    if (direction_length < 1e-7) return miss;
    vec3 ray = direction/direction_length;
    float bound = max(height_bound,0.001);
    float near_t = 0.0;
    float far_t = travel;
    if (abs(ray.z) < 1e-7) {
        if (abs(origin.z) > bound) return miss;
    } else {
        vec2 slab = (vec2(-bound,bound)-origin.z)/ray.z;
        near_t = max(0.0,min(slab.x,slab.y));
        far_t = min(travel,max(slab.x,slab.y));
        if (far_t < near_t) return miss;
    }

    int count = int(clamp(floor(clamp(samples,8.0,32.0)+0.5),8.0,32.0));
    float lo = near_t;
    float hi = near_t;
    float a = maker_height_residual_ID(origin+ray*lo);
    bool found = abs(a) < 1e-5;
    for (int i=1; i<=32; ++i) {
        if (i>count || found) break;
        hi = mix(near_t,far_t,float(i)/float(count));
        float b = maker_height_residual_ID(origin+ray*hi);
        if (abs(b) < 1e-5) {
            lo = hi;
            found = true;
        } else if ((a < 0.0) != (b < 0.0)) {
            found = true;
        } else {
            lo = hi;
            a = b;
        }
    }
    if (!found) return miss;

    for (int i=0; i<6; ++i) {
        if (hi <= lo) break;
        float mid = 0.5*(lo+hi);
        float b = maker_height_residual_ID(origin+ray*mid);
        if ((a < 0.0) == (b < 0.0)) {
            lo = mid;
            a = b;
        } else {
            hi = mid;
        }
    }
    float distance = 0.5*(lo+hi);
    vec3 point = origin+ray*distance;
    float dx = max(normal_step,0.0001);
    vec2 x = vec2(dx,0), y = vec2(0,dx);
    float gx = HEIGHT_SAMPLE(point.xy+x)-HEIGHT_SAMPLE(point.xy-x);
    float gy = HEIGHT_SAMPLE(point.xy+y)-HEIGHT_SAMPLE(point.xy-y);
    return MakerHeightHit(point,point.xy,normalize(vec3(-gx,-gy,2.0*dx)),distance,1.0);
}
