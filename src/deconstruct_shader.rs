//! Read-only inspection of native Maker shader exports.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::maker_graph::Graph;
use crate::maker_module::Module;

const GRAPH_PREFIX: &str = "// Screenshaver-Maker-Graph-v1: ";
const MAX_SOURCE_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct RecordedGraph {
    nodes: Vec<RecordedNode>,
    connections: Vec<RecordedConnection>,
}

#[derive(Serialize, Deserialize)]
struct RecordedNode {
    id: u64,
    module_id: String,
    name: String,
}

#[derive(Serialize, Deserialize)]
struct RecordedPort {
    node: u64,
    id: String,
    name: String,
    ty: String,
}

#[derive(Serialize, Deserialize)]
struct RecordedConnection {
    from: RecordedPort,
    to: RecordedPort,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    callable_output_id: Option<String>,
}

pub(crate) fn export_comment(graph: &Graph) -> Result<String, String> {
    let reachable = graph.output_reachable_ids();
    let nodes = graph.nodes.iter().filter(|node| reachable.contains(&node.id)).map(|node| {
        RecordedNode {
            id: node.id,
            module_id: node.module_id.clone(),
            name: node.definition().name.clone(),
        }
    }).collect();
    let mut connections = Vec::new();
    for edge in graph.connections.iter().filter(|edge| {
        reachable.contains(&edge.from) && reachable.contains(&edge.to)
    }) {
        let source = graph.node(edge.from).ok_or("Missing export source node")?;
        let target = graph.node(edge.to).ok_or("Missing export target node")?;
        let output = source.output_port(edge.from_port).ok_or("Missing export source port")?;
        let input = target.input_port(edge.to_port).ok_or("Missing export target port")?;
        let callable_output_id = if source.callable_output_index() == Some(edge.from_port) {
            source.callable_spec().map(|(index, _)| source.definition().outputs[index].id.clone())
        } else {
            None
        };
        connections.push(RecordedConnection {
            from: RecordedPort { node: source.id, id: output.id, name: output.name, ty: output.ty },
            to: RecordedPort { node: target.id, id: input.id, name: input.name, ty: input.ty },
            callable_output_id,
        });
    }
    let json = serde_json::to_string(&RecordedGraph { nodes, connections }).map_err(|e| e.to_string())?;
    let json = json.replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
    Ok(format!("{GRAPH_PREFIX}{json}\n"))
}

fn recorded(source: &str) -> Result<Option<RecordedGraph>, String> {
    let mut records = source.lines().filter_map(|line| line.trim_start().strip_prefix(GRAPH_PREFIX));
    let Some(record) = records.next() else { return Ok(None) };
    if records.next().is_some() {
        return Err("Shader contains multiple Maker graph records".into());
    }
    let graph: RecordedGraph = serde_json::from_str(record)
        .map_err(|error| format!("Invalid Maker graph record: {error}"))?;
    let ids: BTreeSet<_> = graph.nodes.iter().map(|node| node.id).collect();
    if ids.len() != graph.nodes.len() || graph.connections.iter().any(|edge| {
        !ids.contains(&edge.from.node) || !ids.contains(&edge.to.node)
    }) {
        return Err("Maker graph record has duplicate node IDs or dangling connections".into());
    }
    Ok(Some(graph))
}

fn print_recorded(graph: RecordedGraph) {
    println!("Maker project wiring (recorded when the shader was exported)");
    println!("Modules in the graph:");
    let names: BTreeMap<_, _> = graph.nodes.iter().map(|node| (node.id, node.name.as_str())).collect();
    for node in &graph.nodes {
        println!("  {} (node {})", node.name.escape_debug(), node.id);
    }
    println!("Connect these ports:");
    for edge in &graph.connections {
        println!(
            "  {} (node {}) / {} -> {} (node {}) / {}",
            names[&edge.from.node].escape_debug(), edge.from.node, edge.from.name.escape_debug(),
            names[&edge.to.node].escape_debug(), edge.to.node, edge.to.name.escape_debug(),
        );
        if let Some(output) = &edge.callable_output_id {
            println!("    The field samples the scalar output '{}'.", output.escape_debug());
        }
    }
    if graph.connections.is_empty() {
        println!("  No wires were recorded.");
    }
}

fn legacy_names(source: &str) -> Vec<(&str, &str)> {
    source.lines().skip_while(|line| line.trim() != "* Maker modules used to create this shader:")
        .skip(1).take_while(|line| !line.contains("*/")).filter_map(|line| {
        let (name, credit) = line.strip_prefix(" * ")?.split_once(" — Created by: ")?;
        let creator = credit.split(" — Creator Email: ").next()?.trim();
        Some((name.trim(), creator))
    }).collect()
}

/// Native Maker assignments identify an output index, not the target input
/// expression. Keep the dependency evidence separate from recorded wires.
fn legacy_dependencies(source: &str) -> Vec<(usize, String, String)> {
    let assignment = regex::Regex::new(r"^\s*(?:(?:float|vec[234])\s+)?(v[0-9]+_p[0-9]+|fragColor)\s*=([^;]+);")
        .expect("constant expression");
    let references = regex::Regex::new(r"\bv[0-9]+_p[0-9]+\b").expect("constant expression");
    let mut dependencies = Vec::new();
    for (line_no, line) in source.lines().enumerate() {
        let Some(parts) = assignment.captures(line) else { continue };
        let target = &parts[1];
        let upstream: BTreeSet<_> = references.find_iter(&parts[2]).map(|v| v.as_str()).collect();
        dependencies.extend(upstream.into_iter().filter(|name| *name != target)
            .map(|name| (line_no + 1, name.to_owned(), target.to_owned())));
    }
    dependencies
}

fn match_output_template(
    module: &crate::maker_module::Module,
    template: &str,
    node: &str,
    expression: &str,
    placeholders: &regex::Regex,
) -> Option<Vec<(String, String)>> {
    let compact = |text: &str| text.chars().filter(|c| !c.is_ascii_whitespace()).collect::<String>();
    let template = compact(template);
    let mut pattern = String::from("^");
    let mut bindings = Vec::new();
    let mut end = 0;
    let mut has_node_parameter = false;
    for token in placeholders.captures_iter(&template) {
        let matched = token.get(0)?;
        pattern.push_str(&regex::escape(&template[end..matched.start()]));
        let id = token.get(1)?.as_str();
        if let Some(port) = module.inputs.iter().find(|port| port.id == id) {
            let input_pattern = match port.ty.as_str() {
                "field2d" => r"maker_field2d_[0-9]+_[0-9]+",
                "field3d" => r"maker_callable_[0-9]+_[0-9]+",
                _ => r"v[0-9]+_p[0-9]+",
            };
            let default = regex::escape(&compact(&port.default));
            pattern.push_str(&format!("({input_pattern}|{default})"));
            bindings.push((id, compact(&port.default)));
        } else if module.parameters.iter().any(|param| param.id == id) {
            pattern.push_str(&regex::escape(&format!("u_n{node}_{id}")));
            has_node_parameter = true;
        } else {
            return None;
        }
        end = matched.end();
    }
    // A parameterized expression carries the node ID. A parameter-free
    // expression can instead be identified by its module-defined helper.
    // Generic expressions and passthroughs still need stronger evidence.
    if !has_node_parameter {
        let (function, _) = template.split_once('(')?;
        if !function.starts_with("maker_") || !module.helpers.lines().any(|line| {
            let Some((declaration, _)) = line.split_once('(') else { return false };
            let mut words = declaration.split_ascii_whitespace();
            matches!(words.next(), Some("float" | "vec2" | "vec3" | "vec4"))
                && words.next() == Some(function) && words.next().is_none()
        }) {
            return None;
        }
    }
    pattern.push_str(&regex::escape(&template[end..]));
    pattern.push('$');
    let regex = regex::Regex::new(&pattern).ok()?;
    let expression = compact(expression);
    let captures = regex.captures(&expression)?;
    let mut inputs = std::collections::BTreeMap::new();
    for (index, (id, default)) in bindings.into_iter().enumerate() {
        let value = captures.get(index + 1)?.as_str();
        let binding = (value, value == default);
        if inputs.insert(id, binding).is_some_and(|previous| previous != binding) {
            return None;
        }
    }
    Some(inputs.into_iter().filter(|(_, (_, is_default))| !is_default)
        .map(|(id, (value, _))| (id.to_owned(), value.to_owned())).collect())
}

struct InferredWire {
    line: usize,
    from: String,
    to_value: String,
    to: String,
}

fn describe_source(
    value: &str,
    nodes: &BTreeMap<String, &Module>,
    matched_outputs: &BTreeSet<String>,
) -> String {
    for (prefix, port) in [("maker_field2d_", "Field 2D"), ("maker_callable_", "Field 3D")] {
        if let Some((node, _)) = value.strip_prefix(prefix).and_then(|rest| rest.split_once('_')) {
            return match nodes.get(node) {
                Some(module) => format!("{} (node {node}) / {port}", module.name.escape_debug()),
                None => format!("{port} from node {node} (module uncertain)"),
            };
        }
    }
    if let Some((node, port)) = value.strip_prefix('v').and_then(|rest| rest.split_once("_p")) {
        if let Some(module) = nodes.get(node).filter(|_| matched_outputs.contains(value)) {
            if let Some(output) = port.parse::<usize>().ok().and_then(|index| module.outputs.get(index)) {
                return format!("{} (node {node}) / {}", module.name.escape_debug(), output.name.escape_debug());
            }
        }
        return format!("Node {node}, output index {port} (port name uncertain)");
    }
    value.to_owned()
}

fn print_legacy_recipe(source: &str, modules: &[&Module], dependencies: &[(usize, String, String)]) {
    let assignment = regex::Regex::new(r"^\s*(?:float|vec[234])\s+v([0-9]+)_p([0-9]+)\s*=([^;]+);")
        .expect("constant expression");
    let placeholders = regex::Regex::new(r"\{([a-zA-Z_][a-zA-Z0-9_]*)\}").expect("constant expression");
    let declarations = regex::Regex::new(r"^\s*(?:uniform|const)\s+(?:float|vec3)\s+u_n([0-9]+)_([A-Za-z_][A-Za-z0-9_]*)\s*[=;]")
        .expect("constant expression");
    let terminal = regex::Regex::new(r"^\s*fragColor\s*=\s*vec4\(clamp\((v[0-9]+_p[0-9]+),\s*0\.0,\s*1\.0\),\s*1\.0\);")
        .expect("constant expression");
    let mut params = BTreeMap::<&str, BTreeSet<&str>>::new();
    for line in source.lines() {
        if let Some(parts) = declarations.captures(line) {
            let node = parts.get(1).expect("node capture").as_str();
            let param = parts.get(2).expect("parameter capture").as_str();
            params.entry(node).or_default().insert(param);
        }
    }

    // A complete, uniquely matched set of exported parameter names also
    // identifies nodes that appear only inside callable sampling functions.
    let mut nodes = BTreeMap::new();
    for (node, names) in params {
        let mut matching = modules.iter().copied().filter(|module| {
            module.parameters.len() == names.len()
                && module.parameters.iter().all(|param| names.contains(param.id.as_str()))
        });
        if let Some(module) = matching.next() {
            if matching.next().is_none() {
                nodes.insert(node.to_owned(), module);
            }
        }
    }
    let mut wires = Vec::new();
    let mut matched_outputs = BTreeSet::new();
    for (index, line) in source.lines().enumerate() {
        let line_no = index + 1;
        if let Some(parts) = terminal.captures(line) {
            wires.push(InferredWire {
                line: line_no, from: parts[1].to_owned(), to_value: "fragColor".into(),
                to: "Output Color / Color".into(),
            });
            continue;
        }
        let Some(parts) = assignment.captures(line) else { continue };
        let Ok(output) = parts[2].parse::<usize>() else { continue };
        let node = &parts[1];
        let mut matching = modules.iter().copied().filter_map(|module| {
            let template = module.glsl_outputs.get(output)?;
            let bindings = match_output_template(module, template, node, &parts[3], &placeholders)?;
            Some((module, bindings))
        });
        let Some((module, bindings)) = matching.next() else { continue };
        if matching.next().is_some() || nodes.get(node).is_some_and(|other| other.id != module.id) {
            continue;
        }
        nodes.insert(node.to_owned(), module);
        matched_outputs.insert(format!("v{node}_p{output}"));
        for (input, value) in bindings {
            let label = module.inputs.iter().find(|port| port.id == input)
                .map_or(input.as_str(), |port| port.name.as_str());
            wires.push(InferredWire {
                line: line_no, from: value, to_value: format!("v{node}_p{output}"),
                to: format!("{} (node {node}) / {}", module.name.escape_debug(), label.escape_debug()),
            });
        }
    }

    // Multiple output expressions can supply evidence for the same input.
    let mut seen = BTreeSet::new();
    println!("Suggested wiring (inferred from the shader):");
    for wire in &wires {
        if seen.insert((&wire.from, &wire.to)) {
            println!("  {} -> {}  (line {})", describe_source(&wire.from, &nodes, &matched_outputs), wire.to, wire.line);
        }
    }
    if wires.is_empty() {
        println!("  No named connections could be inferred.");
    }
    let covered: BTreeSet<_> = wires.iter().map(|wire| (wire.from.as_str(), wire.to_value.as_str())).collect();
    let remaining = dependencies.iter().filter(|(_, from, to)| {
        !covered.contains(&(from.as_str(), to.as_str()))
    }).collect::<Vec<_>>();
    if !remaining.is_empty() {
        println!("Other source references (input ports uncertain):");
        for (line, from, to) in remaining {
            println!("  line {line}: {from} -> {to}");
        }
    }
    println!("If you have the original Maker project, re-export it to record the exact wiring.");
}

pub(crate) fn run(path: &Path) -> Result<(), String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(MAX_SOURCE_BYTES + 1).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
    if bytes.len() as u64 > MAX_SOURCE_BYTES {
        return Err("Shader exceeds the 16 MiB inspection limit".into());
    }
    let source = String::from_utf8(bytes).map_err(|error| error.to_string())?;
    if let Some(graph) = recorded(&source)? {
        print_recorded(graph);
        return Ok(());
    }
    let names = legacy_names(&source);
    let native_header = source.contains(" * Created using Screenshaver Maker");
    let dependencies = legacy_dependencies(&source);
    if !native_header && dependencies.is_empty() {
        println!("No native Maker evidence found. Third-party module suggestions are pending.");
        return Ok(());
    }
    let mut resolved = Vec::new();
    if !names.is_empty() {
        crate::maker_library::initialize()?;
        let library = crate::maker_library::get();
        println!("Modules listed by the original export ({}):", names.len());
        for (name, creator) in names {
            let matches: Vec<_> = library.modules.values()
                .filter(|module| module.name == name && module.created_by == creator).collect();
            match matches.as_slice() {
                [module] => {
                    println!("  {}", name.escape_debug());
                    if !resolved.iter().any(|other: &&crate::maker_module::Module| other.id == module.id) {
                        resolved.push(*module);
                    }
                }
                [] => println!("  {} (module unavailable)", name.escape_debug()),
                _ => println!("  {} (multiple catalog matches)", name.escape_debug()),
            }
        }
    } else {
        println!("No Maker module list was found in the source header.");
    }
    print_legacy_recipe(&source, &resolved, &dependencies);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_distinct_instances_and_callable_scalar() {
        let source = concat!(
            "#version 330 core\n// Screenshaver-Maker-Graph-v1: ",
            r#"{"nodes":[{"id":7,"module_id":"x.field","name":"Field"},{"id":9,"module_id":"x.field","name":"Field"}],"connections":[{"from":{"node":7,"id":"callable_field","name":"Field 3D","ty":"field3d"},"to":{"node":9,"id":"field","name":"Field","ty":"field3d"},"callable_output_id":"distance"}]}"#,
        );
        let graph = recorded(source).unwrap().unwrap();
        assert_eq!(graph.nodes.len(), 2);
        assert_eq!(graph.connections[0].from.node, 7);
        assert_eq!(graph.connections[0].to.node, 9);
        assert_eq!(graph.connections[0].callable_output_id.as_deref(), Some("distance"));
    }

    #[test]
    fn legacy_report_preserves_repeated_module_names_and_partial_dependencies() {
        let source = "/*\n * Created using Screenshaver Maker\n * Maker modules used to create this shader:\n * Sphere — Created by: Screenshaver\n * Sphere — Created by: Screenshaver\n */\n  vec3 v8_p0=mix(v2_p0,v4_p0,0.5);\n  fragColor=vec4(v8_p0,1.0);\n";
        assert!(recorded(source).unwrap().is_none());
        assert_eq!(legacy_names(source), vec![("Sphere", "Screenshaver"); 2]);
        let wires = legacy_dependencies(source);
        assert_eq!(wires[0], (7, "v2_p0".into(), "v8_p0".into()));
        assert_eq!(wires[2], (8, "v8_p0".into(), "fragColor".into()));
    }

    #[test]
    fn parameter_free_helper_identifies_smooth_hsv_value_port() {
        use crate::maker_module::{Module, Trust};
        let smooth = Module::parse(
            include_str!("../assets/maker/modules/color/smooth_hsv_color.smmod"),
            Trust::Official,
        ).unwrap();
        let placeholders = regex::Regex::new(r"\{([a-zA-Z_][a-zA-Z0-9_]*)\}").unwrap();
        let bindings = match_output_template(
            &smooth, &smooth.glsl_outputs[0], "22",
            "maker_smooth_hsv_color(maker_uv.x,1.0,v61_p2)", &placeholders,
        );
        assert_eq!(bindings, Some(vec![("value".into(), "v61_p2".into())]));
        assert!(match_output_template(&smooth, "{value}", "22", "v61_p2", &placeholders).is_none());
        assert!(match_output_template(
            &smooth, &smooth.glsl_outputs[0], "22",
            "maker_other(maker_uv.x,1.0,v61_p2)", &placeholders,
        ).is_none());
    }

    #[test]
    fn native_export_round_trip_records_callable_wire_and_omits_orphans() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let terminal = graph.nodes[0].id;
        let sphere = graph.add("screenshaver.fields.procedural_radial_ray_field", [0.0, 0.0]).unwrap();
        let orphan = graph.add("screenshaver.fields.procedural_radial_ray_field", [0.0, 0.0]).unwrap();
        let march = graph.add("screenshaver.geometry.height_field_normal_2d", [0.0, 0.0]).unwrap();
        let callable = graph.node(sphere).unwrap().output_count() - 1;
        graph.connect(sphere, callable, march, 0).unwrap();
        graph.connect(march, 0, terminal, 0).unwrap();

        use crate::maker_compiler::{ExportFormat, fragment_source, fragment_source_for_file_export};
        assert!(!fragment_source(&graph).unwrap().contains(GRAPH_PREFIX));
        let shader = fragment_source_for_file_export(&graph, "", ExportFormat::Native).unwrap();
        assert!(shader.starts_with("#version 330 core\n"));
        let graph = recorded(&shader).unwrap().unwrap();
        assert_eq!(graph.nodes.len(), 3);
        assert!(graph.nodes.iter().all(|node| node.id != orphan));
        assert_eq!(graph.connections.len(), 2);
        let wire = graph.connections.iter().find(|edge| edge.from.node == sphere).unwrap();
        assert_eq!(wire.from.id, "callable_field");
        assert_eq!(wire.callable_output_id.as_deref(), Some("field"));
        assert_eq!(wire.to.node, march);
        assert_eq!(wire.to.id, "field");
    }

    #[test]
    fn malformed_graph_is_reported() {
        assert!(recorded("// Screenshaver-Maker-Graph-v1: {").is_err());
    }
}
