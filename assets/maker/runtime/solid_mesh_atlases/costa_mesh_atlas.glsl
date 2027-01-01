// Native 12x12 atlas. Same chart and pole cutouts as the direct coarse mesh.
// All old producer offsets and atlas record counts are unmodified.
vec4 maker_costa_atlas(MakerCsSpec s,mat3 rot,int slot){
 if(slot<338){
   int i=slot%169;vec2 uv=maker_mesh_parameter(i);
   MakerCsMap m=maker_costa_map(uv-0.5,s,rot);
   if(m.valid<0.5)return vec4(0);
   return slot<169?maker_mesh_position_record(m.point):maker_mesh_normal_record(m.normal);
 }
 if(slot<626){
   int group=(slot-338)/18,cell=((slot-338)%18)/2;
   ivec2 q=maker_mesh_group_start(group)+ivec2(cell%3,cell/3);
   return maker_costa_hole(q)?vec4(0):maker_mesh_indices(slot-338);
 }
 if(slot<642){
   ivec2 start=maker_mesh_group_start(slot-626);vec2 lo=vec2(1e20),hi=vec2(-1e20);
   for(int j=0;j<16;j++){
     vec2 uv=maker_mesh_parameter(maker_mesh_vertex(start+ivec2(j%4,j/4)));
     if(maker_costa_valid(uv-0.5,s)<0.5)continue;
     vec3 p=maker_costa_vertex(uv,s,rot);lo=min(lo,p.xy);hi=max(hi,p.xy);
   }
   return vec4(lo,hi);
 }
 return vec4(0);
}
