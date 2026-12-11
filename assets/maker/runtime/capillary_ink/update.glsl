// R: water, G: mobile pigment, B: pigment fixed to paper.
float paperPore(ivec2 p) {
    uint h = uint(p.x) * 1597334677u ^ uint(p.y) * 3812015801u;
    h = (h ^ (h >> 16u)) * 2246822519u;
    return float(h >> 8u) / 16777216.0;
}

vec2 paperDropCenter(int event) {
    return mix(vec2(0.09), vec2(0.91),
               vec2(paperPore(ivec2(event, 17)), paperPore(ivec2(event, 59))));
}

float paperDropRadius(int event) {
    return mix(0.025, 0.050, paperPore(ivec2(event, 117)));
}

float paperDrop(vec2 p, int event) {
    float radius = paperDropRadius(event);
    return 1.0 - smoothstep(0.18 * radius, radius, distance(p, paperDropCenter(event)));
}

float paperBranchFront(vec2 p, vec2 a, vec2 b, float width, vec2 span, vec2 fronts) {
    vec2 axis = b - a;
    float along = clamp(dot(p - a, axis) / max(dot(axis, axis), 1e-8), 0.0, 1.0);
    float separation = length(p - a - along * axis);
    float strand = 1.0 - smoothstep(0.22 * width, width, separation);
    // Deposit only the newly reached part of the strand. The pigment behind
    // the advancing tip continues to diffuse independently through the paper.
    float arrival = mix(span.x, span.y, along);
    vec2 reached = smoothstep(vec2(arrival - 0.055), vec2(arrival), fronts);
    return strand * max(0.0, reached.y - reached.x) * (1.0 - 0.44 * along);
}

float paperCapillaryFront(vec2 p, vec2 gridSize, int event, vec2 fronts) {
    float radius = paperDropRadius(event);
    vec2 offset = p - paperDropCenter(event);
    float r = length(offset);
    if (r < 0.70 * radius || r > radius + 0.011 + 0.079 * PAPER_CAPILLARY) return 0.0;

    float capillaries = 0.0;
    float width = 0.95 / max(1.0, min(gridSize.x, gridSize.y));
    float rotation = 6.2831853 * paperPore(ivec2(event, 137));
    for (int i = 0; i < 9; ++i) {
        float jitter = paperPore(ivec2(event, 181 + 7*i));
        float angle = rotation + 0.6981317 * (float(i) + 0.62 * jitter);
        vec2 radial = vec2(cos(angle), sin(angle));
        vec2 tangent = vec2(-radial.y, radial.x);
        float reach = (0.008 + 0.044 * PAPER_CAPILLARY) * (0.46 + 0.54 * jitter);
        float bend = 2.0 * paperPore(ivec2(event, 277 + 11*i)) - 1.0;
        vec2 start = 0.86 * radius * radial;
        vec2 fork = (radius + 0.44 * reach) * radial + 0.22 * reach * bend * tangent;
        vec2 tip = (radius + reach) * radial + 0.36 * reach * bend * tangent;
        vec2 twig = fork + reach * (0.34 * radial + (bend < 0.0 ? 0.52 : -0.52) * tangent);
        float endTime = mix(0.79, 1.0, jitter);
        float forkTime = 0.44 * endTime;
        float stalk = paperBranchFront(offset, start, fork, width, vec2(0.10, forkTime), fronts);
        float mainTip = paperBranchFront(offset, fork, tip, 0.84 * width, vec2(forkTime, endTime), fronts);
        float sideTip = paperBranchFront(offset, fork, twig, 0.74 * width, vec2(forkTime, 0.94*endTime), fronts);
        capillaries = max(capillaries, max(stalk, max(mainTip, 0.78 * sideTip)));
    }
    return 0.52 * PAPER_CAPILLARY * capillaries;
}

float paperGrowingEdges(vec2 p, vec2 size, int newest, float elapsed, float dt) {
    if (PAPER_CAPILLARY <= 0.0 || PAPER_DROPS <= 0.0 || dt <= 0.0) return 0.0;
    float ink = 0.0;
    float previousTime = max(0.0, elapsed - dt / 60.0);
    // At twelve drops per second, at most twelve drops have fronts in flight.
    for (int i = 0; i < 12; ++i) {
        int event = newest - i;
        if (event < 0) break;
        float birth = float(event) / PAPER_DROPS;
        vec2 fronts = (vec2(previousTime, elapsed) - birth - 0.07) / 0.82;
        if (fronts.x >= 1.0) break;
        if (fronts.y > 0.0) ink += paperCapillaryFront(p, size, event, fronts);
    }
    return ink;
}

void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(192));
    ivec2 cell = ivec2(pixel);
    color = vec4(0.0);
    if (any(greaterThanEqual(cell, size))) return;
    // Keep a bounded event marker in alpha so a drop is applied once even
    // when many rendered frames share the same fractional simulation tick.
    float elapsed = makerFeedbackTime(60.0, 8192.0);
    int event = int(floor(elapsed * PAPER_DROPS));
    float marker = float(event % 1024);
    vec4 previous = iFrame == 0 ? vec4(0.0, 0.0, 0.0, -1.0)
                                : texelFetch(iChannel0, cell, 0);
    float ink = PAPER_DROPS > 0.0 && previous.a != marker
              ? paperDrop(pixel / vec2(size), event) : 0.0;
    if (iFrame == 0) {
        color = vec4(ink, 0.76 * ink, 0.0, marker);
        return;
    }

    vec3 here = previous.rgb;
    float pore = paperPore(cell);
    vec2 fiber = vec2(cos(PAPER_ANGLE), sin(PAPER_ANGLE));
    vec2 flux = vec2(0.0);
    float driest = here.r;
    const ivec2 edges[4] = ivec2[4](ivec2(1,0), ivec2(-1,0), ivec2(0,1), ivec2(0,-1));
    for (int i = 0; i < 4; ++i) {
        ivec2 neighbor = clamp(cell + edges[i], ivec2(0), size - 1);
        vec2 there = texelFetch(iChannel0, neighbor, 0).rg;
        float parallel = dot(fiber, vec2(edges[i]));
        float grain = mix(1.0, 0.28 + 0.72 * parallel * parallel, PAPER_GRAIN);
        float permeability = 0.45 + 0.55 * (pore + paperPore(neighbor)) * 0.5;
        float movement = PAPER_WICK * grain * permeability;
        float waterFlow = movement * (there.r - here.r);
        float sourcePigment = waterFlow >= 0.0 ? there.g / max(there.r, 0.035)
                                               : here.g / max(here.r, 0.035);
        float pigmentDiffusion = 0.16 * movement * min(here.r, there.r) * (there.g - here.g);
        flux += vec2(waterFlow, waterFlow * sourcePigment + pigmentDiffusion);
        driest = min(driest, there.r);
    }
    float dt = makerFeedbackStep();
    ink += paperGrowingEdges(pixel / vec2(size), vec2(size), event, elapsed, dt);
    float water = max(0.0, here.r + dt * flux.x);
    float pigment = max(0.0, here.g + dt * flux.y);
    float evaporation = min(water, dt * PAPER_DRY * (0.7 + 0.6 * pore));
    float meniscus = clamp(6.0 * (here.r - driest), 0.0, 1.0);
    float deposit = min(pigment, pigment * evaporation / max(water, 0.00001)
                             * (0.82 + PAPER_RING * meniscus));
    water -= evaporation;
    if (water < 0.00001) deposit = pigment;
    float dryPigment = here.b + deposit;
    if (PAPER_VANISH != 0) {
        dryPigment = here.b * exp2(-dt / (60.0 * PAPER_HALF_LIFE)) + deposit;
    }
    float addedWater = min(ink, max(0.0, 1.0 - water));
    color = vec4(water + addedWater, pigment - deposit + 0.76 * addedWater, dryPigment, marker);
}
