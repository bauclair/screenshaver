float maker_grid_preset_ID(vec2 uv) {
    float mode=u_nID_deformation;
    float scale=u_nID_frequency;
    float phase=u_time*u_nID_wave_speed;
    if (mode<0.5) return 0.0;
    if (mode<1.5) return 0.64*sin(6.0*scale*uv.x+phase)*cos(5.0*scale*uv.y-0.7*phase);
    if (mode<2.5) {
        float radius=length(uv);
        return 0.83*cos(12.0*scale*radius-phase)*exp(-0.8*radius);
    }
    if (mode<3.5) {
        float x=uv.x*cos(phase)+uv.y*sin(phase);
        return 1.0-cos(clamp(x*scale,-1.5,1.5));
    }
    if (mode<4.5) {
        // Vary the crosswise slope along the length of the sheet.
        return uv.x*sin(1.1*scale*uv.y+phase);
    }
    if (mode<5.5) {
        // A circular paraboloid has a parabolic cross section.
        return 0.5*dot(uv,uv)*(scale*scale/(1.0+scale*scale));
    }
    // Use opposing hyperbolic profiles along X and Y to form a saddle.
    vec2 scaled = uv*scale;
    vec2 profile = sqrt(1.0+scaled*scaled)-1.0;
    return (profile.x-profile.y)/max(sqrt(1.0+scale*scale)-1.0,0.0001);
}

float maker_grid_sample_ID(vec2 xy) {
    vec2 uv = xy / u_nID_half_width;
    return u_nID_strength * clamp(GRID_SOURCE, -1.0, 1.0);
}
GRID_INTERSECTION

bool maker_grid_clip_ID(float origin,float direction,float bound,inout float lo,inout float hi) {
    if (abs(direction)<1e-7) return abs(origin)<=bound;
    vec2 ends=(vec2(-bound,bound)-origin)/direction;
    lo=max(lo,min(ends.x,ends.y));
    hi=min(hi,max(ends.x,ends.y));
    return hi>=lo;
}

// Local-to-world, with X applied first, then Y and Z.
mat3 maker_grid_rotation_ID(vec3 rate) {
    vec3 angle=radians(mod(rate*u_time,360.0));
    vec3 c=cos(angle), s=sin(angle);
    return mat3(
        vec3(c.z*c.y,s.z*c.y,-s.y),
        vec3(c.z*s.y*s.x-s.z*c.x,s.z*s.y*s.x+c.z*c.x,c.y*s.x),
        vec3(c.z*s.y*c.x+s.z*s.x,s.z*s.y*c.x-c.z*s.x,c.y*c.x));
}

// Two-sided ray/triangle test returning barycentric coordinates and travel.
vec3 maker_grid_triangle_ID(vec3 origin,vec3 ray,vec3 a,vec3 b,vec3 c) {
    vec3 ab=b-a, ac=c-a;
    vec3 h=cross(ray,ac);
    float determinant=dot(ab,h);
    if (abs(determinant)<1e-10) return vec3(-1.0);
    vec3 fromA=origin-a;
    vec3 q=cross(fromA,ab);
    vec3 hit=vec3(dot(fromA,h),dot(ray,q),dot(ac,q))/determinant;
    if (hit.x<-1e-6 || hit.y<-1e-6 || hit.x+hit.y>1.0+1e-6 || hit.z<0.0) return vec3(-1.0);
    return hit;
}

vec3 maker_grid_mobius_offset_ID(float angle,float phase) {
    float twist=0.5*angle+phase;
    return vec3(cos(angle)*cos(twist),sin(angle)*cos(twist),sin(twist));
}

MakerGridHit maker_grid_mobius_ID(vec3 origin,vec3 ray,float width) {
    MakerGridHit result=MakerGridHit(vec3(0),vec2(0),vec3(0,0,1),20.0,0.0);
    float radius=0.74*width;
    float halfBand=width*(0.19+0.13*clamp(u_nID_strength,0.0,1.5));
    float closest=max(0.0,-dot(origin,ray));
    vec3 fromCenter=origin+closest*ray;
    if (dot(fromCenter,fromCenter)>(radius+halfBand)*(radius+halfBand)) return result;

    const float tau=6.28318530718;
    const int segments=48;
    float phase=mod(u_time*u_nID_wave_speed,tau);
    vec3 center=vec3(radius,0,0);
    vec3 across=halfBand*maker_grid_mobius_offset_ID(0.0,phase);
    vec3 a=center-across,b=center+across;
    vec2 uv=vec2(0.0);
    for(int i=0;i<segments;++i) {
        float angle=tau*float(i+1)/float(segments);
        center=radius*vec3(cos(angle),sin(angle),0.0);
        across=halfBand*maker_grid_mobius_offset_ID(angle,phase);
        vec3 c=center-across,d=center+across;
        vec3 hit=maker_grid_triangle_ID(origin,ray,a,b,c);
        if(hit.z>=0.0 && hit.z<result.distance) {
            result.distance=hit.z;
            uv=vec2((float(i)+hit.y)/float(segments),hit.x);
            result.mask=1.0;
        }
        hit=maker_grid_triangle_ID(origin,ray,b,d,c);
        if(hit.z>=0.0 && hit.z<result.distance) {
            result.distance=hit.z;
            uv=vec2((float(i)+hit.x+hit.y)/float(segments),1.0-hit.y);
            result.mask=1.0;
        }
        a=c;b=d;
    }
    if(result.mask<0.5) return result;
    float angle=tau*uv.x, twist=0.5*angle+phase;
    float acrossDistance=(2.0*uv.y-1.0)*halfBand;
    vec3 e=vec3(cos(angle),sin(angle),0.0);
    vec3 tangent=vec3(-e.y,e.x,0.0);
    vec3 acrossDirection=maker_grid_mobius_offset_ID(angle,phase);
    vec3 along=(radius+acrossDistance*cos(twist))*tangent
              +0.5*acrossDistance*vec3(-e.xy*sin(twist),cos(twist));
    vec3 normal=normalize(cross(along,acrossDirection));
    result.normal=dot(normal,ray)>0.0?-normal:normal;
    result.hit_position=origin+ray*result.distance;
    result.surface_xy=width*(2.0*clamp(uv,0.0,1.0)-1.0);
    return result;
}

MakerGridResult maker_grid_render_ID(vec3 origin,vec3 direction) {
    MakerGridResult miss=MakerGridResult(vec3(0),0.0,vec3(0,0,1),vec2(0),vec3(0),0.0);
    float magnitude=length(direction);
    if (magnitude<1e-7) return miss;
    vec3 ray=direction/magnitude;
    vec3 rate=vec3(u_nID_rotation_rate_x,u_nID_rotation_rate_y,u_nID_rotation_rate_z);
    bool rotates=any(notEqual(rate,vec3(0.0)));
    mat3 rotation=mat3(1.0);
    if (rotates) {
        rotation=maker_grid_rotation_ID(rate);
        // Rotate the ray into the grid's local coordinates without transpose(),
        // keeping the same shader compatible with GLSL ES 1.00.
        origin=vec3(dot(rotation[0],origin),dot(rotation[1],origin),dot(rotation[2],origin));
        ray=vec3(dot(rotation[0],ray),dot(rotation[1],ray),dot(rotation[2],ray));
    }
    float width=u_nID_half_width;
    MakerGridHit hit;
    if (!GRID_HAS_FIELD && u_nID_deformation>=6.5) {
        hit=maker_grid_mobius_ID(origin,ray,width);
    } else {
        float lo=0.0, hi=20.0;
        if (!maker_grid_clip_ID(origin.x,ray.x,width,lo,hi)) return miss;
        if (!maker_grid_clip_ID(origin.y,ray.y,width,lo,hi)) return miss;
        hit=maker_grid_height_intersection_ID(origin+ray*lo,ray,
            u_nID_strength+0.001,hi-lo,32.0,0.005);
    }
    if (hit.mask<0.5 || any(greaterThan(abs(hit.surface_xy),vec2(width+0.0001)))) return miss;
    vec2 uv=clamp(hit.surface_xy/width*0.5+0.5,0.0,1.0);
    float cells=floor(u_nID_grid_density+0.5);
    vec2 lattice=uv*cells;
    vec2 distanceToLine=abs(fract(lattice+0.5)-0.5);
    float edgeDistance=min(distanceToLine.x,distanceToLine.y);
    float aa=clamp(cells/max(u_resolution.y,1.0)*0.6,0.008,0.20);
    float ink=1.0-smoothstep(max(0.0,u_nID_line_width-aa),u_nID_line_width+aa,edgeDistance);
    if (rotates) {
        hit.normal=rotation*hit.normal;
        hit.hit_position=rotation*hit.hit_position;
    }
    float diffuse=0.25+0.75*max(0.0,dot(hit.normal,normalize(vec3(-0.4,-0.5,1.0))));
    vec3 color=mix(u_nID_surface_color*diffuse,u_nID_line_color,ink);
    return MakerGridResult(color,ink,hit.normal,uv,hit.hit_position,1.0);
}
