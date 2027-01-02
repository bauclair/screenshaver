//! Current-frame resource Discovery. Exact registered resource links plus
//! purposeful conventional presentation and support links. The ordinary
//! and original planar scopes retain their own index and traversal.
use super::*;
use std::collections::{HashSet,BTreeSet};
use crate::maker_compiler::resources::{self as r, Binding, Direction, FrameRead, ResourceContract};

type Edge=(NodeId,usize,NodeId,usize);

fn current(p:r::RegisteredPort)->bool {
    !matches!(p.declaration.binding,Binding::Sample{timing:FrameRead::Previous,..}|Binding::ImageSource{timing:FrameRead::Previous})
}
fn resource_node(n:&crate::maker_graph::Node)->bool{
    n.resolved_definition().is_some_and(|m|!m.terminal &&
        (r::port_count(m,Direction::Input)>0||r::port_count(m,Direction::Output)>0))
}
fn resource_consumer(n:&crate::maker_graph::Node)->bool{
    n.resolved_definition().is_some_and(|m|!m.terminal && (n.legacy_input_count()..n.input_count()).any(|s|
        r::port_at(m,Direction::Input,s).is_some_and(current)))
}
fn eligible(n:&crate::maker_graph::Node)->bool{
    n.resolved_definition().is_some_and(|m|!m.category.eq_ignore_ascii_case("Test"))
}
fn rgb(p:&crate::maker_module::Port)->bool{
    p.ty=="vec3" && (p.semantic_role=="color" ||
        matches!(p.id.as_str(),"combined_lighting"|"diffuse_lighting"|"specular_lighting"|"selected_color"|"total"|"emission"))
}
fn colorizer(n:&crate::maker_graph::Node)->bool{
    n.definition().category.eq_ignore_ascii_case("Color") && n.legacy_input_count()==1 &&
        n.input_port(0).is_some_and(|p|p.ty=="float") &&
        (0..n.legacy_output_count()).any(|p|n.output_port(p).is_some_and(|p|rgb(&p)))
}
// A resource consumer can expose an analytic distance/field; an ordinary
// renderer or a scalar palette can present it without an adapter resource.
fn presentation_bridge(n:&crate::maker_graph::Node)->bool{
    n.module_id=="screenshaver.fields.sdf_raymarch" || colorizer(n) ||
        ((0..n.legacy_input_count()).any(|p|n.input_port(p).is_some_and(|p|p.ty=="field2d"||p.ty=="field3d")) &&
         (0..n.legacy_output_count()).any(|p|n.output_port(p).is_some_and(|p|rgb(&p))))
}
fn support(
    source:&crate::maker_graph::Node,sp:&crate::maker_module::Port,
    target:&crate::maker_graph::Node,tp:&crate::maker_module::Port,
    required:bool, source_resource:bool, target_resource:bool,
)->bool{
    if sp.ty!=tp.ty{return false}
    if !source_resource&&!target_resource{return false}
    if target.module_id=="screenshaver.fields.sdf_raymarch"&&tp.id=="distance"&&sp.ty=="float"{
        // Distance and spatial union/curve fields, not arbitrary time scalars.
        return sp.semantic_role=="distance"||matches!(sp.id.as_str(),"smooth_union_field"|"nearest_sphere_distance");
    }
    // Ordinary support for a genuine required input (e.g. field, mask).
    if required{return true}
    if !source_resource{return false}
    if colorizer(target)&&sp.ty=="float" {return true}
    if matches!(tp.ty.as_str(),"field2d"|"field3d"){return true}
    if !target_resource{return false}
    // Do not flood resource graphs with unrelated scalar and vector
    // substitutions. Optional support is semantic and narrowly useful.
    if rgb(sp)&&matches!(tp.id.as_str(),"color"|"base_color"|"light_color"|"a"|"b"|"color_a"|"color_b"|"background"){return true}
    if sp.ty=="vec3"&&sp.semantic_role=="normal3d"&&tp.id=="surface_normal"{return true}
    if tp.id=="value"&&sp.ty=="float"&&target.module_id=="screenshaver.color.cosine_palette"{return true}
    !sp.semantic_role.is_empty()&&sp.semantic_role==tp.semantic_role&&
        matches!(sp.semantic_role.as_str(),"color"|"normal3d"|"direction3d"|"mask"|"intensity"|"distance"|"occlusion"|"curvature"|"offset2d")
        && !source.definition().terminal
}

/// Resource pairs are registered and type/semantic exact; ordinary support
/// is deliberately restricted to the resource neighborhood. No delayed
/// edges, naked ordinary graphs, or equivalent RGB captures at the terminal.
pub(super) fn build(graph:&Graph,output:NodeId,seed:u64)->ConnectionFeasibility{
    let node_ids:Vec<_>=graph.nodes.iter().map(|n|n.id).collect();
    let is_resource:Vec<_>=graph.nodes.iter().map(resource_node).collect();
    let consumers:Vec<_>=graph.nodes.iter().map(resource_consumer).collect();
    let bridges:Vec<_>=graph.nodes.iter().map(presentation_bridge).collect();
    let mut inputs=Vec::new();let mut outputs=Vec::new();
    let mut node_inputs=vec![Vec::new();node_ids.len()];
    let mut ordinary_by_type=HashMap::<String,Vec<usize>>::new();
    let mut resource_outputs=Vec::<(usize,usize,r::RegisteredPort)>::new();
    let mut exclusions=HashMap::new();
    let mut current_resource_inputs=HashSet::new();
    for (i,n) in graph.nodes.iter().enumerate(){
        if !eligible(n){continue}
        let m=n.definition();
        if n.id==output||is_resource[i]||bridges[i] {
            for slot in 0..n.input_count(){
                if slot>=n.legacy_input_count() && !r::port_at(m,Direction::Input,slot).is_some_and(current){continue}
                if let Some(descriptor)=n.input_port(slot){
                    if slot>=n.legacy_input_count(){current_resource_inputs.insert((n.id,slot));}
                    let others=r::alternative_inputs(m,slot).into_iter().flatten().collect::<Vec<_>>();
                    if !others.is_empty(){exclusions.insert((n.id,slot),others);}
                    node_inputs[i].push(inputs.len());inputs.push(IndexedPort{node:i,port:slot,descriptor});
                }
            }
        }
        if m.terminal{continue}
        for slot in 0..n.legacy_output_count(){
            if r::port_at(m,Direction::Output,slot).is_some(){continue}
            if let Some(descriptor)=n.output_port(slot){
                ordinary_by_type.entry(descriptor.ty.clone()).or_default().push(outputs.len());
                outputs.push(IndexedPort{node:i,port:slot,descriptor});
            }
        }
        for slot in 0..n.output_count(){
            if let Some(port)=r::port_at(m,Direction::Output,slot){resource_outputs.push((i,slot,port));}
        }
    }
    let mut possible=vec![Vec::<(usize,usize,bool)>::new();inputs.len()];
    let mut raw_pairs=0;let mut typed_pairs=0;
    for (i,p) in inputs.iter().enumerate(){
        let target=&graph.nodes[p.node];
        if p.port>=target.legacy_input_count(){
            let Some(input)=r::port_at(target.definition(),Direction::Input,p.port)else{continue};
            for &(j,slot,source) in &resource_outputs{
                raw_pairs+=1;
                if j==p.node||source.declaration.contract!=input.declaration.contract{continue}
                typed_pairs+=1;
                if target.id==output&&!matches!(source.declaration.binding,Binding::WarpedRgb{..}){continue}
                // Use the real graph validator for all six resource families,
                // including inline records (not the texture-only validator).
                if graph.check_connection(node_ids[j],slot,target.id,p.port).is_ok(){
                    possible[i].push((j,slot,true));
                }
            }
        }else if let Some(sources)=ordinary_by_type.get(&p.descriptor.ty){
            let required=graph.input_required(target.id,p.port);
            for &s in sources {
                raw_pairs+=1;
                let source=&outputs[s];let j=source.node;
                if j==p.node{continue}typed_pairs+=1;
                let from=&graph.nodes[j];
                let allowed=if target.id==output {
                    (consumers[j]||bridges[j])&&rgb(&source.descriptor)
                }else{
                    support(from,&source.descriptor,target,&p.descriptor,required,is_resource[j],is_resource[p.node])
                };
                if allowed{possible[i].push((j,source.port,false));}
            }
        }
    }
    // A root must have an optimistic upstream resource path. Walk
    // forward from all exact resource consumers through support edges
    // before backward reachability; don't enumerate ordinary-only roots.
    let mut reachable_resource=vec![false;node_ids.len()];
    let mut reachable_structured=vec![false;node_ids.len()];
    let mut structured_frontier=Vec::new();
    let mut successors=vec![Vec::new();node_ids.len()];
    let mut resource_frontier=Vec::new();
    for (i,p) in inputs.iter().enumerate(){
        for &(j,_,res) in &possible[i]{
            if res && !reachable_resource[p.node]{
                reachable_resource[p.node]=true;resource_frontier.push(p.node);
            }
            if res && r::port_at(graph.nodes[p.node].definition(),Direction::Input,p.port)
                .is_some_and(|r|!matches!(r.declaration.contract,ResourceContract::RenderBuffer2D(_)))
                && !reachable_structured[p.node]{
                reachable_structured[p.node]=true;structured_frontier.push(p.node);
            }
            successors[j].push(p.node);
        }
    }
    while let Some(j)=resource_frontier.pop(){
        for &k in &successors[j]{
            if !reachable_resource[k]{reachable_resource[k]=true;resource_frontier.push(k);}
        }
    }
    while let Some(j)=structured_frontier.pop(){
        for &k in &successors[j]{
            if !reachable_structured[k]{reachable_structured[k]=true;structured_frontier.push(k);}
        }
    }
    for (i,p) in inputs.iter().enumerate(){
        if node_ids[p.node]==output && p.port==0{
            possible[i].retain(|&(j,_,_)|reachable_resource[j]);
        }
    }
    let mut potential=vec![false;node_ids.len()];let mut pending=Vec::new();
    if let Some(i)=node_ids.iter().position(|&id|id==output){potential[i]=true;pending.push(i);}
    while let Some(i)=pending.pop(){
        for &p in &node_inputs[i]{for &(j,_,_) in &possible[p]{
            if !potential[j]{potential[j]=true;pending.push(j);}
        }}
    }
    let mut edges=Vec::new();let mut incoming=vec![Vec::new();inputs.len()];
    for (i,p) in inputs.iter().enumerate(){
        if !potential[p.node]{continue}
        for &(j,slot,res) in &possible[i]{
            let key=(node_ids[j],slot,node_ids[p.node],p.port);
            let rank=maker_discovery::edge_rank(key,seed);
            // Rank resource links before optional ordinary support so the
            // bounded walk reaches genuinely novel compositions early.
            // Put structured paths ahead of already abundant planar variants,
            // without removing any valid candidate or changing canonical parent.
            let structured_input=res&&r::port_at(graph.nodes[p.node].definition(),Direction::Input,p.port)
                .is_some_and(|r|!matches!(r.declaration.contract,ResourceContract::RenderBuffer2D(_)));
            let tier=if structured_input {0} else if node_ids[p.node]==output {
                if reachable_structured[j]{0}else{2}
            }else if !res&&reachable_structured[j] {1}else if res {2}else{3};
            let rank=(rank>>2)|((tier as u64)<<62);
            incoming[i].push(edges.len());edges.push(IndexedEdge{key,rank});
        }
        incoming[i].sort_unstable_by_key(|&j|(edges[j].rank,edges[j].key));
    }
    let reachable_nodes=potential.iter().filter(|&&v|v).count();let feasible_pairs=edges.len();
    ConnectionFeasibility{resource_scope:true,expanded_scope:true,exclusions,current_resource_inputs,node_ids,inputs,edges,incoming,node_inputs,potential,
        raw_pairs,typed_pairs,feasible_pairs,reachable_nodes,excluded_nodes:graph.nodes.len()-reachable_nodes}
}

pub(super) fn candidate_families(base:&Graph,candidate:&CompactCandidate)->BTreeSet<&'static str>{
    candidate.connections.iter().filter_map(|c|base.node(c.to).and_then(|n|
        r::port_at(n.definition(),Direction::Input,c.to_port))).filter(|p|current(*p))
        .map(|p|p.declaration.contract.type_identifier()).collect()
}

fn meaningful_structured(graph:&Graph)->bool{
    graph.connections.iter().any(|c|graph.node(c.to).is_some_and(|n|
        r::port_at(n.definition(),Direction::Input,c.to_port).is_some_and(|p|
            current(p)&&!matches!(p.declaration.contract,ResourceContract::RenderBuffer2D(_)))))
}
pub(super) fn meaningful_graph(graph:&Graph)->bool{
    // Discovery candidates are rooted. Preserve the spatial equivalence
    // rule, while admitting meaningful non-image resource contracts.
    let reachable=graph.output_reachable_ids();
    graph.connections.iter().any(|c|reachable.contains(&c.to)&&graph.node(c.to).is_some_and(|n|
        r::port_at(n.definition(),Direction::Input,c.to_port).is_some_and(|p|
            current(p)&&!matches!(p.declaration.contract,ResourceContract::RenderBuffer2D(_)))))
    || maker_resource_discovery::meaningful_graph(graph)
}

pub(super) fn complete_shape(base:&Graph,edges:&[Edge],output:NodeId)->bool{
    if edges.iter().filter(|e|e.2==output).count()!=1{return false}
    if !edges.iter().any(|e|base.node(e.2).is_some_and(|n|r::port_at(n.definition(),Direction::Input,e.3).is_some_and(current))){return false}
    // Compact only the active path; avoid cloning hundreds of disconnected
    // library nodes for each partial state. Graph validation is the same
    // authoritative validator used by the worker and compiler.
    let ids:HashSet<_>=edges.iter().flat_map(|e|[e.0,e.2]).collect();
    let mut graph=Graph::blank();
    graph.nodes=base.nodes.iter().filter(|n|ids.contains(&n.id)).cloned().collect();
    graph.connections=edges.iter().map(|e|crate::maker_graph::Connection{from:e.0,from_port:e.1,to:e.2,to_port:e.3}).collect();
    graph.unresolved_connections=base.unresolved_connections.iter().filter(|w|w["to"].as_u64().is_some_and(|id|ids.contains(&id))).cloned().collect();
    if !meaningful_structured(&graph)&&!maker_resource_discovery::meaningful_graph(&graph){return false}
    if graph.validate_renderable().is_err(){return false}
    // Structured records may need compiler-specific path checks; resource
    // planner and downstream safety/GL qualification remain separate.
    true
}

#[cfg(test)]
pub(super) fn fixtures()->Vec<(&'static str,Graph)> {
    let _=maker_library::initialize();
    fn add(g:&mut Graph,id:&str)->NodeId{g.add(id,[0.0;2]).unwrap()}
    fn slot(g:&Graph,n:NodeId,id:&str,input:bool)->usize{
        let node=g.node(n).unwrap();
        (0..if input{node.input_count()}else{node.output_count()}).find(|&p|
            (if input{node.input_port(p)}else{node.output_port(p)}).is_some_and(|p|p.id==id)).unwrap_or_else(||panic!("{}: {id}",node.module_id))
    }
    fn wire(g:&mut Graph,a:NodeId,o:&str,b:NodeId,i:&str){let p=slot(g,a,o,false);let q=slot(g,b,i,true);g.connect(a,p,b,q).unwrap();}
    fn chain(source:&str,op:&str,sink:&str,ip:&str,render:&str)->Graph{
        let mut g=Graph::blank();let out=g.nodes[0].id;let a=add(&mut g,source);let b=add(&mut g,sink);
        wire(&mut g,a,op,b,ip);wire(&mut g,b,render,out,"color");g
    }
    fn palette_chain(source:&str,op:&str,sink:&str,ip:&str,value:&str)->Graph{
        let mut g=Graph::blank();let out=g.nodes[0].id;let a=add(&mut g,source);let b=add(&mut g,sink);
        let p=add(&mut g,"screenshaver.color.cosine_palette");
        wire(&mut g,a,op,b,ip);wire(&mut g,b,value,p,"value");wire(&mut g,p,"color",out,"color");g
    }
    let mut cases=vec![
        ("material",chain("screenshaver.materials.surface_weathering_patina_field_3d","material3d","screenshaver.lighting.ggx_microfacet_lighting","material3d","combined_lighting")),
        ("curve2d",palette_chain("screenshaver.geometry.bezier_curve_field_2d","curve_stream2d","screenshaver.geometry.parametric_curve_bundle_accumulation_2d","curve_a2d","accumulated")),
        ("curve3d",chain("screenshaver.fields.viviani_curve_field_3d","curve_stream3d","screenshaver.particles.bezier_curve_particle_system_3d","curve_path3d","color")),
        ("particles2d",palette_chain("screenshaver.fields.independent_floating_particle_field_2d","particles_out2d","screenshaver.patterns.perspective_streak_field_2d","particles_in2d","intensity")),
        ("particles3d",chain("screenshaver.geometry.animated_smooth_sphere_union_field_3d","particles_out3d","screenshaver.particles.bezier_curve_particle_system_3d","particles_in3d","color")),
        ("volume",chain("screenshaver.volumetrics.procedural_cloud_bank_density_field_3d","density_volume3d","screenshaver.fields.volume_density_ray_integrator","density_volume3d","color")),
        ("mesh",chain("screenshaver.geometry.enneper_surface_mapping_3d","indexed_mesh3d","screenshaver.geometry.indexed_mesh_rasterizer_3d","indexed_mesh3d","color")),
    ];
    let mut g=Graph::blank();let o=g.nodes[0].id;
    let a=add(&mut g,"screenshaver.fields.viviani_curve_field_3d");
    let b=add(&mut g,"screenshaver.particles.bezier_curve_particle_system_3d");
    let c=add(&mut g,"screenshaver.particles.bezier_curve_particle_system_3d");
    wire(&mut g,a,"curve_stream3d",b,"curve_path3d");wire(&mut g,b,"particles_out3d",c,"particles_in3d");wire(&mut g,c,"color",o,"color");
    cases.push(("mixed_curve_particles",g));
    let mut g=Graph::blank();let o=g.nodes[0].id;
    let a=add(&mut g,"screenshaver.color.procedural_sine_rgb");let b=add(&mut g,"screenshaver.coordinates.radial_vortex_warp");
    wire(&mut g,a,"rgb_buffer",b,"source_rgb_buffer");wire(&mut g,b,"warped_rgb_buffer",o,"rgb_buffer");
    cases.push(("planar",g));
    cases
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn current_resources_fixtures_are_indexed_and_render_admitted(){
        for (name,graph) in fixtures(){
            let out=graph.nodes[0].id;
            let edges=connection_key(&graph);
            let mut base=graph.clone();base.connections.clear();
            let index=build(&base,out,42);
            assert!(edges.iter().all(|edge|index.edges.iter().any(|e|e.key==*edge)),"{name}: missing expected edge {edges:?}");
            assert!(complete_shape(&base,&edges,out),"{name}: incomplete");
            assert!(meaningful_graph(&graph),"{name}");
            assert!(!crate::maker_compiler::resources::temporal_active(&graph));
            for edge in &index.edges{
                let n=base.node(edge.key.2).unwrap();
                if let Some(p)=r::port_at(n.definition(),Direction::Input,edge.key.3){assert!(current(p),"{name}: previous edge indexed");}
            }
            candidate_admission(&graph).unwrap_or_else(|e|panic!("{name}: {e}"));
            let source=crate::maker_compiler::fragment_source(&graph).unwrap_or_else(|e|panic!("{name}: {e}"));
            crate::maker::candidate_complexity_gate(&source).unwrap_or_else(|e|panic!("{name}: {e}"));
            let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&graph)).unwrap();
            assert_eq!(connection_key(&graph),connection_key(&restored));
        }
    }
}
