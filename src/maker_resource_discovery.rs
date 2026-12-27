//! Opt-in current-frame resource discovery: exact native links in the
//! interior, authored RGB presentation or a warped image at the terminal.
//! Canonical traversal, checkpointing, GPU queue and ranking are shared.
use super::*;
use crate::maker_compiler::resources::{self as r, Binding, BufferContract, BufferPayload, Direction, FrameRead, ResourceContract};
use std::collections::BTreeMap;
type Edge=(NodeId,usize,NodeId,usize);

fn contract(port:r::RegisteredPort)->BufferContract {
    let ResourceContract::RenderBuffer2D(c)=port.declaration.contract else{unreachable!("only spatial buffers enter this index")};
    c
}
fn color_roots(n:&crate::maker_graph::Node)->Vec<usize>{
    let m=n.definition();
    if r::port_count(m,Direction::Input)==0{return Vec::new()}
    if m.id==crate::maker_compiler::DEFOCUS_ID{return vec![0]}
    let mut ports=Vec::new();
    for p in n.legacy_output_count()..n.output_count(){
        let Some(registered)=r::port_at(m,Direction::Output,p) else{continue};
        if !matches!(registered.declaration.contract,ResourceContract::RenderBuffer2D(_)) || contract(registered).payload!=BufferPayload::LinearRgb{continue}
        if let Binding::Capture{value_output}=registered.declaration.binding{
            if let Some(slot)=m.outputs.iter().position(|o|o.id==value_output&&o.ty=="vec3"){ports.push(slot);}
        }
    }
    ports.sort_unstable();ports.dedup();ports
}
/// Group producer endpoints by exact buffer contract. A simple RGB capture
/// at the terminal is equivalent to its original conventional RGB output.
pub(super) fn build(graph:&Graph,output:NodeId,seed:u64)->ConnectionFeasibility{
    let node_ids:Vec<_>=graph.nodes.iter().map(|n|n.id).collect();
    let mut inputs=Vec::new();
    let mut node_inputs=vec![Vec::new();node_ids.len()];
    let mut by_contract=BTreeMap::<BufferContract,Vec<(usize,usize,r::RegisteredPort)>>::new();
    let mut ordinary_roots=Vec::new();
    for (i,n) in graph.nodes.iter().enumerate(){
        let Some(m)=n.resolved_definition() else{continue};
        if m.terminal{
            if n.id==output{
                if let Some(descriptor)=n.input_port(0){
                    node_inputs[i].push(inputs.len());
                    inputs.push(IndexedPort{node:i,port:0,descriptor});
                }
            }else{continue}
        }else{
            ordinary_roots.extend(color_roots(n).into_iter().map(|p|(i,p)));
            for p in n.legacy_output_count()..n.output_count(){
                if let Some(port)=r::port_at(m,Direction::Output,p){
                    if matches!(port.declaration.contract,ResourceContract::RenderBuffer2D(_)){by_contract.entry(contract(port)).or_default().push((i,p,port));}
                }
            }
        }
        for p in n.legacy_input_count()..n.input_count(){
            if let (Some(descriptor),Some(port))=(n.input_port(p),r::port_at(m,Direction::Input,p)){
                if !matches!(port.declaration.binding,Binding::Sample{timing:FrameRead::Current,..}|Binding::ImageSource{timing:FrameRead::Current}){continue}
                node_inputs[i].push(inputs.len());
                inputs.push(IndexedPort{node:i,port:p,descriptor});
            }
        }
    }
    let mut possible=vec![Vec::<(usize,usize)>::new();inputs.len()];
    let mut raw_pairs=0;let mut typed_pairs=0;
    for (i,input) in inputs.iter().enumerate(){
        let target=&graph.nodes[input.node];
        if target.id==output&&input.port==0{
            raw_pairs+=ordinary_roots.len();typed_pairs+=ordinary_roots.len();
            possible[i].extend(ordinary_roots.iter().copied());continue
        }
        let Some(port)=r::port_at(target.definition(),Direction::Input,input.port) else{continue};
        let Some(sources)=by_contract.get(&contract(port)) else{continue};
        raw_pairs+=sources.len();
        for &(n,p,source) in sources{
            if n==input.node{continue}
            typed_pairs+=1;
            if target.id==output&&!matches!(source.declaration.binding,Binding::WarpedRgb{..}){continue}
            let c=crate::maker_graph::Connection{from:node_ids[n],from_port:p,to:target.id,to_port:input.port};
            if r::connection_read(graph,c).is_ok(){possible[i].push((n,p))}
        }
    }
    let mut potential=vec![false;node_ids.len()];
    let mut pending=Vec::new();
    if let Some(i)=node_ids.iter().position(|&id|id==output){potential[i]=true;pending.push(i)}
    while let Some(i)=pending.pop(){
        for &p in &node_inputs[i]{
            for &(n,_) in &possible[p]{if !potential[n]{potential[n]=true;pending.push(n)}}
        }
    }
    let mut edges=Vec::new();
    let mut incoming=vec![Vec::new();inputs.len()];
    for (i,input) in inputs.iter().enumerate(){
        if !potential[input.node]{continue}
        for &(n,p) in &possible[i]{
            let key=(node_ids[n],p,node_ids[input.node],input.port);
            incoming[i].push(edges.len());
            edges.push(IndexedEdge{key,rank:maker_discovery::edge_rank(key,seed)});
        }
        incoming[i].sort_unstable_by_key(|&j|(edges[j].rank,edges[j].key));
    }
    let reachable_nodes=potential.iter().filter(|&&x|x).count();
    let feasible_pairs=edges.len();
    ConnectionFeasibility{resource_scope:true,expanded_scope:false,exclusions:HashMap::new(),current_resource_inputs:Default::default(),node_ids,inputs,edges,incoming,node_inputs,potential,
        raw_pairs,typed_pairs,feasible_pairs,reachable_nodes,excluded_nodes:graph.nodes.len()-reachable_nodes}
}
/// Require a genuinely distinct spatial sample; same-pixel operations can
/// support a spatial chain, but cannot alone qualify as a new effect.
fn meaningful_input(n:&crate::maker_graph::Node,slot:usize)->bool{
    let Some(p)=r::port_at(n.definition(),Direction::Input,slot) else{return false};
    if matches!(p.declaration.binding,Binding::ImageSource{..}){return true}
    matches!(n.module_id.as_str(),
        "screenshaver.compositing.anisotropic_edge_preserving_filter_2d"|
        "screenshaver.geometry.height_field_normal_2d"|
        "screenshaver.geometry.deformed_grid_surface_3d"|
        "screenshaver.geometry.bouncing_text_block_3d"|
        "screenshaver.fields.fiber_optic_splay_2d"|
        "screenshaver.optics.depth_aware_aperture_defocus")
}
pub(super) fn meaningful_graph(graph:&Graph)->bool{
    let reachable=graph.output_reachable_ids();
    graph.connections.iter().any(|c|reachable.contains(&c.to)&&graph.node(c.to).is_some_and(|n|meaningful_input(n,c.to_port)))
}
/// Partial states still have unique descendants; incomplete paths never
/// occupy raw candidate storage. Full planner validation follows.
pub(super) fn complete_shape(base:&Graph,edges:&[Edge],output:NodeId)->bool{
    if edges.iter().filter(|e|e.2==output).count()!=1{return false}
    if !edges.iter().any(|e|base.node(e.2).is_some_and(|n|meaningful_input(n,e.3))){return false}
    let mut ids:Vec<_>=edges.iter().map(|e|e.0).chain(std::iter::once(output)).collect();
    ids.sort_unstable();ids.dedup();
    let connected=|id,p|edges.iter().any(|e|e.2==id&&e.3==p);
    for id in ids{
        let Some(n)=base.node(id) else{return false};
        let m=n.definition();
        for p in 0..n.legacy_input_count(){
            if base.input_required(id,p)&&!connected(id,p)&&!r::resource_input_for(m,p).is_some_and(|s|connected(id,s)){return false}
        }
        if let Some(source)=r::image_source_slot(m){
            let Some(warped)=r::port_id(m,Direction::Output,"warped_rgb_buffer") else{return false};
            if connected(id,source)!=edges.iter().any(|e|e.0==id&&e.1==warped.slot){return false}
        }
        if m.id==crate::maker_compiler::DEFOCUS_ID{
            let (Some(rgb),Some(depth))=(r::resource_input_for(m,0),r::resource_input_for(m,1)) else{return false};
            let (Some(a),Some(b))=(edges.iter().find(|e|e.2==id&&e.3==rgb),edges.iter().find(|e|e.2==id&&e.3==depth)) else{return false};
            if a.0!=b.0{return false}
        }
    }
    true
}

#[cfg(test)]
mod tests{
    use super::*;
    fn add(g:&mut Graph,id:&str)->NodeId{g.add(id,[0.0;2]).unwrap()}
    fn slot(g:&Graph,n:NodeId,d:Direction,id:&str)->usize{r::port_id(g.node(n).unwrap().definition(),d,id).unwrap().slot}
    #[test]
    fn batch9_resource_index_contracts_and_shape(){
        let _=maker_library::initialize();
        let mut g=Graph::blank();let o=g.nodes[0].id;
        let rgb=add(&mut g,"screenshaver.color.procedural_sine_rgb");
        let f=add(&mut g,r::FBM_ID);
        let w=add(&mut g,"screenshaver.coordinates.radial_vortex_warp");
        let grid=add(&mut g,r::GRID_ID);
        let index=build(&g,o,42);
        let rp=slot(&g,rgb,Direction::Output,"rgb_buffer");
        let wp=slot(&g,w,Direction::Output,"warped_rgb_buffer");
        let wi=slot(&g,w,Direction::Input,"source_rgb_buffer");
        let op=slot(&g,o,Direction::Input,"rgb_buffer");
        let a=(rgb,rp,w,wi);let b=(w,wp,o,op);
        assert!(index.edges.iter().any(|e|e.key==a));
        assert!(index.edges.iter().any(|e|e.key==b));
        assert!(!index.edges.iter().any(|e|e.key==(rgb,rp,o,op)));
        assert!(!index.edges.iter().any(|e|e.key.0==f&&e.key.2==w));
        assert!(!index.edges.iter().any(|e|e.key.0==rgb&&e.key.2==grid));
        assert!(!complete_shape(&g,&[b],o));
        assert!(!complete_shape(&g,&[(rgb,rp,o,op)],o));
        assert!(complete_shape(&g,&[a,b],o));
        g.connect(a.0,a.1,a.2,a.3).unwrap();g.connect(b.0,b.1,b.2,b.3).unwrap();
        assert!(meaningful_graph(&g));candidate_admission(&g).unwrap();
        let source=crate::maker_compiler::fragment_source(&g).unwrap();
        assert!(crate::compile_shader::multipass::has_marker(&source));
        crate::maker::candidate_complexity_gate(&source).unwrap();
    }
    #[test]
    fn batch11_index_includes_new_spatial_chain_but_never_delayed_inputs(){
        let _=maker_library::initialize();
        let mut g=Graph::blank();let o=g.nodes[0].id;
        let f=add(&mut g,r::FBM_ID);
        let c=add(&mut g,"screenshaver.compositing.scalar_field_compositor");
        let k=add(&mut g,r::FILTER_ID);
        let p=add(&mut g,"screenshaver.color.cosine_palette");
        let i=build(&g,o,42);
        let edges=[
            (f,slot(&g,f,Direction::Output,"scalar_buffer"),c,slot(&g,c,Direction::Input,"scalar_a_buffer")),
            (c,slot(&g,c,Direction::Output,"scalar_buffer"),k,slot(&g,k,Direction::Input,"source_buffer")),
            (k,slot(&g,k,Direction::Output,"filtered_buffer"),p,slot(&g,p,Direction::Input,"scalar_buffer")),
            (p,0,o,0),
        ];
        assert!(edges.iter().all(|edge|i.edges.iter().any(|e|e.key==*edge)));
        assert!(complete_shape(&g,&edges,o));
        for e in &i.edges {
            let n=g.node(e.key.2).unwrap();
            if let Some(port)=r::port_at(n.definition(),Direction::Input,e.key.3){
                assert!(!matches!(port.declaration.binding,Binding::Sample{timing:FrameRead::Previous,..}|Binding::ImageSource{timing:FrameRead::Previous}));
            }
        }
        for &(a,b,c,d) in &edges{g.connect(a,b,c,d).unwrap();}
        candidate_admission(&g).unwrap();
    }

}
