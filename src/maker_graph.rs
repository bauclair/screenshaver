//! UI-independent graph of JSON-defined modules.
use std::collections::{HashMap,HashSet};
use serde_json::Value;
use crate::maker_library;
use crate::maker_compiler::resources::{self,Direction};
use crate::manage_localization::{format_named_parameters, runtime_text_or_factory_english};
pub type NodeId=u64;
#[derive(Clone,Debug)]
pub struct Node {pub id:NodeId,pub module_id:String,pub module_name:String,pub pos:[f32;2],pub expanded:bool,pub parameters:HashMap<String,Value>,
 /// Original JSON fields not owned by this version of Maker.
 pub extra:serde_json::Map<String,Value>,
 /// Persisted port descriptors permit wires to remain visible without an installed module.
 pub saved_inputs:Vec<crate::maker_module::Port>,pub saved_outputs:Vec<crate::maker_module::Port>,
 /// Set when a loaded definition cannot safely represent this node's saved wiring.
 pub invalid_reason:Option<String> }
impl Node {
  /// First scalar output that can be sampled at a declared position input.
  pub fn callable_spec(&self)->Option<(usize,&'static str)> {
   Self::module_callable_spec(self.resolved_definition()?)
  }
  pub(crate) fn module_callable_spec(m: &crate::maker_module::Module) -> Option<(usize, &'static str)> {
   Self::ports_callable_spec(&m.inputs, &m.outputs, m.terminal)
  }
  pub(crate) fn ports_callable_spec(
   inputs: &[crate::maker_module::Port], outputs: &[crate::maker_module::Port], terminal: bool,
  ) -> Option<(usize, &'static str)> {
   if terminal || inputs.iter().any(|p|p.ty.starts_with("field")){return None}
   let dimension=if inputs.iter().any(|p|p.ty=="vec3" && (p.semantic_role=="position3d"||p.id=="position")) {"field3d"}
    else if inputs.iter().any(|p|p.ty=="vec2" && (p.semantic_role=="position2d"||p.semantic_role=="uv"||p.id=="uv")) {"field2d"}
    else {return None};
   outputs.iter().position(|p|p.ty=="float").map(|index|(index,dimension))
  }
  /// Stable catalog identity of the synthetic field output. The index is the
  /// existing legacy slot, not an inference callers should repeat. Future
  /// generated resource ports must be appended AFTER this legacy layout.
  pub(crate) fn module_callable_output_index(m:&crate::maker_module::Module)->Option<usize>{
   Self::module_callable_spec(m).map(|(_,ty)|{
    // An official reserved callable slot is already represented in the
    // output array; all older implicit callable slots remain unchanged.
    let slot=if m.trust==crate::maker_module::Trust::Official{match m.id.as_str(){
     "screenshaver.geometry.dupin_cyclide_field_3d"|"screenshaver.geometry.dini_surface_mapping_3d"|"screenshaver.geometry.projective_surface_mapping_3d"|"screenshaver.geometry.enneper_surface_mapping_3d"|"screenshaver.geometry.generalized_petal_surface_mapping_3d"|"screenshaver.fields.generalized_mobius_strip_surface_mapping_3d"|"screenshaver.fields.generalized_ruled_surface_mapping_3d"|"screenshaver.fields.gerstner_wave_surface_mapping_3d"=>Some(4),
     "screenshaver.geometry.torus_knot_link_field_3d"=>Some(7),
     "screenshaver.fields.chaotic_trajectory_proximity_field_3d"=>Some(5),
     "screenshaver.geometry.curve_stitching_field_3d"=>Some(4),
     "screenshaver.geometry.deforming_hilbert_curve_3d"=>Some(4),
     "screenshaver.geometry.differential_growth_curve_field_3d"=>Some(6),
     "screenshaver.geometry.fullerene_cage_field_3d"=>Some(8),
     "screenshaver.fields.generalized_spatial_braid_field_3d"=>Some(4),
     "screenshaver.geometry.parametric_bridge_tube_field_3d"=>Some(2),
     "screenshaver.geometry.polyhedral_edge_network_field_3d"=>Some(5),
     "screenshaver.geometry.projected_curve_stitching_field_4d"=>Some(4),
     "screenshaver.geometry.recursive_botanical_branch_field_3d"=>Some(5),
     "screenshaver.geometry.regular_polytope_spatial_projection_field_3d"=>Some(5),
     "screenshaver.geometry.spherical_geodesic_web_accumulation_3d"=>Some(8),
     "screenshaver.geometry.spherical_loxodrome_field_3d"=>Some(5),
     "screenshaver.fields.villarceau_circle_field_3d"=>Some(5),
     "screenshaver.fields.viviani_curve_field_3d"=>Some(4),
     "screenshaver.geometry.animated_pleat_field_3d"=>Some(3),
     "screenshaver.geometry.axial_harmonic_tube_field_3d"=>Some(5),
     "screenshaver.geometry.capped_lobed_extrusion_sdf_3d"=>Some(1),
     "screenshaver.geometry.generalized_annular_cross_section_field_3d"=>Some(5),
     "screenshaver.geometry.superquadric_surface_field_3d"=>Some(4),
     "screenshaver.geometry.implicit_pleat_surface_3d"=>Some(1),
     "screenshaver.geometry.depth_coupled_harmonic_surface_field_3d"=>Some(6),
     "screenshaver.geometry.gyroid_surface_field_3d"=>Some(2),
     "screenshaver.geometry.triply_periodic_surface_field_3d"=>Some(3),
     "screenshaver.geometry.algebraic_implicit_surface_field_3d"=>Some(7),
     "screenshaver.geometry.radiolarian_shell_3d"=>Some(1),
     "screenshaver.geometry.soap_bubble_cluster_field_3d"=>Some(3),
     "screenshaver.geometry.superformula_surface_field_3d"=>Some(6),
     "screenshaver.geometry.finite_cube_cluster_field"=>Some(1),
     "screenshaver.geometry.beveled_polygon_stack_field_3d"=>Some(6),
     "screenshaver.geometry.faceted_crystal_cluster_field_3d"=>Some(5),
     "screenshaver.geometry.radial_tapered_primitive_array_field_3d"=>Some(4),
     "screenshaver.geometry.dislocated_polygon_stack_field_3d"|"screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d"|"screenshaver.geometry.dislocated_nested_shell_field_3d"=>Some(8),
     "screenshaver.geometry.pursuit_polygon_stack_3d"=>Some(4),
     "screenshaver.geometry.hierarchical_voxel_subdivision_field_3d"|"screenshaver.geometry.adaptive_sdf_voxelization_field_3d"|"screenshaver.geometry.indexed_spatial_ring_field_3d"=>Some(7),
     _=>None,
    }}else{None};
    slot.filter(|&i|m.outputs.get(i).is_some_and(|p|p.id=="callable_field"&&p.ty==ty)).unwrap_or(m.outputs.len())
   })
  }
  pub(crate) fn callable_output_index(&self)->Option<usize>{
   Self::module_callable_output_index(self.resolved_definition()?)
  }
  /// Effective type for a resolved catalog output, including generated ports.
  pub(crate) fn module_output_type(m:&crate::maker_module::Module,index:usize)->Option<&str>{
   if let Some(p)=m.outputs.get(index){return Some(&p.ty)}
   if Self::module_callable_output_index(m)==Some(index){
    return Self::module_callable_spec(m).map(|(_,ty)|ty);
   }
   resources::port_at(m,Direction::Output,index).map(|p|p.declaration.contract.type_identifier())
  }
  pub(crate) fn module_input_type(m:&crate::maker_module::Module,index:usize)->Option<&str>{
   m.inputs.get(index).map(|p|p.ty.as_str()).or_else(||resources::port_at(m,Direction::Input,index).map(|p|p.declaration.contract.type_identifier()))
  }
  pub(crate) fn module_legacy_output_count(m:&crate::maker_module::Module)->usize{
   m.outputs.len()+usize::from(Self::module_callable_output_index(m)==Some(m.outputs.len()))
  }
  pub(crate) fn module_output_count(m:&crate::maker_module::Module)->usize{
   Self::module_legacy_output_count(m)+resources::port_count(m,Direction::Output)
  }
  pub(crate) fn module_input_count(m:&crate::maker_module::Module)->usize{
   m.inputs.len()+resources::port_count(m,Direction::Input)
  }
  pub fn output_port(&self,index:usize)->Option<crate::maker_module::Port>{
   let m=self.definition();
   if let Some(p)=m.outputs.get(index){return Some(p.clone())}
   if self.callable_output_index()==Some(index) {
    return self.callable_spec().map(|(_,ty)|crate::maker_module::Port{
     id:"callable_field".into(),name:if ty=="field2d"{"Field 2D"}else{"Field 3D"}.into(),
     ty:ty.into(),default:String::new(),semantic_role:String::new()});
   }
   resources::port_at(self.resolved_definition()?,Direction::Output,index).map(resources::descriptor)
  }
  pub(crate) fn legacy_output_count(&self)->usize{self.definition().outputs.len()+usize::from(self.callable_output_index()==Some(self.definition().outputs.len()))}
  pub(crate) fn legacy_input_count(&self)->usize{self.definition().inputs.len()}
  pub fn output_count(&self)->usize{self.legacy_output_count()+self.resolved_definition().map_or(0,|m|resources::port_count(m,Direction::Output))}
  pub fn input_count(&self)->usize{self.legacy_input_count()+self.resolved_definition().map_or(0,|m|resources::port_count(m,Direction::Input))}
  pub fn input_port(&self,index:usize)->Option<crate::maker_module::Port>{
   self.definition().inputs.get(index).cloned().or_else(||resources::port_at(self.resolved_definition()?,Direction::Input,index).map(resources::descriptor))
  }
  pub fn port_rows(&self)->usize{self.input_count().max(self.output_count())}
}
impl Node {
 fn new(id:NodeId,module_id:&str,pos:[f32;2])->Result<Self,String>{
  let m=maker_library::get().module(module_id).ok_or_else(||format_named_parameters(&runtime_text_or_factory_english("maker.graph.unknown_module_named"), &[("module", module_id)]))?;
  Ok(Self{id,module_id:module_id.into(),module_name:m.name.clone(),pos,expanded:true,parameters:m.parameters.iter().map(|p|(p.id.clone(),p.default.clone())).collect(),extra:serde_json::Map::new(),saved_inputs:m.inputs.clone(),saved_outputs:m.outputs.clone(),invalid_reason:None})
 }
 pub fn resolved_definition(&self)->Option<&'static crate::maker_module::Module>{
  if self.invalid_reason.is_some(){None}else{maker_library::get().module(&self.module_id)}
 }
 pub fn unresolved(&self)->bool{self.resolved_definition().is_none()}
 pub fn display_name(&self)->&str{if self.module_name.is_empty(){&self.module_id}else{&self.module_name}}
 pub fn definition(&self)->&'static crate::maker_module::Module{
  self.resolved_definition().unwrap_or_else(||crate::maker_module::unresolved_definition(&self.module_id,self.display_name(),&self.saved_inputs,&self.saved_outputs))
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Connection {pub from:NodeId,pub from_port:usize,pub to:NodeId,pub to_port:usize}
#[derive(Clone,Debug)]
pub struct Graph {pub nodes:Vec<Node>,pub connections:Vec<Connection>,pub(crate) unresolved_connections:Vec<Value>,next_id:NodeId,pub revision:u64,pub(crate) optimization_plan:Option<crate::maker::optimizer::AcceptedPlan>}
impl Graph {
 /// Blank workspace with the one required terminal. No demo/test nodes.
 pub fn blank()->Self{
  let mut graph=Self{nodes:vec![],connections:vec![],unresolved_connections:vec![],next_id:1,revision:0,optimization_plan:None};
  graph.add("screenshaver.output.color",[640.0,170.0]).expect("Output Color must be registered");
  graph
 }
 pub fn demo()->Self{
  let mut g=Self{nodes:vec![],connections:vec![],unresolved_connections:vec![],next_id:1,revision:0,optimization_plan:None};
  let uv=g.add("screenshaver.coordinates.uv",[20.,70.]).unwrap();
  let noise=g.add("screenshaver.noise.value2d",[250.,65.]).unwrap();
  let palette=g.add("screenshaver.color.cosine_palette",[485.,85.]).unwrap();
  let output=g.add("screenshaver.output.color",[725.,110.]).unwrap();
  g.connect(uv,0,noise,0).unwrap();g.connect(noise,0,palette,0).unwrap();g.connect(palette,0,output,0).unwrap();g
 }
 pub fn add(&mut self,module_id:&str,pos:[f32;2])->Result<NodeId,String>{
  let def=maker_library::get().module(module_id).ok_or_else(|| runtime_text_or_factory_english("maker.graph.unknown_module"))?;
  if def.terminal && self.nodes.iter().any(|n|n.module_id=="screenshaver.output.color"){return Err(runtime_text_or_factory_english("maker.graph.only_one_output"))}
  let id=self.next_id;let node=Node::new(id,module_id,pos)?;self.next_id+=1;self.nodes.push(node);self.revision+=1;Ok(id)
 }
  /// IDs of nonterminal modules that cannot contribute to Output Color.
  /// Walk incoming connections backward from the terminal, so disconnected
  /// islands (even internally wired ones) are treated as orphaned.
  pub fn orphan_ids(&self)->Vec<NodeId>{
   let mut reachable=HashSet::new();
   let mut pending:Vec<NodeId>=self.nodes.iter()
    .filter(|n|n.module_id=="screenshaver.output.color").map(|n|n.id).collect();
   while let Some(id)=pending.pop(){
    if !reachable.insert(id){continue}
    for c in self.connections.iter().filter(|c|c.to==id){pending.push(c.from);}
    for wire in &self.unresolved_connections {
     if wire["to"].as_u64()==Some(id) {
      pending.extend(wire["from"].as_u64());
     }
    }
   }
   self.nodes.iter().filter(|n|n.module_id!="screenshaver.output.color" && !reachable.contains(&n.id))
    .map(|n|n.id).collect()
  }
  /// Remove all modules without a directed path to Output Color.
  /// Keep the terminal and every contributing connection intact.
  pub fn remove_orphans(&mut self)->Vec<NodeId>{
   let removed=self.orphan_ids();
   if !removed.is_empty(){
    let ids:HashSet<NodeId>=removed.iter().copied().collect();
    self.nodes.retain(|n|!ids.contains(&n.id));
    self.connections.retain(|c|!ids.contains(&c.from)&&!ids.contains(&c.to));
    self.unresolved_connections.retain(|wire| !wire["from"].as_u64().is_some_and(|id| ids.contains(&id))
        && !wire["to"].as_u64().is_some_and(|id| ids.contains(&id)));
    self.revision=self.revision.wrapping_add(1);
   }
   removed
  }
  /// Only nodes contributing to the output participate in shader compilation.
  pub fn output_reachable_ids(&self)->HashSet<NodeId>{
   let mut ids=HashSet::new();
   let mut pending:Vec<NodeId>=self.nodes.iter().filter(|n|n.module_id=="screenshaver.output.color").map(|n|n.id).collect();
   while let Some(id)=pending.pop(){
    if ids.insert(id){for c in self.connections.iter().filter(|c|c.to==id){pending.push(c.from);}}
   }
   ids
  }
  /// A single rule used by discovery and the compiler for mandatory connections.
  pub fn input_required(&self,id:NodeId,port:usize)->bool{
   let Some(node)=self.node(id) else{return false};
   let Some(input)=node.resolved_definition().and_then(|m|m.inputs.get(port)) else{return false};
   input.default.trim().is_empty() ||
    ((matches!(node.module_id.as_str(),
       "screenshaver.fields.sdf_raymarch" | "screenshaver.geometry.rotation_3d" |
       "screenshaver.geometry.domain_fold_3d" | "screenshaver.geometry.domain_repeat_3d") && port==0) ||
     (node.module_id=="screenshaver.lighting.refractive_surface" && port<=1))
  }
  /// Validate required inputs only for nodes contributing to Output Color.
  pub fn validate_renderable(&self)->Result<(),String>{
   self.validate()?;
   let reachable=self.output_reachable_ids();
   let output=self.nodes.iter().find(|n|n.module_id=="screenshaver.output.color").ok_or_else(|| runtime_text_or_factory_english("maker.graph.missing_output"))?;
   if let Some(node)=self.nodes.iter().find(|n|reachable.contains(&n.id)&&n.unresolved()){
    return Err(format_named_parameters(&runtime_text_or_factory_english("maker.graph.unresolved_output_path"), &[("name", node.display_name()), ("id", &node.module_id)]));
   }
   if let Some(wire) = self.unresolved_connections.iter()
       .find(|wire| wire["to"].as_u64().is_some_and(|id| reachable.contains(&id))) {
    return Err(self.saved_wire_message("maker.graph.saved_wire_on_output_path", wire));
   }
   if self.input_connection(output.id,0).is_none()
       && resources::buffered_input(self,output.id,0).is_none(){
       return Err(runtime_text_or_factory_english("maker.graph.output_unconnected"))
   }
   resources::validate_image_source_use(self,&reachable)?;
   crate::maker_compiler::materials::validate_use(self,&reachable)?;
   crate::maker_compiler::particles2d::validate_use(self,&reachable)?;
   crate::maker_compiler::particles3d::validate_use(self,&reachable)?;
   crate::maker_compiler::meshes::validate_use(self,&reachable)?;
   for node in self.nodes.iter().filter(|n|reachable.contains(&n.id)){
    for (port,input) in node.definition().inputs.iter().enumerate(){
     if self.input_required(node.id,port) && self.input_connection(node.id,port).is_none()
      && resources::buffered_input(self,node.id,port).is_none()
      && !crate::maker_compiler::volumes::replaces(self,node.id,port){
      return Err(format_named_parameters(&runtime_text_or_factory_english("maker.graph.required_input"), &[("module", &node.definition().name), ("input", &input.name)]));
     }
    }
   }
   Ok(())
  }
 pub fn node(&self,id:NodeId)->Option<&Node>{self.nodes.iter().find(|n|n.id==id)}
 pub fn node_mut(&mut self,id:NodeId)->Option<&mut Node>{self.nodes.iter_mut().find(|n|n.id==id)}
 pub fn remove(&mut self,id:NodeId)->Result<(),String>{
  let n=self.node(id).ok_or_else(|| runtime_text_or_factory_english("maker.graph.node_not_found"))?;
  if n.module_id=="screenshaver.output.color"{return Err(runtime_text_or_factory_english("maker.graph.output_required"))}
  self.nodes.retain(|n|n.id!=id);self.connections.retain(|c|c.from!=id&&c.to!=id);
  self.unresolved_connections.retain(|wire| wire["from"].as_u64()!=Some(id) && wire["to"].as_u64()!=Some(id));
  self.revision+=1;Ok(())
 }
  pub(crate) fn saved_wire_message(&self, key: &str, wire: &Value) -> String {
  let label = |node_key: &str, port_key: &str, index_key: &str| {
   let id = wire[node_key].as_u64().unwrap_or_default();
   let name = self.node(id).map_or("", Node::display_name);
   let port = wire[port_key].as_str().map(str::to_owned).unwrap_or_else(|| wire[index_key].to_string());
   format!("{} #{}:{}", name, id, port)
  };
  format_named_parameters(&runtime_text_or_factory_english(key), &[
   ("source", &label("from", "from_port_id", "from_port")),
   ("target", &label("to", "to_port_id", "to_port")),
  ])
 }
 pub(crate) fn discard_saved_wire(&mut self, index: usize) {
  self.unresolved_connections.remove(index);
  self.revision = self.revision.wrapping_add(1);
 }
 pub fn input_connection(&self,id:NodeId,port:usize)->Option<Connection>{self.connections.iter().copied().find(|c|c.to==id&&c.to_port==port)}
 pub fn disconnect_input(&mut self,id:NodeId,port:usize){let n=self.connections.len();self.connections.retain(|c|!(c.to==id&&c.to_port==port));if n!=self.connections.len(){self.revision+=1}}
 pub fn check_connection(&self,from:NodeId,from_port:usize,to:NodeId,to_port:usize)->Result<(),String>{
  let delayed=resources::is_previous_edge(self,&Connection{from,from_port,to,to_port});
  if from==to&&!delayed{return Err(runtime_text_or_factory_english("maker.graph.self_connect"))}
  let source=self.node(from).ok_or_else(|| runtime_text_or_factory_english("maker.graph.source_node_missing"))?;let target=self.node(to).ok_or_else(|| runtime_text_or_factory_english("maker.graph.target_node_missing"))?;
   if source.unresolved()||target.unresolved(){return Err(runtime_text_or_factory_english("maker.graph.unresolved_connection"))}
   let a=source.definition();let b=target.definition();
   let ap=source.output_port(from_port).ok_or_else(|| runtime_text_or_factory_english("maker.graph.source_port_missing"))?;let bp=target.input_port(to_port).ok_or_else(|| runtime_text_or_factory_english("maker.graph.target_port_missing"))?;
  if a.id=="screenshaver.test.universal_test" && ap.id=="preview_color" && !b.terminal {return Err(runtime_text_or_factory_english("maker.graph.preview_color_only"))}
  if ap.ty!=bp.ty{return Err(format_named_parameters(&runtime_text_or_factory_english("maker.graph.incompatible_types"), &[("source", &a.name), ("output", &ap.name), ("source_type", &ap.ty), ("target", &b.name), ("input", &bp.name), ("target_type", &bp.ty)]))}
  if matches!(ap.ty.as_str(),resources::PORT_TYPE|crate::maker_compiler::volumes::PORT_TYPE|crate::maker_compiler::meshes::PORT_TYPE) && resources::connection_read(self,Connection{from,from_port,to,to_port}).is_err(){
   return Err(runtime_text_or_factory_english("maker.resource.incompatible"))
  }
  if ap.ty==crate::maker_compiler::particles3d::PORT_TYPE {
   crate::maker_compiler::particles3d::validate_connection(self,Connection{from,from_port,to,to_port})?;
  }
  if ap.ty==crate::maker_compiler::particles2d::PORT_TYPE {
   crate::maker_compiler::particles2d::validate_connection(self,Connection{from,from_port,to,to_port})?;
  }
  if ap.ty==crate::maker_compiler::curves3d::PORT_TYPE {
   crate::maker_compiler::curves3d::validate_connection(self,Connection{from,from_port,to,to_port})?;
  }
  if crate::maker_compiler::curves3d::conflicting_input(self,to,to_port,b){return Err(runtime_text_or_factory_english("maker.curve3d.conflict"))}
  if ap.ty==crate::maker_compiler::curves::PORT_TYPE {
   crate::maker_compiler::curves::validate_connection(self,Connection{from,from_port,to,to_port})?;
  }
  if ap.ty==crate::maker_compiler::materials::PORT_TYPE || b.id==crate::maker_compiler::materials::GGX_ID {
   crate::maker_compiler::materials::validate_connection(self,Connection{from,from_port,to,to_port})?;
  }
  // Resource and legacy counterparts are alternatives, never silently
  // overwrite an existing conventional wire at a different input slot.
  if resources::alternative_inputs(b,to_port).into_iter().flatten().any(|slot|self.input_connection(to,slot).is_some()){
   return Err(runtime_text_or_factory_english("maker.resource.alternative_input"))
  }
  if !delayed&&self.connection_would_cycle(from,to){return Err(runtime_text_or_factory_english("maker.graph.circular_dependency"))}
  Ok(())
 }
 pub fn connect(&mut self,from:NodeId,from_port:usize,to:NodeId,to_port:usize)->Result<(),String>{
  self.check_connection(from,from_port,to,to_port)?;
  let input_id = self.node(to).and_then(|node| node.input_port(to_port)).map(|port| port.id);
  let before = self.unresolved_connections.len();
  if let Some(input_id) = input_id {
   self.unresolved_connections.retain(|wire| wire["to"].as_u64()!=Some(to)
      || wire["to_port_id"].as_str()!=Some(input_id.as_str()));
  }
  if before != self.unresolved_connections.len() { self.revision = self.revision.wrapping_add(1); }
  let c=Connection{from,from_port,to,to_port};if self.input_connection(to,to_port)==Some(c){return Ok(())}
  self.disconnect_input(to,to_port);self.connections.push(c);self.revision+=1;Ok(())
 }
 pub(crate) fn connection_would_cycle(&self,from:NodeId,to:NodeId)->bool{
  self.reaches(to,from,&mut HashSet::new())
 }
 fn reaches(&self,at:NodeId,target:NodeId,visited:&mut HashSet<NodeId>)->bool{
  if at==target{return true}if !visited.insert(at){return false}
  self.connections.iter().filter(|c|c.from==at&&!resources::is_previous_edge(self,c)).any(|c|self.reaches(c.to,target,visited))
 }
 /// Loading validation preserves legacy wires involving unresolved modules.
 /// Normal connection creation remains strict, and the compiler checks the output path.
 pub fn validate(&self)->Result<(),String>{
  if self.nodes.iter().filter(|n|n.module_id=="screenshaver.output.color").count()!=1{return Err(runtime_text_or_factory_english("maker.graph.exactly_one_output"))}
  let mut ids=HashSet::new();
  for node in &self.nodes{if !ids.insert(node.id){return Err(runtime_text_or_factory_english("maker.graph.node_id_duplicate"))}}
  let mut dest=HashSet::new();
  for c in &self.connections{
   let source=self.node(c.from).ok_or_else(|| runtime_text_or_factory_english("maker.graph.dangling_source"))?;
   let target=self.node(c.to).ok_or_else(|| runtime_text_or_factory_english("maker.graph.dangling_target"))?;
   if c.from==c.to&&!resources::is_previous_edge(self,c){return Err(runtime_text_or_factory_english("maker.graph.self_connection"))}
   if !dest.insert((c.to,c.to_port)){return Err(runtime_text_or_factory_english("maker.graph.multiple_sources"))}
   if source.unresolved()||target.unresolved(){continue}
   let a=source.definition();let b=target.definition();
   let at=source.output_port(c.from_port).ok_or_else(|| runtime_text_or_factory_english("maker.graph.bad_output_port"))?;
   let bt=target.input_port(c.to_port).ok_or_else(|| runtime_text_or_factory_english("maker.graph.bad_input_port"))?;
   if a.id=="screenshaver.test.universal_test" && at.id=="preview_color" && !b.terminal{return Err(runtime_text_or_factory_english("maker.graph.preview_color_only"))}
   if at.ty!=bt.ty{return Err(runtime_text_or_factory_english("maker.graph.invalid_types"))}
   if matches!(at.ty.as_str(),resources::PORT_TYPE|crate::maker_compiler::volumes::PORT_TYPE|crate::maker_compiler::meshes::PORT_TYPE) && resources::connection_read(self,*c).is_err(){return Err(runtime_text_or_factory_english("maker.resource.incompatible"))}
   if at.ty==crate::maker_compiler::particles3d::PORT_TYPE {
    crate::maker_compiler::particles3d::validate_connection(self,*c)?;
   }
   if at.ty==crate::maker_compiler::particles2d::PORT_TYPE {
    crate::maker_compiler::particles2d::validate_connection(self,*c)?;
   }
   if at.ty==crate::maker_compiler::curves3d::PORT_TYPE {
    crate::maker_compiler::curves3d::validate_connection(self,*c)?;
   }
   if crate::maker_compiler::curves3d::conflicting_input(self,c.to,c.to_port,b){return Err(runtime_text_or_factory_english("maker.curve3d.conflict"))}
   if at.ty==crate::maker_compiler::curves::PORT_TYPE {
    crate::maker_compiler::curves::validate_connection(self,*c)?;
   }
   if at.ty==crate::maker_compiler::materials::PORT_TYPE || b.id==crate::maker_compiler::materials::GGX_ID {
    crate::maker_compiler::materials::validate_connection(self,*c)?;
   }
   if resources::alternative_inputs(b,c.to_port).into_iter().flatten().any(|slot|self.input_connection(c.to,slot).is_some()){return Err(runtime_text_or_factory_english("maker.resource.alternative_input"))}
  }
  for n in &self.nodes{if self.connections.iter().filter(|c|c.from==n.id&&!resources::is_previous_edge(self,c)).any(|c|self.reaches(c.to,n.id,&mut HashSet::new())){return Err(runtime_text_or_factory_english("maker.graph.cycle"))}}
  Ok(())
 }
 /// Restore saved wiring without treating unresolved ports as new connections.
 pub fn restore_connection(&mut self,c:Connection)->Result<(),String>{
  if self.node(c.from).is_none()||self.node(c.to).is_none(){return Err(runtime_text_or_factory_english("maker.graph.dangling_saved_connection"))}
  if self.node(c.from).is_some_and(|n|n.unresolved())||self.node(c.to).is_some_and(|n|n.unresolved()){
   if self.connections.iter().any(|x|x.to==c.to&&x.to_port==c.to_port){return Err(runtime_text_or_factory_english("maker.graph.duplicate_saved_input"))}
   self.connections.push(c);self.revision=self.revision.wrapping_add(1);Ok(())
  }else{self.connect(c.from,c.from_port,c.to,c.to_port)}
 }
 pub fn set_terminal_saved_id(&mut self,id:NodeId)->Result<(),String>{
  if id==u64::MAX{return Err(runtime_text_or_factory_english("maker.graph.node_id_overflow"))}
  let terminal=self.nodes.iter_mut().find(|n|n.module_id=="screenshaver.output.color").ok_or_else(|| runtime_text_or_factory_english("maker.graph.output_missing"))?;
  terminal.id=id;self.next_id=id+1;Ok(())
 }
 /// Insert a saved node with its original identity and fields.
 pub fn restore_saved_node(&mut self,mut node:Node)->Result<NodeId,String>{
  if self.nodes.iter().any(|n|n.id==node.id){return Err(runtime_text_or_factory_english("maker.graph.node_id_duplicate"))}
  if node.module_id=="screenshaver.output.color"{return Err(runtime_text_or_factory_english("maker.graph.unresolved_output"))}
  let id=node.id;
  if node.module_name.is_empty(){node.module_name=node.module_id.clone()}
  self.next_id=self.next_id.max(id.checked_add(1).ok_or_else(|| runtime_text_or_factory_english("maker.graph.node_id_overflow"))?);
  self.nodes.push(node);self.revision=self.revision.wrapping_add(1);Ok(id)
 }
}


#[cfg(test)]
mod legacy_port_layout_tests {
 use super::*;
 #[test]
 fn every_official_definition_preserves_legacy_output_layout() {
  let _=crate::maker_library::initialize();
  let mut g=Graph::blank();
  let mut official=0;
  for m in crate::maker_library::get().modules.values().filter(|m|m.trust==crate::maker_module::Trust::Official) {
   official+=1;
   // Independent copy of the old synthesis rules: detect a positional input
   // with scalar output, and no incoming callable-field ports.
   let dimension=if m.terminal||m.inputs.iter().any(|p|p.ty.starts_with("field")){None}
   else if m.inputs.iter().any(|p|p.ty=="vec3"&&(p.semantic_role=="position3d"||p.id=="position")){Some("field3d")}
   else if m.inputs.iter().any(|p|p.ty=="vec2"&&(p.semantic_role=="position2d"||p.semantic_role=="uv"||p.id=="uv")){Some("field2d")}
   else{None};
   let expected=m.outputs.iter().position(|p|p.ty=="float").zip(dimension);
   let legacy_index=expected.map(|_|match m.id.as_str(){"screenshaver.geometry.dupin_cyclide_field_3d"|"screenshaver.geometry.dini_surface_mapping_3d"|"screenshaver.geometry.projective_surface_mapping_3d"|"screenshaver.geometry.enneper_surface_mapping_3d"|"screenshaver.geometry.generalized_petal_surface_mapping_3d"|"screenshaver.fields.generalized_mobius_strip_surface_mapping_3d"|"screenshaver.fields.generalized_ruled_surface_mapping_3d"|"screenshaver.fields.gerstner_wave_surface_mapping_3d"=>4,"screenshaver.geometry.torus_knot_link_field_3d"=>7,"screenshaver.fields.chaotic_trajectory_proximity_field_3d"=>5,"screenshaver.geometry.curve_stitching_field_3d"=>4,"screenshaver.geometry.deforming_hilbert_curve_3d"=>4,"screenshaver.geometry.differential_growth_curve_field_3d"=>6,"screenshaver.geometry.fullerene_cage_field_3d"=>8,"screenshaver.fields.generalized_spatial_braid_field_3d"=>4,"screenshaver.geometry.parametric_bridge_tube_field_3d"=>2,"screenshaver.geometry.polyhedral_edge_network_field_3d"=>5,"screenshaver.geometry.projected_curve_stitching_field_4d"=>4,"screenshaver.geometry.recursive_botanical_branch_field_3d"=>5,"screenshaver.geometry.regular_polytope_spatial_projection_field_3d"=>5,"screenshaver.geometry.spherical_geodesic_web_accumulation_3d"=>8,"screenshaver.geometry.spherical_loxodrome_field_3d"=>5,"screenshaver.fields.villarceau_circle_field_3d"=>5,"screenshaver.fields.viviani_curve_field_3d"=>4,"screenshaver.geometry.animated_pleat_field_3d"=>3,"screenshaver.geometry.axial_harmonic_tube_field_3d"=>5,"screenshaver.geometry.capped_lobed_extrusion_sdf_3d"=>1,"screenshaver.geometry.generalized_annular_cross_section_field_3d"=>5,"screenshaver.geometry.superquadric_surface_field_3d"=>4,"screenshaver.geometry.implicit_pleat_surface_3d"=>1,"screenshaver.geometry.depth_coupled_harmonic_surface_field_3d"=>6,"screenshaver.geometry.gyroid_surface_field_3d"=>2,"screenshaver.geometry.triply_periodic_surface_field_3d"=>3,"screenshaver.geometry.algebraic_implicit_surface_field_3d"=>7,"screenshaver.geometry.radiolarian_shell_3d"=>1,"screenshaver.geometry.soap_bubble_cluster_field_3d"=>3,"screenshaver.geometry.superformula_surface_field_3d"=>6,"screenshaver.geometry.finite_cube_cluster_field"=>1,"screenshaver.geometry.beveled_polygon_stack_field_3d"=>6,"screenshaver.geometry.faceted_crystal_cluster_field_3d"=>5,"screenshaver.geometry.radial_tapered_primitive_array_field_3d"=>4,"screenshaver.geometry.dislocated_polygon_stack_field_3d"|"screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d"|"screenshaver.geometry.dislocated_nested_shell_field_3d"=>8,"screenshaver.geometry.pursuit_polygon_stack_3d"=>4,"screenshaver.geometry.hierarchical_voxel_subdivision_field_3d"|"screenshaver.geometry.adaptive_sdf_voxelization_field_3d"|"screenshaver.geometry.indexed_spatial_ring_field_3d"=>7,_=>m.outputs.len()});
   assert_eq!(Node::module_callable_spec(m),expected,"{}",m.id);
   assert_eq!(Node::module_callable_output_index(m),legacy_index,"{}",m.id);
   let id=if m.terminal {g.nodes[0].id}else{g.add(&m.id,[0.0;2]).unwrap()};
   let node=g.node(id).unwrap();
   assert_eq!(node.callable_output_index(),legacy_index,"{}",m.id);
   assert_eq!(node.legacy_output_count(),m.outputs.len()+usize::from(legacy_index==Some(m.outputs.len())),"{}",m.id);
   assert_eq!(node.output_count(),Node::module_output_count(m));
   assert_eq!(node.input_count(),Node::module_input_count(m));
   for (i,p) in m.outputs.iter().enumerate(){
    let resolved=node.output_port(i).unwrap();
    assert_eq!((&resolved.id,&resolved.ty,&resolved.name,&resolved.default,&resolved.semantic_role),(&p.id,&p.ty,&p.name,&p.default,&p.semantic_role));
    assert_eq!(Node::module_output_type(m,i),Some(p.ty.as_str()));
   }
   if let Some((_,ty))=expected {
    let slot=legacy_index.unwrap();
    let p=node.output_port(slot).unwrap();
    assert_eq!(p.id,"callable_field");
    assert_eq!(p.ty,ty);
    assert_eq!(Node::module_output_type(m,slot),Some(ty));
   }
   assert!(node.output_port(node.output_count()).is_none());
   assert!(Node::module_output_type(m,node.output_count()).is_none());
  }
  assert_eq!(official,791);
 }
}
