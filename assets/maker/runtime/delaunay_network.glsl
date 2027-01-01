MakerDelDistances DEL_PREFIXfield(vec3 position,vec3 center,float time,float radius,
    float edge_width,float vertex_width,float max_length,float visibility,vec3 orientation,vec3 rpm){
    float scale=max(radius,0.001);
    vec3 angle=maker_del_angles(orientation,rpm,time);
    vec3 p=maker_del_inverse((position-center)/scale,cos(angle),sin(angle));
    float edge_d=10000.0,vertex_d=10000.0;
    if(visibility<1.5){
#if __VERSION__ >= 130
        for(int i=0;i<DEL_EDGE_COUNT;++i){
            ivec2 e=DEL_PREFIXedges[i];
            maker_del_edge_distance(p,DEL_PREFIXpoints[e.x],DEL_PREFIXpoints[e.y],edge_width,max_length,edge_d);
        }
#else
DEL_FIELD_EDGES
#endif
    }
    if(visibility<0.5||visibility>=1.5){
#if __VERSION__ >= 130
        for(int i=0;i<DEL_POINT_COUNT;++i){
            vertex_d=min(vertex_d,length(p-DEL_PREFIXpoints[i])-vertex_width);
        }
#else
DEL_FIELD_POINTS
#endif
    }
    return MakerDelDistances(min(edge_d,vertex_d)*scale,edge_d*scale,vertex_d*scale);
}
vec3 DEL_PREFIXcolor(vec3 position,vec3 center,float time,float radius,
    float edge_width,float vertex_width,float max_length,float visibility,vec3 orientation,vec3 rpm,
    vec3 edge_color,vec3 vertex_color,vec3 background){
    float scale=max(radius,0.001);
    vec3 angle=maker_del_angles(orientation,rpm,time);
    vec3 cs=cos(angle),sn=sin(angle);
    vec2 screen=(position.xy-center.xy)/scale;
    // All procedural layouts, including the cube, fit inside this sphere.
    if(dot(screen,screen)>3.65)return background;
    vec3 ro=maker_del_inverse(vec3(screen,4.0),cs,sn);
    vec3 rd=maker_del_inverse(vec3(0.0,0.0,-1.0),cs,sn);
    vec3 normal=vec3(0.0);
    float best=8.0,kind=-1.0;
    if(visibility<1.5){
#if __VERSION__ >= 130
        for(int i=0;i<DEL_EDGE_COUNT;++i){
            ivec2 e=DEL_PREFIXedges[i];
            maker_del_edge_ray(ro,rd,DEL_PREFIXpoints[e.x],DEL_PREFIXpoints[e.y],edge_width,max_length,best,normal,kind);
        }
#else
DEL_COLOR_EDGES
#endif
    }
    if(visibility<0.5||visibility>=1.5){
#if __VERSION__ >= 130
        for(int i=0;i<DEL_POINT_COUNT;++i){
            maker_del_vertex_ray(ro,rd,DEL_PREFIXpoints[i],vertex_width,best,normal,kind);
        }
#else
DEL_COLOR_POINTS
#endif
    }
    if(kind<0.0)return background;
    vec3 light=maker_del_inverse(normalize(vec3(-0.45,0.65,1.0)),cs,sn);
    float diffuse=max(dot(normal,light),0.0);
    float spec=pow(max(dot(normal,normalize(light-rd)),0.0),32.0);
    vec3 base=mix(edge_color,vertex_color,kind);
    return base*(0.28+0.72*diffuse)+vec3(0.30*spec);
}
