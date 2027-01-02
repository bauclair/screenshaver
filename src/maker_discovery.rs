//! CPU-only canonical, resumable iterative-deepening graph discovery.
//! Each rooted graph has one canonical parent: delete the greatest removable edge.
//! Shared production/test structural discovery; GPU work remains separate.
use super::*;
use crate::manage_localization::{format_named_parameters, runtime_text_or_factory_english};
use std::collections::{HashSet,BTreeMap,VecDeque};
use std::time::{Duration,Instant};
use std::path::PathBuf;

type Edge=(NodeId,usize,NodeId,usize);
fn setting(name:&str,default:usize,min:usize,max:usize)->usize{
    std::env::var(name).ok().and_then(|v|v.parse().ok()).unwrap_or(default).clamp(min,max)
}
// UI-selected production limit; the command-line test harness retains its env override.
static PRODUCTION_WIRE_LIMIT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(5);
fn wire_limit()->usize{PRODUCTION_WIRE_LIMIT.load(std::sync::atomic::Ordering::Relaxed)}
pub(super) fn set_production_wire_limit(limit:usize){
    PRODUCTION_WIRE_LIMIT.store(limit.clamp(3,25),std::sync::atomic::Ordering::Relaxed);
}
pub(super) fn seed()->u64{std::env::var("SCREENSHAVER_MAKER_TEST_SEED").ok().and_then(|s|s.parse().ok()).unwrap_or(0xBADC0FFEE)}
fn mix(mut x:u64)->u64{x^=x>>30;x=x.wrapping_mul(0xbf58476d1ce4e5b9);x^=x>>27;x=x.wrapping_mul(0x94d049bb133111eb);x^(x>>31)}
pub(super) fn edge_rank(e:Edge,seed:u64)->u64{
    let mut x=mix(seed^e.0);
    x=mix(x^(e.1 as u64));x=mix(x^e.2);mix(x^(e.3 as u64))
}
fn graph_edges(g:&Graph)->Vec<Edge>{connection_key(g)}
fn catalog_graph(scale:usize)->Result<Graph,String>{
    let mut graph=Graph::blank();
    let mut ids:Vec<String>=maker_library::get().modules.values().filter(|m|!m.terminal&&m.id!=crate::maker_compiler::meshes::RASTER).map(|m|m.id.clone()).collect();
    ids.sort();
    if ids.is_empty(){return Err(runtime_text_or_factory_english("maker.discovery.validation.maker_module_catalog_is_empty"))}
    for _ in 0..scale {for id in &ids {let n=graph.nodes.len();graph.add(id,[(n%16) as f32*30.0,(n/16) as f32*30.0])?;}}
    Ok(graph)
}
// A graph is rooted if every connected edge contributes to the Output Color graph.
fn rooted(g:&Graph,output:NodeId)->bool{
    let mut reached=HashSet::from([output]);
    let mut frontier=vec![output];
    while let Some(id)=frontier.pop(){
        for c in g.connections.iter().filter(|c|c.to==id){if reached.insert(c.from){frontier.push(c.from)}}
    }
    g.connections.iter().all(|c|reached.contains(&c.from)&&reached.contains(&c.to))
}
// A canonical parent is obtained by deleting the greatest removable edge.
// A removable edge is one whose deletion preserves rootedness.  The resulting
// parent is independent of the order in which the edges were originally added.
// An edge is removable when ALL REMAINING edges stay Output Color-reachable.
// The deleted edge may orphan a leaf source node; that is allowed. No Graph
// clone is needed, but the rootedness test must match rooted() exactly.
// Preserve the v2 canonical-parent definition and edge tuple ordering.
// The <=64-node fast path represents backward reachability with a u64.
// For each possible deleted edge, propagate reachable nodes from Output Color.
// A deletion is legal iff BOTH endpoints of every REMAINING edge are reachable.
// This intentionally allows the deleted edge to orphan its source node.
// The general HashSet implementation is retained for larger catalogs.
fn is_canonical_child(child:&Graph,added:Edge,output:NodeId)->bool{
    let edges=&child.connections;
    if !edges.iter().any(|c|(c.from,c.from_port,c.to,c.to_port)>added){return true}
    if child.nodes.len()>64 {return is_canonical_child_general(child,added,output)}

    // Dense node positions, not NodeId values, are used as bit positions.
    let ids:Vec<NodeId>=child.nodes.iter().map(|n|n.id).collect();
    let Some(output_index)=ids.iter().position(|id|*id==output) else {return false};
    let mut packed=Vec::with_capacity(edges.len());
    let mut incoming=[0u64;64];
    for c in edges {
        let Some(from)=ids.iter().position(|id|*id==c.from) else {return false};
        let Some(to)=ids.iter().position(|id|*id==c.to) else {return false};
        packed.push((from,to));
        incoming[to]|=1u64<<from;
    }

    // For deletion of edge i, all remaining edge endpoints must be reachable.
    // Prefix/suffix unions calculate that required set in O(1) per deletion.
    let mut prefix=vec![0u64;packed.len()+1];
    for (i,&(from,to)) in packed.iter().enumerate(){
        prefix[i+1]=prefix[i]|(1u64<<from)|(1u64<<to);
    }
    let mut suffix=vec![0u64;packed.len()+1];
    for i in (0..packed.len()).rev(){
        let (from,to)=packed[i];
        suffix[i]=suffix[i+1]|(1u64<<from)|(1u64<<to);
    }
    for (excluded,c) in edges.iter().enumerate(){
        if (c.from,c.from_port,c.to,c.to_port)<=added {continue}
        let (_,excluded_to)=packed[excluded];
        // Recompute only the target's predecessor mask, preserving parallel
        // connections between the same pair of nodes on different ports.
        let mut target_predecessors=0u64;
        for (i,&(from,to)) in packed.iter().enumerate(){
            if i!=excluded && to==excluded_to {target_predecessors|=1u64<<from;}
        }
        let required=prefix[excluded]|suffix[excluded+1];
        let mut reached=1u64<<output_index;
        let mut frontier=reached;
        while frontier!=0 {
            let to=frontier.trailing_zeros() as usize;
            frontier&=frontier-1;
            let predecessors=if to==excluded_to {target_predecessors} else {incoming[to]};
            let newly_reached=predecessors & !reached;
            reached|=newly_reached;
            frontier|=newly_reached;
            if reached&required==required {break}
        }
        if reached&required==required {return false}
        // The excluded source may be orphaned; do not require it reachable.
    }
    true
}
fn is_canonical_child_general(child:&Graph,added:Edge,output:NodeId)->bool{
    let edges=&child.connections;
    let mut reachable=HashSet::<NodeId>::with_capacity(child.nodes.len());
    let mut stack=Vec::<NodeId>::with_capacity(child.nodes.len());
    for excluded in edges.iter().filter(|c|(c.from,c.from_port,c.to,c.to_port)>added){
        reachable.clear();stack.clear();
        reachable.insert(output);stack.push(output);
        while let Some(to)=stack.pop(){
            for c in edges {
                if std::ptr::eq(c,excluded){continue}
                if c.to==to && reachable.insert(c.from){stack.push(c.from)}
            }
        }
        if edges.iter().filter(|c|!std::ptr::eq(*c,excluded))
            .all(|c|reachable.contains(&c.from)&&reachable.contains(&c.to)) {return false}
    }
    true
}

// Deliberately slow reference: reconstruct each possible parent and check
// rootedness using the original graph predicate, not the v3 shortcut.
fn reference_parent(child:&Graph,output:NodeId)->Option<Edge>{
    let mut edges=graph_edges(child);
    edges.sort_unstable_by(|a,b|b.cmp(a));
    for edge in edges {
        let mut parent=child.clone();
        parent.connections.retain(|c|(c.from,c.from_port,c.to,c.to_port)!=edge);
        if rooted(&parent,output){return Some(edge)}
    }
    None
}
fn path_from_frames(frames:&[Frame])->Vec<Edge>{
    frames.windows(2).filter_map(|pair|{
        let parent=pair[0].edges.clone();
        pair[1].edges.clone().into_iter().find(|e|!parent.contains(e))
    }).collect()
}
fn diagnostic_file(label:&str, payload:&serde_json::Value)->Result<PathBuf,String>{
    let path=std::env::temp_dir().join(format!("screenshaver-maker-canonical-{label}.json"));
    std::fs::write(&path,serde_json::to_vec_pretty(payload).map_err(|e|e.to_string())?)
        .map_err(|e|e.to_string())?;
    Ok(path)
}

// Compact rooted state: at most 25 edges. No workspace node copies.
fn reached(edges:&[Edge],root:NodeId,skip:Option<usize>,forward:bool)->Vec<NodeId>{
    let mut seen=vec![root];let mut i=0;
    while i<seen.len(){let n=seen[i];i+=1;
        for (j,e) in edges.iter().enumerate(){if skip==Some(j){continue}
            let (a,b)=if forward {(e.0,e.2)}else{(e.2,e.0)};
            if a==n && !seen.contains(&b){seen.push(b);}
        }
    }seen
}
fn removable(edges:&[Edge],output:NodeId,i:usize)->bool{
    let r=reached(edges,output,Some(i),false);
    edges.iter().enumerate().all(|(j,e)|j==i || (r.contains(&e.0)&&r.contains(&e.2)))
}
fn compact_parent(edges:&[Edge],output:NodeId)->Option<Edge>{
    edges.iter().enumerate().filter(|(i,_)|removable(edges,output,*i)).map(|(_,e)|*e).max()
}
fn candidates(edges:&[Edge],output:NodeId,index:&ConnectionFeasibility,_seed:u64)->Vec<Edge>{
    let reachable=reached(edges,output,None,false);let mut choices=Vec::new();
    for (i,&node) in index.node_ids.iter().enumerate(){
        if !reachable.contains(&node){continue}
        if index.resource_scope && node==output && edges.iter().any(|e|e.2==output){continue}
        let forbidden=reached(edges,node,None,true);
        for &p in &index.node_inputs[i]{
            if edges.iter().any(|e|e.2==node && (e.3==index.inputs[p].port ||
                (index.expanded_scope && index.exclusions.get(&(node,index.inputs[p].port)).is_some_and(|slots|slots.contains(&e.3))))){continue}
            for &id in &index.incoming[p]{if !forbidden.contains(&index.edges[id].key.0){choices.push(id);}}
        }
    }
    choices.sort_unstable_by_key(|&id|(index.edges[id].rank,index.edges[id].key));
    choices.into_iter().map(|id|index.edges[id].key).collect()
}
fn parent_threshold(edges:&[Edge],output:NodeId)->Option<(Edge,Vec<NodeId>)>{
    let edge=compact_parent(edges,output)?;
    Some((edge,reached(edges,output,edges.iter().position(|e|*e==edge),false)))
}
fn materialize(base:&Graph,edges:&[Edge])->Result<Graph,String>{
    let mut g=base.clone();g.connections.clear();
    for &(a,b,c,d) in edges {g.connect(a,b,c,d)?;} Ok(g)
}
#[derive(Debug,PartialEq,Eq)]
pub(super) enum EnumerationStep { Graph(Vec<Edge>), Exhausted, Yield }
struct Frame {edges:Vec<Edge>, choices:Vec<Edge>, next:usize, threshold:Option<(Edge,Vec<NodeId>)>}
struct Explorer {
    base:Graph, output:NodeId, feasibility:ConnectionFeasibility, required:std::collections::HashMap<NodeId,Vec<usize>>, base_valid:bool,
    frames:Vec<Frame>, depth_limit:usize, min_depth:usize, max_depth:usize, seed:u64, examined:u64, valid:u64, rejected_parent:u64,
    reference_checks:u64, reference_mismatches:u64, reference_enabled:bool, prefilter_enabled:bool, prefiltered:u64, traversal_digest:u64,
}
impl Explorer {
    fn new(base:Graph,seed:u64,reference_enabled:bool,prefilter_enabled:bool)->Result<Self,String>{
        Self::new_with_min(base,seed,reference_enabled,prefilter_enabled,1)
    }
    fn new_with_min(base:Graph,seed:u64,reference_enabled:bool,prefilter_enabled:bool,min_depth:usize)->Result<Self,String>{
        let output=base.nodes.iter().find(|n|n.definition().terminal).ok_or_else(|| runtime_text_or_factory_english("maker.discovery.validation.missing_output_node"))?.id;
        let started=Instant::now();
        let feasibility=ConnectionFeasibility::build(&base,output,seed);
        eprintln!("[MAKER ICE] index_build_ms={:.2}",started.elapsed().as_secs_f64()*1000.0);
        Self::new_indexed(base,seed,reference_enabled,prefilter_enabled,min_depth,feasibility)
    }
    fn new_indexed(base:Graph,seed:u64,reference_enabled:bool,prefilter_enabled:bool,min_depth:usize,feasibility:ConnectionFeasibility)->Result<Self,String>{
        let output=base.nodes.iter().find(|n|n.definition().terminal).ok_or_else(|| runtime_text_or_factory_english("maker.discovery.validation.missing_output_node"))?.id;
        let root=Vec::new();
        let choices=candidates(&root,output,&feasibility,seed);
        let cap=wire_limit();
        let max_depth=if cap==0 {feasibility.reachable_input_count()} else {feasibility.reachable_input_count().min(cap)};
        if min_depth==0 || min_depth>max_depth {return Err(format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.depth"), &[("min", &min_depth.to_string()), ("max", &max_depth.to_string())]));}
        let mut required=std::collections::HashMap::new();for n in &base.nodes {let ports:Vec<usize>=(0..n.legacy_input_count()).filter(|&p|base.input_required(n.id,p)).collect();required.insert(n.id,ports);}
        let base_valid={let mut g=base.clone();g.connections.clear();g.validate().is_ok()};
        Ok(Self{base,output,feasibility,required,base_valid,frames:vec![Frame{edges:root,choices,next:0,threshold:None}],depth_limit:min_depth,min_depth,max_depth,seed,examined:0,valid:0,rejected_parent:0,reference_checks:0,reference_mismatches:0,reference_enabled,prefilter_enabled,prefiltered:0,traversal_digest:0x6a09e667f3bcc909})
    }
    fn step(&mut self)->Result<Option<Vec<Edge>>,String>{
        match self.step_limited(usize::MAX,false)? {
            EnumerationStep::Graph(edges)=>Ok(Some(edges)),
            EnumerationStep::Exhausted=>Ok(None),
            EnumerationStep::Yield=>Err("Canonical traversal work limit exceeded".into()),
        }
    }
    fn step_limited(&mut self,budget:usize,single_lane:bool)->Result<EnumerationStep,String>{
        for _ in 0..budget {
            if self.frames.is_empty() {
                if single_lane || self.depth_limit>=self.max_depth {return Ok(EnumerationStep::Exhausted)}
                self.depth_limit+=1;
                let root=Vec::new();
                let choices=candidates(&root,self.output,&self.feasibility,self.seed);
                self.frames.push(Frame{edges:root,choices,next:0,threshold:None});
                continue;
            }
            let Some(frame)=self.frames.last_mut() else {return Ok(EnumerationStep::Exhausted)};
            // Expand only through the current iterative-deepening horizon.
            // Graph size is never used as an admission or gallery ranking criterion.
            if frame.edges.len()>=self.depth_limit {self.frames.pop();continue;}
            if frame.next>=frame.choices.len(){self.frames.pop();continue}
            let edge=frame.choices[frame.next];frame.next+=1;
            // This scope requires a resource connection. At the horizon
            // an ordinary-only graph cannot qualify, and cannot gain
            // another wire. Pruning it preserves the canonical path of
            // every admissible resource graph.
            if self.feasibility.expanded_scope && frame.edges.len()+1==self.depth_limit
                && !self.feasibility.current_resource_inputs.contains(&(edge.2,edge.3))
                && !frame.edges.iter().any(|e|self.feasibility.current_resource_inputs.contains(&(e.2,e.3))){
                continue;
            }
            let predicted_rejection=self.prefilter_enabled && frame.threshold.as_ref().is_some_and(|(e,reached)|*e>edge && reached.contains(&edge.2));
            if predicted_rejection && !self.reference_enabled {
                self.prefiltered+=1;
                self.rejected_parent+=1;
                continue;
            }
            let mut child=frame.edges.clone();child.push(edge);
            let optimized=!child.iter().enumerate().any(|(i,e)|*e>edge && removable(&child,self.output,i));
            // Run the slow oracle for every attempted successor, including
            // rejected ones. This catches false negatives as well as duplicates.
            if self.reference_enabled {
            let reference=reference_parent(&materialize(&self.base,&child)?,self.output);
            self.reference_checks+=1;
            if optimized!=(reference==Some(edge)) || (predicted_rejection && reference==Some(edge)) {
                self.reference_mismatches+=1;
                let payload=serde_json::json!({
                    "reason":"canonical parent disagreement or invalid parent prefilter",
                    "predicted_rejection":predicted_rejection,
                    "attempt":self.reference_checks,
                    "added_edge":edge,"optimized_accepts":optimized,
                    "reference_parent_edge":reference,
                    "parent_edges":child.clone().into_iter().filter(|e|*e!=edge).collect::<Vec<_>>(),
                    "child_edges":child.clone(),
                    "path_to_parent":path_from_frames(&self.frames),
                    "seed":self.seed
                });
                let path=diagnostic_file("parent-mismatch",&payload)?;
                eprintln!("[MAKER CANONICAL DIAGNOSTIC] parent mismatch: {}",path.display());
                return Err(format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.parent_disagreement"), &[("path", &path.display().to_string())]));
            }
            }
            if predicted_rejection {self.prefiltered+=1;}
            if !optimized {self.rejected_parent+=1;continue}
            if child.len()==self.depth_limit {self.examined+=1;}
            if child.len()==self.depth_limit {
                let valid=if self.feasibility.expanded_scope {
                    maker_expanded_discovery::complete_shape(&self.base,&child,self.output)
                } else if self.feasibility.resource_scope {
                    maker_resource_discovery::complete_shape(&self.base,&child,self.output)
                } else {
                    child.iter().any(|e|e.2==self.output && e.3==0) && std::iter::once(self.output).chain(child.iter().map(|e|e.0)).all(|id|self.required.get(&id).is_some_and(|ports|ports.iter().all(|&p|child.iter().any(|e|e.2==id && e.3==p)))) && self.base_valid
                };
                if valid{self.valid+=1}
            }
            let mut key=child.clone();key.sort_unstable();
            if child.len()!=self.depth_limit {
                let choices=candidates(&child,self.output,&self.feasibility,self.seed);
                let threshold=if self.prefilter_enabled {parent_threshold(&child,self.output)} else {None};
                self.frames.push(Frame{edges:child,choices,next:0,threshold});
                continue;
            }
            // Stable, order-sensitive fingerprint of every emitted graph, independent
            // of session and process boundaries. Not a cryptographic proof.
            self.traversal_digest=mix(self.traversal_digest ^ (key.len() as u64));
            for &(from,from_port,to,to_port) in &key {
                self.traversal_digest=mix(self.traversal_digest ^ mix(from));
                self.traversal_digest=mix(self.traversal_digest ^ mix(from_port as u64));
                self.traversal_digest=mix(self.traversal_digest ^ mix(to));
                self.traversal_digest=mix(self.traversal_digest ^ mix(to_port as u64));
            }
            return Ok(EnumerationStep::Graph(key))
        }
        Ok(EnumerationStep::Yield)
    }
    fn checkpoint(&self,scale:usize)->Result<usize,String>{self.checkpoint_at(scale,&checkpoint_path())}
    fn checkpoint_at(&self,scale:usize,path:&std::path::Path)->Result<usize,String>{
        Self::write_checkpoint(path,&self.checkpoint_value(scale))
    }
    fn checkpoint_value(&self,scale:usize)->serde_json::Value{
        let frames:Vec<_>=self.frames.iter().map(|f| {
            let mut edges = f.edges.clone();
            edges.sort_unstable();
            serde_json::json!({"edges": edges, "next": f.next})
        }).collect();
        serde_json::json!({"version":17,"wire_limit":wire_limit(),"min_wire_limit":self.min_depth,"depth_limit":self.depth_limit,"scale":scale,"seed":self.seed,
            "catalog":scoped_fingerprint(&self.base,&self.feasibility),"examined":self.examined,"valid":self.valid,
            "rejected_parent":self.rejected_parent,"traversal_digest":self.traversal_digest,"prefiltered":self.prefiltered,"prefilter_enabled":self.prefilter_enabled,"reference_checks":self.reference_checks,
            "reference_mismatches":self.reference_mismatches,"frames":frames})
    }
    fn write_checkpoint(path:&std::path::Path,value:&serde_json::Value)->Result<usize,String>{
        let tmp=path.with_extension("tmp");
        let bytes=serde_json::to_vec(value).map_err(|e|e.to_string())?;
        std::fs::write(&tmp,&bytes).map_err(|e|e.to_string())?;
        std::fs::rename(&tmp,&path).map_err(|e|e.to_string())?;
        Ok(bytes.len())
    }
    fn restore(base:Graph,scale:usize,seed:u64,reference_enabled:bool,prefilter_enabled:bool)->Result<Self,String>{
        Self::restore_at(base,scale,seed,reference_enabled,prefilter_enabled,1,&checkpoint_path(),None)
    }
    fn restore_at(base:Graph,scale:usize,seed:u64,reference_enabled:bool,prefilter_enabled:bool,min_depth:usize,path:&std::path::Path,index:Option<ConnectionFeasibility>)->Result<Self,String>{
        let bytes=std::fs::read(path).map_err(|e|e.to_string())?;
        let v:serde_json::Value=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
        if v["version"].as_u64()!=Some(17)||v["wire_limit"].as_u64()!=Some(wire_limit() as u64)||v["min_wire_limit"].as_u64()!=Some(min_depth as u64)||v["scale"].as_u64()!=Some(scale as u64)
            ||v["seed"].as_u64()!=Some(seed)||v["catalog"].as_u64()!=Some(index.as_ref().map_or_else(||catalog_fingerprint(&base),|i|scoped_fingerprint(&base,i)))
            ||v["prefilter_enabled"].as_bool()!=Some(prefilter_enabled){
            return Err(runtime_text_or_factory_english("maker.discovery.validation.checkpoint_version_catalog_scale_or_seed_mismatch"))
        }
        let mut result=match index {Some(index)=>Self::new_indexed(base,seed,reference_enabled,prefilter_enabled,min_depth,index)?,None=>Self::new_with_min(base,seed,reference_enabled,prefilter_enabled,min_depth)?};
        result.depth_limit=v["depth_limit"].as_u64().ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_field_missing"), &[("field", "depth_limit")]))? as usize;
        if result.depth_limit<result.min_depth || result.depth_limit>result.max_depth {return Err(runtime_text_or_factory_english("maker.discovery.validation.checkpoint_depth_limit_out_of_bounds"))}
        result.frames.clear();
        for item in v["frames"].as_array().ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_field_missing"), &[("field", "frames")]))? {
            let mut g=result.base.clone();g.connections.clear();
            for edge in item["edges"].as_array().ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_field_missing"), &[("field", "edges")]))?{
                let a=edge.as_array().ok_or_else(|| runtime_text_or_factory_english("maker.discovery.validation.invalid_edge"))?;
                if a.len()!=4{return Err(runtime_text_or_factory_english("maker.discovery.validation.invalid_edge_width"))}
                let e=(a[0].as_u64().ok_or_else(|| runtime_text_or_factory_english("maker.discovery.validation.invalid_from"))?,a[1].as_u64().ok_or_else(|| runtime_text_or_factory_english("maker.discovery.validation.invalid_from_port"))? as usize,
                    a[2].as_u64().ok_or_else(|| runtime_text_or_factory_english("maker.discovery.validation.invalid_to"))?,a[3].as_u64().ok_or_else(|| runtime_text_or_factory_english("maker.discovery.validation.invalid_to_port"))? as usize);
                if result.feasibility.resource_scope && !result.feasibility.edges.iter().any(|candidate|candidate.key==e){
                    return Err(runtime_text_or_factory_english("maker.discovery.validation.invalid_edge"));
                }
                g.connect(e.0,e.1,e.2,e.3)?;
            }
            let edges=graph_edges(&g);
            let choices=candidates(&edges,result.output,&result.feasibility,seed);
            let next=item["next"].as_u64().ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_field_missing"), &[("field", "next")]))? as usize;
            if next>choices.len(){return Err(runtime_text_or_factory_english("maker.discovery.validation.checkpoint_cursor_out_of_bounds"))}
            let threshold=if prefilter_enabled {parent_threshold(&edges,result.output)} else {None};
            result.frames.push(Frame{edges,choices,next,threshold});
        }
        result.examined=v["examined"].as_u64().ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_field_missing"), &[("field", "examined")]))?;
        result.valid=v["valid"].as_u64().ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_field_missing"), &[("field", "valid")]))?;
        result.rejected_parent=v["rejected_parent"].as_u64().ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_field_missing"), &[("field", "rejected_parent")]))?;
        result.prefiltered=v["prefiltered"].as_u64().ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_field_missing"), &[("field", "prefiltered")]))?;
        result.traversal_digest=v["traversal_digest"].as_u64().ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_field_missing"), &[("field", "traversal_digest")]))?;
        result.reference_checks=v["reference_checks"].as_u64().ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_field_missing"), &[("field", "reference_checks")]))?;
        result.reference_mismatches=v["reference_mismatches"].as_u64().ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_field_missing"), &[("field", "reference_mismatches")]))?;
        Ok(result)
    }
}
fn scoped_fingerprint(g:&Graph,index:&ConnectionFeasibility)->u64{
    let legacy=catalog_fingerprint(g);
    if !index.resource_scope{return legacy}
    let mut hash=mix(legacy ^ if index.expanded_scope {0x8b1d_0000_0000_0002}else{0x8b1d_0000_0000_0001});
    for edge in &index.edges{
        let (a,b,c,d)=edge.key;
        for v in [a,b as u64,c,d as u64,edge.rank]{hash=mix(hash^v);}
    }
    hash
}
fn catalog_fingerprint(g:&Graph)->u64{
    let mut hash=0x6a09e667f3bcc909u64;
    for n in &g.nodes {hash=mix(hash^n.id);for b in n.module_id.bytes(){hash=mix(hash^(b as u64));}}
    // Include full source definitions of all registered official and community
    // modules, not only the graph's node IDs. A port/GLSL/parameter edit changes
    // the catalog fingerprint even when its module ID is unchanged.
    mix(hash ^ maker_library::get().catalog_fingerprint)
}
fn checkpoint_path()->PathBuf{std::env::temp_dir().join("screenshaver-maker-discovery-canonical-v17.json")}

// Production adapter: the qualified traversal remains the single implementation.
// Its checkpoint is intentionally separate from the /tmp test harness.
// RCD-01: bounded, stratified random construction over the existing ICE index.
// Exact sorted edge keys deduplicate samples within this CPU batch. This is
// sampling, not exhaustive enumeration or uniform sampling of all graphs.
pub(super) fn randomized_mode()->bool {
    std::env::var("SCREENSHAVER_MAKER_DISCOVERY_MODE").as_deref()!=Ok("sequential")
}
fn random_seed()->Result<u64,String>{
    if let Ok(value)=std::env::var("SCREENSHAVER_MAKER_DISCOVERY_SEED") {
        return value.parse().map_err(|_|runtime_text_or_factory_english("maker.discovery.validation.invalid_screenshaver_maker_discovery_seed_expected_u64"));
    }
    use std::io::Read;
    let mut bytes=[0u8;8];
    std::fs::File::open("/dev/urandom").and_then(|mut f|f.read_exact(&mut bytes)).map_err(|e|format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.entropy"), &[("error", &e.to_string())]))?;
    Ok(u64::from_le_bytes(bytes))
}
struct RandomDiscovery {
    rng:u64, roots:Vec<Edge>, depths:Vec<usize>, ordinal:usize,
    seen:HashSet<Vec<Edge>>, attempts:u64, duplicates:u64, dead_ends:u64, stopped:bool,
}
impl RandomDiscovery {
    fn pick(&mut self,n:usize)->usize {
        self.rng=self.rng.wrapping_add(0x9e3779b97f4a7c15);
        ((mix(self.rng) as u128*n as u128)>>64) as usize
    }
    fn new(explorer:&Explorer,seed:u64)->Self {
        let mut r=Self{rng:seed,roots:candidates(&[],explorer.output,&explorer.feasibility,seed),
            depths:(explorer.min_depth..=explorer.max_depth).collect(),ordinal:0,seen:HashSet::new(),attempts:0,duplicates:0,dead_ends:0,stopped:false};
        for i in (1..r.roots.len()).rev(){let j=r.pick(i+1);r.roots.swap(i,j);}
        for i in (1..r.depths.len()).rev(){let j=r.pick(i+1);r.depths.swap(i,j);}
        r
    }
    fn sample(&mut self,x:&Explorer)->Option<Vec<Edge>> {
        if self.roots.is_empty() || self.depths.is_empty(){return None}
        let root=self.roots[self.ordinal%self.roots.len()];
        let depth=self.depths[(self.ordinal%self.roots.len()+self.ordinal/self.roots.len())%self.depths.len()];
        self.ordinal=self.ordinal.wrapping_add(1);
        let mut edges=vec![root];
        while edges.len()<depth {
            let reachable=reached(&edges,x.output,None,false);
            let mut ports=Vec::new();
            for node in reachable {
                if let Some(i)=x.feasibility.node_ids.iter().position(|&id|id==node){
                    for &p in &x.feasibility.node_inputs[i]{
                        if !x.feasibility.incoming[p].is_empty() && !edges.iter().any(|e|e.2==node && e.3==x.feasibility.inputs[p].port){ports.push(p);}
                    }
                }
            }
            if ports.is_empty(){return None}
            let mut chosen=None;
            // Bounded rejection sampling avoids allocating/sorting every possible successor.
            for _ in 0..32 {
                let p=ports[self.pick(ports.len())];
                let incoming=&x.feasibility.incoming[p];
                let e=x.feasibility.edges[incoming[self.pick(incoming.len())]].key;
                if !reached(&edges,e.2,None,true).contains(&e.0){chosen=Some(e);break}
            }
            edges.push(chosen?);
        }
        edges.sort_unstable();Some(edges)
    }
    fn next(&mut self,x:&mut Explorer)->Option<Vec<Edge>> {
        if self.stopped{return None}
        // A finite retry ceiling prevents an exhausted or sparse workspace
        // from spinning forever. Reaching it is NOT proof of exhaustion.
        for _ in 0..128 {
            self.attempts+=1;
            let Some(key)=self.sample(x) else {self.dead_ends+=1;continue};
            if !self.seen.insert(key.clone()){self.duplicates+=1;continue}
            x.examined+=1;x.depth_limit=key.len();
            if key.iter().any(|e|e.2==x.output && e.3==0) && std::iter::once(x.output).chain(key.iter().map(|e|e.0)).all(|id|x.required.get(&id).is_some_and(|ports|ports.iter().all(|&p|key.iter().any(|e|e.2==id && e.3==p)))) && x.base_valid{x.valid+=1;}
            x.traversal_digest=mix(x.traversal_digest ^ key.len() as u64);
            for &(a,b,c,d) in &key {for v in [a,b as u64,c,d as u64]{x.traversal_digest=mix(x.traversal_digest ^ mix(v));}}
            return Some(key)
        }
        self.stopped=true;None
    }
}
// Scheduling preference only, not an admission rule. Resource/required
// links go first, and lower-cost producers are tried before expensive ones
// within each kind. This avoids spending the first thousands of states
// extending costly or incomplete branches with incidental support wires.
fn prioritize_resource_index(base:&Graph,index:&mut ConnectionFeasibility){
    if !index.resource_scope{return}
    let costs:std::collections::HashMap<_,_>=base.nodes.iter().map(|n|{
        let (work,mult)=node_safety_profile(n).unwrap_or((65536,8));
        (n.id,work.max(1).ilog2() as u64+mult.max(1).ilog2() as u64)
    }).collect();
    for edge in &mut index.edges {
        let (from,_,to,slot)=edge.key;
        let resource=base.node(to).and_then(|n|n.resolved_definition()).and_then(|m|
            crate::maker_compiler::resources::port_at(m,crate::maker_compiler::resources::Direction::Input,slot)).is_some();
        let tier=if resource{0u64}else if base.input_required(to,slot){1}else{2};
        let expense=costs.get(&from).copied().unwrap_or(31).min(31);
        // Preserve the original seeded rank within each preference bucket.
        edge.rank=(tier<<62)|(expense<<57)|(edge.rank&((1u64<<57)-1));
    }
    for input in &mut index.incoming{
        input.sort_unstable_by_key(|&i|(index.edges[i].rank,index.edges[i].key));
    }
}

// Each resource graph has exactly one terminal wire and one final wire
// count. These disjoint lanes retain the original canonical-parent rule but
// round-robin their traversal, rather than exhausting one enormous subtree.
const RESOURCE_LANE_STATES:usize=16;
const RESOURCE_LANE_WORK:usize=512;
#[derive(serde::Serialize,serde::Deserialize)]
struct ResourceCursor {edges:Vec<Edge>,next:usize}
#[derive(serde::Serialize,serde::Deserialize)]
struct ResourceLane {root:Edge,depth:usize,cursors:Vec<ResourceCursor>}
#[derive(serde::Serialize,serde::Deserialize)]
struct ResourceSchedule {
    pending:VecDeque<ResourceLane>,
    active:Option<ResourceLane>,
    emitted:usize,
}
impl ResourceSchedule {
    fn new(e:&mut Explorer)->Self{
        let roots=candidates(&[],e.output,&e.feasibility,e.seed);
        let depths=e.max_depth-e.min_depth+1;
        let mut pending=VecDeque::new();
        for offset in 0..depths {
            for (i,&root) in roots.iter().enumerate(){
                // Interleave depths as well as terminal producers.
                pending.push_back(ResourceLane{root,depth:e.min_depth+(i+offset)%depths,cursors:Vec::new()});
            }
        }
        e.frames.clear();
        Self{pending,active:None,emitted:0}
    }
    fn make_frame(e:&Explorer,edges:Vec<Edge>,next:usize)->Result<Frame,String>{
        let choices=candidates(&edges,e.output,&e.feasibility,e.seed);
        if next>choices.len(){return Err("Resource lane cursor out of bounds".into())}
        let threshold=if e.prefilter_enabled{parent_threshold(&edges,e.output)}else{None};
        Ok(Frame{edges,choices,next,threshold})
    }
    fn activate(&mut self,e:&mut Explorer)->Result<bool,String>{
        let Some(mut lane)=self.pending.pop_front() else{return Ok(false)};
        e.depth_limit=lane.depth;
        e.frames.clear();
        if lane.cursors.is_empty(){
            e.frames.push(Self::make_frame(e,vec![lane.root],0)?);
        }else{
            for cursor in lane.cursors.drain(..){
                e.frames.push(Self::make_frame(e,cursor.edges,cursor.next)?);
            }
        }
        self.active=Some(lane);self.emitted=0;
        Ok(true)
    }
    fn rotate(&mut self,e:&mut Explorer){
        if let Some(mut lane)=self.active.take(){
            lane.cursors=e.frames.drain(..).map(|f|ResourceCursor{edges:f.edges,next:f.next}).collect();
            if !lane.cursors.is_empty(){self.pending.push_back(lane);}
        }
        self.emitted=0;
    }
    fn step(&mut self,e:&mut Explorer)->Result<EnumerationStep,String>{
        if self.active.is_none() && !self.activate(e)?{return Ok(EnumerationStep::Exhausted)}
        match e.step_limited(RESOURCE_LANE_WORK,true)?{
            EnumerationStep::Graph(edges)=>{
                self.emitted+=1;
                if self.emitted>=RESOURCE_LANE_STATES{
                    self.rotate(e);
                }
                Ok(EnumerationStep::Graph(edges))
            }
            EnumerationStep::Yield=>{self.rotate(e);Ok(EnumerationStep::Yield)}
            EnumerationStep::Exhausted=>{
                self.active=None;self.emitted=0;
                Ok(if self.pending.is_empty(){EnumerationStep::Exhausted}else{EnumerationStep::Yield})
            }
        }
    }
    fn restore(e:&Explorer,path:&std::path::Path)->Result<Self,String>{
        let value:serde_json::Value=serde_json::from_slice(&std::fs::read(path).map_err(|x|x.to_string())?).map_err(|x|x.to_string())?;
        let schedule:Self=serde_json::from_value(value["resource_schedule"].clone()).map_err(|x|x.to_string())?;
        let roots:HashSet<_>=candidates(&[],e.output,&e.feasibility,e.seed).into_iter().collect();
        let mut pairs=HashSet::new();
        let mut validate=|lane:&ResourceLane,frames:&[(Vec<Edge>,usize)]|->Result<(),String>{
            if !roots.contains(&lane.root)||!(e.min_depth..=e.max_depth).contains(&lane.depth)
                ||!pairs.insert((lane.root,lane.depth))||frames.len()>=lane.depth {
                return Err("Invalid resource discovery lane".into())
            }
            for (i,(edges,next)) in frames.iter().enumerate(){
                if edges.len()!=i+1||!edges.contains(&lane.root)||!rooted(&materialize(&e.base,edges)?,e.output){
                    return Err("Invalid resource discovery lane path".into())
                }
                let choices=candidates(edges,e.output,&e.feasibility,e.seed);
                if *next>choices.len(){return Err("Invalid resource discovery lane cursor".into())}
                if let Some((child,_))=frames.get(i+1){
                    if *next==0||!child.contains(&choices[*next-1])||!edges.iter().all(|x|child.contains(x))
                        ||compact_parent(child,e.output)!=Some(choices[*next-1]){
                        return Err("Invalid resource discovery lane ancestry".into())
                    }
                }
            }
            Ok(())
        };
        for lane in &schedule.pending {
            validate(lane,&lane.cursors.iter().map(|c|(c.edges.clone(),c.next)).collect::<Vec<_>>())?;
        }
        if let Some(lane)=&schedule.active{
            if !lane.cursors.is_empty()||e.frames.is_empty()||lane.depth!=e.depth_limit||schedule.emitted>=RESOURCE_LANE_STATES{
                return Err("Invalid active resource discovery lane".into())
            }
            validate(lane,&e.frames.iter().map(|f|(f.edges.clone(),f.next)).collect::<Vec<_>>())?;
        }else if !e.frames.is_empty()||schedule.emitted!=0{
            return Err("Invalid inactive resource discovery lane".into())
        }
        Ok(schedule)
    }
}

pub(super) struct ProductionEnumeration { explorer:Explorer, path:PathBuf, random:Option<RandomDiscovery>, resource:Option<ResourceSchedule> }
impl ProductionEnumeration {
    fn family(scope:DiscoveryScope)->&'static str{
        match scope {DiscoveryScope::Conventional=>"canonical-v17",DiscoveryScope::Spatial=>"resource-diverse-v2",DiscoveryScope::CurrentResources=>"current-resources-diverse-v2"}
    }
    fn checkpoint_filename(min_wires:usize,max_wires:usize,scope:DiscoveryScope)->String{
        format!("discovery-{}-minwires-{min_wires}-maxwires-{max_wires}.json",Self::family(scope))
    }
    fn path(min_wires:usize,max_wires:usize,scope:impl Into<DiscoveryScope>)->Result<PathBuf,String>{
        let home=std::env::var_os("HOME").ok_or("HOME is not set")?;
        Ok(PathBuf::from(home).join(".config/screenshaver/maker").join(Self::checkpoint_filename(min_wires,max_wires,scope.into())))
    }
    // One-time migration of the historical display total from existing
    // production checkpoints. This reads only counters, never traversal state,
    // and does not require the current inventory to match an old catalog.
    pub(super) fn recover_examined_totals(dir:&std::path::Path)->Vec<(DiscoveryTotalKey,u64)>{
        let Ok(entries)=std::fs::read_dir(dir) else{return Vec::new()};
        let mut recovered=Vec::new();
        for entry in entries.flatten(){
            let name=entry.file_name();
            let Some(name)=name.to_str() else{continue};
            for scope in [DiscoveryScope::Conventional,DiscoveryScope::Spatial,DiscoveryScope::CurrentResources]{
                let prefix=format!("discovery-{}-minwires-",Self::family(scope));
                let Some(range)=name.strip_prefix(&prefix).and_then(|s|s.strip_suffix(".json")) else{continue};
                let Some((min,max))=range.split_once("-maxwires-") else{continue};
                let (Ok(min),Ok(max))=(min.parse::<usize>(),max.parse::<usize>()) else{continue};
                if !(2..=25).contains(&min) || !(3..=25).contains(&max) || min>max
                    || name!=Self::checkpoint_filename(min,max,scope){continue}
                let Ok(bytes)=std::fs::read(entry.path()) else{continue};
                let Ok(checkpoint)=serde_json::from_slice::<serde_json::Value>(&bytes) else{continue};
                if checkpoint["version"].as_u64()!=Some(17)
                    || checkpoint["scale"].as_u64()!=Some(1)
                    || checkpoint["min_wire_limit"].as_u64()!=Some(min as u64)
                    || checkpoint["wire_limit"].as_u64()!=Some(max as u64)
                    || checkpoint["catalog"].as_u64().is_none()
                    || (scope.resource() && !checkpoint["resource_schedule"].is_object()) {continue}
                if let Some(examined)=checkpoint["examined"].as_u64(){recovered.push(((scope,min,max),examined));}
            }
        }
        recovered
    }
    pub(super) fn reset_checkpoint_for_scope(min_wires:usize,max_wires:usize,scope:DiscoveryScope)->Result<(),String>{
        if !(2..=25).contains(&min_wires) || !(3..=25).contains(&max_wires) || min_wires>max_wires {
            return Err(format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.wire_range"), &[("min", &min_wires.to_string()), ("max", &max_wires.to_string())]));
        }
        let path=Self::path(min_wires,max_wires,scope)?;
        match std::fs::remove_file(path){Ok(())=>Ok(()),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(()),Err(e)=>Err(e.to_string())}
    }
    pub(super) fn open(base:Graph,min_wires:usize,max_wires:usize,mut index:ConnectionFeasibility)->Result<(Self,bool),String>{
        if !(2..=25).contains(&min_wires) || !(3..=25).contains(&max_wires) || min_wires>max_wires {
            return Err(format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.wire_range"), &[("min", &min_wires.to_string()), ("max", &max_wires.to_string())]));
        }
        if wire_limit()!=max_wires {return Err(runtime_text_or_factory_english("maker.discovery.validation.production_wire_limit_differs_from_selected_maximum"));}
        let path=Self::path(min_wires,max_wires,if index.expanded_scope {DiscoveryScope::CurrentResources}else{index.resource_scope.into()})?;
        let seed=seed();
        prioritize_resource_index(&base,&mut index);
        if !index.resource_scope && randomized_mode(){
            let random_seed=random_seed()?;
            let explorer=Explorer::new_indexed(base,seed,false,true,min_wires,index)?;
            let random=RandomDiscovery::new(&explorer,random_seed);
            crate::maker::operational_log(format_args!("[MAKER RCD] seed={random_seed} roots={} depths={:?}",random.roots.len(),random.depths));
            return Ok((Self{explorer,path,random:Some(random),resource:None},false));
        }
        // Inspect only the catalog identity before restoring. Other mismatches,
        // malformed JSON, unreadable files, and corrupt traversal frames remain
        // errors rather than being silently interpreted as catalog changes.
        let mut resumed=false;
        let mut catalog_changed=false;
        if path.exists() {
            let bytes=std::fs::read(&path).map_err(|e|format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_read"), &[("error", &e.to_string())]))?;
            let checkpoint:serde_json::Value=serde_json::from_slice(&bytes)
                .map_err(|e|format_named_parameters(&runtime_text_or_factory_english("maker.discovery.validation.checkpoint_json"), &[("error", &e.to_string())]))?;
            let stored=checkpoint["catalog"].as_u64()
                .ok_or_else(|| runtime_text_or_factory_english("maker.discovery.validation.enumeration_checkpoint_is_missing_a_valid_catalog_fingerprint"))?;
            if stored!=scoped_fingerprint(&base,&index) {
                // Only the selected wire-limit checkpoint will be overwritten on
                // the next save. Other wire-limit checkpoints remain untouched.
                catalog_changed=true;
                eprintln!("[MAKER DISCOVERY] module catalog changed; starting fresh enumeration for min_wires={} max_wires={}",min_wires,max_wires);
            } else {
                resumed=true;
            }
        }
        let mut explorer=if catalog_changed || !resumed {Explorer::new_indexed(base,seed,false,true,min_wires,index)?}
            else {Explorer::restore_at(base,1,seed,false,true,min_wires,&path,Some(index))?};
        let resource=if explorer.feasibility.resource_scope{
            Some(if resumed && !catalog_changed{ResourceSchedule::restore(&explorer,&path)?}else{ResourceSchedule::new(&mut explorer)})
        }else{None};
        Ok((Self{explorer,path,random:None,resource},resumed && !catalog_changed))
    }
    // The canonical engine emits sorted, validated structural edge tuples.
    pub(super) fn next_edges(&mut self)->Result<EnumerationStep,String>{
        if let Some(resource)=self.resource.as_mut(){return resource.step(&mut self.explorer)}
        let next=if let Some(random)=self.random.as_mut(){random.next(&mut self.explorer)}else{self.explorer.step()?};
        Ok(next.map_or(EnumerationStep::Exhausted,EnumerationStep::Graph))
    }
    pub(super) fn random_stats(&self)->Option<String>{self.random.as_ref().map(|r|format!("attempts={} unique={} duplicates={} dead_ends={} digest={:016x} retry_limit={}",r.attempts,self.explorer.examined,r.duplicates,r.dead_ends,self.explorer.traversal_digest,r.stopped))}
    pub(super) fn save(&self)->Result<(),String>{
        if self.random.is_some(){return Ok(())}
        if let Some(dir)=self.path.parent(){std::fs::create_dir_all(dir).map_err(|e|e.to_string())?;}
        if let Some(resource)=&self.resource{
            let mut value=self.explorer.checkpoint_value(1);
            value["resource_schedule"]=serde_json::to_value(resource).map_err(|e|e.to_string())?;
            Explorer::write_checkpoint(&self.path,&value).map(|_|())
        }else{self.explorer.checkpoint_at(1,&self.path).map(|_|())}
    }
    pub(super) fn examined(&self)->u64{self.explorer.examined}
    pub(super) fn valid(&self)->u64{self.explorer.valid}
    pub(super) fn rejected(&self)->u64{self.explorer.rejected_parent}
    pub(super) fn digest(&self)->u64{self.explorer.traversal_digest}
    pub(super) fn depth_limit(&self)->usize{self.explorer.depth_limit}
}

// Exhaustive independent queue oracle on a deliberately small inventory.
// The oracle uses no canonical-parent pruning and deduplicates by sorted edges.
// Its successor generator is intentionally separate from candidates().
fn small_catalog_graph(count:usize)->Result<Graph,String>{
    let mut ids:Vec<String>=maker_library::get().modules.values().filter(|m|!m.terminal&&m.id!=crate::maker_compiler::meshes::RASTER)
        .map(|m|m.id.clone()).collect();
    ids.sort();
    let offset=setting("SCREENSHAVER_MAKER_TEST_SMALL_OFFSET",0,0,ids.len().saturating_sub(1));
    let mut g=Graph::blank();
    for id in ids.into_iter().skip(offset).take(count) {
        let n=g.nodes.len();g.add(&id,[(n%16) as f32*30.0,(n/16) as f32*30.0])?;
    }
    Ok(g)
}
fn exhaustive_oracle(base:&Graph,limit:usize)->Result<HashSet<Vec<Edge>>,String>{
    let output=base.nodes.iter().find(|n|n.definition().terminal).ok_or("Missing output")?.id;
    let mut root=base.clone();root.connections.clear();
    let mut seen=HashSet::new();
    let mut queue=VecDeque::from([root]);
    let mut queued=HashSet::from([Vec::<Edge>::new()]);
    while let Some(graph)=queue.pop_front(){
        let key=graph_edges(&graph);
        if !seen.insert(key){continue}
        if seen.len()>limit{return Err(format!("Small-catalog oracle exceeded {limit} states; reduce SCREENSHAVER_MAKER_TEST_SMALL_MODULES"))}
        if graph.connections.len()>=wire_limit(){continue}
        let mut reachable=HashSet::from([output]);
        let mut stack=vec![output];
        while let Some(to)=stack.pop(){
            for c in &graph.connections {if c.to==to && reachable.insert(c.from){stack.push(c.from)}}
        }
        for target in &graph.nodes {
            if !reachable.contains(&target.id){continue}
            for port in 0..target.legacy_input_count(){
                if graph.input_connection(target.id,port).is_some(){continue}
                for source in &graph.nodes {
                    if source.definition().terminal || source.id==target.id{continue}
                    for source_port in 0..source.legacy_output_count(){
                        if graph.check_connection(source.id,source_port,target.id,port).is_err(){continue}
                        let mut next=graph.clone();
                        if next.connect(source.id,source_port,target.id,port).is_ok(){
                            let key=graph_edges(&next);
                            if queued.insert(key){queue.push_back(next)}
                        }
                    }
                }
            }
        }
    }
    Ok(seen)
}
fn exhaustive_crosscheck(seed:u64)->Result<(),String>{
    let modules=setting("SCREENSHAVER_MAKER_TEST_SMALL_MODULES",4,1,12);
    let limit=setting("SCREENSHAVER_MAKER_TEST_SMALL_LIMIT",100_000,10,2_000_000);
    let base=small_catalog_graph(modules)?;
    let oracle=exhaustive_oracle(&base,limit)?;
    let mut explorer=Explorer::new(base,seed,true,true)?;
    let mut actual=HashSet::from([Vec::<Edge>::new()]);
    while let Some(key)=explorer.step()? {
        if !actual.insert(key){return Err("Small-catalog canonical traversal repeated a state".into())}
        if actual.len()>limit{return Err("Small-catalog canonical traversal exceeded state limit".into())}
    }
    let missing=oracle.difference(&actual).next().cloned();
    let extra=actual.difference(&oracle).next().cloned();
    println!("[MAKER CANONICAL EXHAUSTIVE] modules={} offset={} oracle_states={} canonical_states={} missing={} extra={} reference_checks={} mismatches={}",
        modules,setting("SCREENSHAVER_MAKER_TEST_SMALL_OFFSET",0,0,maker_library::get().modules.len()),oracle.len(),actual.len(),oracle.len()-oracle.intersection(&actual).count(),
        actual.len()-oracle.intersection(&actual).count(),explorer.reference_checks,explorer.reference_mismatches);
    if missing.is_some()||extra.is_some(){
        let path=diagnostic_file("exhaustive-mismatch",&serde_json::json!({"modules":modules,"missing_example":missing,"extra_example":extra,"oracle_states":oracle.len(),"canonical_states":actual.len()}))?;
        return Err(format!("Exhaustive completeness disagreement: {}",path.display()))
    }
    Ok(())
}

pub(super) fn run()->Result<(),String>{
    set_production_wire_limit(setting("SCREENSHAVER_MAKER_MAX_WIRES",5,3,25));
    if std::env::var("SCREENSHAVER_MAKER_TEST_EXHAUSTIVE").ok().as_deref()==Some("1") {return exhaustive_crosscheck(seed())}
    let budget=setting("SCREENSHAVER_MAKER_TEST_BUDGET",25_000,1,1_000_000);
    let runs=setting("SCREENSHAVER_MAKER_TEST_RUNS",5,1,100);
    let scale=setting("SCREENSHAVER_MAKER_TEST_SCALE",1,1,20);
    let limit=setting("SCREENSHAVER_MAKER_TEST_LIMIT_SECONDS",120,1,3600);
    let seed=seed();
    let verify=std::env::var("SCREENSHAVER_MAKER_TEST_VERIFY").ok().as_deref()==Some("1");
    let reference_enabled=std::env::var("SCREENSHAVER_MAKER_TEST_REFERENCE").ok().as_deref()==Some("1");
    let prefilter_enabled=std::env::var("SCREENSHAVER_MAKER_TEST_PREFILTER").ok().as_deref()!=Some("0");
    let base=catalog_graph(scale)?;
    let resume=std::env::var("SCREENSHAVER_MAKER_TEST_RESUME").ok().as_deref()==Some("1");
    let mut explorer=if resume {
        Explorer::restore(base.clone(),scale,seed,reference_enabled,prefilter_enabled)?
    } else {
        Explorer::new(base.clone(),seed,reference_enabled,prefilter_enabled)?
    };
    let mut independent=BTreeMap::<Vec<Edge>,Vec<Edge>>::new();
    if resume && verify {
        println!("[MAKER CANONICAL QUALIFICATION] WARNING: duplicate-history verifier covers only this process; traversal_digest covers the full resumed sequence");
    }
    println!("[MAKER CANONICAL LIMIT] max_wires={} (0 means unlimited)",wire_limit());
    println!("[MAKER CANONICAL TEST] catalog_nonterminal={} instances={} scale={} budget={} runs={} seed={} feasible_pairs={} verify={} reference={} prefilter={}",
        maker_library::get().modules.values().filter(|m|!m.terminal&&m.id!=crate::maker_compiler::meshes::RASTER).count(),base.nodes.len()-1,scale,budget,runs,seed,explorer.feasibility.feasible_pairs,verify,reference_enabled,prefilter_enabled);
    println!("[MAKER CANONICAL QUALIFICATION] resume={} initial_examined={} initial_digest={:016x} nodes={} reachability_path={}",resume,explorer.examined,explorer.traversal_digest,base.nodes.len(),"compact-local");
    for session in 1..=runs {
        if session>1 {explorer=Explorer::restore(base.clone(),scale,seed,reference_enabled,prefilter_enabled)?;}
        let tick=Instant::now();let mut attempts=0;let mut repeats=0;
        while attempts<budget && tick.elapsed()<Duration::from_secs(limit as u64){
            let Some(key)=explorer.step()? else {break};
            attempts+=1;
            if verify {
                let current_path=path_from_frames(&explorer.frames);
                if let Some(first_path)=independent.get(&key) {
                    repeats+=1;
                    let payload=serde_json::json!({
                        "reason":"duplicate state", "session":session,
                        "examined":explorer.examined,"seed":seed,
                        "sorted_edges":key,"first_path":first_path,
                        "second_path":current_path,
                        "reference_parent":compact_parent(&explorer.frames.last().unwrap().edges,explorer.output),
                        "rejected_parent":explorer.rejected_parent,
                        "reference_checks":explorer.reference_checks
                    });
                    let path=diagnostic_file("first-duplicate",&payload)?;
                    eprintln!("[MAKER CANONICAL DIAGNOSTIC] first duplicate: {}",path.display());
                    return Err(format!("Canonical uniqueness failure at state {}; diagnostic: {}",explorer.examined,path.display()));
                }
                independent.insert(key,current_path);
            }
        }
        let enumeration_s=tick.elapsed().as_secs_f64();
        let save_start=Instant::now();let checkpoint_bytes=explorer.checkpoint(scale)?;
        println!("[MAKER CANONICAL TEST] session={} attempted={} total_examined={} valid_cumulative={} rejected_parent={} prefiltered={} independent_repeats={} reference_checks={} reference_mismatches={} depth={} checkpoint_bytes={} enumeration_s={:.3} checkpoint_save_ms={:.2} rss_kib={} traversal_digest={:016x}",
            session,attempts,explorer.examined,explorer.valid,explorer.rejected_parent,explorer.prefiltered,repeats,explorer.reference_checks,explorer.reference_mismatches,explorer.frames.len(),checkpoint_bytes,enumeration_s,save_start.elapsed().as_secs_f64()*1000.0,discovery_rss_kib(),explorer.traversal_digest);
        if repeats>0{return Err(format!("Canonical uniqueness failure: {repeats} repeated states"))}
        if attempts==0 {println!("[MAKER CANONICAL TEST] exhausted");break}
    }
    println!("[MAKER CANONICAL TEST] completed; production discovery unchanged; verifier memory is excluded only when VERIFY=0");
    Ok(())
}

#[cfg(test)]
mod resource_port_baseline_tests {
    use super::*;
    // A CPU-only harness for repeatable before/after comparison, separate from
    // physical-GPU throughput. No checkpoint file or user settings required.
    #[test]
    #[ignore = "explicit full-catalog CPU enumeration benchmark"]
    fn resource_port_legacy_enumeration_baseline() {
        let _ = maker_library::initialize();
        set_production_wire_limit(5);
        let base = catalog_graph(1).unwrap();
        assert_eq!(base.nodes.len(), 790);
        for seed in [42u64,12345,934261] {
            let start = Instant::now();
            let mut explorer = Explorer::new(base.clone(), seed, false, true).unwrap();
            let index_time=start.elapsed();
            let tick=Instant::now();
            let mut seen=HashSet::new();
            while seen.len()<2000 {
                let edge=explorer.step().unwrap().expect("catalog exhausted");
                assert!(seen.insert(edge));
            }
            println!("PORT_BASELINE seed={seed} instances={} pairs={} states={} examined={} valid={} digest={:016x} index_ms={:.2} enumeration_ms={:.2}",
                base.nodes.len()-1, explorer.feasibility.feasible_pairs, seen.len(),
                explorer.examined,explorer.valid,explorer.traversal_digest,
                index_time.as_secs_f64()*1000.0,tick.elapsed().as_secs_f64()*1000.0);
        }
    }
}

#[cfg(test)]
mod batch9_tests{
    use super::*;
    fn fixture()->Graph{
        let _=maker_library::initialize();
        let mut g=Graph::blank();
        for id in ["screenshaver.color.procedural_sine_rgb",
            "screenshaver.dynamics.cymatic_resonance_mandala_2d",
            "screenshaver.coordinates.radial_vortex_warp",
            "screenshaver.coordinates.cross_axis_sine_warp",
            "screenshaver.compositing.masked_color_blend"]{g.add(id,[0.0;2]).unwrap();}
        g
    }
    fn make(base:Graph,seed:u64)->Explorer{
        let output=base.nodes[0].id;
        let index=maker_resource_discovery::build(&base,output,seed);
        Explorer::new_indexed(base,seed,false,true,2,index).unwrap()
    }
    #[test]
    fn batch9_scope_checkpoint_and_unique_complete_chains(){
        let base=fixture();let mut a=make(base.clone(),42);
        let mut seen=HashSet::new();let mut complete=0;
        for _ in 0..10{
            let Some(edges)=a.step().unwrap() else{break};
            assert!(seen.insert(edges.clone()));
            if maker_resource_discovery::complete_shape(&base,&edges,a.output){
                complete+=1;
                let g=materialize(&base,&edges).unwrap();
                assert!(crate::maker_compiler::resources::active(&g));
                graph_preflight(&g).unwrap();
            }
        }
        assert!(complete>0);
        let path=std::env::temp_dir().join(format!("screenshaver-resource-test-{}.json",std::process::id()));
        a.checkpoint_at(1,&path).unwrap();
        let index=maker_resource_discovery::build(&base,a.output,42);
        let mut b=Explorer::restore_at(base.clone(),1,42,false,true,2,&path,Some(index)).unwrap();
        let legacy=ConnectionFeasibility::build(&base,a.output,42);
        assert!(Explorer::restore_at(base.clone(),1,42,false,true,2,&path,Some(legacy)).is_err());
        std::fs::remove_file(path).unwrap();
        for _ in 0..200{
            let left=a.step().unwrap();assert_eq!(left,b.step().unwrap());
            let Some(edges)=left else{break};assert!(seen.insert(edges));
        }
        assert_eq!(a.traversal_digest,b.traversal_digest);
        assert_ne!(ProductionEnumeration::path(2,5,false).unwrap(),ProductionEnumeration::path(2,5,true).unwrap());
        assert!(ProductionEnumeration::path(2,5,false).unwrap().ends_with("discovery-canonical-v17-minwires-2-maxwires-5.json"));
    }
    #[test]
    fn resource_lanes_preserve_complete_canonical_set_and_resume(){
        let base=fixture();
        let mut legacy=make(base.clone(),42);
        let mut index=maker_resource_discovery::build(&base,legacy.output,42);
        prioritize_resource_index(&base,&mut index);
        let mut optimized=Explorer::new_indexed(base.clone(),42,false,true,2,index).unwrap();
        let schedule=ResourceSchedule::new(&mut optimized);
        let path=std::env::temp_dir().join(format!("screenshaver-resource-lanes-{}.json",std::process::id()));
        let mut production=ProductionEnumeration{explorer:optimized,path:path.clone(),random:None,resource:Some(schedule)};
        let mut expected=HashSet::new();
        while let Some(edges)=legacy.step().unwrap(){assert!(expected.insert(edges));assert!(expected.len()<100_000);}
        let mut actual=HashSet::new();
        for _ in 0..23 {
            match production.next_edges().unwrap(){
                EnumerationStep::Graph(edges)=>assert!(actual.insert(edges)),
                EnumerationStep::Yield=>{},
                EnumerationStep::Exhausted=>break,
            }
        }
        production.save().unwrap();
        let mut index=maker_resource_discovery::build(&base,legacy.output,42);
        prioritize_resource_index(&base,&mut index);
        let restored=Explorer::restore_at(base,1,42,false,true,2,&path,Some(index)).unwrap();
        let schedule=ResourceSchedule::restore(&restored,&path).unwrap();
        let mut resumed=ProductionEnumeration{explorer:restored,path:path.clone(),random:None,resource:Some(schedule)};
        loop {
            let step=production.next_edges().unwrap();
            assert_eq!(step,resumed.next_edges().unwrap());
            match step{
                EnumerationStep::Graph(edges)=>assert!(actual.insert(edges)),
                EnumerationStep::Yield=>{},
                EnumerationStep::Exhausted=>break,
            }
        }
        assert_eq!(actual,expected);
        assert_eq!(production.digest(),resumed.digest());
        assert_eq!(production.valid(),legacy.valid);
        assert_eq!(production.examined(),legacy.examined);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn batch9_production_cpu_pipeline(){
        let base=fixture();
        let mut search=ConnectionSearch::new(&base,100,2,5,1,true).unwrap();
        let mut explorer=make(search.base.as_ref().unwrap().clone(),42);
        let path=std::env::temp_dir().join(format!("screenshaver-resource-pipeline-test-{}.json",std::process::id()));
        let resource=Some(ResourceSchedule::new(&mut explorer));
        search.canonical=Some(ProductionEnumeration{explorer,path:path.clone(),random:None,resource});
        search.stage=DiscoveryStage::Enumerate;
        let mut jobs=Vec::new();
        for _ in 0..500{search.advance(base.revision,&mut jobs);if search.finished(){break}}
        assert!(search.finished());
        assert!(search.discovery_error.is_none(),"{:?}",search.discovery_error);
        assert!(search.resource_complete>0&&search.generated>0);
        assert!(search.generated<=MAX_CONNECTION_GPU_JOBS);
        let mut seen=HashSet::new();
        for job in &search.selected_jobs{
            assert!(job.connection_candidate);
            assert!(seen.insert(connection_key(&job.graph)));
            assert!(maker_resource_discovery::meaningful_graph(&job.graph));
            candidate_admission(&job.graph).unwrap();
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    #[ignore="full-catalog resource discovery benchmark"]
    fn batch9_resource_catalog_benchmark(){
        let _=maker_library::initialize();
        set_production_wire_limit(5);
        let base=catalog_graph(1).unwrap();
        for seed in [42,12345,934261]{
            let start=Instant::now();let mut explorer=make(base.clone(),seed);
            let index_ms=start.elapsed().as_secs_f64()*1000.0;
            let start=Instant::now();let mut complete=0;let mut admitted=0;
            let mut seen=HashSet::new();let mut qualified=0;let mut captures=(usize::MAX,0usize);let mut max_bytes=0;
            let mut max_checked=200;
            for _ in 0..2000{
                let Some(edges)=explorer.step().unwrap() else{break};
                assert!(seen.insert(edges.clone()));
                if !maker_resource_discovery::complete_shape(&base,&edges,explorer.output){continue}
                complete+=1;
                if max_checked==0{continue}max_checked-=1;
                let g=materialize(&base,&edges).unwrap();
                if graph_preflight(&g).is_ok(){qualified+=1;}
                if candidate_admission(&g).is_ok(){
                    admitted+=1;
                    let (n,bytes)=crate::maker_compiler::resources::discovery_plan_info(&g,192,108).unwrap();
                    assert!((1..=4).contains(&n));
                    captures.0=captures.0.min(n);captures.1=captures.1.max(n);max_bytes=max_bytes.max(bytes);
                }
            }
            println!("BATCH9_RESOURCE seed={seed} pairs={} states={} complete={complete} checked={} planned={qualified} admitted={admitted} captures={}..{} max_bytes={max_bytes} digest={:016x} index_ms={index_ms:.2} sample_ms={:.2}",explorer.feasibility.feasible_pairs,seen.len(),200-max_checked,captures.0,captures.1,explorer.traversal_digest,start.elapsed().as_secs_f64()*1000.0);
            assert!(complete>0&&admitted>0);
        }
    }

    #[test]
    #[ignore="OpenGL context required for actual resource candidate thumbnails"]
    fn batch9_native_resource_candidate_thumbnails(){
        let base=fixture();let mut x=make(base.clone(),42);
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Buffer Discovery test",16,16).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let mut preview=crate::maker_preview::Preview::new().unwrap();
        let mut rendered=0;
        for _ in 0..300{
            let Some(edges)=x.step().unwrap() else{break};
            if !maker_resource_discovery::complete_shape(&base,&edges,x.output){continue}
            let g=materialize(&base,&edges).unwrap();
            if candidate_admission(&g).is_err(){continue}
            let (passes,bytes)=crate::maker_compiler::resources::discovery_plan_info(&g,192,108).unwrap();
            if rendered==2 && passes<3{continue}
            let source=crate::maker_compiler::fragment_source(&g).unwrap();
            crate::maker::candidate_complexity_gate(&source).unwrap();
            let reopened=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&g)).unwrap();
            assert_eq!(connection_key(&g),connection_key(&reopened));
            let frame=preview.candidate_thumbnail_with_source(&reopened,&source).unwrap().unwrap();
            assert_eq!(frame.len(),192*108*4);
            let first=&frame[..3];
            if frame.chunks_exact(4).filter(|p|&p[..3]!=first).count()<100{continue}
            assert!(passes>=2);
            println!("BATCH9_RESOURCE_GL candidate={} wires={} captures={} auxiliary_bytes={} nonuniform",rendered+1,edges.len(),passes,bytes);
            rendered+=1;
            if let Ok(dir)=std::env::var("SCREENSHAVER_BATCH9_EXAMPLES"){
                let path=std::path::Path::new(&dir);std::fs::create_dir_all(path).unwrap();
                let mut example=g.clone();
                let reachable=example.output_reachable_ids();example.nodes.retain(|n|reachable.contains(&n.id));
                let mut levels=std::collections::BTreeMap::from([(x.output,0usize)]);
                for _ in 0..example.nodes.len(){for c in &example.connections{
                    if let Some(&level)=levels.get(&c.to){let l=levels.entry(c.from).or_default();*l=(*l).max(level+1);}
                }}
                let max=*levels.values().max().unwrap();
                let mut rows=std::collections::BTreeMap::<usize,usize>::new();
                for n in &mut example.nodes{
                    let level=levels[&n.id];let row=rows.entry(level).or_default();
                    n.pos=[(max-level) as f32*320.0,*row as f32*320.0];*row+=1;
                }
                let file=path.join(format!("Discovered_Buffer_Candidate_{rendered}.smprj"));
                maker_save_project(&example,&file).unwrap();
                let saved=maker_load_project(&file).unwrap();saved.validate_renderable().unwrap();
                assert_eq!(connection_key(&saved),connection_key(&example));
                std::fs::write(path.join(format!("Discovered_Buffer_Candidate_{rendered}.glsl")),crate::maker_compiler::fragment_source_for_file_export(&saved,"",crate::maker_compiler::ExportFormat::Native).unwrap()).unwrap();
            }
            if rendered==3{break}
        }
        preview.destroy();assert_eq!(rendered,3);
    }
}

#[cfg(test)]
mod current_resource_tests{
    use super::*;
    #[test]
    fn expanded_current_resources_canonical_reaches_every_fixture(){
        for (name,graph) in maker_expanded_discovery::fixtures(){
            let expected=connection_key(&graph);let out=graph.nodes[0].id;
            let mut base=graph; base.connections.clear();
            let index=maker_expanded_discovery::build(&base,out,42);
            let mut explorer=Explorer::new_indexed(base.clone(),42,false,true,expected.len(),index).unwrap();
            // Only the requested wire depth; canonical traversal emits every
            // distinct rooted graph of this size exactly once.
            explorer.max_depth=expected.len();
            let mut found=false;let mut seen=HashSet::new();
            while let Some(edges)=explorer.step().unwrap(){
                assert!(seen.insert(edges.clone()),"{name}: duplicate");
                assert!(seen.len()<100_000,"{name}: unexpectedly large fixture search");
                if edges==expected {
                    assert!(maker_expanded_discovery::complete_shape(&base,&edges,out),"{name}");
                    found=true;break
                }
            }
            assert!(found,"{name}: canonical traversal missed {expected:?}");
        }
    }

    #[test]
    fn geometry_retrofit_batch2_discovery_retains_reserved_resources(){
        use crate::maker_compiler::{meshes,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let wave=g.add(meshes::WAVE,[0.;2]).unwrap();
        let raster=g.add(meshes::RASTER,[0.;2]).unwrap();
        let normal=g.add(resources::GRID_ID,[0.;2]).unwrap();
        let ras=resources::port_id(g.node(raster).unwrap().definition(),Direction::Input,"indexed_mesh3d").unwrap().slot;
        let hn=resources::port_id(g.node(normal).unwrap().definition(),Direction::Input,"height_buffer").unwrap().slot;
        let height=(wave,5,normal,hn);let mesh=(wave,6,raster,ras);
        let conventional=ConnectionFeasibility::build(&g,out,12);
        assert!(!conventional.edges.iter().any(|e|e.key==height||e.key==mesh));
        let buffers=maker_resource_discovery::build(&g,out,12);
        assert!(buffers.edges.iter().any(|e|e.key==height));
        assert!(!buffers.edges.iter().any(|e|e.key==mesh));
        let all=maker_expanded_discovery::build(&g,out,12);
        assert!(all.edges.iter().any(|e|e.key==height));
        assert!(all.edges.iter().any(|e|e.key==mesh));
    }

    #[test]
    fn expanded_scope_checkpoint_and_cpu_pipeline(){
        let mut base=maker_expanded_discovery::fixtures().into_iter().find(|(n,_)|*n=="mesh").unwrap().1;
        base.connections.clear();
        let out=base.nodes[0].id;
        let index=maker_expanded_discovery::build(&base,out,42);
        let mut a=Explorer::new_indexed(base.clone(),42,false,true,2,index).unwrap();
        assert!(a.step().unwrap().is_some());
        let path=std::env::temp_dir().join(format!("screenshaver-current-resources-checkpoint-{}.json",std::process::id()));
        a.checkpoint_at(1,&path).unwrap();
        let index=maker_expanded_discovery::build(&base,out,42);
        let mut b=Explorer::restore_at(base.clone(),1,42,false,true,2,&path,Some(index)).unwrap();
        assert!(Explorer::restore_at(base.clone(),1,42,false,true,2,&path,Some(maker_resource_discovery::build(&base,out,42))).is_err());
        std::fs::remove_file(&path).unwrap();
        for _ in 0..50{
            let left=a.step().unwrap();assert_eq!(left,b.step().unwrap());
            if left.is_none(){break}
        }
        assert_eq!(a.traversal_digest,b.traversal_digest);
        let current=ProductionEnumeration::path(2,5,DiscoveryScope::CurrentResources).unwrap();
        assert_ne!(current,ProductionEnumeration::path(2,5,true).unwrap());
        assert_ne!(current,ProductionEnumeration::path(2,5,false).unwrap());

        let mut search=ConnectionSearch::new(&base,100,2,5,1,DiscoveryScope::CurrentResources).unwrap();
        let snapshot=search.base.as_ref().unwrap().clone();
        assert!(snapshot.nodes.iter().any(|n|n.module_id==crate::maker_compiler::meshes::RASTER));
        let index=maker_expanded_discovery::build(&snapshot,out,42);
        let mut explorer=Explorer::new_indexed(snapshot,42,false,true,2,index).unwrap();
        let resource=Some(ResourceSchedule::new(&mut explorer));
        search.canonical=Some(ProductionEnumeration{explorer,path:path.clone(),random:None,resource});
        search.stage=DiscoveryStage::Enumerate;
        let mut jobs=Vec::new();
        for _ in 0..500{search.advance(base.revision,&mut jobs);if search.finished(){break}}
        assert!(search.finished());
        assert!(search.discovery_error.is_none(),"{:?}",search.discovery_error);
        assert!(search.resource_complete>0&&search.generated>0);
        assert!(search.selected_jobs.iter().any(|job|crate::maker_compiler::meshes::active(&job.graph)));
        for job in &search.selected_jobs{candidate_admission(&job.graph).unwrap();}
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    #[ignore="actual OpenGL thumbnails for all current-frame resource families"]
    fn expanded_native_current_resource_thumbnails(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Current resource Discovery test",16,16).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let mut preview=crate::maker_preview::Preview::new().unwrap();
        for (name,graph) in maker_expanded_discovery::fixtures(){
            let expected=connection_key(&graph);let out=graph.nodes[0].id;
            let mut base=graph.clone();base.connections.clear();
            let index=maker_expanded_discovery::build(&base,out,42);
            let mut explorer=Explorer::new_indexed(base.clone(),42,false,true,expected.len(),index).unwrap();
            explorer.max_depth=expected.len();
            let found=loop{match explorer.step().unwrap(){Some(edges) if edges==expected=>break edges,Some(_)=>{},None=>panic!("{name}: not enumerated")}};
            let candidate=materialize(&base,&found).unwrap();
            candidate_admission(&candidate).unwrap_or_else(|e|panic!("{name}: {e}"));
            let source=crate::maker_compiler::fragment_source(&candidate).unwrap();
            let pixels=preview.candidate_thumbnail_with_source(&candidate,&source).unwrap().unwrap();
            assert_eq!(pixels.len(),192*108*4);
            let first=&pixels[..3];
            let changed=pixels.chunks_exact(4).filter(|p|(0..3).any(|k|(i16::from(p[k])-i16::from(first[k])).abs()>7)).count();
            assert!(changed>=100,"{name}: visually uniform thumbnail");
            println!("CURRENT_RESOURCE_THUMBNAIL {name} pixels_changed={changed}");
            assert!(graph_has_current_discovery_resource(&candidate),"{name}: resource detection");
            let optimized=preview.resource_candidate_thumbnail_with_source(&candidate,&source).unwrap();
            if let Some(pixels)=&optimized{assert!(candidate_thumbnail_usable(pixels,192,108));}
            println!("CURRENT_RESOURCE_QUALITY {name} usable={}",optimized.is_some());
            if let Some(dir)=std::env::var_os("MAKER_CURRENT_DISCOVERY_EXPORTS"){
                let dir=std::path::PathBuf::from(dir);std::fs::create_dir_all(&dir).unwrap();
                let mut example=candidate.clone();
                let mut levels=BTreeMap::from([(out,0usize)]);
                for _ in 0..example.nodes.len(){for c in &example.connections{
                    if let Some(&level)=levels.get(&c.to){let l=levels.entry(c.from).or_default();*l=(*l).max(level+1);}
                }}
                let max=*levels.values().max().unwrap();let mut rows=BTreeMap::<usize,usize>::new();
                for n in &mut example.nodes{let level=levels[&n.id];let row=rows.entry(level).or_default();n.pos=[(max-level) as f32*320.0,*row as f32*320.0];*row+=1;}
                let file=dir.join(format!("{name}.smprj"));
                maker_save_project(&example,&file).unwrap();
                let saved=maker_load_project(&file).unwrap();assert_eq!(connection_key(&saved),connection_key(&candidate));
                std::fs::write(dir.join(format!("{name}.glsl")),crate::maker_compiler::fragment_source_for_file_export(&saved,"",crate::maker_compiler::ExportFormat::Native).unwrap()).unwrap();
            }
        }
        preview.destroy();
    }
    // Representative diagnostic for the reported 209-module, 6–8-wire
    // workload. The original random node list was not available, so the
    // inventories here are deterministic samples, not the user's exact graph.
    #[test]
    #[ignore="representative 209-module current-resource CPU search at 6–8 wires"]
    fn expanded_current_209_module_yield_diagnostic(){
        let _=maker_library::initialize();
        let old_limit=wire_limit();
        struct RestoreLimit(usize);
        impl Drop for RestoreLimit{
            fn drop(&mut self){set_production_wire_limit(self.0);}
        }
        let _restore=RestoreLimit(old_limit);
        set_production_wire_limit(8);
        let mut ids:Vec<String>=maker_library::get().modules.values()
            .filter(|m|!m.terminal&&!m.category.eq_ignore_ascii_case("Test"))
            .map(|m|m.id.clone()).collect();
        ids.sort();
        for (seed,min_wires) in [(42u64,6usize),(12345,6),(42,4),(12345,4)]{
            let mut ranked:Vec<_>=ids.iter().enumerate().collect();
            ranked.sort_by_key(|(i,_)|mix(seed^(*i as u64)));
            let mut graph=Graph::blank();
            for (_,id) in ranked.into_iter().take(209){
                graph.add(id,[0.;2]).unwrap();
            }
            assert_eq!(graph.nodes.len(),210);
            let out=graph.nodes[0].id;
            let path=std::env::temp_dir().join(format!("screenshaver-yield-diagnostic-{}-{seed}-{min_wires}.json",std::process::id()));
            let mut search=ConnectionSearch::new(&graph,10_000,min_wires,8,1,DiscoveryScope::CurrentResources).unwrap();
            let base=search.base.as_ref().unwrap().clone();
            let mut index=maker_expanded_discovery::build(&base,out,seed);
            let pairs=index.feasible_pairs;
            prioritize_resource_index(&base,&mut index);
            let mut explorer=Explorer::new_indexed(base,seed,false,true,min_wires,index).unwrap();
            let resource=Some(ResourceSchedule::new(&mut explorer));
            search.canonical=Some(ProductionEnumeration{explorer,path:path.clone(),random:None,resource});
            search.stage=DiscoveryStage::Enumerate;
            let start=Instant::now();
            let mut external_jobs=Vec::new();
            while !search.finished(){
                search.advance(graph.revision,&mut external_jobs);
                assert!(start.elapsed()<Duration::from_secs(180),"representative CPU batch exceeded diagnostic runtime");
            }
            assert!(search.discovery_error.is_none(),"{:?}",search.discovery_error);
            assert!(search.selected_jobs.iter().all(|job|(min_wires..=8).contains(&job.graph.connections.len())));
            let selected_roots:HashSet<_>=search.selected_jobs.iter().filter_map(|job|job.graph.connections.iter().find(|c|c.to==out).and_then(|c|job.graph.node(c.from).map(|n|(n.module_id.clone(),c.from_port)))).collect();
            println!("CURRENT_YIELD_DIAGNOSTIC seed={seed} min={min_wires} pairs={pairs} states={} complete={} raw_seen={} incomplete={} deferred={} selected={} roots={} yields={} elapsed={:.3}s",
                search.examined,search.resource_complete,search.raw_seen,search.incomplete,search.deferred_complexity,search.generated,selected_roots.len(),search.resource_yields,start.elapsed().as_secs_f64());
            assert!(path.exists());
            // Treat an entirely rejected thumbnail batch as a legitimate
            // possibility; check that the production guard bounds retries.
            let mut guard=search.yield_guard;
            assert!(!guard.completed_batch(0,0));
            assert!(!guard.completed_batch(0,0));
            assert!(guard.completed_batch(0,0));
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    #[ignore="full catalog current-resource index and bounded enumeration benchmark"]
    fn expanded_current_catalog_benchmark(){
        let _=maker_library::initialize();let mut base=catalog_graph(1).unwrap();
        // Conventional catalog benchmark deliberately omits manual-only
        // mesh rasterizer; include it for this new scope.
        if !base.nodes.iter().any(|n|n.module_id==crate::maker_compiler::meshes::RASTER){
            base.add(crate::maker_compiler::meshes::RASTER,[0.;2]).unwrap();
        }
        let out=base.nodes[0].id;
        for seed in [42,12345,934261]{
            let start=Instant::now();let index=maker_expanded_discovery::build(&base,out,seed);
            let pairs=index.feasible_pairs;let index_ms=start.elapsed().as_secs_f64()*1000.;
            let mut e=Explorer::new_indexed(base.clone(),seed,false,true,2,index).unwrap();
            let mut seen=HashSet::new();let mut checked=0;let mut admitted=0;
            let mut families=BTreeMap::<String,usize>::new();let start=Instant::now();
            for _ in 0..2000{
                let old=e.valid;let Some(edges)=e.step().unwrap()else{break};
                assert!(seen.insert(edges.clone()));
                if e.valid==old||checked>=200{continue}checked+=1;
                let graph=materialize(&base,&edges).unwrap();
                if candidate_admission(&graph).is_err(){continue}admitted+=1;
                for c in &graph.connections{
                    if let Some(p)=crate::maker_compiler::resources::port_at(graph.node(c.to).unwrap().definition(),crate::maker_compiler::resources::Direction::Input,c.to_port){
                        *families.entry(p.declaration.contract.type_identifier().into()).or_default()+=1;
                    }
                }
            }
            println!("CURRENT_RESOURCE_BENCH seed={seed} pairs={pairs} states={} complete={} checked={checked} admitted={admitted} families={families:?} digest={:016x} index_ms={index_ms:.2} sample_ms={:.2}",seen.len(),e.valid,e.traversal_digest,start.elapsed().as_secs_f64()*1000.);
            assert!(admitted>0);
        }
    }
}
