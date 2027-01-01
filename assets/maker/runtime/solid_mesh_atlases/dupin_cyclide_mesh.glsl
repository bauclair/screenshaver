// Native 12 x 12 parameter chart using the standard indexed mesh atlas.
// Invalid/infinite patches are omitted, never joined across the pole.
vec4 maker_dc_atlas(MakerDCFrame m,mat3 rot,float size,int slot){
 if(slot<169)return maker_dc_vertex(m,rot,size,maker_mesh_parameter(slot),false);
 if(slot<338)return maker_dc_vertex(m,rot,size,maker_mesh_parameter(slot-169),true);
 if(slot<626){
  vec4 ids=maker_mesh_indices(slot-338);
  vec2 a=maker_mesh_parameter(int(ids.x)),b=maker_mesh_parameter(int(ids.y)),c=maker_mesh_parameter(int(ids.z));
  vec4 va=maker_dc_vertex(m,rot,size,a,false),vb=maker_dc_vertex(m,rot,size,b,false),vc=maker_dc_vertex(m,rot,size,c,false);
  // Conservative cell cull only when the inversion is singular/close to
  // the cutoff. The Lipschitz bound prevents a triangle spanning a pole.
  if(min(va.w,min(vb.w,vc.w))<0.5)return vec4(ids.xyz,0);
  if(dot(m.center,m.center)<1e-12){
   vec3 nn;vec3 q=maker_dc_torus(m,(a+b+c)/3.0,nn);
   float delta=2.0*MAKER_DC_PI*(m.R+2.0*m.r)/12.0;
   // Only suppress a cell if the pole can be inside its original
   // parameter triangle and the imaged geometry reaches the cutoff.
   if(m.bound>=0.9999*8.0/max(m.R+m.r,0.01) &&
      length(q)<1.0/m.bound+delta)return vec4(ids.xyz,0);
  }
  return ids;
 }
 if(slot<642){
  ivec2 start=maker_mesh_group_start(slot-626);
  vec2 lo=vec2(1e20),hi=vec2(-1e20);
  for(int i=0;i<16;i++){
   vec4 p=maker_dc_vertex(m,rot,size,maker_mesh_parameter(maker_mesh_vertex(start+ivec2(i%4,i/4))),false);
   if(p.w>0.5){lo=min(lo,p.xy);hi=max(hi,p.xy);}
  }
  return vec4(lo,hi);
 }
 return vec4(0);
}
