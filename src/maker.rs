//! Standalone Maker: isolated SDL2/OpenGL runtime, no Screenshaver services.
use sdl2::video::GLProfile;
use std::time::{Duration,Instant};
use std::sync::mpsc::{self, SyncSender, Receiver, TryRecvError};
use crate::maker_graph::Graph;
use crate::maker_ui::CandidateJob;
#[path = "maker_mp4.rs"]
pub(crate) mod mp4;
#[path = "maker_optimizer.rs"]
pub(crate) mod optimizer;

// The worker owns an independent hidden SDL2 window and OpenGL context.
// No GL object or SDL window is shared between threads.
enum WorkerRequest {
    Candidate { epoch:u64, job:CandidateJob },
    Motion { epoch:u64, index:usize, graph:Graph },
    Optimization { epoch:u64, id:u64, graph:Graph, settings:optimizer::BenchmarkSettings },
}
enum WorkerReply {
    Candidate { epoch:u64, job:CandidateJob, result:Result<Option<Vec<u8>>,WorkerError> },
    Motion { epoch:u64, index:usize, result:Result<f32,String> },
    Optimization { epoch:u64, id:u64, result:Result<serde_json::Value,String> },
    Failed(String),
    Interrupted { request:WorkerRequest, error:String },
}
enum WorkerError { Glsl(String), Render(String) }

// Linux worker containment: hard virtual-address-space cap and parent-death
// SIGKILL.  These syscalls are deliberately local to Maker's child process.
#[cfg(target_os="linux")]
mod worker_limits {
    use std::os::raw::{c_int,c_ulong};
    const PR_SET_PDEATHSIG:c_int=1;
    const SIGKILL:c_int=9;
    const RLIMIT_AS:c_int=9;
    #[repr(C)] struct RLimit {cur:u64,max:u64}
    unsafe extern "C" {
        fn prctl(option:c_int, ...) -> c_int;
        fn getppid()->c_int;
        fn setrlimit(resource:c_int,rlim:*const RLimit)->c_int;
        fn kill(pid:c_int,sig:c_int)->c_int;
    }
    pub fn child_setup()->Result<(),String>{
        let parent=unsafe{getppid()};
        if parent<=1{return Err("Maker parent already exited".into())}
        if unsafe{prctl(PR_SET_PDEATHSIG,SIGKILL as c_ulong,0usize,0usize,0usize)}!=0 {
            return Err(format!("PR_SET_PDEATHSIG: {}",std::io::Error::last_os_error()))
        }
        if unsafe{getppid()}!=parent{return Err("Maker parent exited during worker startup".into())}
        // 4 GiB address-space limit.  If the driver needs more, the worker
        // fails independently rather than exhausting the entire machine.
        let limit=RLimit{cur:4*1024*1024*1024,max:4*1024*1024*1024};
        if unsafe{setrlimit(RLIMIT_AS,&limit)}!=0 {
            return Err(format!("RLIMIT_AS: {}",std::io::Error::last_os_error()))
        }
        Ok(())
    }
    pub fn terminate(pid:u32){if pid>1{unsafe{kill(pid as c_int,SIGKILL);}}}
}
#[cfg(not(target_os="linux"))]
mod worker_limits {
    pub fn child_setup()->Result<(),String>{Err("Candidate worker containment requires Linux".into())}
    pub fn terminate(_pid:u32){}
}

// A worker PID is published only while its Child handle remains owned by the
// IPC thread.  The UI's Drop guard kills it even when GPU compilation blocks.
struct WorkerProcessGuard {
    pid:std::sync::Arc<std::sync::atomic::AtomicU32>,
    stopped:std::sync::Arc<std::sync::atomic::AtomicBool>,
}
struct OptimizationFlight {
    epoch:u64,
    id:u64,
    rx:Receiver<WorkerReply>,
    _guard:WorkerProcessGuard,
}
impl Drop for WorkerProcessGuard {
    fn drop(&mut self){
        use std::sync::atomic::Ordering;
        self.stopped.store(true,Ordering::SeqCst);
        let pid=self.pid.swap(0,Ordering::SeqCst);
        worker_limits::terminate(pid);
    }
}

// A dedicated OS process owns SDL2 and OpenGL. The bridge thread handles only
// pipes; it never initializes SDL2 or touches GL objects.
pub(crate) fn graph_to_wire(graph:&Graph)->serde_json::Value {
    let nodes:Vec<serde_json::Value>=graph.nodes.iter().map(|n|{
        let mut obj=n.extra.clone();
        obj.insert("id".into(),serde_json::json!(n.id));
        obj.insert("module_id".into(),serde_json::json!(n.module_id));
        obj.insert("module_name".into(),serde_json::json!(if n.unresolved(){n.display_name()}else{n.definition().name.as_str()}));
        obj.insert("pos".into(),serde_json::json!(n.pos));
        obj.insert("expanded".into(),serde_json::json!(n.expanded));
        obj.insert("parameters".into(),serde_json::json!(n.parameters));
        // Saved port descriptors are used only if the definition disappears.
        if !n.unresolved(){
            obj.insert("saved_inputs".into(),serde_json::json!(n.saved_inputs.iter().map(port_to_wire).collect::<Vec<_>>()));
            obj.insert("saved_outputs".into(),serde_json::json!(n.saved_outputs.iter().map(port_to_wire).collect::<Vec<_>>()));
        }else{
            obj.entry("saved_inputs").or_insert_with(||serde_json::json!(n.saved_inputs.iter().map(port_to_wire).collect::<Vec<_>>()));
            obj.entry("saved_outputs").or_insert_with(||serde_json::json!(n.saved_outputs.iter().map(port_to_wire).collect::<Vec<_>>()));
        }
        serde_json::Value::Object(obj)
    }).collect();
    let mut wire = serde_json::json!({"nodes":nodes,"connections":graph.connections.iter().map(|c|serde_json::json!({
        "from":c.from,"from_port":c.from_port,"to":c.to,"to_port":c.to_port
    })).collect::<Vec<_>>(),"revision":graph.revision});
    if !graph.unresolved_connections.is_empty() {
        wire["unresolved_connections"] = serde_json::json!(graph.unresolved_connections);
    }
    wire
}
/// Project-only metadata. Worker graph identity and discovery serialization
/// remain exactly as in Batch 4.
pub(crate) fn project_edit_snapshot(graph:&Graph)->serde_json::Value{
    let mut wire=graph_to_wire(graph);
    if let Some(plan)=graph.optimization_plan.as_ref(){
        wire["accepted_optimization"]=serde_json::json!(plan);
    }
    wire
}
// Project files keep numeric endpoints for version-1 readers. Worker requests
// use the same-catalog numeric representation and do not run project migration.
pub(crate) fn project_graph_to_wire(graph: &Graph) -> serde_json::Value {
    let mut wire = project_edit_snapshot(graph);
    if let Some(connections) = wire["connections"].as_array_mut() {
        for (record, connection) in connections.iter_mut().zip(&graph.connections) {
            if let Some(source) = graph.node(connection.from) {
                if let Some(port) = source.output_port(connection.from_port) {
                    record["from_port_id"] = serde_json::json!(port.id);
                    if matches!(port.ty.as_str(),crate::maker_compiler::resources::PORT_TYPE|crate::maker_compiler::materials::PORT_TYPE|crate::maker_compiler::curves::PORT_TYPE|crate::maker_compiler::curves3d::PORT_TYPE|crate::maker_compiler::particles2d::PORT_TYPE|crate::maker_compiler::particles3d::PORT_TYPE|crate::maker_compiler::volumes::PORT_TYPE|crate::maker_compiler::meshes::PORT_TYPE) {
                        record["from_resource_type"]=serde_json::json!(port.ty);
                    }
                }
                if let Some((scalar, _)) = source.callable_spec() {
                    let outputs = &source.definition().outputs;
                    if source.callable_output_index() == Some(connection.from_port) {
                        record["from_callable_output_id"] = serde_json::json!(outputs[scalar].id);
                    }
                }
            }
            if let Some(port) = graph.node(connection.to).and_then(|node| node.input_port(connection.to_port)) {
                record["to_port_id"] = serde_json::json!(port.id);
                if matches!(port.ty.as_str(),crate::maker_compiler::resources::PORT_TYPE|crate::maker_compiler::materials::PORT_TYPE|crate::maker_compiler::curves::PORT_TYPE|crate::maker_compiler::curves3d::PORT_TYPE|crate::maker_compiler::particles2d::PORT_TYPE|crate::maker_compiler::particles3d::PORT_TYPE|crate::maker_compiler::volumes::PORT_TYPE|crate::maker_compiler::meshes::PORT_TYPE) {
                    record["to_resource_type"]=serde_json::json!(port.ty);
                }
            }
        }
    }
    wire
}

fn unique_port_index(ports: &[crate::maker_module::Port], id: &str) -> Option<usize> {
    let mut matches = ports.iter().enumerate().filter(|(_, port)| port.id == id);
    let (index, _) = matches.next()?;
    matches.next().is_none().then_some(index)
}

// A saved snapshot describes ordinary ports only. The generated callable was
// historically appended after them, and it always sampled the first scalar.
fn project_port_index(
    record: &mut serde_json::Value,
    saved_node: &serde_json::Value,
    output: bool,
    target_type: Option<&str>,
) -> Option<usize> {
    use crate::maker_graph::Node;
    let (index_key, id_key, snapshot_key) = if output {
        ("from_port", "from_port_id", "saved_outputs")
    } else {
        ("to_port", "to_port_id", "saved_inputs")
    };
    let index = usize::try_from(record[index_key].as_u64()?).ok()?;
    let explicit_id = record.get(id_key).map(|id| id.as_str().map(str::to_owned));
    let explicit_id = match explicit_id {
        Some(id) => Some(id?),
        None => None,
    };
    let module = crate::maker_library::get().module(saved_node["module_id"].as_str()?);
    let Some(module) = module else { return explicit_id.is_none().then_some(index) };
    // Resource endpoints require an explicit stable ID AND resource type.
    // Numeric-only legacy projects can never be reinterpreted as resources.
    use crate::maker_compiler::resources::{self,Direction};
    let resource_key=if output {"from_resource_type"}else{"to_resource_type"};
    if let Some(kind)=record.get(resource_key) {
        let port=resources::port_id(module,if output{Direction::Output}else{Direction::Input},explicit_id.as_deref()?)?;
        return (kind.as_str()==Some(port.declaration.contract.type_identifier())).then_some(port.slot);
    }
    let live = if output { &module.outputs } else { &module.inputs };
    let callable = if output { Node::module_callable_spec(module) } else { None };
    let callable_index = if output { Node::module_callable_output_index(module) } else { None };
    let snapshot = match saved_node.get(snapshot_key) {
        Some(value) => Some(value.as_array()?.iter().map(port_from_wire).collect::<Option<Vec<_>>>()?),
        None => None,
    };
    let saved = snapshot.as_deref();
    let mut expected_type = None;
    let generated = if let Some(id) = explicit_id.as_deref() {
        output && id == "callable_field" && record.get("from_callable_output_id").is_some()
    } else if let Some(ports) = saved {
        // The second condition recognizes manually repaired version-1 files
        // that already carry the live callable index and an older snapshot.
        output && index >= ports.len() && (
            index == ports.len()
            || callable.is_some_and(|(_, ty)| callable_index == Some(index) && target_type == Some(ty))
        )
    } else {
        false
    };
    if generated {
        record[id_key] = serde_json::json!("callable_field");
        let saved_inputs = saved_node["saved_inputs"].as_array()
            .map(|ports| ports.iter().map(port_from_wire).collect::<Option<Vec<_>>>());
        let saved_spec = match (saved_inputs, saved) {
            (Some(Some(inputs)), Some(outputs)) => {
                Some(Node::ports_callable_spec(&inputs, outputs, module.terminal)?)
            }
            (Some(None), _) => return None,
            _ => None,
        };
        let backing_id = match record.get("from_callable_output_id") {
            Some(value) => Some(value.as_str()?.to_owned()),
            None => {
                let ports = saved?;
                let (scalar, _) = saved_spec?;
                Some(ports[scalar].id.clone())
            }
        };
        let backing_id = backing_id?;
        record["from_callable_output_id"] = serde_json::json!(backing_id);
        let (scalar, ty) = callable?;
        return (unique_port_index(live, &backing_id) == Some(scalar)
            && saved_spec.map_or(true, |(saved_scalar, saved_type)| {
                saved_type == ty && saved.and_then(|ports| unique_port_index(ports, &backing_id)) == Some(saved_scalar)
            })
            && target_type.map_or(true, |target| target == ty))
            .then_some(callable_index?);
    }
    let id = if let Some(id) = explicit_id {
        if let Some(ports) = saved {
            let saved_index = unique_port_index(ports, &id)?;
            expected_type = Some(ports[saved_index].ty.as_str());
        }
        id
    } else if let Some(ports) = saved {
        let port = ports.get(index)?;
        record[id_key] = serde_json::json!(port.id);
        unique_port_index(ports, &port.id)?;
        expected_type = Some(port.ty.as_str());
        port.id.clone()
    } else {
        if let Some(port) = live.get(index) {
            // A reserved resource descriptor still requires explicit resource metadata.
            if output && crate::maker_module::reserved_resource_slot(&module.id,&port.id,&port.ty)==Some(index){return None}
            record[id_key] = serde_json::json!(port.id);
            return Some(index);
        }
        return (callable_index == Some(index)).then_some(index);
    };
    let resolved = unique_port_index(live, &id)?;
    if output && crate::maker_module::reserved_resource_slot(&module.id,&live[resolved].id,&live[resolved].ty)==Some(resolved){return None}
    (expected_type.map_or(true, |ty| live[resolved].ty == ty)).then_some(resolved)
}

pub(crate) fn project_graph_from_wire(wire: &serde_json::Value) -> Result<Graph, String> {
    use std::collections::{HashMap, HashSet};
    use crate::manage_localization::runtime_text_or_factory_english;
    let nodes = wire["nodes"].as_array().ok_or_else(|| runtime_text_or_factory_english("maker.graph.nodes_missing"))?;
    let connections = wire["connections"].as_array().ok_or_else(|| runtime_text_or_factory_english("maker.graph.connections_missing"))?;
    let nodes_by_id: HashMap<_, _> = nodes.iter().filter_map(|node| Some((node["id"].as_u64()?, node))).collect();
    let mut destinations = HashSet::new();
    let mut active = Vec::new();
    let mut deferred = wire["unresolved_connections"].as_array().cloned().unwrap_or_default();
    for connection in connections {
        let Some(from) = connection["from"].as_u64().and_then(|id| nodes_by_id.get(&id)) else {
            return Err(runtime_text_or_factory_english("maker.graph.source_missing"));
        };
        let Some(to) = connection["to"].as_u64().and_then(|id| nodes_by_id.get(&id)) else {
            return Err(runtime_text_or_factory_english("maker.graph.destination_missing"));
        };
        let mut record = connection.clone();
        let target_index = project_port_index(&mut record, to, false, None);
        let target_type = target_index.and_then(|index| {
            let module = crate::maker_library::get().module(to["module_id"].as_str()?)?;
            crate::maker_graph::Node::module_input_type(module,index)
        });
        let source_index = project_port_index(&mut record, from, true, target_type);
        let source_type = source_index.and_then(|index| {
            let module = crate::maker_library::get().module(from["module_id"].as_str()?)?;
            crate::maker_graph::Node::module_output_type(module,index)
        });
        if let (Some(source_index), Some(target_index)) = (source_index, target_index) {
            let alternatives = crate::maker_library::get().module(to["module_id"].as_str().unwrap_or(""))
                .map_or([None;6],|module| crate::maker_compiler::resources::alternative_inputs(module,target_index));
            if !matches!((source_type, target_type), (Some(source), Some(target)) if source != target)
                && !alternatives.into_iter().flatten().any(|slot|destinations.contains(&(connection["to"].as_u64(),slot)))
                && destinations.insert((connection["to"].as_u64(), target_index))
            {
                record["from_port"] = serde_json::json!(source_index);
                record["to_port"] = serde_json::json!(target_index);
                active.push(record);
                continue;
            }
        }
        deferred.push(record);
    }
    let mut migrated = wire.clone();
    migrated["connections"] = serde_json::json!(active);
    migrated["unresolved_connections"] = serde_json::json!(deferred);
    let mut graph=graph_from_wire(&migrated)?;
    if let Some(value)=wire.get("accepted_optimization"){
        match optimizer::decode_plan(value){
            Ok(plan)=>graph.optimization_plan=Some(plan),
            Err(error)=>operational_log(format_args!("[MAKER OPTIMIZE] Ignoring unsupported stored optimization: {error}")),
        }
    }
    Ok(graph)
}


fn port_to_wire(p:&crate::maker_module::Port)->serde_json::Value{
    serde_json::json!({"id":p.id,"name":p.name,"type":p.ty,"default":p.default,"semantic_role":p.semantic_role})
}
fn port_from_wire(v:&serde_json::Value)->Option<crate::maker_module::Port>{
    Some(crate::maker_module::Port{id:v["id"].as_str()?.into(),name:v["name"].as_str()?.into(),
        ty:v["type"].as_str()?.into(),default:v["default"].as_str().unwrap_or("").into(),
        semantic_role:v["semantic_role"].as_str().unwrap_or("").into()})
}
pub(crate) fn graph_from_wire(v:&serde_json::Value)->Result<Graph,String>{
    use std::collections::HashMap;
    use crate::manage_localization::runtime_text_or_factory_english;
    let nodes=v["nodes"].as_array().ok_or_else(|| runtime_text_or_factory_english("maker.graph.nodes_missing"))?;
    let connections=v["connections"].as_array().ok_or_else(|| runtime_text_or_factory_english("maker.graph.connections_missing"))?;
    let mut graph=Graph::blank();
    let terminal_saved=nodes.iter().find(|n|n["module_id"]=="screenshaver.output.color")
        .and_then(|n|n["id"].as_u64()).ok_or_else(|| runtime_text_or_factory_english("maker.graph.output_missing"))?;
    graph.set_terminal_saved_id(terminal_saved)?;
    let terminal=terminal_saved;
    let mut ids=HashMap::new();
    for n in nodes {
        let id=n["id"].as_u64().ok_or_else(|| runtime_text_or_factory_english("maker.graph.node_id_invalid"))?;
        let module=n["module_id"].as_str().ok_or_else(|| runtime_text_or_factory_english("maker.graph.module_id_invalid"))?;
        let pos=[n["pos"][0].as_f64().unwrap_or(0.0) as f32,n["pos"][1].as_f64().unwrap_or(0.0) as f32];
        let definition=crate::maker_library::get().module(module);
        let saved_inputs=n["saved_inputs"].as_array().map(|a|a.iter().filter_map(port_from_wire).collect::<Vec<_>>()).unwrap_or_default();
        let saved_outputs=n["saved_outputs"].as_array().map(|a|a.iter().filter_map(port_from_wire).collect::<Vec<_>>()).unwrap_or_default();
        let mut saved_inputs=saved_inputs;
        let mut saved_outputs=saved_outputs;
        // Version-1 projects lack port snapshots. Recover the occupied indices
        // from their wires so those wires can still be drawn and located.
        if definition.is_none(){
            let in_count=connections.iter().filter(|c|c["to"].as_u64()==Some(id))
                .filter_map(|c|c["to_port"].as_u64()).max().and_then(|v|v.checked_add(1)).unwrap_or(0).min(64) as usize;
            let out_count=connections.iter().filter(|c|c["from"].as_u64()==Some(id))
                .filter_map(|c|c["from_port"].as_u64()).max().and_then(|v|v.checked_add(1)).unwrap_or(0).min(64) as usize;
            for index in saved_inputs.len()..in_count{saved_inputs.push(crate::maker_module::Port{
                id:format!("saved_input_{index}"),name:format!("Input {}",index+1),ty:"float".into(),
                default:String::new(),semantic_role:String::new()});}
            for index in saved_outputs.len()..out_count{saved_outputs.push(crate::maker_module::Port{
                id:format!("saved_output_{index}"),name:format!("Output {}",index+1),ty:"float".into(),
                default:String::new(),semantic_role:String::new()});}
        }
        let invalid_reason=definition.and_then(|def|{
            let bad=connections.iter().any(|c|{
                (c["from"].as_u64()==Some(id)&&c["from_port"].as_u64().is_some_and(|p|p as usize>=crate::maker_graph::Node::module_output_count(def)))||
                (c["to"].as_u64()==Some(id)&&c["to_port"].as_u64().is_some_and(|p|p as usize>=crate::maker_graph::Node::module_input_count(def)))
            });
            bad.then(||crate::manage_localization::runtime_text_or_factory_english("maker.graph.saved_ports_incompatible"))
        });
        let new_id=if module=="screenshaver.output.color"{terminal}else{
            let extra=n.as_object().cloned().unwrap_or_default().into_iter().filter(|(k,_)|
                !["id","module_id","module_name","pos","expanded","parameters","saved_inputs","saved_outputs"].contains(&k.as_str())).collect();
            let node=crate::maker_graph::Node{id,module_id:module.into(),
                module_name:n["module_name"].as_str().or_else(||definition.map(|d|d.name.as_str())).unwrap_or(module).into(),pos,
                expanded:n["expanded"].as_bool().unwrap_or(true),parameters:HashMap::new(),extra,
                saved_inputs:if invalid_reason.is_none(){definition.map(|d|d.inputs.clone()).unwrap_or(saved_inputs)}else{saved_inputs},
                saved_outputs:if invalid_reason.is_none(){definition.map(|d|d.outputs.clone()).unwrap_or(saved_outputs)}else{saved_outputs},invalid_reason};
            graph.restore_saved_node(node)?
        };
        if ids.insert(id,new_id).is_some(){return Err(runtime_text_or_factory_english("maker.graph.node_id_duplicate"))}
        let node=graph.node_mut(new_id).ok_or_else(|| runtime_text_or_factory_english("maker.graph.restored_node_missing"))?;
        node.pos=pos;
        node.expanded=n["expanded"].as_bool().unwrap_or(true);
        if let Some(name)=n["module_name"].as_str(){node.module_name=name.into();}
        if let Some(params)=n["parameters"].as_object(){node.parameters=params.iter().map(|(k,v)|(k.clone(),v.clone())).collect();}
        if module == "screenshaver.patterns.spur_gear_train_2d" {
            if let Some(previous) = node.parameters.remove("body_style") {
                let style = match previous.as_f64().unwrap_or(0.0).round() as i32 {
                    1 => 2, // Spoked was a four-spoke body.
                    2 => 4, // Hubless.
                    _ => 0,
                };
                for gear in 1..=8 {
                    node.parameters.entry(format!("body_{gear}")).or_insert_with(|| serde_json::json!(style));
                }
            }
        }
        // Supernova changed the Nebula Shape choice from seven entries to
        // six. A new parameter ID distinguishes old dark-globule index 5
        // from new Randomized Loop index 5 (old index 6).
        if module == "screenshaver.volumetrics.supernova_remnant_pulsar_field_3d"
            && definition.is_some_and(|d| d.parameters.iter().any(|p|p.id=="nebula_shape")) {
            if let Some(old) = node.parameters.remove("morphology") {
                let selected = match old.as_f64().unwrap_or(4.0).round() as i32 {
                    0..=4 => old.as_f64().unwrap_or(4.0).round() as i32,
                    6 => 5, // Randomized Loop stays randomized.
                    _ => 4, // Removed Dark Silhouettes and Globules -> filaments.
                };
                node.parameters.entry("nebula_shape".into()).or_insert_with(|| serde_json::json!(selected));
            }
        }
        // Preserve the original coincident-child botanical geometry in projects
        // saved before the explicit branch layout control. New nodes fork.
        if module == "screenshaver.geometry.recursive_botanical_branch_field_3d" {
            node.parameters.entry("branch_layout".into()).or_insert(serde_json::json!(0));
        }
        // Fill in newly added controls on older saved nodes, preserving stored overrides.
        if let Some(def) = definition.filter(|def| matches!(def.id.as_str(),
            "screenshaver.fields.volume_density_ray_integrator"
            | "screenshaver.coordinates.multiscale_cyclic_vector_warp_3d"
            | "screenshaver.patterns.spur_gear_train_2d"
            | "screenshaver.coordinates.iterative_inversion_fold_3d"
            | "screenshaver.volumetrics.supernova_remnant_pulsar_field_3d"
            | "screenshaver.fields.standing_wave_nodal_field_2d"
            | "screenshaver.fields.truchet_tile_distance_field_2d"
            | "screenshaver.geometry.dupin_cyclide_field_3d"
            | "screenshaver.geometry.torus_knot_link_field_3d"
            | "screenshaver.geometry.dini_surface_mapping_3d"
            | "screenshaver.geometry.projective_surface_mapping_3d"
            | "screenshaver.geometry.enneper_surface_mapping_3d"
            | "screenshaver.geometry.generalized_petal_surface_mapping_3d"
            | "screenshaver.fields.generalized_mobius_strip_surface_mapping_3d"
            | "screenshaver.fields.generalized_ruled_surface_mapping_3d"
            | "screenshaver.fields.gerstner_wave_surface_mapping_3d"
            | "screenshaver.fields.chaotic_trajectory_proximity_field_3d"
            | "screenshaver.geometry.curve_stitching_field_3d"
            | "screenshaver.geometry.deforming_hilbert_curve_3d"
            | "screenshaver.geometry.differential_growth_curve_field_3d"
            | "screenshaver.geometry.fullerene_cage_field_3d"
            | "screenshaver.fields.generalized_spatial_braid_field_3d"
            | "screenshaver.geometry.parametric_bridge_tube_field_3d"
            | "screenshaver.geometry.polyhedral_edge_network_field_3d"
            | "screenshaver.geometry.projected_curve_stitching_field_4d"
            | "screenshaver.geometry.recursive_botanical_branch_field_3d"
            | "screenshaver.geometry.regular_polytope_spatial_projection_field_3d"
            | "screenshaver.geometry.spherical_geodesic_web_accumulation_3d"
            | "screenshaver.geometry.spherical_loxodrome_field_3d"
            | "screenshaver.fields.villarceau_circle_field_3d"
            | "screenshaver.fields.viviani_curve_field_3d"
            | "screenshaver.geometry.animated_pleat_field_3d"
            | "screenshaver.geometry.axial_harmonic_tube_field_3d"
            | "screenshaver.geometry.capped_lobed_extrusion_sdf_3d"
            | "screenshaver.geometry.generalized_annular_cross_section_field_3d"
            | "screenshaver.geometry.superquadric_surface_field_3d"
            | "screenshaver.geometry.implicit_pleat_surface_3d"
            | "screenshaver.geometry.depth_coupled_harmonic_surface_field_3d"
            | "screenshaver.geometry.gyroid_surface_field_3d"
            | "screenshaver.geometry.triply_periodic_surface_field_3d"
            | "screenshaver.geometry.algebraic_implicit_surface_field_3d"
            | "screenshaver.geometry.radiolarian_shell_3d"
            | "screenshaver.geometry.soap_bubble_cluster_field_3d"
            | "screenshaver.geometry.superformula_surface_field_3d"
            | "screenshaver.geometry.finite_cube_cluster_field"
            | "screenshaver.geometry.beveled_polygon_stack_field_3d"
            | "screenshaver.geometry.faceted_crystal_cluster_field_3d"
            | "screenshaver.geometry.radial_tapered_primitive_array_field_3d"
            | "screenshaver.geometry.dislocated_polygon_stack_field_3d"|"screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d"|"screenshaver.geometry.dislocated_nested_shell_field_3d"
            | "screenshaver.geometry.pursuit_polygon_stack_3d"
            | "screenshaver.geometry.hierarchical_voxel_subdivision_field_3d"|"screenshaver.geometry.adaptive_sdf_voxelization_field_3d"|"screenshaver.geometry.indexed_spatial_ring_field_3d")) {
            for parameter in &def.parameters {
                node.parameters.entry(parameter.id.clone()).or_insert_with(|| parameter.default.clone());
            }
        }
        // Older binary merger projects predate the playback mode control.
        if module == "screenshaver.dynamics.binary_merger_wave_field_2d" {
            node.parameters.entry("playback_mode".into()).or_insert(serde_json::json!(0));
        }
        if node.resolved_definition().is_some(){
            if let Some(def)=definition{node.saved_inputs=def.inputs.clone();node.saved_outputs=def.outputs.clone();}
        }
        if let Some(obj)=n.as_object(){
            node.extra=obj.iter().filter(|(k,_)|!["id","module_id","module_name","pos","expanded","parameters","saved_inputs","saved_outputs"].contains(&k.as_str()))
                .map(|(k,v)|(k.clone(),v.clone())).collect();
        }
    }
    for c in connections {
        let from=*ids.get(&c["from"].as_u64().ok_or_else(|| runtime_text_or_factory_english("maker.graph.source_invalid"))?).ok_or_else(|| runtime_text_or_factory_english("maker.graph.source_missing"))?;
        let to=*ids.get(&c["to"].as_u64().ok_or_else(|| runtime_text_or_factory_english("maker.graph.destination_invalid"))?).ok_or_else(|| runtime_text_or_factory_english("maker.graph.destination_missing"))?;
        graph.restore_connection(crate::maker_graph::Connection{from,
            from_port:usize::try_from(c["from_port"].as_u64().ok_or_else(|| runtime_text_or_factory_english("maker.graph.source_port_invalid"))?).map_err(|_| runtime_text_or_factory_english("maker.graph.source_port_overflow"))?,
            to,to_port:usize::try_from(c["to_port"].as_u64().ok_or_else(|| runtime_text_or_factory_english("maker.graph.target_port_invalid"))?).map_err(|_| runtime_text_or_factory_english("maker.graph.target_port_overflow"))?})?;
    }
    if let Some(deferred) = v["unresolved_connections"].as_array() {
        graph.unresolved_connections = deferred.clone();
    }
    graph.revision=v["revision"].as_u64().unwrap_or(graph.revision);
    graph.validate()?;
    Ok(graph)
}

#[cfg(test)]
mod project_port_tests {
    use super::{graph_from_wire, project_graph_from_wire, project_graph_to_wire, project_port_index};
    use serde_json::json;

    #[test]
    fn truchet_batch2_legacy_parameter_defaults_and_overrides() {
        let _ = crate::maker_library::initialize();
        let mut graph = crate::maker_graph::Graph::blank();
        let output = graph.nodes[0].id;
        let truchet = graph.add("screenshaver.fields.truchet_tile_distance_field_2d", [0.0; 2]).unwrap();
        let palette = graph.add("screenshaver.color.cosine_palette", [0.0; 2]).unwrap();
        graph.connect(truchet, 1, palette, 0).unwrap();
        graph.connect(palette, 0, output, 0).unwrap();
        let new_keys = [
            "dot_count", "mix_arcs", "mix_diagonals", "mix_rounded", "mix_straight", "mix_dots",
            "dash_mode", "dash_frequency", "dash_duty", "dash_softness", "dash_speed", "dash_phase",
        ];
        // Exercise both the named project format and old numeric-only endpoints.
        for mut wire in [project_graph_to_wire(&graph), super::graph_to_wire(&graph)] {
            let record = wire["nodes"].as_array_mut().unwrap().iter_mut()
                .find(|n| n["id"].as_u64() == Some(truchet)).unwrap();
            record["saved_outputs"].as_array_mut().unwrap().truncate(8);
            let params = record["parameters"].as_object_mut().unwrap();
            for key in new_keys { params.remove(key); }
            params.insert("pattern_type".into(), json!(5));
            params.insert("line_width".into(), json!(0.073));
            let migrated = project_graph_from_wire(&wire).unwrap();
            assert_eq!(migrated.connections, graph.connections);
            assert!(migrated.unresolved_connections.is_empty());
            let node = migrated.node(truchet).unwrap();
            assert_eq!(node.parameters.get("pattern_type"), Some(&json!(5)));
            assert_eq!(node.parameters.get("line_width"), Some(&json!(0.073)));
            for key in new_keys {
                let p = node.definition().parameters.iter().find(|p| p.id == key).unwrap();
                assert_eq!(node.parameters.get(key), Some(&p.default), "missing or incorrect default for {key}");
            }
            assert_eq!(node.parameters.get("dash_mode"), Some(&json!(0)));

            let resaved = project_graph_to_wire(&migrated);
            let round_trip = project_graph_from_wire(&resaved).unwrap();
            assert_eq!(round_trip.connections, migrated.connections);
            assert_eq!(round_trip.node(truchet).unwrap().parameters, node.parameters);

            // A newer project can have intentional values (including zero and
            // negative speed). Missing defaults must not overwrite those values.
            let mut partial = resaved;
            let params = partial["nodes"].as_array_mut().unwrap().iter_mut()
                .find(|n| n["id"].as_u64() == Some(truchet)).unwrap()["parameters"]
                .as_object_mut().unwrap();
            params.insert("dash_mode".into(), json!(1));
            params.insert("dash_speed".into(), json!(-0.75));
            params.insert("mix_arcs".into(), json!(0.0));
            params.remove("dash_frequency");
            let restored = project_graph_from_wire(&partial).unwrap();
            let p = &restored.node(truchet).unwrap().parameters;
            assert_eq!(p.get("dash_mode"), Some(&json!(1)));
            assert_eq!(p.get("dash_speed"), Some(&json!(-0.75)));
            assert_eq!(p.get("mix_arcs"), Some(&json!(0.0)));
            assert_eq!(p.get("dash_frequency"), Some(&json!(4)));
            assert_eq!(p.get("line_width"), Some(&json!(0.073)));
            assert_eq!(restored.connections, graph.connections);
        }
    }

    #[test]
    fn supernova_previous_project_narrowband_migration() {
        let _=crate::maker_library::initialize();
        let mut graph=crate::maker_graph::Graph::blank();
        let output=graph.nodes[0].id;
        let sn=graph.add("screenshaver.volumetrics.supernova_remnant_pulsar_field_3d",[0.0;2]).unwrap();
        graph.connect(sn,1,output,0).unwrap();
        let mut saved=project_graph_to_wire(&graph);
        let record=saved["nodes"].as_array_mut().unwrap().iter_mut()
            .find(|n|n["id"].as_u64()==Some(sn)).unwrap();
        let params=record["parameters"].as_object_mut().unwrap();
        for key in ["mapping","wobble_degrees","wobble_rpm","hole_size","lens_strength","dark_coverage","dark_width","dark_opacity"] {params.remove(key);}
        params.insert("pulsar".into(),json!(0));
        params.insert("cycle".into(),json!(61.0));
        params.insert("pulsar_rpm".into(),json!(-12.0));
        params.remove("nebula_shape");
        params.insert("morphology".into(),json!(6));
        params.insert("filament_color".into(),json!([0.1,0.2,0.3]));
        let migrated=project_graph_from_wire(&saved).unwrap();
        assert_eq!(migrated.connections,graph.connections);
        let n=migrated.node(sn).unwrap();
        for (key,value) in [("mapping",0.0),("wobble_degrees",8.0),("wobble_rpm",3.0),
                            ("cycle",61.0),("pulsar_rpm",-12.0),("nebula_shape",5.0),
                            ("hole_size",0.1),("lens_strength",1.0),("pulsar",0.0),
                            ("dark_coverage",0.55),("dark_width",0.10),("dark_opacity",6.0)] {
            assert_eq!(n.parameters[key].as_f64(),Some(value));
        }
        assert_eq!(n.parameters["filament_color"],json!([0.1,0.2,0.3]));
        let source=crate::maker_compiler::fragment_source_for_export(
            &migrated,"",crate::maker_compiler::ExportFormat::Native).unwrap();
        assert!(source.contains(&format!("u_n{sn}_wobble_degrees")));
        assert!(source.contains(&format!("u_n{sn}_dark_coverage")));
        assert!(!source.contains(&format!("u_n{sn}_filament_color")));
        let round_trip=project_graph_from_wire(&project_graph_to_wire(&migrated)).unwrap();
        assert_eq!(round_trip.node(sn).unwrap().parameters,n.parameters);
        assert!(!n.parameters.contains_key("morphology"));
        for (old,expected) in [(0,0),(1,1),(2,2),(3,3),(4,4),(5,4),(6,5)] {
            let mut legacy=saved.clone();
            let params=legacy["nodes"].as_array_mut().unwrap().iter_mut()
                .find(|node|node["id"].as_u64()==Some(sn)).unwrap()["parameters"].as_object_mut().unwrap();
            params.insert("morphology".into(),json!(old));
            let updated=project_graph_from_wire(&legacy).unwrap();
            assert_eq!(updated.node(sn).unwrap().parameters["nebula_shape"],json!(expected));
            assert!(!updated.node(sn).unwrap().parameters.contains_key("morphology"));
            assert_eq!(updated.connections,graph.connections);
            let again=project_graph_from_wire(&project_graph_to_wire(&updated)).unwrap();
            assert_eq!(again.node(sn).unwrap().parameters["nebula_shape"],json!(expected));
        }
    }

    #[test]
    fn native_port_foundation_preserves_numeric_and_named_project_wires() {
        use crate::maker_graph::Graph;
        use super::graph_to_wire;
        use crate::maker_compiler::{fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        // Project loading already normalizes the terminal to the first node.
        // Use the ordinary workspace order so attribution order is comparable.
        let mut ordinary=Graph::blank();let out=ordinary.nodes[0].id;
        let uv=ordinary.add("screenshaver.coordinates.uv",[0.0;2]).unwrap();
        let noise=ordinary.add("screenshaver.noise.value2d",[0.0;2]).unwrap();
        let palette=ordinary.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        ordinary.connect(uv,0,noise,0).unwrap();
        ordinary.connect(noise,0,palette,0).unwrap();
        ordinary.connect(palette,0,out,0).unwrap();
        let mut cases=vec![ordinary];
        for (producer,consumer,direct) in [
            ("screenshaver.noise.fbm_2d","screenshaver.geometry.height_field_normal_2d",false),
            ("screenshaver.geometry.sdf_sphere","screenshaver.volumetrics.lit_volumetric_fog_3d",false),
            ("screenshaver.geometry.axially_modulated_oblique_lattice_field_3d","screenshaver.volumetrics.adaptive_chromatic_proximity_ray_integrator_3d",true),
        ] {
            let mut g=Graph::blank();let out=g.nodes[0].id;
            let source=g.add(producer,[0.0;2]).unwrap();let target=g.add(consumer,[0.0;2]).unwrap();
            let port=if direct {0}else{g.node(source).unwrap().callable_output_index().unwrap()};
            g.connect(source,port,target,0).unwrap();g.connect(target,0,out,0).unwrap();
            cases.push(g);
        }
        for g in cases {
            let expected=fragment_source_for_export(&g,"",ExportFormat::Native).unwrap();
            let named=project_graph_to_wire(&g);
            let raw=graph_to_wire(&g);
            let mut numeric=raw.clone();
            for n in numeric["nodes"].as_array_mut().unwrap(){
                let map=n.as_object_mut().unwrap();map.remove("saved_inputs");map.remove("saved_outputs");
            }
            for saved in [&named,&raw,&numeric] {
                let restored=project_graph_from_wire(saved).unwrap();
                assert!(restored.unresolved_connections.is_empty());
                assert_eq!(restored.connections,g.connections);
                assert_eq!(fragment_source_for_export(&restored,"",ExportFormat::Native).unwrap(),expected);
                let again=project_graph_from_wire(&project_graph_to_wire(&restored)).unwrap();
                assert_eq!(again.connections,g.connections);
            }
        }
    }
    #[test]
    fn project_ports_round_trip_after_callable_index_moves() {
        // Other Maker tests may already have initialized the shared library.
        let _ = crate::maker_library::initialize();
        let reordered = json!({
            "module_id":"screenshaver.fields.procedural_radial_ray_field",
            "saved_outputs":[{"id":"dominant_index","name":"","type":"float"},
                             {"id":"field","name":"","type":"float"}]
        });
        let mut endpoint = json!({"from_port":0});
        assert_eq!(project_port_index(&mut endpoint, &reordered, true, Some("float")), Some(1));
        assert_eq!(endpoint["from_port_id"], "dominant_index");

        let mut wire = json!({
            "nodes": [
                {"id":1,"module_id":"screenshaver.output.color"},
                {"id":53,"module_id":"screenshaver.fields.procedural_radial_ray_field",
                 "saved_inputs":[{"id":"position","name":"","type":"vec2","semantic_role":"position2d"}],
                 "saved_outputs":[{"id":"field","name":"","type":"float"}]},
                {"id":73,"module_id":"screenshaver.geometry.height_field_normal_2d",
                 "saved_inputs":[{"id":"field","name":"","type":"field2d"}]}
            ],
            "connections":[{"from":53,"from_port":1,"to":73,"to_port":0}]
        });
        let graph = project_graph_from_wire(&wire).unwrap();
        let source = graph.node(53).unwrap();
        let live_index = source.output_count() - 1;
        assert!(live_index > 1);
        assert_eq!(graph.connections[0].from_port, live_index);
        assert_eq!(graph.connections[0].to_port, 0);
        let saved = project_graph_to_wire(&graph);
        assert_eq!(saved["connections"][0]["from_port_id"], "callable_field");
        assert_eq!(saved["connections"][0]["from_callable_output_id"], "field");
        assert_eq!(saved["connections"][0]["to_port_id"], "field");
        assert_eq!(graph_from_wire(&saved).unwrap().connections, graph.connections);
        assert_eq!(project_graph_from_wire(&saved).unwrap().connections, graph.connections);

        // The manually repaired copy uses the current index with old snapshots.
        wire["connections"][0]["from_port"] = json!(live_index);
        assert_eq!(project_graph_from_wire(&wire).unwrap().connections, graph.connections);

        // An explicit, unavailable backing output must never bind by index.
        let mut changed = saved;
        changed["connections"][0]["from_callable_output_id"] = json!("retired");
        let mut partial = project_graph_from_wire(&changed).unwrap();
        assert!(partial.connections.is_empty());
        assert_eq!(partial.unresolved_connections.len(), 1);
        let partial_saved = project_graph_to_wire(&partial);
        assert_eq!(project_graph_from_wire(&partial_saved).unwrap().unresolved_connections,
            partial.unresolved_connections);
        partial.connect(53, live_index, 73, 0).unwrap();
        assert!(partial.unresolved_connections.is_empty());
    }
}

fn wire_request(request:&WorkerRequest)->serde_json::Value{
    match request {
        WorkerRequest::Candidate{epoch,job}=>serde_json::json!({"kind":"candidate","epoch":epoch,"connection_candidate":job.connection_candidate,"graph":graph_to_wire(&job.graph)}),
        WorkerRequest::Motion{epoch,graph,..}=>serde_json::json!({"kind":"motion","epoch":epoch,"graph":graph_to_wire(graph)}),
        WorkerRequest::Optimization{epoch,id,graph,settings}=>serde_json::json!({"kind":"benchmark_optimized","epoch":epoch,"id":id,
            "graph":graph_to_wire(graph),"settings":{"width":settings.width,"height":settings.height,"time":settings.time},"include_samples":true}),
    }
}
fn read_wire_line(reader:&mut impl std::io::BufRead)->Result<serde_json::Value,String>{
    let mut line=String::new();
    let n=reader.read_line(&mut line).map_err(|e|e.to_string())?;
    if n==0{return Err("Candidate worker closed its response pipe".into())}
    if n>2_000_000{return Err("Candidate worker response exceeded limit".into())}
    serde_json::from_str(&line).map_err(|e|format!("Invalid candidate worker response: {e}"))
}
// Persist the exact shader and graph BEFORE entering the native OpenGL compiler.
// A worker killed by the watchdog or SIGSEGV cannot write a postmortem report.
pub(crate) fn preserve_candidate_source(graph:&Graph, source:&str)->Result<(),String>{
    use std::io::Write;
    let graph_bytes=serde_json::to_vec(&graph_to_wire(graph)).map_err(|e|e.to_string())?;
    let fingerprint=source.bytes().chain(graph_bytes.iter().copied()).fold(14695981039346656037u64,
        |h,b|(h^b as u64).wrapping_mul(1099511628211));
    let home=std::env::var_os("HOME").ok_or("HOME not set")?;
    let dir=std::path::PathBuf::from(home).join(".config/screenshaver/maker/diagnostics/candidates");
    std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    let stem=format!("candidate_{fingerprint:016x}");
    let source_path=dir.join(format!("{stem}.glsl"));
    let graph_path=dir.join(format!("{stem}.json"));
    // Write once per fingerprint, without replacing earlier diagnostic evidence.
    if !source_path.exists(){
        let mut f=std::fs::OpenOptions::new().write(true).create_new(true)
            .open(&source_path).map_err(|e|e.to_string())?;
        f.write_all(source.as_bytes()).map_err(|e|e.to_string())?;
    }
    if !graph_path.exists(){
        let data=serde_json::to_vec_pretty(&graph_to_wire(graph)).map_err(|e|e.to_string())?;
        let mut f=std::fs::OpenOptions::new().write(true).create_new(true)
            .open(&graph_path).map_err(|e|e.to_string())?;
        f.write_all(&data).map_err(|e|e.to_string())?;
    }
    crate::maker::operational_log(format_args!("[MAKER GLSL SNAPSHOT] fingerprint={fingerprint:016x} bytes={} source={} graph={}",
        source.len(),source_path.display(),graph_path.display()));
    Ok(())
}

fn maker_message(key: &str, parameters: &[(&str, &str)]) -> String {
    crate::manage_localization::format_named_parameters(
        &crate::manage_localization::runtime_text_or_factory_english(key),
        parameters,
    )
}

// Conservative structural complexity guard. Byte size is not a proxy for
// compiler work; repeated field sampling and callable fan-out also matter.
pub(crate) fn candidate_complexity_gate(source:&str)->Result<(),String>{
    let callables=source.matches("(vec3 maker_position){").count();
    let loop_sites=source.matches("for(int ").count();
    let sdf_marchers=source.matches("for(int i=0;i<128;i++)").count();
    let optical_marchers=source.matches("for(int k=0;k<96;k++)").count();
    let layered_marchers=source.matches("for(int boundary=0;boundary<4;boundary++)").count();
    crate::maker::operational_log(format_args!("[MAKER GLSL PREFLIGHT] bytes={} callable_definitions={} loop_sites={} sdf_marchers={} optical_marchers={} layered_marchers={}",
        source.len(),callables,loop_sites,sdf_marchers,optical_marchers,layered_marchers));
    if source.len()>64*1024 {return Err(maker_message("maker.preview.source_budget", &[("bytes", &source.len().to_string())]))}
    // Conservative hard ceilings; these are safety budgets, not visual-quality filters.
    if callables>96 || loop_sites>24 || sdf_marchers+optical_marchers+layered_marchers>4 {
        return Err(maker_message("maker.preview.structure_budget", &[
            ("callables", &callables.to_string()),
            ("loops", &loop_sites.to_string()),
            ("marchers", &(sdf_marchers + optical_marchers + layered_marchers).to_string()),
        ]));
    }
    Ok(())
}

fn spawn_candidate_worker() -> (SyncSender<WorkerRequest>,Receiver<WorkerReply>,WorkerProcessGuard) {
    use std::sync::atomic::{AtomicBool,AtomicU32,Ordering};
    let active_pid=std::sync::Arc::new(AtomicU32::new(0));
    let stopped=std::sync::Arc::new(AtomicBool::new(false));
    let guard=WorkerProcessGuard{pid:active_pid.clone(),stopped:stopped.clone()};
    let thread_pid=active_pid.clone();
    let (requests_tx,requests_rx)=mpsc::sync_channel::<WorkerRequest>(1);
    let (replies_tx,replies_rx)=mpsc::sync_channel::<WorkerReply>(1);
    std::thread::Builder::new().name("maker-candidate-ipc".into()).spawn(move || {
        let result=(||->Result<(),String>{
            use std::io::{BufReader,Write};
            use std::process::{Command,Stdio};
            if stopped.load(Ordering::SeqCst){return Ok(())}
            let exe=std::env::current_exe().map_err(|e|e.to_string())?;
            let mut child=Command::new(exe).arg("--maker-candidate-worker")
                .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit())
                .spawn().map_err(|e|format!("Unable to start candidate worker process: {e}"))?;
            struct ReapChild(std::process::Child);
            impl Drop for ReapChild {fn drop(&mut self){let _=self.0.kill();let _=self.0.wait();}}
            let mut child=ReapChild(child);
            thread_pid.store(child.0.id(),Ordering::SeqCst);
            // Cancellation can precede PID publication. Check again after
            // spawn, before readiness or any request can reach OpenGL.
            if stopped.load(Ordering::SeqCst){return Ok(())}
            crate::maker::operational_log(format_args!("[MAKER WORKER] spawned child pid={} (4 GiB address-space limit; 15s watchdog)",child.0.id()));
            // A detached watchdog never calls GL or blocks the UI.  It kills
            // this exact worker if startup or a request exceeds its deadline.
            let pending=std::sync::Arc::new(std::sync::Mutex::new(Some(Instant::now())));
            let watch_pending=pending.clone();
            let watch_pid=thread_pid.clone();
            std::thread::Builder::new().name("maker-worker-watchdog".into()).spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_millis(200));
                    if watch_pid.load(Ordering::SeqCst)==0 {break}
                    let overdue=watch_pending.lock().map(|p|p.map(|t|t.elapsed()>Duration::from_secs(15)).unwrap_or(false)).unwrap_or(true);
                    if overdue {
                        crate::maker::operational_log(format_args!("[MAKER WORKER] 15s deadline exceeded; killing worker pid={}",watch_pid.load(Ordering::SeqCst)));
                        worker_limits::terminate(watch_pid.load(Ordering::SeqCst));
                        break;
                    }
                }
            }).map_err(|e|e.to_string())?;
            let mut input=child.0.stdin.take().ok_or("Missing worker stdin")?;
            let mut output=BufReader::new(child.0.stdout.take().ok_or("Missing worker stdout")?);
            // Child confirms SDL2/GL readiness before any candidate is sent.
            let ready=read_wire_line(&mut output)?;
            if ready["status"]!="ready" {return Err(format!("Worker startup failed: {}",ready))}
            *pending.lock().map_err(|e|e.to_string())?=None;
            loop {
                let request=match requests_rx.recv_timeout(Duration::from_millis(200)) {
                    Ok(request)=>request,
                    Err(mpsc::RecvTimeoutError::Disconnected)=>break,
                    Err(mpsc::RecvTimeoutError::Timeout)=>{
                        if let Some(status)=child.0.try_wait().map_err(|e|e.to_string())? {
                            thread_pid.store(0,Ordering::SeqCst);
                            return Err(format!("Candidate worker exited while idle: {status}"));
                        }
                        continue;
                    }
                };
                if stopped.load(Ordering::SeqCst){break}
                let encoded=wire_request(&request).to_string();
                if encoded.len()>2_000_000{return Err("Candidate request exceeded limit".into())}
                *pending.lock().map_err(|e|e.to_string())?=Some(Instant::now());
                let response=(||->Result<serde_json::Value,String>{
                    input.write_all(encoded.as_bytes()).map_err(|e|e.to_string())?;
                    input.write_all(b"\n").map_err(|e|e.to_string())?;
                    input.flush().map_err(|e|e.to_string())?;
                    read_wire_line(&mut output)
                })();
                let response=match response {
                    Ok(value)=>value,
                    Err(error)=>{
                        crate::maker::operational_log(format_args!("[MAKER WORKER] interrupted request: {error}"));
                        let exit_detail=match child.0.try_wait() {
                            Ok(Some(status))=>format!("; child exit status: {status}"),
                            Ok(None)=>"; child status not yet available".to_owned(),
                            Err(e)=>format!("; child wait error: {e}"),
                        };
                        let _=replies_tx.send(WorkerReply::Interrupted{request,error:format!("{error}{exit_detail}")});
                        return Ok(());
                    }
                };
                *pending.lock().map_err(|e|e.to_string())?=None;
                let reply=match request {
                    WorkerRequest::Candidate{epoch,job}=>{
                        let result=if let Some(error)=response["glsl_error"].as_str(){Err(WorkerError::Glsl(error.into()))}
                        else if let Some(error)=response["error"].as_str(){Err(WorkerError::Render(crate::maker_preview::localize_candidate_frame_error(error)))}
                        else if response["uniform"].as_bool()==Some(true){Ok(None)}
                        else {let values=response["pixels"].as_array().ok_or("Missing thumbnail pixels")?;
                            let pixels=values.iter().map(|v|v.as_u64().and_then(|n|u8::try_from(n).ok()).ok_or("Invalid pixel"))
                                .collect::<Result<Vec<_>,_>>()?;
                            if pixels.len()!=192*108*4{return Err("Incorrect thumbnail size".into())}
                            Ok(Some(pixels))};
                        WorkerReply::Candidate{epoch,job,result}
                    }
                    WorkerRequest::Motion{epoch,index,..}=>WorkerReply::Motion{epoch,index,
                        result:response["score"].as_f64().map(|x|x as f32).ok_or_else(||crate::maker_preview::localize_candidate_frame_error(response["error"].as_str().unwrap_or("Missing motion score")))},
                    WorkerRequest::Optimization{epoch,id,..}=>WorkerReply::Optimization{epoch,id,
                        result:if let Some(error)=response["error"].as_str(){Err(error.to_owned())}else{Ok(response)}},
                };
                if replies_tx.send(reply).is_err(){break}
            }
            drop(input); // EOF requests worker shutdown.
            let _=child.0.kill(); // Force termination before reaping.
            let _=child.0.wait();
            thread_pid.store(0,Ordering::SeqCst);
            Ok(())
        })();
        thread_pid.store(0,Ordering::SeqCst);
        if let Err(error)=result {
            crate::maker::operational_log(format_args!("[MAKER WORKER] process failed: {error}"));
            let _=replies_tx.try_send(WorkerReply::Failed(error));
        }
    }).expect("Failed to start Maker IPC thread");
    (requests_tx,replies_rx,guard)
}

// Called only in a separate process, before normal argument parsing.
pub fn run_candidate_worker()->Result<(),String>{
    if std::env::args_os().nth(2).as_deref() == Some(std::ffi::OsStr::new("--mp4-export")) {
        let request = std::env::args_os().nth(3).ok_or("Missing MP4 request path")?;
        let result = mp4::run_worker(std::path::Path::new(&request));
        if let Err(error) = &result {
            // The progress reader may not have drained the pipe at exit.
            // Retain an error diagnostic in the job's private directory.
            let _=std::fs::write(std::path::Path::new(&request).with_file_name("error.txt"),error.as_bytes());
            println!("{}", serde_json::json!({"error": error}));
        }
        return result;
    }
    use std::io::{BufRead,BufReader,Write};
    operational_log(format_args!("[MAKER WORKER] startup"));
    worker_limits::child_setup()?;
    let sdl=sdl2::init()?;
    let video=sdl.video()?;
    {let a=video.gl_attr();a.set_context_profile(GLProfile::Core);a.set_context_version(3,3);}
    let window=video.window("Screenshaver Maker candidate renderer",256,256)
        .hidden().opengl().build().map_err(|e|e.to_string())?;
    let _context=window.gl_create_context()?;
    gl::load_with(|name|video.gl_get_proc_address(name) as *const _);
    log_graphics();
    crate::maker_library::initialize()?;
    let mut preview=crate::maker_preview::Preview::new()?;
    let stdout=std::io::stdout();let mut output=stdout.lock();
    writeln!(output,"{{\"status\":\"ready\"}}").map_err(|e|e.to_string())?;
    output.flush().map_err(|e|e.to_string())?;
    for line in BufReader::new(std::io::stdin()).lines(){
        let line=line.map_err(|e|e.to_string())?;
        if line.len()>2_000_000{return Err("Oversized candidate request".into())}
        let request:serde_json::Value=serde_json::from_str(&line).map_err(|e|e.to_string())?;
        let result=(||->Result<serde_json::Value,String>{
            let graph=graph_from_wire(&request["graph"])?;
            match request["kind"].as_str().ok_or("Missing request kind")? {
                "candidate"=>{
                if let Err(reason)=crate::maker_ui::candidate_admission(&graph) {
                    crate::maker::operational_log(format_args!("[MAKER GRAPH COMPLEXITY] {reason}"));
                    Ok(serde_json::json!({"glsl_error":reason}))
                } else {
                    if crate::maker_compiler::resources::active(&graph){
                        let (passes,bytes)=crate::maker_compiler::resources::discovery_plan_info(&graph,192,108)?;
                        crate::maker::operational_log(format_args!("[MAKER RESOURCE CANDIDATE] captures={passes} auxiliary_bytes={bytes}"));
                    }
                    match crate::maker_compiler::fragment_source(&graph){
                    Err(e)=>Ok(serde_json::json!({"glsl_error":e})),
                    Ok(source)=>{
                        // Snapshot is mandatory: never submit unreproducible GLSL to GL.
                        preserve_candidate_source(&graph,&source)?;
                        match candidate_complexity_gate(&source){
                            Err(error)=>Ok(serde_json::json!({"glsl_error":error})),
                            Ok(())=>match if request["connection_candidate"].as_bool()==Some(true)&&crate::maker_ui::graph_has_current_discovery_resource(&graph){
                                preview.resource_candidate_thumbnail_with_source(&graph,&source)?
                            }else{
                                preview.candidate_thumbnail_with_source(&graph,&source)?
                            } {
                        Some(pixels)=>Ok(serde_json::json!({"pixels":pixels})),
                        None=>Ok(serde_json::json!({"uniform":true}))
                            }
                        }
                    }
                }}},
                // Private, explicitly requested A/A calibration. The normal
                // discovery/analysis protocol and its request scheduling are unchanged.
                "benchmark_identity"=>{
                    let settings:optimizer::BenchmarkSettings=serde_json::from_value(request["settings"].clone())
                        .map_err(|e|e.to_string())?;
                    optimizer::benchmark_identity(&mut preview,&graph,settings)
                },
                // Explicit diagnostic A/B; never scheduled by enumeration.
                "benchmark_optimized"=>{
                    let settings:optimizer::BenchmarkSettings=serde_json::from_value(request["settings"].clone())
                        .map_err(|e|e.to_string())?;
                    if request["include_samples"].as_bool()==Some(true){
                        optimizer::benchmark_optimized_with_samples(&mut preview,&graph,settings,true)
                    }else{optimizer::benchmark_optimized(&mut preview,&graph,settings)}
                },
                "motion"=>Ok(serde_json::json!({"score":preview.motion_activity(&graph)?})),
                "analysis"=>{let lines=preview.analyze_candidate(&graph,
                    (request["width"].as_i64().unwrap_or(192) as i32,
                     request["height"].as_i64().unwrap_or(108) as i32),
                    request["time"].as_f64().unwrap_or(0.0) as f32);
                    Ok(serde_json::json!({"lines":lines}))},
                _=>Err("Unknown worker request".into()),
            }
        })();
        let reply=match result{Ok(value)=>value,Err(e)=>serde_json::json!({"error":e})};
        writeln!(output,"{}",reply).map_err(|e|e.to_string())?;
        output.flush().map_err(|e|e.to_string())?;
    }
    preview.destroy();Ok(())
}

pub fn run()->Result<(),String>{ run_inner(None).map(|_| ()) }

pub fn run_with_coordinator(owner:&crate::application_coordinator::Owner)->Result<(),String>{
    run_inner(Some(owner)).map(|_| ())
}

/// Returns true only after the user approves closing all Maker projects.
pub fn run_for_transition(owner:&crate::application_coordinator::Owner)->Result<bool,String>{
    run_inner(Some(owner))
}

fn run_inner(coordinator:Option<&crate::application_coordinator::Owner>)->Result<bool,String>{
    use crate::manage_localization::{runtime_text, runtime_text_with_params};
    operational_log(format_args!("[MAKER] startup version={} desktop={:?}",env!("CARGO_PKG_VERSION"),std::env::var("XDG_CURRENT_DESKTOP")));
    if std::env::var("SCREENSHAVER_MAKER_DISCOVERY_TEST").ok().as_deref()==Some("1"){
        crate::maker_library::initialize()?;
        return crate::maker_ui::run_discovery_test().map(|_| false);
    }
    initialize_maker_localization();
    let sdl=sdl2::init()?;let video=sdl.video()?;
    {let a=video.gl_attr();a.set_context_profile(GLProfile::Core);a.set_context_version(3,3);a.set_double_buffer(true);}
    let window=video.window(&runtime_text("maker.window.title"),1440,850).position_centered().resizable().opengl().build().map_err(|e|e.to_string())?;
    let _gl_context=window.gl_create_context()?;
    let _=video.gl_set_swap_interval(sdl2::video::SwapInterval::VSync);
    gl::load_with(|s|video.gl_get_proc_address(s) as *const _);
    crate::maker_library::initialize()?;
    log_graphics();
    operational_log(format_args!("[MAKER LIBRARY] modules={}",crate::maker_library::get().modules.len()));
    for error in &crate::maker_library::get().errors { crate::maker::operational_log(format_args!("[MAKER MODULE] {error}")); }
    let mut ui=crate::maker_ui::MakerUi::new(&video)?;
    // Maker owns its SDL2 event loop; egui clipboard requests are not
    // automatically forwarded to the native system clipboard.
    let clipboard=video.clipboard();
    let mut preview=crate::maker_preview::Preview::new()?;
    let (mut worker_tx,mut worker_rx,mut worker_process_guard)=spawn_candidate_worker();
    let mut optimization_flight:Option<OptimizationFlight>=None;
    let mut optimization_interruptions:u32=0;
    let mut worker_busy=false;
    let mut worker_failed=false;
    let mut retry_request:Option<WorkerRequest>=None;
    let mut consecutive_interruptions:u32=0;
    let mut gpu_circuit_open=false;
    const MAX_CONSECUTIVE_INTERRUPTS:u32=3;
    let mut restarts:u32=0;
    const MAX_WORKER_RESTARTS:u32=8;
    let mut next_restart=Instant::now();
    let mut events=sdl.event_pump()?;let start=Instant::now();
    let mut diagnostic_frame: u64=0;
    crate::maker::operational_log(format_args!("[MAKER TIMING] enabled; slow stage threshold 100 ms; GL compile/readback start/end markers"));
    let mut pending_control_switch = false;
    'running:loop{
        // Drain activation messages on the UI thread. Cross-editor switches
        // remain explicitly rejected by the IPC listener until Control Center
        // participates in the same ownership and shutdown protocol.
        if let Some(owner)=coordinator {
            loop {
                match owner.try_recv() {
                    Ok(Some(crate::application_coordinator::Request::Activate(
                        crate::application_coordinator::Application::Maker))) => {
                        // Already active. No duplicate window or worker is created.
                    }
                    Ok(Some(crate::application_coordinator::Request::Activate(
                        crate::application_coordinator::Application::Control))) |
                    Ok(Some(crate::application_coordinator::Request::Switch(
                        crate::application_coordinator::Application::Control))) => {
                        pending_control_switch = true;
                        ui.request_application_close();
                    }
                    Ok(Some(request)) => crate::maker::operational_log(format_args!("[MAKER COORDINATOR] Unexpected request: {request:?}")),
                    Ok(None) => break,
                    Err(error) => { crate::maker::operational_log(format_args!("[MAKER COORDINATOR] {error}")); break; }
                }
            }
        }
        diagnostic_frame+=1;
        let frame_started=Instant::now();
        let event_started=Instant::now();
        for event in events.poll_iter(){
            if matches!(event,sdl2::event::Event::Quit{..}) {
                ui.request_application_close();
                continue;
            }
            if let sdl2::event::Event::KeyDown{keycode:Some(sdl2::keyboard::Keycode::Escape),..}=event {
                ui.request_application_close();
                continue;
            }
            ui.handle_event(&event);
        }
        maker_timing("events",diagnostic_frame,event_started);
        let (dw, dh) = window.drawable_size();
        let (ww, wh) = window.size();
        let scale_x = if ww > 0 { dw as f32 / ww as f32 } else { 1.0 };
        let scale_y = if wh > 0 { dh as f32 / wh as f32 } else { 1.0 };
        let scale = scale_x.min(scale_y);
        // Never wait for candidate GPU work on the UI thread. At most one
        // in-flight request and one buffered reply: bounded CPU/GPU work.
        loop {
            match worker_rx.try_recv() {
                Ok(reply)=>{
                    worker_busy=false;
                    if !matches!(&reply,WorkerReply::Failed(_)|WorkerReply::Interrupted{..}) {
                        consecutive_interruptions=0;
                    }
                    match reply {
                        WorkerReply::Candidate{epoch,job,result}=>{
                            ui.with_candidate_epoch(epoch, |ui| {
                                match result {
                                    Ok(Some(pixels))=>{ui.candidate_glsl_capable();ui.receive_candidate(job,pixels,192,108)},
                                    Ok(None)=>{ui.candidate_glsl_capable();ui.candidate_rejected_uniform()},
                                    Err(WorkerError::Glsl(e))=>{
                                        crate::maker::operational_log(format_args!("[MAKER CANDIDATE GLSL] {}: {}",job.name,e));
                                        ui.candidate_rejected_glsl();
                                    }
                                    Err(WorkerError::Render(e))=>{
                                        crate::maker::operational_log(format_args!("[MAKER CANDIDATE RENDER] {}: {}",job.name,e));
                                        ui.candidate_rejected_render();
                                    }
                                }
                            });
                        }
                        WorkerReply::Motion{epoch,index,result}=>{
                            ui.with_candidate_epoch(epoch,|ui|ui.receive_motion_score(index,result));
                        }
                        WorkerReply::Optimization{..}=>{
                            // Explicit optimization has its own supervised flight.
                            crate::maker::operational_log(format_args!("[MAKER WORKER] unexpected optimization reply on discovery channel"));
                        }
                        WorkerReply::Interrupted{request,error}=>{
                            crate::maker::operational_log(format_args!("[MAKER WORKER] request interrupted; quarantining request: {error}"));
                            consecutive_interruptions+=1;
                            {
                                crate::maker::operational_log(format_args!("[MAKER WORKER] abandoning interrupted request without replay"));
                                match request {
                                    WorkerRequest::Candidate{epoch,..}=>{ui.with_candidate_epoch(epoch,|ui|ui.candidate_rejected_render());},
                                    WorkerRequest::Motion{epoch,index,..}=>{ui.with_candidate_epoch(epoch,|ui|ui.receive_motion_score(index,Err(runtime_text("maker.status.worker_limit"))));},

                                    _=>{}
                                }
                            }
                            worker_failed=true;
                            if consecutive_interruptions>=MAX_CONSECUTIVE_INTERRUPTS {
                                gpu_circuit_open=true;
                                crate::maker::operational_log(format_args!("[MAKER WORKER] GPU CIRCUIT OPEN after {consecutive_interruptions} consecutive interruptions; pending candidates retained; restart Maker to reset"));
                            }
                        }
                        WorkerReply::Failed(error)=>{
                            crate::maker::operational_log(format_args!("[MAKER WORKER] unavailable: {error}"));
                            worker_failed=true;
                        }
                    }
                }
                Err(TryRecvError::Empty)=>break,
                Err(TryRecvError::Disconnected)=>{
                    worker_failed=true;
                    break;
                }
            }
        }
        if worker_failed && !gpu_circuit_open && Instant::now()>=next_restart && restarts<MAX_WORKER_RESTARTS {
            drop(worker_tx);
            drop(worker_process_guard);
            let (tx,rx,guard)=spawn_candidate_worker();
            worker_tx=tx; worker_rx=rx; worker_process_guard=guard;
            worker_failed=false;
            worker_busy=false;
            restarts+=1;
            next_restart=Instant::now()+Duration::from_secs(2);
            crate::maker::operational_log(format_args!("[MAKER WORKER] restarting worker ({restarts}/{MAX_WORKER_RESTARTS})"));
        }
        ui.refresh_optimization();
        // Cancel by terminating only the dedicated job process. It cannot
        // consume a discovery restart or count as a rejected thumbnail.
        if optimization_flight.as_ref().is_some_and(|f|ui.optimization_pending_id()!=Some((f.epoch,f.id))){
            optimization_flight=None;
        }
        let completed=optimization_flight.as_ref().and_then(|f|match f.rx.try_recv(){
            Ok(WorkerReply::Optimization{epoch,id,result}) if (epoch,id)==(f.epoch,f.id)=>Some((epoch,id,result,false)),
            Ok(WorkerReply::Interrupted{error,..})|Ok(WorkerReply::Failed(error))=>Some((f.epoch,f.id,Err(error),true)),
            Ok(_)|Err(TryRecvError::Disconnected)=>Some((f.epoch,f.id,Err("Optimization worker response unavailable".into()),true)),
            Err(TryRecvError::Empty)=>None,
        });
        if let Some((epoch,id,result,interrupted))=completed {
            optimization_flight=None;
            if interrupted {
                optimization_interruptions=optimization_interruptions.saturating_add(1);
                if optimization_interruptions>=MAX_CONSECUTIVE_INTERRUPTS {
                    operational_log(format_args!("[MAKER OPTIMIZE] GPU circuit open after three interruptions; restart Maker to retry"));
                }
            }else{optimization_interruptions=0;}
            ui.receive_optimization(epoch,id,result);
        }
        // Neither candidate rendering nor live GL submissions may overlap
        // the A/B measurements. The existing pending fence must finish first.
        preview.poll_completion();
        if optimization_flight.is_none() && !worker_busy && preview.gpu_idle() && !ui.mp4_export_running(){
            if let Some(job)=ui.next_optimization_job(){
                if gpu_circuit_open || worker_failed || optimization_interruptions>=MAX_CONSECUTIVE_INTERRUPTS {
                    ui.receive_optimization(job.epoch,job.id,Err("GPU worker unavailable; restart Maker if the circuit is open".into()));
                }else{
                    let (tx,rx,guard)=spawn_candidate_worker();
                    let epoch=job.epoch;let id=job.id;
                    match tx.try_send(WorkerRequest::Optimization{epoch,id,graph:job.graph,settings:job.settings}){
                        Ok(())=>optimization_flight=Some(OptimizationFlight{epoch,id,rx,_guard:guard}),
                        Err(_)=>ui.receive_optimization(epoch,id,Err("Optimization worker queue unavailable".into())),
                    }
                }
            }
        }
        // If an in-flight live fence never completes, the existing preview
        // suspension mechanism trips; do not leave an optimization queued.
        if optimization_flight.is_none() && !preview.gpu_idle() && preview.is_suspended(){
            if let Some(job)=ui.next_optimization_job(){
                ui.receive_optimization(job.epoch,job.id,Err("Live GPU preview suspended".into()));
            }
        }
        if !worker_busy && !worker_failed && !gpu_circuit_open && !ui.mp4_export_running() && !ui.optimization_blocks_gpu() && optimization_flight.is_none() {
            let epoch=ui.candidate_epoch();
            if retry_request.as_ref().is_some_and(|r|match r {
                WorkerRequest::Candidate{epoch:e,..}|WorkerRequest::Motion{epoch:e,..}|
                WorkerRequest::Optimization{epoch:e,..}=>!ui.contains_candidate_epoch(*e)
            }) { retry_request=None; }
            let request=if let Some(retry)=retry_request.take(){Some(retry)}
            else if let Some((index,graph))=ui.next_motion_job(){
                Some(WorkerRequest::Motion{epoch,index,graph})
            } else {
                ui.next_candidate_job().map(|job|WorkerRequest::Candidate{epoch,job})
            };
            if let Some(request)=request {
                match worker_tx.try_send(request){
                    Ok(())=>worker_busy=true,
                    Err(mpsc::TrySendError::Full(_))=>{
                        // Single-flight protocol makes this unreachable.
                        crate::maker::operational_log(format_args!("[MAKER WORKER] request channel unexpectedly full"));
                        worker_busy=true;
                    }
                    Err(mpsc::TrySendError::Disconnected(request))=>{
                        retry_request=Some(request);
                        worker_failed=true;
                    },
                }
            }
        }
        let preview_started=Instant::now();
        if ui.preview_active() && !ui.mp4_export_running() && !ui.optimization_blocks_gpu() {
            let rect=ui.preview_rect();
            let time=start.elapsed().as_secs_f32();
            if let Some(variant)=ui.accepted_optimization(){
                preview.render_with_source(dw as i32,dh as i32,scale,rect,time,&variant.graph,Some((&variant.source,&variant.source_sha256)),ui.optimization_recovery_allowed());
                if rect.is_positive() && preview.variant_failed(&variant.graph,&variant.source_sha256){
                    ui.optimization_live_failed();
                }
            }else{
                preview.render(dw as i32,dh as i32,scale,rect,time,ui.graph());
            }
        } else {
            // Stopping the shader does not erase pixels already in the SDL
            // default framebuffer. The preview panel is translucent, so those
            // pixels otherwise survive as a static image after Close Project.
            // Clear the entire drawable before egui paints the blank panel;
            // leave the panel's geometry unchanged.
            unsafe {
                gl::Disable(gl::SCISSOR_TEST);
                gl::ClearColor(0.0, 0.0, 0.0, 1.0);
                gl::Clear(gl::COLOR_BUFFER_BIT);
            }
        }
        maker_timing("preview",diagnostic_frame,preview_started);
        let ui_started=Instant::now();
        let resolution_warning=if ui.preview_active() && !ui.optimization_blocks_gpu(){preview.resolution_warning()}else{None};
        let preview_error=if ui.optimization_blocks_gpu(){None}else{preview.error.as_deref()};
        let live_timing=if ui.preview_active() && ui.preview_rect().is_positive()
            && !ui.mp4_export_running() && !ui.optimization_blocks_gpu(){
            preview.live_timing()
        }else{None};
        if !ui.frame(dw,dh,ww,wh,scale,preview_error,resolution_warning.as_deref(),live_timing){break}
        if let Some(action) = ui.take_tools_action() {
            match action {
                "start_screenshaver" => {
                    let result = std::env::current_exe()
                        .map_err(|error| error.to_string())
                        .and_then(|executable| {
                            std::process::Command::new(executable)
                                .spawn()
                                .map(|_| ())
                                .map_err(|error| error.to_string())
                        });
                    match result {
                        Ok(()) => ui.tools_status(runtime_text("maker.status.launch_requested")),
                        Err(error) => ui.tools_status(runtime_text_with_params("maker.status.launch_failed", &[("error", &error)])),
                    }
                }
                "open_control_center" => {
                    if coordinator.is_some() {
                        pending_control_switch = true;
                        ui.request_application_close();
                    } else {
                        ui.tools_status(runtime_text("maker.status.switch_requires_coordinator"));
                    }
                }
                _ => {}
            }
        }
        if ui.application_close_ready() { break 'running; }
        // A canceled close-all dialog leaves an open project. Withdraw the
        // transition so later ordinary closure cannot launch Control Center.
        if pending_control_switch && ui.application_close_cancelled() {
            pending_control_switch = false;
        }
        maker_timing("ui-frame",diagnostic_frame,ui_started);
        if let Some((source,save))=ui.take_glsl_export(){
            if save {
                let fingerprint=source.bytes().fold(14695981039346656037u64,|h,b|(h^b as u64).wrapping_mul(1099511628211));
                let result=(||->Result<std::path::PathBuf,String>{
                    let home=std::env::var_os("HOME").ok_or_else(|| runtime_text("maker.status.home_unset"))?;
                    let dir=std::path::PathBuf::from(home).join(".config/screenshaver/shaders");
                    std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
                    let path=dir.join(format!("maker_candidate_{fingerprint:016x}.glsl"));
                    std::fs::write(&path,source.as_bytes()).map_err(|e|e.to_string())?;
                    Ok(path)
                })();
                ui.glsl_export_result(match result {Ok(path)=>runtime_text_with_params("maker.status.glsl_saved", &[("path", &path.display().to_string())]),Err(e)=>runtime_text_with_params("maker.status.glsl_save_failed", &[("error", &e)])});
            } else {
                ui.glsl_export_result(match clipboard.set_clipboard_text(&source){Ok(())=>runtime_text("maker.status.glsl_copied"),Err(e)=>runtime_text_with_params("maker.status.glsl_copy_failed", &[("error", &e)])});
            }
        }
        if let Some(report)=ui.take_clipboard_request(){
            ui.clipboard_result(clipboard.set_clipboard_text(&report));
        }
        let swap_started=Instant::now();
        crate::maker_preview::trace_presentation("live swap begin");
        window.gl_swap_window();
        crate::maker_preview::trace_presentation("live swap returned");
        maker_timing("swap",diagnostic_frame,swap_started);
        maker_timing("whole-frame",diagnostic_frame,frame_started);
        std::thread::sleep(Duration::from_millis(8));
    }
    // Do not join a worker blocked inside a GPU driver call: the process must
    // remain able to exit. Dropping the sender requests shutdown when idle.
    drop(optimization_flight);
    drop(worker_tx);
    drop(worker_process_guard);
    ui.destroy();preview.destroy();operational_log(format_args!("[MAKER] normal shutdown"));Ok(pending_control_switch)
}

fn maker_timing(stage:&str,frame:u64,start:Instant){
    let elapsed=start.elapsed();
    if elapsed>=Duration::from_millis(100){
        // Preserve the first slow presentation event, then sample at most once per 5s.
        if stage=="swap" || stage=="whole-frame" {
            use std::sync::{Mutex,OnceLock};
            static LAST:OnceLock<Mutex<std::collections::HashMap<String,Instant>>>=OnceLock::new();
            if let Ok(mut last)=LAST.get_or_init(||Mutex::new(std::collections::HashMap::new())).lock(){
                if last.get(stage).is_some_and(|t|t.elapsed().as_secs()<5){return}
                last.insert(stage.to_owned(),Instant::now());
            }
        }
        crate::maker::operational_log(format_args!("[MAKER TIMING] frame={frame} stage={stage} elapsed_ms={:.1}",elapsed.as_secs_f64()*1000.0));
    }
}

// Bounded latest activation record for each rendering role. Written before GL.
pub(crate) fn record_activation(role:&str,stage:&str,graph:&Graph,source:&str,w:i32,h:i32,time:f32)->Result<(),String>{
    use std::io::Write;
    let home=std::env::var_os("HOME").ok_or_else(|| crate::manage_localization::runtime_text_or_factory_english("maker.status.home_unset"))?;
    let dir=std::path::PathBuf::from(home).join(".config/screenshaver/maker/diagnostics");
    std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    let path=dir.join(format!("latest-{role}.json"));
    let tmp=dir.join(format!("latest-{role}-{}.tmp",std::process::id()));
    let record=serde_json::json!({"stage":stage,"pid":std::process::id(),"unix_ms":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64,"width":w,"height":h,"time":time,"graph":graph_to_wire(graph),"glsl":source});
    let mut f=std::fs::File::create(&tmp).map_err(|e|e.to_string())?;
    f.write_all(&serde_json::to_vec_pretty(&record).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    f.sync_all().map_err(|e|e.to_string())?;
    std::fs::rename(tmp,path).map_err(|e|e.to_string())?;
    operational_log(format_args!("[MAKER ACTIVATION] role={role} stage={stage} revision={} size={w}x{h} time={time}",graph.revision));
    Ok(())
}

// Separate lock inode remains stable across rotation; both processes cooperate.
pub(crate) fn operational_log(args:std::fmt::Arguments<'_>){
    use std::io::Write;
    use std::os::fd::AsRawFd;
    unsafe extern "C" { fn flock(fd:i32,operation:i32)->i32; }
    let message=args.to_string();
    let result=(||->std::io::Result<()>{
        let home=std::env::var_os("HOME").ok_or_else(||std::io::Error::other("HOME not set"))?;
        let dir=std::path::PathBuf::from(home).join(".config/screenshaver");
        std::fs::create_dir_all(&dir)?;
        let lock=std::fs::OpenOptions::new().create(true).write(true).open(dir.join(".maker-log.lock"))?;
        // Nonblocking: diagnostics must never wait indefinitely on another process.
        if unsafe{flock(lock.as_raw_fd(),2|4)}!=0{return Err(std::io::Error::last_os_error())}
        let path=dir.join("maker.log");
        let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
        let clean=message.replace('\n',"\\n").replace('\r',"\\r");
        let line=format!("unix_ms={now} pid={} {clean}\n",std::process::id());
        if std::fs::metadata(&path).map(|m|m.len()).unwrap_or(0)+line.len() as u64>10*1024*1024{
            std::fs::rename(&path,dir.join("maker.log.1"))?;
        }
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path)?;
        file.write_all(line.as_bytes())?;file.flush()?;
        Ok(()) // dropping lock closes fd and releases flock
    })();
    if let Err(e)=result{eprintln!("[MAKER LOG FALLBACK] {e}: {message}");}
}
fn log_graphics(){
    for (label,key) in [("vendor",gl::VENDOR),("renderer",gl::RENDERER),("version",gl::VERSION)]{
        unsafe{let p=gl::GetString(key);if !p.is_null(){operational_log(format_args!("[MAKER GL] {label}={}",std::ffi::CStr::from_ptr(p.cast()).to_string_lossy()));}}
    }
}


/// Maker can start independently of the Effects Manager initialization path.
fn initialize_maker_localization() {
    let result = (|| -> Result<String, String> {
        let mut connection = rusqlite::Connection::open_with_flags(
            crate::locate_paths::database_path(), rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
        ).map_err(|e| e.to_string())?;
        crate::open_database::configure_connection(&connection)?;
        let version: i64 = connection.query_row("SELECT schema_version FROM schema_metadata WHERE metadata_id = 1", [], |row| row.get(0)).map_err(|e| e.to_string())?;
        if version != 4 { return Err(format!("Expected schema v004, found {version}")); }
        crate::validate_database::validate_startup(&connection)?;
        let locale = crate::language_preferences::interface_locale(&connection)?;
        crate::database_factory::synchronize_localization_catalog(&mut connection)?;
        let catalog = crate::manage_localization::load_runtime_catalog(&connection, &locale)?;
        crate::manage_localization::swap_runtime_catalog(catalog);
        Ok(locale)
    })();
    match result {
        Ok(locale) => operational_log(format_args!("[MAKER LOCALIZATION] locale={locale}")),
        Err(error) => {
            crate::manage_localization::swap_runtime_catalog(crate::manage_localization::RuntimeCatalog::default());
            operational_log(format_args!("[MAKER LOCALIZATION] English fallback: {error}"));
        }
    }
}
