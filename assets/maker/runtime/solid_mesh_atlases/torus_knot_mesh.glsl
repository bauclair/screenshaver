// Fixed 672-record native Mesh 3D atlas. Allocate the available vertices and
// triangles among all gcd(p,q) components; each component closes on itself.
// A denser longitudinal grid is preferred for complex multi-turn knots.
ivec2 maker_tkl_mesh_dims(MakerTKLConfig c){
 int turns=max(c.pp,c.qq);
 int sides=(turns<=3 && c.g<=2)?6:((c.g>=7||turns>=6)?3:4);
 int rings=144/(c.g*sides);
 return ivec2(rings,sides);
}
vec4 maker_tkl_mesh_vertex(MakerTKLConfig c,mat3 rot,float size,ivec2 dims,int index,bool normal){
 int count=dims.x*dims.y,component=index/count;
 if(index<0||component>=c.g)return vec4(0);
 int local=index-component*count,ring=local/dims.y,side=local-ring*dims.y;
 float t=MAKER_TKL_TAU*float(ring)/float(dims.x),a=MAKER_TKL_TAU*float(side)/float(dims.y);
 vec3 n,b;maker_tkl_frame(c,component,t,n,b);
 vec3 radial=cos(a)*n+sin(a)*b;
 vec3 p=maker_tkl_point(c,component,t)+c.tube*radial;
 return normal?vec4(rot*radial,1):vec4(rot*p*(size/maker_tkl_bound(c)),1);
}
vec4 maker_tkl_mesh_indices(MakerTKLConfig c,ivec2 dims,int index){
 int count=dims.x*dims.y,cell=index/2,component=cell/count;
 if(index<0||component>=c.g)return vec4(0);
 int local=cell-component*count,ring=local/dims.y,side=local-ring*dims.y;
 int nextRing=ring+1;if(nextRing>=dims.x)nextRing=0;
 int nextSide=side+1;if(nextSide>=dims.y)nextSide=0;
 int base=component*count;
 int a=base+ring*dims.y+side,b=base+nextRing*dims.y+side;
 int d=base+nextRing*dims.y+nextSide,e=base+ring*dims.y+nextSide;
 // Standard counterclockwise winding in the tangent/normal frame.
 return index-2*(index/2)==0?vec4(a,d,b,1):vec4(a,e,d,1);
}
vec4 maker_tkl_atlas(MakerTKLConfig c,mat3 rot,float size,int slot){
 ivec2 dims=maker_tkl_mesh_dims(c);
 if(slot<169)return maker_tkl_mesh_vertex(c,rot,size,dims,slot,false);
 if(slot<338)return maker_tkl_mesh_vertex(c,rot,size,dims,slot-169,true);
 if(slot<626)return maker_tkl_mesh_indices(c,dims,slot-338);
 if(slot<642){
  vec2 lo=vec2(1e20),hi=vec2(-1e20);
  for(int j=0;j<18;j++){
   vec4 tri=maker_tkl_mesh_indices(c,dims,(slot-626)*18+j);
   if(tri.w<0.5)continue;
   for(int k=0;k<3;k++){
    vec4 p=maker_tkl_mesh_vertex(c,rot,size,dims,int(tri[k]),false);
    if(p.w>0.5){lo=min(lo,p.xy);hi=max(hi,p.xy);}
   }
  }
  return vec4(lo,hi);
 }
 return vec4(0);
}
