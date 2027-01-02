//! Read-only audit of the effective, registered official Maker catalog.
//! This checks the graph's actual connection admission, not inferred GLSL types.
//! It is not a guarantee that every wire pair is a valid complete render graph.
use super::*;
use crate::maker_graph::Graph;
use serde_json::{json, Value};

fn input_timing(binding: Binding) -> Option<FrameRead> {
    match binding {
        Binding::Sample { timing, .. } | Binding::ImageSource { timing } => Some(timing),
        Binding::VolumeSample { .. } | Binding::MeshSample => Some(FrameRead::Current),
        _ => None,
    }
}

fn contract_json(contract: ResourceContract) -> Value {
    let physical = match contract {
        ResourceContract::RenderBuffer2D(buffer) => Some(buffer),
        ResourceContract::Volume3D | ResourceContract::Mesh3D => Some(contract.buffer()),
        _ => None,
    };
    json!({
        "family": contract.kind().identifier(),
        "type": contract.type_identifier(),
        "physical_buffer": physical.map(|b| json!({
            "payload": format!("{:?}", b.payload),
            "domain": format!("{:?}", b.domain),
            "size": match b.size {
                BufferSize::Scene => json!({"mode": "scene"}),
                BufferSize::Fixed { width, height } => json!({"mode": "fixed", "width": width, "height": height})
            }
        }))
    })
}

fn legacy_ports(ports: &[crate::maker_module::Port]) -> Vec<Value> {
    ports.iter().enumerate().map(|(slot, p)| json!({
        "slot": slot, "id": p.id, "type": p.ty, "role": p.semantic_role
    })).collect()
}

fn collect() -> Value {
    let library = crate::maker_library::get();
    let registry = active_registry();
    let mut errors = Vec::new();
    let mut rows = Vec::new();
    let mut outputs = Vec::new();
    let mut inputs = Vec::new();
    let mut active = BTreeSet::new();
    let mut family_modules = BTreeMap::<&str, BTreeSet<&str>>::new();
    let mut family_ports = BTreeMap::<&str, [usize; 2]>::new();
    let mut temporal_modules = BTreeSet::new();
    let mut alternative_pairs = 0;
    let mut terminal_count = 0;
    // Check both declarations -> registration and registration -> declaration.
    for ((id, direction), regs) in &registry.ports {
        match library.module(id) {
            Some(m) if m.trust == Trust::Official => {
                for r in regs {
                    if r.declaration.binding.direction() != *direction
                        || !pilot_declarations(m).contains(&r.declaration)
                    {
                        errors.push(format!("{id}: unexpected registry entry {:?}", r));
                    }
                }
            }
            _ => errors.push(format!("{id}: registry entry without official definition")),
        }
    }
    let mut graph = Graph::blank();
    let terminal = graph.nodes[0].id;
    // Separate nodes for source and target, even for a same-module pair.
    let modules = library.modules.values().filter(|m| m.trust == Trust::Official);
    for m in modules {
        let mut resources = Vec::new();
        let mut legacy_outputs = legacy_ports(&m.outputs);
        if let Some((source, ty)) = Node::module_callable_spec(m) {
            let slot=Node::module_callable_output_index(m).expect("callable slot");
            let descriptor=json!({"slot":slot, "id":"callable_field","type":ty,"source_slot":source});
            if slot<legacy_outputs.len(){legacy_outputs[slot]=descriptor;}else{legacy_outputs.push(descriptor);}
        }
        let legacy_inputs = legacy_ports(&m.inputs);
        let declared = pilot_declarations(m);
        if m.terminal { terminal_count += 1; }
        if (m.terminal && declared != [OUTPUT_RGB]) ||
            (m.id == "screenshaver.test.universal_test" && !declared.is_empty()) {
            errors.push(format!("{}: unexpected terminal/test resources", m.id));
        }
        let source = if declared.iter().any(|d| d.binding.direction() == Direction::Output) {
            Some(graph.add(&m.id, [0.0; 2]).expect("official producer"))
        } else { None };
        let target = if declared.iter().any(|d| d.binding.direction() == Direction::Input) {
            Some(if m.terminal { terminal } else { graph.add(&m.id, [0.0; 2]).expect("official consumer") })
        } else { None };
        for (direction, base, count) in [
            (Direction::Input, legacy_inputs.len(), Node::module_input_count(m)),
            (Direction::Output, legacy_outputs.len(), Node::module_output_count(m)),
        ] {
            let mut expected = declared.iter().filter(|d| d.binding.direction() == direction);
            for slot in 0..count {
                let ty = match direction {
                    Direction::Input => Node::module_input_type(m, slot),
                    Direction::Output => Node::module_output_type(m, slot),
                };
                if slot < base && port_at(m,direction,slot).is_none() {
                    let legacy = if direction == Direction::Input { &legacy_inputs } else { &legacy_outputs };
                    if ty != legacy[slot]["type"].as_str() {
                        errors.push(format!("{}: altered legacy {:?} slot {slot}", m.id, direction));
                    }
                    continue;
                }
                let Some(d) = expected.next() else {
                    errors.push(format!("{}: excess {:?} slot {slot}", m.id, direction)); continue;
                };
                let Some(r) = port_at(m, direction, slot) else {
                    errors.push(format!("{}: unregistered {:?} {} at {slot}", m.id, direction, d.id)); continue;
                };
                let desc = descriptor(r);
                if slot<base && (direction!=Direction::Output || crate::maker_module::reserved_resource_slot(&m.id,d.id,d.contract.type_identifier())!=Some(slot) || legacy_outputs[slot]["id"]!=d.id || legacy_outputs[slot]["type"]!=desc.ty) {
                    errors.push(format!("{}: invalid reserved resource slot {slot}",m.id));
                }
                if r.declaration != *d || r.slot != slot || port_id(m, direction, d.id) != Some(r)
                    || desc.id != d.id || ty != Some(desc.ty.as_str())
                    || desc.ty != d.contract.type_identifier() {
                    errors.push(format!("{}: inconsistent {:?} {} at {slot}", m.id, direction, d.id));
                }
                let family = d.contract.kind().identifier();
                active.insert(m.id.as_str());
                family_modules.entry(family).or_default().insert(m.id.as_str());
                family_ports.entry(family).or_default()[usize::from(direction == Direction::Output)] += 1;
                let timing = input_timing(d.binding);
                if timing == Some(FrameRead::Previous) { temporal_modules.insert(m.id.as_str()); }
                resources.push(json!({
                    "id": d.id, "name": desc.name, "slot": slot,
                    "direction": format!("{:?}", direction),
                    "contract": contract_json(d.contract),
                    "binding": format!("{:?}", d.binding),
                    "timing": timing.map(|t| format!("{:?}", t))
                }));
                match direction {
                    Direction::Input => inputs.push((m, target.unwrap(), r)),
                    Direction::Output => outputs.push((m, source.unwrap(), r)),
                }
            }
            if expected.next().is_some() || port_at(m, direction, count).is_some() {
                errors.push(format!("{}: inconsistent {:?} port count", m.id, direction));
            }
        }
        let mut alternatives = Vec::new();
        for a in 0..Node::module_input_count(m) {
            let mut seen = BTreeSet::new();
            for b in alternative_inputs(m, a).into_iter().flatten() {
                if a == b || b >= Node::module_input_count(m) || !seen.insert(b)
                    || !alternative_inputs(m, b).contains(&Some(a)) {
                    errors.push(format!("{}: invalid/asymmetric input alternative {a} -> {b}", m.id));
                }
                if a < b { alternatives.push([a,b]); alternative_pairs += 1; }
            }
        }
        rows.push(json!({
            "module_id": m.id, "name": m.name, "category": m.category, "terminal":m.terminal,
            "legacy_inputs": legacy_inputs, "legacy_outputs": legacy_outputs,
            "resources": resources, "exclusive_input_pairs": alternatives
        }));
    }
    if terminal_count != 1 { errors.push(format!("expected one terminal, found {terminal_count}")); }
    let mut admitted = 0;
    let mut rejected = 0;
    let mut wrong_timing_checks = 0;
    let mut per_output = vec![0usize;outputs.len()];
    let mut per_input = vec![0usize;inputs.len()];
    for (oi,(sm,sn,output)) in outputs.iter().enumerate() {
        for (ii,(tm,tn,input)) in inputs.iter().enumerate() {
            let expected = output.declaration.contract == input.declaration.contract;
            let actual = graph.check_connection(*sn,output.slot,*tn,input.slot).is_ok();
            if actual { admitted += 1; per_output[oi] += 1; per_input[ii] += 1; }
            else { rejected += 1; }
            if actual != expected {
                errors.push(format!("{}:{} -> {}:{} expected {expected}, admitted {actual}",
                    sm.id, output.declaration.id, tm.id, input.declaration.id));
            }
            if let Some(timing) = input_timing(input.declaration.binding) {
                let wrong = if timing == FrameRead::Current { FrameRead::Previous } else { FrameRead::Current };
                wrong_timing_checks += 1;
                if registry.validate_wire(&sm.id,output.declaration.id,&tm.id,input.declaration.id,wrong).is_ok() {
                    errors.push(format!("{}:{} -> {}:{} accepted incorrect timing",sm.id,output.declaration.id,tm.id,input.declaration.id));
                }
            }
        }
    }
    // Report uncovered endpoints explicitly. An output can intentionally be
    // staged for future consumers; do not silently classify it as operational.
    let orphans = outputs.iter().zip(per_output).filter(|(_, n)| *n == 0)
        .map(|((m,_,r),_)|json!({"module_id":m.id,"port":r.declaration.id,"direction":"Output"}))
        .chain(inputs.iter().zip(per_input).filter(|(_, n)| *n == 0)
            .map(|((m,_,r),_)|json!({"module_id":m.id,"port":r.declaration.id,"direction":"Input"})))
        .collect::<Vec<_>>();
    let families: Vec<_> = ResourceKind::ALL.into_iter().map(|kind| {
        let id = kind.identifier();
        let [ins, outs] = family_ports.get(id).copied().unwrap_or_default();
        if ins == 0 || outs == 0 { errors.push(format!("{id}: family has no producer or consumer")); }
        json!({"family":id,"modules":family_modules.get(id).map_or(0,BTreeSet::len),"inputs":ins,"outputs":outs})
    }).collect();
    json!({
        "schema_version":1,
        "official_modules":rows.len(), "dock_modules":rows.len()-terminal_count,
        "modules_with_resources":active.len(), "temporal_input_modules":temporal_modules.len(),
        "resource_inputs":inputs.len(),"resource_outputs":outputs.len(),
        "families":families, "exclusive_input_pairs_checked":alternative_pairs,
        "wire_pairs_admitted":admitted,"wire_pairs_rejected":rejected,
        "wrong_timing_checks":wrong_timing_checks,"unpaired_endpoints":orphans,
        "errors":errors,"modules":rows
    })
}

pub(crate) fn run() -> Result<bool, String> {
    crate::maker_library::initialize_official()?;
    let errors = &crate::maker_library::get().errors;
    if !errors.is_empty() { return Err(format!("official module load errors: {}",errors.join("; "))); }
    let report = collect();
    println!("{}", serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);
    Ok(report["errors"].as_array().is_some_and(Vec::is_empty))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn official_catalog_resource_contract_matrix() {
        let _ = crate::maker_library::initialize();
        let report = collect();
        assert_eq!(report["errors"],json!([]),"{:#}",report["errors"]);
        assert_eq!(report["official_modules"],json!(791));
        assert_eq!(report["dock_modules"],json!(790));
        assert!(report["wire_pairs_admitted"].as_u64().unwrap() > 0);
        assert!(report["wire_pairs_rejected"].as_u64().unwrap() > 0);
        assert!(report["wrong_timing_checks"].as_u64().unwrap() > 0);
        eprintln!("MAKER_PORT_AUDIT {}", json!({
            "families":report["families"],"modules":report["modules_with_resources"],
            "unpaired":report["unpaired_endpoints"],"admitted":report["wire_pairs_admitted"],
            "rejected":report["wire_pairs_rejected"]
        }));
    }
}
