//! Screenshaver Maker: typed node-graph workspace (Batch 03).
use std::{sync::Arc, time::Instant};
#[path = "maker_optimization_ui.rs"]
mod optimization_ui;
use optimization_ui::{OptimizationJob,OptimizationUi};
use sdl2::{event::Event, mouse::MouseButton};

use crate::maker_graph::{Connection, Graph, NodeId};
use crate::maker_compiler::{ExportFormat, FRACTURED_DIELECTRIC, GRAVITATIONAL_BENDING, INTERNAL_REFLECTION, LIT_VOLUMETRIC_FOG};
#[path = "maker_routing.rs"]
mod maker_routing;
#[path = "maker_color_harmony.rs"]
mod maker_color_harmony;
use maker_color_harmony::Harmony;
use maker_routing::{Box2, PortPair, Routes};
use std::collections::{BTreeMap,HashMap,hash_map::RandomState};
use std::hash::BuildHasher;
use serde_json::Value;
use crate::maker_module::{Module, Trust};
use crate::maker_library;
use crate::manage_localization::runtime_text_or_factory_english;

const MAKER_BRANDING_IMAGE: &[u8] = include_bytes!("../assets/screenshaver-splash.png");

const MAKER_MENU_ICON_RGBA: [u8; 1936] = [
    62, 1, 0, 192, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 142, 3, 0, 198, 130, 3, 0, 202, 53, 1, 0, 229, 40, 1, 0, 235, 37, 0, 0, 214, 142, 18, 0, 198, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 255, 32, 0, 255, 229, 29, 0, 255, 39, 5, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 40, 5, 0, 235, 142, 33, 0, 198, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 255, 60, 0, 255, 229, 54, 0, 255, 39, 9, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 77, 19, 0, 220, 142, 48, 0, 198, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 255, 87, 0, 255, 232, 79, 0, 255, 42, 14, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 99, 34, 0, 255, 140, 48, 0, 198, 142, 64, 0, 198, 255, 115, 0, 255, 255, 115, 0, 255, 255, 115, 0, 255, 255, 115, 0, 255, 255, 115, 0, 255, 255, 115, 0, 255, 255, 115, 0, 255, 255, 115, 0, 255, 255, 115, 0, 255, 255, 115, 0, 255, 255, 115, 0, 255, 255, 115, 0, 255, 255, 115, 0, 255, 232, 105, 0, 255, 42, 19, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 99, 45, 0, 255, 253, 114, 0, 255, 142, 64, 0, 198, 142, 79, 0, 198, 255, 141, 0, 255, 255, 141, 0, 255, 255, 141, 0, 255, 255, 141, 0, 255, 255, 141, 0, 255, 255, 141, 0, 255, 255, 141, 0, 255, 255, 141, 0, 255, 255, 141, 0, 255, 255, 141, 0, 255, 255, 141, 0, 255, 255, 141, 0, 255, 232, 128, 0, 255, 42, 23, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 99, 55, 0, 255, 253, 140, 0, 255, 255, 141, 0, 255, 142, 79, 0, 198, 142, 94, 0, 198, 255, 168, 0, 255, 255, 168, 0, 255, 255, 168, 0, 255, 255, 168, 0, 255, 255, 168, 0, 255, 255, 168, 0, 255, 255, 168, 0, 255, 255, 168, 0, 255, 255, 168, 0, 255, 255, 168, 0, 255, 255, 168, 0, 255, 232, 153, 0, 255, 42, 28, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 99, 65, 0, 255, 253, 167, 0, 255, 255, 168, 0, 255, 255, 168, 0, 255, 142, 94, 0, 198, 142, 108, 0, 198, 255, 194, 0, 255, 255, 194, 0, 255, 255, 194, 0, 255, 255, 194, 0, 255, 255, 194, 0, 255, 255, 194, 0, 255, 255, 194, 0, 255, 255, 194, 0, 255, 255, 194, 0, 255, 255, 194, 0, 255, 232, 177, 0, 255, 42, 32, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 99, 75, 0, 255, 253, 192, 0, 255, 255, 194, 0, 255, 255, 194, 0, 255, 255, 194, 0, 255, 142, 108, 0, 198, 142, 124, 0, 198, 255, 221, 0, 255, 255, 221, 0, 255, 255, 221, 0, 255, 255, 221, 0, 255, 255, 221, 0, 255, 255, 221, 0, 255, 255, 221, 0, 255, 255, 221, 0, 255, 255, 221, 0, 255, 232, 201, 0, 255, 42, 36, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 99, 86, 0, 255, 253, 219, 0, 255, 255, 221, 0, 255, 255, 221, 0, 255, 255, 221, 0, 255, 255, 221, 0, 255, 142, 124, 0, 198, 138, 134, 0, 198, 248, 241, 0, 255, 248, 241, 0, 255, 248, 241, 0, 255, 248, 241, 0, 255, 248, 241, 0, 255, 248, 241, 0, 255, 248, 241, 0, 255, 248, 241, 0, 255, 226, 219, 0, 255, 41, 40, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 67, 65, 0, 255, 246, 239, 0, 255, 248, 241, 0, 255, 248, 241, 0, 255, 248, 241, 0, 255, 248, 241, 0, 255, 248, 241, 0, 255, 138, 134, 0, 198, 118, 133, 0, 198, 213, 238, 0, 255, 213, 238, 0, 255, 213, 238, 0, 255, 213, 238, 0, 255, 213, 238, 0, 255, 213, 238, 0, 255, 213, 238, 0, 255, 194, 217, 0, 255, 35, 39, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 6, 7, 0, 255, 150, 168, 0, 255, 213, 238, 0, 255, 213, 238, 0, 255, 213, 238, 0, 255, 213, 238, 0, 255, 213, 238, 0, 255, 118, 133, 0, 198, 99, 131, 0, 198, 178, 235, 0, 255, 178, 235, 0, 255, 178, 235, 0, 255, 178, 235, 0, 255, 178, 235, 0, 255, 178, 235, 0, 255, 162, 214, 0, 255, 29, 39, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 4, 6, 0, 255, 124, 163, 0, 255, 178, 235, 0, 255, 178, 235, 0, 255, 178, 235, 0, 255, 178, 235, 0, 255, 99, 131, 0, 198, 80, 129, 0, 198, 143, 231, 0, 255, 143, 231, 0, 255, 143, 231, 0, 255, 143, 231, 0, 255, 143, 231, 0, 255, 130, 210, 0, 255, 24, 38, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 56, 90, 0, 255, 38, 61, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 3, 5, 0, 255, 99, 160, 0, 255, 143, 231, 0, 255, 143, 231, 0, 255, 143, 231, 0, 255, 80, 129, 0, 198, 59, 126, 0, 198, 108, 228, 0, 255, 108, 228, 0, 255, 108, 228, 0, 255, 108, 228, 0, 255, 98, 207, 0, 255, 18, 38, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 42, 89, 0, 255, 107, 226, 0, 255, 88, 186, 0, 255, 1, 3, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 3, 5, 0, 255, 75, 158, 0, 255, 108, 228, 0, 255, 108, 228, 0, 255, 59, 126, 0, 198, 40, 125, 0, 198, 73, 224, 0, 255, 73, 224, 0, 255, 73, 224, 0, 255, 66, 204, 0, 255, 12, 37, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 28, 87, 0, 255, 72, 222, 0, 255, 73, 224, 0, 255, 73, 224, 0, 255, 28, 87, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 2, 5, 0, 255, 51, 155, 0, 255, 73, 224, 0, 255, 40, 125, 0, 198, 28, 118, 15, 198, 52, 214, 29, 255, 52, 214, 29, 255, 47, 195, 26, 255, 9, 35, 5, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 20, 83, 11, 255, 52, 212, 29, 255, 52, 214, 29, 255, 52, 214, 29, 255, 52, 214, 29, 255, 48, 196, 26, 255, 3, 12, 2, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 1, 5, 1, 255, 36, 149, 20, 255, 28, 118, 15, 198, 18, 113, 35, 198, 33, 203, 62, 255, 30, 185, 56, 255, 5, 33, 10, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 13, 79, 24, 255, 33, 201, 62, 255, 33, 203, 62, 255, 33, 203, 62, 255, 33, 203, 62, 255, 33, 203, 62, 255, 33, 203, 62, 255, 17, 107, 33, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 1, 5, 1, 255, 15, 85, 27, 209, 8, 107, 53, 198, 13, 175, 86, 255, 2, 32, 16, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 5, 75, 37, 255, 14, 190, 94, 255, 14, 192, 95, 255, 14, 192, 95, 255, 14, 192, 95, 255, 14, 192, 95, 255, 14, 192, 95, 255, 14, 192, 95, 255, 14, 186, 92, 255, 2, 24, 12, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 2, 31, 16, 235, 0, 90, 67, 201, 0, 29, 21, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 68, 50, 255, 0, 175, 129, 255, 0, 176, 130, 255, 0, 176, 130, 255, 0, 176, 130, 255, 0, 176, 130, 255, 0, 176, 130, 255, 0, 176, 130, 255, 0, 176, 130, 255, 0, 176, 130, 255, 0, 117, 87, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 28, 21, 235, 0, 31, 37, 229, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 58, 68, 255, 0, 143, 169, 255, 0, 144, 170, 255, 0, 144, 170, 255, 0, 144, 170, 255, 0, 144, 170, 255, 0, 144, 170, 255, 0, 144, 170, 255, 0, 144, 170, 255, 0, 144, 170, 255, 0, 144, 170, 255, 0, 144, 170, 255, 0, 35, 41, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 23, 27, 235, 0, 17, 34, 235, 0, 0, 0, 255, 0, 0, 0, 255, 0, 45, 84, 255, 0, 113, 208, 255, 0, 113, 209, 255, 0, 113, 209, 255, 0, 113, 209, 255, 0, 113, 209, 255, 0, 113, 209, 255, 0, 113, 209, 255, 0, 113, 209, 255, 0, 113, 209, 255, 0, 113, 209, 255, 0, 113, 209, 255, 0, 113, 209, 255, 0, 91, 169, 255, 0, 1, 2, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 17, 34, 235, 0, 15, 45, 206, 0, 13, 40, 235, 0, 24, 74, 221, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 45, 138, 198, 0, 23, 72, 222, 0, 13, 40, 235, 0, 13, 40, 235, 0, 13, 40, 235, 0, 10, 30, 220
];



// Maker's last *run* range belongs to application state, not a .smprj or
// the canonical discovery checkpoint. Preserve every unrelated Maker JSON field.
const MAKER_DEFAULT_MIN_WIRES:usize=2;
const MAKER_DEFAULT_MAX_WIRES:usize=5;

fn maker_state_path()->Option<std::path::PathBuf>{
    Some(std::path::PathBuf::from(std::env::var_os("HOME")?)
        .join(".config/screenshaver/maker/state.json"))
}

// Preview height is application UI state, never part of a .smprj graph.
fn maker_saved_preview_height()->Option<f32>{
    let path=maker_state_path()?;
    let contents=std::fs::read_to_string(path).ok()?;
    let root:serde_json::Value=serde_json::from_str(&contents).ok()?;
    let height=root.pointer("/maker/ui/live_preview_height")?.as_f64()? as f32;
    (height.is_finite() && (120.0..=10000.0).contains(&height)).then_some(height)
}

fn maker_save_preview_height(height:f32)->Result<(),String>{
    if !height.is_finite() || height<120.0 {return Err("Invalid preview height".into());}
    let path=maker_state_path().ok_or("HOME is not set")?;
    let parent=path.parent().ok_or("Invalid Maker state path")?;
    std::fs::create_dir_all(parent).map_err(|e|e.to_string())?;
    let mut root=match std::fs::read_to_string(&path){
        Ok(contents)=>serde_json::from_str::<serde_json::Value>(&contents)
            .map_err(|e|format!("Maker state JSON is invalid; not overwriting: {e}"))?,
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>serde_json::json!({}),
        Err(e)=>return Err(e.to_string()),
    };
    let maker=root.as_object_mut().ok_or("Maker state root is not an object")?
        .entry("maker").or_insert_with(||serde_json::json!({}));
    let ui=maker.as_object_mut().ok_or("Maker state 'maker' is not an object")?
        .entry("ui").or_insert_with(||serde_json::json!({}));
    ui.as_object_mut().ok_or("Maker state 'maker.ui' is not an object")?
        .insert("live_preview_height".into(),serde_json::json!(height));
    let bytes=serde_json::to_vec_pretty(&root).map_err(|e|e.to_string())?;
    use std::io::Write;
    let mut temporary=None;
    for attempt in 0..16u32 {
        let candidate=parent.join(format!(".state.json.tmp-{}-{attempt}.tmp",std::process::id()));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&candidate){
            Ok(file)=>{temporary=Some((candidate,file));break},
            Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
            Err(e)=>return Err(e.to_string()),
        }
    }
    let (temp_path,mut file)=temporary.ok_or("Unable to allocate Maker state temporary file")?;
    let result=(||->Result<(),String>{
        file.write_all(&bytes).map_err(|e|e.to_string())?;
        file.sync_all().map_err(|e|e.to_string())?;
        drop(file);
        std::fs::rename(&temp_path,&path).map_err(|e|e.to_string())?;
        Ok(())
    })();
    if result.is_err(){let _=std::fs::remove_file(&temp_path);}
    result
}

fn maker_last_discovery_settings()->(usize,usize,usize,usize){
    let fallback=(MAKER_DEFAULT_MIN_WIRES,MAKER_DEFAULT_MAX_WIRES,DEFAULT_MAX_ENUMERATIONS,DEFAULT_MAX_CANDIDATES);
    let Some(path)=maker_state_path() else{return fallback};
    let Ok(contents)=std::fs::read_to_string(&path) else{return fallback};
    let Ok(root)=serde_json::from_str::<serde_json::Value>(&contents) else{
        crate::maker::operational_log(format_args!("[MAKER STATE] Invalid Maker state JSON; using wire defaults"));
        return fallback;
    };
    let Some(range)=root.pointer("/maker/discovery") else{return fallback};
    let (Some(min),Some(max))=(range["min_wire_connections"].as_u64(),range["max_wire_connections"].as_u64()) else{return fallback};
    if !(2..=25).contains(&min) || !(2..=25).contains(&max) || min>max {return fallback}
    // Validate against the actual selectable values; older state files without
    // these keys retain the existing defaults independently.
    let enumerations=range["max_enumerations"].as_u64()
        .and_then(|n|usize::try_from(n).ok())
        .filter(|n|[10_000,25_000,50_000,100_000].contains(n))
        .unwrap_or(DEFAULT_MAX_ENUMERATIONS);
    let candidates=range["max_glsl_candidates"].as_u64()
        .and_then(|n|usize::try_from(n).ok())
        .filter(|n|[100,250,500,1_000].contains(n))
        .unwrap_or(DEFAULT_MAX_CANDIDATES);
    (min as usize,max as usize,enumerations,candidates)
}

fn maker_last_discovery_scope()->DiscoveryScope{
    maker_state_path().and_then(|p|std::fs::read_to_string(p).ok())
        .and_then(|s|serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|root|root.pointer("/maker/discovery/connection_scope")
            .and_then(|scope|scope.as_str()).map(DiscoveryScope::from_storage))
        .unwrap_or(DiscoveryScope::Conventional)
}

fn maker_save_discovery_settings(min:usize,max:usize,enumerations:usize,candidates:usize,scope:DiscoveryScope)->Result<(),String>{
    if !(2..=25).contains(&min) || !(2..=25).contains(&max) || min>max {
        return Err("Invalid Maker wire-connection range".into());
    }
    if ![10_000,25_000,50_000,100_000].contains(&enumerations)
        || ![100,250,500,1_000].contains(&candidates) {
        return Err("Invalid Maker discovery limits".into());
    }
    let path=maker_state_path().ok_or("HOME is not set")?;
    let parent=path.parent().ok_or("Invalid Maker state path")?;
    std::fs::create_dir_all(parent).map_err(|e|e.to_string())?;
    // Read at write time to retain any other Maker state fields.
    // Never overwrite malformed existing Maker state JSON.
    let mut root=match std::fs::read_to_string(&path){
        Ok(contents)=>serde_json::from_str::<serde_json::Value>(&contents)
            .map_err(|e|format!("Maker state JSON is invalid; not overwriting: {e}"))?,
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>serde_json::json!({}),
        Err(e)=>return Err(e.to_string()),
    };
    let object=root.as_object_mut().ok_or("Maker state JSON root is not an object")?;
    let maker=object.entry("maker").or_insert_with(||serde_json::json!({}));
    let maker=maker.as_object_mut().ok_or("Maker state 'maker' is not an object")?;
    let discovery=maker.entry("discovery").or_insert_with(||serde_json::json!({}));
    let discovery=discovery.as_object_mut().ok_or("Maker state 'maker.discovery' is not an object")?;
    discovery.insert("min_wire_connections".into(),serde_json::json!(min));
    discovery.insert("max_wire_connections".into(),serde_json::json!(max));
    discovery.insert("max_enumerations".into(),serde_json::json!(enumerations));
    discovery.insert("max_glsl_candidates".into(),serde_json::json!(candidates));
    discovery.insert("connection_scope".into(),serde_json::json!(scope.storage()));
    let bytes=serde_json::to_vec_pretty(&root).map_err(|e|e.to_string())?;
    use std::io::Write;
    // Unique create_new temp avoids clobbering another writer's temporary file.
    let mut temporary=None;
    for attempt in 0..16u32 {
        let candidate=parent.join(format!(".state.json.tmp-{}-{attempt}.tmp",std::process::id()));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&candidate){
            Ok(file)=>{temporary=Some((candidate,file));break},
            Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
            Err(e)=>return Err(e.to_string()),
        }
    }
    let (temp_path,mut file)=temporary.ok_or("Unable to allocate Maker state temporary file")?;
    let result=(||->Result<(),String>{
        file.write_all(&bytes).map_err(|e|e.to_string())?;
        file.sync_all().map_err(|e|e.to_string())?;
        drop(file);
        std::fs::rename(&temp_path,&path).map_err(|e|e.to_string())?;
        Ok(())
    })();
    if result.is_err(){let _=std::fs::remove_file(&temp_path);}
    result
}

// Recent projects are stored alongside discovery preferences, not in .smprj files.
const MAKER_RECENT_PROJECT_LIMIT:usize=8;
fn maker_recent_projects()->Vec<std::path::PathBuf>{
    let Some(path)=maker_state_path() else{return Vec::new()};
    let Ok(data)=std::fs::read_to_string(path) else{return Vec::new()};
    let Ok(root)=serde_json::from_str::<serde_json::Value>(&data) else{return Vec::new()};
    let mut paths=Vec::new();
    if let Some(items)=root.pointer("/maker/recent_projects").and_then(|v|v.as_array()){
        for item in items {
            if let Some(path)=item.as_str(){
                let path=std::path::PathBuf::from(path);
                if path.is_absolute() && !paths.contains(&path){paths.push(path);}
                if paths.len()==MAKER_RECENT_PROJECT_LIMIT{break;}
            }
        }
    }
    paths
}
fn maker_record_recent_project(path:&std::path::Path)->Result<Vec<std::path::PathBuf>,String>{
    let path=maker_project_path(path)?;
    // Canonicalize when possible so the same project cannot appear under aliases.
    let path=std::fs::canonicalize(&path).unwrap_or(path);
    let mut recent=maker_recent_projects();
    recent.retain(|other|other!=&path);
    recent.insert(0,path);
    recent.truncate(MAKER_RECENT_PROJECT_LIMIT);
    let state=maker_state_path().ok_or_else(|| maker_text("maker.audit.recent_home", "HOME is not set"))?;
    let parent=state.parent().ok_or_else(|| maker_text("maker.audit.recent_state_path", "Invalid Maker state path"))?;
    std::fs::create_dir_all(parent).map_err(|e|e.to_string())?;
    let mut root=match std::fs::read_to_string(&state){
        Ok(contents)=>serde_json::from_str::<serde_json::Value>(&contents)
            .map_err(|e|maker_text("maker.audit.recent_state_json", "Maker state JSON is invalid; not overwriting: {0}").replace("{0}", &e.to_string()))?,
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>serde_json::json!({}),
        Err(e)=>return Err(e.to_string()),
    };
    let object=root.as_object_mut().ok_or_else(|| maker_text("maker.audit.recent_state_root", "Maker state JSON root is not an object"))?;
    let maker=object.entry("maker").or_insert_with(||serde_json::json!({}));
    let maker=maker.as_object_mut().ok_or_else(|| maker_text("maker.audit.recent_state_maker", "Maker state 'maker' is not an object"))?;
    maker.insert("recent_projects".into(),serde_json::json!(recent));
    let bytes=serde_json::to_vec_pretty(&root).map_err(|e|e.to_string())?;
    use std::io::Write;
    let mut temporary=None;
    for attempt in 0..16u32 {
        let candidate=parent.join(format!(".state.json.tmp-{}-{attempt}.tmp",std::process::id()));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&candidate){
            Ok(file)=>{temporary=Some((candidate,file));break},
            Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
            Err(e)=>return Err(e.to_string()),
        }
    }
    let (temp_path,mut file)=temporary.ok_or_else(|| maker_text("maker.audit.recent_temp_file", "Unable to allocate Maker state temporary file"))?;
    let result=(||->Result<(),String>{
        file.write_all(&bytes).map_err(|e|e.to_string())?;
        file.sync_all().map_err(|e|e.to_string())?;
        drop(file);
        std::fs::rename(&temp_path,&state).map_err(|e|e.to_string())?;
        Ok(())
    })();
    if result.is_err(){let _=std::fs::remove_file(&temp_path);}
    result.map(|()|recent)
}

fn maker_project_saved_status(
    path: &std::path::Path,
    recent_projects: &mut Vec<std::path::PathBuf>,
) -> String {
    let display = path.display().to_string();
    match maker_record_recent_project(path) {
        Ok(updated) => {
            *recent_projects = updated;
            maker_text("maker.dynamic.31", "Saved project {0}").replace("{0}", &display)
        }
        Err(error) => crate::manage_localization::format_named_parameters(
            &maker_text(
                "maker.audit.saved_recent_history_failed",
                "Saved project {path}, but recent-project history could not be saved: {error}",
            ),
            &[("path", &display), ("error", &error)],
        ),
    }
}

/// Thumbnail-only visual descriptors; computed once after rendering.
#[derive(Clone, Copy, Default)]
struct VisualMetrics { interest:f32, complexity:f32, contrast:f32, entropy:f32, vibrancy:f32 }

fn visual_metrics(rgba:&[u8], width:usize, height:usize)->VisualMetrics {
    if width<3 || height<3 || rgba.len()<width.saturating_mul(height).saturating_mul(4) {return VisualMetrics::default();}
    let n=width*height;
    let mut lum=vec![0.0f32;n];
    let mut sat_sum=0.0f32;
    let mut histogram=[0usize;32];
    let mut sum=0.0f32;
    for (i,px) in rgba.chunks_exact(4).take(n).enumerate() {
        let r=px[0] as f32/255.0;let g=px[1] as f32/255.0;let b=px[2] as f32/255.0;
        let y=0.2126*r+0.7152*g+0.0722*b;
        lum[i]=y;sum+=y;
        histogram[((y*32.0) as usize).min(31)]+=1;
        let hi=r.max(g).max(b);let lo=r.min(g).min(b);
        sat_sum+=if hi>0.001 {(hi-lo)/hi} else {0.0};
    }
    let mean=sum/n as f32;
    let variance=lum.iter().map(|v|(v-mean)*(v-mean)).sum::<f32>()/n as f32;
    let contrast=(variance.sqrt()*2.0).clamp(0.0,1.0);
    let mut edge_sum=0.0f32;let mut edge_bins=[0usize;16];let mut edges=0usize;
    for y in 1..height-1 {for x in 1..width-1 {
        let i=y*width+x;
        let dx=(lum[i+1]-lum[i-1]).abs()*0.5;
        let dy=(lum[i+width]-lum[i-width]).abs()*0.5;
        let e=(dx*dx+dy*dy).sqrt();
        edge_sum+=e;edge_bins[((e*16.0) as usize).min(15)]+=1;edges+=1;
    }}
    // Soft edge strength avoids rewarding single-pixel aliasing as much as raw edge counts.
    let complexity=(edge_sum/edges.max(1) as f32*6.0).clamp(0.0,1.0);
    let entropy_of=|bins:&[usize],total:usize|->f32 {
        if total==0{return 0.0;}
        let mut e=0.0f32;
        for &count in bins {if count>0 {let p=count as f32/total as f32;e-=p*p.log2();}}
        (e/(bins.len() as f32).log2()).clamp(0.0,1.0)
    };
    let entropy=(entropy_of(&histogram,n)*0.6+entropy_of(&edge_bins,edges)*0.4).clamp(0.0,1.0);
    let vibrancy=(sat_sum/n as f32*contrast.sqrt()).clamp(0.0,1.0);
    let interest=0.35*complexity+0.30*contrast+0.20*entropy+0.15*vibrancy;
    VisualMetrics{interest,complexity,contrast,entropy,vibrancy}
}

// Compare spatial structure and RGB, not just global entropy/contrast.
// Store both cell averages and local luminance variation: two different
// fine textures with the same average color should not be conflated.
#[derive(Clone)]
struct ThumbnailSignature { cells:Vec<[u8;4]>, structure:Vec<f32>, structure_support:[f32;2] }
impl ThumbnailSignature {
    const COLS:usize=16;
    const ROWS:usize=9;
    fn new(rgba:&[u8],width:usize,height:usize)->Option<Self>{
        if width<Self::COLS||height<Self::ROWS||rgba.len()!=width.checked_mul(height)?.checked_mul(4)?{return None}
        let mut cells=Vec::with_capacity(Self::COLS*Self::ROWS);
        for cy in 0..Self::ROWS{
            for cx in 0..Self::COLS{
                let mut sum=[0u64;3];let mut count=0u64;let mut lum_sq=0u64;let mut lum_sum=0u64;
                for y in cy*height/Self::ROWS..(cy+1)*height/Self::ROWS{
                    for x in cx*width/Self::COLS..(cx+1)*width/Self::COLS{
                        let pixel=&rgba[(y*width+x)*4..][..3];
                        for c in 0..3{sum[c]+=pixel[c] as u64;}
                        let lum=(54*pixel[0] as u64+183*pixel[1] as u64+19*pixel[2] as u64)/256;
                        lum_sum+=lum;lum_sq+=lum*lum;count+=1;
                    }
                }
                let mean=lum_sum as f64/count as f64;
                let deviation=(lum_sq as f64/count as f64-mean*mean).max(0.0).sqrt();
                cells.push([(sum[0]/count) as u8,(sum[1]/count) as u8,(sum[2]/count) as u8,deviation.round() as u8]);
            }
        }
        // Spatially binned directional second differences. Unlike cell RGB,
        // these are invariant to constant backgrounds, largely insensitive
        // to smooth gradients, and normalized for changes in contrast.
        // The deadband removes 8-bit quantization on smooth color ramps.
        const SX:usize=32;const SY:usize=18;
        let mut structure=vec![0.0f32;SX*SY*2];
        let mut response_hist=[[0usize;511];2];
        let mut samples=0usize;
        if width>=SX&&height>=SY{
            for y in 1..height-1{for x in 1..width-1{
                let center=(y*width+x)*4;
                let response=|a:usize,b:usize|->usize{
                    (0..3).map(|c|(2*i32::from(rgba[center+c])-i32::from(rgba[a+c])-i32::from(rgba[b+c])).unsigned_abs().saturating_sub(3)).max().unwrap_or(0) as usize
                };
                let cell=((y*SY/height)*SX+x*SX/width)*2;
                let responses=[response(center-4,center+4),response(center-width*4,center+width*4)];
                for axis in 0..2{
                    structure[cell+axis]+=responses[axis] as f32;
                    response_hist[axis][responses[axis]]+=1;
                }
                samples+=1;
            }}
        }
        let total=structure.iter().sum::<f32>();
        // Do not match two featureless or almost featureless gradients.
        if total<=(width*height) as f32{structure.clear();}
        else{for value in &mut structure{*value/=total;}}
        // Spatial distribution alone can confuse two dense hatch fields
        // with different line spacing. Include contrast-normalized directional
        // edge occupancy so genuine changes in texture scale survive.
        let mut structure_support=[0.0f32;2];
        if samples>0{
            for axis in 0..2 {
                let peak=response_hist[axis].iter().rposition(|&n|n>0).unwrap_or(0);
                let threshold=(peak*8/100).max(6);
                structure_support[axis]=response_hist[axis][threshold..].iter().sum::<usize>() as f32/samples as f32;
            }
        }
        Some(Self{cells,structure,structure_support})
    }
    fn same_structure(&self,other:&Self)->bool{
        !self.structure.is_empty()&&self.structure.len()==other.structure.len()
            &&self.structure_support.iter().zip(other.structure_support).all(|(&a,b)|
                (a-b).abs()<=0.02+0.25*a.max(b))
            &&self.structure.iter().zip(&other.structure).map(|(a,b)|(a-b).abs()).sum::<f32>()<=0.28
    }
    fn near(&self,other:&Self)->bool{
        if self.cells.len()!=other.cells.len()||self.cells.is_empty(){return false}
        let mut difference=0usize;let mut large=0usize;let mut detail=0usize;
        for (a,b) in self.cells.iter().zip(&other.cells){
            let max_rgb=(0..3).map(|i|a[i].abs_diff(b[i]) as usize).max().unwrap_or(0);
            difference+=max_rgb;large+=usize::from(max_rgb>14);
            detail+=a[3].abs_diff(b[3]) as usize;
        }
        let n=self.cells.len();
        difference<=5*n && large*10<=n && detail<=4*n
    }
}

pub(crate) fn candidate_thumbnail_usable(rgba:&[u8],width:usize,height:usize)->bool{
    visual_metrics_usable(visual_metrics(rgba,width,height))
}
fn visual_metrics_usable(visual:VisualMetrics)->bool{
    visual.contrast>=0.018 && visual.entropy>=0.055 && visual.interest>=0.045
}

fn candidate_score(candidate:&Candidate, sort:u8)->f32 {
    match sort {
        1=>candidate.visual.complexity,
        2=>candidate.visual.contrast,
        3=>candidate.visual.entropy,
        4=>candidate.visual.vibrancy,
        5=>0.0,
        6=>candidate.motion.unwrap_or(-1.0),
        7=>candidate.connections.len() as f32,
        8=>if candidate.uses_callable_field {1.0} else {0.0},
        _=>candidate.visual.interest * (if candidate.connection_candidate {
            match candidate.motion {Some(m) if m<0.003=>0.20,Some(m)=>0.75+0.25*(m*20.0).min(1.0),None=>0.65}
        } else {1.0}),
    }
}

#[derive(Clone)]
struct Candidate {
    name: String,
    parameters: HashMap<NodeId, HashMap<String,Value>>,
    modules: HashMap<NodeId,String>,
    connections: Vec<crate::maker_graph::Connection>,
    texture: egui::TextureHandle,
    visual: VisualMetrics,
    resource_signature:Option<ThumbnailSignature>,
    resource_effects:Vec<String>,
    motion: Option<f32>,
    motion_failed: bool,
    connection_candidate: bool,
    uses_callable_field: bool,
    accepted_plan:std::sync::Arc<std::sync::Mutex<Option<crate::maker::optimizer::AcceptedPlan>>>,
}
#[derive(Clone)]
pub struct CandidateJob {
    pub graph: Graph,
    pub name: String,
    pub source_revision: u64,
    pub connection_candidate: bool,
}
const MIN_RANDOM_MODULES: usize = 25;

fn roll_library_random_count(maximum: usize, previous: usize) -> usize {
    if maximum < MIN_RANDOM_MODULES {
        return 0;
    }
    let skip_previous = maximum > MIN_RANDOM_MODULES
        && (MIN_RANDOM_MODULES..=maximum).contains(&previous);
    let choices = maximum - MIN_RANDOM_MODULES + 1 - usize::from(skip_previous);
    let mut count = MIN_RANDOM_MODULES
        + (RandomState::new().hash_one("maker_bulk_count") % choices as u64) as usize;
    if skip_previous && count >= previous {
        count += 1;
    }
    count
}

// One independent color draw per editable color3 parameter, per GPU candidate.
// The values live in the candidate graph, not in shader-frame randomness.
fn randomize_candidate_colors(graph:&mut Graph, mut state:u64){
    if graph.nodes.iter().any(|n|n.unresolved()){return;}
    fn next(state:&mut u64)->f64 {
        *state=state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z=*state;
        z=(z^(z>>30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z=(z^(z>>27)).wrapping_mul(0x94D049BB133111EB);
        ((z^(z>>31))>>11) as f64 * (1.0/9007199254740992.0)
    }
    for node in &mut graph.nodes {
        let ids:Vec<String>=node.definition().parameters.iter()
            .filter(|p|p.ty=="color3").map(|p|p.id.clone()).collect();
        for id in ids {
            if node.module_id=="screenshaver.lighting.layered_refractive_boundary_traversal" && id=="tint" {continue;}
            node.parameters.insert(id,serde_json::json!([
                next(&mut state),next(&mut state),next(&mut state)
            ]));
        }
    }
}

fn is_speed_parameter(id:&str)->bool {
    // Animation speed is user-controlled and never part of candidate discovery.
    id.eq_ignore_ascii_case("speed") || id.eq_ignore_ascii_case("animation_speed")
}
// CPU-only eligibility check. This deliberately does not generate GLSL or touch OpenGL.
// Required inputs must be connected on every node that contributes to Output Color;
// disconnected modules do not affect the rendered shader.

// Bound voxel work using active maximum depth and connected output ports.
// The ray walks at most 3*(2^d-1)+1 finest cells; the distance search
// visits at most sum(8^level, level=0..d) octree nodes. Charge every
// consumed output independently, and charge upstream samples similarly.
fn voxel_work_profile(graph: &Graph, node: &crate::maker_graph::Node) -> Option<(u64,u64)> {
    let adaptive = node.module_id == "screenshaver.geometry.adaptive_sdf_voxelization_field_3d";
    if !adaptive && node.module_id != "screenshaver.geometry.hierarchical_voxel_subdivision_field_3d" {
        return None;
    }
    let d = node.parameters.get("max_depth").and_then(|v| v.as_f64())
        .filter(|v| v.is_finite()).unwrap_or(4.0).round().clamp(0.0, 4.0) as u32;
    let ray_cells = 3 * ((1u64 << d) - 1) + 1;
    let tree_nodes = (0..=d).map(|level| 1u64 << (3 * level)).sum::<u64>();
    let classify = u64::from(d) + 1;
    let rounding = node.parameters.get("rounding").and_then(|v| v.as_f64()).unwrap_or(0.6) > 1e-6;
    let mut local = 0u64;
    let mut samples = 0u64;
    let mut seen = std::collections::HashSet::new();
    let mut direct_seen=false;
    let wire=node.parameters.get("render_mode").and_then(|v|v.as_f64()).unwrap_or(0.)>0.5;
    let reachable=graph.output_reachable_ids();
    for edge in graph.connections.iter().filter(|edge| edge.from == node.id&&reachable.contains(&edge.to)) {
        if !seen.insert(edge.from_port) { continue; }
        let (work, calls) = match edge.from_port {
            0 => (96 * tree_nodes, tree_nodes),
            // The Color, Surface Normal, Coverage Mask and new buffer
            // captures use exactly the same DDA traversal.
            p if p==1||p>=8 => {
                if direct_seen{continue}direct_seen=true;
                (ray_cells*(96*classify+96+if rounding{480}else{0})+if wire{96}else{0},ray_cells*classify)
            },
            p if node.callable_output_index() == Some(p) => (96 * tree_nodes, tree_nodes),
            _ => (96 * classify, classify),
        };
        local = local.saturating_add(work);
        samples = samples.saturating_add(calls);
    }
    Some((local.max(96), if adaptive { samples.max(1) } else { 1 }))
}

// Each chromatic view step samples up to three independent spatial fields.
// Charge consumed outputs separately even when GLSL can reuse an identical call.
// Only Color marches rays; distance/mask/pulse outputs use a single local stencil.
fn seeded_curved_lattice_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    if n.module_id!="screenshaver.geometry.seeded_curved_lattice_bond_field_3d" {return None;}
    let steps=n.parameters.get("samples").and_then(|v|v.as_f64()).filter(|v|v.is_finite())
        .unwrap_or(112.0).round().clamp(48.0,144.0) as u64;
    let reachable=graph.output_reachable_ids();
    let mut direct=false;let mut sample=false;
    for e in graph.connections.iter().filter(|e|e.from==n.id&&reachable.contains(&e.to)){
        if e.from_port==7{direct=true}else{sample=true}
    }
    // Bounded three-axis stencil with geometric rejection, plus four hit-normal
    // queries for Color. Inputs are evaluated once outside its march.
    let stencil=160u64;
    Some(((if direct{400+stencil*(steps+4)}else{0})+
        (if sample||!direct{stencil}else{0}),1))
}

fn axial_lattice_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    if n.module_id!="screenshaver.geometry.axially_modulated_oblique_lattice_field_3d" {return None;}
    let samples=n.parameters.get("samples").and_then(|v|v.as_f64()).filter(|v|v.is_finite())
        .unwrap_or(128.0).round().clamp(16.0,128.0) as u64;
    let reachable=graph.output_reachable_ids();
    let mut ports=std::collections::HashSet::new();
    let work=graph.connections.iter().filter(|e|e.from==n.id&&reachable.contains(&e.to)&&ports.insert(e.from_port))
        .map(|e|if e.from_port==1 {256+160*samples}else{128}).sum::<u64>();
    Some((work.max(128),1))
}
fn adaptive_proximity_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64,u64)> {
    if n.module_id!="screenshaver.volumetrics.adaptive_chromatic_proximity_ray_integrator_3d" {return None;}
    let samples=n.parameters.get("samples").and_then(|v|v.as_f64()).filter(|v|v.is_finite())
        .unwrap_or(128.0).round().clamp(8.0,128.0) as u64;
    let mut ports=std::collections::HashSet::new();
    let outputs=graph.connections.iter().filter(|e|e.from==n.id&&ports.insert(e.from_port)).count().max(1) as u64;
    let calls=samples*outputs;
    Some((128*calls,2*calls,calls))
}
fn chromatic_volume_work_profile(graph: &Graph, node: &crate::maker_graph::Node) -> Option<(u64,u64)> {
    if node.module_id != "screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d" { return None; }
    let n = node.parameters.get("samples").and_then(|v| v.as_f64())
        .filter(|v| v.is_finite()).unwrap_or(64.0).round().clamp(1.0,64.0) as u64;
    let mut ports = std::collections::HashSet::new();
    let outputs = graph.connections.iter().filter(|c| c.from == node.id && ports.insert(c.from_port)).count().max(1) as u64;
    let calls = n.saturating_mul(outputs);
    Some((128 * calls, calls))
}

// Distinct repeated field edges must be charged separately, not as one lookup.
fn local_light_volume_work_profile(graph: &Graph, node: &crate::maker_graph::Node) -> Option<(u64,u64,u64)> {
    if node.module_id != "screenshaver.volumetrics.volumetric_local_light_integrator_3d" { return None; }
    let count = |key: &str, fallback: f64, min: f64, max: f64| node.parameters.get(key)
        .and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(fallback).round().clamp(min,max) as u64;
    let mut ports=std::collections::HashSet::new();
    let outputs=graph.connections.iter().filter(|c|c.from==node.id && ports.insert(c.from_port)).count().max(1) as u64;
    let views=count("samples",32.0,1.0,32.0)*outputs;
    if crate::maker_compiler::local_light_extinction_only(graph,node.id){return Some((views*192,views,0));}
    let shadow=count("shadow_samples",6.0,0.0,6.0);
    let geom=if graph.input_connection(node.id,1).is_some(){count("geometry_steps",12.0,0.0,12.0)}else{0};
    Some((views*192+views*shadow*48+views*geom*48,views*(1+shadow),views*geom))
}

fn atmosphere_work_profile(graph: &Graph, node: &crate::maker_graph::Node) -> Option<(u64,u64)> {
    if node.module_id != "screenshaver.volumetrics.spherical_planetary_atmosphere_renderer_3d" { return None; }
    let count = |key: &str, max: f64| node.parameters.get(key)
        .and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(max).round().clamp(1.0,max) as u64;
    let mut ports=std::collections::HashSet::new();
    let outputs=graph.connections.iter().filter(|c|c.from==node.id && ports.insert(c.from_port)).count().max(1) as u64;
    let views=count("samples",24.0);let sun=count("sun_samples",8.0);
    Some((outputs*(128*views+96*(views+1)*sun+64),1))
}

// For repeated field sampling, distinguish field calls from ordinary value inputs.
fn multi_surface_work_profile(graph:&Graph,node: &crate::maker_graph::Node)->Option<(u64,u64,u64)>{
    if node.module_id!=crate::maker_compiler::MULTI_SURFACE_ID{return None;}
    let count=|key:&str,default:f64,min:f64,max:f64|node.parameters.get(key)
        .and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(default).round().clamp(min,max) as u64;
    let steps=count("steps",96.0,16.0,160.0);
    if crate::maker_compiler::multi_surface_first_hit(graph,node.id){
        return Some((128+steps*24+160,steps+12,0));
    }
    let surfaces=count("surfaces",6.0,1.0,8.0);
    // One SDF per march iteration, at most six refinement and six normal samples per hit.
    Some((128+steps*24+surfaces*160,steps+surfaces*12,surfaces))
}

// Only inclusion queries are repeated inside the bounded ray intervals.
fn encapsulation_work_profile(node:&crate::maker_graph::Node)->Option<(u64,u64,u64,u64)>{
    if node.module_id!=crate::maker_compiler::ENCAPSULATION_ID{return None}
    let value=|id:&str,default:f64|node.parameters.get(id).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(default);
    let wavelengths=if value("dispersion",0.0)>0.00001{3u64}else{1};
    let segments=1+value("bounces",0.0).round().clamp(0.0,2.0) as u64;
    let enabled=value("enabled",1.0)>0.5;
    let field=if enabled{wavelengths*(segments*value("steps",24.0).round().clamp(8.0,48.0) as u64+6)}else{0};
    let material=if enabled{wavelengths}else{0};
    let background=wavelengths*(segments+2);
    // The convex host has a fixed analytical cost; no exterior SDF march.
    Some((320+256*wavelengths*segments+32*field,field,material,background))
}

fn aesthetic_sampling_profile(graph: &Graph, node: &crate::maker_graph::Node) -> Option<(u64,u64,u64)> {
    let count = |key: &str, fallback:f64, min:f64, max:f64| node.parameters.get(key)
        .and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(fallback).round().clamp(min,max) as u64;
    let mut ports=std::collections::HashSet::new();
    let outputs=graph.connections.iter().filter(|c|c.from==node.id && ports.insert(c.from_port)).count().max(1) as u64;
    let (work,field,background)=match node.module_id.as_str() {
        "screenshaver.lighting.generalized_sdf_soft_shadow_integrator_3d" => {
            let rays=if node.parameters.get("radius").and_then(|v|v.as_f64()).is_some_and(|v|v<1e-6){1}else{count("samples",5.0,1.0,5.0)};
            let calls=rays*count("steps",32.0,4.0,32.0);
            (128+calls*32,calls,0)
        },
        "screenshaver.fields.animated_spatial_field_section_contour_sampler_2d" => {let calls=if node.parameters.get("quality").and_then(|v|v.as_f64()).unwrap_or(1.0)>=0.5{9}else{5}; (128+calls*24,calls,0)},
        "screenshaver.materials.procedural_surface_relief_normal_3d" => (256,5,0),
        "screenshaver.optics.spectral_dispersion_dielectric_tracer_3d" => {
            let steps=count("steps",40.0,8.0,40.0);
            let segments=1+count("bounces",2.0,0.0,2.0);
            let calls=(1+3*segments)*(steps+6);
            (1024+calls*56,calls,4)
        },
        "screenshaver.optics.sdf_optical_thickness_sampler_3d" => {
            let calls=count("steps",48.0,4.0,48.0);
            (128+32*calls,calls,0)
        },
        _=>return None,
    };
    Some((work*outputs,field*outputs,background*outputs))
}

// Separate the repeatedly evaluated field inputs from ordinary value inputs.
fn new_sampling_profile(graph:&Graph,node:&crate::maker_graph::Node)->Option<(u64,u64,u64)>{
    let outputs=graph.connections.iter().filter(|c|c.from==node.id).map(|c|c.from_port).collect::<std::collections::HashSet<_>>().len().max(1) as u64;
    if crate::maker_compiler::resources::image_source_connected(graph,node.id){
        let taps=node.definition().inputs.iter().enumerate().filter(|(port,_)|
            crate::maker_compiler::resources::buffered_input(graph,node.id,*port).is_some()).count() as u64;
        return node_safety_profile(node).map(|(work,_)|((work+32+16*taps)*outputs,1,0));
    }
    match node.module_id.as_str(){
        "screenshaver.output.color" if crate::maker_compiler::resources::buffered_input(graph,node.id,0).is_some()=>Some((24,1,0)),
        crate::maker_compiler::EDGE_FILTER_ID=>{
            let r=node.parameters.get("radius").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(2.0).round().clamp(1.0,3.0) as u64;
            let taps=(2*r+1).pow(2);
            let has_guide=graph.input_connection(node.id,1).is_some() || crate::maker_compiler::resources::buffered_input(graph,node.id,1).is_some();
            Some(((256+96*taps)*outputs,(1+taps+if has_guide{0}else{5+taps})*outputs,if has_guide{(5+taps)*outputs}else{0}))
        },
        crate::maker_compiler::INSTANCE_LATTICE_ID=>Some((2400*outputs,27*outputs,0)),
        // Store/capture cost is charged as its own stage. These consumers
        // still pay for their actual repeated bilinear texture lookups.
        crate::maker_compiler::resources::HEIGHT_NORMAL_ID if crate::maker_compiler::resources::buffered_input(graph,node.id,0).is_some()=>Some(((19+4*16)*outputs,1,0)),
        crate::maker_compiler::resources::GRID_ID if crate::maker_compiler::resources::buffered_input(graph,node.id,0).is_some()=>Some((1024+43*16,1,0)),
        "screenshaver.fields.fiber_optic_splay_2d" if crate::maker_compiler::resources::buffered_input(graph,node.id,3).is_some()=>Some(((3072+6*16)*outputs,1,0)),
        "screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d" if crate::maker_compiler::resources::buffered_input(graph,node.id,1).is_some()=>Some(((384+16)*outputs,1,0)),
        // These profiles are selected only with a new buffer wire; legacy
        // evaluation and admission scores remain unchanged.
        "screenshaver.coordinates.vector_coordinate_displacement_2d"|
        "screenshaver.coordinates.rgb_to_vector_transformation_2d"|
        "screenshaver.compositing.masked_color_blend"|
        "screenshaver.compositing.scalar_field_compositor"|
        "screenshaver.color.cosine_palette"|
        "screenshaver.lighting.luminous_edge_extraction"|
        "screenshaver.geometry.bouncing_text_block_3d"=>{
            let taps=node.definition().inputs.iter().enumerate().filter(|(port,_)|
                crate::maker_compiler::resources::buffered_input(graph,node.id,*port).is_some()).count() as u64;
            if taps==0{None}else{node_safety_profile(node).map(|(work,_)|((work+16*taps)*outputs,1,0))}
        },
        "screenshaver.fields.surface_gradient_optical_response_2d"|
        "screenshaver.lighting.directional_light"|
        "screenshaver.lighting.fresnel_rim"|
        "screenshaver.lighting.thin_film_interference_rgb_response"|
        "screenshaver.optics.spectral_thin_film_interference_response"|
        "screenshaver.lighting.spherical_harmonic_environment_lighting"=>{
            let taps=node.definition().inputs.iter().enumerate().filter(|(port,_)|
                crate::maker_compiler::resources::buffered_input(graph,node.id,*port).is_some()).count() as u64;
            // Charge conservatively for bilinear reads and normal renormalization.
            if taps==0{None}else{node_safety_profile(node).map(|(work,_)|((work+32*taps)*outputs,1,0))}
        },
        _=>None
    }
}

// CPU-only estimate of expanded evaluation work. Saturating arithmetic prevents
// large fan-out graphs from overflowing the score. This is a qualification
// heuristic, not a claim about actual GPU instructions or compilation time.
pub(crate) fn graph_compile_cost(graph:&Graph)->u64 {
    let projected=crate::maker_compiler::output_aware_graph(graph);
    let graph=projected.as_ref();
    if graph.output_reachable_ids().iter().any(|id|graph.node(*id).is_some_and(|n|n.unresolved())){return u64::MAX;}
    use std::collections::{HashMap,HashSet};
    fn cost(graph:&Graph,id:NodeId,cache:&mut HashMap<NodeId,u64>,visiting:&mut HashSet<NodeId>)->u64 {
        if let Some(&v)=cache.get(&id){return v}
        if !visiting.insert(id){return u64::MAX/4} // defensive cycle guard
        let Some(node)=graph.node(id) else {return u64::MAX/4};
        let input=|port:usize,cache:&mut HashMap<NodeId,u64>,visiting:&mut HashSet<NodeId>| -> u64 {
            graph.input_connection(id,port).map(|c|cost(graph,c.from,cache,visiting)).unwrap_or(0)
        };
        let kind=node.module_id.as_str();
        let mut inputs=Vec::new();
        for port in 0..node.input_count(){inputs.push(input(port,cache,visiting));}
        let total=inputs.iter().fold(0u64,|s,&v|s.saturating_add(v));
        // Ray marchers repeatedly sample their first input, including normal,
        // AO and curvature estimates. Optical marchers also resample background.
        // Conservative weighted factors approximate optimizer expansion pressure.
        let value=match kind {
            crate::maker_compiler::MULTI_SURFACE_ID => {
                let (work,field,materials)=multi_surface_work_profile(graph,node).unwrap_or((5248,256,8));
                work.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(field))
                    .saturating_add(inputs.iter().skip(1).take(4).copied().fold(0u64,u64::saturating_add).saturating_mul(materials))
                    .saturating_add(inputs.iter().skip(5).copied().fold(0u64,u64::saturating_add))
            },
            crate::maker_compiler::ENCAPSULATION_ID => {
                let (work,field,material,background)=encapsulation_work_profile(node).unwrap_or((30000,450,3,15));
                work.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(field))
                    .saturating_add(inputs.iter().skip(1).take(2).copied().fold(0u64,u64::saturating_add).saturating_mul(material))
                    .saturating_add(inputs.get(3).copied().unwrap_or(0).saturating_mul(background))
                    .saturating_add(inputs.iter().skip(4).copied().fold(0u64,u64::saturating_add))
            },
            crate::maker_compiler::CAUSTIC_ID => 512u64.saturating_add(total),
            crate::maker_compiler::EDGE_FILTER_ID | crate::maker_compiler::INSTANCE_LATTICE_ID => {
                let (work,field,guide)=new_sampling_profile(graph,node).unwrap_or((5500,104,54));
                let rest=if kind==crate::maker_compiler::EDGE_FILTER_ID{2}else{1};
                work.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(field))
                    .saturating_add(inputs.get(1).copied().unwrap_or(0).saturating_mul(guide))
                    .saturating_add(inputs.iter().skip(rest).copied().fold(0u64,u64::saturating_add))
            },
            crate::maker_compiler::DEFOCUS_ID => node_safety_profile(node).map_or(2200,|(work,_)|work).saturating_add(total),

            "screenshaver.lighting.generalized_sdf_soft_shadow_integrator_3d" |
            "screenshaver.materials.procedural_surface_relief_normal_3d" |
            "screenshaver.optics.spectral_dispersion_dielectric_tracer_3d" |
            "screenshaver.fields.animated_spatial_field_section_contour_sampler_2d" |
            "screenshaver.optics.sdf_optical_thickness_sampler_3d" => {
                let (work,field,background)=aesthetic_sampling_profile(graph,node).unwrap_or((32768,460,4));
                let rest=if kind=="screenshaver.optics.spectral_dispersion_dielectric_tracer_3d" {2}else{1};
                let bg=if rest==2 {inputs.get(1).copied().unwrap_or(0).saturating_mul(background)}else{0};
                work.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(field))
                    .saturating_add(bg).saturating_add(inputs.iter().skip(rest).copied().fold(0u64,u64::saturating_add))
            },
            "screenshaver.volumetrics.volumetric_local_light_integrator_3d" => {
                let (work,density,geometry)=local_light_volume_work_profile(graph,node).unwrap_or((33792,224,384));
                work.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(density))
                    .saturating_add(inputs.get(1).copied().unwrap_or(0).saturating_mul(geometry))
                    .saturating_add(inputs.iter().skip(2).copied().fold(0u64,u64::saturating_add))
            },
            "screenshaver.volumetrics.spherical_planetary_atmosphere_renderer_3d" => {
                let (work,_)=atmosphere_work_profile(graph,node).unwrap_or((22336,1));
                work.saturating_add(inputs.iter().copied().fold(0u64,u64::saturating_add))
            },
            "screenshaver.geometry.axially_modulated_oblique_lattice_field_3d" => axial_lattice_work_profile(graph,node).map_or(20736,|(work,_)|work).saturating_add(total),
            "screenshaver.volumetrics.adaptive_chromatic_proximity_ray_integrator_3d" => {
                let (work,guide,emission)=adaptive_proximity_work_profile(graph,node).unwrap_or((16384,256,128));
                work.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(guide))
                    .saturating_add(inputs.get(1).copied().unwrap_or(0).saturating_mul(emission))
                    .saturating_add(inputs.iter().skip(2).copied().fold(0u64,u64::saturating_add))
            },
            "screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d" => {
                let (work, calls) = chromatic_volume_work_profile(graph, node).unwrap_or((8192,64));
                work.saturating_add(inputs.iter().take(3).copied().fold(0u64,u64::saturating_add).saturating_mul(calls))
                    .saturating_add(inputs.iter().skip(3).copied().fold(0u64,u64::saturating_add))
            },
            "screenshaver.geometry.hierarchical_voxel_subdivision_field_3d" |
            "screenshaver.geometry.adaptive_sdf_voxelization_field_3d" => {
                let (work, calls) = voxel_work_profile(graph, node).unwrap_or((400000, 4681));
                work.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(calls))
                    .saturating_add(inputs.iter().skip(1).copied().fold(0, u64::saturating_add))
            },
            "screenshaver.fields.sdf_raymarch"=>
                300u64.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(128*8))
                    .saturating_add(inputs.get(1).copied().unwrap_or(0)),
            "screenshaver.lighting.refractive_surface"=>
                250u64.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(96*5))
                    .saturating_add(inputs.get(1).copied().unwrap_or(0).saturating_mul(3)),
            "screenshaver.lighting.layered_refractive_boundary_traversal"=>
                300u64.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(4*48+4*9))
                    .saturating_add(inputs.get(1).copied().unwrap_or(0).saturating_mul(5)),
            LIT_VOLUMETRIC_FOG =>
                1536u64.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(168))
                    .saturating_add(inputs.get(1).copied().unwrap_or(0).saturating_mul(288))
                    .saturating_add(inputs.iter().skip(2).copied().fold(0, u64::saturating_add)),
            FRACTURED_DIELECTRIC =>
                4096u64.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(800))
                    .saturating_add(inputs.get(1).copied().unwrap_or(0).saturating_mul(16)),
            INTERNAL_REFLECTION =>
                2048u64.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(284))
                    .saturating_add(inputs.get(1).copied().unwrap_or(0).saturating_mul(7))
                    .saturating_add(inputs.get(2).copied().unwrap_or(0).saturating_mul(192)),
            "screenshaver.fields.traversal"=>
                60u64.saturating_add(inputs.first().copied().unwrap_or(0).saturating_mul(20))
                    .saturating_add(total.saturating_sub(inputs.first().copied().unwrap_or(0))),
            "screenshaver.fractals.kaleidoscopic_ifs_transformation_3d"=>node_safety_profile(node).map_or(1536,|(work,_)|work).saturating_add(total),
            "screenshaver.optics.spectrally_dispersed_ribbon_field_2d"=>node_safety_profile(node).map_or(2800,|(work,_)|work).saturating_add(total),
            "screenshaver.geometry.seeded_curved_lattice_bond_field_3d"=>seeded_curved_lattice_work_profile(graph,node).map_or(24080,|(work,_)|work).saturating_add(total),
            "screenshaver.coordinates.continuous_plane_to_sphere_projection_3d"=>total.saturating_add(640),
            "screenshaver.dynamics.radial_surface_runoff_droplet_field_2d"=>node_safety_profile(node).map_or(3400,|(work,_)|work).saturating_add(total),
            "screenshaver.dynamics.advected_liquid_jet_field_3d"=>node_safety_profile(node).map_or(7600,|(work,_)|work).saturating_add(total),
            "screenshaver.optics.spherical_faceted_specular_reflector_3d"=>total.saturating_add(1728),
            "screenshaver.volumetrics.analytical_volumetric_beam_array_3d"=>node_safety_profile(node).map_or(7200,|(work,_)|work).saturating_add(total),
            crate::maker_compiler::delaunay::ID=>node_safety_profile(node).map_or(20500,|(work,_)|work).saturating_add(total),
            "screenshaver.lighting.orbiting_point_light_array_3d"=>node_safety_profile(node).map_or(4096,|(work,_)|work).saturating_add(total),
            "screenshaver.fractals.affine_fold_carpet_accumulation_2d"=>node_safety_profile(node).map_or(4096,|(work,_)|work).saturating_add(total),
            "screenshaver.fractals.generalized_koch_fractal_boundary_field_2d"=>node_safety_profile(node).map_or(262144,|(work,_)|work).saturating_add(total),
            "screenshaver.geometry.indexed_spatial_ring_field_3d"=>geometry_retrofit5c_ring_work_profile(graph,node).map_or(32768,|(work,_)|work).saturating_add(total),
            "screenshaver.geometry.dislocated_polygon_stack_field_3d"|"screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d"|"screenshaver.geometry.dislocated_nested_shell_field_3d"|"screenshaver.geometry.pursuit_polygon_stack_3d"=>{
                if crate::maker_compiler::geometry_retrofit4b_direct_requested(graph,node.id,&graph.output_reachable_ids()){
                    geometry_retrofit5b_work_profile(graph,node).map_or(24000,|(work,_)|work).saturating_add(total)
                }else{
                    node_safety_profile(node).map_or(1536,|(work,_)|work).saturating_add(geometry_retrofit5b_rotation_cost(node)).saturating_add(total)
                }
            },
            "screenshaver.geometry.finite_cube_cluster_field"|"screenshaver.geometry.beveled_polygon_stack_field_3d"|"screenshaver.geometry.faceted_crystal_cluster_field_3d"|"screenshaver.geometry.radial_tapered_primitive_array_field_3d"=>{
                if crate::maker_compiler::geometry_retrofit4b_direct_requested(graph,node.id,&graph.output_reachable_ids()){
                    geometry_retrofit5a_work_profile(graph,node).map_or(24000,|(work,_)|work).saturating_add(total)
                }else{
                    let raw=if node.module_id=="screenshaver.geometry.beveled_polygon_stack_field_3d"{node_safety_profile(node).map_or(1536,|(work,_)|work)}else{8};
                    raw.saturating_add(geometry_retrofit5a_rotation_cost(node)).saturating_add(total)
                }
            },
            "screenshaver.geometry.implicit_pleat_surface_3d"|"screenshaver.geometry.depth_coupled_harmonic_surface_field_3d"|"screenshaver.geometry.gyroid_surface_field_3d"|"screenshaver.geometry.triply_periodic_surface_field_3d"|"screenshaver.geometry.algebraic_implicit_surface_field_3d"|"screenshaver.geometry.radiolarian_shell_3d"|"screenshaver.geometry.soap_bubble_cluster_field_3d"|"screenshaver.geometry.superformula_surface_field_3d"=>{
                if crate::maker_compiler::geometry_retrofit4b_direct_requested(graph,node.id,&graph.output_reachable_ids()){
                    geometry_retrofit4b_work_profile(graph,node).map_or(22352,|(work,_)|work).saturating_add(total)
                }else{8u64.saturating_add(geometry_retrofit4b_rotation_cost(node)).saturating_add(total)}
            },
            "screenshaver.geometry.animated_pleat_field_3d"|"screenshaver.geometry.axial_harmonic_tube_field_3d"|"screenshaver.geometry.capped_lobed_extrusion_sdf_3d"|"screenshaver.geometry.generalized_annular_cross_section_field_3d"|"screenshaver.geometry.superquadric_surface_field_3d"=>geometry_retrofit4a_work_profile(graph,node).map_or(22300,|(work,_)|work).saturating_add(total),
            "screenshaver.geometry.regular_polytope_spatial_projection_field_3d"|"screenshaver.geometry.spherical_geodesic_web_accumulation_3d"|"screenshaver.geometry.spherical_loxodrome_field_3d"|"screenshaver.fields.villarceau_circle_field_3d"|"screenshaver.fields.viviani_curve_field_3d"=>geometry_retrofit3c_work_profile(graph,node).map_or(16384,|(work,_)|work).saturating_add(total),
            "screenshaver.fields.generalized_spatial_braid_field_3d"|"screenshaver.geometry.parametric_bridge_tube_field_3d"|"screenshaver.geometry.polyhedral_edge_network_field_3d"|"screenshaver.geometry.projected_curve_stitching_field_4d"|"screenshaver.geometry.recursive_botanical_branch_field_3d"=>geometry_retrofit3b_work_profile(graph,node).map_or(16384,|(work,_)|work).saturating_add(total),
            "screenshaver.fields.chaotic_trajectory_proximity_field_3d"|"screenshaver.geometry.curve_stitching_field_3d"|"screenshaver.geometry.fullerene_cage_field_3d"|"screenshaver.geometry.differential_growth_curve_field_3d"=>geometry_retrofit3_work_profile(graph,node).map_or(16384,|(work,_)|work).saturating_add(total),
            crate::maker_compiler::meshes::BOY=>boy_surface_work_profile(graph,node).map_or(8192,|(work,_)|work).saturating_add(total),
            crate::maker_compiler::meshes::MORIN=>morin_surface_work_profile(graph,node).map_or(12288,|(work,_)|work).saturating_add(total),
            crate::maker_compiler::meshes::PRISM=>prism_work_profile(graph,node).map_or(8192,|(work,_)|work).saturating_add(total),
            "screenshaver.geometry.hyperbolic_honeycomb_field_3d"=>hyperbolic_honeycomb_work_profile(graph,node).map_or(6500,|(work,_)|work).saturating_add(total),
            crate::maker_compiler::meshes::ROLLER|crate::maker_compiler::meshes::ARCHIM|
            "screenshaver.geometry.pinwheel_substitution_tiling_2d"=>geometry_batch3_work_profile(graph,node).map_or(6000,|(work,_)|work).saturating_add(total),
            crate::maker_compiler::meshes::KLEIN|crate::maker_compiler::meshes::CATENOID|crate::maker_compiler::meshes::COSTA|crate::maker_compiler::meshes::DUPIN|crate::maker_compiler::meshes::TORUS_KNOT|crate::maker_compiler::meshes::DINI|crate::maker_compiler::meshes::PROJECTIVE|crate::maker_compiler::meshes::ENNEPER|crate::maker_compiler::meshes::PETAL|crate::maker_compiler::meshes::MOBIUS|crate::maker_compiler::meshes::RULED|crate::maker_compiler::meshes::WAVE|
            "screenshaver.geometry.constant_width_curve_accumulation_2d"=>geometry_batch2_work_profile(graph,node).map_or(16384,|(work,_)|work).saturating_add(total),
            "screenshaver.geometry.poncelet_billiard_accumulation_2d"|
            "screenshaver.geometry.hopf_fibration_fiber_field_3d"|
            crate::maker_compiler::meshes::JITTERBUG=>geometry_batch1_work_profile(graph,node).map_or(6400,|(work,_)|work).saturating_add(total),
            "screenshaver.geometry.generalized_enneper_surface_field_3d"=>generalized_enneper_work_profile(graph,node).map_or(360000,|(work,_)|work).saturating_add(total),
            "screenshaver.geometry.domain_fold_3d"=>20u64.saturating_add(total.saturating_mul(8)),
            _=>8u64.saturating_add(total),
        };
        visiting.remove(&id);cache.insert(id,value);value
    }
    let Some(out)=graph.nodes.iter().find(|n|n.definition().terminal) else{return u64::MAX};
    cost(graph,out.id,&mut HashMap::new(),&mut HashSet::new())
}
// Initially calibrated as a conservative circuit-protection threshold.
// This may exclude valid complex shaders; rejected graphs are not invalid.
pub(crate) const MAX_COMPILE_COST:u64=100_000;
// The compiler emits each callable node/port once; this estimate models source
// generation rather than multiplying the cost of every call site by loop bounds.
// Keep the historical expanded-work estimate separately as a runtime risk guard.
const MAX_ESTIMATED_RUNTIME_WORK:u64=50_000_000;
const MAX_CONNECTION_GPU_JOBS:usize=32; // bounded per discovery batch
// Pause automatic continuation after consecutive completed batches with no
// visually accepted thumbnail. This is a yield guard, not proof of exhaustion.
const MAX_EMPTY_DISCOVERY_BATCHES:usize=3;

#[derive(Clone,Copy,Debug,Default)]
struct DiscoveryYieldGuard {
    last_usable:usize,
    consecutive_empty:usize,
}
impl DiscoveryYieldGuard {
    // Call only when the batch's GPU replies have all been accounted for.
    // GLSL-capable includes uniform/low-interest renders; subtract those.
    // Count accepted renders, not gallery length (which has a storage cap).
    fn completed_batch(&mut self,capable:usize,uniform:usize)->bool{
        let usable=capable.saturating_sub(uniform);
        if usable>self.last_usable {
            self.consecutive_empty=0;
        }else{
            self.consecutive_empty=self.consecutive_empty.saturating_add(1);
        }
        self.last_usable=usable;
        self.consecutive_empty>=MAX_EMPTY_DISCOVERY_BATCHES
    }
}
const DEFAULT_MAX_CANDIDATES:usize=250;
pub(crate) fn graph_source_cost(graph:&Graph)->u64 {
    let projected=crate::maker_compiler::output_aware_graph(graph);
    let graph=projected.as_ref();
    if graph.output_reachable_ids().iter().any(|id|graph.node(*id).is_some_and(|n|n.unresolved())){return u64::MAX;}
    let reachable=graph.output_reachable_ids();
    let mut score=0u64;
    for node in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
        let definition=node.definition();
        let raw_slot=crate::maker_compiler::geometry_retrofit4b_legacy_slot(&node.module_id)
            .filter(|_|!crate::maker_compiler::geometry_retrofit4b_direct_requested(graph,node.id,&reachable));
        let expression_count=raw_slot.map_or(definition.glsl_outputs.len(),|slot|slot+1);
        let helper_len=if raw_slot.is_some(){
            definition.helpers.split_once(crate::maker_compiler::GEOMETRY_RETROFIT4B_DIRECT_MARKER)
                .map_or(definition.helpers.len(),|(prefix,_)|prefix.len()) as u64
        }else if node.module_id==crate::maker_compiler::MULTI_SURFACE_ID && crate::maker_compiler::multi_surface_first_hit(graph,node.id){
            crate::maker_compiler::MSI_FIRST_HIT_HELPER.len() as u64
        }else{definition.helpers.len() as u64};
        score=score.saturating_add(16)
            .saturating_add(definition.glsl_outputs.iter().take(expression_count).map(|s|s.len() as u64).sum::<u64>())
            .saturating_add(helper_len);
        if matches!(node.module_id.as_str(),crate::maker_compiler::meshes::ROLLER|crate::maker_compiler::meshes::ARCHIM){
            if let Some(port)=crate::maker_compiler::resources::port_id(definition,crate::maker_compiler::resources::Direction::Output,crate::maker_compiler::meshes::PORT_ID){
                if graph.connections.iter().any(|c|c.from==node.id&&c.from_port==port.slot&&reachable.contains(&c.to)){
                    score=score.saturating_add(crate::maker_compiler::meshes::extra_capture_helpers(&node.module_id).len() as u64);
                }
            }
        }
        score=score.saturating_add(match node.module_id.as_str() {
            crate::maker_compiler::delaunay::ID=>crate::maker_compiler::delaunay::estimated_source(node),
            crate::maker_compiler::DEFOCUS_ID=>5_000,
            crate::maker_compiler::CAUSTIC_ID=>15_000,
            "screenshaver.fields.competitive_cellular_automaton_field_2d"=>4_500,
            "screenshaver.fields.phase_separation_coarsening_field_2d"=>3_500,
            "screenshaver.fields.sdf_raymarch"=>8_000,
            "screenshaver.lighting.refractive_surface"=>5_000,
            "screenshaver.lighting.layered_refractive_boundary_traversal"=>8_000,
            INTERNAL_REFLECTION => 8_000,
            FRACTURED_DIELECTRIC => 9_000,
            LIT_VOLUMETRIC_FOG => 5_000,
            GRAVITATIONAL_BENDING => 2_500,
            "screenshaver.fields.traversal"=>3_000,
            "screenshaver.geometry.domain_fold_3d"=>1_000,
            _=>0,
        });
    }
    // Include private native preparation source in the existing source
    // complexity ceiling instead of treating it as free.
    if crate::maker_compiler::resources::curve_cache_nodes(graph).is_some(){
        score=score.saturating_add(12_000);
    }
    for node in graph.nodes.iter().filter(|n|reachable.contains(&n.id)&&n.module_id==crate::maker_compiler::spatial_acceleration::CVI){
        if crate::maker_compiler::spatial_acceleration::polygon_source(graph,node).is_some(){
            score=score.saturating_add(6_000);
        }
    }
    if crate::maker_compiler::meshes::active(graph){
        let count=graph.nodes.iter().filter(|n|reachable.contains(&n.id)&&crate::maker_compiler::meshes::input_wire(graph,n.id).is_some()).count() as u64;
        score=score.saturating_add(count.saturating_mul((crate::maker_compiler::meshes::RASTER_GLSL.len()+crate::maker_compiler::meshes::CAPTURE_GLSL.len()+512) as u64));
    }
    if crate::maker_compiler::volumes::active(graph){
        let count=graph.nodes.iter().filter(|n|reachable.contains(&n.id)&&crate::maker_compiler::volumes::input_wire(graph,n.id).is_some()).count() as u64;
        score=score.saturating_add(count.saturating_mul((crate::maker_compiler::volumes::SAMPLE_GLSL.len()+crate::maker_compiler::volumes::CAPTURE_GLSL.len()+128) as u64));
    }
    if crate::maker_compiler::particles3d::active_in(graph,&reachable){
        score=score.saturating_add(crate::maker_compiler::particles3d::GLSL.len() as u64);
        score=score.saturating_add(crate::maker_compiler::particles3d::helpers(graph,&reachable).len() as u64);
    }
    if crate::maker_compiler::particles2d::active_in(graph,&reachable){
        score=score.saturating_add(crate::maker_compiler::particles2d::GLSL.len() as u64);
        score=score.saturating_add(crate::maker_compiler::particles2d::helpers(graph,&reachable).len() as u64);
    }
    if crate::maker_compiler::curves3d::active_in(graph,&reachable){
        score=score.saturating_add(crate::maker_compiler::curves3d::GLSL.len() as u64);
        for node in graph.nodes.iter().filter(|n|reachable.contains(&n.id)){
            match crate::maker_compiler::curves3d::helper(graph,node.id,node.definition()){
                Ok(Some(helper))=>score=score.saturating_add(helper.len() as u64),
                Ok(None)=>{},Err(_)=>return u64::MAX,
            }
        }
    }
    if crate::maker_compiler::curves::active_in(graph,&reachable){
        score=score.saturating_add(crate::maker_compiler::curves::GLSL.len() as u64);
        for node in graph.nodes.iter().filter(|n|reachable.contains(&n.id)){
            match crate::maker_compiler::curves::helper(graph,node.id,node.definition()){
                Ok(Some(helper))=>score=score.saturating_add(helper.len() as u64),
                Ok(None)=>{},
                Err(_)=>return u64::MAX,
            }
        }
    }
    score
}


// Single admission policy used by both CPU discovery and the isolated GPU worker.
// These estimates are conservative screening heuristics, not proof of GPU safety.
// Initial structural screening profiles, based on the 206-module catalog.
// Relative units only: no claim of a hardware-independent execution bound.
fn safety_profile(id:&str)->Option<(u64,u64)> {
    Some(match id {
        crate::maker_compiler::CAUSTIC_ID => (512,1),
        crate::maker_compiler::EDGE_FILTER_ID => (5000,104),
        crate::maker_compiler::INSTANCE_LATTICE_ID => (2400,27),
        "screenshaver.geometry.beveled_polygon_stack_field_3d" => (1536, 1),
        "screenshaver.fractals.kaleidoscopic_ifs_transformation_3d" => (768, 1),
        "screenshaver.fields.animated_spatial_field_section_contour_sampler_2d" => (344, 9),
        "screenshaver.fields.plasma_globe_discharge_field_2d" => (24576, 1),
        "screenshaver.materials.procedural_opal_flake_field_3d" => (1024, 1),
        "screenshaver.fields.procedural_crack_front_field_2d" => (4096, 1),
        "screenshaver.geometry.soap_bubble_cluster_field_3d" => (2048, 1),
        "screenshaver.dynamics.chaotic_attractor_ribbon_accumulation_3d" => (32768, 1),
        "screenshaver.fields.wave_crest_foam_field_2d" => (512, 1),
        "screenshaver.volumetrics.aurora_curtain_field_3d" => (384, 1),
        "screenshaver.fields.aurora_curtain_field_2d" => (768, 1),
        "screenshaver.fields.branching_discharge_field_2d" => (8192, 1),
        "screenshaver.patterns.lattice_ring_accumulation_2d" => (2048, 1),
        "screenshaver.patterns.perspective_streak_field_2d" => (16384, 1),
        "screenshaver.fields.looping_flame_field_2d" => (1024, 1),
        "screenshaver.procedural_textures.directional_brush_relief_2d" => (512, 1),
        "screenshaver.lighting.directional_light_band_environment_3d" => (512, 1),
        "screenshaver.patterns.layered_star_field_2d" => (2048, 1),
        "screenshaver.fractals.kaleidoscopic_fold_accumulation_2d" => (4096, 1),
        "screenshaver.fractals.animated_julia_escape_field_2d" => (8192, 1),
        "screenshaver.volumetrics.radial_emission_density_field_3d" => (1024, 1),
        "screenshaver.geometry.recursive_botanical_branch_field_2d" => (131072, 1),
        "screenshaver.geometry.recursive_botanical_branch_field_3d" => (262144, 1),
        "screenshaver.geometry.hierarchical_leaf_venation_field_2d" => (131072, 1),
        "screenshaver.geometry.dendritic_growth_approximation_field_2d" => (32768, 1),
        "screenshaver.geometry.generalized_petal_surface_mapping_3d" => (8192, 1),
        "screenshaver.geometry.spherical_loxodrome_field_3d" => (16384, 1),
        "screenshaver.geometry.interlaced_geometric_weave_field_2d" => (8192, 1),
        "screenshaver.geometry.generalized_girih_geometric_field_2d" => (32768, 1),
        "screenshaver.math.complex_special_function_field_2d" => (262144, 1),
        "screenshaver.coordinates.elliptic_function_coordinate_warp_2d" => (262144, 1),
        "screenshaver.coordinates.volume_preserving_flow_transformation_3d" => (32768, 1),
        "screenshaver.coordinates.divergence_free_procedural_flow_field_2d" => (4096, 1),
        "screenshaver.geometry.concentric_axial_primitive_field_3d" => (32768, 1),
        "screenshaver.coordinates.spherical_radial_coordinate_warp_3d" => (2048, 1),

        "screenshaver.fields.iterative_orbit_correlation_field_3d" => (32768, 1),
        "screenshaver.geometry.radial_branched_distance_field_2d" => (262144, 1),
        "screenshaver.coordinates.complex_plane_transformation_3d" => (1024, 1),
        "screenshaver.fields.periodic_cell_envelope_2d" => (1024, 1),
        "screenshaver.fields.nonlinear_harmonic_feedback_field_2d" => (131072, 1),
        "screenshaver.math.differentiable_absolute_response" => (256, 1),
        "screenshaver.noise.simplex_gradient_noise_3d" => (4096, 1),
        "screenshaver.math.wavelength_dependent_refractive_index" => (512, 1),
        "screenshaver.color.xyz_linear_rgb_conversion" => (384, 1),
        "screenshaver.fields.ordered_bayer_sampling_field_2d" => (512, 1),
        "screenshaver.coordinates.radially_modulated_rotation_2d" => (2048, 1),
        "screenshaver.fields.orthogonal_product_flare_field_2d" => (1024, 1),
        "screenshaver.geometry.differential_harmonic_path_3d" => (1536, 1),
        "screenshaver.geometry.concave_star_polygon_distance_field_2d" => (65536, 1),
        "screenshaver.compositing.alpha_aware_rgb_compositor" => (512, 1),
        "screenshaver.geometry.generalized_annular_cross_section_field_3d" => (1536, 1),
        "screenshaver.math.logistic_sigmoid_response" => (256, 1),
        "screenshaver.coordinates.recursive_rectangular_subdivision_field_2d" => (32768, 1),
        "screenshaver.fields.analytical_bokeh_response_3d" => (1024, 1),
        "screenshaver.fields.length_gated_segment_field_2d" => (512, 1),
        "screenshaver.noise.procedural_b_spline_profile_1d" => (2048, 1),
        "screenshaver.fields.height_profile_boundary_field_2d" => (384, 1),
        "screenshaver.compositing.material_aware_field_selector" => (256, 1),
        "screenshaver.coordinates.polygonal_revolution_coordinates_3d" => (1536, 1),
        "screenshaver.geometry.generalized_polyhedral_projection_field_3d" => (2048, 1),
        "screenshaver.geometry.analytical_minkowski_tube_intersection_3d" => (2048, 1),
        "screenshaver.fields.four_dimensional_cyclic_trigonometric_field" => (1024, 1),
        "screenshaver.geometry.convex_faced_box_field_3d" => (1024, 1),
        "screenshaver.coordinates.probabilistic_hierarchical_grid_coordinates_2d" => (8192, 1),
        "screenshaver.volumetrics.tornadic_vortices_field_3d" => (1024, 1),
        "screenshaver.fields.lava_lamp_field_2d" => (768, 1),
        "screenshaver.geometry.deforming_hilbert_curve_3d" => (16384, 1),
        "screenshaver.geometry.alexander_horned_sphere" => (4096, 1),
        "screenshaver.geometry.polytope_120_cell_3d" => (4096, 1),
        "screenshaver.particles.bezier_curve_particle_system_3d" => (3456, 1),
        "screenshaver.patterns.stochastic_maze_field_2d" => (1024, 1),
        "screenshaver.patterns.mosaic_tiling_field_2d" => (1536, 1),
        "screenshaver.patterns.poincare_disk_tiling_2d" => (2048, 1),
        "screenshaver.patterns.spur_gear_train_2d" => (2048, 1),
        "screenshaver.patterns.polyomino_tiling_field_2d" => (1280, 1),
        "screenshaver.fields.truchet_tile_distance_field_2d" => (8192, 1),
        "screenshaver.lighting.ggx_microfacet_lighting" => (2048, 1),
        "screenshaver.coordinates.iterative_vector_reflection_field_2d" => (65536, 1),
        "screenshaver.geometry.ray_disc_intersection_3d" => (2048, 1),
        "screenshaver.coordinates.complex_arithmetic_transformation_2d" => (2048, 1),
        "screenshaver.fields.harmonic_interval_array_field_2d" => (65536, 1),
        "screenshaver.coordinates.axially_modulated_coordinate_warp_2d" => (2048, 1),
        "screenshaver.geometry.superformula_field_2d" => (2048, 1),
        "screenshaver.geometry.superformula_surface_field_3d" => (4096, 1),
        "screenshaver.geometry.superquadric_surface_field_3d" => (2048, 1),
        "screenshaver.geometry.trochoidal_curve_field_2d" => (524288, 1),
        "screenshaver.geometry.trochoidal_curve_accumulation_2d" => (22528, 1),
        "screenshaver.geometry.spirographic_gear_curve_field_2d" => (73856, 1),
        "screenshaver.geometry.spirographic_gear_curve_field_3d" => (2300000, 1),
        "screenshaver.optics.spectrally_dispersed_ribbon_field_2d" => (2800, 1),
        "screenshaver.geometry.seeded_curved_lattice_bond_field_3d" => (24080, 1),
        "screenshaver.coordinates.continuous_plane_to_sphere_projection_3d" => (640, 1),
        "screenshaver.dynamics.radial_surface_runoff_droplet_field_2d" => (3400, 1),
        "screenshaver.dynamics.advected_liquid_jet_field_3d" => (7600, 1),
        "screenshaver.optics.spherical_faceted_specular_reflector_3d" => (1728, 1), // constant-work sphere, facet selection and analytic illumination
        "screenshaver.volumetrics.analytical_volumetric_beam_array_3d" => (7200, 1),
        crate::maker_compiler::delaunay::ID => (20500, 1),
        "screenshaver.lighting.orbiting_point_light_array_3d" => (4096, 1),
        "screenshaver.fractals.affine_fold_carpet_accumulation_2d" => (4096, 1),
        "screenshaver.fractals.generalized_koch_fractal_boundary_field_2d" => (262144, 1),
        "screenshaver.geometry.generalized_enneper_surface_field_3d" => (360000, 1),
        "screenshaver.fields.nonlinear_reaction_advection_feedback_field_2d" => (1024, 1),
        "screenshaver.optics.spectral_thin_film_interference_response" => (12288, 1),
        "screenshaver.lighting.procedural_enclosure_environment_3d" => (1024, 1),
        "screenshaver.fields.vorticity_streamfunction_fluid_simulation_field_2d" => (2048, 1),
        "screenshaver.geometry.axially_modulated_oblique_lattice_field_3d" => (20736, 1),
        "screenshaver.volumetrics.adaptive_chromatic_proximity_ray_integrator_3d" => (16384, 256),
        "screenshaver.dynamics.geodesic_surface_wave_field_3d" => (16384, 1),
        "screenshaver.geometry.pursuit_polygon_color_accumulation_2d" => (1536, 1),
        "screenshaver.patterns.moire_grating_accumulation_2d" => (192, 1),
        "screenshaver.geometry.cassini_oval_accumulation_2d" => (1536, 1),
        "screenshaver.fields.mandelbox_distance_estimation_field_3d" => (16384, 1),
        "screenshaver.fields.quaternion_julia_field_3d" => (32768, 1),
        "screenshaver.fields.apollonian_circle_packing_field_2d" => (262144, 1),
        "screenshaver.fields.lyapunov_fractal_field_2d" => (65536, 1),
        "screenshaver.fields.newton_convergence_fractal_field_2d" => (262144, 1),
        "screenshaver.color.complex_domain_coloring" => (1024, 1),
        "screenshaver.geometry.torus_knot_link_field_3d" => (4194304, 1),
        "screenshaver.coordinates.hopf_fibration_coordinate_field_3d" => (2048, 1),
        "screenshaver.geometry.algebraic_implicit_surface_field_3d" => (2048, 1),
        "screenshaver.fields.spherical_harmonic_field_3d" => (8192, 1),
        "screenshaver.math.bessel_function_field" => (32768, 1),
        "screenshaver.fields.zernike_polynomial_field_2d" => (4096, 1),
        "screenshaver.fields.standing_wave_nodal_field_2d" => (2048, 1),
        "screenshaver.dynamics.cymatic_resonance_mandala_2d" => (8192, 1),
        "screenshaver.geometry.cassini_oval_field_2d" => (512, 1),
        "screenshaver.fields.triangular_lattice_cellular_field_2d" => (32768, 1),
        "screenshaver.fields.quadratic_complex_escape_time_field_2d" => (262144, 1),
        "screenshaver.coordinates.strip_indexed_coordinate_displacement_2d" => (2048, 1),
        "screenshaver.coordinates.iterative_complex_rational_warp_2d" => (65536, 1),
        "screenshaver.geometry.multiscale_polygonal_contour_field_2d" => (131072, 1),
        "screenshaver.geometry.dislocated_nested_polygon_field_2d" => (131072, 1),
        "screenshaver.geometry.dislocated_nested_supershape_field_2d" => (16384, 1),
        "screenshaver.geometry.dislocated_polygon_stack_field_3d" => (5376, 1),
        "screenshaver.geometry.pursuit_polygon_stack_3d" => (6920, 1),
        "screenshaver.geometry.dislocated_nested_shell_field_3d" => (1536, 1),
        "screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d" => (8592, 1),
        "screenshaver.geometry.branching_nested_contour_accumulation_2d" => (15488, 1),
        "screenshaver.geometry.circle_arrangement_intersection_field_2d" => (16384, 1),
        "screenshaver.geometry.tangent_normal_envelope_accumulation_2d" => (12288, 1),
        "screenshaver.geometry.proximity_network_accumulation_2d" => (262144, 1),
        "screenshaver.geometry.spherical_geodesic_web_accumulation_3d" => (34816, 1),
        "screenshaver.geometry.parametric_curve_bundle_accumulation_2d" => (49152, 1),
        "screenshaver.geometry.kinematic_shape_echo_accumulation_2d" => (8192, 1),
        "screenshaver.geometry.swept_cross_section_accumulation_field_3d" => (384, 1),
        "screenshaver.geometry.multi_slice_polytope_accumulation_field_4d" => (2048, 1),
        "screenshaver.noise.fractal_triangle_wave_noise_2d" => (32768, 1),
        "screenshaver.noise.fractal_simplex_noise_3d" => (65536, 1),
        "screenshaver.coordinates.product_harmonic_coordinate_warp_2d" => (8192, 1),
        "screenshaver.coordinates.vortex_street_advection_2d" => (262144, 1),
        "screenshaver.coordinates.voxel_cell_coordinates_3d" => (512, 1),
        "screenshaver.fields.surface_gradient_optical_response_2d" => (512, 1),
        "screenshaver.fields.envelope_modulated_wave_ribbon_2d" => (2048, 1),
        "screenshaver.fields.radial_wave_interference_field_2d" => (65536, 1),
        "screenshaver.fields.multiscale_power_fold_field_3d" => (8192, 1),
        "screenshaver.fields.iterative_trigonometric_proximity_field_2d" => (131072, 1),
        "screenshaver.fields.multiscale_randomized_filament_field_2d" => (65536, 1),
        "screenshaver.coordinates.logarithmic_spherical_coordinates_3d" => (1024, 1),
        "screenshaver.fields.multiscale_harmonic_recurrence_field_3d" => (16384, 1),
        "screenshaver.geometry.animated_smooth_sphere_union_field_3d" => (32768, 1),
        "screenshaver.coordinates.cross_product_trigonometric_warp_3d" => (2048, 1),
        "screenshaver.fields.logarithmic_frequency_sweep_field_2d" => (2048, 1),
        "screenshaver.noise.localized_directional_kernel_noise_2d" => (32768, 1),
        "screenshaver.geometry.depth_coupled_harmonic_surface_field_3d" => (4096, 1),
        "screenshaver.lighting.directional_softmax_environment_lighting" => (4096, 1),
        "screenshaver.lighting.thin_film_interference_rgb_response" => (1024, 1),
        "screenshaver.fields.spherical_power_fractal_field_3d" => (32768, 1),
        "screenshaver.geometry.indexed_spatial_ring_field_3d" => (32768, 1),
        "screenshaver.coordinates.partial_revolution_coordinates_3d" => (2048, 1),
        "screenshaver.fields.rotated_harmonic_fractal_field_2d" => (16384, 1),
        "screenshaver.coordinates.radially_modulated_affine_warp_2d" => (1024, 1),
        "screenshaver.coordinates.expanding_comoving_coordinates_3d" => (512, 1),
        "screenshaver.fields.modulated_spherical_shell_density_field_3d" => (2048, 1),
        "screenshaver.coordinates.toroidal_helical_coordinate_warp_3d" => (2048, 1),
        "screenshaver.noise.simplex_gradient_noise_2d" => (2048, 1),
        "screenshaver.color.yiq_hue_rotation" => (512, 1),
        "screenshaver.animation.cell_indexed_temporal_oscillator_2d" => (2048, 1),
        "screenshaver.coordinates.bipolar_distance_coordinates_2d" => (1024, 1),
        "screenshaver.coordinates.ring_indexed_angular_coordinates_2d" => (2048, 1),
        "screenshaver.coordinates.penrose_tiling_coordinate_field_2d" => (524288, 1),
        "screenshaver.coordinates.ammann_beenker_tiling_field_2d" => (524288, 1),
        "screenshaver.coordinates.hyperbolic_model_conversion_2d" => (4096, 1),
        "screenshaver.coordinates.schottky_group_limit_field_2d" => (32768, 1),
        "screenshaver.coordinates.generalized_nonlinear_attractor_transformation_2d" => (65536, 1),
        "screenshaver.coordinates.chirikov_standard_map_2d" => (32768, 1),
        "screenshaver.fields.catastrophe_geometry_field" => (8192, 1),
        "screenshaver.fields.generalized_sparse_gabor_noise_3d" => (131072, 1),
        "screenshaver.fields.anisotropic_cellular_distance_field_3d" => (262144, 1),
        "screenshaver.fields.airy_function_response" => (32768, 1),
        "screenshaver.fields.weighted_power_diagram_field_2d" => (65536, 1),
        "screenshaver.fields.spherical_voronoi_field_3d" => (262144, 1),
        "screenshaver.fields.generalized_ruled_surface_mapping_3d" => (8192, 1),
        "screenshaver.fields.hexagonal_dendritic_snowflake_field_2d" => (32768, 1),
        "screenshaver.fields.akhmediev_breather_field" => (8192, 1),
        "screenshaver.fields.talbot_diffraction_field_2d" => (65536, 1),
        "screenshaver.fields.mathieu_function_response" => (524288, 1),
        "screenshaver.fields.projective_cross_ratio_transformation_2d" => (4096, 1),
        "screenshaver.fields.polarization_stokes_transformation" => (8192, 1),
        "screenshaver.fields.rayleigh_spectral_scattering_response" => (4096, 1),
        "screenshaver.fields.analytical_rainbow_angular_response" => (8192, 1),
        "screenshaver.fields.fresnel_zone_plate_field_2d" => (4096, 1),
        "screenshaver.fields.conoscopic_interference_field_2d" => (8192, 1),
        "screenshaver.fields.villarceau_circle_field_3d" => (8192, 1),
        "screenshaver.fields.generalized_hyperspherical_projection_4d" => (8192, 1),
        "screenshaver.fields.quasicrystalline_interference_field_3d" => (8192, 1),
        "screenshaver.fields.reciprocal_lattice_interference_field_2d" => (65536, 1),
        "screenshaver.fields.diamond_crystal_lattice_field_3d" => (16384, 1),
        "screenshaver.fields.generalized_bravais_lattice_field_3d" => (8192, 1),
        "screenshaver.fields.viviani_curve_field_3d" => (262144, 1),
        "screenshaver.fields.tractrix_curve_field_2d" => (262144, 1),
        "screenshaver.fields.clothoid_curve_field_2d" => (524288, 1),
        "screenshaver.fields.modular_fundamental_domain_field_2d" => (32768, 1),
        "screenshaver.fields.modular_j_invariant_response_2d" => (262144, 1),
        "screenshaver.fields.jacobi_theta_function_field_2d" => (65536, 1),
        "screenshaver.fields.ford_circle_packing_field_2d" => (262144, 1),
        "screenshaver.fields.quadratic_residue_pattern_field_2d" => (32768, 1),
        "screenshaver.fields.capillary_gravity_wave_field_2d" => (32768, 1),
        "screenshaver.fields.gerstner_wave_surface_mapping_3d" => (8192, 1),
        "screenshaver.fields.generalized_mobius_strip_surface_mapping_3d" => (8192, 1),
        "screenshaver.fields.generalized_spatial_braid_field_3d" => (32768, 1),
        "screenshaver.fields.aeolian_ripple_field_2d" => (4096, 1),
        "screenshaver.fields.generalized_columnar_joint_field_3d" => (65536, 1),
        "screenshaver.procedural_textures.marble_vein_field_3d" => (192, 1),
        "screenshaver.procedural_textures.ceramic_glaze_crackle_2d" => (5632, 1),
        "screenshaver.fields.geological_strata_field_3d" => (4096, 1),
        "screenshaver.fields.hierarchical_drainage_ridge_field_2d" => (32768, 1),
        "screenshaver.fields.analytical_terrain_erosion_field_2d" => (8192, 1),
        "screenshaver.fields.quaternion_dynamical_transformation_3d" => (65536, 1),
        "screenshaver.fields.planar_symplectic_map_in_3d" => (65536, 1),
        "screenshaver.fields.chaotic_trajectory_proximity_field_3d" => (1048576, 1),
        "screenshaver.fields.generalized_chaotic_flow_transformation_3d" => (131072, 1),
        "screenshaver.lighting.procedural_microfacet_glint_field" => (8192, 1),
        "screenshaver.lighting.retroreflective_material_response" => (2048, 1),
        "screenshaver.lighting.analytical_subsurface_scattering_response" => (4096, 1),
        "screenshaver.lighting.pearlescent_material_response" => (2048, 1),
        "screenshaver.lighting.oren_nayar_diffuse_lighting" => (4096, 1),
        "screenshaver.camera.helical_camera_path" => (8192, 1),
        "screenshaver.camera.cinematic_camera_sway" => (8192, 1),
        "screenshaver.camera.camera_dolly_zoom_controller" => (8192, 1),
        "screenshaver.camera.orthographic_camera_ray_generator" => (8192, 1),
        "screenshaver.camera.panoramic_camera_ray_generator" => (8192, 1),
        "screenshaver.camera.cylindrical_camera_ray_generator" => (8192, 1),
        "screenshaver.camera.generalized_fisheye_camera_ray_generator" => (8192, 1),
        "screenshaver.camera.camera_roll_orientation_transformation" => (8192, 1),
        "screenshaver.compositing.generalized_artistic_rgb_blend" => (8192, 1),
        "screenshaver.compositing.porter_duff_composition_operator" => (8192, 1),
        "screenshaver.compositing.luminance_preserving_color_compositor" => (8192, 1),
        "screenshaver.compositing.component_based_color_blend" => (8192, 1),
        "screenshaver.compositing.depth_weighted_layer_compositor" => (8192, 1),
        "screenshaver.compositing.optical_density_compositor" => (8192, 1),
        "screenshaver.compositing.emission_absorption_compositor" => (8192, 1),
        "screenshaver.compositing.multiband_scalar_mask_compositor" => (8192, 1),
        "screenshaver.compositing.energy_conserving_material_blend" => (8192, 1),
        "screenshaver.animation.damped_spring_animation_response" => (8192, 1),
        "screenshaver.animation.generalized_adsr_envelope" => (8192, 1),
        "screenshaver.animation.cubic_bezier_timing_curve" => (32768, 1),
        "screenshaver.animation.multi_harmonic_temporal_oscillator" => (8192, 1),
        "screenshaver.animation.quasiperiodic_temporal_controller" => (8192, 1),
        "screenshaver.animation.asymmetric_cycle_controller" => (8192, 1),
        "screenshaver.animation.temporal_wave_packet_envelope" => (8192, 1),
        "screenshaver.animation.periodic_temporal_chirp" => (8192, 1),
        "screenshaver.animation.spatially_propagating_animation_phase" => (8192, 1),
        "screenshaver.animation.generalized_temporal_phase_sequencer" => (8192, 1),
        "screenshaver.noise.wavelet_noise_approximation_2d" => (262144, 1),
        "screenshaver.noise.sparse_convolution_noise_2d" => (65536, 1),
        "screenshaver.noise.sparse_convolution_noise_3d" => (131072, 1),
        "screenshaver.noise.curl_noise_field_2d" => (131072, 1),
        "screenshaver.noise.curl_noise_field_3d" => (524288, 1),
        "screenshaver.noise.hybrid_multifractal_noise_2d" => (262144, 1),
        "screenshaver.noise.heterogeneous_terrain_noise_3d" => (262144, 1),
        "screenshaver.noise.seamless_periodic_gradient_noise_2d" => (32768, 1),
        "screenshaver.noise.seamless_looping_noise_2d" => (32768, 1),
        "screenshaver.noise.procedural_impulse_noise_2d" => (65536, 1),
        "screenshaver.math.generalized_smooth_minimum_maximum" => (8192, 1),
        "screenshaver.math.generalized_power_mean" => (8192, 1),
        "screenshaver.math.wavelet_basis_response" => (8192, 1),
        "screenshaver.math.error_function_response" => (8192, 1),
        "screenshaver.math.lambert_w_function_response" => (65536, 1),
        "screenshaver.math.generalized_quantization_response" => (8192, 1),
        "screenshaver.math.continued_fraction_response" => (32768, 1),
        "screenshaver.math.softmax_weight_distribution" => (8192, 1),
        "screenshaver.color.perceptually_uniform_color_gradient" => (8192, 1),
        "screenshaver.color.cubehelix_color_palette" => (8192, 1),
        "screenshaver.color.spectral_wavelength_color_response" => (8192, 1),
        "screenshaver.color.chromatic_adaptation_transformation" => (8192, 1),
        "screenshaver.color.lift_gamma_gain_color_grading" => (8192, 1),
        "screenshaver.color.asc_cdl_color_transformation" => (8192, 1),
        "screenshaver.color.selective_hue_range_adjustment" => (8192, 1),
        "screenshaver.color.split_tone_color_grading" => (8192, 1),
        "screenshaver.color.luminance_based_color_quantization" => (8192, 1),
        "screenshaver.color.ordered_color_dithering" => (8192, 1),
        "screenshaver.artistic_rendition.film_grain" => (192, 1),
        "screenshaver.artistic_rendition.luminance_halftone" => (160, 1),
        "screenshaver.color.perceptual_gamut_compression" => (65536, 1),
        "screenshaver.color.polynomial_color_palette" => (8192, 1),
        "screenshaver.lighting.conductor_fresnel_rgb_response" => (8192, 1),
        "screenshaver.lighting.ward_anisotropic_specular_response" => (8192, 1),
        "screenshaver.lighting.velvet_fabric_sheen_response" => (8192, 1),
        "screenshaver.lighting.clearcoat_layer_lighting" => (8192, 1),
        "screenshaver.lighting.spherical_harmonic_environment_lighting" => (8192, 1),
        "screenshaver.lighting.analytical_spotlight_illumination" => (8192, 1),
        "screenshaver.lighting.analytical_tube_light_response" => (32768, 1),
        "screenshaver.lighting.analytical_disk_light_response" => (65536, 1),
        "screenshaver.lighting.atmospheric_height_fog" => (8192, 1),
        "screenshaver.lighting.two_tone_gooch_shading" => (4096, 1),
        "screenshaver.lighting.anisotropic_microfacet_lighting" => (8192, 1),
        "screenshaver.lighting.birefringent_retardation_color" => (8192, 1),
        "screenshaver.optics.projected_water_caustics" => (4096, 1),
        "screenshaver.fields.analytical_optical_caustic_field" => (262144, 1),
        "screenshaver.lighting.diffraction_grating_spectrum" => (65536, 1),
        "screenshaver.geometry.enneper_surface_mapping_3d" => (8192, 1),
        crate::maker_compiler::meshes::BOY => (8192, 1),
        crate::maker_compiler::meshes::MORIN => (12288, 1),
        crate::maker_compiler::meshes::PRISM => (8192, 1),
        "screenshaver.geometry.poncelet_billiard_accumulation_2d" => (6400, 1),
        "screenshaver.geometry.hopf_fibration_fiber_field_3d" => (2400, 1),
        crate::maker_compiler::meshes::JITTERBUG => (2200, 1),
        "screenshaver.geometry.hyperbolic_honeycomb_field_3d" => (6500, 1),
        crate::maker_compiler::meshes::ROLLER|crate::maker_compiler::meshes::ARCHIM => (6000, 1),
        "screenshaver.geometry.pinwheel_substitution_tiling_2d" => (1100, 1),
        crate::maker_compiler::meshes::KLEIN|crate::maker_compiler::meshes::CATENOID => (16384, 1),
        crate::maker_compiler::meshes::COSTA => (12000, 1),
        "screenshaver.geometry.constant_width_curve_accumulation_2d" => (6400, 1),
        crate::maker_compiler::meshes::RASTER => (4096, 1),
        "screenshaver.geometry.dini_surface_mapping_3d" => (8192, 1),
        "screenshaver.geometry.projective_surface_mapping_3d" => (8192, 1),
        "screenshaver.geometry.regular_polytope_spatial_projection_field_3d" => (131072, 1),
        "screenshaver.coordinates.polygonal_conformal_mapping_2d" => (16384, 1),
        "screenshaver.coordinates.hyperbolic_tessellation_field_2d" => (32768, 1),
        "screenshaver.coordinates.archimedean_tiling_coordinates_2d" => (8192, 1),
        "screenshaver.fields.phyllotactic_point_distribution_field" => (262144, 1),
        "screenshaver.geometry.damped_harmonic_curve_field_2d" => (524288, 1),
        "screenshaver.geometry.classical_polar_curve_field_2d" => (524288, 1),
        "screenshaver.geometry.curvature_based_curve_field_2d" => (4194304, 1),
        "screenshaver.geometry.bezier_curve_field_2d" => (524288, 1),
        "screenshaver.geometry.recursive_space_filling_curve_field_2d" => (2097152, 1),
        "screenshaver.math.orthogonal_polynomial_response" => (4096, 1),
        "screenshaver.fields.analytical_diffraction_response" => (32768, 1),
        "screenshaver.fields.gaussian_beam_mode_field" => (8192, 1),
        "screenshaver.fields.hydrogenic_orbital_field_3d" => (8192, 1),
        "screenshaver.fields.analytical_soliton_wave_field" => (2048, 1),
        "screenshaver.math.jacobi_elliptic_function_response" => (262144, 1),
        "screenshaver.math.fresnel_integral_response" => (65536, 1),
        "screenshaver.coordinates.joukowski_coordinate_transformation_2d" => (512, 1),
        "screenshaver.coordinates.generalized_curvilinear_coordinates_2d" => (2048, 1),
        "screenshaver.coordinates.generalized_curvilinear_coordinates_3d" => (2048, 1),
        "screenshaver.color.oklab_oklch_color_conversion" => (1024, 1),
        "screenshaver.color.cie_lab_lch_color_conversion" => (1024, 1),
        "screenshaver.geometry.triply_periodic_surface_field_3d" => (2048, 1),
        "screenshaver.geometry.dupin_cyclide_field_3d" => (1024, 1),
        "screenshaver.geometry.clifford_torus_projection_field" => (1024, 1),
        "screenshaver.geometry.four_dimensional_rotation_transformation" => (1024, 1),
        "screenshaver.geometry.projected_hypercube_wireframe_field_2d" => (524288, 1),
        "screenshaver.fields.variable_radius_disc_chain_field_2d" => (16384, 1),
        "screenshaver.coordinates.reflection_axis_distance_coordinates_2d" => (2048, 1),
        "screenshaver.coordinates.component_wise_coordinate_transformation_2d" => (4096, 1),
        "screenshaver.geometry.axial_harmonic_tube_field_3d" => (8192, 1),
        "screenshaver.geometry.gothic_vault_tracery_field_3d" => (4096, 1),
        "screenshaver.geometry.procedural_city_block_field_3d" => (4096, 1),
        "screenshaver.particles.live_murmuration_field_2d" => (64, 1),
        "screenshaver.particles.live_fish_school_field_2d" => (64, 1),
        "screenshaver.geometry.differential_growth_curve_field_2d" => (4096, 1),
        "screenshaver.geometry.hierarchical_voxel_subdivision_field_3d" => (350000, 1),
        "screenshaver.volumetrics.sdf_to_volumetric_density_field_3d" => (160, 1),
        "screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d" => (8192, 64),
        "screenshaver.volumetrics.procedural_cloud_bank_density_field_3d" => (1024, 1),
        "screenshaver.volumetrics.filamentary_nebula_density_field_3d" => (1280, 1),
        "screenshaver.volumetrics.volumetric_flame_temperature_field_3d" => (1024, 1),
        "screenshaver.volumetrics.buoyant_smoke_plume_density_field_3d" => (1024, 1),
        "screenshaver.volumetrics.vortex_smoke_ring_density_field_3d" => (40_000, 1),
        "screenshaver.volumetrics.supernova_remnant_pulsar_field_3d" => (43_000, 1),
        "screenshaver.volumetrics.spiral_galaxy_gas_dust_field_3d" => (1280, 1),
        "screenshaver.volumetrics.volumetric_local_light_integrator_3d" => (23040, 384),
        "screenshaver.volumetrics.spherical_planetary_atmosphere_renderer_3d" => (24000, 1),
        "screenshaver.lighting.generalized_sdf_soft_shadow_integrator_3d" => (5120, 160),
        "screenshaver.materials.procedural_surface_relief_normal_3d" => (256, 5),
        crate::maker_compiler::ENCAPSULATION_ID => (30000, 450),
        "screenshaver.optics.spectral_dispersion_dielectric_tracer_3d" => (32768, 460),
        "screenshaver.optics.sdf_optical_thickness_sampler_3d" => (1536, 48),
        "screenshaver.materials.multilayer_interference_material_response" => (4096, 1),
        "screenshaver.procedural_textures.condensation_rivulet_lens_field_2d" => (1536, 1),
        "screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d" => (384, 1),
        "screenshaver.artistic_rendition.watercolor_wash_pigment_granulation_2d" => (384, 1),
        "screenshaver.geometry.faceted_crystal_cluster_field_3d" => (2304, 1),
        "screenshaver.environment.procedural_planetary_surface_biome_field_3d" => (3072, 1),
        "screenshaver.environment.lunar_impact_crater_field_3d" => (8192, 1),
        "screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d" => (768, 1),
        "screenshaver.materials.surface_weathering_patina_field_3d" => (1536, 1),
        "screenshaver.optics.optical_lens_ghost_anamorphic_flare_2d" => (2048, 1),
        "screenshaver.optics.ice_crystal_halo_parhelia_field_3d" => (512, 1),
        "screenshaver.environment.shoreline_foam_wave_break_field_2d" => (768, 1),
        "screenshaver.volumetrics.planetary_ring_system_density_field_3d" => (512, 1),
        "screenshaver.environment.solar_photosphere_granulation_field_3d" => (3072, 1),
        crate::maker_compiler::DEFOCUS_ID => (2200, 1),
        crate::maker_compiler::MULTI_SURFACE_ID => (5248, 256),
        "screenshaver.fields.competitive_cellular_automaton_field_2d" => (1024, 1),
        "screenshaver.fields.phase_separation_coarsening_field_2d" => (1536, 1),
        "screenshaver.coordinates.iterative_inversion_orbit_statistics_3d" => (7168, 1),
        "screenshaver.geometry.adaptive_sdf_voxelization_field_3d" => (400000, 1),
        "screenshaver.geometry.differential_growth_curve_field_3d" => (12288, 1),
        "screenshaver.particles.interactive_vortex_particles_2d" => (512, 1),
        "screenshaver.particles.live_gravitational_attraction_field_2d" => (256, 1),
        // One bounded five-sample feedback stencil plus bilinear Image sampling.
        "screenshaver.fields.reaction_diffusion_field_2d" => (256, 1),
        "screenshaver.fields.flow_advected_ink_2d" => (384, 1),
        "screenshaver.compositing.optical_feedback_chamber_2d" => (384, 1),
        "screenshaver.fields.capillary_ink_on_paper_2d" => (768, 1),
        "screenshaver.fields.magnetic_domain_mosaic_2d" => (768, 1),
        "screenshaver.fields.crystal_frost_growth_2d" => (768, 1),
        "screenshaver.fields.damped_ripple_field_2d" => (512, 1),
        "screenshaver.fields.erosion_sediment_field_2d" => (512, 1),
        "screenshaver.geometry.bouncing_text_block_3d" => (512, 1),
        "screenshaver.patterns.perspective_text_crawl_2d" => (1024, 1),
        "screenshaver.geometry.epicycle_accumulation_2d" => (3072, 1),
        // Angular pore field and a bounded loop over 12 spine and collar axes.
        "screenshaver.geometry.radiolarian_shell_3d" => (768, 1),
        "screenshaver.geometry.inward_polyp_array_3d" => (4096, 1),
        "screenshaver.geometry.fractal_tunnel_field_3d" => (768, 1),
        // Allow for separate evaluation of the Color and Mask expressions.
        "screenshaver.fields.ferrofluid_spike_field_2d" => (256, 1),
        "screenshaver.fields.jacobs_ladder_2d" => (2048, 1),
        "screenshaver.fields.fiber_optic_splay_2d" => (3072, 1),
        "screenshaver.fields.slime_trail_network_2d" => (512, 1),
        "screenshaver.compositing.twisted_slit_scan_2d" => (512, 2),
        "screenshaver.compositing.persistent_trail_accumulation_2d" => (208, 2),
        "screenshaver.fields.seeded_streamline_ribbon_accumulation_2d" => (8192, 1),
        "screenshaver.geometry.parametric_bridge_tube_field_3d" => (2048, 1),
        "screenshaver.fields.bidirectional_path_pulse" => (64, 1),
        "screenshaver.coordinates.radial_wave_coordinate_displacement_3d" => (4096, 1),
        "screenshaver.geometry.orthogonal_beam_lattice_field_3d" => (4096, 1),
        "screenshaver.fields.rotational_orbit_trap_field_2d" => (65536, 1),
        "screenshaver.geometry.radial_tapered_primitive_array_field_3d" => (65536, 1),
        "screenshaver.geometry.polyhedral_edge_network_field_3d" => (524288, 1),
        "screenshaver.geometry.fullerene_cage_field_3d" => (16384, 1),
        "screenshaver.coordinates.equirectangular_spherical_coordinates" => (2048, 1),
        "screenshaver.coordinates.rgb_to_vector_transformation_2d" => (1024, 1),
        "screenshaver.coordinates.iterative_polar_feedback_warp_2d" => (65536, 1),
        "screenshaver.coordinates.hyperbolic_model_conversion_3d" => (4096, 1),
        "screenshaver.coordinates.hyperbolic_translation_3d" => (8192, 1),
        "screenshaver.fields.gradient_compensated_contour_field" => (2048, 1),
        "screenshaver.geometry.height_field_ray_intersection_3d" => (640, 43),
        "screenshaver.dynamics.binary_merger_wave_field_2d" => (220, 1),
        "screenshaver.artistic_rendition.engraved_contour_accumulation_2d" => (224, 1),
        "screenshaver.patterns.edge_matched_ribbon_accumulation_2d" => (1536, 1),
        "screenshaver.geometry.rotational_segment_network_field_2d" => (262144, 1),
        "screenshaver.geometry.modular_cardioid_web_2d" => (16384, 1),
        "screenshaver.geometry.projected_polyhedral_array_field_2d" => (4194304, 1),
        "screenshaver.geometry.analytical_sphere_projection_2d" => (4096, 1),
        "screenshaver.fields.indexed_angular_radial_superposition_field_2d" => (131072, 1),
        "screenshaver.fields.radially_modulated_filament_field_3d" => (262144, 1),
        "screenshaver.fields.bilinear_reciprocal_response_field_2d" => (4096, 1),
        "screenshaver.geometry.temporal_harmonic_segment_field_2d" => (524288, 1),
        "screenshaver.geometry.phase_modulated_orbital_grid_field_2d" => (65536, 1),
        "screenshaver.fields.scalar_band_envelope" => (2048, 1),
        "screenshaver.fields.directional_quantization_field_3d" => (2048, 1),
        "screenshaver.fields.angular_modulated_radial_band_field_2d" => (4096, 1),
        "screenshaver.fields.harmonic_point_distribution_field_2d" => (262144, 1),
        "screenshaver.color.rgb_vector_rotation" => (512, 1),
        "screenshaver.geometry.periodic_hyperspherical_shell_field" => (1024, 1),
        "screenshaver.fields.traveling_segment_pulse_field_2d" => (1024, 1),
        "screenshaver.compositing.rgb_intensity_to_alpha_decomposition" => (256, 1),
        "screenshaver.coordinates.orthographic_fisheye_ray_projection" => (1024, 1),
        "screenshaver.geometry.symmetric_diagonal_line_field_3d" => (2048, 1),
        "screenshaver.coordinates.harmonic_revolution_coordinates_3d" => (2048, 1),
        "screenshaver.coordinates.rotating_polygon_face_coordinates_2d" => (8192, 1),
        "screenshaver.math.rational_sigmoid_response" => (256, 1),        "screenshaver.animation.beat_phase_envelope" => (8, 1),
        "screenshaver.animation.cyclic_scalar_spline" => (40, 1),
        "screenshaver.animation.cyclic_three_state_blend" => (27, 1),
        "screenshaver.animation.easing_curve" => (256, 1),
        "screenshaver.animation.interpolated_procedural_sequence" => (32, 1),
        "screenshaver.animation.looping_time_controller" => (8, 1),
        "screenshaver.animation.modulated_travel_time" => (9, 1),
        "screenshaver.animation.particle_lifetime_envelope" => (16, 1),
        "screenshaver.animation.phased_step_cycle" => (38, 1),
        "screenshaver.animation.ping_pong_oscillator" => (11, 1),
        "screenshaver.animation.staggered_emission_phase" => (9, 1),
        "screenshaver.camera.look_at_camera_direction" => (18, 1),
        "screenshaver.camera.sinusoidal_path" => (8, 1),
        "screenshaver.color.alternating_3d_cell_color" => (10, 1),
        "screenshaver.color.angular_wave_background" => (18, 1),
        "screenshaver.color.cosine_palette" => (15, 1),
        "screenshaver.color.distance_hue_mapping" => (8, 1),
        "screenshaver.color.field_accumulation" => (8, 1),
        "screenshaver.color.filmic_tonemapping" => (8, 1),
        "screenshaver.color.linear_rgb_gradient" => (9, 1),
        "screenshaver.color.multi_stop_rgb_gradient" => (1168, 1),
        "screenshaver.color.primary_spectrum_palette" => (12, 1),
        "screenshaver.color.procedural_sine_rgb" => (25, 1),
        "screenshaver.color.radial_edge_hue_blend" => (9, 1),
        "screenshaver.color.rgb_channel_remap" => (8, 1),
        "screenshaver.color.rgb_power_colorizer" => (10, 1),
        "screenshaver.color.rgb_to_alpha" => (8, 1),
        "screenshaver.color.smooth_hsv_color" => (8, 1),
        "screenshaver.color.thermal_emission_palette" => (16, 1),
        "screenshaver.color.three_color_cycling_palette" => (8, 1),
        "screenshaver.color.weighted_rgb_colorizer" => (9, 1),
        "screenshaver.compositing.masked_color_blend" => (8, 1),
        "screenshaver.color.interwoven_color_compositor" => (128, 1),
        "screenshaver.compositing.rgb_color_compositor" => (14, 1),
        "screenshaver.compositing.scalar_field_compositor" => (21, 1),
        "screenshaver.compositing.screen_color_blend" => (8, 1),
        "screenshaver.coordinates.axial_rational_compression_3d" => (17, 1),
        "screenshaver.coordinates.axial_twist_and_pulse_warp" => (35, 1),
        "screenshaver.coordinates.axis_plane_projection_3d" => (8, 1),
        "screenshaver.coordinates.concentric_ring_coordinates_2d" => (33, 1),
        "screenshaver.coordinates.coordinate_feedback_warp" => (600, 1),
        "screenshaver.coordinates.coordinate_rotation_3d" => (17, 1),
        "screenshaver.coordinates.cross_axis_sine_warp" => (32768, 1),
        "screenshaver.coordinates.cylindrical_direction_projection" => (53, 1),
        "screenshaver.coordinates.deep_fbm_domain_warp" => (264, 1),
        "screenshaver.coordinates.depth_gated_axis_warp" => (11, 1),
        "screenshaver.coordinates.directional_sine_perturbation_3d" => (13, 1),
        "screenshaver.coordinates.geodesic_triangle_coordinates_3d" => (33, 1),
        "screenshaver.coordinates.geometric_sequence_coordinates" => (37, 1),
        "screenshaver.coordinates.hexagonal_grid_coordinates_2d" => (46, 1),
        "screenshaver.coordinates.icosahedral_face_coordinates_3d" => (1020, 1),
        "screenshaver.coordinates.iterative_inversion_fold_3d" => (6144, 1),
        "screenshaver.coordinates.iterative_rotational_fold_3d" => (8192, 1),
        "screenshaver.coordinates.iterative_sinusoidal_wave_fold" => (112, 1),
        "screenshaver.coordinates.kaleidoscopic_sector_fold" => (512, 1),
        "screenshaver.coordinates.iterative_coordinate_fold_2d" => (15360, 1),
        "screenshaver.coordinates.lattice_interpolation_warp_3d" => (8, 1),
        "screenshaver.coordinates.log_polar_mapping" => (8, 1),
        "screenshaver.coordinates.multi_scale_flow_warp" => (13, 1),
        "screenshaver.coordinates.organic_coordinate_mutation_3d" => (8, 1),
        "screenshaver.coordinates.periodic_mirror_tile_3d" => (8, 1),
        "screenshaver.coordinates.periodic_vector_wrap_3d" => (27, 1),
        "screenshaver.coordinates.polar_coordinate_mapping_2d" => (48, 1),
        "screenshaver.coordinates.inverse_bilinear_mapping_2d" => (2048, 1),
        "screenshaver.coordinates.radial_vortex_warp" => (8, 1),
        "screenshaver.coordinates.randomized_cell_transform_2d" => (2048, 1),
        "screenshaver.coordinates.rectangular_grid_coordinates_2d" => (30, 1),
        "screenshaver.coordinates.sinusoidal_tunnel_path_3d" => (26, 1),
        "screenshaver.coordinates.spatially_modulated_cell_displacement" => (128, 1),
        "screenshaver.coordinates.spherical_direction" => (8, 1),
        "screenshaver.coordinates.staggered_grid_coordinates_2d" => (50, 1),
        "screenshaver.coordinates.traveling_axial_coordinate_3d" => (13, 1),
        "screenshaver.coordinates.tunnel_wall_uv_mapping" => (8, 1),
        "screenshaver.coordinates.uv" => (8, 1),
        "screenshaver.fields.2nd_order_distance_extractor" => (8, 1),
        "screenshaver.fields.adaptive_procedural_ray_traversal" => (768, 96),
        "screenshaver.fields.animated_layered_particle_field" => (224, 1),
        "screenshaver.fields.animated_spatial_network_field_2d" => (44820, 1),
        "screenshaver.fields.axial_field_displacement_3d" => (13, 2),
        "screenshaver.fields.chebyshev_voronoi_edge_2d" => (4096, 1),
        "screenshaver.fields.cross_shape_field_2d" => (21, 1),
        "screenshaver.fields.directional_field_derivative_3d" => (18, 3),
        "screenshaver.fields.euclidean_voronoi_boundary_field_2d" => (32768, 1),
        "screenshaver.fields.exponential_edge_attenuation_2d" => (10, 1),
        "screenshaver.fields.fibonacci_spherical_lattice_field_3d" => (376740, 1),
        "screenshaver.fields.four_wave_plasma_field" => (8, 1),
        "screenshaver.fields.fractal_orbit_variation_field" => (992, 1),
        "screenshaver.fields.geodesic_dual_cell_field_3d" => (180, 1),
        "screenshaver.fields.gradient_noise_3d" => (248, 1),
        "screenshaver.fields.harmonic_polar_curve_field_2d" => (4096, 1),
        "screenshaver.fields.harmonic_radial_curve_accumulation" => (1472, 1),
        "screenshaver.fields.icosahedral_truncated_face_field_3d" => (18, 1),
        "screenshaver.fields.independent_floating_particle_field_2d" => (12544, 1),
        "screenshaver.fields.iterative_plasma_field" => (640, 1),
        "screenshaver.fields.iterative_radial_field" => (104, 1),
        "screenshaver.fields.iterative_spiral_field" => (576, 1),
        "screenshaver.fields.logarithmic_radial_field_3d" => (8, 1),
        "screenshaver.fields.morphing" => (288, 1),
        "screenshaver.fields.neon_filament_extractor" => (8, 1),
        "screenshaver.fields.procedural_lattice_lines" => (16, 1),
        "screenshaver.coordinates.vector_alignment_rotation_3d" => (96, 1),
        "screenshaver.lighting.rgb_beer_lambert_transmittance" => (48, 1),
        "screenshaver.lighting.dielectric_fresnel_response" => (144, 1),
        "screenshaver.fields.soft_line_distance_mask_2d" => (24, 1),
        "screenshaver.fields.procedural_radial_ray_field" => (131072, 1),
        "screenshaver.fields.procedural_spectrum_envelope" => (12, 1),
        "screenshaver.fields.propagating_radial_wavefront_2d" => (27, 1),
        "screenshaver.dynamics.moving_source_wavefront_accumulation_2d" => (16384, 1),
        "screenshaver.coordinates.marbling_tine_and_comb_warp_2d" => (2048, 1),
        "screenshaver.fields.sequential_pigment_drop_field_2d" => (16384, 1),
        "screenshaver.fields.radial_panel_field_3d" => (28, 1),
        "screenshaver.fields.randomized_bokeh_disc_field" => (192, 1),
        "screenshaver.fields.repeated_ring_accumulation" => (1024, 128),
        "screenshaver.fields.parametric_ring_accumulation_2d" => (6144, 1),
        "screenshaver.fields.stellar_ray_accumulation_3d" => (12288, 1),
        "screenshaver.fields.rotated_harmonic_field_3d" => (1824, 1),
        "screenshaver.fields.scalar_ribbon_mask" => (8, 1),
        "screenshaver.fields.scale_compensated_fractal_orbit_field_3d" => (576, 1),
        "screenshaver.fields.sdf_raymarch" => (8192, 1024),
        "screenshaver.fields.second_order_cellular_field_3d" => (65536, 1),
        "screenshaver.fields.segmented_radial_ring" => (16, 1),
        "screenshaver.fields.sinusoidal_ribbon_field" => (10, 1),
        "screenshaver.fields.soft_interference_field" => (12, 1),
        "screenshaver.fields.soft_shape_mask_2d" => (41, 1),
        "screenshaver.fields.sparse_random_cell_field_2d" => (22, 1),
        "screenshaver.procedural_textures.sparse_cellular_particle_field_3d" => (1024, 1),
        "screenshaver.fields.spherical_great_circle_field_3d" => (23, 1),
        "screenshaver.fields.spiral_wave_field_2d" => (26, 1),
        "screenshaver.fields.tapered_trail_field_2d" => (55, 1),
        "screenshaver.fields.temporal_frequency_layering_3d" => (64, 8),
        "screenshaver.fields.traversal" => (496, 16),
        "screenshaver.fields.trigonometric_interference_field_3d" => (58, 1),
        "screenshaver.fields.tunnel" => (16, 1),
        "screenshaver.fields.vignette_mask" => (8, 1),
        "screenshaver.fields.volume_density_ray_integrator" => (512, 64),
        "screenshaver.geometry.3d_cellular_tile_field" => (8, 1),
        "screenshaver.geometry.animated_polygon_sector_mask" => (39, 1),
        "screenshaver.geometry.animated_radial_shell_field" => (13, 1),
        "screenshaver.geometry.bilinear_surface_intersection" => (124, 1),
        "screenshaver.geometry.circular_arc_distance_2d" => (36, 1),
        "screenshaver.geometry.cyclic_spline_path_3d" => (49, 1),
        "screenshaver.geometry.damped_ballistic_motion_2d" => (11, 1),
        "screenshaver.geometry.domain_fold_3d" => (64, 1),
        "screenshaver.geometry.domain_repeat_3d" => (8, 1),
        "screenshaver.geometry.ellipsoid_distance_field_3d" => (8, 1),
        "screenshaver.geometry.fibonacci_sphere_point_distribution" => (13, 1),
        "screenshaver.geometry.finite_cube_cluster_field" => (1600, 1),
        "screenshaver.geometry.geometric_ray_sample_distribution" => (6400, 1),
        "screenshaver.geometry.grid_ray_step_3d" => (17, 1),
        "screenshaver.geometry.gyroid_surface_field_3d" => (14, 1),
        "screenshaver.geometry.height_field_normal_2d" => (19, 4),
        "screenshaver.geometry.menger_sponge_field_3d" => (145, 1),
        "screenshaver.geometry.multi_corridor_tunnel_field" => (13, 1),
        "screenshaver.geometry.periodic_slice_field_3d" => (11, 1),
        "screenshaver.geometry.perspective_ring_projection" => (9, 1),
        "screenshaver.geometry.point_segment_distance_2d" => (512, 1),
        "screenshaver.geometry.procedural_sphere_distribution" => (11, 1),
        "screenshaver.geometry.ray_box_intersection_3d" => (69, 1),
        "screenshaver.geometry.ray_plane_intersection" => (8, 1),
        "screenshaver.geometry.ray_sphere_intersection" => (17, 1),
        "screenshaver.geometry.ray_convex_polyhedron_intersection_3d" => (12000, 1),
        "screenshaver.geometry.hyperbolic_distance_3d" => (120, 1),
        "screenshaver.geometry.rectangular_tunnel_intersection" => (27, 1),
        "screenshaver.geometry.rotation_3d" => (8, 1),
        "screenshaver.geometry.sdf_box" => (8, 1),
        "screenshaver.geometry.sdf_capsule" => (17, 1),
        "screenshaver.geometry.sdf_combine" => (8, 1),
        "screenshaver.geometry.sdf_icosahedron" => (3040, 1),
        "screenshaver.geometry.sdf_morph" => (8, 1),
        "screenshaver.geometry.sdf_normal_estimation" => (18, 6),
        "screenshaver.geometry.sdf_octahedron" => (8, 1),
        "screenshaver.geometry.sdf_rounded_hexagonal_prism" => (204, 1),
        "screenshaver.geometry.sdf_sequential_morph" => (512, 1),
        "screenshaver.geometry.sdf_sphere" => (8, 1),
        "screenshaver.geometry.sdf_torus" => (8, 1),
        "screenshaver.materials.stained_glass_material_2d" => (128, 2),
        "screenshaver.geometry.deformed_grid_surface_3d" => (1024, 1),
        "screenshaver.geometry.capped_lobed_extrusion_sdf_3d" => (128, 1),
        "screenshaver.geometry.sdf_triangular_prism" => (8, 1),
        "screenshaver.geometry.sdf_twisted_ring" => (8, 1),
        "screenshaver.geometry.spherical_aperture_mask" => (1024, 1),
        "screenshaver.geometry.spherical_inversion_3d" => (8, 1),
        "screenshaver.geometry.spherical_orbital_path_3d" => (55, 1),
        "screenshaver.fields.modular_cell_classification_2d" => (320, 1),
        "screenshaver.compositing.dominant_weighted_color_selector" => (192, 1),
        "screenshaver.geometry.harmonic_motion_path_2d" => (256, 1),
        "screenshaver.geometry.triangle_edge_mask" => (15, 1),
        "screenshaver.geometry.two_bone_joint_solver_3d" => (46, 1),
        "screenshaver.geometry.warped_plane_field" => (8, 1),
        "screenshaver.lighting.ambient_occlusion_shading" => (8, 1),
        "screenshaver.lighting.analytical_box_soft_shadow" => (408, 1),
        "screenshaver.lighting.beer_lambert_transmittance" => (8, 1),
        "screenshaver.lighting.curvature_shading" => (8, 1),
        "screenshaver.lighting.directional_light" => (8, 1),
        "screenshaver.lighting.distance_attenuated_point_light" => (22, 1),
        "screenshaver.lighting.phong_blinn_phong_specular_response" => (320, 1),
        "screenshaver.lighting.polynomial_distance_attenuation" => (64, 1),
        "screenshaver.geometry.ray_to_segment_distance_3d" => (768, 1),
        "screenshaver.geometry.analytical_spherical_lens_3d" => (2048, 1),
        "screenshaver.geometry.dielectric_refraction_direction_3d" => (512, 1),
        "screenshaver.noise.gradient_noise_2d" => (1024, 1),
        "screenshaver.coordinates.radially_modulated_angular_warp_2d" => (2048, 1),
        "screenshaver.coordinates.vector_coordinate_displacement_2d" => (96, 1),
        "screenshaver.coordinates.cylindrical_cell_rotation_3d" => (640, 1),
        "screenshaver.coordinates.cylindrical_cell_coordinates_3d" => (768, 1),
        "screenshaver.noise.gradient_attenuated_fractal_noise_2d" => (20480, 1),
        "screenshaver.lighting.reciprocal_angular_light_response" => (384, 1),
        "screenshaver.color.rgb_transfer_function" => (192, 1),
        "screenshaver.compositing.normalized_weighted_rgb_blend" => (384, 1),
        "screenshaver.geometry.ray_finite_cylinder_intersection_3d" => (4096, 1),
        "screenshaver.geometry.three_point_surface_normal_3d" => (768, 1),
        "screenshaver.coordinates.mobius_coordinate_transformation_2d" => (1536, 1),
        "screenshaver.coordinates.logarithmic_spiral_coordinate_mapping_2d" => (1536, 1),
        "screenshaver.fields.anisotropic_radial_glow_field_2d" => (512, 1),
        "screenshaver.coordinates.stereographic_sphere_projection" => (1536, 1),
        "screenshaver.coordinates.hyperbolic_mobius_coordinate_transformation_3d" => (2048, 1),
        "screenshaver.coordinates.radial_power_warp_2d" => (4096, 1),
        "screenshaver.coordinates.toroidal_coordinate_mapping_3d" => (1024, 1),
        "screenshaver.coordinates.modulated_periodic_coordinates_2d" => (512, 1),
        "screenshaver.fields.animated_metaball_field_2d" => (65536, 1),
        "screenshaver.fields.periodic_scalar_distance_field" => (320, 1),
        "screenshaver.noise.rotating_gradient_noise_2d" => (2048, 1),
        "screenshaver.geometry.point_to_ray_distance_3d" => (256, 1),
        "screenshaver.lighting.distance_fog" => (8, 1),
        "screenshaver.lighting.distance_glow_falloff" => (12, 1),
        "screenshaver.lighting.fresnel_rim" => (256, 1),
        "screenshaver.lighting.directional_environment_plane_response_3d" => (2048, 1),
        "screenshaver.lighting.henyey_greenstein_scattering" => (27, 1),
        "screenshaver.lighting.lattice_crossing_highlight" => (8, 1),
        "screenshaver.lighting.layered_refractive_boundary_traversal" => (2048, 256),
        INTERNAL_REFLECTION => (2048, 284),
        FRACTURED_DIELECTRIC => (4096, 800),
        LIT_VOLUMETRIC_FOG => (1536, 288),
        GRAVITATIONAL_BENDING => (256, 1),
        "screenshaver.lighting.luminous_edge_extraction" => (8, 1),
        "screenshaver.lighting.procedural_environment_reflection" => (16, 1),
        "screenshaver.lighting.radial_core_glow" => (8, 1),
        "screenshaver.lighting.ray_glow" => (8, 1),
        "screenshaver.lighting.refractive_surface" => (3840, 480),
        "screenshaver.lighting.secondary_sdf_reflection_trace" => (512, 64),
        "screenshaver.lighting.spherical_surface_shading_2d" => (23, 1),
        "screenshaver.math.animated_vertical_oscillator" => (8, 1),
        "screenshaver.math.cosine_range_oscillator" => (8, 1),
        "screenshaver.math.coupled_trigonometric_field_3d" => (24, 1),
        "screenshaver.math.geometric_norm_blend_3d" => (22, 1),
        "screenshaver.math.multiply" => (8, 1),
        "screenshaver.math.periodic_pulse_gate" => (8, 1),
        "screenshaver.math.rotation2d" => (8, 1),
        "screenshaver.math.scalar_response_shaping" => (512, 1),
        "screenshaver.math.logarithmic_exponential_response" => (192, 1),
        "screenshaver.math.cell_indexed_vector_modulation_3d" => (384, 1),
        "screenshaver.fields.repeated_harmonic_line_field_2d" => (262144, 1),
        "screenshaver.coordinates.cyclic_exponential_coordinate_scaling_2d" => (512, 1),
        "screenshaver.geometry.euclidean_box_distance_field_3d" => (512, 1),
        "screenshaver.coordinates.symmetric_primitive_array_coordinates_3d" => (2048, 1),
        "screenshaver.geometry.triangle_boundary_distance_field_2d" => (4096, 1),
        "screenshaver.coordinates.crystallographic_symmetry_coordinates_2d" => (8192, 1),
        "screenshaver.coordinates.circle_inversion_coordinates_2d" => (2048, 1),
        "screenshaver.noise.scalar_value_noise_1d" => (768, 1),
        "screenshaver.geometry.convex_polygon_distance_field_2d" => (65536, 1),
        "screenshaver.lighting.angular_difference_response" => (1024, 1),
        "screenshaver.coordinates.perspective_plane_coordinates_2d" => (1024, 1),
        "screenshaver.fields.depth_dependent_tapered_mask_2d" => (1024, 1),
        "screenshaver.geometry.toothed_radial_distance_field_2d" => (2048, 1),
        "screenshaver.coordinates.radial_normalization_warp_2d" => (1024, 1),
        "screenshaver.fields.super_gaussian_attenuation_field_2d" => (1024, 1),
        "screenshaver.geometry.circular_rounded_csg_operator" => (512, 1),
        "screenshaver.geometry.three_point_oriented_plane_field_3d" => (1024, 1),
        "screenshaver.fields.iterative_inversion_orbit_field_2d" => (262144, 1),
        "screenshaver.coordinates.independently_scrolling_cell_coordinates_2d" => (1536, 1),
        "screenshaver.coordinates.arc_length_radial_cell_coordinates_3d" => (2048, 1),
        "screenshaver.geometry.rounded_box_distance_field_3d" => (1024, 1),
        "screenshaver.color.parametric_harmonic_rgb_palette" => (768, 1),
        "screenshaver.geometry.finite_capped_cylinder_distance_field_3d" => (512, 1),
        "screenshaver.geometry.finite_cone_distance_field_3d" => (2048, 1),
        "screenshaver.fields.rotating_angular_sweep_field_2d" => (2048, 1),
        "screenshaver.fields.directional_wave_superposition_field_2d" => (32768, 1),
        "screenshaver.compositing.saturation_preserving_rgb_interpolation" => (1024, 1),
        "screenshaver.fields.multiscale_gyroid_density_field_3d" => (65536, 1),
        "screenshaver.coordinates.oblique_periodic_lattice_coordinates_2d" => (1024, 1),
        "screenshaver.noise.configurable_lattice_value_noise_3d" => (8192, 1),
        "screenshaver.coordinates.iterative_inverse_tangent_fold_2d" => (32768, 1),
        "screenshaver.coordinates.multiscale_cyclic_vector_warp_3d" => (16384, 1),
        "screenshaver.color.hyperbolic_tangent_rgb_response" => (512, 1),
        "screenshaver.coordinates.triplanar_projection_coordinates_3d" => (4096, 1),
        "screenshaver.math.threshold_field_remapping" => (512, 1),
        "screenshaver.coordinates.polygonal_polar_coordinates_2d" => (2048, 1),
        "screenshaver.fields.radial_density_envelope_2d" => (1024, 1),
        "screenshaver.coordinates.cylindrical_surface_coordinates_3d" => (2048, 1),
        "screenshaver.fields.periodic_cellular_distance_field_2d" => (524288, 1),
        "screenshaver.fields.periodic_vortex_vector_field_2d" => (2048, 1),
        "screenshaver.noise.flow_modulated_fractal_noise_2d" => (65536, 1),
        "screenshaver.noise.turbulent_ridged_fractal_noise_2d" => (16384, 1),
        "screenshaver.coordinates.multi_harmonic_coordinate_displacement_2d" => (4096, 1),
        "screenshaver.fields.tapered_gaussian_ribbon_field_2d" => (1536, 1),
        "screenshaver.lighting.multi_lobe_angular_response" => (1024, 1),
        "screenshaver.fields.multioctave_directional_wave_height_field_2d" => (32768, 1),
        "screenshaver.math.spatial_phase_oscillator" => (18, 1),
        "screenshaver.math.vector_magnitude_2d" => (8, 1),
        "screenshaver.noise.dot3d" => (17, 1),
        "screenshaver.noise.fbm_2d" => (8192, 1),
        "screenshaver.noise.fbm_3d" => (2048, 1),
        "screenshaver.noise.layered_temporal_noise" => (8192, 1),
        "screenshaver.noise.triangle3d" => (8, 1),
        "screenshaver.noise.triangular_lattice_field" => (26, 1),
        "screenshaver.noise.value2d" => (13, 1),
        "screenshaver.output.color" => (8, 1),
        "screenshaver.patterns.hexagonal_grid_pattern" => (96, 1),
        "screenshaver.test.universal_test" => (25, 8),
        _ => return None,
    })
}
// Provisional split of the existing 15,360-unit maximum. Keep a fixed
// allowance and preserve the old maximum exactly at 24 iterations.
fn fold_iteration_work(value:Option<f64>)->u64 {
    let count=value.map(|v|v as f32).filter(|v|v.is_finite())
        .map(|v|(v+0.5).floor().clamp(1.0,24.0) as u64).unwrap_or(24);
    768+608*count
}
// Count the bounded rotational group and active motif sampling. The direct
// orthographic renderer and the spatial distance helper are separate workloads.
// The angular culls often reduce actual GPU work; charge the full potential
// candidate count rather than promising a hardware-independent frame time.
fn generalized_enneper_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    if n.module_id!="screenshaver.geometry.generalized_enneper_surface_field_3d" {return None;}
    let order=n.parameters.get("order").and_then(|v|v.as_f64()).unwrap_or(4.0).round().clamp(1.0,4.0) as u64;
    let steps=n.parameters.get("quality").and_then(|v|v.as_f64()).unwrap_or(128.0).round().clamp(48.0,128.0) as u64;
    let reachable=graph.output_reachable_ids();
    let mut direct=false; let mut field=false;
    for edge in graph.connections.iter().filter(|edge|edge.from==n.id&&reachable.contains(&edge.to)) {
        if edge.from_port==1{direct=true;}else{field=true;}
    }
    let sample=1400+200*order;
    Some(((if direct{steps*sample}else{0})+(if field||!direct{sample}else{0}),1))
}
// Ordinary surface-map and mesh-capture paths do not execute the sextic ray solver.
fn boy_surface_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    if n.module_id!=crate::maker_compiler::meshes::BOY {return None}
    let reachable=graph.output_reachable_ids();
    let mut direct=0u64;let mut ordinary=false;
    let mut used=std::collections::HashSet::new();
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if !used.insert(c.from_port){continue}
        if matches!(c.from_port,5|6|9|10){direct+=1;}else{ordinary=true;}
    }
    // Typical root isolation takes only a few interval visits, with a cheap
    // sphere miss for background pixels; this is an estimated work score,
    // not a worst-case instruction count. The shader retains fixed loop caps.
    Some((2048*direct+if ordinary||direct==0{384}else{0},1))
}
// Morin's degree-eight analytic intersection is only used by direct Color/Mask.
fn morin_surface_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    if n.module_id!=crate::maker_compiler::meshes::MORIN {return None}
    let reachable=graph.output_reachable_ids();
    let mut direct=0u64;let mut ordinary=false;
    let mut used=std::collections::HashSet::new();
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if !used.insert(c.from_port){continue}
        if matches!(c.from_port,5|6|9|10){direct+=1;}else{ordinary=true;}
    }
    // Estimated normal render workload, not a worst-case GPU instruction count.
    // Geometry capture and callable differential outputs never enter the solver.
    Some((2304*direct+if ordinary||direct==0{384}else{0},1))
}
// The prism renderer has a bounded sector loop and no raymarch. Charge
// direct shading and edge-cage sampling separately; mesh capture is fixed size.
fn prism_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    if n.module_id!=crate::maker_compiler::meshes::PRISM{return None}
    let value=|key:&str,default:f64|n.parameters.get(key).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(default);
    let family=value("family",2.0).round().clamp(0.,2.) as u64;
    let mut order=value("order",5.0).round().clamp(3.,20.) as u64;
    if family==2 {order=match order{3|4=>5,6=>7,10=>11,_=>order};}
    let mode=value("mode",2.0).round().clamp(0.,3.) as u64;
    let reachable=graph.output_reachable_ids();
    let mut used=std::collections::HashSet::new();
    let mut work=0u64;
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if !used.insert(c.from_port){continue}
        work=work.saturating_add(match c.from_port{
            0|8=>128+60*order,
            1..=4|10|11=>180+order*match mode{0=>70,2=>170,_=>120},
            5..=7=>128,
            9=>256,
            _=>8192,
        });
    }
    Some((work.max(128),1))
}
// Batch 1 geometry estimates: polynomial caustic setup, bounded trajectory
// accumulation, interval-culled torus hits, and eight analytic triangles.
// These are calibrated work scores, not wall-clock predictions. GLSL retains
// independent loop caps. Charge distinct reachable ports, not duplicate wires.
fn geometry_batch1_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    let reachable=graph.output_reachable_ids();
    let value=|key:&str,max:f64,min:f64|n.parameters.get(key).and_then(|v|v.as_f64())
        .filter(|v|v.is_finite()).unwrap_or(max).round().clamp(min,max) as u64;
    let mut used=std::collections::HashSet::new();
    let mut work=0u64;
    let (direct,field)=match n.module_id.as_str(){
        "screenshaver.geometry.poncelet_billiard_accumulation_2d"=>{
            let edges=value("sides",12.,3.)*value("layers",16.,1.);
            (192+32*edges,128+24*edges)
        }
        "screenshaver.geometry.hopf_fibration_fiber_field_3d"=>{
            let count=value("count",24.,2.);
            // Sphere, plane slab and inner-hole rejection keep most fibers
            // from entering the at-most-32-step local tube trace.
            (200+85*count,64+42*count)
        }
        crate::maker_compiler::meshes::JITTERBUG=>{
            let cost=match value("mode",3.,0.){0=>56,1=>112,2=>168,_=>192};
            (224+8*cost,96+8*72)
        }
        _=>return None
    };
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if !used.insert(c.from_port){continue}
        work=work.saturating_add(match n.module_id.as_str(){
            "screenshaver.geometry.poncelet_billiard_accumulation_2d"=>match c.from_port{1|2|7|8=>direct,_=>field},
            "screenshaver.geometry.hopf_fibration_fiber_field_3d"=>match c.from_port{1..=5|11|12=>direct,_=>field},
            _=>match c.from_port{1..=5|9|10=>direct,8=>256,6=>64,_=>field},
        });
    }
    Some((work.max(128),1))
}
// Geometry Batch 2: direct tessellated rendering is materially more costly
// than a single parametric point/Jacobian or the fixed native mesh capture.
// Budget distinct reachable outputs; estimates are not GPU timings.
// Geometry retrofit 3B: do not charge direct rendering for a single
// spatial sample, or repeat the direct renderer for multiple view outputs.
// Retrofit 3C: separate the original spatial field, direct capsule view,
 // and the Viviani native stream. Counts reflect bounded per-pixel work.
// Retrofit 4A: bounded direct surface work versus a legacy point sample.
// Retrofit 4B: periodic and folded sheets. Cost the bounded view separately
// from legacy field samples, including native captures via the direct path.
fn geometry_retrofit4b_rotation_cost(n:&crate::maker_graph::Node)->u64 {
    if ["angle_x","angle_y","angle_z","rpm_x","rpm_y","rpm_z"].iter()
        .any(|key|n.parameters.get(*key).and_then(|v|v.as_f64()).is_some_and(|v|v!=0.0)){64}else{0}
}
// Exact convex-solid/frustum direct intersections for geometry retrofit 5A.
// Retain legacy raw-field estimates, including the existing conservative taper profile.
// Per-ring sphere and plane culling before a bounded torus intersection.
fn geometry_retrofit5c_ring_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)>{
    if n.module_id!="screenshaver.geometry.indexed_spatial_ring_field_3d"{return None}
    let count=n.parameters.get("ring_count").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(32.).round().clamp(1.,32.) as u64;
    let reachable=graph.output_reachable_ids();
    let(mut raw,mut direct)=(false,false);
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if c.from_port<=7{raw=true;}else{direct=true;}
    }
    // Maximum 64 signed-distance steps per ring; cheap culls usually
    // reject most rings before the inner loop. No change to safety limits.
    let field=node_safety_profile(n)?.0;
    let rotation=if ["angle_x","angle_y","angle_z","rpm_x","rpm_y","rpm_z"].iter().any(|key|n.parameters.get(*key).and_then(|v|v.as_f64()).is_some_and(|v|v!=0.)){64}else{0};
    Some((if raw{field+rotation}else{0}+if direct{480+count*(96+64*24)}else{0},1))
}
fn geometry_retrofit5b_rotation_cost(n:&crate::maker_graph::Node)->u64 {
    let angle=if n.module_id=="screenshaver.geometry.pursuit_polygon_stack_3d"{["angle_x","angle_y","angle_z"]}else{["object_angle_x","object_angle_y","object_angle_z"]};
    if ["rpm_x","rpm_y","rpm_z"].iter().chain(angle.iter())
        .any(|key|n.parameters.get(*key).and_then(|v|v.as_f64()).is_some_and(|v|v!=0.)){64}else{0}
}
// Analytic projected capsules for the outlines, cage edges and pursuit paths;
// shell intersections are analytic for spheres/ellipsoids, otherwise bounded.
fn geometry_retrofit5b_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)>{
    let count=|key:&str,min:f64,max:f64|n.parameters.get(key).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(max).round().clamp(min,max) as u64;
    let connected=n.parameters.get("connect").and_then(|v|v.as_f64()).unwrap_or(1.)>=0.5;
    let (legacy,view)=match n.module_id.as_str(){
        "screenshaver.geometry.dislocated_polygon_stack_field_3d"|"screenshaver.geometry.pursuit_polygon_stack_3d"=>{
            let pursuit=n.module_id.ends_with("pursuit_polygon_stack_3d");
            let limit=if pursuit{12.}else{16.};
            let layers=count("layers",1.,limit);let sides=count("sides",3.,limit);
            (if pursuit{4}else{8},480+96*layers+60*sides*(layers+if connected{layers.saturating_sub(1)}else{0}))
        },
        "screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d"=>{
            let layers=count("layers",1.,8.);
            let(v,e)=match count("solid",0.,4.){0=>(4,6),1=>(8,12),2=>(6,12),3=>(20,30),_=>(12,30)};
            (8,480+112*layers+60*((v+e)*layers+if connected{v*layers.saturating_sub(1)}else{0}))
        },
        "screenshaver.geometry.dislocated_nested_shell_field_3d"=>{
            let layers=count("layers",1.,12.);let shape=count("shape",0.,4.);
            (8,480+layers*match shape{0|1=>360,2|3=>96*34+600,_=>96*65+600})
        },
        _=>return None,
    };
    let reachable=graph.output_reachable_ids();
    let(mut raw,mut direct)=(false,false);
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if c.from_port<=legacy{raw=true;}else{direct=true;}
    }
    let field=node_safety_profile(n)?.0;
    Some((if raw{field+geometry_retrofit5b_rotation_cost(n)}else{0}+if direct{96+view}else{0},1))
}
fn geometry_retrofit5a_rotation_cost(n:&crate::maker_graph::Node)->u64 {
    let added_angles=matches!(n.module_id.as_str(),"screenshaver.geometry.finite_cube_cluster_field"|"screenshaver.geometry.radial_tapered_primitive_array_field_3d");
    if ["rpm_x","rpm_y","rpm_z"].iter().chain(if added_angles{["angle_x","angle_y","angle_z"].as_slice()}else{[].as_slice()})
      .any(|key|n.parameters.get(*key).and_then(|v|v.as_f64()).is_some_and(|v|v!=0.)){64}else{0}
}
fn geometry_retrofit5a_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    let count=|key:&str,min:f64,max:f64|n.parameters.get(key).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(max).round().clamp(min,max) as u64;
    let (legacy,view)=match n.module_id.as_str(){
        "screenshaver.geometry.finite_cube_cluster_field"=>(1,480+count("count_x",1.,4.)*count("count_y",1.,4.)*count("count_z",1.,4.)*112),
        "screenshaver.geometry.beveled_polygon_stack_field_3d"=>(6,480+count("layers",1.,16.)*(164+count("sides",3.,16.)*54)),
        "screenshaver.geometry.faceted_crystal_cluster_field_3d"=>(5,480+count("count",1.,12.)*540),
        "screenshaver.geometry.radial_tapered_primitive_array_field_3d"=>(4,480+count("count",1.,32.)*320),
        _=>return None,
    };
    let reachable=graph.output_reachable_ids();
    let(mut raw,mut direct)=(false,false);
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if c.from_port<=legacy{raw=true;}else{direct=true;}
    }
    let field=node_safety_profile(n)?.0;
    Some((if raw{field+geometry_retrofit5a_rotation_cost(n)}else{0}+if direct{96+view}else{0},1))
}
fn geometry_retrofit4b_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    let (legacy,field,view)=match n.module_id.as_str(){
        "screenshaver.geometry.implicit_pleat_surface_3d"=>(1,144,120*132+17*144+480),
        "screenshaver.geometry.depth_coupled_harmonic_surface_field_3d"=>(6,4096,120*152+17*208+480),
        "screenshaver.geometry.gyroid_surface_field_3d"=>(2,14,120*128+17*112+480),
        "screenshaver.geometry.triply_periodic_surface_field_3d"=>(3,2048,120*152+17*192+480),
        "screenshaver.geometry.algebraic_implicit_surface_field_3d"=>(7,2048,23520),
        // Direct path evaluates six antipodal pairs in vector form; the old scalar field retains its conservative legacy profile.
        "screenshaver.geometry.radiolarian_shell_3d"=>(1,768,144*126+14*126+480),
        "screenshaver.geometry.soap_bubble_cluster_field_3d"=>(3,2048,5036),
        "screenshaver.geometry.superformula_surface_field_3d"=>{
            let value=|key:&str,default:f64|n.parameters.get(key).and_then(|v|v.as_f64()).unwrap_or(default);
            let constant=|axis:&str|value(&format!("{axis}_symmetry"),4.)==0.||
                (value(&format!("{axis}_n2"),2.)==2.&&value(&format!("{axis}_n3"),2.)==2.&&
                 value(&format!("{axis}_a"),1.)==value(&format!("{axis}_b"),1.));
            let varying=usize::from(!constant("lon"))+usize::from(!constant("lat"));
            // Constant-radius geometry uses a single analytic sphere hit.
            // One varying angular axis needs only one interval evaluation;
            // two varying axes retain the conservative full-search estimate.
            (6,4096,match varying{
                0=>640,
                1=>160*100+16*80+16*120+480,
                _ if value("lon_symmetry",4.).max(value("lat_symmetry",4.))<=8.=>120*152+32*80+16*120+480,
                _=>160*180+32*80+16*120+480
            })
        },
        _=>return None,
    };
    let reachable=graph.output_reachable_ids();
    let(mut raw,mut direct)=(false,false);
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if c.from_port<=legacy{raw=true;}else{direct=true;}
    }
    Some((if raw{field+geometry_retrofit4b_rotation_cost(n)}else{0}+if direct{96+view}else{0},1))
}

fn geometry_retrofit4a_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    let id=n.module_id.as_str();
    let (legacy,field,view)=match id{
        "screenshaver.geometry.animated_pleat_field_3d"=>(3,128,120*146+17*128+480),
        "screenshaver.geometry.axial_harmonic_tube_field_3d"=>(5,144,120*152+17*144+480),
        "screenshaver.geometry.capped_lobed_extrusion_sdf_3d"=>(1,128,144*128+14*128+480),
        "screenshaver.geometry.generalized_annular_cross_section_field_3d"=>(5,160,120*148+17*160+480),
        "screenshaver.geometry.superquadric_surface_field_3d"=>(4,144,120*144+17*144+480),
        _=>return None,
    };
    let reachable=graph.output_reachable_ids();
    let(mut raw,mut direct)=(false,false);
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if c.from_port<=legacy{raw=true;}else{direct=true;}
    }
    Some((96+if raw{field}else{0}+if direct{view}else{0},1))
}

fn geometry_retrofit3c_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    let id=n.module_id.as_str();
    let v=|key:&str,min:f64,max:f64|n.parameters.get(key).and_then(|x|x.as_f64()).filter(|x|x.is_finite()).unwrap_or(max).clamp(min,max);
    let legacy=match id{
        "screenshaver.geometry.regular_polytope_spatial_projection_field_3d"=>5,
        "screenshaver.geometry.spherical_geodesic_web_accumulation_3d"=>8,
        "screenshaver.geometry.spherical_loxodrome_field_3d"=>5,
        "screenshaver.fields.villarceau_circle_field_3d"=>5,
        "screenshaver.fields.viviani_curve_field_3d"=>4,
        _=>return None,
    };
    let reachable=graph.output_reachable_ids();
    let(mut raw,mut direct,mut stream)=(false,false,false);
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if c.from_port<=legacy{raw=true;}
        else if id=="screenshaver.fields.viviani_curve_field_3d"&&c.from_port==5{stream=true;}
        else{direct=true;}
    }
    let(field,view)=match id{
        "screenshaver.geometry.regular_polytope_spatial_projection_field_3d"=>{
            let (n,edges) = if v("polytope",0.,1.)<0.5{(16u64,32u64)}else{(8,24)};
            (256+n*40+n*n*16+edges*48,512+n*60+n*n*20+edges*128)
        },
        "screenshaver.geometry.spherical_geodesic_web_accumulation_3d"=>{
            let n=v("count",2.,32.).round() as u64;
            let partners=if v("topology",0.,2.)>=1.5{64*n*n}else{0};
            let delta=2.*(1.-0.35*v("tube_radius",0.001,0.15)/v("radius",0.02,4.)).clamp(0.,1.).acos();
            let full=(std::f64::consts::TAU/delta.max(0.0001)).ceil().clamp(16.,48.);
            let steps=if v("extent",0.,1.)>=0.5{full as u64}else{(full*0.5).ceil() as u64};
            (256+n*160+partners,512+n*120+partners+n*steps*112)
        },
        "screenshaver.geometry.spherical_loxodrome_field_3d"=>{
            let strands=v("strands",1.,12.).round() as u64;
            let bearing=n.parameters.get("bearing").and_then(|x|x.as_f64()).filter(|x|x.is_finite()).unwrap_or(1.45).abs().clamp(0.,1.45);
            let steps=(48.+14.*bearing.tan()).ceil().clamp(48.,160.) as u64;
            (384,256+strands*steps*128)
        },
        "screenshaver.fields.villarceau_circle_field_3d"=>(512,256+192*120),
        _=>(128*48+128,512+128*128),
    };
    Some((96+if raw{field}else{0}+if direct{view}else{0}+if stream{129*48}else{0},1))
}

fn geometry_retrofit3b_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    let id=n.module_id.as_str();
    let value=|key:&str,min:f64,max:f64|n.parameters.get(key).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(max).clamp(min,max);
    let legacy=match id{
        "screenshaver.fields.generalized_spatial_braid_field_3d"=>4,
        "screenshaver.geometry.parametric_bridge_tube_field_3d"=>2,
        "screenshaver.geometry.polyhedral_edge_network_field_3d"=>5,
        "screenshaver.geometry.projected_curve_stitching_field_4d"=>4,
        "screenshaver.geometry.recursive_botanical_branch_field_3d"=>5,
        _=>return None,
    };
    let reachable=graph.output_reachable_ids();
    let mut raw=false;let mut direct=false;let mut stream=false;
    let bridge=id=="screenshaver.geometry.parametric_bridge_tube_field_3d";
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if c.from_port<=legacy{raw=true;}
        else if bridge&&c.from_port==3{stream=true;}
        else{direct=true;}
    }
    let has_path=bridge&&crate::maker_compiler::curves3d::input_wires(graph,n.id)[0].is_some();
    let (field,view)=match id{
        "screenshaver.fields.generalized_spatial_braid_field_3d"=>{
            let strands=value("strands",2.,8.).round() as u64;
            let steps=(value("view_length",0.25,3.)*value("pitch",0.1,20.)*4.+16.).ceil().clamp(16.,256.) as u64;
            (128+strands*90,512+strands*steps*100)
        },
        "screenshaver.geometry.parametric_bridge_tube_field_3d"=>{let steps=if has_path{128}else{16};(128+steps*48,256+steps*120)},
        "screenshaver.geometry.polyhedral_edge_network_field_3d"=>{
            let solid=value("solid",0.,4.).round() as usize;let nv=[4u64,8,6,20,12][solid];let edges=[6u64,12,12,30,30][solid];
            let pairs=nv*(nv-1)/2;let ordinary=value("connectivity",0.,3.)<0.5;
            let links=if ordinary{edges}else{pairs};
            (256+nv*20+if ordinary{links*48}else{pairs*64+links*48},512+nv*120+pairs*20+links*120)
        },
        "screenshaver.geometry.projected_curve_stitching_field_4d"=>{let count=value("count",2.,48.).round() as u64;(256+count*120,512+count*192)},
        _=>{let depth=value("depth",1.,6.).round() as u32;let branches=(1u64<<depth)-1;(256+branches*(48+u64::from(depth)*36),512+branches*(156+u64::from(depth)*72))},
    };
    Some((96+if raw{field}else{0}+if direct{view}else{0}+if stream{if has_path{129*12}else{129*32}}else{0},1))
}
fn geometry_retrofit3_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    let id=n.module_id.as_str();
    let count=|key:&str,max:u64|n.parameters.get(key).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(max as f64).round().clamp(0.,max as f64) as u64;
    let legacy=match id{
        "screenshaver.fields.chaotic_trajectory_proximity_field_3d"=>5,
        "screenshaver.geometry.curve_stitching_field_3d"=>4,
        "screenshaver.geometry.fullerene_cage_field_3d"=>8,
        "screenshaver.geometry.differential_growth_curve_field_3d"=>6,
        _=>return None,
    };
    let reachable=graph.output_reachable_ids();
    let mut field=false;let mut direct=false;
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if id=="screenshaver.geometry.differential_growth_curve_field_3d" && c.from_port==1{direct=true;}
        else if c.from_port<=legacy{field=true;}else{direct=true;}
    }
    let (raw,view)=match id{
        "screenshaver.fields.chaotic_trajectory_proximity_field_3d"=>(512+count("warmup",128)*32+count("segments",256)*72,512+count("warmup",128)*32+count("segments",256)*148),
        "screenshaver.geometry.curve_stitching_field_3d"=>(128+count("count",48)*96,256+count("count",48)*180),
        "screenshaver.geometry.fullerene_cage_field_3d"=>(4096,16384),
        _=>(512+count("limit",192)*32,512+count("limit",192)*96),
    };
    Some((96+(if field{raw}else{0})+(if direct{view}else{0}),1))
}
fn geometry_batch2_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    let reachable=graph.output_reachable_ids();
    let value=|key:&str,min:f64,max:f64|n.parameters.get(key).and_then(|v|v.as_f64())
        .filter(|v|v.is_finite()).unwrap_or(max).round().clamp(min,max) as u64;
    let mut used=std::collections::HashSet::new();
    let mut work=0u64;
    let id=n.module_id.as_str();
    if matches!(id,crate::maker_compiler::meshes::DINI|crate::maker_compiler::meshes::PROJECTIVE){
        let sub=2+value("detail",0.,2.);
        let groups=if id==crate::maker_compiler::meshes::DINI{
            4*n.parameters.get("turns").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).map(|v|(3.*v).ceil().clamp(3.,12.) as u64).unwrap_or(12)
        }else{32};
        let mut direct=false;let mut mesh=false;
        for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
            if used.insert(c.from_port){
                match c.from_port{0..=4=>work+=128,5..=7|9|10=>direct=true,8=>mesh=true,_=>{}}
            }
        }
        if direct{work+=320+groups*(24+12*sub*sub);}
        if mesh{work+=256;}
    }else if matches!(id,crate::maker_compiler::meshes::ENNEPER|crate::maker_compiler::meshes::PETAL|crate::maker_compiler::meshes::MOBIUS|crate::maker_compiler::meshes::RULED|crate::maker_compiler::meshes::WAVE){
        use crate::maker_compiler::meshes;
        let param=|key:&str,default:f64|n.parameters.get(key).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(default);
        let groups=match id{
            meshes::ENNEPER=>25,
            meshes::PETAL|meshes::RULED=>32,
            meshes::MOBIUS=>4*(4.+param("half_twists",7.).round().abs()).ceil().clamp(6.,12.) as u64,
            _=>{let w=param("wavelength",0.05).clamp(0.05,4.);let a=param("direction",0.);(3.+2.*a.cos().abs()/w).ceil().clamp(4.,12.) as u64*(3.+2.*a.sin().abs()/w).ceil().clamp(4.,12.) as u64}
        };
        let mesh=if id==meshes::WAVE{6}else{5};
        let mut direct=false;
        for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
            if !used.insert(c.from_port){continue}
            if c.from_port>mesh{direct=true}else if c.from_port==mesh{work+=256}else{work+=128}
        }
        if direct{let sub=2+value("detail",0.,2.);work+=320+groups*(24+12*sub*sub);}
    }else if id==crate::maker_compiler::meshes::TORUS_KNOT{
        let (components,segments,groups)=torus_knot_counts(n);
        let mut field=false;let mut direct=false;let mut mesh=false;
        for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
            if !used.insert(c.from_port){continue}
            match c.from_port{
                0..=7=>field=true,8..=10|12|13=>direct=true,11=>mesh=true,_=>{}
            }
        }
        if field{work+=128+components*(segments*12+groups*24);}
        if direct{work+=256+components*(segments*16+groups*32);}
        if mesh{work+=256;}
    }else if id==crate::maker_compiler::meshes::DUPIN{
        for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
            if used.insert(c.from_port){work=work.saturating_add(if matches!(c.from_port,5|6|7|9|10){1800}else if c.from_port==8{256}else{96});}
        }
    }else if id==crate::maker_compiler::meshes::COSTA{
        let sub=1+value("detail",0.,2.);
        let direct=1800+900*sub*sub;
        for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
            if !used.insert(c.from_port){continue}
            work=work.saturating_add(if matches!(c.from_port,4|5|8|9){direct}else if c.from_port==7{256}else{384});
        }
    }else if matches!(id,crate::maker_compiler::meshes::KLEIN|crate::maker_compiler::meshes::CATENOID){
        let sub=2+2*value("detail",0.,2.);
        let direct=1100+sub*sub*180;
        let mesh=if id==crate::maker_compiler::meshes::KLEIN{7}else{8};
        for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
            if !used.insert(c.from_port){continue}
            work=work.saturating_add(if matches!(c.from_port,4|5)||c.from_port==mesh+1||c.from_port==mesh+2{direct}else if c.from_port==mesh{256}else{96});
        }
    }else if id=="screenshaver.geometry.constant_width_curve_accumulation_2d"{
        let arcs=(3+2*value("order",0.,4.))*value("layers",1.,16.);
        for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
            if used.insert(c.from_port){work=work.saturating_add(160+32*arcs);}
        }
    }else{return None}
    Some((work.max(96),1))
}
// Batch 3: containment descent, analytic or clipped convex fields, and
// fixed-record captures have distinct workload profiles.
fn geometry_batch3_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    let reachable=graph.output_reachable_ids();
    let value=|key:&str,min:f64,max:f64|n.parameters.get(key).and_then(|v|v.as_f64())
        .filter(|v|v.is_finite()).unwrap_or(max).round().clamp(min,max) as u64;
    let mut used=std::collections::HashSet::new();
    let mut work=0u64;
    let id=n.module_id.as_str();
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if !used.insert(c.from_port){continue}
        let cost=match id{
            "screenshaver.geometry.pinwheel_substitution_tiling_2d"=>64+120*value("depth",0.,8.),
            crate::maker_compiler::meshes::ROLLER=>{
                let oloid=value("shape",0.,1.)==0;
                match c.from_port{1..=4|7|8=>if oloid{6000}else{380},6=>256,_=>if oloid{800}else{64}}
            }
            crate::maker_compiler::meshes::ARCHIM=>match c.from_port{1..=5|9|10=>3200,8=>256,6=>32,_=>320},
            _=>return None
        };
        work=work.saturating_add(cost);
    }
    if !matches!(id,"screenshaver.geometry.pinwheel_substitution_tiling_2d"|crate::maker_compiler::meshes::ROLLER|crate::maker_compiler::meshes::ARCHIM){return None}
    Some((work.max(96),1))
}
// A single spatial sample folds to one chamber. Direct rays reuse the
// transformed quadratic coefficients across samples; detail controls the
// bounded trace, and large cutoffs require more reflections near the rim.
fn hyperbolic_honeycomb_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    if n.module_id!="screenshaver.geometry.hyperbolic_honeycomb_field_3d"{return None}
    let value=|key:&str,min:f64,max:f64|n.parameters.get(key).and_then(|v|v.as_f64())
        .filter(|v|v.is_finite()).unwrap_or(max).clamp(min,max);
    let quality=value("quality",0.,2.).round() as u64;
    let extent=value("extent",0.4,0.92);
    let travel=value("travel",0.,0.45);
    let cut=value("cutaway",0.,0.9);
    let mode=value("mode",0.,4.).round() as u64;
    let field=160+((extent-0.4)*220.+travel*100.) as u64;
    let step_cost=30+((extent-0.4)*36.) as u64+if mode==1||mode==4{8}else{0};
    let direct=4*field+(48+24*quality)*step_cost*(100-(cut*30.) as u64)/100;
    let reachable=graph.output_reachable_ids();
    let mut used=std::collections::HashSet::new();let mut work=0u64;
    for c in graph.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)){
        if !used.insert(c.from_port){continue}
        work=work.saturating_add(match c.from_port{1..=4|9|10=>direct,_=>field});
    }
    Some((work.max(field),1))
}
fn geodesic_surface_wave_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    if n.module_id!="screenshaver.dynamics.geodesic_surface_wave_field_3d" {return None;}
    let count=n.parameters.get("count").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(2.0).round().clamp(1.0,4.0) as u64;
    let reachable=graph.output_reachable_ids();
    let mut direct=false;let mut field=false;
    for edge in graph.connections.iter().filter(|e|e.from==n.id&&reachable.contains(&e.to)) {
        if edge.from_port==1 {direct=true;} else {field=true;}
    }
    let sample=32+24*count;
    Some(((if direct {256+128*sample} else {0})+(if field||!direct{sample}else{0}),1))
}
fn spirographic_3d_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    if n.module_id!="screenshaver.geometry.spirographic_gear_curve_field_3d" { return None; }
    let value=|key:&str,fallback:f64| n.parameters.get(key).and_then(|v|v.as_f64())
        .filter(|v|v.is_finite()).unwrap_or(fallback);
    let fixed=value("fixed_teeth",60.0).round().clamp(12.0,128.0) as u64;
    let mut rolling=value("rolling_teeth",24.0).round().clamp(6.0,128.0) as u64;
    let outside=value("family",0.0)>=0.5;
    if !outside { rolling=rolling.min(fixed-1); }
    let (mut a,mut b)=(fixed,rolling);
    while b!=0 { let r=a%b; a=b; b=r; }
    let count=fixed/a;
    let ratio=rolling as f64/fixed as f64;
    let mut harmonic=1.0_f64.max((ratio+if outside {1.0} else {-1.0}).abs());
    if value("tilt_mod",18.0).abs()>0.001 {
        harmonic=harmonic.max(ratio+1.0+value("tilt_lobes",1.0).round().clamp(1.0,8.0));
    }
    if value("lift",0.14)>0.0001 {
        harmonic=harmonic.max(value("lift_lobes",2.0).round().clamp(1.0,8.0));
    }
    let minimum=(12.0*harmonic).min(128.0).ceil();
    let steps=value("segments",32.0).round().clamp(24.0,128.0).max(minimum) as u64;
    let pens=value("pen_count",2.0).round().clamp(1.0,4.0) as u64;
    let clips=if value("trace_mode",0.0)>=1.5 {2} else {1};
    let mut direct=false;
    let mut field=false;
    let reachable=graph.output_reachable_ids();
    for edge in graph.connections.iter().filter(|edge|edge.from==n.id && reachable.contains(&edge.to)) {
        if edge.from_port==1 {direct=true;} else {field=true;}
    }
    let mut work=0u64;
    if direct {work+=256+steps*pens*clips*(24+8*(count+2));}
    if field || !direct {work+=128+steps*pens*clips*(20+8*(count+1));}
    Some((work,1))
}
// Bound per-pixel procedural work by the active output paths and quality controls.
// Density-only consumers are charged per callable sample; preview ray steps use
// their own bounded loop. These are relative work units, not GPU timing estimates.
fn vortex_smoke_ring_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    if n.module_id!="screenshaver.volumetrics.vortex_smoke_ring_density_field_3d" { return None; }
    let val=|key:&str,default:f64| n.parameters.get(key).and_then(|v|v.as_f64())
        .filter(|v|v.is_finite()).unwrap_or(default);
    let count=val("count",3.0).round().clamp(1.0,4.0) as u64;
    let samples=val("samples",48.0).round().clamp(16.0,64.0) as u64;
    let reachable=graph.output_reachable_ids();
    let mut direct=false;
    let mut field=false;
    for edge in graph.connections.iter().filter(|edge|edge.from==n.id && reachable.contains(&edge.to)) {
        if edge.from_port==1 || edge.from_port==2 { direct=true; } else { field=true; }
    }
    let mut work=0;
    if direct { work+=256+count*(128+samples*144); }
    if field || !direct { work+=96+count*224; }
    Some((work,1))
}
// Supernova: bounded midpoint ray integration, or a single comoving volume
// sample per callable invocation. Charge both paths if they are reachable.
fn supernova_work_profile(graph:&Graph,n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    if n.module_id!="screenshaver.volumetrics.supernova_remnant_pulsar_field_3d" { return None; }
    let samples=n.parameters.get("samples").and_then(|v|v.as_f64()).filter(|v|v.is_finite())
        .unwrap_or(48.0).round().clamp(20.0,64.0) as u64;
    let reachable=graph.output_reachable_ids();
    let mut direct=false; let mut field=false;let mut age=false;
    for edge in graph.connections.iter().filter(|edge|edge.from==n.id && reachable.contains(&edge.to)) {
        match edge.from_port {1|3=>direct=true,4=>age=true,_=>field=true}
    }
    // Lensing adds a bounded displacement to the direct ray integration.
    let remnant=n.parameters.get("pulsar").and_then(|v|v.as_f64()).unwrap_or(1.0);
    let morph=n.parameters.get("nebula_shape").and_then(|v|v.as_f64()).unwrap_or(4.0);
    let coverage=n.parameters.get("dark_coverage").and_then(|v|v.as_f64()).unwrap_or(0.55);
    let opacity=n.parameters.get("dark_opacity").and_then(|v|v.as_f64()).unwrap_or(6.0);
    // Two additional comoving noise evaluations and absorption. Random
    // mode must be budgeted for active dust even on a dust-free cycle.
    let dark=if morph>=4.5 || (coverage>0.0 && opacity>0.0) {160} else {0};
    let unit=dark+if morph>=4.5 || (remnant>=1.5 && remnant<2.5) {490} else {480};
    let mut work=if direct {512+samples*unit}else{0};
    if field {work+=unit;}
    if age || work==0 {work+=32;}
    Some((work,1))
}
// Stream construction is bounded independently from the legacy distance
// scan. Only a connected stream activates this profile; mixed-use producers
// retain the original distance estimate in addition to point construction.
fn spatial_particle_work_profile(graph:&Graph,n:&crate::maker_graph::Node,reachable:&std::collections::HashSet<NodeId>)->Option<(u64,u64)>{
    use crate::maker_compiler::{particles3d,particles2d,curves3d};
    let input=particles3d::input_wire(graph,n.id);
    let output=particles3d::output_slot(n.definition()).filter(|&p|graph.connections.iter().any(|c|c.from==n.id&&c.from_port==p&&reachable.contains(&c.to)));
    if input.is_none()&&output.is_none(){return None}
    let count=particles3d::capacity(graph,n.id);
    let other=particles2d::output_slot(n.definition());
    let ordinary=graph.connections.iter().any(|c|c.from==n.id&&Some(c.from_port)!=output&&Some(c.from_port)!=other&&reachable.contains(&c.to));
    let has_curve=curves3d::input_wires(graph,n.id)[0].is_some();
    let build=if output.is_some(){match n.module_id.as_str(){
        particles3d::BEZIER if input.is_none() => if has_curve{129*48+count*160}else{2048+count*480},
        particles3d::SPHERES if input.is_none() =>512+count*96,
        particles3d::ROTATE=>512+count*200,
        particles3d::ENVELOPE=>256+count*32,
        _=>256+count*8,
    }}else{0};
    let eval=if ordinary{match (n.module_id.as_str(),input.is_some()){
        (particles3d::BEZIER,true)=>256+count*112,
        (particles3d::SPHERES,true)=>256+count*80,
        (particles3d::BEZIER,false) if has_curve=>129*48+count*160,
        _=>node_safety_profile(n).map_or(524288,|(w,_)|w)
    }}else{0};
    let planar=particle_stream_work_profile(graph,n,reachable).map_or(0,|(w,_)|w);
    Some((512+build+eval+planar,1))
}
fn particle_stream_work_profile(graph:&Graph,n:&crate::maker_graph::Node,reachable:&std::collections::HashSet<NodeId>)->Option<(u64,u64)>{
    use crate::maker_compiler::particles2d;
    let input=particles2d::input_wire(graph,n.id);
    let output=particles2d::output_slot(n.definition()).filter(|&p|graph.connections.iter().any(|c|c.from==n.id&&c.from_port==p&&reachable.contains(&c.to)));
    if input.is_none()&&output.is_none(){return None}
    let count=particles2d::capacity(graph,n.id);
    let ordinary=graph.connections.iter().any(|c|c.from==n.id&&Some(c.from_port)!=output&&reachable.contains(&c.to));
    let build=if output.is_some(){match n.module_id.as_str(){
        "screenshaver.fields.independent_floating_particle_field_2d"|"screenshaver.patterns.perspective_streak_field_2d" if input.is_none()=>512+count*64,
        "screenshaver.animation.particle_lifetime_envelope"=>256+count*32,
        "screenshaver.fields.periodic_vortex_vector_field_2d"=>512+count*240,
        _=>256+count*4,
    }}else{0};
    let eval=if ordinary{match (n.module_id.as_str(),input.is_some()){
        ("screenshaver.fields.independent_floating_particle_field_2d",true)=>256+count*56,
        ("screenshaver.patterns.perspective_streak_field_2d",true)=>256+count*220,
        _=>node_safety_profile(n).map_or(524288,|(w,_)|w)
    }}else{0};
    Some((512+build+eval,1))
}
fn curve_stream_work_profile(graph:&Graph,n:&crate::maker_graph::Node,reachable:&std::collections::HashSet<NodeId>)->Option<(u64,u64)>{
    use crate::maker_compiler::{curves,curves3d};
    let has_path=curves3d::input_wires(graph,n.id).iter().any(Option::is_some);
    let output3=curves3d::output_slot(n.definition()).filter(|&p|graph.connections.iter().any(|c|c.from==n.id&&c.from_port==p&&reachable.contains(&c.to)));
    if has_path||output3.is_some(){
        let ordinary=graph.connections.iter().any(|c|c.from==n.id&&Some(c.from_port)!=output3&&reachable.contains(&c.to));
        let count=n.parameters.get("count").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(64.0).round().clamp(1.0,64.0) as u64;
        let construct=if output3.is_some()&&!has_path{
            match n.module_id.as_str(){
                "screenshaver.fields.viviani_curve_field_3d"=>129*48,
                "screenshaver.geometry.cyclic_spline_path_3d"=>129*64,
                _=>129*20,
            }
        }else{0};
        let eval=if has_path&&ordinary{
            match n.module_id.as_str(){
                "screenshaver.geometry.parametric_bridge_tube_field_3d"=>128*48,
                "screenshaver.geometry.curve_stitching_field_3d"=>128+count*96,
                "screenshaver.particles.bezier_curve_particle_system_3d"=>129*48+count*160,
                _=>0
            }
        }else if ordinary{node_safety_profile(n).map_or(524288,|(w,_)|w)}else{0};
        return Some((512+construct+eval,1))
    }
    if let Some(port)=curves::output_slot(n.definition()){
        if graph.connections.iter().any(|c|c.from==n.id&&c.from_port==port&&reachable.contains(&c.to)){
            let samples=n.parameters.get("segments").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(128.0).round().clamp(16.0,128.0) as u64+1;
            let unit=match n.module_id.as_str(){
                "screenshaver.geometry.bezier_curve_field_2d"=>32,
                "screenshaver.geometry.trochoidal_curve_field_2d"=>64,
                _=>96,
            };
            let old=if graph.connections.iter().any(|c|c.from==n.id&&c.from_port!=port&&reachable.contains(&c.to)){
                node_safety_profile(n).map_or(524288,|(w,_)|w)
            }else{0};
            return Some((old+512+samples*unit,1));
        }
    }
    let rails=curves::input_wires(graph,n.id).iter().flatten().count() as u64;
    if rails==0{return None}
    let count=n.parameters.get("count").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(64.0).round().clamp(2.0,64.0) as u64;
    let base=if n.module_id=="screenshaver.geometry.curve_stitching_field_2d"{128+count*64}else{node_safety_profile(n)?.0};
    Some((base+rails*(256+count*32),1))
}
// Mirror the audited shader loop limits using the f32 values sent to GLSL.
// Missing/invalid values are conservatively charged at the maximum rather
// than being interpreted as zero. The units retain existing calibration anchors.
fn bounded_particle_count(n:&crate::maker_graph::Node,key:&str,max:u64)->u64{
    n.parameters.get(key).and_then(|v|v.as_f64()).map(|v|v as f32)
        .filter(|v|v.is_finite()).map(|v|(v+0.5).floor().clamp(1.0,max as f32) as u64).unwrap_or(max)
}
fn torus_knot_counts(n:&crate::maker_graph::Node)->(u64,u64,u64){
    let p=|key:&str,lo:u64,hi:u64|n.parameters.get(key).and_then(|v|v.as_f64())
        .filter(|v|v.is_finite()).map(|v|v.round().clamp(lo as f64,hi as f64) as u64).unwrap_or(hi);
    let (mut a,mut b)=(p("winding_p",1,8),p("winding_q",1,8));
    while b!=0{let r=a%b;a=b;b=r;}
    let segments=p("segments",32,512);
    let span=4.max((segments+31)/32);
    (a.max(1),segments,(segments+span-1)/span)
}
fn node_safety_profile(n:&crate::maker_graph::Node)->Option<(u64,u64)> {
    let (local,multiplier)=safety_profile(&n.module_id)?;
    let local=if n.module_id==crate::maker_compiler::meshes::TORUS_KNOT{
        let (components,segments,groups)=torus_knot_counts(n);
        256+components*(segments*16+groups*32)
    }else if n.module_id=="screenshaver.geometry.poncelet_billiard_accumulation_2d" {
        let sides=n.parameters.get("sides").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(12.).round().clamp(3.,12.) as u64;
        let layers=n.parameters.get("layers").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(16.).round().clamp(1.,16.) as u64;
        192+32*sides*layers
    } else if n.module_id=="screenshaver.geometry.hopf_fibration_fiber_field_3d" {
        let count=n.parameters.get("count").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(24.).round().clamp(2.,24.) as u64;
        200+85*count
    } else if n.module_id==crate::maker_compiler::meshes::JITTERBUG {
        let mode=n.parameters.get("mode").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(3.).round().clamp(0.,3.) as u64;
        224+8*match mode{0=>56,1=>112,2=>168,_=>192}
    } else if n.module_id=="screenshaver.optics.spectrally_dispersed_ribbon_field_2d" {
        let count=n.parameters.get("count").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(32.0).round().clamp(1.0,3.0) as u64;
        // At most three local lanes and five spectral basis bands per lane.
        160+count*880
    } else if n.module_id=="screenshaver.dynamics.radial_surface_runoff_droplet_field_2d" {
        let num=|key:&str,default:f64|n.parameters.get(key).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(default);
        // Three neighboring angular cells, at most three unique radial slots per cell.
        let drops=if num("mode",2.0)>=1.5{num("drops",5.0).round().clamp(1.0,3.0) as u64}else{0};
        1100+3*drops*240
    } else if n.module_id=="screenshaver.dynamics.advected_liquid_jet_field_3d" {
        let num=|key:&str,default:f64|n.parameters.get(key).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(default);
        let count=num("count",16.0).round().clamp(6.0,24.0) as u64;
        let drops=if num("mode",1.0)>=1.5{num("droplets",6.0).round().clamp(1.0,12.0) as u64}else{0};
        320+240*count+96*drops
    } else if n.module_id=="screenshaver.volumetrics.analytical_volumetric_beam_array_3d" {
        let num=|key:&str,default:f64|n.parameters.get(key).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(default);
        let count=num("count",9.0).round().clamp(1.0,16.0) as u64;
        // Bound analytic interval evaluations without counting this as a raymarch.
        let intervals=if num("divergence",0.5)>0.0{3}else{1};
        let halo=if num("halo_gain",0.32)>0.0{1}else{0};
        let haze=if num("haze_variation",0.4)>0.0{36}else{0};
        160+count*(72+haze+intervals*(52+42*halo))
    } else if n.module_id==crate::maker_compiler::delaunay::ID {
        crate::maker_compiler::delaunay::estimated_work(n)
    } else if n.module_id==crate::maker_compiler::DEFOCUS_ID {
        let samples=n.parameters.get("samples").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(24.0).round().clamp(8.0,48.0) as u64;
        128+samples*42
    } else if n.module_id=="screenshaver.optics.optical_lens_ghost_anamorphic_flare_2d" {
        let count=n.parameters.get("count").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(8.0).round().clamp(1.0,8.0) as u64;
        128+count*240
    } else if n.module_id=="screenshaver.environment.solar_photosphere_granulation_field_3d" {
        let count=n.parameters.get("count").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(6.0).round().clamp(0.0,6.0) as u64;
        2048+count*160
    } else if n.module_id=="screenshaver.geometry.faceted_crystal_cluster_field_3d" {
        let count=n.parameters.get("count").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(12.0).round().clamp(1.0,12.0) as u64;
        96+count*176
    } else if n.module_id=="screenshaver.materials.multilayer_interference_material_response" {
        let pairs=n.parameters.get("pairs").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(6.0).round().clamp(1.0,6.0) as u64;
        256+pairs*640
    } else if n.module_id=="screenshaver.lighting.orbiting_point_light_array_3d" {
        let count=n.parameters.get("count").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(6.0).round().clamp(1.0,16.0) as u64;
        128+248*count
    } else if n.module_id=="screenshaver.fractals.affine_fold_carpet_accumulation_2d" {
        let depth=n.parameters.get("depth").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(7.0).round().clamp(1.0,16.0) as u64;
        128+248*depth
    } else if n.module_id=="screenshaver.fractals.generalized_koch_fractal_boundary_field_2d" {
        let value=|k:&str,d:f64,lo:f64,hi:f64| n.parameters.get(k).and_then(|v|v.as_f64())
            .filter(|v|v.is_finite()).unwrap_or(d).round().clamp(lo,hi) as u64;
        let sides=value("sides",3.0,3.0,12.0);
        let mode=value("mode",0.0,0.0,6.0);
        let bumps=if mode<3{1}else{value("bumps",3.0,1.0,3.0)};
        let children=3*bumps+1;
        let mut leaves=sides;let mut nodes=sides;
        for _ in 0..value("depth",3.0,0.0,5.0) {
            if leaves>3072/children {break;}
            leaves*=children;
            nodes+=leaves;
        }
        // Worst-case bounded tree traversal; pruning usually reduces this work.
        192+nodes*64
    } else if n.module_id=="screenshaver.coordinates.iterative_coordinate_fold_2d" {
        fold_iteration_work(n.parameters.get("iterations").and_then(|v|v.as_f64()))
    } else if n.module_id=="screenshaver.fields.independent_floating_particle_field_2d" {
        // The old 12544-unit charge corresponds to 64 particles, not 256.
        128+194*bounded_particle_count(n,"count",256)
    } else if n.module_id=="screenshaver.patterns.perspective_streak_field_2d" {
        // Retain the historical 16384-unit maximum for 64 streaks.
        128+254*bounded_particle_count(n,"density",64)
    } else if n.module_id=="screenshaver.fields.animated_layered_particle_field" {
        // Only the layer count changes the loop bound (not grid density).
        32+48*bounded_particle_count(n,"layers",8)
    } else if n.module_id=="screenshaver.geometry.animated_smooth_sphere_union_field_3d" {
        // Retain the historical 32768-unit maximum for 32 spheres.
        128+1020*bounded_particle_count(n,"sphere_count",32)
    } else if n.module_id == "screenshaver.particles.bezier_curve_particle_system_3d" {
        // Keep the previous estimate despite the more efficient table access.
        1152+96*bounded_particle_count(n,"count",64)
    } else if n.module_id == "screenshaver.geometry.deforming_hilbert_curve_3d"
        && n.parameters.get("order").and_then(|v| v.as_f64()).is_some_and(|order| order >= 3.5)
    {
        65_536
    } else if n.module_id == "screenshaver.geometry.beveled_polygon_stack_field_3d" {
        32+94*n.parameters.get("layers").and_then(|v|v.as_f64()).unwrap_or(16.0).round().clamp(1.0,16.0) as u64
    } else if n.module_id == "screenshaver.fractals.kaleidoscopic_ifs_transformation_3d" {
        32+60*n.parameters.get("iterations").and_then(|v|v.as_f64()).unwrap_or(12.0).round().clamp(1.0,12.0) as u64
    // New nested fields: parameter-sensitive screening; existing profiles unchanged.
    } else if n.module_id == "screenshaver.geometry.dislocated_nested_supershape_field_2d" {
        let layers = n.parameters.get("layers").and_then(|v| v.as_f64()).unwrap_or(16.0).round().clamp(1.0, 16.0) as u64;
        1024 * layers
    } else if n.module_id == "screenshaver.geometry.indexed_spatial_ring_field_3d" {
        let count=n.parameters.get("ring_count").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(32.).round().clamp(1.,32.) as u64;
        128*count
    } else if n.module_id == "screenshaver.geometry.pursuit_polygon_stack_3d" {
        let layers=n.parameters.get("layers").and_then(|v|v.as_f64()).unwrap_or(12.).round().clamp(1.,12.) as u64;
        let sides=n.parameters.get("sides").and_then(|v|v.as_f64()).unwrap_or(12.).round().clamp(3.,12.) as u64;
        let connected=n.parameters.get("connect").and_then(|v|v.as_f64()).unwrap_or(1.)>=0.5;
        64+32*layers*sides+if connected{17*sides*layers.saturating_sub(1)}else{0}
    } else if n.module_id == "screenshaver.geometry.dislocated_polygon_stack_field_3d" {
        let layers = n.parameters.get("layers").and_then(|v| v.as_f64()).unwrap_or(16.0).round().clamp(1.0, 16.0) as u64;
        let sides = n.parameters.get("sides").and_then(|v| v.as_f64()).unwrap_or(16.0).round().clamp(3.0, 16.0) as u64;
        let connect = n.parameters.get("connect").and_then(|v| v.as_f64()).unwrap_or(1.0) >= 0.5;
        64 * layers + if connect { 17 * sides * layers.saturating_sub(1) } else { 0 }
    } else if n.module_id == "screenshaver.geometry.dislocated_nested_shell_field_3d" {
        let layers = n.parameters.get("layers").and_then(|v| v.as_f64()).unwrap_or(12.0).round().clamp(1.0, 12.0) as u64;
        128 * layers
    } else if n.module_id == "screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d" {
        let layers = n.parameters.get("layers").and_then(|v| v.as_f64()).unwrap_or(8.0).round().clamp(1.0, 8.0) as u64;
        let solid = n.parameters.get("solid").and_then(|v| v.as_f64()).unwrap_or(3.0).round().clamp(0.0, 4.0) as u64;
        let (vertices, edges): (u64, u64) = match solid { 0 => (4, 6), 1 => (8, 12), 2 => (6, 12), 3 => (20, 30), _ => (12, 30) };
        let connect = n.parameters.get("connect").and_then(|v| v.as_f64()).unwrap_or(1.0) >= 0.5;
        (64 + 17 * edges + 8 * vertices) * layers + if connect {17 * vertices * layers.saturating_sub(1)} else {0}
    } else if n.module_id == "screenshaver.geometry.branching_nested_contour_accumulation_2d" {
        let branches = n.parameters.get("branches").and_then(|v| v.as_f64()).unwrap_or(3.0).round().clamp(2.0, 3.0) as u64;
        let depth = n.parameters.get("depth").and_then(|v| v.as_f64()).unwrap_or(4.0).round().clamp(0.0, 4.0) as u32;
        128 * (0..=depth).map(|i| branches.pow(i)).sum::<u64>()
    // Geometric accumulation estimates apply only to the new module IDs.
    } else if n.module_id == "screenshaver.geometry.spirographic_gear_curve_field_2d" {
        // Bounded motif search; large tooth counts do not multiply the loop count.
        let value = |key: &str, fallback: f64| n.parameters.get(key).and_then(|v| v.as_f64())
            .filter(|v| v.is_finite()).unwrap_or(fallback);
        let fixed = value("fixed_teeth",72.0).round().clamp(12.0,128.0);
        let mut rolling = value("rolling_teeth",30.0).round().clamp(6.0,128.0);
        let outside = value("family",0.0) >= 0.5;
        if !outside { rolling = rolling.min(fixed-1.0); }
        let ratio = rolling/fixed;
        let minimum = (16.0 * (ratio + if outside {1.0} else {-1.0}).abs()).ceil();
        let segments = value("samples",40.0).round().clamp(24.0,192.0).max(minimum) as u64;
        let pens = value("pen_count",2.0).round().clamp(1.0,4.0) as u64;
        let work = if value("trace_mode",0.0)>=1.5 {96} else {48};
        128 + work * segments * pens
    } else if n.module_id == "screenshaver.geometry.circle_arrangement_intersection_field_2d" {
        let count = n.parameters.get("count").and_then(|v| v.as_f64()).unwrap_or(24.0).round().clamp(1.0, 24.0) as u64;
        64 * count + 48 * count * count.saturating_sub(1) / 2
    } else if n.module_id == "screenshaver.geometry.tangent_normal_envelope_accumulation_2d" {
        let count = n.parameters.get("count").and_then(|v| v.as_f64()).unwrap_or(96.0).round().clamp(2.0, 96.0) as u64;
        let mode = n.parameters.get("mode").and_then(|v| v.as_f64()).unwrap_or(2.0);
        count * if mode >= 1.5 { 128 } else { 96 }
    } else if n.module_id == "screenshaver.geometry.proximity_network_accumulation_2d" {
        let count = n.parameters.get("count").and_then(|v| v.as_f64()).unwrap_or(24.0).round().clamp(2.0, 24.0) as u64;
        let topology = n.parameters.get("topology").and_then(|v| v.as_f64()).unwrap_or(3.0);
        let pairs = count * count.saturating_sub(1) / 2;
        96 * count + pairs * (40 + if topology >= 0.5 { 24 * count.saturating_sub(2) } else { 0 })
    } else if n.module_id == "screenshaver.geometry.spherical_geodesic_web_accumulation_3d" {
        let count = n.parameters.get("count").and_then(|v| v.as_f64()).unwrap_or(32.0).round().clamp(2.0, 32.0) as u64;
        let topology = n.parameters.get("topology").and_then(|v| v.as_f64()).unwrap_or(2.0);
        64 * count + if topology >= 1.5 { 32 * count * count } else { 0 }
    } else if n.module_id == "screenshaver.geometry.parametric_curve_bundle_accumulation_2d" {
        let count = n.parameters.get("count").and_then(|v| v.as_f64()).unwrap_or(24.0).round().clamp(2.0, 24.0) as u64;
        let segments = n.parameters.get("segments").and_then(|v| v.as_f64()).unwrap_or(64.0).round().clamp(8.0, 64.0) as u64;
        64 * count + 30 * count * segments
    } else if n.module_id == "screenshaver.geometry.kinematic_shape_echo_accumulation_2d" {
        let count = n.parameters.get("count").and_then(|v| v.as_f64()).unwrap_or(32.0).round().clamp(1.0, 32.0) as u64;
        256 * count
    // Advanced accumulation fields: new IDs only, no global budget changes.
    } else if n.module_id == "screenshaver.geometry.swept_cross_section_accumulation_field_3d" {
        let mode = n.parameters.get("mode").and_then(|v| v.as_f64()).unwrap_or(2.0);
        let profile = n.parameters.get("profile").and_then(|v| v.as_f64()).unwrap_or(1.0);
        128 + if mode >= 0.5 { 72 } else { 0 } + if profile >= 0.5 { 64 } else { 0 } + if mode >= 1.5 { 32 } else { 0 }
    } else if n.module_id == "screenshaver.geometry.multi_slice_polytope_accumulation_field_4d" {
        let count = n.parameters.get("count").and_then(|v| v.as_f64()).unwrap_or(8.0).round().clamp(1.0, 8.0) as u64;
        let family = n.parameters.get("family").and_then(|v| v.as_f64()).unwrap_or(2.0);
        if family < 0.5 { 192 + 48 * count } else if family < 1.5 { 320 + 96 * count } else { 384 + 144 * count }
    } else { local };
    Some((local,multiplier))
}
// Walk once in dependency order, then propagate evaluation multiplicities
// from the terminal. Ordinary graphs share main() locals. For any callable
// or amplified graph retain the historical per-edge conservative accounting.
pub(crate) fn safety_work(graph:&Graph)->Result<(u64,Vec<(NodeId,u64,u64)>),String> {
    safety_work_mode(graph,false)
}
// Only live preview uses the audited edge correction. Worker admission stays
// conservative until separate discovery regression testing is completed.
fn safety_work_mode(graph:&Graph,live:bool)->Result<(u64,Vec<(NodeId,u64,u64)>),String> {
    let projected=crate::maker_compiler::output_aware_graph(graph);
    let graph=projected.as_ref();
    let out=graph.nodes.iter().find(|n|n.definition().terminal).ok_or_else(|| maker_text("maker.audit.safety_output", "Missing output"))?.id;
    if crate::maker_compiler::resources::active(graph){
        let mut total=0u64;let mut details=Vec::new();
        let mut roots=crate::maker_compiler::resources::capture_roots(graph)?;
        roots.push(out);
        let cache=crate::maker_compiler::resources::curve_cache_nodes(graph);
        for root in roots{
            let (mut cost,mut stage)=safety_work_stage(graph,live,root,true)?;
            if let Some((curve,particle))=cache{
                // The fixed record pass replaces only the two audited stage
                // contributions. Keep all shading/downstream work and count
                // both texture records, depth, coverage and the bounds reads.
                if stage.iter().any(|(id,_,_)|*id==particle){
                    let count=crate::maker_compiler::particles3d::capacity(graph,particle);
                    for (id,calls,units) in &mut stage{
                        let replacement=if *id==curve{0}else if *id==particle{(384+count*80).saturating_mul(*calls)}else{continue};
                        cost=cost.saturating_sub(*units).saturating_add(replacement);*units=replacement;
                    }
                }
            }
            total=total.saturating_add(cost);details.append(&mut stage);
        }
        details.sort_by(|a,b|b.2.cmp(&a.2).then_with(||a.0.cmp(&b.0)));
        return Ok((total,details))
    }
    safety_work_mode_from(graph,live,out)
}

pub(crate) fn validate_caustic_geometry_budget(graph:&Graph,node:&crate::maker_graph::Node)->Result<(),String>{
    let Some(source)=graph.input_connection(node.id,0) else {return Ok(())};
    let (grid,bands)=crate::maker_compiler::caustic_grid_and_bands(node);
    let steps=node.parameters.get("steps").and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(40.0).round().clamp(16.0,64.0) as u64;
    let (work,_)=safety_work_mode_from(graph,false,source.from)?;
    let fixed=grid*grid*bands*(2*steps+32);
    if fixed.saturating_mul(work.saturating_add(64))>750_000_000 {
        return Err(runtime_text_or_factory_english("maker.optics.refractive_caustics.geometry_budget"));
    }
    Ok(())
}

fn safety_work_mode_from(graph:&Graph,live:bool,out:NodeId)->Result<(u64,Vec<(NodeId,u64,u64)>),String> {
    safety_work_stage(graph,live,out,false)
}
fn safety_work_stage(graph:&Graph,live:bool,out:NodeId,spatial:bool)->Result<(u64,Vec<(NodeId,u64,u64)>),String> {
    fn visit(graph:&Graph,id:NodeId,seen:&mut std::collections::HashSet<NodeId>,
        active:&mut std::collections::HashSet<NodeId>,order:&mut Vec<NodeId>,spatial:bool)->Result<(),String>{
        if seen.contains(&id){return Ok(())}
        if !active.insert(id){return Err(maker_text("maker.audit.safety_cycle", "Rendering deferred: cyclic safety dependency"))}
        if graph.node(id).is_none(){return Err(maker_text("maker.audit.safety_dependency", "Rendering deferred: missing safety dependency"))}
        for c in graph.connections.iter().filter(|c|c.to==id){
            if spatial && crate::maker_compiler::resources::is_resource_edge(graph,c){continue}
            visit(graph,c.from,seen,active,order,spatial)?;
        }
        active.remove(&id);seen.insert(id);order.push(id);Ok(())
    }
    let mut order=Vec::new();
    visit(graph,out,&mut std::collections::HashSet::new(),&mut std::collections::HashSet::new(),&mut order,spatial)?;
    let reachable=order.iter().copied().collect::<std::collections::HashSet<_>>();
    let mut profiles=HashMap::new();
    let mut amplified=false;
    for &id in &order {
        let n=graph.node(id).ok_or_else(|| maker_text("maker.audit.safety_node", "Missing safety dependency"))?;
        let profile=geometry_retrofit5c_ring_work_profile(graph,n).or_else(||geometry_retrofit5b_work_profile(graph,n)).or_else(||geometry_retrofit5a_work_profile(graph,n)).or_else(||geometry_retrofit4b_work_profile(graph,n)).or_else(||geometry_retrofit4a_work_profile(graph,n)).or_else(||geometry_retrofit3c_work_profile(graph,n)).or_else(||geometry_retrofit3b_work_profile(graph,n)).or_else(||geometry_retrofit3_work_profile(graph,n)).or_else(||spatial_particle_work_profile(graph,n,&reachable)).or_else(||particle_stream_work_profile(graph,n,&reachable)).or_else(||curve_stream_work_profile(graph,n,&reachable)).or_else(||new_sampling_profile(graph,n).map(|(w,f,g)|(w,f.max(g)))).or_else(||encapsulation_work_profile(n).map(|(w,f,m,b)|(w,f.max(m).max(b)))).or_else(||multi_surface_work_profile(graph,n).map(|(w,f,m)|(w,f.max(m)))).or_else(||aesthetic_sampling_profile(graph,n).map(|(w,f,b)|(w,f.max(b)))).or_else(||local_light_volume_work_profile(graph,n).map(|(w,d,g)|(w,d.max(g)))).or_else(||atmosphere_work_profile(graph,n)).or_else(||chromatic_volume_work_profile(graph,n)).or_else(||seeded_curved_lattice_work_profile(graph,n)).or_else(||axial_lattice_work_profile(graph,n)).or_else(||adaptive_proximity_work_profile(graph,n).map(|(w,d,e)|(w,d.max(e)))).or_else(||voxel_work_profile(graph,n)).or_else(||generalized_enneper_work_profile(graph,n)).or_else(||spirographic_3d_work_profile(graph,n)).or_else(||boy_surface_work_profile(graph,n)).or_else(||morin_surface_work_profile(graph,n)).or_else(||prism_work_profile(graph,n)).or_else(||geometry_batch1_work_profile(graph,n)).or_else(||geometry_batch2_work_profile(graph,n)).or_else(||geometry_batch3_work_profile(graph,n)).or_else(||hyperbolic_honeycomb_work_profile(graph,n)).or_else(||geodesic_surface_wave_work_profile(graph,n)).or_else(||vortex_smoke_ring_work_profile(graph,n)).or_else(||supernova_work_profile(graph,n)).or_else(||node_safety_profile(n)).ok_or_else(||maker_text("maker.audit.safety_profile_unknown", "Rendering deferred: unknown safety profile for {0} (node {1})").replace("{0}", &n.display_name().to_string()).replace("{1}", &id.to_string()))?;
        let profile=if spatial && n.module_id==crate::maker_compiler::meshes::ROTATE && crate::maker_compiler::meshes::input_wire(graph,id).is_some(){(profile.0.saturating_add(128),profile.1)}else{profile};
        let profile=if spatial && crate::maker_compiler::volumes::input_wire(graph,id).is_some(){
            let samples=local_light_volume_work_profile(graph,n).map(|(_,d,_)|d).or_else(||chromatic_volume_work_profile(graph,n).map(|(_,d)|d)).unwrap_or(64);
            (profile.0.saturating_add(samples.saturating_mul(32)),profile.1)
        }else{profile};
        let polygon_layers=|source:NodeId|graph.node(source).and_then(|n|n.parameters.get("layers")).and_then(|v|v.as_f64())
            .filter(|v|v.is_finite()).unwrap_or(16.0).round().clamp(1.0,16.0) as u64;
        let profile=if let Some(source)=crate::maker_compiler::spatial_acceleration::polygon_source(graph,n){
            (profile.0.saturating_add(96*polygon_layers(source)),profile.1)
        }else if n.module_id==crate::maker_compiler::spatial_acceleration::POLYGON{
            let mut outgoing=graph.connections.iter().filter(|c|c.from==id&&reachable.contains(&c.to)).peekable();
            if outgoing.peek().is_some()&&outgoing.all(|c|c.to_port==0&&graph.node(c.to).is_some_and(|target|
                crate::maker_compiler::spatial_acceleration::polygon_source(graph,target)==Some(id))){
                (48*polygon_layers(id),profile.1)
            }else{profile}
        }else{profile};
        amplified |= profile.1!=1 || n.definition().inputs.iter().any(|p|p.ty.starts_with("field"));
        profiles.insert(id,profile);
    }
    let mut counts=HashMap::<NodeId,u64>::new();counts.insert(out,1);
    let mut total=0u64;let mut details=Vec::new();
    for &id in order.iter().rev(){
        let (local,multiplier)=profiles[&id];
        let count=counts.get(&id).copied().unwrap_or(0);
        let contribution=local.saturating_mul(count);
        total=total.saturating_add(contribution);details.push((id,count,contribution));
        for c in graph.connections.iter().filter(|c|c.to==id){
            if spatial && crate::maker_compiler::resources::is_resource_edge(graph,c){continue}
            let entry=counts.entry(c.from).or_insert(0);
            // Field Traversal's position is a value argument, evaluated once
            // per invocation. Its seed remains sampled inside the 16-step loop.
            // Other consumers retain their existing conservative multipliers.
            let edge_multiplier = match graph.node(id).map(|node| node.module_id.as_str()) {
                Some(crate::maker_compiler::EDGE_FILTER_ID | crate::maker_compiler::INSTANCE_LATTICE_ID) => {
                    let (_,field,guide)=graph.node(id).and_then(|n|new_sampling_profile(graph,n)).unwrap_or((5500,104,54));
                    match c.to_port {0=>field,1 if graph.node(id).is_some_and(|n|n.module_id==crate::maker_compiler::EDGE_FILTER_ID)=>guide,_=>1}
                },
                Some(crate::maker_compiler::MULTI_SURFACE_ID) => {
                    let (_,field,materials)=graph.node(id).and_then(|n|multi_surface_work_profile(graph,n)).unwrap_or((5248,256,8));
                    match c.to_port {0=>field,1..=4=>materials,_=>1}
                },
                Some("screenshaver.geometry.adaptive_sdf_voxelization_field_3d") if c.to_port != 0 => 1,
                Some(crate::maker_compiler::ENCAPSULATION_ID) => {
                    let (_,field,material,background)=graph.node(id).and_then(encapsulation_work_profile).unwrap_or((30000,450,3,15));
                    match c.to_port {0=>field,1|2=>material,3=>background,_=>1}
                },
                Some("screenshaver.lighting.generalized_sdf_soft_shadow_integrator_3d" |
                     "screenshaver.materials.procedural_surface_relief_normal_3d" |
                     "screenshaver.optics.spectral_dispersion_dielectric_tracer_3d" |
                     "screenshaver.fields.animated_spatial_field_section_contour_sampler_2d" |
                     "screenshaver.optics.sdf_optical_thickness_sampler_3d") => {
                    let (_,field,background)=graph.node(id).and_then(|n|aesthetic_sampling_profile(graph,n)).unwrap_or((32768,460,4));
                    match c.to_port {
                        0=>field,
                        1 if graph.node(id).is_some_and(|n|n.module_id=="screenshaver.optics.spectral_dispersion_dielectric_tracer_3d")=>background,
                        _=>1,
                    }
                },
                Some("screenshaver.volumetrics.adaptive_chromatic_proximity_ray_integrator_3d") => {
                    let (_,guide,emission)=graph.node(id).and_then(|n|adaptive_proximity_work_profile(graph,n)).unwrap_or((16384,256,128));
                    match c.to_port {0=>guide,1=>emission,_=>1}
                },
                Some("screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d") if c.to_port >= 3 => 1,
                Some("screenshaver.volumetrics.volumetric_local_light_integrator_3d") => {
                    let (_,density,geometry)=graph.node(id).and_then(|n|local_light_volume_work_profile(graph,n)).unwrap_or((33792,224,384));
                    match c.to_port {0=>density,1=>geometry,_=>1}
                },
                Some(INTERNAL_REFLECTION) if c.to_port == 1 => 7,
                Some(FRACTURED_DIELECTRIC) if c.to_port == 1 => 16,
                Some(LIT_VOLUMETRIC_FOG) => match c.to_port { 0 => 168, 1 => 288, _ => 1 },
                Some(INTERNAL_REFLECTION) if c.to_port == 2 => 192,
                Some("screenshaver.fields.traversal") if live && c.to_port == 1 => 1,
                _ => multiplier,
            };
            *entry=if amplified {entry.saturating_add(count.saturating_mul(edge_multiplier))}else{1};
        }
    }
    details.sort_by(|a,b|b.2.cmp(&a.2).then_with(||a.0.cmp(&b.0)));
    Ok((total,details))
}
// Provisional conservative threshold; calibration requires real GPU measurements.
const MAX_FRAME_WORK:u64=500_000_000;
// The fixed atlas does not shrink with adaptive preview. Also enforce the
// capture budget before generating native file exports (including non-preview).
pub(crate) fn validate_volume_capture_budget(graph:&Graph)->Result<(),String>{
    if !crate::maker_compiler::volumes::active(graph){return Ok(())}
    let mut fixed=0u64;
    for (root,(w,h),volume) in crate::maker_compiler::resources::capture_sizes(graph,1,1)?{
        if volume{fixed=fixed.saturating_add(safety_work_stage(graph,false,root,true)?.0.saturating_mul(w as u64).saturating_mul(h as u64));}
    }
    if fixed>MAX_FRAME_WORK{return Err(runtime_text_or_factory_english("maker.volume.fixed_work"))}
    Ok(())
}

// Expanded live-preview allowance is limited to known ordinary, non-amplified
// official modules. Discovery and callable graphs retain the original ceiling.
pub(crate) fn adaptive_preview_work(graph:&Graph)->Result<(u64,u64),String>{
    graph.validate_renderable()?;
    if graph_source_cost(graph)>MAX_COMPILE_COST{return Err(maker_text("maker.audit.source_budget", "Rendering deferred: source complexity budget"))}
    let (work,_)=safety_work_mode(graph,true)?;
    let reachable=graph.output_reachable_ids();
    let ordinary=graph.nodes.iter().filter(|n|reachable.contains(&n.id)).all(|n|
        n.module_id.starts_with("screenshaver.") && n.definition().category!="Test" &&
        !n.definition().inputs.iter().any(|p|p.ty.starts_with("field")) &&
        (safety_profile(&n.module_id).is_some_and(|(_,m)|m==1)||curve_stream_work_profile(graph,n,&reachable).is_some_and(|(_,m)|m==1)||particle_stream_work_profile(graph,n,&reachable).is_some_and(|(_,m)|m==1)||spatial_particle_work_profile(graph,n,&reachable).is_some_and(|(_,m)|m==1)));
    Ok((work,if ordinary{5_000_000_000}else{MAX_FRAME_WORK}))
}
pub(crate) fn rendering_admission(graph:&Graph,w:i32,h:i32)->Result<(),String>{
    rendering_admission_impl(graph,w,h,MAX_FRAME_WORK,false)
}
pub(crate) fn rendering_admission_with_limit(graph:&Graph,w:i32,h:i32,limit:u64)->Result<(),String>{
    rendering_admission_impl(graph,w,h,limit,true)
}
fn rendering_admission_impl(graph:&Graph,w:i32,h:i32,limit:u64,live:bool)->Result<(),String>{
    graph.validate_renderable()?;
    if w<=0 || h<=0{return Err(maker_text("maker.audit.preview_dimensions", "Preview dimensions unavailable"))}
    crate::maker_compiler::resources::validate_size(graph,w,h)?;
    if graph_source_cost(graph)>MAX_COMPILE_COST{return Err(maker_text("maker.audit.source_budget", "Rendering deferred: source complexity budget"))}
    let (work,details)=safety_work_mode(graph,live)?;
    let frame=if crate::maker_compiler::volumes::active(graph)||crate::maker_compiler::meshes::active(graph){
        let out=graph.nodes.iter().find(|n|n.definition().terminal).unwrap().id;
        let mut total=safety_work_stage(graph,live,out,true)?.0.saturating_mul(w as u64).saturating_mul(h as u64);
        let mut fixed=0u64;
        for (root,(pw,ph),volume) in crate::maker_compiler::resources::capture_sizes(graph,w as u32,h as u32)?{
            let cost=safety_work_stage(graph,live,root,true)?.0.saturating_mul(pw as u64).saturating_mul(ph as u64);
            if volume{fixed=fixed.saturating_add(cost);}
            total=total.saturating_add(cost);
        }
        if fixed>MAX_FRAME_WORK{return Err(runtime_text_or_factory_english("maker.volume.fixed_work"))}
        total
    }else{
        // Optional native prepass is bounded and charged once, while the
        // existing analytic fallback estimate remains the safety floor.
        let output_graph=crate::maker_compiler::output_aware_graph(graph);
        work.saturating_mul(w as u64).saturating_mul(h as u64)
            .saturating_add(crate::maker_compiler::particles2d::cache_fixed_work(&output_graph))
            .saturating_add(crate::maker_compiler::particles3d::cache_fixed_work(&output_graph))
            .saturating_add(crate::maker_compiler::geometry_cache::cache_fixed_work(&output_graph))
            .saturating_add(if crate::maker_compiler::resources::curve_cache_nodes(&output_graph).is_some(){
                crate::maker_compiler::curves3d::CACHE_FIXED_WORK
            }else{0})
    };
    if frame>limit{
        let breakdown=details.iter().take(4).map(|(id,count,cost)|{
            let name=graph.node(*id).map(|n|n.display_name()).unwrap_or("Unknown");
            format!("{name} #{id}: {cost} (x{count})")
        }).collect::<Vec<_>>().join("; ");
        return Err(maker_text("maker.audit.preview_frame_budget", "Rendering deferred: estimated frame work {0} exceeds {1} ({2}x{3}; {4} units/pixel); top contributors: {5}; reduce complexity or preview size").replace("{0}", &frame.to_string()).replace("{1}", &limit.to_string()).replace("{2}", &w.to_string()).replace("{3}", &h.to_string()).replace("{4}", &work.to_string()).replace("{5}", &breakdown))
    }
    Ok(())
}

pub(crate) fn candidate_admission(graph:&Graph)->Result<(),String> {
    rendering_admission(graph,192,108)?;
    graph_preflight(graph)?;
    if graph.output_reachable_ids().iter().any(|id| graph.node(*id).is_some_and(|n| n.definition().category.eq_ignore_ascii_case("Test"))) { return Err(maker_text("maker.audit.discovery_test_module", "Test modules are excluded from shader candidate enumeration")); }
    let source_cost=graph_source_cost(graph);
    if source_cost>MAX_COMPILE_COST {
        return Err(maker_text("maker.audit.discovery_source_budget", "Source complexity deferred: estimated cost {0} exceeds {1}").replace("{0}", &source_cost.to_string()).replace("{1}", &MAX_COMPILE_COST.to_string()));
    }
    let runtime_work=graph_compile_cost(graph);
    if runtime_work>MAX_ESTIMATED_RUNTIME_WORK {
        return Err(maker_text("maker.audit.discovery_runtime_budget", "Runtime complexity deferred: estimated work {0} exceeds {1}").replace("{0}", &runtime_work.to_string()).replace("{1}", &MAX_ESTIMATED_RUNTIME_WORK.to_string()));
    }
    Ok(())
}


fn graph_preflight(graph:&Graph)->Result<(),String> {
    graph.validate_renderable()?;
    if crate::maker_compiler::resources::active(graph){
        if crate::maker_compiler::resources::temporal_active(graph){
            return Err(runtime_text_or_factory_english("maker.resource.temporal_discovery_deferred"));
        }
        if !maker_expanded_discovery::meaningful_graph(graph){
            return Err(runtime_text_or_factory_english("maker.resource.discovery_equivalent"));
        }
        crate::maker_compiler::resources::validate_size(graph,192,108)?;
    }
    crate::maker_compiler::validate_defocus_graph(graph)?;
    crate::maker_compiler::validate_caustic_graph(graph)?;
    if graph.nodes.iter().any(|node|graph.output_reachable_ids().contains(&node.id)&&node.module_id==crate::maker_compiler::CAUSTIC_ID){
        return Err(runtime_text_or_factory_english("maker.optics.refractive_caustics.discovery_deferred"));
    }
    let reachable = graph.output_reachable_ids();
    if graph.nodes.iter().any(|node| reachable.contains(&node.id) && node.module_id == LIT_VOLUMETRIC_FOG) {
        return Err(runtime_text_or_factory_english("maker.volumetrics.lit_fog.discovery_deferred"));
    }
    if graph.nodes.iter().any(|node| reachable.contains(&node.id) && node.module_id == FRACTURED_DIELECTRIC) {
        return Err(runtime_text_or_factory_english("maker.optics.fractured_dielectric.discovery_deferred"));
    }
    if graph.nodes.iter().any(|node| reachable.contains(&node.id) && node.module_id == GRAVITATIONAL_BENDING) {
        return Err(runtime_text_or_factory_english("maker.optics.gravitational_bending.discovery_deferred"));
    }
    if graph.nodes.iter().any(|node| reachable.contains(&node.id) && node.module_id == INTERNAL_REFLECTION) {
        return Err(runtime_text_or_factory_english("maker.optics.internal_reflection.discovery_deferred"));
    }
    Ok(())
}

// Bound graph snapshots independently in discovery.
const MAX_PENDING_RENDER_JOBS: usize = 96;
/// Six separately timed stages. CPU stages never call GLSL or OpenGL.
const DEFAULT_MAX_ENUMERATIONS:usize=50_000;
const CANDIDATES_EVALUATED:usize=1_000;
const CANDIDATES_RETAINED:usize=500;
const MAX_RAW_GRAPHS:usize=12_000;
// Bounded opt-in reservoir for the heavier native plan validation.
const MAX_RESOURCE_RAW_GRAPHS:usize=2_048;
const CPU_STAGE_BATCH:usize=256;

#[derive(Clone,Copy,PartialEq,Eq)]
enum DiscoveryStage {Feasibility,Enumerate,Validate,Deduplicate,Qualify,Ready}
impl DiscoveryStage {
    fn display_name(self) -> String {
        match self {
            Self::Feasibility => maker_text("maker.audit.stage_feasibility", "0 Connection feasibility"),
            Self::Enumerate => maker_text("maker.audit.stage_enumerate", "1 Enumeration"),
            Self::Validate => maker_text("maker.audit.stage_validate", "2 Structural validation"),
            Self::Deduplicate => maker_text("maker.audit.stage_deduplicate", "3 Deduplication"),
            Self::Qualify => maker_text("maker.audit.stage_qualify", "4 Static qualification"),
            Self::Ready => maker_text("maker.audit.stage_ready", "CPU stages complete"),
        }
    }
    fn name(self)->&'static str {match self {Self::Feasibility=>"0 Connection feasibility",Self::Enumerate=>"1 Enumeration",Self::Validate=>"2 Structural validation",Self::Deduplicate=>"3 Deduplication",Self::Qualify=>"4 Static qualification",Self::Ready=>"CPU stages complete"}}
}
fn discovery_cpu_seconds()->f64 {
    #[cfg(unix)] unsafe {
        let mut usage:libc::rusage=std::mem::zeroed();
        if libc::getrusage(libc::RUSAGE_SELF,&mut usage)==0 {
            return usage.ru_utime.tv_sec as f64+usage.ru_utime.tv_usec as f64/1e6
                +usage.ru_stime.tv_sec as f64+usage.ru_stime.tv_usec as f64/1e6;
        }
    }
    0.0
}
fn discovery_rss_kib()->usize {
    #[cfg(target_os="linux")]
    if let Ok(status)=std::fs::read_to_string("/proc/self/status") {
        if let Some(line)=status.lines().find(|line|line.starts_with("VmRSS:")) {
            return line.split_whitespace().nth(1).and_then(|v|v.parse().ok()).unwrap_or(0);
        }
    }
    0
}
fn discovery_threads()->usize {
    let available=std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1);
    std::env::var("SCREENSHAVER_MAKER_CPU_WORKERS").ok()
        .and_then(|v|v.parse::<usize>().ok()).unwrap_or((available/2).max(1)).clamp(1,available)
}
fn parallel_map<T:Sync,R:Send,F:Fn(&T)->R+Sync>(items:&[T],workers:usize,f:F)->Vec<R>{
    if items.is_empty(){return Vec::new()}
    let count=workers.min(items.len());
    if count==1{return items.iter().map(f).collect()}
    let chunk=items.len().div_ceil(count);
    std::thread::scope(|scope|{
        let f=&f;
        let handles:Vec<_>=items.chunks(chunk).map(|part|scope.spawn(move ||part.iter().map(f).collect::<Vec<R>>())).collect();
        let mut output=Vec::with_capacity(items.len());
        for handle in handles {output.extend(handle.join().expect("Maker CPU qualification worker panicked"));}
        output
    })
}
// Reuse one scratch graph per worker instead of cloning the inventory per candidate.
fn parallel_candidate_map<R:Send,F:Fn(&Graph)->R+Sync>(items:&[CompactCandidate],workers:usize,base:&Graph,f:F)->Vec<R>{
    if items.is_empty(){return Vec::new()}
    let chunk=items.len().div_ceil(workers.max(1).min(items.len()));
    std::thread::scope(|scope|{
        let f=&f;
        let handles:Vec<_>=items.chunks(chunk).map(|part|scope.spawn(move ||{
            let mut scratch=base.clone();
            part.iter().map(|candidate|{candidate.load_into(&mut scratch);f(&scratch)}).collect::<Vec<R>>()
        })).collect();
        let mut output=Vec::with_capacity(items.len());
        for handle in handles{output.extend(handle.join().expect("Maker CPU qualification worker panicked"));}
        output
    })
}
fn connection_key(graph:&Graph)->Vec<(NodeId,usize,NodeId,usize)> {
    let mut key:Vec<_>=graph.connections.iter().map(|c|(c.from,c.from_port,c.to,c.to_port)).collect();
    key.sort_unstable();key
}
// Semantic quality is a downstream ranking preference, NOT a graph validity rule.
// No work is added to the canonical-parent traversal or its checkpoint cursors.
fn semantic_pair_penalty(from:&str,to:&str)->u32 {
    if from==to && !from.is_empty() {return 0}
    if from.is_empty() || to.is_empty() {return 2}
    // Coordinate transforms and mask/intensity conversions are useful artistic connections.
    if matches!((from,to),("uv","position2d")|("position2d","uv")
        |("offset2d","position2d")|("position2d","offset2d")
        |("direction2d","position2d")|("position2d","direction2d")
        |("position3d","direction3d")|("direction3d","position3d")
        |("mask","intensity")|("intensity","mask")
        |("distance","curvature")|("curvature","distance")
        |("occlusion","mask")|("mask","occlusion")) {return 1}
    // Normal/color and position/color mismatches are especially likely to be unproductive.
    if (from=="color" && matches!(to,"normal3d"|"position3d"|"direction3d"))
        || (to=="color" && matches!(from,"normal3d"|"position3d"|"direction3d")) {return 5}
    3
}
fn graph_semantic_penalty(graph:&Graph)->u32 {
    graph.connections.iter().fold(0u32,|score,c| {
        let Some(source)=graph.node(c.from) else {return score};
        let Some(target)=graph.node(c.to) else {return score};
        let Some(from)=source.output_port(c.from_port) else {return score};
        let Some(to)=target.input_port(c.to_port) else {return score};
        // Native contracts are exact, not ordinary semantic-role strings.
        if from.ty==crate::maker_compiler::resources::PORT_TYPE && to.ty==from.ty{return score}
        score.saturating_add(semantic_pair_penalty(&from.semantic_role,&to.semantic_role))
    })
}

// Discovery preference only: a normal evaluated at the default origin is the
// same normal for every pixel. This is legal GLSL, but a poor callable thumbnail.
// Do not alter graph validity, module defaults, or manually authored graphs.
fn callable_sampling_penalty(graph:&Graph)->u32 {
    if !graph_has_callable_edge(graph) {return 0;}
    let reachable=graph.output_reachable_ids();
    let mut penalty=0u32;
    for node in &graph.nodes {
        if !reachable.contains(&node.id) {continue;}
        if node.module_id!="screenshaver.geometry.sdf_normal_estimation" {continue;}
        let definition=node.definition();
        let field=definition.inputs.iter().position(|p|p.ty=="field3d");
        let position=definition.inputs.iter().position(|p|p.ty=="vec3" &&
            (p.semantic_role=="position3d" || p.id=="position"));
        if let (Some(field),Some(position))=(field,position) {
            if graph.input_connection(node.id,field).is_some() &&
                graph.input_connection(node.id,position).is_none() {
                // Strong preference for spatially supplied normals, not a rejection.
                penalty=penalty.saturating_add(40);
            }
        }
    }
    penalty
}

// A deliberately conservative structural hint, not a proof of pixel motion.
// Only a time-dependent module on the reachable output path counts; declaring
// u_time in the shader header alone is not evidence of animation.
fn graph_time_dependency_hint(graph:&Graph)->bool {
    let projected=crate::maker_compiler::output_aware_graph(graph);
    let graph=projected.as_ref();
    let reachable=graph.output_reachable_ids();
    graph.nodes.iter().any(|n|reachable.contains(&n.id) && {
        let m=n.definition();
        m.glsl_outputs.iter().any(|expression|expression.contains("u_time") || expression.contains("{time}")) ||
        m.parameters.iter().any(|p|p.id=="speed" &&
            m.glsl_outputs.iter().any(|expression|expression.contains("{speed}"))) ||
        matches!(n.module_id.as_str(),"screenshaver.geometry.rotation_3d"|
            "screenshaver.fields.sdf_raymarch"|"screenshaver.fields.traversal")
    })
}

fn graph_discovery_penalty(graph:&Graph)->u32 {
    let base=graph_semantic_penalty(graph).saturating_add(callable_sampling_penalty(graph));
    // This small tie preference never invalidates static shaders.
    if graph_has_callable_edge(graph) && !graph_time_dependency_hint(graph) {
        base.saturating_add(2)
    } else {base}
}

// Stable, connection-count-neutral priority for GPU admission. The hash
// uses connection identities, never the number of connections or a complexity
// score. It makes selection reproducible across runs and worker counts.
fn discovery_priority(graph:&Graph)->u64 {
    let mut h=0xcbf29ce484222325u64;
    for (from,from_port,to,to_port) in connection_key(graph) {
        for value in [from,from_port as u64,to,to_port as u64] {
            for byte in value.to_le_bytes() {
                h=(h^(byte as u64)).wrapping_mul(0x100000001b3);
            }
        }
    }
    // Avalanche to remove ordering patterns from low hash bits.
    h^=h>>30;h=h.wrapping_mul(0xbf58476d1ce4e5b9);
    h^=h>>27;h=h.wrapping_mul(0x94d049bb133111eb);h^(h>>31)
}

// Stable composition fingerprint for temporary candidate project names. This is
// deliberately separate from discovery_priority: discovery ranking must not change.
// The fingerprint excludes editor positions, expansion flags and revision counters.
fn candidate_composition_fingerprint(graph:&Graph)->String {
    let mut nodes:Vec<_>=graph.nodes.iter().map(|n|{
        (n.id,n.module_id.as_str(),&n.parameters)
    }).collect();
    nodes.sort_by_key(|n|n.0);
    let mut edges:Vec<_>=graph.connections.iter().map(|c|{
        (c.from,c.from_port,c.to,c.to_port)
    }).collect();
    edges.sort_unstable();
    let payload=serde_json::to_vec(&(nodes,edges)).unwrap_or_default();
    let mut hash=0xcbf29ce484222325u64;
    for byte in payload {hash=(hash^(byte as u64)).wrapping_mul(0x100000001b3);}
    // 64-bit avalanche, identical to the existing discovery priority finalizer.
    hash^=hash>>30;hash=hash.wrapping_mul(0xbf58476d1ce4e5b9);
    hash^=hash>>27;hash=hash.wrapping_mul(0x94d049bb133111eb);
    format!("{:016X}",hash^(hash>>31))
}

// Downstream-only graph diversity: compare complete typed edge identities.
// Never used by the canonical enumerator or its checkpoint cursor.
fn shared_connection_count(a:&[(NodeId,usize,NodeId,usize)],b:&[(NodeId,usize,NodeId,usize)])->usize {
    let (mut i,mut j,mut shared)=(0,0,0);
    while i<a.len() && j<b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less=>i+=1,
            std::cmp::Ordering::Greater=>j+=1,
            std::cmp::Ordering::Equal=>{shared+=1;i+=1;j+=1;}
        }
    }
    shared
}

// Pick from a bounded, semantically ranked shortlist. A repeated edge costs
// two penalty units; semantic compatibility remains a preference, not a rule.
fn select_diverse_gpu_indices(graphs:&[CompactCandidate],ranked:&[(u32,u64,usize)],limit:usize)->Vec<usize>{
    const DIVERSITY_POOL:usize=1024;
    let pool=&ranked[..ranked.len().min(DIVERSITY_POOL)];
    let keys:Vec<_>=pool.iter().map(|(_,_,i)|graphs[*i].key()).collect();
    let mut chosen=Vec::<usize>::new();
    let mut used=vec![false;pool.len()];
    for _ in 0..limit.min(pool.len()) {
        let mut best:Option<(u32,u64,usize,usize)>=None;
        for (position,&(semantic,hash,index)) in pool.iter().enumerate(){
            if used[position]{continue}
            let overlap=chosen.iter().map(|&selected|shared_connection_count(&keys[position],&keys[selected])).max().unwrap_or(0);
            let penalty=semantic.saturating_add((overlap as u32).saturating_mul(2));
            let candidate=(penalty,hash,index,position);
            if best.is_none_or(|previous|candidate<previous){best=Some(candidate);}
        }
        if let Some((_,_,_,position))=best {used[position]=true;chosen.push(position);}
    }
    chosen.into_iter().map(|position|pool[position].2).collect()
}

// Ignore incidental ordinary wiring and node instance IDs when classifying
// resource compositions. Distinct node types, resource routes and terminal
// producer ports matter; slight variations remain available as a fallback.
fn current_discovery_resource_edge(base:&Graph,c:&crate::maker_graph::Connection)->bool{
    use crate::maker_compiler::resources::{self as r,Direction,Binding,FrameRead};
    base.node(c.to).and_then(|node|node.resolved_definition()).and_then(|module|
        r::port_at(module,Direction::Input,c.to_port)).is_some_and(|p|
            !matches!(p.declaration.binding,Binding::Sample{timing:FrameRead::Previous,..}|Binding::ImageSource{timing:FrameRead::Previous}))
}
pub(crate) fn graph_has_current_discovery_resource(graph:&Graph)->bool{
    if !graph.connections.iter().any(|c|current_discovery_resource_edge(graph,c)){return false}
    let reachable=graph.output_reachable_ids();
    graph.connections.iter().any(|c|reachable.contains(&c.to)&&current_discovery_resource_edge(graph,c))
}
// Identity follows the complete active visual path, not just its terminal
// effect. A source remains the same artistic contribution when another
// renderer, palette, or artistic transform is inserted after it.
#[derive(Default,Debug,Clone)]
struct ResourceEffectProfile { primary:String,source:String,effects:Vec<String> }
impl ResourceEffectProfile {
    fn reservoir_key(&self)->&str {
        if self.source.is_empty(){&self.primary}else{&self.source}
    }
}
fn resource_effect_profile(base:&Graph,connections:&[crate::maker_graph::Connection])->ResourceEffectProfile{
    let mut queue=std::collections::VecDeque::new();
    let mut visited=std::collections::HashSet::new();
    let mut effects=std::collections::BTreeSet::new();
    let mut primary=String::new();
    let mut source=String::new();
    let mut source_is_resource=false;
    let mut fallback=String::new();
    let mut spatial_fallback=String::new();
    let resource_edges:Vec<_>=connections.iter().filter(|c|current_discovery_resource_edge(base,c)).collect();
    let resource_consumers:std::collections::HashSet<_>=resource_edges.iter().map(|c|c.to).collect();
    let resource_producers:std::collections::HashSet<_>=resource_edges.iter().map(|c|c.from).collect();
    if let Some(output)=base.nodes.iter().find(|n|n.module_id=="screenshaver.output.color"){
        queue.push_back(output.id);
    }
    while let Some(id)=queue.pop_front(){
        if !visited.insert(id){continue}
        let Some(node)=base.node(id) else{continue};
        let module=node.definition();
        if !module.terminal{
            if fallback.is_empty(){fallback=node.module_id.clone();}
            let utility=matches!(module.category.as_str(),"Color"|"Math"|"Camera"|"Animation"|"Coordinates"|"Noise"|"Compositing");
            // Renderers are shared machinery. Attribute the visible scene to
            // the actual contributing sources, not to the chosen integrator.
            let renderer=matches!(node.module_id.as_str(),
                "screenshaver.geometry.indexed_mesh_rasterizer_3d"|
                "screenshaver.fields.sdf_raymarch"|
                "screenshaver.fields.volume_density_ray_integrator"|
                "screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d"|
                "screenshaver.volumetrics.volumetric_local_light_integrator_3d"|
                "screenshaver.volumetrics.adaptive_chromatic_proximity_ray_integrator_3d");
            let spatial_effect=resource_consumers.contains(&id)&&(module.category=="Coordinates"
                ||node.module_id=="screenshaver.compositing.anisotropic_edge_preserving_filter_2d");
            let visual_compositor=matches!(node.module_id.as_str(),
                "screenshaver.compositing.twisted_slit_scan_2d"|
                "screenshaver.compositing.optical_feedback_chamber_2d"|
                "screenshaver.compositing.persistent_trail_accumulation_2d"|
                "screenshaver.compositing.anisotropic_edge_preserving_filter_2d");
            // Noise producing a real sampled resource is a visual source.
            // Ordinary noise used for modulation remains shared support.
            let resource_noise=module.category=="Noise"&&resource_producers.contains(&id);
            if !renderer&&(!utility||visual_compositor||resource_noise){
                if primary.is_empty(){primary=node.module_id.clone();}
                effects.insert(node.module_id.clone());
                // The raw reservoirs group on an upstream visual source:
                // favor actual resource producers, then upstream traversal
                // order. Every contributing identity is still quota-checked.
                let produces_resource=resource_producers.contains(&id);
                if produces_resource||!source_is_resource{
                    source=node.module_id.clone();
                    source_is_resource=produces_resource;
                }
            }else if spatial_effect&&spatial_fallback.is_empty(){
                spatial_fallback=node.module_id.clone();
            }
        }
        // Traverse only the path contributing to Output Color. Disconnected
        // randomly selected library inventory must never consume diversity.
        let mut upstream:Vec<_>=connections.iter().filter(|c|c.to==id).map(|c|(c.to_port,c.from,c.from_port)).collect();
        upstream.sort_unstable();
        queue.extend(upstream.into_iter().map(|(_,from,_)|from));
    }
    if primary.is_empty(){
        primary=if spatial_fallback.is_empty(){fallback}else{spatial_fallback};
    }
    if effects.is_empty()&&!primary.is_empty(){effects.insert(primary.clone());}
    ResourceEffectProfile{primary,source,effects:effects.into_iter().collect()}
}

type ResourceComposition=(String,Vec<(String,usize,String,usize)>);
fn resource_composition(base:&Graph,candidate:&CompactCandidate)->ResourceComposition{
    let mut root=String::new();
    let mut routes=Vec::new();
    for c in &candidate.connections{
        let (Some(from),Some(to))=(base.node(c.from),base.node(c.to)) else{continue};
        if to.definition().terminal{root=format!("{}:{}",from.module_id,c.from_port);}
        if current_discovery_resource_edge(base,c){
            routes.push((from.module_id.clone(),c.from_port,to.module_id.clone(),c.to_port));
        }
    }
    routes.sort_unstable();
    (root,routes)
}

// A small gallery may keep four examples of an effect. Its allowance grows
// with genuine gallery diversity, but a single module never gets more than
// sixteen slots. This is a thumbnail coverage policy, not graph admission.
const RESOURCE_MODULE_BATCH_LIMIT:usize=8;
fn resource_effect_limit(retained:usize)->usize{(4+retained/8).min(16)}
fn resource_effect_counts<'a>(effects:impl IntoIterator<Item=&'a Vec<String>>)->HashMap<String,usize>{
    let mut counts=HashMap::new();
    for modules in effects{for id in modules{*counts.entry(id.clone()).or_insert(0)+=1;}}
    counts
}
fn saturated_resource_effect<'a>(effects:&'a [String],counts:&HashMap<String,usize>,limit:usize)->Option<&'a str>{
    effects.iter().find(|id|counts.get(*id).copied().unwrap_or(0)>=limit).map(String::as_str)
}
fn shared_resource_effect(a:&[String],b:&[String])->bool{
    a.iter().any(|id|b.binary_search(id).is_ok())
}

#[derive(Default)]
struct ResourceDiversityHistory {
    attempted_effects:HashMap<String,usize>,
    attempted_compositions:HashMap<ResourceComposition,usize>,
    retained_effects:HashMap<String,usize>,
    retained_count:usize,
}
impl ResourceDiversityHistory{
    fn set_gallery(&mut self,candidates:&[Candidate]){
        self.retained_count=candidates.iter().filter(|c|!c.resource_effects.is_empty()).count();
        self.retained_effects=resource_effect_counts(candidates.iter().map(|c|&c.resource_effects));
    }
}

// Prevent a dominant effect from occupying the entire raw reservoir before
// qualification. Keep the same global bound, preferentially displace an
// overrepresented visual-source bucket, and use deterministic reservoir
// sampling within equally represented buckets.
#[derive(Default)]
struct ResourceReservoirBucket {seen:u64,slots:Vec<usize>}
#[derive(Default)]
struct ResourceReservoir {buckets:std::collections::BTreeMap<String,ResourceReservoirBucket>}
impl ResourceReservoir{
    fn offer(&mut self,key:&str,graph:CompactCandidate,pool:&mut Vec<CompactCandidate>,capacity:usize){
        if capacity==0{return}
        let bucket=self.buckets.entry(key.to_owned()).or_default();
        bucket.seen+=1;
        let seen=bucket.seen;
        let own=bucket.slots.len();
        if pool.len()<capacity{
            bucket.slots.push(pool.len());pool.push(graph);return
        }
        let Some((donor,max_count))=self.buckets.iter()
            .map(|(id,b)|(id,b.slots.len()))
            .max_by(|a,b|a.1.cmp(&b.1).then_with(||b.0.cmp(a.0)))
            .map(|(id,count)|(id.clone(),count)) else{return};
        if own<max_count.saturating_sub(1)||own==0{
            let slots=&mut self.buckets.get_mut(&donor).expect("reservoir donor exists").slots;
            let pick=(seen.wrapping_mul(0x9E3779B97F4A7C15)%(slots.len() as u64)) as usize;
            let slot=slots.swap_remove(pick);
            pool[slot]=graph;
            self.buckets.get_mut(key).expect("reservoir bucket exists").slots.push(slot);
        }else if let Some(position)=reservoir_slot(seen,own){
            let slot=self.buckets[key].slots[position];
            pool[slot]=graph;
        }
    }
}

fn select_resource_gpu_indices(base:&Graph,graphs:&[CompactCandidate],ranked:&[(u32,u64,usize)],limit:usize,history:&mut ResourceDiversityHistory)->Vec<usize>{
    let signatures:Vec<_>=ranked.iter().map(|&(_,_,i)|resource_composition(base,&graphs[i])).collect();
    let profiles:Vec<_>=ranked.iter().map(|&(_,_,i)|resource_effect_profile(base,&graphs[i].connections)).collect();
    let families:Vec<_>=ranked.iter().map(|&(_,_,i)|maker_expanded_discovery::candidate_families(base,&graphs[i])).collect();
    let keys:Vec<_>=ranked.iter().map(|&(_,_,i)|graphs[i].key()).collect();
    let mut covered=std::collections::BTreeSet::new();
    let mut by_root=HashMap::<&str,usize>::new();
    let mut batch_effects=HashMap::<String,usize>::new();
    let mut chosen=Vec::<usize>::new();let mut used=vec![false;ranked.len()];let mut callable=0;
    // Maintain maximal structural overlap incrementally instead of comparing
    // against every selected graph again on every selection round.
    let mut overlaps=vec![0usize;ranked.len()];
    let gallery_limit=resource_effect_limit(history.retained_count);
    for _ in 0..limit.min(ranked.len()){
        let best=ranked.iter().enumerate().filter(|(p,_)|{
            !used[*p]&&saturated_resource_effect(&profiles[*p].effects,&history.retained_effects,gallery_limit).is_none()
                &&saturated_resource_effect(&profiles[*p].effects,&batch_effects,RESOURCE_MODULE_BATCH_LIMIT).is_none()
        }).min_by_key(|(p,entry)|{
            let (semantic,hash,i)=**entry;
            let composition=&signatures[*p];
            let profile=&profiles[*p];
            let retained=profile.effects.iter().map(|id|history.retained_effects.get(id).copied().unwrap_or(0)).max().unwrap_or(0);
            let attempted=profile.effects.iter().map(|id|history.attempted_effects.get(id).copied().unwrap_or(0)).max().unwrap_or(0);
            let composition_count=history.attempted_compositions.get(composition).copied().unwrap_or(0);
            let root_count=*by_root.get(composition.0.as_str()).unwrap_or(&0);
            let new_family=families[*p].iter().any(|ty|!covered.contains(ty));
            (retained,attempted,!new_family,composition_count,root_count,callable<8&&!graphs[i].callable,
                semantic.saturating_add((overlaps[*p] as u32).saturating_mul(2)),hash,i)
        }).map(|(p,_)|p);
        let Some(p)=best else{break};
        used[p]=true;chosen.push(p);
        covered.extend(families[p].iter().copied());
        *history.attempted_compositions.entry(signatures[p].clone()).or_insert(0)+=1;
        *by_root.entry(signatures[p].0.as_str()).or_insert(0)+=1;
        for id in &profiles[p].effects{
            *history.attempted_effects.entry(id.clone()).or_insert(0)+=1;
            *batch_effects.entry(id.clone()).or_insert(0)+=1;
        }
        for (i,key) in keys.iter().enumerate(){if !used[i]{overlaps[i]=overlaps[i].max(shared_connection_count(&keys[p],key));}}
        callable+=usize::from(graphs[ranked[p].2].callable);
    }
    if !chosen.is_empty()||!ranked.is_empty(){
        let mut top:Vec<_>=batch_effects.iter().collect();
        top.sort_unstable_by(|a,b|b.1.cmp(a.1).then_with(||a.0.cmp(b.0)));
        top.truncate(5);
        crate::maker::operational_log(format_args!("[MAKER RESOURCE EFFECT BALANCE] eligible={} selected={} gallery={} per_effect_limit={} batch_effects={:?}",ranked.len(),chosen.len(),history.retained_count,gallery_limit,top));
    }
    chosen.into_iter().map(|p|ranked[p].2).collect()
}

// A callable is counted only when a real graph edge uses a field-typed port.
fn graph_has_callable_edge(graph:&Graph)->bool {
    graph.connections.iter().any(|c| {
        graph.node(c.from).and_then(|n|n.output_port(c.from_port))
            .is_some_and(|p|p.ty=="field2d" || p.ty=="field3d")
    })
}

// Deterministic reservoir admission: every output-connected graph encountered
// has equal probability of occupying one of the bounded raw slots. This avoids
// keeping only the first 12,000 states of a depth-first traversal.
fn reservoir_slot(ordinal:u64,capacity:usize)->Option<usize>{
    if ordinal<=capacity as u64 {return Some((ordinal-1) as usize)}
    let mut x=ordinal^0x9e3779b97f4a7c15;
    x^=x>>30;x=x.wrapping_mul(0xbf58476d1ce4e5b9);
    x^=x>>27;x=x.wrapping_mul(0x94d049bb133111eb);x^=x>>31;
    let index=((x as u128*ordinal as u128)>>64) as u64;
    (index<capacity as u64).then_some(index as usize)
}

/// Stage 0: immutable port-compatibility index for this exact node inventory.
/// Potential reachability is intentionally optimistic: dynamic cycles are checked
/// during enumeration, and no partially wired graph is rejected as incomplete.
// Dense instance/port indices refer to immutable workspace records.
// Edge IDs index one shared array; incoming lists contain only IDs.
// Output descriptors are temporary; unused reverse adjacency is not allocated.
struct IndexedPort { node:usize, port:usize, descriptor:crate::maker_module::Port }
struct IndexedEdge { key:(NodeId,usize,NodeId,usize), rank:u64 }
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord,serde::Serialize,serde::Deserialize)]
#[serde(rename_all="snake_case")]
enum DiscoveryScope { Conventional, Spatial, CurrentResources }
impl DiscoveryScope {
    fn resource(self)->bool{self!=Self::Conventional}
    fn storage(self)->&'static str{match self{
        Self::Conventional=>"conventional",Self::Spatial=>"spatial",Self::CurrentResources=>"current_resources",
    }}
    fn from_storage(value:&str)->Self{match value{
        "spatial"=>Self::Spatial,"current_resources"=>Self::CurrentResources,_=>Self::Conventional,
    }}
    fn label(self)->String{match self{
        Self::Conventional=>maker_text("maker.discovery.connections_conventional","Conventional"),
        Self::Spatial=>maker_text("maker.resource.discovery_scope","Explore Render Buffer 2D"),
        Self::CurrentResources=>maker_text("maker.discovery.connections_current_resources","All current-frame resources"),
    }}
}
impl From<bool> for DiscoveryScope {
    fn from(resource:bool)->Self{if resource{Self::Spatial}else{Self::Conventional}}
}
// Lifetime display totals belong to Maker, not to the current inventory,
// tab, search, or inventory-specific DFS checkpoint. Explicit zero entries
// are retained so an old checkpoint cannot resurrect a reset counter.
type DiscoveryTotalKey=(DiscoveryScope,usize,usize);
#[derive(serde::Serialize,serde::Deserialize)]
struct DiscoveryTotalsRecord {
    scope:DiscoveryScope,
    min_wires:usize,
    max_wires:usize,
    examined:u64,
}
#[derive(serde::Serialize,serde::Deserialize)]
struct DiscoveryTotalsFile { version:u32, totals:Vec<DiscoveryTotalsRecord> }

#[derive(Default)]
struct DiscoveryTotals {
    counts:BTreeMap<DiscoveryTotalKey,u64>,
    path:Option<std::path::PathBuf>,
    dirty:bool,
    load_error:Option<String>,
    save_error:Option<String>,
}
impl DiscoveryTotals {
    fn load()->Self{
        match maker_state_path(){
            Some(path)=>Self::open_at(path.with_file_name("discovery_totals.json")),
            None=>{
                let mut totals=Self::default();
                totals.load_error=Some("HOME is not set; discovery_totals.json unavailable".into());
                totals
            },
        }
    }
    fn open_at(path:std::path::PathBuf)->Self{
        let mut totals=Self::default();
        totals.path=Some(path.clone());
        match std::fs::read(&path){
            Ok(bytes)=>{
                let restored=(||->Result<BTreeMap<DiscoveryTotalKey,u64>,String>{
                    let file:DiscoveryTotalsFile=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
                    if file.version!=1{return Err("Unsupported discovery totals version".into())}
                    let mut counts=BTreeMap::new();
                    for record in file.totals{
                        let (min,max)=(record.min_wires,record.max_wires);
                        if !(2..=25).contains(&min) || !(3..=25).contains(&max) || min>max{
                            return Err("Invalid discovery totals wire range".into())
                        }
                        if counts.insert((record.scope,min,max),record.examined).is_some(){
                            return Err("Duplicate discovery totals entry".into())
                        }
                    }
                    Ok(counts)
                })();
                match restored {
                    Ok(counts)=>totals.counts=counts,
                    Err(error)=>totals.load_error=Some(format!("{}: {error}; preserving existing file",path.display())),
                }
            },
            Err(error) if error.kind()==std::io::ErrorKind::NotFound=>{
                // Import every recoverable range, even if it has not yet been
                // selected in this session. Old randomized-only and discarded
                // inventory totals that were never written cannot be recovered.
                if let Some(dir)=path.parent(){
                    totals.counts.extend(maker_discovery::ProductionEnumeration::recover_examined_totals(dir));
                }
                totals.dirty=!totals.counts.is_empty();
                totals.flush_progress();
            },
            Err(error)=>totals.load_error=Some(format!("{}: {error}; preserving existing file",path.display())),
        }
        if let Some(error)=totals.load_error.as_ref(){
            crate::maker::operational_log(format_args!("[MAKER DISCOVERY TOTALS] {error}"));
        }
        totals
    }
    fn observe(&mut self,key:DiscoveryTotalKey,checkpoint_start:u64,delta:u64){
        let before=self.counts.get(&key).copied();
        let after=before.unwrap_or(checkpoint_start).saturating_add(delta);
        if before!=Some(after){
            self.counts.insert(key,after);
            self.dirty=true;
            // One compact atomic replacement per changed CPU discovery slice.
            // As with the existing canonical checkpoints, avoid a synchronous
            // disk barrier on each UI frame; flush durably on reset/shutdown.
            self.flush_progress();
        }
    }
    fn total(&self,key:DiscoveryTotalKey)->u64{self.counts.get(&key).copied().unwrap_or(0)}
    fn error(&self)->Option<&str>{self.load_error.as_deref().or(self.save_error.as_deref())}
    fn flush_progress(&mut self){
        if self.path.is_none() || self.load_error.is_some(){return}
        if let Err(error)=self.flush(false){
            if self.save_error.as_deref()!=Some(error.as_str()){
                crate::maker::operational_log(format_args!("[MAKER DISCOVERY TOTALS] {error}"));
            }
            self.save_error=Some(error);
        }
    }
    fn flush(&mut self,durable:bool)->Result<(),String>{
        if let Some(error)=self.load_error.as_ref(){return Err(error.clone())}
        let Some(path)=self.path.as_ref() else{return Ok(())}; // isolated in-memory tests
        let parent=path.parent().ok_or("Invalid discovery totals path")?;
        if self.dirty {
            let file=DiscoveryTotalsFile{version:1,totals:self.counts.iter().map(|(&(scope,min_wires,max_wires),&examined)|
                DiscoveryTotalsRecord{scope,min_wires,max_wires,examined}).collect()};
            let bytes=serde_json::to_vec(&file).map_err(|e|e.to_string())?;
            std::fs::create_dir_all(parent).map_err(|e|format!("{}: {e}",path.display()))?;
            use std::io::Write;
            let mut temporary=None;
            for attempt in 0..16u32{
                let candidate=parent.join(format!(".discovery_totals.tmp-{}-{attempt}",std::process::id()));
                match std::fs::OpenOptions::new().write(true).create_new(true).open(&candidate){
                    Ok(file)=>{temporary=Some((candidate,file));break},
                    Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
                    Err(e)=>return Err(format!("{}: {e}",path.display())),
                }
            }
            let (temp_path,mut file)=temporary.ok_or("Unable to allocate discovery totals temporary file")?;
            let result=(||->std::io::Result<()>{
                file.write_all(&bytes)?;
                if durable{file.sync_all()?;}
                drop(file);
                std::fs::rename(&temp_path,path)?;
                Ok(())
            })();
            if let Err(error)=result{
                let _=std::fs::remove_file(&temp_path);
                return Err(format!("{}: {error}",path.display()))
            }
            self.dirty=false;
        }
        if durable && path.exists(){
            std::fs::File::open(path).and_then(|file|file.sync_all()).map_err(|e|format!("{}: {e}",path.display()))?;
            std::fs::File::open(parent).and_then(|dir|dir.sync_all()).map_err(|e|format!("{}: {e}",parent.display()))?;
        }
        self.save_error=None;
        Ok(())
    }
    fn reset_with_checkpoint(&mut self,key:DiscoveryTotalKey,
        reset_checkpoint:impl FnOnce()->Result<(),String>)->Result<(),String>{
        self.flush(true)?;
        reset_checkpoint()?;
        self.reset(key)
    }
    fn reset(&mut self,key:DiscoveryTotalKey)->Result<(),String>{
        // Do not allow a failed save to appear as a successful reset.
        // With an existing malformed totals file, refuse destructive writes.
        self.flush(true)?;
        let before=self.counts.insert(key,0);
        self.dirty=true;
        if let Err(error)=self.flush(true){
            if let Some(before)=before{self.counts.insert(key,before);}else{self.counts.remove(&key);}
            self.dirty=true;
            self.save_error=Some(error.clone());
            return Err(error)
        }
        Ok(())
    }
    fn finish(&mut self){
        if self.path.is_none() || self.load_error.is_some(){return}
        if let Err(error)=self.flush(true){
            crate::maker::operational_log(format_args!("[MAKER DISCOVERY TOTALS] shutdown flush failed: {error}"));
        }
    }
}
impl Drop for DiscoveryTotals {
    fn drop(&mut self){self.finish();}
}
struct ConnectionFeasibility {
    resource_scope:bool,
    expanded_scope:bool,
    exclusions:HashMap<(NodeId,usize),Vec<usize>>,
    current_resource_inputs:std::collections::HashSet<(NodeId,usize)>,
    node_ids:Vec<NodeId>,
    inputs:Vec<IndexedPort>,
    edges:Vec<IndexedEdge>,
    incoming:Vec<Vec<usize>>,
    node_inputs:Vec<Vec<usize>>,
    potential:Vec<bool>,
    raw_pairs:usize,
    typed_pairs:usize,
    feasible_pairs:usize,
    reachable_nodes:usize,
    excluded_nodes:usize,
}
impl ConnectionFeasibility {
    fn build(graph:&Graph,output:NodeId,seed:u64)->Self {
        let node_ids:Vec<_>=graph.nodes.iter().map(|n|n.id).collect();
        let mut inputs=Vec::new();let mut outputs=Vec::new();
        let mut node_inputs=vec![Vec::new();node_ids.len()];
        let mut by_type=HashMap::<String,Vec<usize>>::new();
        let mut output_counts=vec![0usize;node_ids.len()];
        for (i,node) in graph.nodes.iter().enumerate(){
            for port in 0..node.legacy_input_count(){
                if let Some(descriptor)=node.input_port(port){
                    node_inputs[i].push(inputs.len());inputs.push(IndexedPort{node:i,port,descriptor});
                }
            }
            if node.definition().terminal {continue}
            for port in 0..node.legacy_output_count(){
                if crate::maker_compiler::resources::port_at(node.definition(),crate::maker_compiler::resources::Direction::Output,port).is_some(){continue}
                if let Some(descriptor)=node.output_port(port){
                    by_type.entry(descriptor.ty.clone()).or_default().push(outputs.len());
                    outputs.push(IndexedPort{node:i,port,descriptor});output_counts[i]+=1;
                }
            }
        }
        let mut raw_pairs=0usize;let mut typed_pairs=0usize;
        let mut possible=vec![Vec::<usize>::new();inputs.len()];
        for (i,input) in inputs.iter().enumerate(){
            raw_pairs+=outputs.len()-output_counts[input.node];
            if let Some(sources)=by_type.get(&input.descriptor.ty){
                for &s in sources {
                    let source=&outputs[s];if source.node==input.node{continue}
                    typed_pairs+=1;
                    let a=&graph.nodes[source.node];let b=&graph.nodes[input.node];
                    if a.unresolved()||b.unresolved(){continue}
                    if a.module_id=="screenshaver.test.universal_test" && source.descriptor.id=="preview_color" && !b.definition().terminal {continue}
                    possible[i].push(s);
                }
            }
        }
        let mut potential=vec![false;node_ids.len()];let mut pending=Vec::new();
        if let Some(i)=node_ids.iter().position(|&id|id==output){potential[i]=true;pending.push(i);}
        while let Some(i)=pending.pop(){
            for &p in &node_inputs[i]{for &s in &possible[p]{
                let n=outputs[s].node;if !potential[n]{potential[n]=true;pending.push(n);}
            }}
        }
        let mut edges=Vec::new();let mut incoming=vec![Vec::new();inputs.len()];
        for (i,input) in inputs.iter().enumerate(){
            if !potential[input.node]{continue}
            for &s in &possible[i]{
                let source=&outputs[s];
                let key=(node_ids[source.node],source.port,node_ids[input.node],input.port);
                let id=edges.len();edges.push(IndexedEdge{key,rank:maker_discovery::edge_rank(key,seed)});
                incoming[i].push(id);
            }
            incoming[i].sort_unstable_by_key(|&id|(edges[id].rank,edges[id].key));
        }
        let reachable_nodes=potential.iter().filter(|&&v|v).count();let feasible_pairs=edges.len();
        Self{resource_scope:false,expanded_scope:false,exclusions:HashMap::new(),current_resource_inputs:Default::default(),node_ids,inputs,edges,incoming,node_inputs,potential,raw_pairs,typed_pairs,feasible_pairs,reachable_nodes,excluded_nodes:graph.nodes.len()-reachable_nodes}
    }
    fn reachable_input_count(&self)->usize {self.inputs.iter().filter(|p|self.potential[p.node]).count()}
}
#[derive(Clone)]
struct CompactCandidate {
    connections: Vec<crate::maker_graph::Connection>,
    revision: u64,
    callable: bool,
}
impl CompactCandidate {
    fn from_edges(edges:Vec<(NodeId,usize,NodeId,usize)>,base:&Graph,callable_ports:&std::collections::HashSet<(NodeId,usize)>)->Self {
        let callable=edges.iter().any(|&(from,port,_,_)|callable_ports.contains(&(from,port)));
        let revision=base.revision.wrapping_add(edges.len() as u64);
        let connections=edges.into_iter().map(|(from,from_port,to,to_port)|crate::maker_graph::Connection{from,from_port,to,to_port}).collect();
        Self{connections,revision,callable}
    }
    fn load_into(&self,graph:&mut Graph){
        graph.connections.clone_from(&self.connections);graph.revision=self.revision;
    }
    fn materialize(&self,base:&Graph)->Graph {
        let mut graph=base.clone();self.load_into(&mut graph);graph
    }
    fn key(&self)->Vec<(NodeId,usize,NodeId,usize)> {
        let mut key:Vec<_>=self.connections.iter().map(|c|(c.from,c.from_port,c.to,c.to_port)).collect();
        key.sort_unstable();key
    }
}
// Discovery quality only: preserve explicit user-authored connections and
// canonical enumeration/checkpoint compatibility. Reject known mask-as-distance
// misuse and redundant material wires when the compiler would elide them.
fn discovery_output_conflict(base:&Graph,candidate:&CompactCandidate)->bool {
    for c in candidate.connections.iter().filter(|c|c.to_port==0) {
        let Some(target)=base.node(c.to) else{continue};
        if matches!(target.module_id.as_str(),
            "screenshaver.volumetrics.volumetric_local_light_integrator_3d"|
            "screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d")
            && base.node(c.from).is_some_and(|n|n.module_id=="screenshaver.geometry.bilinear_surface_intersection"
                && n.resolved_definition().and_then(|m|m.outputs.get(c.from_port)).is_some_and(|p|p.id=="hit")){
            return true
        }
        if matches!(target.module_id.as_str(),
            crate::maker_compiler::MULTI_SURFACE_ID|"screenshaver.fields.sdf_raymarch")
            && base.node(c.from).and_then(|n|n.resolved_definition())
                .and_then(|m|m.outputs.get(c.from_port)).is_some_and(|p|p.semantic_role=="mask"){
            return true
        }
    }
    // Don't materialize the usual candidate. Check for the specific
    // potentially dead input before using the compiler's audited projection.
    if candidate.connections.iter().any(|c|crate::maker_compiler::multi_surface_dead_input(base,c)){
        let graph=candidate.materialize(base);
        if matches!(crate::maker_compiler::output_aware_graph(&graph),std::borrow::Cow::Owned(_)){
            return true
        }
    }
    false
}

struct ConnectionSearch {
    resource_scope:bool,
    scope:DiscoveryScope,
    resource_complete:usize,
    resource_yields:usize,
    resource_diversity:ResourceDiversityHistory,
    resource_raw_reservoir:ResourceReservoir,
    resource_callable_reservoir:ResourceReservoir,
    enumeration_exhausted:bool,
    base:Option<Graph>,
    canonical:Option<maker_discovery::ProductionEnumeration>,
    callable_ports:std::collections::HashSet<(NodeId,usize)>,
    constant_normal_candidates:usize,
    callable_time_hints:usize,
    enumeration_start:u64,
    batch_number:u64,
    yield_guard:DiscoveryYieldGuard,
    max_enumerations:usize,
    min_wire_connections:usize,
    max_wire_connections:usize,
    discovery_error:Option<String>,
    seen:std::collections::HashSet<Vec<(NodeId,usize,NodeId,usize)>>,
    raw:Vec<CompactCandidate>,
    callable_raw:Vec<CompactCandidate>,
    callable_seen:u64,
    callable_qualified:usize,
    callable_admissible:usize,
    qualified:Vec<CompactCandidate>,
    scores:Vec<(u32,u64,usize)>,
    raw_seen:u64,
    selected_jobs:Vec<CandidateJob>,
    gpu_started:bool,
    output:NodeId,
    examined:usize,
    generated:usize,
    incomplete:usize,
    duplicates:usize,
    stage:DiscoveryStage,
    cursor:usize,
    workers:usize,
    started:Instant,
    cpu_started:f64,
    reports:Vec<String>,
    peak_rss_kib:usize,
    deferred_complexity:usize,
    min_runtime_cost:u64,
    max_runtime_cost:u64,
    min_source_cost:u64,
    max_source_cost:u64,
}
impl ConnectionSearch {
    fn new(graph:&Graph,max_enumerations:usize,min_wire_connections:usize,max_wire_connections:usize,batch_number:u64,scope:impl Into<DiscoveryScope>)->Option<Self>{
        let scope=scope.into();let resource_scope=scope.resource();
        let output=graph.nodes.iter().find(|n|n.definition().terminal)?.id;
        let mut base=graph.clone();
        let test_ids:std::collections::HashSet<NodeId>=base.nodes.iter()
            .filter(|n|n.definition().category.eq_ignore_ascii_case("Test")||(scope!=DiscoveryScope::CurrentResources && n.module_id==crate::maker_compiler::meshes::RASTER))
            .map(|n|n.id).collect();
        base.nodes.retain(|n|!test_ids.contains(&n.id));
        base.connections.retain(|c|!test_ids.contains(&c.from)&&!test_ids.contains(&c.to));
        base.connections.clear();base.revision=graph.revision.wrapping_add(1);
        let callable_ports=base.nodes.iter().flat_map(|n|(0..n.output_count()).filter_map(move |p|n.output_port(p).filter(|port|port.ty=="field2d" || port.ty=="field3d").map(|_|(n.id,p)))).collect();
        Some(Self{resource_scope,scope,resource_complete:0,resource_yields:0,resource_diversity:Default::default(),resource_raw_reservoir:Default::default(),resource_callable_reservoir:Default::default(),enumeration_exhausted:false,base:Some(base),canonical:None,callable_ports,constant_normal_candidates:0,callable_time_hints:0,enumeration_start:0,batch_number,yield_guard:DiscoveryYieldGuard::default(),max_enumerations,min_wire_connections,max_wire_connections,discovery_error:None,seen:Default::default(),raw:Vec::new(),callable_raw:Vec::new(),callable_seen:0,callable_qualified:0,callable_admissible:0,qualified:Vec::new(),scores:Vec::new(),raw_seen:0,selected_jobs:Vec::new(),gpu_started:false,output,
            examined:0,generated:0,incomplete:0,duplicates:0,stage:DiscoveryStage::Feasibility,
            cursor:0,workers:discovery_threads(),started:Instant::now(),cpu_started:discovery_cpu_seconds(),
            reports:Vec::new(),peak_rss_kib:discovery_rss_kib(),deferred_complexity:0,min_runtime_cost:u64::MAX,max_runtime_cost:0,min_source_cost:u64::MAX,max_source_cost:0})
    }
    fn finished(&self)->bool{self.stage==DiscoveryStage::Ready}
    fn transition(&mut self,next:DiscoveryStage,input:usize,output:usize){
        self.peak_rss_kib=self.peak_rss_kib.max(discovery_rss_kib());
        let wall=self.started.elapsed().as_secs_f64();
        let cpu=(discovery_cpu_seconds()-self.cpu_started).max(0.0);
        let line=format!("{}: input={} output={} wall={:.3}s cpu={:.3}s peak_observed_rss={} KiB workers={}",
            self.stage.name(),input,output,wall,cpu,self.peak_rss_kib,self.workers);
        crate::maker::operational_log(format_args!("[MAKER DISCOVERY STAGE] {line}"));
        self.reports.push(maker_text("maker.audit.stage_report", "{0}: input={1} output={2} wall={3}s cpu={4}s peak_observed_rss={5} KiB workers={6}").replace("{0}", &self.stage.display_name()).replace("{1}", &input.to_string()).replace("{2}", &output.to_string()).replace("{3}", &format!("{wall:.3}")).replace("{4}", &format!("{cpu:.3}")).replace("{5}", &self.peak_rss_kib.to_string()).replace("{6}", &self.workers.to_string()));
        self.stage=next;self.cursor=0;self.started=Instant::now();
        self.cpu_started=discovery_cpu_seconds();self.peak_rss_kib=discovery_rss_kib();
    }
    fn advance(&mut self,source_revision:u64,_jobs:&mut Vec<CandidateJob>){
        match self.stage {
            DiscoveryStage::Feasibility=>{
                let Some(base)=self.base.clone() else {return};
                let index_started=Instant::now();
                let index=match self.scope {
                    DiscoveryScope::Conventional=>ConnectionFeasibility::build(&base,self.output,maker_discovery::seed()),
                    DiscoveryScope::Spatial=>maker_resource_discovery::build(&base,self.output,maker_discovery::seed()),
                    DiscoveryScope::CurrentResources=>maker_expanded_discovery::build(&base,self.output,maker_discovery::seed()),
                };
                crate::maker::operational_log(format_args!("[MAKER ICE PRODUCTION] index_build_ms={:.2}",index_started.elapsed().as_secs_f64()*1000.0));
                crate::maker::operational_log(format_args!("[MAKER FEASIBILITY] raw_pairs={} type_compatible={} feasible={} reachable_nodes={} excluded_nodes={}",
                    index.raw_pairs,index.typed_pairs,index.feasible_pairs,index.reachable_nodes,index.excluded_nodes));
                let input=index.raw_pairs;let output=index.feasible_pairs;
                match maker_discovery::ProductionEnumeration::open(base,self.min_wire_connections,self.max_wire_connections,index) {
                    Ok((canonical,resumed))=>{
                        self.enumeration_start=canonical.examined();
                        crate::maker::operational_log(format_args!("[MAKER DISCOVERY] canonical enumeration {} from state={} digest={:016x}",
                            if !self.resource_scope && maker_discovery::randomized_mode(){"randomized"}else if resumed {"resumed"} else {"started"},self.enumeration_start,canonical.digest()));
                        self.canonical=Some(canonical);
                        self.transition(DiscoveryStage::Enumerate,input,output);
                    }
                    Err(error)=>{
                        self.discovery_error=Some(maker_text("maker.audit.enum_start_failed", "Unable to start canonical enumeration: {0}. Use Reset Enumeration to discard an incompatible checkpoint.").replace("{0}", &error.to_string()));
                        self.transition(DiscoveryStage::Ready,input,0);
                    }
                }
            }
            DiscoveryStage::Enumerate=>{
                let deadline=Instant::now()+std::time::Duration::from_millis(8);
                let mut batch=0usize;
                let mut exhausted=false;
                // Bound sparse searches even if no horizon states are emitted.
                let yield_limit=(self.max_enumerations/8).max(64);
                while self.examined<self.max_enumerations
                    && (!self.resource_scope || self.resource_yields<yield_limit)
                    && batch<128 && Instant::now()<deadline {
                    let previous_valid=if self.resource_scope {self.canonical.as_ref().map_or(0,|e|e.valid())}else{0};
                    let next=match self.canonical.as_mut() {
                        Some(enumerator)=>enumerator.next_edges(),
                        None=>Err(maker_text("maker.audit.enum_missing", "Canonical enumerator is missing")),
                    };
                    let edges=match next {
                        Ok(maker_discovery::EnumerationStep::Graph(edges))=>edges,
                        Ok(maker_discovery::EnumerationStep::Exhausted)=>{exhausted=true;break},
                        Ok(maker_discovery::EnumerationStep::Yield)=>{self.resource_yields+=1;batch+=1;continue},
                        Err(error)=>{
                            self.discovery_error=Some(maker_text("maker.audit.enum_stopped", "Canonical enumeration stopped: {0}").replace("{0}", &error.to_string()));
                            exhausted=true;break;
                        }
                    };
                    batch+=1;
                    self.examined+=1;
                    // Preserve Stage 2's structural validation boundary.
                    let eligible=if self.resource_scope {
                        self.canonical.as_ref().is_some_and(|e|e.valid()>previous_valid)
                    }else{edges.iter().any(|e|e.2==self.output && e.3==0)};
                    if self.resource_scope && eligible {self.resource_complete+=1;}
                    if (self.min_wire_connections..=self.max_wire_connections).contains(&edges.len()) && eligible {
                        let base=self.base.as_ref().expect("Discovery base retained");
                        let graph=CompactCandidate::from_edges(edges,base,&self.callable_ports);
                        if discovery_output_conflict(base,&graph){continue;}
                        self.raw_seen+=1;
                        let resource_profile=if self.resource_scope{Some(resource_effect_profile(base,&graph.connections))}else{None};
                        // Do not let a source that already filled its gallery
                        // allowance occupy raw/callable slots or CPU admission
                        // work. Enumeration itself still visits/checkpoints it.
                        if resource_profile.as_ref().is_some_and(|p|
                            saturated_resource_effect(&p.effects,&self.resource_diversity.retained_effects,
                                resource_effect_limit(self.resource_diversity.retained_count)).is_some()){
                            continue;
                        }
                        let resource_primary=resource_profile.as_ref().map(ResourceEffectProfile::reservoir_key);
                        if graph.callable {
                            self.callable_seen+=1;
                            // Dedicated reservoir prevents noncallable graphs from evicting every callable.
                            const CALLABLE_RESERVOIR:usize=2_000;
                            if let Some(primary)=resource_primary{
                                self.resource_callable_reservoir.offer(primary,graph.clone(),&mut self.callable_raw,CALLABLE_RESERVOIR);
                            }else if let Some(slot)=reservoir_slot(self.callable_seen,CALLABLE_RESERVOIR) {
                                if slot==self.callable_raw.len(){self.callable_raw.push(graph.clone());}
                                else {self.callable_raw[slot]=graph.clone();}
                            }
                        }
                        if let Some(primary)=resource_primary{
                            self.resource_raw_reservoir.offer(primary,graph,&mut self.raw,MAX_RESOURCE_RAW_GRAPHS);
                        }else if let Some(slot)=reservoir_slot(self.raw_seen,MAX_RAW_GRAPHS){
                            if slot==self.raw.len(){self.raw.push(graph)}
                            else {self.raw[slot]=graph}
                        }
                    }
                }
                if let Some(enumerator)=self.canonical.as_ref(){
                    self.duplicates=0;
                    if let Err(error)=enumerator.save(){
                        self.discovery_error=Some(maker_text("maker.audit.checkpoint_write", "Cannot persist discovery checkpoint: {0}").replace("{0}", &error.to_string()));
                        exhausted=true;
                    }
                }
                self.enumeration_exhausted=exhausted;
                if exhausted || self.examined>=self.max_enumerations || (self.resource_scope&&self.resource_yields>=yield_limit) {
                    // Merge callable snapshots before validation, deduplicating in the normal stage.
                    let callable_stored=self.callable_raw.len();
                    self.raw.append(&mut self.callable_raw);
                    crate::maker::operational_log(format_args!("[MAKER CALLABLE ENUMERATION] emitted={} output_connected={} callable_seen={} callable_stored={}",
                        self.examined,self.raw_seen,self.callable_seen,callable_stored));
                    if self.resource_scope {
                        crate::maker::operational_log(format_args!("[MAKER RESOURCE ENUMERATION] states={} complete={} incomplete_or_equivalent={} stored={}",self.examined,self.resource_complete,self.examined.saturating_sub(self.resource_complete),self.raw.len()));
                    }
                    if let Some(stats)=self.canonical.as_ref().and_then(|e|e.random_stats()){crate::maker::operational_log(format_args!("[MAKER RCD RESULT] {stats}"));}
                    let input=self.examined;let output=self.raw.len();
                    // Resource batches share the same immutable inventory;
                    // retain the already indexed, checkpointed lane schedule
                    // for automatic continuation instead of rebuilding it.
                    if !self.resource_scope{self.canonical=None;}
                    self.transition(DiscoveryStage::Validate,input,output);
                }
            }
            DiscoveryStage::Validate=>{
                let end=(self.cursor+CPU_STAGE_BATCH).min(self.raw.len());
                let base=self.base.as_ref().expect("Discovery base retained");
                let checks=parallel_candidate_map(&self.raw[self.cursor..end],self.workers,base,|g|graph_preflight(g).is_ok());
                // Compact in place only at the end of the stage; preserve deterministic order.
                for (i,valid) in checks.into_iter().enumerate(){if !valid{self.incomplete+=1;}else{
                    if self.raw[self.cursor+i].callable {self.callable_qualified+=1;}
                    self.qualified.push(self.raw[self.cursor+i].clone());
                }}
                self.cursor=end;
                if end==self.raw.len(){let input=self.raw.len();let output=self.qualified.len();
                    self.raw.clear();self.transition(DiscoveryStage::Deduplicate,input,output);}
            }
            DiscoveryStage::Deduplicate=>{
                let end=(self.cursor+CPU_STAGE_BATCH).min(self.qualified.len());
                let keys=parallel_map(&self.qualified[self.cursor..end],self.workers,CompactCandidate::key);
                for (i,key) in keys.into_iter().enumerate(){
                    if self.seen.insert(key){self.raw.push(self.qualified[self.cursor+i].clone());}
                    else{self.duplicates+=1;}
                }
                self.cursor=end;
                if end==self.qualified.len(){let input=self.qualified.len();let output=self.raw.len();
                    self.qualified.clear();self.seen.clear();self.transition(DiscoveryStage::Qualify,input,output);}
            }
            DiscoveryStage::Qualify=>{
                let end=(self.cursor+CPU_STAGE_BATCH).min(self.raw.len());
                let base=self.base.as_ref().expect("Discovery base retained");
                let scores=parallel_candidate_map(&self.raw[self.cursor..end],self.workers,base,|graph| {
                    (graph_discovery_penalty(graph),discovery_priority(graph),graph_source_cost(graph),graph_compile_cost(graph),candidate_admission(graph).is_ok(),callable_sampling_penalty(graph)>0,graph_has_callable_edge(graph) && graph_time_dependency_hint(graph))
                });
                for (i,(semantic_penalty,score,source_cost,runtime_cost,admitted,constant_normal,time_hint)) in scores.into_iter().enumerate(){
                    self.min_source_cost=self.min_source_cost.min(source_cost);
                    self.max_source_cost=self.max_source_cost.max(source_cost);
                    self.min_runtime_cost=self.min_runtime_cost.min(runtime_cost);
                    self.max_runtime_cost=self.max_runtime_cost.max(runtime_cost);
                    if admitted {
                        self.constant_normal_candidates+=constant_normal as usize;
                        self.callable_time_hints+=time_hint as usize;
                        if self.raw[self.cursor+i].callable {self.callable_admissible+=1;}
                        self.scores.push((semantic_penalty,score,self.cursor+i));
                    } else {self.deferred_complexity+=1;}
                }
                self.cursor=end;
                if end==self.raw.len(){
                    crate::maker::operational_log(format_args!("[MAKER DISCOVERY COMPLEXITY] qualified={} deferred={} max_source_cost={} max_runtime_work={} source_range={}..{} runtime_range={}..{}",
                        self.scores.len(),self.deferred_complexity,MAX_COMPILE_COST,MAX_ESTIMATED_RUNTIME_WORK,
                        if self.min_source_cost==u64::MAX {0}else{self.min_source_cost},self.max_source_cost,
                        if self.min_runtime_cost==u64::MAX {0}else{self.min_runtime_cost},self.max_runtime_cost));
                    crate::maker::operational_log(format_args!("[MAKER CALLABLE QUALITY] admissible_constant_normal={} admissible_time_hint={} (time hint is not measured motion)",
                        self.constant_normal_candidates,self.callable_time_hints));
                    // Preserve the semantic score and hash ordering as a deterministic
                    // shortlist, then select distinct graph structures for GPU work.
                    self.scores.sort_unstable_by(|a,b|a.0.cmp(&b.0).then_with(||a.1.cmp(&b.1)).then_with(||a.2.cmp(&b.2)));
                    // Preserve the original GPU budget. Reserve up to eight slots for callable
                    // graphs, selected from their own semantic-ranked pool rather than the global top 1024.
                    let callable_ranked:Vec<_>=self.scores.iter().copied()
                        .filter(|(_,_,i)|self.raw[*i].callable).collect();
                    let chosen=if self.resource_scope{
                        select_resource_gpu_indices(base,&self.raw,&self.scores,MAX_CONNECTION_GPU_JOBS,&mut self.resource_diversity)
                    }else{
                    let mut chosen=Vec::new();
                    for i in select_diverse_gpu_indices(&self.raw,&callable_ranked,8){
                        if !chosen.contains(&i)&&chosen.len()<MAX_CONNECTION_GPU_JOBS{chosen.push(i);}
                    }
                    let regular=select_diverse_gpu_indices(&self.raw,&self.scores,MAX_CONNECTION_GPU_JOBS);
                    for index in regular {
                        if chosen.len()>=MAX_CONNECTION_GPU_JOBS {break;}
                        if !chosen.contains(&index) {chosen.push(index);}
                    }
                    chosen
                    };
                    let callable_selected=chosen.iter().filter(|&&i|self.raw[i].callable).count();
                    crate::maker::operational_log(format_args!("[MAKER CALLABLE PIPELINE] enumerated={} preflight_passed={} admission_passed={} gpu_selected={}",
                        self.callable_seen,self.callable_qualified,self.callable_admissible,callable_selected));
                    let selected=chosen.len();
                    if self.resource_scope{
                        let compositions:Vec<_>=chosen.iter().map(|&i|resource_composition(base,&self.raw[i])).collect();
                        let roots:std::collections::HashSet<_>=compositions.iter().map(|c|&c.0).collect();
                        let distinct:std::collections::HashSet<_>=compositions.iter().collect();
                        crate::maker::operational_log(format_args!("[MAKER RESOURCE DIVERSITY] selected={selected} distinct_roots={} distinct_compositions={} bounded_yields={} exhausted={}",roots.len(),distinct.len(),self.resource_yields,self.enumeration_exhausted));
                    }
                    let mut counts=std::collections::BTreeMap::<usize,usize>::new();
                    let mut overlap_sum=0usize;
                    let selected_keys:Vec<_>=chosen.iter().map(|&i|self.raw[i].key()).collect();
                    for (position,&index) in chosen.iter().enumerate(){
                        *counts.entry(self.raw[index].connections.len()).or_default()+=1;
                        if position>0 {overlap_sum+=selected_keys[..position].iter()
                            .map(|key|shared_connection_count(key,&selected_keys[position])).max().unwrap_or(0);}
                    }
                    crate::maker::operational_log(format_args!("[MAKER DISCOVERY SAMPLE] output_connected={} reservoir={} admissible={} gpu_selected={} selected_wire_counts={:?} max_prior_overlap_mean={:.2}",
                        self.raw_seen,self.raw.len(),self.scores.len(),selected,counts,
                        overlap_sum as f32/(selected.saturating_sub(1).max(1) as f32)));
                    // Reverse push order because next_candidate_job() pops from the end.
                    for &index in chosen.iter().rev(){
                        let graph=self.raw[index].materialize(base);
                        let name=maker_text("maker.audit.wire_count_title", "Connections: {0} wires").replace("{0}", &graph.connections.len().to_string());
                        self.selected_jobs.push(CandidateJob{graph,name,
                            source_revision,connection_candidate:true});
                    }
                    self.generated=selected;
                    let input=self.raw.len();self.raw.clear();self.qualified.clear();self.scores.clear();
                    self.transition(DiscoveryStage::Ready,input,selected);
                }
            }
            DiscoveryStage::Ready=>{}
        }
    }
}


fn apply_connection_candidate(graph:&mut Graph,candidate:&Candidate,base:&Graph)->Result<(),String>{
    if graph.nodes.len()!=base.nodes.len() {return Err(maker_text("maker.audit.modules_changed", "Modules changed; rediscover connections"))}
    for node in &graph.nodes {
        if base.node(node.id).is_none_or(|original|original.module_id!=node.module_id){
            return Err(maker_text("maker.audit.modules_changed", "Modules changed; rediscover connections"))
        }
    }
    let mut proposed=graph.clone();
    proposed.connections.clear();
    for c in &candidate.connections {proposed.connect(c.from,c.from_port,c.to,c.to_port)?;}
    proposed.validate()?;
    proposed.revision=graph.revision.wrapping_add(1);
    *graph=proposed;
    Ok(())
}

fn apply_candidate(graph:&mut Graph,candidate:&Candidate)->Result<(),String>{
    if graph.nodes.len()!=candidate.parameters.len(){return Err(maker_text("maker.audit.candidate_graph", "Candidate graph no longer matches project"))}
    if graph.connections!=candidate.connections{return Err(maker_text("maker.audit.connections_changed", "Project connections changed; regenerate candidates"))}
    for node in &graph.nodes {
        if !candidate.parameters.contains_key(&node.id) || candidate.modules.get(&node.id)!=Some(&node.module_id){return Err(maker_text("maker.audit.project_modules_changed", "Project modules changed; regenerate candidates"))}
    }
    for node in &mut graph.nodes {
        let mut next=candidate.parameters[&node.id].clone();
        // Candidate snapshots must not change animation speed, even if the
        // user adjusted it after candidate discovery.
        for (key,value) in &node.parameters {
            if is_speed_parameter(key) {next.insert(key.clone(),value.clone());}
        }
        node.parameters=next;
    }
    graph.revision+=1;
    Ok(())
}
// Maker projects are JSON documents with the .smprj extension.
fn maker_projects_dir()->Result<std::path::PathBuf,String>{
    let home=std::env::var_os("HOME").ok_or("HOME is not set")?;
    Ok(std::path::PathBuf::from(home).join(".config/screenshaver/maker/projects"))
}
// An explicit filesystem path is used for both load and save. The project
// directory is a starting location, not a restriction on where files may live.
fn maker_project_path(path:&std::path::Path)->Result<std::path::PathBuf,String>{
    let name=path.file_name().and_then(|n|n.to_str()).ok_or("Enter a project filename")?;
    if name.is_empty() || name=="." || name==".." || name.chars().any(|c|c.is_control()) {
        return Err(maker_text("maker.audit.invalid_project_filename", "Invalid project filename"));
    }
    let mut result=path.to_path_buf();
    if result.extension().is_none(){result.set_extension("smprj");}
    if result.extension().and_then(|s|s.to_str())!=Some("smprj") {
        return Err(maker_text("maker.audit.project_extension", "Maker projects must use the .smprj extension"));
    }
    Ok(result)
}

#[derive(Clone)]
struct MakerProjectBrowser {
    save:bool,
    directory:std::path::PathBuf,
    filename:String,
    overwrite:Option<std::path::PathBuf>,
    error:Option<String>,
}
impl MakerProjectBrowser {
    fn open(save:bool,current:Option<&std::path::Path>,name:&str)->Self{
        let directory=maker_projects_dir().ok()
            .unwrap_or_else(||std::path::PathBuf::from("."));
        if save {let _=std::fs::create_dir_all(&directory);}
        let filename=current.and_then(|p|p.file_name()).and_then(|n|n.to_str())
            .map(str::to_owned).unwrap_or_else(||format!("{}.smprj",name.trim_end_matches(".smprj")));
        Self{save,directory,filename,overwrite:None,error:None}
    }
    fn change_directory(&mut self,path:std::path::PathBuf){
        match std::fs::canonicalize(&path){
            Ok(p) if p.is_dir()=>{self.directory=p;self.overwrite=None;self.error=None;},
            Ok(_)=>self.error=Some(maker_text("maker.audit.not_directory", "Not a directory")),
            Err(e)=>self.error=Some(maker_text("maker.dynamic.26", "Cannot open directory: {0}").replace("{0}", &(e).to_string())),
        }
    }
    fn selected_path(&self)->Result<std::path::PathBuf,String>{
        let name=self.filename.trim();
        if name.is_empty() || name=="." || name==".." || name.contains('/') || name.contains('\\') {
            return Err(maker_text("maker.audit.filename_separators", "Enter a filename without path separators"));
        }
        maker_project_path(&self.directory.join(name))
    }
}

fn maker_save_project(graph:&Graph,path:&std::path::Path)->Result<(),String>{
    use std::io::Write;
    let path=maker_project_path(path)?;
    let dir=path.parent().ok_or_else(|| maker_text("maker.audit.bad_project_directory", "Invalid projects directory"))?;
    std::fs::create_dir_all(dir).map_err(|e|e.to_string())?;
    let data=serde_json::to_vec_pretty(&serde_json::json!({
        "format":"screenshaver-maker-project", "version":1,
        "graph":crate::maker::project_graph_to_wire(graph)
    })).map_err(|e|e.to_string())?;
    // Stage beside the destination and rename only after a complete write.
    let tmp=path.with_extension(format!("smprj.tmp.{}",std::process::id()));
    let result=(||->Result<(),String>{
        let mut file=std::fs::File::create(&tmp).map_err(|e|e.to_string())?;
        file.write_all(&data).map_err(|e|e.to_string())?;
        file.sync_all().map_err(|e|e.to_string())?;
        std::fs::rename(&tmp,&path).map_err(|e|e.to_string())
    })();
    if result.is_err(){let _=std::fs::remove_file(&tmp);}
    result
}
fn maker_load_project(path:&std::path::Path)->Result<Graph,String>{
    let path=maker_project_path(path)?;
    let bytes=std::fs::read(&path).map_err(|e|e.to_string())?;
    let value:serde_json::Value=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
    if value["format"].as_str()!=Some("screenshaver-maker-project") || value["version"].as_u64()!=Some(1){
        return Err(maker_text("maker.audit.unsupported_project", "Unsupported Maker project format or version"));
    }
    let wire=&value["graph"];
    let mut graph=crate::maker::project_graph_from_wire(wire)?;
    // The graph loader reuses the mandatory output terminal. Restore its saved position.
    if let Some(saved)=wire["nodes"].as_array().and_then(|nodes|nodes.iter().find(|n|n["module_id"]=="screenshaver.output.color")) {
        if let Some(output)=graph.nodes.iter_mut().find(|n|n.module_id=="screenshaver.output.color") {
            for axis in 0..2 {if let Some(v)=saved["pos"][axis].as_f64(){output.pos[axis]=v as f32;}}
            output.expanded=saved["expanded"].as_bool().unwrap_or(true);
            if let Some(params)=saved["parameters"].as_object(){output.parameters=params.iter().map(|(k,v)|(k.clone(),v.clone())).collect();}
        }
    }
    graph.validate()?;
    Ok(graph)
}
fn maker_browser_entries(directory:&std::path::Path)->Result<Vec<(String,bool)>,String>{
    let mut entries=Vec::new();
    for item in std::fs::read_dir(directory).map_err(|e|e.to_string())? {
        let item=item.map_err(|e|e.to_string())?;
        let kind=item.file_type().map_err(|e|e.to_string())?;
        let is_dir=kind.is_dir();
        let name=item.file_name().to_string_lossy().into_owned();
        if is_dir || (kind.is_file() && item.path().extension().and_then(|s|s.to_str())==Some("smprj")) {
            entries.push((name,is_dir));
        }
    }
    entries.sort_by(|a,b|b.1.cmp(&a.1).then_with(||a.0.to_lowercase().cmp(&b.0.to_lowercase())).then_with(||a.0.cmp(&b.0)));
    Ok(entries)
}


#[derive(Clone, Copy)]
enum WireDrag {
    New(NodeId, usize),
    Existing(Connection),
}

impl WireDrag {
    fn source(self) -> (NodeId, usize) {
        match self {
            Self::New(id, port) => (id, port),
            Self::Existing(wire) => (wire.from, wire.from_port),
        }
    }
}

// One timeline per project. Each entry exchanges only the state it owns.
struct WireSnapshot {
    connections: Vec<Connection>,
    unresolved: Vec<Value>,
}

impl WireSnapshot {
    fn capture(graph: &Graph) -> Self {
        Self { connections: graph.connections.clone(), unresolved: graph.unresolved_connections.clone() }
    }

    fn matches(&self, graph: &Graph) -> bool {
        self.connections == graph.connections && self.unresolved == graph.unresolved_connections
    }

    fn exchange(&mut self, graph: &mut Graph) {
        std::mem::swap(&mut self.connections, &mut graph.connections);
        std::mem::swap(&mut self.unresolved, &mut graph.unresolved_connections);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditAction { Parameter, ColorReset, Alias, Wire, AddModule, AddModules, RemoveModule, RemoveOrphans, Clear, Optimize, ShaderOptimization, Center, Zoom, ZoomFit }

impl EditAction {
    fn key(self, redo: bool) -> &'static str {
        match (self, redo) {
            (Self::Parameter, false) => "maker.history.undo_parameter",
            (Self::Parameter, true) => "maker.history.redo_parameter",
            (Self::ColorReset, false) => "maker.history.undo_color_reset",
            (Self::ColorReset, true) => "maker.history.redo_color_reset",
            (Self::Alias, false) => "maker.history.undo_alias",
            (Self::Alias, true) => "maker.history.redo_alias",
            (Self::Wire, false) => "maker.wire.undo",
            (Self::Wire, true) => "maker.wire.redo",
            (Self::AddModule, false) => "maker.history.undo_add_module",
            (Self::AddModule, true) => "maker.history.redo_add_module",
            (Self::AddModules, false) => "maker.history.undo_add_modules",
            (Self::AddModules, true) => "maker.history.redo_add_modules",
            (Self::RemoveModule, false) => "maker.history.undo_remove_module",
            (Self::RemoveModule, true) => "maker.history.redo_remove_module",
            (Self::RemoveOrphans, false) => "maker.history.undo_remove_orphans",
            (Self::RemoveOrphans, true) => "maker.history.redo_remove_orphans",
            (Self::Clear, false) => "maker.history.undo_clear",
            (Self::Clear, true) => "maker.history.redo_clear",
            (Self::Optimize, false) => "maker.history.undo_optimize",
            (Self::Optimize, true) => "maker.history.redo_optimize",
            (Self::ShaderOptimization,false)=>"maker.optimize.undo",
            (Self::ShaderOptimization,true)=>"maker.optimize.redo",
            (Self::Center, false) => "maker.history.undo_center",
            (Self::Center, true) => "maker.history.redo_center",
            (Self::Zoom, false) => "maker.history.undo_zoom",
            (Self::Zoom, true) => "maker.history.redo_zoom",
            (Self::ZoomFit, false) => "maker.history.undo_zoom_fit",
            (Self::ZoomFit, true) => "maker.history.redo_zoom_fit",
        }
    }
}

enum EditState {
    Parameter { node: NodeId, parameter: String, previous: Value },
    ColorPalette { node: NodeId, previous: Vec<(String, Option<Value>)> },
    Alias { node: NodeId, previous: Option<Value> },
    Wires(WireSnapshot),
    ShaderOptimization{previous:Option<crate::maker::optimizer::AcceptedPlan>},
    Graph { previous: Graph, orphan_pending: bool },
    Layout { positions: Vec<(NodeId, [f32; 2])>, pan: egui::Vec2, min: [f32; 2], max: [f32; 2] },
    Pan(egui::Vec2),
    Zoom(ZoomView),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ZoomView {
    scale: f32,
    pan: egui::Vec2,
    min: [f32; 2],
    max: [f32; 2],
}

impl ZoomView {
    fn exchange(&mut self, scale: &mut f32, pan: &mut egui::Vec2, min: &mut [f32; 2], max: &mut [f32; 2]) {
        std::mem::swap(&mut self.scale, scale);
        std::mem::swap(&mut self.pan, pan);
        std::mem::swap(&mut self.min, min);
        std::mem::swap(&mut self.max, max);
    }
}

fn history_text(key: &str, values: &[(&str, &str)]) -> String {
    crate::manage_localization::format_named_parameters(&runtime_text_or_factory_english(key), values)
}

fn node_alias(node: &crate::maker_graph::Node) -> Option<&str> {
    node.extra.get("alias").and_then(Value::as_str).map(str::trim).filter(|alias| !alias.is_empty())
}

fn replace_node_alias(node: &mut crate::maker_graph::Node, alias: Option<Value>) -> Option<Value> {
    match alias {
        Some(value) => node.extra.insert("alias".into(), value),
        None => node.extra.remove("alias"),
    }
}

fn history_node_label(graph: &Graph, id: NodeId) -> String {
    graph.node(id).map_or_else(|| format!("#{}", id), |node| format!("{} #{}", node.display_name(), id))
}

fn history_pairs(x: f32, y: f32) -> String {
    format!("{:.1}, {:.1}", x, y)
}

fn parameter_history_value(module: &Module, parameter: &crate::maker_module::Parameter, value: &Value) -> String {
    if parameter.ty == "choice" {
        if let Some(index) = value.as_f64().map(|index| index as usize) {
            if let Some(choice) = parameter.options.get(index) {
                return module_control_label(module, "option", &format!("{}.{index}", parameter.id), choice).into_owned();
            }
        }
    }
    if let Some(number) = value.as_f64() { return (number as f32).to_string(); }
    if let Some(values) = value.as_array() {
        return values.iter().map(|value| value.as_f64().map_or_else(|| value.to_string(), |number| (number as f32).to_string()))
            .collect::<Vec<_>>().join(", ");
    }
    value.to_string()
}

impl EditState {
    fn tooltip(&self, graph: &Graph, pan: egui::Vec2, zoom: f32) -> String {
        match self {
            Self::Parameter { node, parameter, previous } => {
                let Some(item) = graph.node(*node) else { return String::new() };
                let module = item.definition();
                let Some(def) = module.parameters.iter().find(|def| def.id == *parameter) else { return String::new() };
                let Some(current) = item.parameters.get(parameter) else { return String::new() };
                history_text("maker.history.detail_parameter", &[
                    ("module", &history_node_label(graph, *node)),
                    ("parameter", &module_control_label(module, "parameter", &def.id, &def.name)),
                    ("current", &parameter_history_value(module, def, current)),
                    ("previous", &parameter_history_value(module, def, previous)),
                ])
            }
            Self::ColorPalette { node, previous } => history_text(
                "maker.history.detail_color_reset",
                &[("module", &history_node_label(graph, *node)), ("count", &previous.len().to_string())],
            ),
            Self::Alias { node, previous } => history_text(
                "maker.history.detail_alias",
                &[
                    ("module", &history_node_label(graph, *node)),
                    ("current", graph.node(*node).and_then(node_alias).unwrap_or("—")),
                    ("previous", previous.as_ref().and_then(Value::as_str).unwrap_or("—")),
                ],
            ),
            Self::Wires(previous) => {
                let describe = |wire: &Connection| {
                    let port = |id, index, output| {
                        graph.node(id).and_then(|node| {
                            (if output { node.output_port(index) } else { node.input_port(index) })
                                .map(|port| module_control_label(node.definition(), if output { "output" } else { "input" }, &port.id, &port.name).into_owned())
                        }).unwrap_or_else(|| format!("#{}", index))
                    };
                    format!("{} · {} → {} · {}",
                        history_node_label(graph, wire.from), port(wire.from, wire.from_port, true),
                        history_node_label(graph, wire.to), port(wire.to, wire.to_port, false))
                };
                let removed = graph.connections.iter().filter(|wire| !previous.connections.contains(wire)).map(describe)
                    .chain(graph.unresolved_connections.iter().filter(|wire| !previous.unresolved.contains(wire))
                        .map(|wire| graph.saved_wire_message("maker.project.unresolved_wire", wire)));
                let added = previous.connections.iter().filter(|wire| !graph.connections.contains(wire)).map(describe)
                    .chain(previous.unresolved.iter().filter(|wire| !graph.unresolved_connections.contains(wire))
                        .map(|wire| graph.saved_wire_message("maker.project.unresolved_wire", wire)));
                history_change_list(removed, added)
            }
            Self::ShaderOptimization{previous}=>{
                if previous.is_some(){maker_text("maker.optimize.undo_restore","Restore previous optimization plan")}
                else{maker_text("maker.optimize.undo_original","Restore original shader")}
            },
            Self::Graph { previous, .. } => {
                let removed = graph.nodes.iter().filter(|node| previous.node(node.id).is_none())
                    .map(|node| history_node_label(graph, node.id));
                let added = previous.nodes.iter().filter(|node| graph.node(node.id).is_none())
                    .map(|node| history_node_label(previous, node.id));
                let mut details = history_change_list(removed, added);
                let removed_wires = graph.connections.iter().filter(|wire| !previous.connections.contains(wire)).count();
                let added_wires = previous.connections.iter().filter(|wire| !graph.connections.contains(wire)).count();
                if removed_wires > 0 || added_wires > 0 {
                    if !details.is_empty() { details.push('\n'); }
                    details.push_str(&history_text("maker.history.detail_wires_count",
                        &[("removed", &removed_wires.to_string()), ("added", &added_wires.to_string())]));
                }
                details
            }
            Self::Layout { positions, pan: previous, .. } => {
                let moved = positions.iter().filter_map(|(id, position)| {
                    let node = graph.node(*id)?;
                    (node.pos != *position).then(|| history_text("maker.history.detail_position",
                        &[("module", &history_node_label(graph, *id)),
                          ("current", &history_pairs(node.pos[0], node.pos[1])),
                          ("previous", &history_pairs(position[0], position[1]))]))
                });
                let mut details = history_short_list(moved);
                if !details.is_empty() { details.push('\n'); }
                details.push_str(&history_text("maker.history.detail_pan",
                    &[("current", &history_pairs(pan.x, pan.y)), ("previous", &history_pairs(previous.x, previous.y))]));
                details
            }
            Self::Zoom(previous) => {
                let zoom_change = history_text("maker.history.detail_zoom",
                    &[("current", &format!("{:.1}", zoom * 100.0)), ("previous", &format!("{:.1}", previous.scale * 100.0))]);
                let pan_change = history_text("maker.history.detail_pan",
                    &[("current", &history_pairs(pan.x, pan.y)), ("previous", &history_pairs(previous.pan.x, previous.pan.y))]);
                format!("{}\n{}", zoom_change, pan_change)
            }
            Self::Pan(previous) => history_text("maker.history.detail_pan",
                &[("current", &history_pairs(pan.x, pan.y)), ("previous", &history_pairs(previous.x, previous.y))]),
        }
    }
}

fn history_short_list(mut items: impl Iterator<Item = String>) -> String {
    let mut list = items.by_ref().take(8).collect::<Vec<_>>();
    let remaining = items.count();
    if remaining > 0 {
        list.push(history_text("maker.history.detail_more", &[("count", &remaining.to_string())]));
    }
    list.join("\n")
}

fn history_change_list(removed: impl Iterator<Item = String>, added: impl Iterator<Item = String>) -> String {
    let removed = history_short_list(removed);
    let added = history_short_list(added);
    let mut parts = Vec::new();
    if !removed.is_empty() { parts.push(history_text("maker.history.detail_remove", &[("items", &removed)])); }
    if !added.is_empty() { parts.push(history_text("maker.history.detail_add", &[("items", &added)])); }
    parts.join("\n")
}

#[derive(Default)]
struct EditHistory {
    undo: Vec<(EditAction, EditState)>,
    redo: Vec<(EditAction, EditState)>,
    parameter_gesture: Option<(NodeId, String)>,
    last_wheel_zoom: Option<Instant>,
}

impl EditHistory {
    fn label(&self, redo: bool) -> String {
        let stack = if redo { &self.redo } else { &self.undo };
        let key = stack.last().map(|(action, _)| action.key(redo))
            .unwrap_or(if redo { "maker.history.redo" } else { "maker.history.undo" });
        runtime_text_or_factory_english(key)
    }

    fn tooltip(&self, redo: bool, graph: &Graph, pan: egui::Vec2, zoom: f32) -> String {
        let stack = if redo { &self.redo } else { &self.undo };
        stack.last().map_or_else(String::new, |(_, state)| state.tooltip(graph, pan, zoom))
    }

    fn record_parameter(&mut self, node: NodeId, parameter: &str, previous: Value, merge: bool) {
        if merge && self.parameter_gesture.as_ref().is_some_and(|(id, key)| *id == node && key == parameter) {
            return;
        }
        self.push(EditAction::Parameter, EditState::Parameter { node, parameter: parameter.to_owned(), previous });
        if merge { self.parameter_gesture = Some((node, parameter.to_owned())); }
    }

    fn record_zoom(&mut self, action: EditAction, before: ZoomView, wheel_at: Option<Instant>) {
        let coalesce = wheel_at.zip(self.last_wheel_zoom).is_some_and(|(now, last)| {
            now.saturating_duration_since(last) <= std::time::Duration::from_millis(250)
        });
        if !coalesce {
            self.push(action, EditState::Zoom(before));
        }
        self.last_wheel_zoom = wheel_at;
    }

    fn push(&mut self, action: EditAction, state: EditState) {
        self.parameter_gesture = None;
        self.last_wheel_zoom = None;
        if self.undo.len() == 32 { self.undo.remove(0); }
        self.undo.push((action, state));
        self.redo.clear();
    }

    fn record_wires(&mut self, before: WireSnapshot, graph: &Graph) -> bool {
        if before.matches(graph) { return false; }
        self.push(EditAction::Wire, EditState::Wires(before));
        true
    }

    fn step(&mut self, redo: bool, exchange: impl FnOnce(EditAction, &mut EditState)) -> Option<EditAction> {
        self.parameter_gesture = None;
        self.last_wheel_zoom = None;
        let (source, destination) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let (action, mut state) = source.pop()?;
        exchange(action, &mut state);
        destination.push((action, state));
        Some(action)
    }
}

fn exchange_graph_edit(graph: &mut Graph, previous: &mut Graph, action: EditAction) {
    // Preserve unrelated parameter changes and node movement on retained nodes.
    if action != EditAction::Clear {
        for node in &mut previous.nodes {
            if let Some(live) = graph.node(node.id).filter(|live| live.module_id == node.module_id) {
                node.pos = live.pos;
                node.expanded = live.expanded;
                node.parameters.clone_from(&live.parameters);
            }
        }
    }
    std::mem::swap(graph, previous);
}

fn commit_optimization(graph:&mut Graph,history:&mut EditHistory,next:Option<crate::maker::optimizer::AcceptedPlan>){
    if graph.optimization_plan==next{return}
    let previous=std::mem::replace(&mut graph.optimization_plan,next);
    history.push(EditAction::ShaderOptimization,EditState::ShaderOptimization{previous});
}
fn commit_wire(
    graph: &mut Graph,
    history: &mut EditHistory,
    old: Option<Connection>,
    next: Connection,
) -> Result<bool, String> {
    if let Some(old) = old {
        if graph.input_connection(old.to, old.to_port) != Some(old) {
            return Err(runtime_text_or_factory_english("maker.wire.changed_during_drag"));
        }
        if old == next { return Ok(false); }
    }
    let before = WireSnapshot::capture(graph);
    // Validate before changing any wiring, including at the original input.
    graph.connect(next.from, next.from_port, next.to, next.to_port)?;
    if let Some(old) = old {
        if (old.to, old.to_port) != (next.to, next.to_port) {
            graph.disconnect_input(old.to, old.to_port);
        }
    }
    Ok(history.record_wires(before, graph))
}

// Use the closest painted connector, with a stable node/port tiebreaker.
fn wire_drop_port(
    centers: &HashMap<(NodeId, usize), egui::Pos2>,
    pointer: egui::Pos2,
    zoom: f32,
) -> Option<(NodeId, usize)> {
    centers.iter()
        .filter(|(_, center)| egui::Rect::from_center_size(**center, egui::vec2(22.0 * zoom, 22.0 * zoom)).contains(pointer))
        .min_by(|(a, pa), (b, pb)| pa.distance_sq(pointer).total_cmp(&pb.distance_sq(pointer)).then_with(|| a.cmp(b)))
        .map(|(&port, _)| port)
}

// A tab owns its entire editable workspace, including discovery and undo history.
// Inactive tabs retain their GPU thumbnail texture handles and canonical DFS checkpoints.
type ThumbnailPlanLink=(String,std::sync::Arc<std::sync::Mutex<Option<crate::maker::optimizer::AcceptedPlan>>>);
// Bind the intent to the exact graph and gallery entry, so a thumbnail
// activation can never overwrite an Optimize request from the same UI pass.
struct CandidateOpenRequest {
    graph:Graph,
    link:ThumbnailPlanLink,
    optimize:Option<(usize,String)>,
}
fn retain_candidate_request(slot:&mut Option<CandidateOpenRequest>,request:CandidateOpenRequest){
    if slot.as_ref().is_some_and(|old|old.optimize.is_some()) && request.optimize.is_none(){return}
    *slot=Some(request);
}
fn update_thumbnail_plan(link:&ThumbnailPlanLink,graph:&Graph){
    let (identity,cell)=link;
    if let Ok(mut stored)=cell.lock(){
        // Cheap common path: no serialization or hashing on ordinary
        // discovery/preview frames. Only a changed plan needs identity proof.
        if *stored!=graph.optimization_plan && *identity==crate::maker::optimizer::authored_sha(graph){
            *stored=graph.optimization_plan.clone();
        }
    }
}

struct MakerProjectTab {
    graph: Graph,
    project_name: String,
    thumbnail_workspace: bool,
    thumbnail_hash: Option<String>,
    thumbnail_plan_link:Option<ThumbnailPlanLink>,
    project_path: Option<std::path::PathBuf>,
    saved_graph_snapshot: serde_json::Value,
    selected: Option<NodeId>,
    parameter_popup: Option<NodeId>,
    pending_source: Option<(NodeId, usize)>,
    edit_history: EditHistory,
    preview_active: bool,
    routes: Routes,
    canvas_pan: egui::Vec2,
    canvas_zoom: f32,
    pending_zoom: Option<(f32, Option<egui::Pos2>)>,
    pending_zoom_to_fit: bool,
    pinpoint_next: HashMap<String, NodeId>,
    pinpoint_target: Option<NodeId>,
    pinpoint_pulse: Option<(NodeId, Instant)>,
    pinpoint_boxes: BTreeMap<NodeId, Box2>,
    workspace_min: [f32;2],
    workspace_max: [f32;2],
    candidate_sort: u8,
    max_wire_connections: usize,
    min_wire_connections: usize,
    max_enumerations: usize,
    resource_discovery: DiscoveryScope,
    max_candidates: usize,
    candidates: Vec<Candidate>,
    candidate_jobs: Vec<CandidateJob>,
    candidate_epoch: u64,
    candidate_base: Option<Graph>,
    candidate_selected: Option<usize>,
    candidate_undo: Vec<Graph>,
    orphan_restore_pending: bool,
    candidate_notice: String,
    connection_search: Option<ConnectionSearch>,
    reset_enumeration_confirm: bool,
    candidate_evaluated: usize,
    candidate_glsl_capable: usize,
    candidate_rejections: usize,
    candidate_uniform: usize,
    candidate_visual_duplicates:usize,
    candidate_effect_saturation:usize,
    candidate_glsl_errors: usize,
    candidate_render_errors: usize,
    pending_glsl_export: Option<(usize,bool)>,

}
impl MakerProjectTab {
    fn blank(epoch:u64)->Self {
        let graph=Graph::blank();
        let saved_graph_snapshot=crate::maker::project_edit_snapshot(&graph);
        let (min_wire_connections,max_wire_connections,max_enumerations,max_candidates)=maker_last_discovery_settings();
        Self {
            graph: graph,
            project_name: "Untitled".into(),
            thumbnail_workspace: false,
            thumbnail_hash: None,
            thumbnail_plan_link:None,
            project_path: None,
            saved_graph_snapshot: saved_graph_snapshot,
            selected: None,
            parameter_popup: None,
            pending_source: None,
            edit_history: EditHistory::default(),
            preview_active: true,
            routes: Routes::new(),
            canvas_pan: egui::Vec2::ZERO,
            canvas_zoom: 1.0,
            pending_zoom: None,
            pending_zoom_to_fit: true,
            pinpoint_next: HashMap::new(),
            pinpoint_target: None,
            pinpoint_pulse: None,
            pinpoint_boxes: BTreeMap::new(),
            workspace_min: [-1000.0,-1000.0],
            workspace_max: [2000.0,2000.0],
            candidate_sort: 0,
            max_wire_connections: max_wire_connections,
            min_wire_connections: min_wire_connections,
            max_enumerations: max_enumerations,
            resource_discovery: maker_last_discovery_scope(),
            max_candidates: max_candidates,
            candidates: Vec::new(),
            candidate_jobs: Vec::new(),
            candidate_epoch: epoch,
            candidate_base: None,
            candidate_selected: None,
            candidate_undo: Vec::new(),
            orphan_restore_pending: false,
            candidate_notice: String::new(),
            connection_search: None,
            reset_enumeration_confirm: false,
            candidate_evaluated: 0,
            candidate_glsl_capable: 0,
            candidate_rejections: 0,
            candidate_uniform: 0,
            candidate_visual_duplicates:0,
            candidate_effect_saturation:0,
            candidate_glsl_errors: 0,
            candidate_render_errors: 0,
            pending_glsl_export: None,
        }
    }
}

pub struct MakerUi {
    inactive_tabs: Vec<MakerProjectTab>,
    close_all_running: bool,
    active_tab: usize,
    project_tab_scroll_x: f32,
    project_open: bool,
    next_tab_epoch: u64,
    context: egui::Context,
    painter: egui_glow::Painter,
    events: Vec<egui::Event>,
    pointer: egui::Pos2,
    modifiers: egui::Modifiers,
    start: Instant,
    graph: Graph,
    project_name: String,
    thumbnail_workspace: bool,
    thumbnail_hash: Option<String>,
    thumbnail_plan_link:Option<ThumbnailPlanLink>,
    project_dialog: Option<MakerProjectBrowser>,
    examine_module: Option<String>,
    glsl_export_dialog: Option<(String,String,bool,String,bool,ExportFormat)>,
    mp4_export_dialog: Option<crate::maker::mp4::Dialog>,
    last_glsl_curator: String,
    project_path: Option<std::path::PathBuf>,
    recent_projects: Vec<std::path::PathBuf>,
    saved_graph_snapshot: serde_json::Value,
    unsaved_action: Option<&'static str>,
    after_save_action: Option<&'static str>,
    discard_approved: Option<&'static str>,
    selected: Option<NodeId>,
    parameter_popup: Option<NodeId>,
    pending_source: Option<(NodeId, usize)>,
    dragging_wire: Option<WireDrag>,
    edit_history: EditHistory,

    status: String,
    menu_icon: egui::TextureHandle,
    about_open: bool,
    branding_texture: egui::TextureHandle,
    branding_aspect_ratio: f32,
    open: bool,
    preview_rect: egui::Rect,
    preview_height: Option<f32>,
    preview_active: bool,
    routes: Routes,
    canvas_pan: egui::Vec2,
    canvas_zoom: f32,
    pending_zoom: Option<(f32, Option<egui::Pos2>)>,
    pending_zoom_to_fit: bool,
    pending_menu_command: Option<&'static str>,
    pending_tools_action: Option<&'static str>,
    canvas_rect: egui::Rect,
    parameter_wheel_rect: egui::Rect,
    pinpoint_next: HashMap<String, NodeId>,
    pinpoint_target: Option<NodeId>,
    pinpoint_pulse: Option<(NodeId, Instant)>,
    pinpoint_boxes: BTreeMap<NodeId, Box2>,
    workspace_min: [f32;2],
    workspace_max: [f32;2],
    candidate_sort: u8,
    max_wire_connections: usize,
    min_wire_connections: usize,
    max_enumerations: usize,
    resource_discovery: DiscoveryScope,
    max_candidates: usize,
    candidates: Vec<Candidate>,
    candidate_jobs: Vec<CandidateJob>,
    candidate_epoch: u64,
    candidate_base: Option<Graph>,
    candidate_selected: Option<usize>,
    candidate_undo: Vec<Graph>,
    delete_project_confirm: bool,
    orphan_restore_pending: bool,
    candidate_notice: String,
    discovery_totals: DiscoveryTotals,
    library_expanded: HashMap<String,bool>,
    library_search: String,
    library_feedback_only: bool,
    library_add_random: bool,
    library_next_random_count: usize,
    connection_search: Option<ConnectionSearch>,
    reset_enumeration_confirm:bool,
    candidate_evaluated: usize,
    candidate_glsl_capable: usize,
    candidate_rejections: usize,
    candidate_uniform: usize,
    candidate_visual_duplicates:usize,
    candidate_effect_saturation:usize,
    candidate_glsl_errors: usize,
    candidate_render_errors: usize,
    optimization: OptimizationUi,
    pending_clipboard: Option<String>,
    pending_clipboard_is_glsl: bool,
    pending_clipboard_is_module: bool,
    pending_glsl_export: Option<(usize,bool)>,

}
impl MakerUi {
    // The active workspace is stored directly in MakerUi for compatibility with the
    // existing graph/editor code; every inactive workspace is parked in its tab.
    fn exchange_tab(&mut self, tab:&mut MakerProjectTab) {
        std::mem::swap(&mut self.graph, &mut tab.graph);
        std::mem::swap(&mut self.project_name, &mut tab.project_name);
        std::mem::swap(&mut self.thumbnail_workspace, &mut tab.thumbnail_workspace);
        std::mem::swap(&mut self.thumbnail_hash, &mut tab.thumbnail_hash);
        std::mem::swap(&mut self.thumbnail_plan_link,&mut tab.thumbnail_plan_link);
        std::mem::swap(&mut self.project_path, &mut tab.project_path);
        std::mem::swap(&mut self.saved_graph_snapshot, &mut tab.saved_graph_snapshot);
        std::mem::swap(&mut self.selected, &mut tab.selected);
        std::mem::swap(&mut self.parameter_popup, &mut tab.parameter_popup);
        std::mem::swap(&mut self.pending_source, &mut tab.pending_source);
        self.dragging_wire = None;
        std::mem::swap(&mut self.edit_history, &mut tab.edit_history);
        self.edit_history.last_wheel_zoom = None;
        tab.edit_history.last_wheel_zoom = None;
        std::mem::swap(&mut self.preview_active, &mut tab.preview_active);
        std::mem::swap(&mut self.routes, &mut tab.routes);
        std::mem::swap(&mut self.canvas_pan, &mut tab.canvas_pan);
        std::mem::swap(&mut self.canvas_zoom, &mut tab.canvas_zoom);
        std::mem::swap(&mut self.pending_zoom, &mut tab.pending_zoom);
        std::mem::swap(&mut self.pending_zoom_to_fit, &mut tab.pending_zoom_to_fit);
        std::mem::swap(&mut self.pinpoint_next, &mut tab.pinpoint_next);
        std::mem::swap(&mut self.pinpoint_target, &mut tab.pinpoint_target);
        std::mem::swap(&mut self.pinpoint_pulse, &mut tab.pinpoint_pulse);
        std::mem::swap(&mut self.pinpoint_boxes, &mut tab.pinpoint_boxes);
        std::mem::swap(&mut self.workspace_min, &mut tab.workspace_min);
        std::mem::swap(&mut self.workspace_max, &mut tab.workspace_max);
        std::mem::swap(&mut self.candidate_sort, &mut tab.candidate_sort);
        std::mem::swap(&mut self.max_wire_connections, &mut tab.max_wire_connections);
        std::mem::swap(&mut self.min_wire_connections, &mut tab.min_wire_connections);
        std::mem::swap(&mut self.max_enumerations, &mut tab.max_enumerations);
        std::mem::swap(&mut self.resource_discovery, &mut tab.resource_discovery);
        std::mem::swap(&mut self.max_candidates, &mut tab.max_candidates);
        std::mem::swap(&mut self.candidates, &mut tab.candidates);
        std::mem::swap(&mut self.candidate_jobs, &mut tab.candidate_jobs);
        std::mem::swap(&mut self.candidate_epoch, &mut tab.candidate_epoch);
        std::mem::swap(&mut self.candidate_base, &mut tab.candidate_base);
        std::mem::swap(&mut self.candidate_selected, &mut tab.candidate_selected);
        std::mem::swap(&mut self.candidate_undo, &mut tab.candidate_undo);
        std::mem::swap(&mut self.orphan_restore_pending, &mut tab.orphan_restore_pending);
        std::mem::swap(&mut self.candidate_notice, &mut tab.candidate_notice);
        std::mem::swap(&mut self.connection_search, &mut tab.connection_search);
        std::mem::swap(&mut self.reset_enumeration_confirm, &mut tab.reset_enumeration_confirm);
        std::mem::swap(&mut self.candidate_evaluated, &mut tab.candidate_evaluated);
        std::mem::swap(&mut self.candidate_glsl_capable, &mut tab.candidate_glsl_capable);
        std::mem::swap(&mut self.candidate_rejections, &mut tab.candidate_rejections);
        std::mem::swap(&mut self.candidate_uniform, &mut tab.candidate_uniform);
        std::mem::swap(&mut self.candidate_visual_duplicates,&mut tab.candidate_visual_duplicates);
        std::mem::swap(&mut self.candidate_effect_saturation,&mut tab.candidate_effect_saturation);
        std::mem::swap(&mut self.candidate_glsl_errors, &mut tab.candidate_glsl_errors);
        std::mem::swap(&mut self.candidate_render_errors, &mut tab.candidate_render_errors);
        std::mem::swap(&mut self.pending_glsl_export, &mut tab.pending_glsl_export);
    }
    fn switch_project_tab(&mut self, target:usize) {
        // inactive_tabs contains every tab EXCEPT the active one, in display order.
        // The last tab is a real tab, never a sentinel for creating a new one.
        if !self.project_open || target==self.active_tab || target>self.inactive_tabs.len(){return;}
        self.optimization.revoke_recovery();
        let old=self.active_tab;
        let target_slot=if target<old {target} else {target-1};
        let mut selected=self.inactive_tabs.remove(target_slot);
        let mut parked=MakerProjectTab::blank(0);
        self.exchange_tab(&mut parked);
        self.exchange_tab(&mut selected);
        // Removing a tab before the former active tab shifts its slot left.
        // Reinsert at the former active tab's position in the reduced list.
        let parked_slot=if target<old {old-1} else {old};
        self.inactive_tabs.insert(parked_slot,parked);
        self.active_tab=target;
        self.project_dialog=None;
        self.unsaved_action=None;
        self.after_save_action=None;
        self.discard_approved=None;
        self.pending_menu_command=None;
        self.preview_rect=egui::Rect::NOTHING;
        self.context.request_repaint();
    }
    // Move a newly saved Thumbnail into the ordinary tab sequence without
    // reloading its graph or renderer. The active project remains active.
    fn move_saved_thumbnail_to_end(&mut self) {
        if !self.project_open || self.active_tab == self.inactive_tabs.len() { return; }
        let old = self.active_tab;
        let mut active = MakerProjectTab::blank(0);
        self.exchange_tab(&mut active);
        self.inactive_tabs.insert(old, active);
        let mut selected = self.inactive_tabs.remove(old);
        self.exchange_tab(&mut selected);
        self.active_tab = self.inactive_tabs.len();
        self.context.request_repaint();
    }
    fn create_project_tab(&mut self){
        self.optimization.revoke_recovery();
        // The startup/last-closed workspace is not a project and must not be parked.
        if self.project_open {
            let mut parked=MakerProjectTab::blank(0);
            self.exchange_tab(&mut parked);
            self.inactive_tabs.insert(self.active_tab,parked);
        }
        let mut fresh=MakerProjectTab::blank(self.next_tab_epoch<<32);
        self.next_tab_epoch=self.next_tab_epoch.wrapping_add(1);
        self.exchange_tab(&mut fresh);
        self.active_tab=self.inactive_tabs.len();
        self.project_open=true;
        self.project_dialog=None;
        self.unsaved_action=None;
        self.after_save_action=None;
        self.discard_approved=None;
        self.pending_menu_command=None;
        self.status=maker_text("maker.dynamic.1", "New project tab created");
        self.context.request_repaint();
    }
    // Only one unsaved Thumbnail workspace exists. Discovery results are copied
    // from the source project when opening it, so browsing remains possible
    // after switching tabs without mutating the source graph.
    fn show_candidate_thumbnail(&mut self, mut candidate_graph: Graph) {
        let hash = candidate_composition_fingerprint(&candidate_graph);
        let source_candidates = self.candidates.clone();
        let source_base = self.candidate_base.clone();
        let source_sort = self.candidate_sort;
        let source_notice = self.candidate_notice.clone();
        let source_epoch = self.candidate_epoch;
        let source_options=(self.resource_discovery,self.min_wire_connections,self.max_wire_connections,self.max_enumerations,self.max_candidates);
        if !self.project_open || !self.thumbnail_workspace {
            if let Some(index) = self.inactive_tabs.iter().position(|tab|tab.thumbnail_workspace) {
                self.switch_project_tab(if index < self.active_tab {index} else {index+1});
            } else {
                self.create_project_tab();
            }
        }
        // An existing Thumbnail retains its own candidate browser. When the
        // click originated elsewhere, refresh the browser from that source.
        if source_epoch != self.candidate_epoch {
            self.candidates = source_candidates;
            self.candidate_base = source_base;
            self.candidate_sort = source_sort;
            (self.resource_discovery,self.min_wire_connections,self.max_wire_connections,self.max_enumerations,self.max_candidates)=source_options;
            self.candidate_notice = source_notice;
            self.candidate_selected = None;
            self.candidate_jobs.clear();
            self.connection_search = None;
        }
        // The live Preview caches its GL program by graph revision. Candidate
        // graphs often carry the same revision, so deriving the next revision
        // from the incoming candidate can leave the previous shader running.
        // Advance from the graph currently shown instead.
        candidate_graph.revision = self.graph.revision.wrapping_add(1);
        self.graph = candidate_graph;
        self.edit_history = EditHistory::default();
        self.project_name = "Thumbnail".into();
        self.thumbnail_workspace = true;
        self.thumbnail_hash = Some(hash);
        self.thumbnail_plan_link=None;
        self.project_path = None;
        self.selected = None;
        self.parameter_popup = None;
        self.pending_source = None;
        self.dragging_wire = None;
        self.routes.clear();
        self.candidate_undo.clear();
        self.canvas_pan = egui::Vec2::ZERO;
        self.canvas_zoom = 1.0;
        self.pending_zoom_to_fit = true;
        self.preview_active = true;
        self.preview_rect = egui::Rect::NOTHING;
        self.status = maker_text("maker.dynamic.5", "Thumbnail loaded; click another candidate to replace it, or save to keep it");
        self.context.request_repaint();
    }
    fn advance_close_all(&mut self) {
        if !self.close_all_running { return; }
        if !self.project_open {
            self.close_all_running = false;
            self.status = maker_text("maker.dynamic.2", "All projects closed");
            return;
        }
        if self.unsaved_action.is_some() || self.project_dialog.is_some()
            || self.after_save_action.is_some() { return; }
        if self.discard_approved == Some("close_all") {
            self.discard_approved = None;
            self.close_active_project_tab();
            return;
        }
        let dirty = crate::maker::project_edit_snapshot(&self.graph)
            != self.saved_graph_snapshot;
        if dirty && !self.thumbnail_workspace {
            self.unsaved_action = Some("close_all");
        } else {
            self.close_active_project_tab();
        }
    }
    fn close_active_project_tab(&mut self){
        self.optimization.revoke_recovery();
        if !self.project_open {return;}
        if self.inactive_tabs.is_empty(){
            let mut empty=MakerProjectTab::blank(self.next_tab_epoch<<32);
            self.next_tab_epoch=self.next_tab_epoch.wrapping_add(1);
            self.exchange_tab(&mut empty);
            self.project_open=false;
            self.active_tab=0;
            self.preview_active=false;
            self.status=maker_text("maker.dynamic.3", "No project open");
        }else{
            let old=self.active_tab;
            let next=if old>0 {old-1} else {0};
            let slot=if old>0 {old-1} else {0};
            let mut tab=self.inactive_tabs.remove(slot);
            self.exchange_tab(&mut tab);
            self.active_tab=next;
            self.status=maker_text("maker.dynamic.4", "Project closed");
        }
        self.project_dialog=None;
        self.unsaved_action=None;
        self.after_save_action=None;
        self.discard_approved=None;
        self.pending_menu_command=None;
        self.context.request_repaint();
    }
    fn open_project_in_tab(&mut self,path:std::path::PathBuf,mut graph:Graph){
        if self.project_open && self.project_path.as_ref()==Some(&path){return;}
        if let Some(index)=self.inactive_tabs.iter().position(|t|t.project_path.as_ref()==Some(&path)){
            let target=if index<self.active_tab {index} else {index+1};
            self.switch_project_tab(target);
            return;
        }
        self.create_project_tab();
        graph.revision=graph.revision.wrapping_add(1);
        self.graph=graph;
        self.project_name=path.file_stem().and_then(|s|s.to_str()).unwrap_or("Untitled").into();
        self.project_path=Some(path);
        self.saved_graph_snapshot=crate::maker::project_edit_snapshot(&self.graph);
        self.preview_active=true;
        let unresolved:Vec<_>=self.graph.nodes.iter().filter(|n|n.unresolved()).collect();
        self.status=if unresolved.is_empty(){maker_text("maker.audit.opened", "Opened project {0}").replace("{0}", &(self.project_name).to_string())}else{
            let invalid=unresolved.iter().filter(|n|n.invalid_reason.is_some()).count();
            maker_text("maker.audit.opened_unresolved", "Project opened with {0} unresolved modules (Missing {1}, Invalid {2})").replace("{0}", &(unresolved.len()).to_string()).replace("{1}", &(unresolved.len()-invalid).to_string()).replace("{2}", &(invalid).to_string())
        };
    }
    pub fn with_candidate_epoch<R>(&mut self,epoch:u64,f:impl FnOnce(&mut Self)->R)->Option<R>{
        if self.candidate_epoch==epoch {return Some(f(self));}
        let index=self.inactive_tabs.iter().position(|t|t.candidate_epoch==epoch)?;
        let mut tab=self.inactive_tabs.remove(index);
        self.exchange_tab(&mut tab);
        let result=f(self);
        self.exchange_tab(&mut tab);
        self.inactive_tabs.insert(index,tab);
        Some(result)
    }
    pub fn contains_candidate_epoch(&self,epoch:u64)->bool{
        self.candidate_epoch==epoch || self.inactive_tabs.iter().any(|t|t.candidate_epoch==epoch)
    }

    pub fn new(video:&sdl2::VideoSubsystem)->Result<Self,String>{
        Self::new_with_discovery_totals(video,DiscoveryTotals::load())
    }
    fn new_with_discovery_totals(video:&sdl2::VideoSubsystem,discovery_totals:DiscoveryTotals)->Result<Self,String>{
        let gl=unsafe{glow::Context::from_loader_function(|s|video.gl_get_proc_address(s) as *const _)};
        let painter=egui_glow::Painter::new(Arc::new(gl),"",None,false).map_err(|e|e.to_string())?;
        let graph=Graph::blank();let selected=None;
        let saved_graph_snapshot=crate::maker::project_edit_snapshot(&graph);
        let recent_projects=maker_recent_projects();
        let (saved_min_wires,saved_max_wires,saved_max_enumerations,saved_max_candidates)=maker_last_discovery_settings();
        let context=egui::Context::default();
        crate::editor_layout::configure_editor_fonts(&context, "MAKER");
        let menu_icon=context.load_texture(
            "screenshaver_maker_menu_icon",
            egui::ColorImage::from_rgba_unmultiplied([22,22], &MAKER_MENU_ICON_RGBA),
            egui::TextureOptions::LINEAR,
        );
        // Reuse the exact embedded Control Center logo and preserve its aspect ratio.
        let branding_image = image::load_from_memory(MAKER_BRANDING_IMAGE)
            .map_err(|error| maker_text("maker.audit.branding_decode", "Unable to decode Screenshaver branding image: {0}").replace("{0}", &error.to_string()))?
            .to_rgba8();
        let (branding_width, branding_height) = branding_image.dimensions();
        if branding_width == 0 || branding_height == 0 {
            return Err(maker_text("maker.audit.branding_dimensions", "Screenshaver branding image has invalid dimensions"));
        }
        let branding_aspect_ratio = branding_width as f32 / branding_height as f32;
        let branding_texture = context.load_texture(
            "screenshaver_maker_branding",
            egui::ColorImage::from_rgba_unmultiplied(
                [branding_width as usize, branding_height as usize], branding_image.as_raw()),
            egui::TextureOptions::LINEAR,
        );
        Ok(Self{inactive_tabs:Vec::new(),close_all_running:false,active_tab:0,project_tab_scroll_x:0.0,project_open:true,next_tab_epoch:1,context,painter,events:Vec::new(),pointer:egui::Pos2::ZERO,
            modifiers:egui::Modifiers::default(),start:Instant::now(),graph,project_name:"Untitled".into(),thumbnail_workspace:false,thumbnail_hash:None,thumbnail_plan_link:None,project_dialog:None,examine_module:None,glsl_export_dialog:None,mp4_export_dialog:None,last_glsl_curator:String::new(),project_path:None,recent_projects,saved_graph_snapshot,unsaved_action:None,after_save_action:None,discard_approved:None,selected,parameter_popup:None,pending_source:None,dragging_wire:None,edit_history:EditHistory::default(),
            status:maker_text("maker.audit.initial_hint", "Click an output port, then a compatible input port"),menu_icon,about_open:false,branding_texture,branding_aspect_ratio,open:true,
            preview_rect:egui::Rect::from_min_size(egui::pos2(210.0,600.0),egui::vec2(950.0,210.0)),
            preview_height:maker_saved_preview_height(),preview_active:true,routes:Routes::new(),canvas_pan:egui::Vec2::ZERO,canvas_zoom:1.0,pending_zoom:None,pending_zoom_to_fit:false,pending_menu_command:None,pending_tools_action:None,canvas_rect:egui::Rect::NOTHING,parameter_wheel_rect:egui::Rect::NOTHING,pinpoint_next:HashMap::new(),pinpoint_target:None,pinpoint_pulse:None,pinpoint_boxes:BTreeMap::new(),workspace_min:[-1000.0,-1000.0],workspace_max:[2000.0,2000.0],candidate_sort:0,max_wire_connections:saved_max_wires,min_wire_connections:saved_min_wires,max_enumerations:saved_max_enumerations,resource_discovery:maker_last_discovery_scope(),max_candidates:saved_max_candidates,discovery_totals,
            candidates:Vec::new(),candidate_jobs:Vec::new(),candidate_epoch:0,candidate_base:None,
            candidate_selected:None,candidate_undo:Vec::new(),delete_project_confirm:false,orphan_restore_pending:false,candidate_notice:String::new(),library_expanded:HashMap::new(),library_search:String::new(),library_feedback_only:false,library_add_random:true,library_next_random_count:0,connection_search:None,reset_enumeration_confirm:false,candidate_evaluated:0,candidate_glsl_capable:0,candidate_rejections:0,candidate_uniform:0,candidate_visual_duplicates:0,candidate_effect_saturation:0,candidate_glsl_errors:0,candidate_render_errors:0,optimization:OptimizationUi::default(),pending_clipboard:None,pending_clipboard_is_glsl:false,pending_clipboard_is_module:false,pending_glsl_export:None})
    }
    /// Returns the exact candidate reconstruction, independent of the currently applied graph.
    /// The boolean requests saving to disk rather than copying to the clipboard.
    pub fn take_glsl_export(&mut self)->Option<(String,bool)> {
        let (index,save)=self.pending_glsl_export.take()?;
        let graph=match self.reconstructed_candidate(index) {
            Ok(graph)=>graph,
            Err(error)=>{self.candidate_notice=maker_text("maker.audit.candidate_reconstruction", "Candidate reconstruction failed: {0}").replace("{0}", &error.to_string());return None;}
        };
        let source=if graph.optimization_plan.is_some(){
            crate::maker_compiler::fragment_source_for_export(&graph,"",ExportFormat::Native)
        }else{crate::maker_compiler::fragment_source(&graph)};
        match source {
            Ok(source)=>Some((source,save)),
            Err(error)=>{self.candidate_notice=maker_text("maker.dynamic.22", "GLSL generation failed: {0}").replace("{0}", &error.to_string());None}
        }
    }
    pub fn glsl_export_result(&mut self,message:String){self.candidate_notice=message;}
    pub fn take_tools_action(&mut self)->Option<&'static str>{self.pending_tools_action.take()}
    pub fn tools_status(&mut self,message:String){self.status=message;}
    pub fn take_clipboard_request(&mut self)->Option<String>{self.pending_clipboard.take()}
    pub fn clipboard_result(&mut self,result:Result<(),String>){
        let is_glsl=std::mem::take(&mut self.pending_clipboard_is_glsl);
        let is_module=std::mem::take(&mut self.pending_clipboard_is_module);
        let message=match (is_glsl,is_module,result) {
            (_,true,Ok(()))=>maker_text("maker.dynamic.15", "Module JSON copied to system clipboard"),
            (_,true,Err(e))=>maker_text("maker.dynamic.29", "Module JSON clipboard copy failed: {0}").replace("{0}", &(e).to_string()),
            (true,false,Ok(()))=>maker_text("maker.dynamic.16", "Active project GLSL copied to system clipboard"),
            (true,false,Err(e))=>maker_text("maker.dynamic.28", "GLSL clipboard export failed: {0}").replace("{0}", &(e).to_string()),
            (false,false,Ok(()))=>maker_text("maker.dynamic.17", "Analysis report copied to system clipboard"),
            (false,false,Err(e))=>maker_text("maker.dynamic.27", "Clipboard copy failed: {0}").replace("{0}", &(e).to_string()),
        };
        self.status=message.clone();
        self.candidate_notice=message;
    }
    pub fn graph(&self)->&Graph{&self.graph}
    pub fn candidate_epoch(&self)->u64 {self.candidate_epoch}
    pub fn next_candidate_job(&mut self)->Option<CandidateJob>{
        if self.candidate_base.is_none(){return None}
        if self.candidates.len()>=CANDIDATES_RETAINED && self.connection_search.is_none() && self.candidate_jobs.first().is_some_and(|job|!job.connection_candidate) {self.candidate_jobs.clear();return None}
        if self.connection_search.is_some() && self.candidate_glsl_capable>=self.max_candidates {self.candidate_jobs.clear();return None}
        let mut job=self.candidate_jobs.pop();
        if let Some(candidate)=job.as_mut(){
            self.candidate_evaluated+=1;
            let entropy=std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d|d.as_nanos() as u64).unwrap_or(0);
            randomize_candidate_colors(&mut candidate.graph,
                entropy ^ (self.candidate_evaluated as u64).wrapping_mul(0xD6E8FEB86659FD93));
        }
        job
    }
    pub fn receive_candidate(&mut self,job:CandidateJob,rgba:Vec<u8>,width:usize,height:usize){
        if self.candidate_base.as_ref().is_none_or(|g|g.revision!=job.source_revision){return}
        let visual=visual_metrics(&rgba,width,height);
        if job.connection_candidate && !visual_metrics_usable(visual) {
            self.candidate_rejections+=1;
            self.candidate_uniform+=1;
            crate::maker::operational_log(format_args!("[MAKER VISUAL REJECT] {} contrast={:.4} entropy={:.4} interest={:.4}",
                job.name,visual.contrast,visual.entropy,visual.interest));
            return;
        }
        let resource=job.connection_candidate&&graph_has_current_discovery_resource(&job.graph);
        let resource_signature=if resource{ThumbnailSignature::new(&rgba,width,height)}else{None};
        let resource_effects=if resource{resource_effect_profile(&job.graph,&job.graph.connections).effects}else{Vec::new()};
        if resource_signature.as_ref().is_some_and(|sig|self.candidates.iter().any(|existing|
            existing.resource_signature.as_ref().is_some_and(|old|sig.near(old)
                ||(shared_resource_effect(&resource_effects,&existing.resource_effects)&&sig.same_structure(old))))){
            self.candidate_rejections+=1;self.candidate_visual_duplicates+=1;
            crate::maker::operational_log(format_args!("[MAKER RESOURCE VISUAL DUPLICATE] {} skipped_total={}",job.name,self.candidate_visual_duplicates));
            return;
        }
        if resource{
            let counts=resource_effect_counts(self.candidates.iter().map(|c|&c.resource_effects));
            let retained=self.candidates.iter().filter(|c|!c.resource_effects.is_empty()).count();
            let limit=resource_effect_limit(retained);
            if let Some(id)=saturated_resource_effect(&resource_effects,&counts,limit){
                self.candidate_rejections+=1;self.candidate_effect_saturation+=1;
                crate::maker::operational_log(format_args!("[MAKER RESOURCE EFFECT QUOTA] module={id} retained={} limit={limit} skipped_total={}",counts[id],self.candidate_effect_saturation));
                return;
            }
        }
        // Mark only candidates with an actual callable-field wire, not merely
        // modules that advertise an always-available callable output.
        let uses_callable_field=job.graph.connections.iter().any(|connection| {
            job.graph.node(connection.from)
                .and_then(|node|node.output_port(connection.from_port))
                .is_some_and(|port|matches!(port.ty.as_str(),"field2d"|"field3d"))
        });
        let parameters=job.graph.nodes.iter().map(|n|(n.id,n.parameters.clone())).collect();
        let modules=job.graph.nodes.iter().map(|n|(n.id,n.module_id.clone())).collect();
        // Parameter discovery retains its existing first-500 behavior.
        // Connection discovery keeps evaluating, replacing weak/near-duplicate entries.
        let candidate=Candidate{name:job.name,parameters,modules,connections:job.graph.connections.clone(),
            texture:self.context.load_texture(format!("maker_candidate_{}",self.candidate_evaluated),
                egui::ColorImage::from_rgba_unmultiplied([width,height],&rgba),egui::TextureOptions::LINEAR),
            visual,resource_signature,resource_effects,motion:None,motion_failed:false,connection_candidate:job.connection_candidate,uses_callable_field,accepted_plan:Default::default()};
        if self.candidates.len()<CANDIDATES_RETAINED {self.candidates.push(candidate);return}
        if !job.connection_candidate {return}
        if candidate.resource_signature.is_some(){
            // We already checked genuine spatial similarity. Do not use global
            // contrast/entropy similarity as a proxy for duplicate imagery.
            let worst=self.candidates.iter().enumerate().filter(|(i,old)|
                old.resource_signature.is_some()&&self.candidate_selected!=Some(*i))
                .min_by(|(_,a),(_,b)|a.visual.interest.total_cmp(&b.visual.interest));
            if let Some((i,old))=worst{
                if visual.interest>old.visual.interest{self.candidates[i]=candidate;}
            }
            return;
        }
        // A compact, normalized descriptor gives diversity a role without adding
        // an image-processing dependency or retaining every thumbnail in memory.
        let mut closest=None;
        let mut lowest=None;
        for (index,existing) in self.candidates.iter().enumerate(){
            if !existing.connection_candidate || self.candidate_selected==Some(index){continue}
            let value=existing.visual.interest;
            if lowest.is_none_or(|(_,score)|value<score){lowest=Some((index,value));}
            // Compare inexpensive perceptual metrics for already retained entries.
            let distance=(visual.complexity-existing.visual.complexity).abs()
                +(visual.contrast-existing.visual.contrast).abs()
                +(visual.entropy-existing.visual.entropy).abs()
                +(visual.vibrancy-existing.visual.vibrancy).abs();
            if closest.is_none_or(|(_,d)|distance<d){closest=Some((index,distance));}
        }
        let victim=match (closest,lowest){
            (Some((index,d)),_) if d<0.12 => Some(index),
            (_,Some((index,_)))=>Some(index),
            _=>None,
        };
        if let Some(index)=victim {
            let old=&self.candidates[index];
            let similarity=(visual.complexity-old.visual.complexity).abs()
                +(visual.contrast-old.visual.contrast).abs()
                +(visual.entropy-old.visual.entropy).abs()
                +(visual.vibrancy-old.visual.vibrancy).abs();
            // Novelty can compensate for a modest interest deficit; near duplicates
            // must strictly improve on their predecessor.
            let improvement=if similarity<0.12 {0.005}else{-0.04};
            if visual.interest>old.visual.interest+improvement {self.candidates[index]=candidate;}
        }
    }
    fn reconstructed_candidate(&self,index:usize)->Result<Graph,String>{
        let base=self.candidate_base.as_ref().ok_or("Discovery snapshot missing")?;
        let candidate=self.candidates.get(index).ok_or_else(|| maker_text("maker.audit.candidate_gone", "Candidate no longer retained"))?;
        let mut graph=base.clone();
        if candidate.connection_candidate {
            graph.connections.clear();
            for c in &candidate.connections {
                graph.connect(c.from,c.from_port,c.to,c.to_port)?;
            }
        }
        // Both connection and parameter candidates retain their exact sampled colors.
        for node in &mut graph.nodes {
            if let Some(parameters)=candidate.parameters.get(&node.id){
                if candidate.connection_candidate {
                    for (id,value) in parameters {
                        if node.definition().parameters.iter().any(|p|p.id==*id && p.ty=="color3") {
                            node.parameters.insert(id.clone(),value.clone());
                        }
                    }
                } else {node.parameters=parameters.clone();}
            }
        }
        graph.optimization_plan=candidate.accepted_plan.lock().ok().and_then(|p|p.clone());
        Ok(graph)
    }
    // Project and gallery requests share the same bounded worker and A/B review.
    // In particular, the project menu never reconstructs or replaces the graph
    // from the discovery snapshot and never opens a Thumbnail tab.
    fn can_optimize_project(&self)->bool {
        self.project_open && self.preview_active && !self.mp4_export_running()
            && !self.optimization.dialog_open()
    }
    fn begin_shader_optimization(&mut self,name:String){
        self.optimization.begin(self.candidate_epoch,&self.graph,name,self.start.elapsed().as_secs_f32());
        self.context.request_repaint();
    }
    fn sync_thumbnail_plan(&mut self){
        if !self.thumbnail_workspace{return}
        if let Some(link)=self.thumbnail_plan_link.as_ref(){update_thumbnail_plan(link,&self.graph);}
    }
    pub(crate) fn refresh_optimization(&mut self){
        let active=self.project_open && self.preview_active && !self.mp4_export_running();
        self.optimization.invalidate(self.candidate_epoch,&self.graph,active);
        if active {self.optimization.sync_plan(&self.graph);}
        self.sync_thumbnail_plan();
    }
    pub(crate) fn optimization_pending_id(&self)->Option<(u64,u64)>{self.optimization.pending_id()}
    pub(crate) fn optimization_blocks_gpu(&self)->bool{self.optimization.waiting() || self.optimization.reviewing()}
    pub(crate) fn next_optimization_job(&mut self)->Option<OptimizationJob>{self.optimization.take_job()}
    pub(crate) fn receive_optimization(&mut self,epoch:u64,id:u64,result:Result<serde_json::Value,String>){
        self.refresh_optimization();
        self.optimization.receive(epoch,id,result,&self.context);
    }
    pub(crate) fn optimization_recovery_allowed(&self)->bool{self.optimization.recovery_allowed()}
    pub(crate) fn accepted_optimization(&self)->Option<&crate::maker::optimizer::ValidatedAlternative>{self.optimization.accepted()}
    pub(crate) fn optimization_live_failed(&mut self){self.optimization.fallback(&mut self.graph,&mut self.edit_history);self.sync_thumbnail_plan();}
    
    /// Reconstruct one retained candidate for GPU motion qualification.
    /// Connection candidates are measured regardless of the selected sort.
    pub fn next_motion_job(&self)->Option<(usize,Graph)> {
        let base=self.candidate_base.as_ref()?;
        for (index,candidate) in self.candidates.iter().enumerate() {
            if candidate.motion.is_some() || candidate.motion_failed {continue}
            // Connection candidates are qualified automatically; parameter
            // candidates retain their historical on-demand motion behavior.
            if !candidate.connection_candidate && self.candidate_sort!=6 {continue}
            let mut graph=base.clone();
            if candidate.connection_candidate {
                graph.connections.clear();
                let mut valid=true;
                for c in &candidate.connections {
                    if graph.connect(c.from,c.from_port,c.to,c.to_port).is_err(){valid=false;break}
                }
                if !valid {continue}
            } else {
                for node in &mut graph.nodes {
                    if let Some(parameters)=candidate.parameters.get(&node.id) {
                        node.parameters=parameters.clone();
                    }
                }
            }
            return Some((index,graph));
        }
        None
    }
    pub fn receive_motion_score(&mut self,index:usize,result:Result<f32,String>){
        if let Some(candidate)=self.candidates.get_mut(index){
            match result {
                Ok(score)=>{
                    candidate.motion=Some(score.clamp(0.0,1.0));
                    if candidate.connection_candidate {
                        crate::maker::operational_log(format_args!("[MAKER TEMPORAL QUALIFY] {} motion={:.5} status={}",
                            candidate.name,score,if score<0.003 {"static"} else {"animated"}));
                    }
                },
                Err(error)=>{candidate.motion_failed=true;crate::maker::operational_log(format_args!("[MAKER MOTION] {}: {}",candidate.name,error));}
            }
        }
    }

    pub fn candidate_glsl_capable(&mut self){self.candidate_glsl_capable+=1;}
    pub fn candidate_rejected_uniform(&mut self){self.candidate_rejections+=1;self.candidate_uniform+=1;}
    pub fn candidate_rejected_glsl(&mut self){self.candidate_rejections+=1;self.candidate_glsl_errors+=1;}
    pub fn candidate_rejected_render(&mut self){self.candidate_rejections+=1;self.candidate_render_errors+=1;}

    pub fn preview_rect(&self)->egui::Rect{self.preview_rect}
    pub fn preview_active(&self)->bool{self.preview_active}
    pub(crate) fn mp4_export_running(&self)->bool{self.mp4_export_dialog.as_ref().is_some_and(|dialog|dialog.running())}
    pub fn handle_event(&mut self, event: &Event) {
        // SDL mouse x/y are window-space logical coordinates, already in egui points.
        // Dividing by the drawable/window pixel ratio offsets hit testing on HiDPI.

        match event {
            Event::MouseMotion { x, y, .. } => {
                let next=egui::pos2(*x as f32,*y as f32);
                self.pointer = next;
                self.events.push(egui::Event::PointerMoved(self.pointer));
            }
            Event::MouseButtonDown { mouse_btn, x, y, .. } | Event::MouseButtonUp { mouse_btn, x, y, .. } => {
                let pressed = matches!(event, Event::MouseButtonDown { .. });
                let button = match mouse_btn { MouseButton::Left => egui::PointerButton::Primary,
                    MouseButton::Right => egui::PointerButton::Secondary,
                    MouseButton::Middle => egui::PointerButton::Middle, _ => return };
                self.pointer = egui::pos2(*x as f32, *y as f32);
                // Mango owns the middle mouse button. The graph navigates via
                // scrollbars and node-drag edge auto-pan, not mouse-button panning.
                if *mouse_btn == MouseButton::Middle { return; }
                self.events.push(egui::Event::PointerButton { pos: self.pointer, button, pressed, modifiers: self.modifiers });
            }
            Event::MouseWheel { x, y, .. } => {
                if !self.optimization.dialog_open() && !self.about_open && self.mp4_export_dialog.is_none() && self.canvas_rect.contains(self.pointer) && self.examine_module.is_none()
                    && self.glsl_export_dialog.is_none() && self.project_dialog.is_none() && self.unsaved_action.is_none()
                    && !(self.parameter_popup.is_some() && self.parameter_wheel_rect.contains(self.pointer)) {
                    if self.modifiers.ctrl && !self.modifiers.alt && !self.modifiers.shift && *y != 0 {
                        let current = self.pending_zoom.filter(|(_, anchor)| anchor.is_some())
                            .map_or(self.canvas_zoom, |(scale, _)| scale);
                        self.pending_zoom = Some(((current * 1.2_f32.powf(*y as f32)).clamp(0.4, 2.0), Some(self.pointer)));
                        return;
                    }
                    self.edit_history.last_wheel_zoom = None;
                    let delta = if self.modifiers.shift { *y as f32 + *x as f32 }
                                else { *y as f32 };
                    let axis=if self.modifiers.shift {0} else {1};
                    let proposed=if axis==0 {self.canvas_pan.x+delta*48.0}
                        else {self.canvas_pan.y+delta*48.0};
                    let visible=if axis==0 {self.canvas_rect.width()/self.canvas_zoom}
                        else {self.canvas_rect.height()/self.canvas_zoom};
                    let low=self.workspace_min[axis];
                    let upper=(self.workspace_max[axis]-visible).max(low);
                    // Wheel navigation respects the current finite workspace;
                    // no wheel input should expand its dimensions.
                    if upper>low {
                        let position=(-proposed/self.canvas_zoom).clamp(low,upper);
                        if axis==0 {self.canvas_pan.x=-position*self.canvas_zoom;}
                        else {self.canvas_pan.y=-position*self.canvas_zoom;}
                    }
                } else {
                    self.events.push(egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Line,
                        delta: egui::vec2(*x as f32, *y as f32), modifiers: self.modifiers,
                    });
                }
            }
            Event::Window { win_event: sdl2::event::WindowEvent::FocusLost, .. } => {}
            Event::TextInput { text, .. } => self.events.push(egui::Event::Text(text.clone())),
            Event::KeyDown { keycode: Some(key), keymod, repeat, .. } |
            Event::KeyUp { keycode: Some(key), keymod, repeat, .. } => {
                use sdl2::keyboard::{Keycode, Mod};
                self.modifiers = egui::Modifiers {
                    alt: keymod.intersects(Mod::LALTMOD | Mod::RALTMOD),
                    ctrl: keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD),
                    shift: keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD),
                    mac_cmd: false, command: keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD),
                };
                if *repeat { return; }
                if !self.optimization.dialog_open() && !self.about_open && self.mp4_export_dialog.is_none() && matches!(event,Event::KeyDown{..}) && self.modifiers.ctrl {
                    match *key {
                        Keycode::Equals | Keycode::Plus | Keycode::KpPlus => self.pending_menu_command=Some("zoom_in"),
                        Keycode::Minus | Keycode::KpMinus => self.pending_menu_command=Some("zoom_out"),
                        Keycode::Num0 | Keycode::Kp0 => self.pending_menu_command=Some("zoom_reset"),
                        Keycode::F if self.modifiers.shift => self.pending_menu_command=Some("zoom_fit"),
                        Keycode::Z | Keycode::Y | Keycode::G if !self.modifiers.alt
                            && self.project_dialog.is_none() && self.unsaved_action.is_none()
                            && self.glsl_export_dialog.is_none() && self.examine_module.is_none()
                            && !self.delete_project_confirm => {
                            self.pending_menu_command = match (*key, self.modifiers.shift) {
                                (Keycode::Z, false) => Some("undo_edit"),
                                (Keycode::Y, false) => Some("redo_edit"),
                                (Keycode::G, false) => Some("center"),
                                (Keycode::G, true) => Some("clear"),
                                _ => self.pending_menu_command,
                            };
                        }
                        Keycode::R if self.modifiers.shift && !self.modifiers.alt
                            && self.project_dialog.is_none() && self.unsaved_action.is_none()
                            && self.glsl_export_dialog.is_none() && self.examine_module.is_none()
                            && !self.delete_project_confirm => {
                            self.pending_menu_command = Some("reset_random_modules");
                        }
                        Keycode::N if !self.modifiers.shift => self.pending_menu_command=Some("new"),
                        Keycode::O if !self.modifiers.shift => self.pending_menu_command=Some("open"),
                        Keycode::S if self.modifiers.shift => self.pending_menu_command=Some("save_as"),
                        Keycode::S => self.pending_menu_command=Some("save"),
                        Keycode::C if self.modifiers.shift => self.pending_menu_command=Some("close_all"),
                        Keycode::C => self.pending_menu_command=Some("close"),
                        Keycode::X if self.modifiers.shift => self.pending_menu_command=Some("export_glsl_clipboard"),
                        Keycode::X => self.pending_menu_command=Some("export_glsl"),
                        Keycode::D if self.modifiers.shift => self.pending_menu_command=Some("delete"),
                        Keycode::Comma if self.modifiers.shift => self.pending_menu_command=Some("optimize"),
                        Keycode::Period if self.modifiers.shift => self.pending_menu_command=Some("remove_orphans"),
                        Keycode::Q if !self.modifiers.shift => self.pending_menu_command=Some("exit"),
                        _=>{}
                    }
                }
                let mapped = match *key {
                    Keycode::Tab => Some(egui::Key::Tab), Keycode::Return | Keycode::KpEnter => Some(egui::Key::Enter),
                    Keycode::Escape => Some(egui::Key::Escape), Keycode::Backspace => Some(egui::Key::Backspace),
                    Keycode::Delete => Some(egui::Key::Delete), Keycode::Space => Some(egui::Key::Space),
                    Keycode::Left => Some(egui::Key::ArrowLeft), Keycode::Right => Some(egui::Key::ArrowRight),
                    Keycode::Up => Some(egui::Key::ArrowUp), Keycode::Down => Some(egui::Key::ArrowDown), _ => None,
                };
                if let Some(key) = mapped { self.events.push(egui::Event::Key {
                    key, physical_key: None, pressed: matches!(event, Event::KeyDown { .. }),
                    repeat: false, modifiers: self.modifiers }); }
            }
            _ => {}
        }
    }
    pub fn frame(&mut self,dw:u32,dh:u32,ww:u32,wh:u32,scale:f32,compile_error:Option<&str>,resolution_warning:Option<&str>,live_timing:Option<crate::maker_preview::LivePreviewTiming<'_>>)->bool{
        // Pause enumeration CPU work as well as GPU jobs during explicit review.
        if !self.optimization_blocks_gpu(){
        // CPU-only exploration is incremental. OpenGL thumbnails remain on the caller's GL thread.
        if let Some(search)=self.connection_search.as_mut(){
            if let Some(base)=self.candidate_base.as_ref(){
                let before=search.examined;
                search.advance(base.revision,&mut self.candidate_jobs);
                if search.canonical.is_some() || search.examined>before{
                    self.discovery_totals.observe(
                        (search.scope,search.min_wire_connections,search.max_wire_connections),
                        search.enumeration_start,search.examined.saturating_sub(before) as u64);
                }
            }else{self.connection_search=None;}
        }
        // Each bounded canonical DFS batch is followed by bounded GPU work.
        // Resume the saved canonical checkpoint only after every reply from the
        // previous batch has been accounted for by the UI thread.
        if self.connection_search.as_ref().is_some_and(|s|s.finished()) && self.candidate_jobs.is_empty()
            && self.candidate_evaluated==self.candidate_glsl_capable+self.candidate_glsl_errors+self.candidate_render_errors {
            if let Some(mut search)=self.connection_search.take(){
                if search.discovery_error.is_some(){
                    self.candidate_notice=search.discovery_error.take().unwrap();
                } else if !search.gpu_started {
                    // The UI below schedules this batch's jobs. Do not advance yet.
                    self.connection_search=Some(search);
                } else if self.candidate_glsl_capable>=self.max_candidates {
                    self.candidate_notice=maker_text("maker.dynamic.39", "GLSL target reached: {0} / {1} capable; thumbnails retained: {2}").replace("{0}", &(self.candidate_glsl_capable).to_string()).replace("{1}", &(self.max_candidates).to_string()).replace("{2}", &(self.candidates.len()).to_string());
                    crate::maker::operational_log(format_args!("[MAKER DISCOVERY TARGET] reached capable={} retained={}",self.candidate_glsl_capable,self.candidates.len()));
                } else if (!search.resource_scope&&search.examined<search.max_enumerations)||(search.resource_scope&&search.enumeration_exhausted) {
                    self.candidate_notice=if !search.resource_scope && maker_discovery::randomized_mode() {
                        maker_text("maker.audit.retry_limit", "Randomized sampling reached retry limit after {0} GLSL-capable candidates").replace("{0}", &(self.candidate_glsl_capable).to_string())
                    } else {
                        maker_text("maker.audit.canonical_exhausted", "Canonical enumeration exhausted after {0} GLSL-capable candidates").replace("{0}", &(self.candidate_glsl_capable).to_string())
                    };
                    crate::maker::operational_log(format_args!("[MAKER DISCOVERY TARGET] exhausted capable={}",self.candidate_glsl_capable));
                } else if !search.resource_scope && search.generated==0 && (search.examined==0 || maker_discovery::randomized_mode()) {
                    self.candidate_notice=maker_text("maker.audit.no_progress", "Discovery stopped: no progress in last batch");
                } else if !search.resource_scope && maker_discovery::randomized_mode() && std::env::var_os("SCREENSHAVER_MAKER_DISCOVERY_SEED").is_some(){
                    self.candidate_notice=maker_text("maker.audit.fixed_seed_complete", "Fixed-seed randomized batch complete");
                } else if search.yield_guard.completed_batch(self.candidate_glsl_capable,self.candidate_uniform.saturating_add(self.candidate_visual_duplicates).saturating_add(self.candidate_effect_saturation)) {
                    // This is a bounded pause, not exhaustion. Canonical state
                    // was persisted at the end of enumeration; Start Discovery
                    // can continue from that checkpoint without resetting it.
                    self.candidate_notice=maker_text("maker.audit.discovery_yield_pause", "Discovery paused after {0} consecutive batches without usable thumbnails. Change settings or click Start Discovery to search further.").replace("{0}", &search.yield_guard.consecutive_empty.to_string());
                    crate::maker::operational_log(format_args!("[MAKER DISCOVERY YIELD] paused scope={:?} batch={} empty_batches={} wire_range={}..{} examined={} complete_resources={} raw_seen={} incomplete={} deferred={} gpu_selected={} total_usable={}",
                        search.scope,search.batch_number,search.yield_guard.consecutive_empty,
                        search.min_wire_connections,search.max_wire_connections,search.examined,
                        search.resource_complete,search.raw_seen,search.incomplete,search.deferred_complexity,
                        search.generated,search.yield_guard.last_usable));
                } else if let Some(base)=self.candidate_base.as_ref(){
                    self.candidate_notice=if !search.resource_scope && maker_discovery::randomized_mode() {
                        maker_text("maker.audit.resume_random", "GLSL-capable: {0} / {1}; starting fresh randomized batch").replace("{0}", &(self.candidate_glsl_capable).to_string()).replace("{1}", &(self.max_candidates).to_string())
                    } else {
                        maker_text("maker.audit.resume_canonical", "GLSL-capable: {0} / {1}; resuming canonical checkpoint").replace("{0}", &(self.candidate_glsl_capable).to_string()).replace("{1}", &(self.max_candidates).to_string())
                    };
                    // Carry the yield streak through automatic batches only.
                    // A new Start Discovery action resets it through new().
                    self.connection_search=ConnectionSearch::new(base,self.max_enumerations,self.min_wire_connections,self.max_wire_connections,search.batch_number.saturating_add(1),search.scope)
                        .map(|mut next|{
                            next.yield_guard=search.yield_guard;
                            if next.resource_scope {
                                next.resource_diversity=std::mem::take(&mut search.resource_diversity);
                                next.resource_diversity.set_gallery(&self.candidates);
                                if let Some(canonical)=search.canonical.take(){
                                    next.enumeration_start=canonical.examined();
                                    next.canonical=Some(canonical);
                                    next.stage=DiscoveryStage::Enumerate;
                                }
                            }
                            next
                        });
                }
            }
        }
        }
        let scale=scale.max(0.1);
        let mut input=egui::RawInput::default();
        // SDL reports mouse positions in WINDOW coordinates. egui points use the
        // same coordinate space; pixels_per_point only scales rasterization.
        // Do not derive the logical viewport from drawable pixels.
        input.screen_rect=Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(ww as f32,wh as f32)));
        input.viewports.insert(egui::ViewportId::ROOT,egui::ViewportInfo{native_pixels_per_point:Some(scale),..Default::default()});
        input.time=Some(self.start.elapsed().as_secs_f64());input.modifiers=self.modifiers;
        input.events=std::mem::take(&mut self.events);
        let old_parameters:Vec<_>=self.graph.nodes.iter().map(|n|(n.id,n.parameters.clone())).collect();
        let tab_labels:Vec<String> = (0..if self.project_open {self.inactive_tabs.len()+1} else {0}).map(|i| {
            if i==self.active_tab {self.project_name.clone()}
            else {let slot=if i<self.active_tab{i}else{i-1};self.inactive_tabs[slot].project_name.clone()}
        }).collect();
        let thumbnail_tab_index = if self.project_open && self.thumbnail_workspace {
            Some(self.active_tab)
        } else {
            self.inactive_tabs.iter().position(|tab| tab.thumbnail_workspace)
                .map(|index| if index < self.active_tab {index} else {index+1})
        };
        let active_tab_index=self.active_tab;
        let can_optimize_project=self.can_optimize_project();
        let project_tab_scroll_x=&mut self.project_tab_scroll_x;
        let has_active_project=self.project_open;
        let mut saved_thumbnail_this_frame=false;
        let mut requested_tab=None;
        let mut requested_new_tab=false;
        let mut requested_start_close_all=false;
        let mut requested_candidate_tab:Option<CandidateOpenRequest>=None;
        let mut requested_optimize_project=false;
        let mut requested_optimize_failure:Option<(String,String)>=None;
        let mut requested_close_tab=false;
        let mut requested_close_tab_index:Option<usize>=None;
        let mut requested_open_project:Option<(std::path::PathBuf,Graph)>=None;
        let project_name=&mut self.project_name;
        let thumbnail_workspace=&mut self.thumbnail_workspace;
        let thumbnail_hash=&mut self.thumbnail_hash;
        let thumbnail_plan_link=&mut self.thumbnail_plan_link;
        let project_dialog=&mut self.project_dialog;
        let examine_module=&mut self.examine_module;
        let glsl_export_dialog=&mut self.glsl_export_dialog;
        let mp4_export_dialog=&mut self.mp4_export_dialog;
        let last_glsl_curator=&mut self.last_glsl_curator;
        let project_path=&mut self.project_path;
        let recent_projects=&mut self.recent_projects;
        let saved_graph_snapshot=&mut self.saved_graph_snapshot;
        let unsaved_action=&mut self.unsaved_action;
        let close_all_running=&mut self.close_all_running;
        let after_save_action=&mut self.after_save_action;
        let discard_approved=&mut self.discard_approved;
        let graph=&mut self.graph;
        let selected=&mut self.selected;
        let parameter_popup=&mut self.parameter_popup;
        let parameter_wheel_rect=&mut self.parameter_wheel_rect;
        let pending=&mut self.pending_source;
        let dragging_wire=&mut self.dragging_wire;
        let edit_history=&mut self.edit_history;
        let menu_icon=&self.menu_icon;
        let about_open = &mut self.about_open;
        let branding_texture=&self.branding_texture;
        let branding_aspect_ratio=self.branding_aspect_ratio;
        let status=&mut self.status;
        let open=&mut self.open;
        let preview_rect=&mut self.preview_rect;
        let preview_height=&mut self.preview_height;
        let preview_active=&mut self.preview_active;
        let routes=&mut self.routes;
        let canvas_pan=&mut self.canvas_pan;
        let canvas_zoom=&mut self.canvas_zoom;
        let pending_zoom=&mut self.pending_zoom;
        let pending_zoom_to_fit=&mut self.pending_zoom_to_fit;
        let pending_menu_command=&mut self.pending_menu_command;
        let pending_tools_action=&mut self.pending_tools_action;
        let canvas_rect=&mut self.canvas_rect;
        let pinpoint_next=&mut self.pinpoint_next;
        let pinpoint_target=&mut self.pinpoint_target;
        let pinpoint_pulse=&mut self.pinpoint_pulse;
        let pinpoint_boxes=&mut self.pinpoint_boxes;
        let pointer_position=self.pointer;
        let workspace_min=&mut self.workspace_min;
        let workspace_max=&mut self.workspace_max;
        let candidate_sort=&mut self.candidate_sort;
        let max_wire_connections=&mut self.max_wire_connections;
        let min_wire_connections=&mut self.min_wire_connections;
        let max_enumerations=&mut self.max_enumerations;
        let resource_discovery=&mut self.resource_discovery;
        let discovery_totals=&mut self.discovery_totals;
        let inactive_tabs=&mut self.inactive_tabs;
        let max_candidates=&mut self.max_candidates;
        let candidates=&mut self.candidates;
        let candidate_jobs=&mut self.candidate_jobs;
        let candidate_epoch=&mut self.candidate_epoch;
        let candidate_base=&mut self.candidate_base;
        let candidate_selected=&mut self.candidate_selected;
        let candidate_undo=&mut self.candidate_undo;
        let delete_project_confirm=&mut self.delete_project_confirm;
        let orphan_restore_pending=&mut self.orphan_restore_pending;
        let candidate_notice=&mut self.candidate_notice;
        let optimization=&mut self.optimization;
        let pending_clipboard=&mut self.pending_clipboard;
        let pending_clipboard_is_glsl=&mut self.pending_clipboard_is_glsl;
        let pending_clipboard_is_module=&mut self.pending_clipboard_is_module;
        let pending_glsl_export=&mut self.pending_glsl_export;
        let candidate_uniform=&mut self.candidate_uniform;
        let candidate_visual_duplicates=&mut self.candidate_visual_duplicates;
        let candidate_effect_saturation=&mut self.candidate_effect_saturation;
        let candidate_glsl_errors=&mut self.candidate_glsl_errors;
        let candidate_render_errors=&mut self.candidate_render_errors;
        let connection_search=&mut self.connection_search;
        let candidate_glsl_capable=&mut self.candidate_glsl_capable;
        let reset_enumeration_confirm=&mut self.reset_enumeration_confirm;
        let candidate_evaluated=&mut self.candidate_evaluated;
        let candidate_rejections=&mut self.candidate_rejections;
        let library_expanded=&mut self.library_expanded;
        let library_search=&mut self.library_search;
        let library_feedback_only=&mut self.library_feedback_only;
        let library_add_random = &mut self.library_add_random;
        let library_next_random_count = &mut self.library_next_random_count;
        let mut optimize_requested=false;
        let mut fit_requested=false;
        let mut zoom_fit_requested = false;
        let mut editor_anchor: Option<(NodeId, egui::Pos2)> = None;
        let alias_editor_id = egui::Id::new("maker_parameter_alias_draft");
        let output=self.context.run(input,|ctx|{
            if ctx.input(|i| i.pointer.primary_pressed()) {
                edit_history.parameter_gesture = None;
            }
            if *reset_enumeration_confirm {
                egui::Window::new(maker_text("maker.ui.5c2959a878b9", "Reset Enumeration?")).collapsible(false).resizable(false).show(ctx,|ui|{
                    ui.label(maker_text("maker.interface4.15", "Reset enumeration for {0}–{1} wire connections?").replace("{0}", &(*min_wire_connections).to_string()).replace("{1}", &(*max_wire_connections).to_string()));
                    if resource_discovery.resource() {ui.label(resource_discovery.label());}
                    ui.label(maker_text("maker.ui.afc6fda500fb", "Only the checkpoint for this wire range will be discarded."));
                    ui.label(maker_text("maker.ui.23b5311b4e1b", "Saved projects, exported shaders and module definitions will not be deleted."));
                    ui.horizontal(|ui|{
                        if ui.button(maker_text("maker.ui.19766ed6ccb2", "Cancel")).clicked(){*reset_enumeration_confirm=false;}
                        if ui.button(maker_text("maker.ui.c8b0bf3e4f02", "Reset Enumeration")).clicked(){
                            // The enumeration is advanced synchronously on the UI thread.
                            // Epoch invalidation discards replies from older GPU requests.
                            *connection_search=None;
                            *candidate_epoch=candidate_epoch.wrapping_add(1);
                            candidate_jobs.clear();
                            *candidate_base=None;
                            *candidate_selected=None;
                            *candidate_evaluated=0;
                            *candidate_glsl_capable=0;
                            *candidate_rejections=0;
                            *candidate_uniform=0;*candidate_visual_duplicates=0;*candidate_effect_saturation=0;
                            *candidate_glsl_errors=0;
                            *candidate_render_errors=0;
                            let key=(*resource_discovery,*min_wire_connections,*max_wire_connections);
                            // Validate/persist the ledger before removing the
                            // checkpoint. Only an explicitly successful reset
                            // can replace the persistent total with zero.
                            let result=discovery_totals.reset_with_checkpoint(key,||
                                maker_discovery::ProductionEnumeration::reset_checkpoint_for_scope(key.1,key.2,key.0));
                            match result{
                                Ok(())=>{
                                    let notice=maker_text("maker.audit.reset_complete", "Enumeration reset for {0}–{1} wire connections. Click Start Discovery to begin again; other checkpoints and thumbnails are preserved.").replace("{0}", &(*min_wire_connections).to_string()).replace("{1}", &(*max_wire_connections).to_string());
                                    // A parked search for this same scope/range
                                    // must not later rewrite the old checkpoint.
                                    for tab in inactive_tabs.iter_mut().filter(|tab|tab.connection_search.as_ref().is_some_and(|s|
                                        (s.scope,s.min_wire_connections,s.max_wire_connections)==key)){
                                        tab.connection_search=None;
                                        tab.candidate_jobs.clear();
                                        tab.candidate_epoch=tab.candidate_epoch.wrapping_add(1);
                                        tab.candidate_base=None;
                                        tab.candidate_notice=notice.clone();
                                    }
                                    *candidate_notice=notice;
                                },
                                Err(error)=>*candidate_notice=maker_text("maker.audit.reset_failed", "Enumeration reset failed: {0}").replace("{0}", &(error).to_string()),
                            }
                            *reset_enumeration_confirm=false;
                        }
                    });
                });
            }
            if let Some(browser)=project_dialog.as_mut() {
                let mut close=false;
                let mut completed:Option<(std::path::PathBuf,Option<Graph>)>=None;
                egui::Window::new(if browser.save{maker_text("maker.audit.save_dialog", "Save Maker Project")}else{maker_text("maker.audit.open_dialog", "Open Maker Project")})
                    .id(egui::Id::new("maker_project_file_browser"))
                    // The Inspector and scrollbar widgets intentionally use Foreground
                    // layers to prevent node hit-test interception. The project browser
                    // must share that order and be raised after those controls, or they
                    // will be painted over its window and receive its pointer events.
                    .order(egui::Order::Foreground)
                    .collapsible(false).resizable(true).default_width(650.0).min_width(480.0)
                    .show(ctx,|ui|{
                        ui.label(maker_text("maker.ui.d6c8c9bfb989", "Browse to a folder, select a .smprj project, or enter a filename."));
                        ui.horizontal(|ui|{
                            if ui.button(maker_text("maker.ui.3a78695388b3", "Home")).clicked(){if let Ok(p)=maker_projects_dir(){browser.change_directory(p);}}
                            if ui.button(maker_text("maker.ui.55490a4bf3a8", "Up")).clicked(){if let Some(p)=browser.directory.parent(){browser.change_directory(p.to_path_buf());}}
                            if ui.button(maker_text("maker.ui.0e9161011702", "Refresh")).clicked(){browser.error=None;}
                        });
                        ui.horizontal(|ui|{
                            ui.label(maker_text("maker.ui.a6b3283eb666", "Folder:"));
                            let mut typed=browser.directory.to_string_lossy().into_owned();
                            let response=ui.add(egui::TextEdit::singleline(&mut typed).desired_width(f32::INFINITY));
                            let enter=response.lost_focus() && ui.input(|i|i.key_pressed(egui::Key::Enter));
                            if ui.button(maker_text("maker.ui.6cc8519b9158", "Go")).clicked() || enter {
                                browser.change_directory(std::path::PathBuf::from(typed));
                            }
                        });
                        ui.separator();
                        let mut open_on_double_click = false;
                        match maker_browser_entries(&browser.directory){
                            Ok(entries)=>{
                                egui::ScrollArea::vertical().max_height(310.0).show(ui,|ui|{
                                    for (name,is_dir) in entries {
                                        let label=if is_dir{maker_text("maker.audit.folder_label", "[Folder] {0}").replace("{0}", &name)}else{name.clone()};
                                        let selected=!is_dir && browser.filename==name;
                                        let response=ui.selectable_label(selected,label);
                                        if response.clicked(){
                                            if is_dir{browser.change_directory(browser.directory.join(&name));}
                                            else{browser.filename=name.clone();browser.overwrite=None;browser.error=None;}
                                        }
                                        if response.double_clicked() && !is_dir {
                                            browser.filename=name;
                                            browser.overwrite=None;
                                            browser.error=None;
                                            // Opening a file uses the same validation and loading path as Open.
                                            // Save dialogs keep their explicit confirmation/overwrite workflow.
                                            if !browser.save { open_on_double_click = true; }
                                        }
                                    }
                                });
                            }
                            Err(e)=>{ui.colored_label(egui::Color32::LIGHT_RED,maker_text("maker.dynamic.25", "Cannot list folder: {0}").replace("{0}", &(e).to_string()));}
                        }
                        ui.separator();
                        ui.horizontal(|ui|{
                            ui.label(maker_text("maker.ui.89bc8683aec1", "File name:"));
                            ui.add(egui::TextEdit::singleline(&mut browser.filename).desired_width(400.0));
                        });
                        if let Some(path)=browser.overwrite.clone(){
                            ui.colored_label(egui::Color32::YELLOW,maker_text("maker.audit.overwrite", "Overwrite existing project {0}?").replace("{0}", &(path.display()).to_string()));
                            ui.horizontal(|ui|{
                                if ui.button(maker_text("maker.ui.421c37653ead", "Confirm Overwrite")).clicked(){
                                    match maker_save_project(graph,&path){
                                        Ok(())=>completed=Some((path,None)),
                                        Err(e)=>browser.error=Some(maker_text("maker.dynamic.19", "Save failed: {0}").replace("{0}", &(e).to_string())),
                                    }
                                }
                                if ui.button(maker_text("maker.ui.7f6c3da9dbde", "Keep Existing")).clicked(){browser.overwrite=None;}
                            });
                        }else{
                            ui.horizontal(|ui|{
                                let open_button_clicked = ui.button(if browser.save{maker_text("maker.ui.1509f561f241", "Save")}else{maker_text("maker.ui.ed077f3d8125", "Open")}).clicked();
                                if open_button_clicked || open_on_double_click {
                                    match browser.selected_path(){
                                        Ok(path)=>{
                                            if browser.save {
                                                if path.exists(){browser.overwrite=Some(path);}
                                                else {match maker_save_project(graph,&path){
                                                    Ok(())=>completed=Some((path,None)),
                                                    Err(e)=>browser.error=Some(maker_text("maker.dynamic.19", "Save failed: {0}").replace("{0}", &(e).to_string())),
                                                }}
                                            }else{
                                                match maker_load_project(&path){
                                                    Ok(loaded)=>completed=Some((path,Some(loaded))),
                                                    Err(e)=>browser.error=Some(maker_text("maker.dynamic.20", "Open failed: {0}").replace("{0}", &(e).to_string())),
                                                }
                                            }
                                        }
                                        Err(e)=>browser.error=Some(e),
                                    }
                                }
                                if ui.button(maker_text("maker.ui.19766ed6ccb2", "Cancel")).clicked(){close=true;}
                            });
                        }
                        if let Some(e)=&browser.error{ui.colored_label(egui::Color32::LIGHT_RED,e);}
                    });
                let did_complete=completed.is_some();
                if let Some((path,loaded))=completed {
                    let was_open=loaded.is_some();
                    if let Some(loaded)=loaded {
                        requested_open_project=Some((path.clone(),loaded));
                        *status=maker_text("maker.dynamic.30", "Opening project {0}").replace("{0}", &(path.display()).to_string());
                    }else{
                        *saved_graph_snapshot=crate::maker::project_edit_snapshot(graph);
                        if *thumbnail_workspace { saved_thumbnail_this_frame=true; }
                        *thumbnail_workspace=false;
                        *thumbnail_hash=None;*thumbnail_plan_link=None;
                        *status=maker_project_saved_status(&path,recent_projects);
                        if let Some(action)=after_save_action.take(){*pending_menu_command=Some(action);}
                    }
                    if !was_open {*project_name=path.file_stem().and_then(|s|s.to_str()).unwrap_or("Untitled").to_owned();}
                    if !was_open {*project_path=Some(path);}
                    close=true;
                }
                if close{
                    if !did_complete { if *after_save_action==Some("close_all") {*close_all_running=false;} *after_save_action=None; }
                    *project_dialog=None;
                }
            }
            // Size the dock from the longest displayed module label, including the
            // "+ " prefix. All category buttons share this single width.
            let library_button_width = {
                let font_id = egui::TextStyle::Button.resolve(&ctx.style());
                let painter = ctx.debug_painter();
                maker_library::get().modules.values()
                    .map(|module| {
                        let label = format!("+ {}", module.name);
                        painter.layout_no_wrap(label, font_id.clone(), egui::Color32::WHITE).size().x
                    })
                    .fold(0.0_f32, f32::max)
                    + 24.0 // Button horizontal padding.
            };
            // Category indentation, panel margins and a little breathing room.
            let pinpoint_column_width = 25.0_f32;
            let library_dock_width = library_button_width + pinpoint_column_width + 48.0;
            if *delete_project_confirm {
                egui::Window::new(maker_text("maker.ui.7c883d43d338", "Delete Maker Project")).collapsible(false).resizable(false).show(ctx,|ui|{
                    if let Some(path)=project_path.clone(){
                        ui.label(maker_text("maker.interface4.16", "Permanently delete project file {0}?").replace("{0}", &(path.display()).to_string()));
                        ui.label(maker_text("maker.ui.c203874718f9", "The current graph will remain open."));
                        ui.horizontal(|ui|{
                            if ui.button(maker_text("maker.ui.862996056422", "Delete Project")).clicked(){
                                match std::fs::remove_file(&path) {
                                    Ok(())=>{*status=maker_text("maker.dynamic.32", "Deleted project {0}").replace("{0}", &(path.display()).to_string());*project_path=None;*project_name="Untitled".into();},
                                    Err(e)=>*status=maker_text("maker.dynamic.21", "Delete failed: {0}").replace("{0}", &(e).to_string()),
                                }
                                *delete_project_confirm=false;
                            }
                            if ui.button(maker_text("maker.ui.19766ed6ccb2", "Cancel")).clicked(){*delete_project_confirm=false;}
                        });
                    }else{*delete_project_confirm=false;}
                });
            }
            egui::TopBottomPanel::bottom("maker_footer").show(ctx,|ui|{
                ui.horizontal_wrapped(|ui|{
                    let display_name = if project_path.is_none() && project_name.as_str() == "Untitled" {
                        maker_text("maker.audit.untitled_project", "Untitled")
                    } else {
                        project_name.to_string()
                    };
                    ui.label(format!("{}.smprj",display_name));ui.separator();
                    ui.label(maker_text("maker.audit.footer_batch", "Batch 07 · field traversal + anchored parameter editor"));ui.separator();
                    ui.label(maker_text("maker.dynamic.35", "Nodes: {0} / Connections: {1}").replace("{0}", &(graph.nodes.len()).to_string()).replace("{1}", &(graph.connections.len()).to_string()));ui.separator();
                    ui.monospace(maker_text("maker.audit.zoom", "Zoom: {0}%").replace("{0}", &format!("{:.0}", *canvas_zoom * 100.0)))
                        .on_hover_text(maker_text("maker.interface4.1", "Current Node Graph viewport zoom (100% = actual graph scale)"));
                    ui.separator();
                    // Graph coordinates use logical graph pixels: they are stable
                    // across viewport zoom and SDL display scaling. The cursor
                    // is reported only while it is inside the graph canvas.
                    if canvas_rect.is_positive() && canvas_rect.contains(pointer_position) {
                        let graph_position=(pointer_position-canvas_rect.min-*canvas_pan)/ *canvas_zoom;
                        ui.monospace(maker_text("maker.audit.cursor_position", "Cursor X: {0}  Y: {1} px").replace("{0}", &format!("{:.0}",graph_position.x)).replace("{1}", &format!("{:.0}",graph_position.y)));
                    } else {
                        ui.monospace(maker_text("maker.audit.cursor_absent", "Cursor X: —  Y: — px"));
                    }
                    ui.separator();
                    // Workspace extents, not the bounding box of placed nodes:
                    // users can scroll into empty space and extend these limits.
                    let graph_width=(workspace_max[0]-workspace_min[0]).max(0.0);
                    let graph_height=(workspace_max[1]-workspace_min[1]).max(0.0);
                    ui.monospace(maker_text("maker.audit.graph_dimensions", "Graph X: {0}  Y: {1} px").replace("{0}", &format!("{:.0}",graph_width)).replace("{1}", &format!("{:.0}",graph_height)))
                        .on_hover_text(maker_text("maker.interface4.2", "Current expandable graph workspace width × height in logical graph pixels; expands as you navigate"));
                    ui.separator();
                    if let Some(message)=optimization.dialog_open().then(||optimization.progress_text()).flatten(){
                        ui.label(message);
                    }
                    else if let Some(e)=compile_error{ui.colored_label(egui::Color32::LIGHT_RED,maker_text("maker.audit.preview_glsl", "GLSL: {0}").replace("{0}", &e.to_string()));}
                    else if let Some(warning)=resolution_warning{ui.colored_label(egui::Color32::from_rgb(255,190,70),warning);}
                    else{ui.label(status.as_str());}
                });
            });
            let library = maker_library::get();
            let library_module_count = library.modules.values().filter(|module| !module.terminal).count();
            let random_cap = library_module_count.saturating_mul(3) / 10;
            let mut available_bulk_modules = 0;
            egui::SidePanel::left("maker_library")
                .resizable(false)
                .default_width(library_dock_width)
                .min_width(library_dock_width)
                .max_width(library_dock_width)
                .show(ctx,|ui|{
                ui.heading("Screenshaver Maker");
                ui.label(egui::RichText::new(maker_text("maker.module_library", "Module Library")).heading());
                ui.separator();
                ui.horizontal(|ui|{
                    ui.small(maker_text("maker.interface4.19", "Modules: {0}").replace("{0}", &library_module_count.to_string()));
                });
                // Both bulk actions use the same pool of missing modules.
                let represented: std::collections::HashSet<_> = graph.nodes.iter()
                    .map(|node| node.module_id.as_str()).collect();
                let mut modules: Vec<_> = library.modules.values()
                    .filter(|module| !module.terminal && module.id != "screenshaver.test.universal_test")
                    .filter(|module| !represented.contains(module.id.as_str()))
                    .map(|module| module.id.as_str())
                    .collect();
                available_bulk_modules = modules.len();
                let random_maximum = random_cap.min(available_bulk_modules);
                if *library_next_random_count == 0 {
                    *library_next_random_count = roll_library_random_count(random_maximum, 0);
                }
                let can_add_modules = available_bulk_modules > 0
                    && (!*library_add_random
                        || (MIN_RANDOM_MODULES..=random_maximum).contains(library_next_random_count));
                let add = ui.horizontal(|ui| {
                    let add = ui.add_enabled(can_add_modules, egui::Button::new(
                        maker_text("maker.library.add.button", "+ Add")))
                        .on_hover_text(maker_text("maker.ui.f840e5b2e31e", "Add missing modules (excluding Universal Test) without connecting wires"))
                        .clicked();
                    let all = maker_text("maker.library.add.all", "All");
                    let random = maker_text("maker.library.add.random", "{0} Random")
                        .replace("{0}", &library_next_random_count.to_string());
                    egui::ComboBox::from_id_salt("maker_library_add_mode")
                        .width(105.0)
                        .selected_text(if *library_add_random { random.as_str() } else { all.as_str() })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(library_add_random, false, all.as_str());
                            ui.selectable_value(library_add_random, true, random.as_str());
                        });
                    ui.label(maker_text("maker.library.add.suffix", "Modules to Node Graph"));
                    add
                }).inner;
                if add {
                    if *library_add_random {
                        let random = RandomState::new();
                        modules.sort_by_cached_key(|id| random.hash_one(*id));
                        modules.truncate(*library_next_random_count);
                    }
                    let previous = graph.clone();
                    let mut added=0usize;
                    for module_id in modules {
                        let index=graph.nodes.len().saturating_sub(1);
                        let col=index%4;
                        let row=index/4;
                        if graph.add(module_id,[40.0+col as f32*265.0,40.0+row as f32*200.0]).is_ok(){added+=1;}
                    }
                    available_bulk_modules -= added;
                    *selected=None;*parameter_popup=None;*pending=None;*dragging_wire=None;
                    if added > 0 {
                        edit_history.push(EditAction::AddModules, EditState::Graph { previous, orphan_pending: *orphan_restore_pending });
                    }
                    routes.clear();*orphan_restore_pending=false;
                    candidates.clear();*candidate_epoch=candidate_epoch.wrapping_add(1);candidate_jobs.clear();*connection_search=None;*candidate_base=None;
                    candidate_undo.clear();*candidate_selected=None;candidate_notice.clear();
                    *status=maker_text("maker.audit.added_bulk", "Added {0} modules without connections").replace("{0}", &added.to_string());
                }
                // Search is a temporary view: category expansion state is never changed
                // by entering, editing, or clearing the query.
                ui.horizontal(|ui| {
                    let available = (ui.available_width() - 24.0).max(80.0);
                    ui.add_sized([available, ui.spacing().interact_size.y],
                        egui::TextEdit::singleline(library_search).hint_text(maker_text("maker.ui.6919d5ac6e19", "Search modules...")));
                    if ui.add_enabled(!library_search.is_empty(), egui::Button::new("✕"))
                        .on_hover_text(maker_text("maker.ui.3b7ea51793e9", "Clear search")).clicked() {
                        library_search.clear();
                    }
                });
                ui.checkbox(library_feedback_only, maker_text("maker.library.show_multi_pass_only", "Show Multi-Pass Modules Only"));
                let search_term=library_search.trim().to_lowercase();
                let searching=*library_feedback_only || !search_term.is_empty();
                ui.add_enabled_ui(!searching, |ui| {
                ui.horizontal(|ui|{
                    if ui.small_button(maker_text("maker.interface4.3", "Expand All")).clicked(){
                        for category in maker_library::get().categories.values(){
                            library_expanded.insert(category.clone(),true);
                        }
                        library_expanded.insert("third-party".to_owned(),true);
                    }
                    if ui.small_button(maker_text("maker.interface4.4", "Contract All")).clicked(){
                        for category in maker_library::get().categories.values(){
                            library_expanded.insert(category.clone(),false);
                        }
                        library_expanded.insert("third-party".to_owned(),false);
                    }
                });
                }); // Preserve expansion settings while search is active.
                ui.small(maker_text("maker.interface4.5", "Add nodes to the graph:"));
                // Keep the category list scrollable within the library panel.
                // Without a ScrollArea, lower categories can be clipped and
                // their buttons cannot receive pointer input.
                egui::ScrollArea::vertical()
                    .id_source("maker_library_categories_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                // Group by the actual directory of each .smmod definition.
                // Sort categories and visible module names independently.
                let library=maker_library::get();
                let mut grouped:BTreeMap<String,Vec<&Module>>=BTreeMap::new();
                for module in library.modules.values(){
                    if *library_feedback_only && !crate::maker_compiler::is_multipass_module(&module.id) {continue}
                    if searching && !module.name.to_lowercase().contains(&search_term) {continue}
                    if module.terminal {continue}
                    let category=library.categories.get(&module.id).map(String::as_str).unwrap_or("Other");
                    grouped.entry(category.to_owned()).or_default().push(module);
                }
                // Project-local unresolved definitions remain discoverable even when their
                // .smmod file is missing or invalid. They are not addable modules.
                for node in &graph.nodes {
                    if *library_feedback_only || !node.unresolved(){continue}
                    if searching && !node.display_name().to_lowercase().contains(&search_term)
                        && !node.module_id.to_lowercase().contains(&search_term){continue}
                    let category="Unresolved".to_owned();
                    let list=grouped.entry(category).or_default();
                    if !list.iter().any(|m|m.id==node.module_id){list.push(node.definition());}
                }
                // Advertise community module support even when no local modules are installed.
                if !*library_feedback_only { grouped.entry("third-party".to_owned()).or_default(); }
                // Size all category headers to the longest category caption,
                // independent of the module-button and dock widths.
                let category_header_font = egui::TextStyle::Button.resolve(ui.style());
                let category_header_width = grouped.keys().map(|category| {
                    let display = maker_category_name(category);
                    ["▶", "▼"].iter().map(|arrow| {
                        ui.painter().layout_no_wrap(
                            format!("{} {}", arrow, display),
                            category_header_font.clone(),
                            egui::Color32::WHITE,
                        ).size().x
                    }).fold(0.0_f32, f32::max)
                }).fold(0.0_f32, f32::max) + 24.0;
                let mut category_bulk_add=None;
                for (category,modules) in &mut grouped {
                    modules.sort_by(|a,b|a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(||a.id.cmp(&b.id)));
                    // Display capitalization does not change category paths or IDs.
                    let display = maker_category_name(category);
                    let stored_expanded=library_expanded.entry(category.clone()).or_insert(false);
                    let expanded=searching || *stored_expanded;
                    // The category header and its module buttons share one palette entry.
                    let category_color = if category == "Unresolved" {
                        egui::Color32::from_rgb(235, 20, 35)
                    } else {
                        maker_category_color(category)
                    };
                    let header_text = format!("{} {}", if expanded {"▼"} else {"▶"}, display);
                    // Use an empty native button and paint its caption at a fixed left inset.
                    // This avoids egui's default centered Button text alignment while
                    // preserving the uniform header width and native button interaction.
                    let header_response = ui.add_sized(
                        [category_header_width, ui.spacing().interact_size.y],
                        egui::Button::new("").fill(category_color),
                    );
                    ui.painter().text(
                        header_response.rect.left_center() + egui::vec2(8.0, 0.0),
                        egui::Align2::LEFT_CENTER,
                        header_text,
                        egui::TextStyle::Button.resolve(ui.style()),
                        maker_category_foreground(category),
                    );
                    if header_response.clicked() && !searching {*stored_expanded=!*stored_expanded;}
                    // Use the complete catalog, not the search-filtered category list.
                    let category_count=if category=="Unresolved" {
                        graph.nodes.iter().filter(|n|n.unresolved())
                            .map(|n|n.module_id.as_str()).collect::<std::collections::HashSet<_>>().len()
                    } else {
                        library.modules.values().filter(|m|!m.terminal &&
                            library.categories.get(&m.id).map(String::as_str).unwrap_or("Other")==category.as_str()).count()
                    };
                    let header_response=header_response.on_hover_ui(|ui|{
                        ui.set_max_width(350.0);
                        ui.strong(&display);
                        ui.label(maker_text("maker.dynamic.36", "Modules: {0}").replace("{0}", &(category_count).to_string()));
                        ui.separator();
                        ui.label(maker_category_description(category));
                    });
                    let mut add_category=false;
                    let represented:std::collections::HashSet<&str>=graph.nodes.iter().map(|n|n.module_id.as_str()).collect();
                    let mut modules_to_add:Vec<String>=library.modules.values()
                        .filter(|m|!m.terminal && m.id!="screenshaver.test.universal_test")
                        .filter(|m|library.categories.get(&m.id).map(String::as_str).unwrap_or("Other")==category.as_str())
                        .filter(|m|!represented.contains(m.id.as_str()))
                        .map(|m|m.id.clone()).collect();
                    modules_to_add.sort();
                    header_response.context_menu(|ui|{
                        if ui.add_enabled(!modules_to_add.is_empty(),egui::Button::new(
                            maker_text("maker.detail.add_category", "Add all {0} modules to Node Graph").replace("{0}", &display))).clicked(){
                            add_category=true;
                            ui.close_menu();
                        }
                    });
                    if add_category {category_bulk_add=Some((display.clone(),modules_to_add));}
                    if expanded {ui.indent(("maker_library_category",category.as_str()),|ui|{
                        if category == "third-party" && modules.is_empty() {
                            ui.small(maker_text("maker.ui.4c682ef8e53f", "No third-party modules installed"));
                        }
                        for module in modules.iter().copied(){
                    // Each category owns its own aligned pinpoint column. The
                    // indicator is interactive only when this type is in the graph.
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        let occurrences: Vec<NodeId> = graph.nodes.iter()
                            .filter(|node| node.module_id == module.id)
                            .map(|node| node.id).collect();
                        let is_unresolved=graph.nodes.iter().any(|n|n.module_id==module.id&&n.unresolved());
                        if occurrences.is_empty() {
                            ui.allocate_exact_size(
                                egui::vec2(pinpoint_column_width, ui.spacing().interact_size.y),
                                egui::Sense::hover());
                        } else {
                            // Draw the pinpoint indicator ourselves instead of relying on
                            // emoji fonts, whose glyph colors vary by platform/theme.
                            let (indicator_rect, check) = ui.allocate_exact_size(
                                egui::vec2(pinpoint_column_width, ui.spacing().interact_size.y),
                                egui::Sense::click(),
                            );
                            let check = check.on_hover_text(maker_text("maker.audit.locate_module", "Locate {0} in graph (instances: {1})").replace("{0}", &module.name).replace("{1}", &occurrences.len().to_string()));
                            let side = 16.0_f32.min(indicator_rect.width()).min(indicator_rect.height());
                            let square = egui::Rect::from_center_size(
                                indicator_rect.center(), egui::vec2(side, side),
                            );
                            let indicator_color=if is_unresolved {
                                if check.hovered(){egui::Color32::from_rgb(225,62,62)}else{egui::Color32::from_rgb(190,35,35)}
                            }else if check.hovered(){egui::Color32::from_rgb(34,185,68)}
                            else{egui::Color32::from_rgb(24,155,52)};
                            ui.painter().rect_filled(square, 3.0, indicator_color);
                            let p = |x: f32, y: f32| {
                                square.min + egui::vec2(x * side, y * side)
                            };
                            let stroke = egui::Stroke::new(2.0, egui::Color32::WHITE);
                            if is_unresolved {
                                ui.painter().line_segment([p(0.27,0.27),p(0.73,0.73)],stroke);
                                ui.painter().line_segment([p(0.73,0.27),p(0.27,0.73)],stroke);
                            }else{
                                ui.painter().line_segment([p(0.22, 0.52), p(0.43, 0.73)], stroke);
                                ui.painter().line_segment([p(0.43, 0.73), p(0.80, 0.29)], stroke);
                            }
                            if check.clicked() {
                                let previous = pinpoint_next.get(&module.id).copied();
                                let target = previous.and_then(|id| occurrences.iter().copied().find(|next| *next > id))
                                    .unwrap_or(occurrences[0]);
                                pinpoint_next.insert(module.id.clone(), target);
                                *pinpoint_target = Some(target);
                                *pinpoint_pulse = Some((target, Instant::now()));
                                *selected = Some(target);
                                *status = maker_text("maker.audit.located_module", "Located {0} #{1} (instances: {2})").replace("{0}", &module.name).replace("{1}", &target.to_string()).replace("{2}", &occurrences.len().to_string());
                            }
                        }
                        // Reuse the node-header palette so library and graph match.
                        let add_response = ui.add_sized(
                            [library_button_width, ui.spacing().interact_size.y],
                            egui::Button::new("").fill(node_header_color(module)),
                        ).on_hover_ui(|ui| {
                            ui.set_max_width(350.0);
                            if is_unresolved {
                                ui.strong(maker_text("maker.audit.unknown_module", "{0} (unknown)").replace("{0}", &module.name));
                                ui.label(maker_text("maker.audit.module_id", "Module ID: {0}").replace("{0}", &module.id));
                                ui.colored_label(egui::Color32::LIGHT_RED,maker_text("maker.audit.missing_module", "Module definition missing or invalid; saved graph data retained"));
                            }else{module_library_tooltip(ui, module);}
                        });
                        ui.painter().text(
                            add_response.rect.left_center() + egui::vec2(8.0, 0.0),
                            egui::Align2::LEFT_CENTER,
                            format!("{} {}",if is_unresolved {"!"}else{"+"},module.name),
                            egui::TextStyle::Button.resolve(ui.style()),
                            node_header_foreground(module),
                        );
                    if add_response.clicked() && !is_unresolved{
                        let count=graph.nodes.len();
                        let previous = graph.clone();
                        match graph.add(&module.id,[80.0+(count%3) as f32*45.0,180.0+(count%4) as f32*42.0]){
                            Ok(id)=>{
                                edit_history.push(EditAction::AddModule, EditState::Graph { previous, orphan_pending: *orphan_restore_pending });
                                *selected=Some(id);*status=maker_text("maker.audit.module_added", "Added {0} #{1}").replace("{0}", &module.name).replace("{1}", &id.to_string());},
                            Err(e)=>*status=e,
                        }
                    }
                    }); // module row
                        }
                    });}
                }
                if let Some((display,modules))=category_bulk_add {
                    let previous = graph.clone();
                    let mut added=0usize;
                    for module_id in modules {
                        let index=graph.nodes.len().saturating_sub(1);
                        let col=index%4;
                        let row=index/4;
                        if graph.add(&module_id,[40.0+col as f32*265.0,40.0+row as f32*200.0]).is_ok(){added+=1;}
                    }
                    *selected=None;*parameter_popup=None;*pending=None;*dragging_wire=None;
                    if added > 0 {
                        edit_history.push(EditAction::AddModules, EditState::Graph { previous, orphan_pending: *orphan_restore_pending });
                    }
                    routes.clear();*orphan_restore_pending=false;
                    candidates.clear();*candidate_epoch=candidate_epoch.wrapping_add(1);candidate_jobs.clear();*connection_search=None;*candidate_base=None;
                    candidate_undo.clear();*candidate_selected=None;candidate_notice.clear();
                    *status=maker_text("maker.audit.added_category", "Added {0} {1} modules without connections").replace("{0}", &added.to_string()).replace("{1}", &display);
                }
                    }); // category scroll area
                ui.separator();ui.small(maker_text("maker.interface4.6", "Drag from an output port to a compatible input, or click output then input. Outputs support fan-out; each input has one source."));
                if let Some((id,port))=*pending{ui.label(maker_text("maker.audit.connection_source", "Source: node #{0}, port {1}").replace("{0}", &id.to_string()).replace("{1}", &port.to_string()));if ui.button(maker_text("maker.ui.404cc165561c", "Cancel connection")).clicked(){*pending=None;*dragging_wire=None;}}
            });
            if let Some(action)=*unsaved_action {
                egui::Window::new(maker_text("maker.ui.40a5f2e34ddb", "Unsaved Project Changes"))
                    .id(egui::Id::new("maker_unsaved_changes"))
                    .order(egui::Order::Foreground)
                    .collapsible(false).resizable(false).default_width(390.0)
                    .anchor(egui::Align2::CENTER_CENTER,egui::Vec2::ZERO)
                    .show(ctx,|ui|{
                        ui.label(maker_text("maker.interface4.17", "Save changes to {0}.smprj before continuing?").replace("{0}", &(project_name).to_string()));
                        ui.label(maker_text("maker.ui.84d7179bd149", "Discard will lose changes made since the last save."));
                        ui.horizontal(|ui|{
                            if ui.button(maker_text("maker.ui.1509f561f241", "Save")).clicked(){
                                *unsaved_action=None;
                                *after_save_action=Some(action);
                                if project_path.is_some(){*pending_menu_command=Some("save");}
                                else {*project_dialog=Some(MakerProjectBrowser::open(true,None,thumbnail_hash.as_deref().unwrap_or(project_name)));}
                            }
                            if ui.button(maker_text("maker.ui.eb1a70e39274", "Discard")).clicked(){
                                *unsaved_action=None;
                                // Close All owns its own sequential state machine.
                                // Do not requeue it through the File command handler:
                                // that handler consumes discard_approved before
                                // advance_close_all() can close this project.
                                if action != "close_all" {
                                    *pending_menu_command=Some(action);
                                }
                                // One-shot bypass: the graph remains dirty until the
                                // chosen action actually completes.
                                *discard_approved=Some(action);
                            }
                            if ui.button(maker_text("maker.ui.19766ed6ccb2", "Cancel")).clicked(){*unsaved_action=None; if action=="close_all" {*close_all_running=false;} }
                        });
                    });
            }
            if let Some((directory,filename,confirm_overwrite,curator,clipboard,export_format))=glsl_export_dialog.as_mut(){
                let mut close_export=false;
                egui::Window::new(if *clipboard {maker_text("maker.ui.7270e832648c", "Export GLSL Code")} else {maker_text("maker.ui.5ded6911f332", "Export GLSL File")})
                    .id(egui::Id::new("maker_export_glsl"))
                    .order(egui::Order::Foreground)
                    .collapsible(false).resizable(false).default_width(440.0)
                    .anchor(egui::Align2::CENTER_CENTER,egui::Vec2::ZERO)
                    .show(ctx,|ui|{
                        ui.label(maker_text("maker.ui.565961f0a9b3", "Export the current Node Graph as a GLSL shader:"));
                        let previous_format=*export_format;
                        ui.label(maker_text("maker.ui.d2a7bc1f0427", "Export format:"));
                        for target in ExportFormat::ALL {
                            ui.radio_value(export_format, target, target.label());
                        }
                        let extension=crate::maker_compiler::export_extension(graph,*export_format);
                        if previous_format!=*export_format {
                            *confirm_overwrite=false;
                            if !*clipboard {
                                let path=std::path::Path::new(filename.as_str());
                                *filename=path.with_extension(extension).to_string_lossy().into_owned();
                            }
                        }
                        let sandbox_notice = (*export_format == ExportFormat::Sandbox)
                            .then(|| crate::maker_compiler::sandbox_export_notice(graph))
                            .flatten();
                        if let Some(notice) = &sandbox_notice {
                            ui.colored_label(ui.visuals().warn_fg_color, notice);
                        }
                        if sandbox_notice.is_none() && *export_format!=ExportFormat::Native {
                            ui.label(maker_text("maker.ui.d53c33d74945", "External host compatibility depends on GLSL features; not yet runtime verified."));
                        }
                        if graph.optimization_plan.is_some() && *export_format!=ExportFormat::Native {
                            ui.small(maker_text("maker.optimize.portable","Third-party export retains its original format-specific compiler path."));
                        }

                        if !*clipboard {
                        ui.label(maker_text("maker.ui.01315e14a32c", "Export directory:"));
                        if ui.add(egui::TextEdit::singleline(directory).desired_width(410.0)).changed(){
                            *confirm_overwrite=false;
                        }
                        ui.label(maker_text("maker.ui.8b30574455fb", "Filename:"));
                        if ui.add(egui::TextEdit::singleline(filename).desired_width(410.0)).changed(){
                            *confirm_overwrite=false;
                        }
                        }
                        ui.label(maker_text("maker.ui.5c930994b935", "Curated by:"));
                        ui.add(egui::TextEdit::singleline(curator).desired_width(410.0));
                        ui.label(maker_text("maker.ui.736051260a19", "Optional composition attribution."));
                        if *confirm_overwrite {
                            ui.colored_label(egui::Color32::YELLOW,maker_text("maker.audit.replace_file", "File exists. Replace it?"));
                        }
                        ui.horizontal(|ui|{
                            let action = if *clipboard {maker_text("maker.ui.901b77e56d66", "Copy GLSL")} else if *confirm_overwrite {maker_text("maker.ui.421c37653ead", "Confirm Overwrite")} else {maker_text("maker.ui.3664895579f0", "Export")};
                            if ui.add_enabled(sandbox_notice.is_none(), egui::Button::new(action)).clicked(){
                                if *clipboard {
                                    match crate::maker_compiler::fragment_source_for_export(graph,curator,*export_format){
                                        Ok(source)=>{
                                            *pending_clipboard=Some(source);
                                            *pending_clipboard_is_glsl=true;
                                            *last_glsl_curator=curator.clone();
                                            *status=maker_text("maker.dynamic.14", "Copying active project GLSL to clipboard");
                                            close_export=true;
                                        }
                                        Err(e)=>*status=maker_text("maker.dynamic.22", "GLSL generation failed: {0}").replace("{0}", &(e).to_string()),
                                    }
                                }else{
                                let name=filename.trim();
                                let dir=directory.trim();
                                let valid_name=!name.is_empty()
                                    && name!="." && name!=".."
                                    && !name.contains('/') && !name.contains('\\')
                                    && std::path::Path::new(name).extension().and_then(|v|v.to_str())==Some(extension);
                                let path=std::path::PathBuf::from(dir).join(name);
                                if dir.is_empty() {
                                    *status=maker_text("maker.dynamic.13", "Export directory cannot be empty");
                                }else if !valid_name {
                                    *status=maker_text("maker.audit.export_filename", "Export filename must be a .{0} filename without directory separators").replace("{0}", &extension);
                                }else if path.exists() && !*confirm_overwrite {
                                    *confirm_overwrite=true;
                                }else{
                                    match crate::maker_compiler::export_file(graph,curator,*export_format){
                                        Ok(source)=>{
                                            let result=(||->Result<(),String>{
                                                let parent=path.parent().ok_or_else(|| maker_text("maker.audit.bad_export_directory", "Invalid export directory"))?;
                                                std::fs::create_dir_all(parent).map_err(|e|e.to_string())?;
                                                std::fs::write(&path,&source).map_err(|e|e.to_string())
                                            })();
                                            match result {
                                                Ok(())=>{*last_glsl_curator=curator.clone();*status=maker_text("maker.dynamic.34", "Exported GLSL to {0}").replace("{0}", &(path.display()).to_string());close_export=true;},
                                                Err(e)=>*status=maker_text("maker.dynamic.23", "GLSL export failed: {0}").replace("{0}", &(e).to_string()),
                                            }
                                        }
                                        Err(e)=>*status=maker_text("maker.dynamic.22", "GLSL generation failed: {0}").replace("{0}", &(e).to_string()),
                                    }
                                }
                            }
                            }
                            if ui.button(maker_text("maker.ui.19766ed6ccb2", "Cancel")).clicked(){close_export=true;}
                        });
                    });
                if close_export {*glsl_export_dialog=None;}
            }
            // The dock is laid out first. The top menu panel therefore occupies
            // exactly the remaining region to its right, with no cached coordinates.
            egui::TopBottomPanel::top("maker_header")
                .frame(egui::Frame::none()
                    .fill(egui::Color32::from_gray(110))
                    .inner_margin(egui::Margin::symmetric(8, 3)))
                .show(ctx, |ui| {
                let mut command = pending_menu_command.take();
                // Menu controls must not share the Background hit-test order
                // with graph Areas. A node positioned mostly outside the canvas
                // can otherwise overlap the header's interaction region even
                // though its painted body is clipped to the canvas.
                //
                // Render only the compact menu bar in a Foreground Area. Do NOT
                // promote the entire TopBottomPanel: doing so paints its panel
                // background over the graph and dims node bodies.
                let menu_origin = ui.cursor().min;
                let menu_area = egui::Area::new(egui::Id::new("maker_header_menu_interaction"))
                    .order(egui::Order::Foreground)
                    .movable(false)
                    .fixed_pos(menu_origin)
                    .show(ctx, |menu_ui| {
                egui::menu::bar(menu_ui, |ui| {
                    // Display the native 22x22 artwork without scaling; the menu
                    // retains its existing compact header layout.
                    ui.add(egui::Image::new((menu_icon.id(), egui::vec2(22.0, 22.0))));
                    ui.add_space(4.0);
                    ui.menu_button(maker_text("maker.ui.50009ce1da4d", "File"), |ui| {
                        for (label, action, enabled) in [
                            (maker_text("maker.ui.1ca4aa68cfa5", "New Project    Ctrl+N"), "new", true),
                            (maker_text("maker.ui.4f0b83a3d94d", "Open Project    Ctrl+O"), "open", true),
                        ] {
                            if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                                command=Some(action);ui.close_menu();
                            }
                        }
                        ui.menu_button(maker_text("maker.ui.fc8a920f27dc", "Open Recent Project"), |ui| {
                            if recent_projects.is_empty(){ui.add_enabled(false,egui::Label::new(maker_text("maker.ui.091f4b8e2db6", "No recent projects")));}
                            for (index,path) in recent_projects.iter().enumerate(){
                                let label=format!("{}  {}",index+1,path.file_name().and_then(|n|n.to_str()).unwrap_or("Project"));
                                if ui.button(label).on_hover_text(path.display().to_string()).clicked(){
                                    command=Some(match index {0=>"recent_0",1=>"recent_1",2=>"recent_2",3=>"recent_3",4=>"recent_4",5=>"recent_5",6=>"recent_6",_=>"recent_7"});
                                    ui.close_menu();
                                }
                            }
                        });
                        for (label, action, enabled) in [
                            (maker_text("maker.ui.2379ba387695", "Save Project    Ctrl+S"), "save", true),
                            (maker_text("maker.ui.306b7af8bbad", "Save Project As    Ctrl+Shift+S"), "save_as", true),
                            (maker_text("maker.ui.68a403d673cc", "Close Project    Ctrl+C"), "close", has_active_project),
                            (maker_text("maker.ui.4178c18a6717", "Close All Projects    Ctrl+Shift+C"), "close_all", has_active_project),
                            (maker_text("maker.ui.989f61110446", "Delete Project    Ctrl+Shift+D"), "delete", project_path.is_some()),
                            (maker_text("maker.ui.9f4fb64396bd", "Export GLSL File    Ctrl+X"), "export_glsl", true),
                            (maker_text("maker.ui.40527b02838b", "Export GLSL Code    Ctrl+Shift+X"), "export_glsl_clipboard", true),
                            (maker_text("maker.mp4.title", "Export to MP4"), "export_mp4", has_active_project && mp4_export_dialog.is_none()),
                            (maker_text("maker.ui.783e4b239d4d", "Exit    Ctrl+Q"), "exit", true),
                        ] {
                            if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                                command = Some(action); ui.close_menu();
                            }
                        }
                    });
                    let _edit_menu=ui.menu_button(maker_text("maker.ui.464c4ffd019e", "Edit"), |ui| {
                        let random_maximum = random_cap.min(available_bulk_modules);
                        for (label, action, enabled) in [
                            (edit_history.label(false), "undo_edit", !edit_history.undo.is_empty()),
                            (edit_history.label(true), "redo_edit", !edit_history.redo.is_empty()),
                            (maker_text("maker.ui.f991560c865e", "Remove Orphan Modules    Ctrl+>"), "remove_orphans", !graph.orphan_ids().is_empty()),
                            (maker_text("maker.ui.4219a35f948c", "Optimize Routing    Ctrl+<"), "optimize", true),
                            (maker_text("maker.optimize.shader", "Optimize Shader"), "optimize_shader", can_optimize_project),
                            (maker_text("maker.ui.d677edf2fbd8", "Center Graph"), "center", true),
                            (maker_text("maker.ui.13ff8507f37b", "Clear Graph"), "clear", true),
                            (maker_text("maker.library.add.reset_random", "Reset Random Modules"), "reset_random_modules",
                                random_maximum >= MIN_RANDOM_MODULES
                                    && (random_maximum > MIN_RANDOM_MODULES
                                        || *library_next_random_count != MIN_RANDOM_MODULES)),
                        ] {
                            let shortcut = match action {
                                "undo_edit" => "Ctrl+Z",
                                "redo_edit" => "Ctrl+Y",
                                "center" => "Ctrl+G",
                                "clear" => "Ctrl+Shift+G",
                                "reset_random_modules" => "Ctrl+Shift+R",
                                _ => "",
                            };
                            let mut response = ui.add_enabled(enabled, egui::Button::new(label).shortcut_text(shortcut));
                            #[cfg(test)]
                            if action=="optimize_shader"{
                                ctx.data_mut(|d|{
                                    d.insert_temp(egui::Id::new("maker_test_project_optimize_menu"),response.rect);
                                    d.insert_temp(egui::Id::new("maker_test_project_optimize_enabled"),enabled);
                                });
                            }
                            if enabled && response.hovered() && matches!(action, "undo_edit" | "redo_edit") {
                                response = response.on_hover_text(edit_history.tooltip(action == "redo_edit", graph, *canvas_pan, *canvas_zoom));
                            }
                            if response.clicked() {
                                command = Some(action); ui.close_menu();
                            }
                        }
                    });
                    #[cfg(test)]
                    ctx.data_mut(|d|d.insert_temp(egui::Id::new("maker_test_edit_menu"),_edit_menu.response.rect));
                    ui.menu_button(maker_text("maker.ui.dcc839a4015c", "View"), |ui| {
                        for (label, action) in [
                            (maker_text("maker.ui.5878b56b18ae", "Zoom In    Ctrl++"), "zoom_in"),
                            (maker_text("maker.ui.66b2e2df3f0a", "Zoom Out    Ctrl+-"), "zoom_out"),
                            (maker_text("maker.ui.8e6e2216382b", "Reset Zoom (100%)    Ctrl+0"), "zoom_reset"),
                            (maker_text("maker.ui.bdfd3e23ab5c", "Zoom to Fit    Ctrl+Shift+F"), "zoom_fit"),
                        ] {
                            if ui.button(label).clicked() {
                                command = Some(action); ui.close_menu();
                            }
                        }
                    });
                    ui.menu_button(maker_text("maker.ui.ea93d6a262ec", "Tools"), |ui| {
                        for (label, action) in [
                            (maker_text("maker.ui.d4e9a8e12111", "Start Screenshaver"), "start_screenshaver"),
                            (maker_text("maker.ui.5149b043ada2", "Open Effects Manager"), "open_control_center"),
                        ] {
                            if ui.button(label).clicked() {
                                command = Some(action);
                                ui.close_menu();
                            }
                        }
                    });
                    ui.menu_button(maker_text("maker.help.menu", "Help"), |ui| {
                        if ui.button(maker_text("maker.help.about", "About")).clicked() {
                            *about_open = true;
                            ui.close_menu();
                        }
                    });
                });
                });
                // Keep the original header layout: the foreground menu is
                // independently rendered, so reserve its measured height in
                // the panel before laying out the project tabs beneath it.
                ui.allocate_space(egui::vec2(ui.available_width(), menu_area.response.rect.height()));
                ui.separator();
                ui.horizontal(|ui| {
                    // Keyboard focus belongs to the project rail, not the graph or text editors.
                    // Clicking a tab opts into Left/Right navigation until focus moves elsewhere.
                    let rail_focus_id = ui.make_persistent_id("maker_project_tab_keyboard_focus");
                    let rail_focused = ui.memory(|memory| memory.has_focus(rail_focus_id));
                    if rail_focused && has_active_project && requested_tab.is_none() {
                        let direction = ui.input(|input| {
                            if input.key_pressed(egui::Key::ArrowLeft) { -1_i32 }
                            else if input.key_pressed(egui::Key::ArrowRight) { 1_i32 }
                            else { 0_i32 }
                        });
                        if direction != 0 {
                            let next = if direction < 0 {
                                active_tab_index.checked_sub(1)
                            } else if active_tab_index + 1 < tab_labels.len() {
                                Some(active_tab_index + 1)
                            } else { None };
                            if let Some(index) = next {
                                // A grayed-out Thumbnail is not part of tab_labels.
                                requested_tab = Some(index);
                            }
                        }
                    }
                    // Fixed left-hand slot: never participates in horizontal scrolling.
                    if let Some(index) = thumbnail_tab_index {
                        if ui.selectable_label(index == active_tab_index, maker_text("maker.audit.thumbnail_tab", "Thumbnail")).clicked() {
                            requested_tab = Some(index);
                            ui.memory_mut(|memory| memory.request_focus(rail_focus_id));
                        }
                    } else {
                        ui.add_enabled(false, egui::SelectableLabel::new(false, "Thumbnail"));
                    }
                    // The Thumbnail workspace is fixed outside the scrolling tab rail.
                    // Give it the same independent close target as ordinary projects.
                    if let Some(index) = thumbnail_tab_index {
                        if ui.small_button("×").on_hover_text(maker_text("maker.ui.e51a4a69f2e9", "Close Thumbnail")).clicked() {
                            requested_close_tab_index = Some(index);
                        }
                    }
                    ui.separator();
                    // The scroll area clips the ordinary tabs but never paints a scrollbar
                    // over their labels. Arrow buttons navigate the same scroll offset.
                    let rail_width = (ui.available_width() - 78.0).max(48.0);
                    let step = 140.0_f32;
                    let left = ui.add_enabled(*project_tab_scroll_x > 0.5, egui::Button::new("◀"))
                        .on_hover_text(maker_text("maker.ui.25e660af494e", "Scroll project tabs left"));
                    if left.clicked() {
                        *project_tab_scroll_x = (*project_tab_scroll_x - step).max(0.0);
                    }
                    let mut max_scroll = 0.0_f32;
                    ui.allocate_ui_with_layout(
                        egui::vec2(rail_width, ui.spacing().interact_size.y),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let output = egui::ScrollArea::horizontal()
                                .id_source("maker_project_tab_scroll")
                                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                                .horizontal_scroll_offset(*project_tab_scroll_x)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        for (index, label) in tab_labels.iter().enumerate() {
                                            if Some(index) == thumbnail_tab_index { continue; }
                                            let title = if label.is_empty() { "Untitled" } else { label.as_str() };
                                            let response = ui.selectable_label(index == active_tab_index, title);
                                            if response.clicked() {
                                                requested_tab = Some(index);
                                                ui.memory_mut(|memory| memory.request_focus(rail_focus_id));
                                            }
                                            // A separate hit target closes this tab without treating the X as a selection click.
                                            // The existing close command handles dirty-state confirmation and Save/Discard/Cancel.
                                            if ui.small_button("×")
                                                .on_hover_text(maker_text("maker.interface4.18", "Close {0}").replace("{0}", &(title).to_string()))
                                                .clicked() {
                                                requested_close_tab_index = Some(index);
                                            }
                                            if index == active_tab_index && !ui.clip_rect().contains_rect(response.rect) {
                                                response.scroll_to_me(Some(egui::Align::Center));
                                            }
                                        }
                                        if !has_active_project { ui.label(maker_text("maker.ui.213778b10250", "No project open")); }
                                    });
                                });
                            max_scroll = (output.content_size.x - output.inner_rect.width()).max(0.0);
                            *project_tab_scroll_x = output.state.offset.x.clamp(0.0, max_scroll);
                        },
                    );
                    if ui.add_enabled(*project_tab_scroll_x < max_scroll - 0.5, egui::Button::new("▶"))
                        .on_hover_text(maker_text("maker.ui.c90cd9c39f20", "Scroll project tabs right")).clicked() {
                        *project_tab_scroll_x = (*project_tab_scroll_x + step).min(max_scroll);
                    }
                    if ui.small_button("+").on_hover_text(maker_text("maker.ui.aa523f9f2b6a", "New Project Tab")).clicked() {
                        requested_new_tab = true;
                    }
                });
                // While the confirmation is open, do not accept a second command.
                if unsaved_action.is_some(){command=None;}
                // Only graph-replacing or closing operations need the unsaved-work guard.
                // Compare persisted graph data, not revision counters (which also change
                // for transient operations and do not reliably represent file changes).
                if let Some(action)=command {
                    let destructive=matches!(action,"close"|"exit"|"clear");
                    let approved=*discard_approved==Some(action);
                    if approved {*discard_approved=None;}
                    if destructive && !approved && !*thumbnail_workspace && crate::maker::project_edit_snapshot(graph)!=*saved_graph_snapshot {
                        *unsaved_action=Some(action);
                        command=None;
                    }
                }
                match command {
                    Some("start_screenshaver")=>{*pending_tools_action=Some("start_screenshaver");}
                    Some("open_control_center")=>{*pending_tools_action=Some("open_control_center");}
                    Some("new")=>{requested_new_tab=true;}
                    Some("close_all")=>{requested_start_close_all=true;}
                    Some("close")=>{requested_close_tab=true;}
                    Some("open")=>*project_dialog=Some(MakerProjectBrowser::open(false,None,"Untitled")),
                    Some(action) if action.starts_with("recent_")=>{
                        if let Some(index)=action.strip_prefix("recent_").and_then(|n|n.parse::<usize>().ok()){
                            if let Some(path)=recent_projects.get(index).cloned(){
                                match maker_load_project(&path){
                                    Ok(loaded)=>{
                                        requested_open_project=Some((path.clone(),loaded));
                                        *status=maker_text("maker.dynamic.33", "Opening recent project {0}").replace("{0}", &(path.display()).to_string());
                                    }
                                    Err(e)=>*status=maker_text("maker.audit.open_recent_failed", "Unable to open recent project {0}: {1}").replace("{0}", &path.display().to_string()).replace("{1}", &e.to_string()),
                                }
                            }
                        }
                    }
                    Some("save_as")=>*project_dialog=Some(MakerProjectBrowser::open(true,None,thumbnail_hash.as_deref().unwrap_or(project_name))),
                    Some("save")=>{
                        if let Some(path)=project_path.clone(){
                            match maker_save_project(graph,&path){
                                Ok(())=>{
                                    *saved_graph_snapshot=crate::maker::project_edit_snapshot(graph);
                                    *thumbnail_workspace=false;
                                    *thumbnail_hash=None;*thumbnail_plan_link=None;
                                    *status=maker_project_saved_status(&path,recent_projects);
                                    if let Some(action)=after_save_action.take(){*pending_menu_command=Some(action);}
                                },
                                Err(e)=>{if *after_save_action==Some("close_all") {*close_all_running=false;} *after_save_action=None;*status=maker_text("maker.dynamic.19", "Save failed: {0}").replace("{0}", &(e).to_string())},
                            }
                        }else{*project_dialog=Some(MakerProjectBrowser::open(true,None,thumbnail_hash.as_deref().unwrap_or(project_name)));}
                    }
                    Some("export_mp4")=>{
                        if mp4_export_dialog.is_none(){*mp4_export_dialog=Some(crate::maker::mp4::Dialog::new(project_name));}
                    }
                    Some("export_glsl_clipboard")=>{
                        *glsl_export_dialog=Some((String::new(),String::new(),false,last_glsl_curator.clone(),true,ExportFormat::Native));
                    }
                    Some("export_glsl")=>{
                        let default_dir=std::env::var_os("HOME")
                            .map(|home|std::path::PathBuf::from(home).join(".config/screenshaver/shaders"))
                            .unwrap_or_else(||std::path::PathBuf::from("."));
                        let filename=format!("{}.glsl",project_name.trim_end_matches(".smprj"));
                        *glsl_export_dialog=Some((default_dir.to_string_lossy().into_owned(),filename,false,last_glsl_curator.clone(),false,ExportFormat::Native));
                    }
                    Some("delete")=>*delete_project_confirm=true,
                    Some("exit")=>*open=false,
                    Some("clear")=>{
                        let revision = graph.revision;
                        let previous = std::mem::replace(graph, Graph::blank());
                        graph.revision = revision.wrapping_add(1);
                        edit_history.push(EditAction::Clear, EditState::Graph { previous, orphan_pending: *orphan_restore_pending });
                        *selected=None;*parameter_popup=None;*pending=None;*dragging_wire=None;
                        routes.clear();*orphan_restore_pending=false;
                        candidates.clear();*candidate_epoch=candidate_epoch.wrapping_add(1);candidate_jobs.clear();*connection_search=None;
                        *candidate_base=None;candidate_undo.clear();*candidate_selected=None;
                        *status=maker_text("maker.dynamic.6", "Graph cleared; Output Color retained");
                    }
                    Some("remove_orphans")=>{
                        let previous=graph.clone();
                        let removed=graph.remove_orphans();
                        if !removed.is_empty(){
                            edit_history.push(EditAction::RemoveOrphans, EditState::Graph { previous, orphan_pending: *orphan_restore_pending });
                            if selected.is_some_and(|id|removed.contains(&id)){*selected=None;}
                            if parameter_popup.is_some_and(|id|removed.contains(&id)){*parameter_popup=None;}
                            *pending=None;*dragging_wire=None;
                            routes.clear();
                            // Keep existing thumbnails and their discovery snapshot.
                            *orphan_restore_pending=true;
                            *candidate_epoch=candidate_epoch.wrapping_add(1);candidate_jobs.clear();*connection_search=None;
                            *candidate_selected=None;
                            *status=maker_text("maker.audit.removed_orphans", "Orphan modules removed: {0}. Thumbnails retained (click to restore).").replace("{0}", &removed.len().to_string());
                        }
                    }
                    Some("optimize")=>optimize_requested=true,
                    Some("optimize_shader") if can_optimize_project=>requested_optimize_project=true,
                    Some("center")=>fit_requested=true,
                    Some("zoom_fit") => { *pending_zoom = None; zoom_fit_requested = true; }
                    Some("zoom_in") => *pending_zoom = Some((*canvas_zoom * 1.2, None)),
                    Some("zoom_out") => *pending_zoom = Some((*canvas_zoom / 1.2, None)),
                    Some("zoom_reset") => *pending_zoom = Some((1.0, None)),
                    Some("reset_random_modules") if random_cap.min(available_bulk_modules) >= MIN_RANDOM_MODULES => {
                        *library_next_random_count = roll_library_random_count(
                            random_cap.min(available_bulk_modules), *library_next_random_count);
                        ctx.request_repaint();
                    }
                    Some("undo_edit" | "redo_edit") => {
                        let redo = command == Some("redo_edit");
                        *pending_zoom = None;
                        if let Some(action) = edit_history.step(redo, |action, state| {
                            let revision = graph.revision;
                            match state {
                                EditState::Parameter { node, parameter, previous } => {
                                    if let Some(value) = graph.node_mut(*node).and_then(|item| item.parameters.get_mut(parameter.as_str())) {
                                        std::mem::swap(value, previous);
                                    }
                                    graph.revision = revision.wrapping_add(1);
                                    return;
                                }
                                EditState::ColorPalette { node, previous } => {
                                    if let Some(item) = graph.node_mut(*node) {
                                        exchange_color_palette(item, previous);
                                    }
                                    graph.revision = revision.wrapping_add(1);
                                    return;
                                }
                                EditState::Alias { node, previous } => {
                                    if let Some(node) = graph.node_mut(*node) {
                                        *previous = replace_node_alias(node, previous.take());
                                    }
                                    return;
                                }
                                EditState::Wires(previous) => previous.exchange(graph),
                                EditState::ShaderOptimization{previous}=>{
                                    std::mem::swap(previous,&mut graph.optimization_plan);
                                    return;
                                },
                                EditState::Graph { previous, orphan_pending } => {
                                    exchange_graph_edit(graph, previous, action);
                                    std::mem::swap(orphan_pending, orphan_restore_pending);
                                    *candidate_epoch = candidate_epoch.wrapping_add(1);
                                    candidate_jobs.clear();
                                    *connection_search = None;
                                    *candidate_selected = None;
                                }
                                EditState::Layout { positions, pan, min, max } => {
                                    for (id, pos) in positions {
                                        if let Some(node) = graph.node_mut(*id) { std::mem::swap(&mut node.pos, pos); }
                                    }
                                    std::mem::swap(pan, canvas_pan);
                                    std::mem::swap(min, workspace_min);
                                    std::mem::swap(max, workspace_max);
                                }
                                EditState::Zoom(view) => {
                                    view.exchange(canvas_zoom, canvas_pan, workspace_min, workspace_max);
                                    *pending_zoom = None;
                                    *pending_zoom_to_fit = false;
                                    routes.clear();
                                    return;
                                }
                                EditState::Pan(pan) => {
                                    std::mem::swap(pan, canvas_pan);
                                    return;
                                }
                            }
                            graph.revision = revision.wrapping_add(1);
                            routes.clear();
                            if selected.is_some_and(|id| graph.node(id).is_none()) { *selected = None; }
                            if parameter_popup.is_some_and(|id| graph.node(id).is_none()) { *parameter_popup = None; }
                        }) {
                            *pending = None;
                            *dragging_wire = None;
                            *status = runtime_text_or_factory_english(action.key(redo));
                        }
                    }
                    _=>{}
                }
            });
            egui::SidePanel::right("maker_inspector").resizable(true).default_width(260.0).min_width(200.0).show(ctx,|ui|{
                // Keep panel sizing/resizing on its original layer, but register
                // Inspector controls above independent graph-node Areas.
                ui.with_layer_id(egui::LayerId::new(
                    if project_dialog.is_some() || unsaved_action.is_some() || glsl_export_dialog.is_some() { egui::Order::Background } else { egui::Order::Middle },
                    egui::Id::new("maker_inspector_interaction")), |ui| {
                // Same 130 logical-point logo width as the Control Center header.
                // Keep it at the top of the dock, above Shader Discovery.
                let logo_width = 130.0_f32;
                let logo_height = logo_width / branding_aspect_ratio.max(0.001);
                ui.vertical_centered(|ui| {
                    ui.add(egui::Image::new((branding_texture.id(), egui::vec2(logo_width, logo_height))));
                    ui.heading(maker_text("maker.shader_discovery", "Shader Discovery"));
                });
                ui.separator();
                        ui.add_enabled_ui(connection_search.is_none() && candidate_jobs.is_empty() && !*reset_enumeration_confirm,|ui|{
                            egui::ComboBox::from_label(maker_text("maker.discovery.connection_scope","Connection scope"))
                                .selected_text(resource_discovery.label())
                                .show_ui(ui,|ui|{
                                    for scope in [DiscoveryScope::Conventional,DiscoveryScope::Spatial,DiscoveryScope::CurrentResources] {
                                        ui.selectable_value(resource_discovery,scope,scope.label());
                                    }
                                }).response.on_hover_text(maker_text("maker.discovery.connection_scope_tip","Current-frame resources can be combined with conventional supporting connections. Each scope has a separate enumeration checkpoint; delayed feedback is manual."));
                            egui::ComboBox::from_label(maker_text("maker.ui.3cd90103da10", "Max. enumerations"))
                                .selected_text(max_enumerations.to_string())
                                .show_ui(ui,|ui|{
                                    for count in [10_000usize,25_000,50_000,100_000] {
                                        ui.selectable_value(max_enumerations,count,count.to_string());
                                    }
                                });
                            egui::ComboBox::from_label(maker_text("maker.ui.eb6c0096f34d", "Max. GLSL candidates"))
                                .selected_text(max_candidates.to_string())
                                .show_ui(ui,|ui|{
                                    for count in [100usize,250,500,1_000] {
                                        ui.selectable_value(max_candidates,count,count.to_string());
                                    }
                                });
                            egui::ComboBox::from_label(maker_text("maker.ui.44853ad561a6", "Max. wire connections"))
                                .selected_text(max_wire_connections.to_string())
                                .show_ui(ui,|ui|{
                                    for count in 3..=25 {
                                        ui.selectable_value(max_wire_connections,count,count.to_string());
                                    }
                                });
                            egui::ComboBox::from_label(maker_text("maker.ui.b3823bfc1938", "Min. wire connections"))
                                .selected_text(min_wire_connections.to_string())
                                .show_ui(ui,|ui|{
                                    for count in 2..=24 {
                                        ui.add_enabled_ui(count<=*max_wire_connections,|ui|{
                                            ui.selectable_value(min_wire_connections,count,count.to_string());
                                        });
                                    }
                                });
                            if *min_wire_connections>*max_wire_connections {
                                *min_wire_connections=*max_wire_connections;
                            }
                        });
                    egui::ComboBox::from_label(maker_text("maker.ui.5c1e697902d8", "Sort thumbnails"))
                        .selected_text(match *candidate_sort {
                            1=>maker_text("maker.ui.151b020315d3", "Visual Complexity"),2=>maker_text("maker.ui.e916747290bd", "Perceptual Contrast"),3=>maker_text("maker.ui.c4b3de6d11f9", "Spatial Entropy"),
                            4=>maker_text("maker.ui.11ffb803a62a", "Color Vibrancy"),5=>maker_text("maker.ui.db548f402544", "Discovery Order"),6=>maker_text("maker.ui.33883f8ea844", "Motion Activity"),7=>maker_text("maker.ui.ff59d5ab0f6e", "Wire Connections"),8=>maker_text("maker.ui.31c68af456b8", "Callable Fields"),_=>maker_text("maker.ui.3973b56e8918", "Visual Interest"),
                        })
                        .show_ui(ui,|ui|{
                            ui.selectable_value(candidate_sort,0,maker_text("maker.ui.3973b56e8918", "Visual Interest"));
                            ui.selectable_value(candidate_sort,1,maker_text("maker.ui.151b020315d3", "Visual Complexity"));
                            ui.selectable_value(candidate_sort,2,maker_text("maker.ui.e916747290bd", "Perceptual Contrast"));
                            ui.selectable_value(candidate_sort,3,maker_text("maker.ui.c4b3de6d11f9", "Spatial Entropy"));
                            ui.selectable_value(candidate_sort,4,maker_text("maker.ui.11ffb803a62a", "Color Vibrancy"));
                            ui.selectable_value(candidate_sort,5,maker_text("maker.ui.db548f402544", "Discovery Order"));
                            ui.selectable_value(candidate_sort,6,maker_text("maker.ui.33883f8ea844", "Motion Activity"));
                            ui.selectable_value(candidate_sort,7,maker_text("maker.ui.43dd1df32406", "Wire Connections (most first)"));
                            ui.selectable_value(candidate_sort,8,maker_text("maker.ui.31c68af456b8", "Callable Fields"));
                        });
                    if *candidate_sort==6 {
                        let scored=candidates.iter().filter(|c|c.motion.is_some() || c.motion_failed).count();
                        ui.small(maker_text("maker.audit.motion_progress", "Motion analyzed: {0} / {1} retained (one candidate per frame)").replace("{0}", &scored.to_string()).replace("{1}", &candidates.len().to_string()));
                    }
                    if resource_discovery.resource() || !maker_discovery::randomized_mode() {
                        if ui.button(maker_text("maker.ui.c8b0bf3e4f02", "Reset Enumeration")).on_hover_text(maker_text("maker.ui.21c71f11d8a9", "Reset only the checkpoint for the selected minimum/maximum wire range. Other ranges and retained thumbnails are preserved.")).clicked(){
                            *reset_enumeration_confirm=true;
                        }
                    }
                    ui.add_space(14.0);
                    let discovery_active = connection_search.is_some() || !candidate_jobs.is_empty();
                    let discovery_clicked = ui.horizontal(|ui| {
                        let button_width = 210.0;
                        ui.add_space(((ui.available_width() - button_width) * 0.5).max(0.0));
                        ui.add_sized(
                            [button_width, 42.0],
                            egui::Button::new(
                                egui::RichText::new(if discovery_active { maker_text("maker.ui.2016464d41e0", "Cancel Discovery") } else { maker_text("maker.ui.6125986a7ab1", "Start Discovery") })
                                    .size(18.0)
                                    .strong(),
                            ),
                        ).clicked()
                    }).inner;
                    if discovery_clicked && discovery_active {
                        *connection_search=None;*candidate_epoch=candidate_epoch.wrapping_add(1);candidate_jobs.clear();
                        *candidate_notice=maker_text("maker.audit.discovery_cancelled", "Discovery cancelled; completed thumbnails preserved");
                    } else if discovery_clicked {
                        candidates.clear();*candidate_epoch=candidate_epoch.wrapping_add(1);candidate_jobs.clear();candidate_undo.clear();*candidate_selected=None;
                        *candidate_base=Some(graph.clone());
                        *connection_search=None;*candidate_evaluated=0;*candidate_glsl_capable=0;*candidate_rejections=0;*candidate_uniform=0;*candidate_visual_duplicates=0;*candidate_effect_saturation=0;*candidate_glsl_errors=0;*candidate_render_errors=0;
                            if let Err(error)=maker_save_discovery_settings(*min_wire_connections,*max_wire_connections,*max_enumerations,*max_candidates,*resource_discovery){
                                crate::maker::operational_log(format_args!("[MAKER STATE] Unable to save last discovery settings: {error}"));
                            }
                            maker_discovery::set_production_wire_limit(*max_wire_connections);
                            *connection_search=ConnectionSearch::new(graph,*max_enumerations,*min_wire_connections,*max_wire_connections,1,*resource_discovery);
                            *candidate_notice=if *resource_discovery==DiscoveryScope::CurrentResources {
                                maker_text("maker.discovery.current_resources_start","Current-frame resource discovery; resuming its separate deterministic checkpoint when compatible...")
                            } else if *resource_discovery==DiscoveryScope::Spatial {
                                maker_text("maker.resource.discovery_start","Render Buffer discovery; resuming its separate deterministic checkpoint when compatible...")
                            } else if maker_discovery::randomized_mode() {
                                maker_text("maker.audit.discovery_start_random", "Randomized discovery (CPU only); exploring fresh composition branches...")
                            } else {
                                maker_text("maker.audit.discovery_start_canonical", "Canonical discovery (CPU only); compatible checkpoint resumes automatically...")
                            };
                    }
                    // Retain the selected scope/range total even without an active search.
                    let total=if discovery_totals.load_error.is_some(){"—".to_string()}
                        else{discovery_totals.total((*resource_discovery,*min_wire_connections,*max_wire_connections)).to_string()};
                    ui.label(maker_text("maker.detail.examined", "Total states examined: {0}").replace("{0}", &total));
                    if let Some(error)=discovery_totals.error(){
                        ui.colored_label(egui::Color32::RED,maker_text("maker.audit.checkpoint_write", "Cannot persist discovery checkpoint: {0}").replace("{0}",error));
                    }
                    if let Some(search)=connection_search.as_ref(){
                        let batch_size=search.max_enumerations as u64;
                        let batch_number=search.batch_number;
                        let batch_progress=(search.examined as u64).min(batch_size);
                        if search.resource_scope {
                            ui.small(maker_text("maker.resource.discovery_complete","Complete resource configurations: {0} · skipped: {1}").replace("{0}", &search.resource_complete.to_string()).replace("{1}", &search.examined.saturating_sub(search.resource_complete).to_string()));
                        }
                        if let Some(enumerator)=search.canonical.as_ref(){
                            ui.small(maker_text("maker.detail.valid", "Structurally valid configurations encountered: {0}").replace("{0}", &enumerator.valid().to_string()));
                        }
                        ui.add(egui::ProgressBar::new(batch_progress as f32 / batch_size as f32)
                            .show_percentage()
                            .text(maker_text("maker.dynamic.37", "Discovery batch {0}: {1} / {2} states").replace("{0}", &(batch_number).to_string()).replace("{1}", &(batch_progress).to_string()).replace("{2}", &(batch_size).to_string())));
                        if search.yield_guard.consecutive_empty>0 {
                            ui.small(maker_text("maker.audit.discovery_empty_streak", "Consecutive batches without usable thumbnails: {0} / {1}").replace("{0}", &search.yield_guard.consecutive_empty.to_string()).replace("{1}", &MAX_EMPTY_DISCOVERY_BATCHES.to_string()));
                        }
                        ui.small(maker_text("maker.audit.discovery_stage", "Stage: {0} · raw={1} · validated={2} · rejected={3} · duplicates={4} · CPU workers={5}").replace("{0}", &search.stage.display_name()).replace("{1}", &search.raw.len().to_string()).replace("{2}", &search.qualified.len().to_string()).replace("{3}", &search.incomplete.to_string()).replace("{4}", &search.duplicates.to_string()).replace("{5}", &search.workers.to_string()));
                        if let Some(error)=&search.discovery_error {ui.colored_label(egui::Color32::RED,error);}
                        for report in &search.reports {ui.small(report);}
                    }
                    if let Some(search)=connection_search.as_mut(){
                        if search.finished() && !search.gpu_started && search.discovery_error.is_none() {
                            // Automatically begin the next GPU batch. The 32-job cap
                            // limits a batch, not the lifetime discovery target.
                            if search.generated>0 && *candidate_glsl_capable<*max_candidates {
                                *candidate_jobs=std::mem::take(&mut search.selected_jobs);
                                search.gpu_started=true;
                                *candidate_notice=maker_text("maker.interface4.22", "GPU batch queued: {0} graphs; GLSL-capable {1} / {2}").replace("{0}", &(candidate_jobs.len()).to_string()).replace("{1}", &(*candidate_glsl_capable).to_string()).replace("{2}", &(*max_candidates).to_string());
                            } else if search.generated==0 {
                                search.gpu_started=true;
                            }

                            ui.small(maker_text("maker.interface4.21", "CPU discovery complete: {0} selected graphs (raw storage ceiling: {1}). No GLSL generated.").replace("{0}", &(search.generated).to_string()).replace("{1}", &(if search.resource_scope{MAX_RESOURCE_RAW_GRAPHS}else{MAX_RAW_GRAPHS}).to_string()));
                            ui.small(maker_text("maker.audit.discovery_qualified", "Qualified: {0} · deferred for complexity: {1} · source score: {2}..{3} · runtime estimate: {4}..{5}").replace("{0}", &search.generated.to_string()).replace("{1}", &search.deferred_complexity.to_string()).replace("{2}", &(if search.min_source_cost==u64::MAX {0}else{search.min_source_cost}).to_string()).replace("{3}", &search.max_source_cost.to_string()).replace("{4}", &(if search.min_runtime_cost==u64::MAX {0}else{search.min_runtime_cost}).to_string()).replace("{5}", &search.max_runtime_cost.to_string()));
                            if search.generated==0 {
                                ui.colored_label(egui::Color32::YELLOW,maker_text("maker.audit.discovery_empty_cpu_batch", "No renderable candidates were selected in this batch."));
                            }
                        }
                    }
                    if *candidate_evaluated>0 || !candidate_jobs.is_empty(){
                        let total=(*candidate_evaluated+candidate_jobs.len()).max(1);
                        ui.add(egui::ProgressBar::new(*candidate_evaluated as f32/total as f32)
                            .text(maker_text("maker.dynamic.38", "Evaluated: {0} · rejected: {1} · retained: {2}").replace("{0}", &(*candidate_evaluated).to_string()).replace("{1}", &(*candidate_rejections).to_string()).replace("{2}", &(candidates.len()).to_string())));
                        ui.small(maker_text("maker.audit.discovery_glsl_rejections", "GLSL-capable: {0} / {1} · rejected: {2} uniform · {3} GLSL · {4} render").replace("{0}", &candidate_glsl_capable.to_string()).replace("{1}", &max_candidates.to_string()).replace("{2}", &candidate_uniform.to_string()).replace("{3}", &candidate_glsl_errors.to_string()).replace("{4}", &candidate_render_errors.to_string()));
                        if *candidate_visual_duplicates>0{
                            ui.small(maker_text("maker.audit.discovery_visual_duplicates","Near-duplicate thumbnails skipped: {0}").replace("{0}",&candidate_visual_duplicates.to_string()));
                        }
                        if *candidate_effect_saturation>0{
                            ui.small(maker_text("maker.audit.discovery_effect_saturation","Repeated effects skipped: {0}").replace("{0}",&candidate_effect_saturation.to_string()));
                        }
                    }
                    if !candidate_notice.is_empty(){ui.small(candidate_notice.as_str());}
                    ui.label(maker_text("maker.interface4.20", "Visible: {0} · pending: {1}").replace("{0}", &(candidates.len()).to_string()).replace("{1}", &(candidate_jobs.len()).to_string()));
                    // The Inspector controls use a dedicated foreground layer to
                    // protect them from graph-node hit testing. In egui 0.33 that
                    // layer can prevent the nested ScrollArea from claiming wheel
                    // input through its usual hover test. Route wheel movement by
                    // the candidate viewport's actual geometry instead, without
                    // changing any Inspector, node, scrollbar or dialog layers.
                    let candidate_viewport=ui.available_rect_before_wrap().intersect(ui.clip_rect());
                    let candidate_wheel=if project_dialog.is_none() && examine_module.is_none()
                        && ui.ctx().input(|i| i.pointer.hover_pos()
                            .is_some_and(|p| candidate_viewport.contains(p)))
                    {
                        ui.input_mut(|i| {
                            // Candidate thumbnails are relatively tall; amplify only
                            // their Inspector wheel movement, leaving graph zoom and
                            // all other scroll regions unchanged.
                            const CANDIDATE_WHEEL_MULTIPLIER: f32 = 3.0;
                            let delta=i.smooth_scroll_delta.y * CANDIDATE_WHEEL_MULTIPLIER;
                            // Do not also let the ScrollArea consume this event:
                            // it would otherwise be applied twice on frames where
                            // its built-in hover detection succeeds.
                            i.smooth_scroll_delta.y=0.0;
                            delta
                        })
                    } else {0.0};
                    egui::ScrollArea::vertical().show(ui,|ui|{
                        if candidate_wheel!=0.0 {
                            ui.scroll_with_delta(egui::vec2(0.0,candidate_wheel));
                        }
                        let mut display_order:Vec<usize>=(0..candidates.len()).collect();
                        // Stable ties and discovery-order mode preserve original arrival order.
                        if *candidate_sort!=5 {
                            display_order.sort_by(|&a,&b|candidate_score(&candidates[b],*candidate_sort)
                                .total_cmp(&candidate_score(&candidates[a],*candidate_sort))
                                .then_with(||a.cmp(&b)));
                        }
                        for index in display_order {
                            let candidate=&mut candidates[index];
                            ui.push_id(("maker_candidate_card", index), |ui| {
                            ui.group(|ui|{
                                // Allocate the image and its hit target together in the
                                // scroll area's own coordinate space. Painting through the
                                // same response rect prevents scroll-dependent vertical drift.
                                let thumbnail_size=egui::vec2(ui.available_width().min(240.0),135.0);
                                // Keep layout allocation separate from the uniquely identified
                                // click response. Candidate arrival and asynchronous motion scores
                                // can change card order; positional auto-IDs would otherwise be
                                // reused for a different candidate on subsequent frames.
                                let (thumbnail_rect,_layout_response)=ui.allocate_exact_size(
                                    thumbnail_size,egui::Sense::hover());
                                let thumbnail_response=ui.interact(
                                    thumbnail_rect,ui.id().with("thumbnail_click"),egui::Sense::click());
                                ui.painter().image(candidate.texture.id(),thumbnail_rect,
                                    egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.0,1.0)),
                                    egui::Color32::WHITE);
                                if *candidate_selected==Some(index) {
                                    // Selection is drawn inside the same rectangle, without
                                    // introducing a second layout or interactive widget.
                                    let border=egui::Color32::from_rgb(57,255,20);
                                    for offset in [0.0_f32,1.0,2.0] {
                                        let r=thumbnail_rect.shrink(offset);
                                        ui.painter().line_segment([r.left_top(),r.right_top()],egui::Stroke::new(1.0,border));
                                        ui.painter().line_segment([r.right_top(),r.right_bottom()],egui::Stroke::new(1.0,border));
                                        ui.painter().line_segment([r.right_bottom(),r.left_bottom()],egui::Stroke::new(1.0,border));
                                        ui.painter().line_segment([r.left_bottom(),r.left_top()],egui::Stroke::new(1.0,border));
                                    }
                                }
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x=5.0;
                                    ui.small(&candidate.name);
                                    if candidate.uses_callable_field {
                                        let (rect,_) = ui.allocate_exact_size(
                                            egui::vec2(12.0,12.0),egui::Sense::hover());
                                        ui.painter().circle_filled(rect.center(),5.0,
                                            egui::Color32::from_rgb(224,64,251));
                                    }
                                });
                                if candidate.connection_candidate && *candidate_sort!=6 {
                                    ui.small(match candidate.motion {
                                        Some(score) if score<0.003=>maker_text("maker.audit.temporal_static", "Temporal: static / near-static"),
                                        Some(score)=>maker_text("maker.audit.temporal_animated", "Temporal: animated ({0}%)").replace("{0}", &format!("{:.1}",score*100.0)),
                                        None if candidate.motion_failed=>maker_text("maker.audit.temporal_unavailable", "Temporal: unavailable"),
                                        None=>maker_text("maker.audit.temporal_pending", "Temporal: pending"),
                                    });
                                }
                                if *candidate_sort==6 {
                                    ui.small(match candidate.motion {
                                        Some(score)=>maker_text("maker.audit.motion_activity", "Motion activity: {0}%").replace("{0}", &format!("{:.1}",score*100.0)),
                                        None if candidate.motion_failed=>maker_text("maker.audit.motion_unavailable", "Motion activity: unavailable"),
                                        None=>maker_text("maker.audit.motion_pending", "Motion activity: pending"),
                                    });
                                } else if *candidate_sort==7 {
                                    ui.small(maker_text("maker.detail.wires", "Wire connections: {0}").replace("{0}", &candidate.connections.len().to_string()));
                                } else if *candidate_sort==8 {
                                    ui.small(if candidate.uses_callable_field {maker_text("maker.audit.callable_connected", "Callable field: connected")} else {maker_text("maker.audit.callable_none", "Callable field: none")});
                                } else if *candidate_sort!=5 {
                                    ui.small(format!("{}: {:.1}%",match *candidate_sort {
                                        1=>maker_text("maker.audit.score_complexity", "Complexity"),2=>maker_text("maker.audit.score_contrast", "Contrast"),3=>maker_text("maker.audit.score_entropy", "Entropy"),4=>maker_text("maker.audit.score_vibrancy", "Vibrancy"),_=>maker_text("maker.ui.3973b56e8918", "Visual Interest"),
                                    },candidate_score(candidate,*candidate_sort)*100.0));
                                }
                                let optimize_response=ui.push_id("optimize_candidate",|ui|
                                    ui.add_enabled(!optimization.dialog_open(),
                                        egui::Button::new(maker_text("maker.optimize.button","Optimize")).small())).inner;
                                let optimize_clicked=optimize_response.clicked();
                                #[cfg(test)]
                                ui.ctx().data_mut(|d|{
                                    d.insert_temp(egui::Id::new(("maker_test_optimize_rect",index)),optimize_response.rect.intersect(ui.clip_rect()));
                                    d.insert_temp(egui::Id::new(("maker_test_thumbnail_rect",index)),thumbnail_rect.intersect(ui.clip_rect()));
                                });
                                // Single-click loads the candidate into the one reusable
                                // Thumbnail tab. Do not modify the source project in-place.
                                if !optimization.dialog_open() && (thumbnail_response.clicked() || optimize_clicked) {
                                    if optimize_clicked{
                                        crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] button clicked index={index} candidate={}",candidate.name));
                                    }
                                    *candidate_selected=Some(index);
                                    if let Some(base)=candidate_base.as_ref() {
                                        let mut proposed=base.clone();
                                        let result=if candidate.connection_candidate {
                                            proposed.connections.clear();
                                            let mut result=Ok(());
                                            for c in &candidate.connections {
                                                if let Err(error)=proposed.connect(c.from,c.from_port,c.to,c.to_port) {
                                                    result=Err(error);break;
                                                }
                                            }
                                            if result.is_ok() {
                                                for node in &mut proposed.nodes {
                                                    if let Some(parameters)=candidate.parameters.get(&node.id) {
                                                        let color_ids:Vec<_>=node.definition().parameters.iter()
                                                            .filter(|p|p.ty=="color3").map(|p|p.id.clone()).collect();
                                                        for id in color_ids {
                                                            if let Some(value)=parameters.get(&id) {
                                                                node.parameters.insert(id,value.clone());
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            result
                                        } else {
                                            for node in &mut proposed.nodes {
                                                if let Some(parameters)=candidate.parameters.get(&node.id) {
                                                    node.parameters=parameters.clone();
                                                }
                                            }
                                            Ok(())
                                        };
                                        match result {
                                            Ok(())=>{
                                                proposed.optimization_plan=candidate.accepted_plan.lock().ok().and_then(|p|p.clone());
                                                let link=(crate::maker::optimizer::authored_sha(&proposed),candidate.accepted_plan.clone());
                                                let optimize=optimize_clicked.then(||(index,candidate.name.clone()));
                                                retain_candidate_request(&mut requested_candidate_tab,CandidateOpenRequest{graph:proposed,link,optimize});
                                            },
                                            Err(error)=>{
                                                if optimize_clicked{requested_optimize_failure=Some((candidate.name.clone(),error.to_string()));}
                                                *status=maker_text("maker.audit.open_thumbnail_failed", "Cannot open thumbnail: {0}").replace("{0}", &error.to_string());
                                            },
                                        }
                                    } else {
                                        if optimize_clicked{requested_optimize_failure=Some((candidate.name.clone(),"Discovery snapshot missing".into()));}
                                        *status=maker_text("maker.dynamic.12", "Discovery snapshot missing");
                                    }
                                }
                            });
                            }); // Stable candidate-specific egui ID scope.
                        }
                    });
                ui.separator();ui.label(maker_text("maker.ui.0044513e75c3", "Graph status"));
                match graph.validate(){Ok(())=>{ui.small(maker_text("maker.interface4.9", "Typed connections valid; no cycles"));},Err(e)=>{ui.colored_label(egui::Color32::LIGHT_RED,e);}}
                });
            });
            // Keep the preview panel allocated at its existing height even when
            // no project is open. Only its shader rendering is disabled.
            // Explicitly own the preview height. A default_height() hint alone is
            // not sufficient: egui may restore a previously cached panel size.
            // The saved value changes only when the divider is dragged.
            let available_height = ctx.available_rect().height();
            let minimum_graph_height = 150.0_f32;
            let minimum_preview_height = 120.0_f32;
            let maximum_preview_height = (available_height - minimum_graph_height)
                .max(minimum_preview_height);
            let desired_height = preview_height.get_or_insert_with(|| available_height * 0.5);
            let shown_height = desired_height.clamp(
                minimum_preview_height.min(maximum_preview_height),
                maximum_preview_height,
            );
            egui::TopBottomPanel::bottom("maker_live_preview")
                .resizable(false)
                .exact_height(shown_height)
                .frame(egui::Frame::default().fill(egui::Color32::from_rgba_unmultiplied(10,14,20,42)))
                .show(ctx,|ui|{
                    // A dedicated draggable divider, instead of relying on
                    // TopBottomPanel's internally remembered resize state.
                    let (divider_rect, divider_response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 9.0), egui::Sense::drag());
                    ui.painter().line_segment(
                        [egui::pos2(divider_rect.left(),divider_rect.center().y),
                         egui::pos2(divider_rect.right(),divider_rect.center().y)],
                        egui::Stroke::new(2.0,egui::Color32::from_gray(105)));
                    if divider_response.hovered() || divider_response.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                    }
                    if divider_response.dragged() {
                        let dy=ui.input(|i|i.pointer.delta().y);
                        *desired_height = (*desired_height - dy).clamp(
                            minimum_preview_height.min(maximum_preview_height),
                            maximum_preview_height,
                        );
                    }
                    // Persist only when the user releases the resize divider;
                    // never rewrite state.json on every rendered frame.
                    if divider_response.drag_stopped() {
                        if let Err(error)=maker_save_preview_height(*desired_height) {
                            crate::maker::operational_log(format_args!("[MAKER STATE] Could not save preview height: {error}"));
                        }
                    }
                    let comparison=optimization.waiting()||optimization.reviewing();
                    let timing=if *preview_active && !comparison
                        && !mp4_export_dialog.as_ref().is_some_and(|dialog|dialog.running()){
                        live_timing.and_then(|sample|sample.for_graph(graph,optimization.accepted()))
                    }else{None};
                    live_preview_header(ui,timing);
                    if *preview_active {optimization.draw_inline(ui,graph,edit_history);}
                    if *preview_active && !comparison {
                        ui.small(maker_text("maker.interface4.10", "Graph-generated GLSL 330 core · preview retains last valid program on errors"));
                    }
                    // The renderer must not draw behind the sampled comparison.
                    *preview_rect = if *preview_active && !comparison {
                        ui.available_rect_before_wrap()
                    } else {
                        egui::Rect::NOTHING
                    };
                });
            egui::CentralPanel::default().frame(egui::Frame::default().fill(egui::Color32::from_rgba_unmultiplied(12,16,25,228))).show(ctx,|ui|{
                ui.strong(maker_text("maker.node_graph", "Node Graph"));ui.small(maker_text("maker.ui.16d64a72d94b", "Drag from output to input to wire · click-to-connect also works · drag node headers to move"));ui.separator();
                if !graph.unresolved_connections.is_empty() {
                    let mut discard = None;
                    egui::CollapsingHeader::new(runtime_text_or_factory_english("maker.project.unresolved_wires"))
                        .default_open(true)
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical().max_height(95.0).show(ui, |ui| {
                                for (index, wire) in graph.unresolved_connections.iter().enumerate() {
                                    ui.push_id(index, |ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(graph.saved_wire_message("maker.project.unresolved_wire", wire));
                                            if ui.small_button(runtime_text_or_factory_english("maker.project.discard_wire")).clicked() {
                                                discard = Some(index);
                                            }
                                        });
                                    });
                                }
                            });
                        });
                    if let Some(index) = discard {
                        let before = WireSnapshot::capture(graph);
                        graph.discard_saved_wire(index);
                        edit_history.record_wires(before, graph);
                    }
                }
                let available=ui.available_rect_before_wrap();
                // Reserve the bottom and right strips for graph navigation.
                let canvas=egui::Rect::from_min_max(available.min,
                    egui::pos2((available.max.x-15.0).max(available.min.x+1.0),
                               (available.max.y-15.0).max(available.min.y+1.0)));
                *canvas_rect=canvas;
                // Pan in graph coordinates so the chosen instance is centered
                // independently of the current zoom. Use its last measured frame
                // when available, otherwise a standard node-size estimate.
                if let Some(target) = pinpoint_target.take() {
                    if let Some(node) = graph.node(target) {
                        // Center from persistent graph-space coordinates, never
                        // from an Area rectangle measured at an earlier zoom.
                        // A node may be entirely offscreen when pinpointed.
                        let port_extent=staggered_port_height(node);
                        let node_height = 110.0_f32.max(55.0 + port_extent);
                        let center = egui::vec2(
                            node.pos[0] + 93.0,
                            node.pos[1] + node_height * 0.5,
                        );
                        *canvas_pan = canvas.size()*0.5-center* *canvas_zoom;
                    }
                }
                if let Some((requested, pointer_anchor)) = pending_zoom.take() {
                    let next=requested.clamp(0.4,2.0);
                    if (next-*canvas_zoom).abs()>0.0001 {
                        let before = ZoomView { scale: *canvas_zoom, pan: *canvas_pan, min: *workspace_min, max: *workspace_max };
                        let anchor = pointer_anchor.filter(|p| canvas.contains(*p)).unwrap_or_else(|| canvas.center());
                        let graph_at_center=(anchor-canvas.min-*canvas_pan)/ *canvas_zoom;
                        *canvas_zoom=next;
                        *canvas_pan=anchor-canvas.min-graph_at_center*next;
                        // Invalidate routes together with the viewport transform.
                        routes.clear();
                        edit_history.record_zoom(EditAction::Zoom, before, pointer_anchor.map(|_| Instant::now()));
                    }
                }
                if *pending_zoom_to_fit || zoom_fit_requested {
                    *pending_zoom_to_fit=false;
                    let before = ZoomView { scale: *canvas_zoom, pan: *canvas_pan, min: *workspace_min, max: *workspace_max };
                    if !graph.nodes.is_empty() {
                        // Graph-space bounds: node frames and all routed wire points.
                        // A fit changes only zoom and pan, never graph coordinates.
                        let mut left=f32::INFINITY;
                        let mut top=f32::INFINITY;
                        let mut right=f32::NEG_INFINITY;
                        let mut bottom=f32::NEG_INFINITY;
                        for n in &graph.nodes {
                            let port_extent=staggered_port_height(n);
                            let width=if n.module_id=="screenshaver.test.universal_test" {256.0_f32} else {186.0_f32};
                            let height=110.0_f32.max(55.0+port_extent);
                            left=left.min(n.pos[0]);top=top.min(n.pos[1]);
                            right=right.max(n.pos[0]+width);
                            bottom=bottom.max(n.pos[1]+height);
                        }
                        for path in routes.values() {
                            for p in path {
                                left=left.min(p[0]);top=top.min(p[1]);
                                right=right.max(p[0]);bottom=bottom.max(p[1]);
                            }
                        }
                        if left.is_finite() && right.is_finite() &&
                           canvas.width()>64.0 && canvas.height()>64.0 {
                            let width=(right-left).max(1.0);
                            let height=(bottom-top).max(1.0);
                            // 32 screen pixels of clearance on each side.
                            let fit_x=(canvas.width()-64.0)/width;
                            let fit_y=(canvas.height()-64.0)/height;
                            *canvas_zoom=fit_x.min(fit_y).clamp(0.4,1.0);
                            routes.clear();
                            *canvas_pan=egui::vec2(
                                canvas.width()*0.5-(left+right)*0.5* *canvas_zoom,
                                canvas.height()*0.5-(top+bottom)*0.5* *canvas_zoom);
                            if zoom_fit_requested && (before.scale != *canvas_zoom || before.pan != *canvas_pan) {
                                edit_history.record_zoom(EditAction::ZoomFit, before, None);
                            }
                        }
                    }
                }
                if fit_requested && !graph.nodes.is_empty() {
                    // Center the *complete* existing layout, including routed
                    // wires. Only the view position changes.
                    let mut left=f32::INFINITY;
                    let mut top=f32::INFINITY;
                    let mut right=f32::NEG_INFINITY;
                    let mut bottom=f32::NEG_INFINITY;
                    for n in &graph.nodes {
                        let port_extent=staggered_port_height(n);
                        // Compact module's measured frame includes egui margins.
                        let width=if n.module_id=="screenshaver.test.universal_test" {256.0_f32} else {186.0_f32};
                        let height=(110.0_f32).max(55.0+port_extent);
                        left=left.min(n.pos[0]);top=top.min(n.pos[1]);
                        right=right.max(n.pos[0]+width);
                        bottom=bottom.max(n.pos[1]+height);
                    }
                    for path in routes.values() {
                        for p in path {
                            left=left.min(p[0]);top=top.min(p[1]);
                            right=right.max(p[0]);bottom=bottom.max(p[1]);
                        }
                    }
                    if left.is_finite() && right.is_finite() {
                        let previous_pan = *canvas_pan;
                        *canvas_pan=egui::vec2(
                            (canvas.width()-(right-left)* *canvas_zoom)*0.5-left* *canvas_zoom,
                            (canvas.height()-(bottom-top)* *canvas_zoom)*0.5-top* *canvas_zoom);
                        if *canvas_pan != previous_pan {
                            edit_history.push(EditAction::Center, EditState::Pan(previous_pan));
                        }
                    }
                }
                // Areas are independent egui layers. Clipping their painting to
                // the canvas does not necessarily prevent their hit-test regions
                // from capturing input over the toolbar or docks. Evaluate the
                // pointer against the actual canvas each frame, not a cached rect.
                let graph_pointer_active=ctx.input(|i| {
                    i.pointer.hover_pos().is_some_and(|p| canvas.contains(p))
                });
                let origin=canvas.min+*canvas_pan;

                let mut input_ports=std::collections::HashMap::new();
                let mut output_ports=std::collections::HashMap::new();
                let mut module_boxes:BTreeMap<NodeId,Box2>=BTreeMap::new();
                let mut active_node_drag=false;
                let ids:Vec<NodeId>=graph.nodes.iter().map(|n|n.id).collect();
                let mut context_remove_node: Option<NodeId> = None;
                let mut context_examine_module: Option<String> = None;
                for id in ids{
                    // Copy the immutable node fields before entering the UI closure.
                    // The closure also needs mutable access to the graph.
                    let Some(node) = graph.node(id) else { continue };
                    let module = node.definition();
                    let supports_parameters = node.module_id != "screenshaver.output.color";
                    let alias = if supports_parameters {
                        node_alias(node).map(str::to_owned)
                    } else {
                        None
                    };
                    let is_unresolved = node.unresolved();
                    let unresolved_display_name = if is_unresolved { Some(node.display_name().to_owned()) } else { None };
                    let pos = node.pos;
                    let expanded = node.expanded;
                    let area=egui::Area::new(egui::Id::new(("maker_node",id)))
                        .order(egui::Order::Middle).movable(false)
                        // Graph nodes may travel beyond the viewport when scrolling.
                        // Area's default screen constraint otherwise pins offscreen
                        // rows to the upper screen edge, stacking them together.
                        // The node UI remains clipped to the graph canvas below.
                        .constrain(false)
                        // Never let a scrolled-out Area intercept toolbar/dock
                        // pointer events. Partially visible nodes remain fully
                        // interactive while the pointer is inside the canvas.
                        .interactable(graph_pointer_active)
                        // The position must follow pan/zoom every frame. current_pos
                        // only initializes an Area and may reuse a stored location.
                        .fixed_pos(origin+egui::vec2(pos[0],pos[1])* *canvas_zoom)
                        .show(ctx,|ui|{
                            ui.set_clip_rect(ui.clip_rect().intersect(canvas));
                            // Scale only graph node widgets, not the Maker toolbar or library.
                            let mut style=(**ui.style()).clone();
                            for font in style.text_styles.values_mut(){font.size*=*canvas_zoom;}
                            style.spacing.item_spacing*=*canvas_zoom;
                            style.spacing.button_padding*=*canvas_zoom;
                            ui.set_style(style);
                            let frame_response=egui::Frame::window(ui.style()).show(ui,|ui|{
                                // Fixed standard width and height; only port count may grow height.
                                let node_width = (if module.id=="screenshaver.test.universal_test" {240.0} else {170.0}) * *canvas_zoom;
                                let port_pitch = 25.0 * *canvas_zoom + ui.spacing().item_spacing.y;
                                let output_offset = port_pitch * 0.5;
                                let port_height = graph.node(id).map(|n| n.port_rows() as f32 * 25.0 * *canvas_zoom).unwrap_or(0.0);
                                let header_height = 27.0 * *canvas_zoom;
                                ui.set_min_width(node_width);
                                ui.set_max_width(node_width);
                                let header_color = if is_unresolved {egui::Color32::from_rgb(85,85,85)}else{node_header_color(module)};
                                let title = if is_unresolved{maker_text("maker.audit.unknown_module_title", "{0} (unknown) #{1}").replace("{0}", &unresolved_display_name.as_deref().unwrap_or(&module.name)).replace("{1}", &id.to_string())}
                                    else{format!("{} #{}",module.name.as_str(),id)};
                                let (header_rect, header_response) = ui.allocate_exact_size(
                                    egui::vec2(node_width, header_height), egui::Sense::click_and_drag(),
                                );
                                ui.painter().rect_filled(header_rect, 3.0, header_color);
                                // Measure the rendered text, not the character count: glyph widths
                                // and graph zoom both affect whether the title fits the fixed header.
                                let title_font=egui::TextStyle::Button.resolve(ui.style());
                                let title_left_padding=7.0 * *canvas_zoom;
                                let title_right_padding=7.0 * *canvas_zoom;
                                let available_title_width=(header_rect.width()
                                    -title_left_padding-title_right_padding).max(0.0);
                                let measure_title=|text:&str| {
                                    ui.painter().layout_no_wrap(
                                        text.to_owned(),title_font.clone(),egui::Color32::WHITE,
                                    ).size().x
                                };
                                let display_title=if measure_title(&title)<=available_title_width {
                                    title.clone()
                                } else {
                                    let suffix="...";
                                    let mut shortened=suffix.to_owned();
                                    // Iterate on UTF-8 character boundaries; never split a glyph's bytes.
                                    if measure_title(suffix)<=available_title_width {
                                        for end in title.char_indices().map(|(i,_)|i).skip(1)
                                            .chain(std::iter::once(title.len())) {
                                            let candidate=format!("{}{}",&title[..end],suffix);
                                            if measure_title(&candidate)>available_title_width {break;}
                                            shortened=candidate;
                                        }
                                    }
                                    shortened
                                };
                                ui.painter().text(header_rect.left_center()
                                        +egui::vec2(title_left_padding,0.0),
                                    egui::Align2::LEFT_CENTER,display_title,title_font,
                                    if is_unresolved {egui::Color32::WHITE} else {node_header_foreground(module)});
                                let mut tooltip =
                                    maker_text("maker.interface4.14", "{0}{1}\n{2}{3}{4}\nDrag title bar to move the module").replace("{0}", &(title).to_string()).replace("{1}", &(node_tooltip_details(module)).to_string()).replace("{2}", &(maker_text("maker.detail.created", "Created by: {0}").replace("{0}", &module.created_by)).to_string()).replace("{3}", &(module.creator_email.as_ref().map(|email|format!("\n{}",maker_text("maker.detail.email", "Creator Email: {0}").replace("{0}",email))).unwrap_or_default()).to_string()).replace("{4}", &(module.attributed_to.iter().map(|name|format!("\n{}",maker_text("maker.detail.attributed", "Attributed to: {0}").replace("{0}",name))).collect::<String>()).to_string());
                                if let Some(alias) = &alias {
                                    let alias_line = history_text("maker.alias.tooltip", &[("alias", alias)]);
                                    let title_end = tooltip.find('\n').unwrap_or(tooltip.len());
                                    tooltip.insert_str(title_end, &format!("\n{alias_line}"));
                                }
                                let header_response = header_response.on_hover_text(tooltip);
                                if header_response.clicked() {
                                    *selected=Some(id);
                                    if *parameter_popup==Some(id) { *parameter_popup=None; }
                                }
                                if header_response.dragged(){*selected=Some(id);active_node_drag=true;}
                                if header_response.dragged(){
                                    let delta=ui.ctx().input(|i|i.pointer.delta());
                                    if let Some(n)=graph.node_mut(id){n.pos[0]+=delta.x/ *canvas_zoom;n.pos[1]+=delta.y/ *canvas_zoom;}
                                }
                                if supports_parameters {
                                    let (_, clicked) = node_parameters_button(ui, NodeControlIndicators::for_module(module), header_rect.right());
                                    if clicked {
                                        *parameter_popup = if *parameter_popup == Some(id) { None } else { Some(id) };
                                        *selected = Some(id);
                                    }
                                }
                                // Keep a compact, consistent minimum body height;
                                // extra connector rows may expand it as required.
                                let used = ui.min_rect().height();
                                let target = (110.0_f32* *canvas_zoom - port_height - 16.0* *canvas_zoom).max(0.0);
                                if used < target { ui.add_space(target - used); }
                                // Ports occupy the vertical left/right edges of the node.
                                // They remain visible when the node is collapsed.
                                let inputs:Vec<crate::maker_module::Port>=(0..graph.node(id).map(|n|n.input_count()).unwrap_or(0))
                                    .filter_map(|index|graph.node(id).and_then(|n|n.input_port(index))).collect();
                                let mut outputs:Vec<crate::maker_module::Port>=(0..graph.node(id).map(|n|n.output_count()).unwrap_or(0))
                                    .filter_map(|index|graph.node(id).and_then(|n|n.output_port(index))).collect();
                                // Callable outputs are permanent typed ports on eligible modules.
                                // Display Universal Test's Preview Color last without changing
                                // stable output indices in saved .smprj graph connections.
                                let mut output_order:Vec<usize>=(0..outputs.len()).collect();
                                if module.id=="screenshaver.test.universal_test" {
                                    if let Some(preview_index)=outputs.iter().position(|p|p.id=="preview_color") {
                                        output_order.retain(|&i|i!=preview_index);
                                        output_order.push(preview_index);
                                    }
                                }
                                let rows = inputs.len().max(outputs.len());
                                // Port rows share the compact module body width.
                                let body_width = node_width;
                                for row in 0..rows {
                                    let (row_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(body_width, 25.0* *canvas_zoom), egui::Sense::hover());
                                    if let Some(port) = inputs.get(row) {
                                        let name = workspace_port_label(module, is_unresolved, port, row, true);
                                        let center = egui::pos2(row_rect.left(), row_rect.center().y);
                                        let hit = egui::Rect::from_center_size(center, egui::vec2(22.0* *canvas_zoom, 22.0* *canvas_zoom));
                                        let response = ui.interact(hit, ui.id().with((id, "input", row)), egui::Sense::click_and_drag());
                                        input_ports.insert((id,row), center);
                                        // Connector disk is painted on this node's own layer after its frame.
                                        ui.painter().text(center + egui::vec2(11.0* *canvas_zoom, 0.0), egui::Align2::LEFT_CENTER,
                                            &*name, egui::TextStyle::Small.resolve(ui.style()), ui.visuals().text_color());
                                        let response = response.on_hover_text(port_hint(graph,id,row,*pending,dragging_wire.map(WireDrag::source)));
                                        if response.drag_started_by(egui::PointerButton::Primary) {
                                            if let Some(wire) = graph.input_connection(id, row) {
                                                *dragging_wire = Some(WireDrag::Existing(wire));
                                                *pending = None;
                                            }
                                        }
                                        if response.clicked() && dragging_wire.is_none() {
                                            if let Some((from, from_port)) = pending.take() {
                                                let next = Connection { from, from_port, to: id, to_port: row };
                                                match commit_wire(graph, edit_history, None, next) {
                                                    Ok(_) => *status = maker_text("maker.audit.wire_connected", "Connected #{0}:{1} to #{2}:{3}").replace("{0}", &from.to_string()).replace("{1}", &from_port.to_string()).replace("{2}", &id.to_string()).replace("{3}", &row.to_string()),
                                                    Err(e) => *status = maker_text("maker.dynamic.24", "Connection rejected: {0}").replace("{0}", &(e).to_string()),
                                                }
                                            } else {
                                                let before = WireSnapshot::capture(graph);
                                                graph.disconnect_input(id,row);
                                                if edit_history.record_wires(before, graph) {
                                                    *status = maker_text("maker.audit.input_disconnected", "Disconnected input #{0}:{1}").replace("{0}", &id.to_string()).replace("{1}", &row.to_string());
                                                }
                                            }
                                            *selected = Some(id);
                                        }
                                    }
                                    if let Some(&output_index) = output_order.get(row) {
                                        let port=&outputs[output_index];
                                        let name = if port.id == "callable_field" && crate::maker_graph::Node::module_callable_output_index(module) == Some(output_index) {
                                            let label = if port.ty == "field2d" {
                                                runtime_text_or_factory_english("maker.workspace.field_2d")
                                            } else {
                                                runtime_text_or_factory_english("maker.workspace.field_3d")
                                            };
                                            std::borrow::Cow::Owned(label)
                                        } else {
                                            workspace_port_label(module, is_unresolved, port, output_index, false)
                                        };
                                        let ty = port.ty.as_str();
                                        let center = egui::pos2(row_rect.right(), row_rect.center().y + output_offset);
                                        let hit = egui::Rect::from_center_size(center, egui::vec2(22.0* *canvas_zoom, 22.0* *canvas_zoom));
                                        let response = ui.interact(hit, ui.id().with((id, "output", output_index)), egui::Sense::click_and_drag());
                                        output_ports.insert((id,output_index),center);
                                        // Connector disk is painted on this node's own layer after its frame.
                                        ui.painter().text(center - egui::vec2(11.0* *canvas_zoom,0.0), egui::Align2::RIGHT_CENTER,
                                            &*name, egui::TextStyle::Small.resolve(ui.style()),ui.visuals().text_color());
                                        let mut output_tip=maker_text("maker.interface4.24", "{0} output ({1})\nMultiple destinations allowed. Click or drag to an input.").replace("{0}", name.as_ref()).replace("{1}", ty);
                                        if ty==crate::maker_compiler::meshes::PORT_TYPE{output_tip.push_str(&runtime_text_or_factory_english("maker.mesh.tip"));}
                                        if ty==crate::maker_compiler::volumes::PORT_TYPE{output_tip.push_str(&runtime_text_or_factory_english("maker.volume.tip"));}
                                        let response = response.on_hover_text(output_tip);
                                        if response.drag_started_by(egui::PointerButton::Primary) {
                                            *dragging_wire = Some(WireDrag::New(id,output_index));
                                            *pending = None;
                                            *selected = Some(id);
                                            *status = maker_text("maker.audit.drag_output", "Drag {0} output to a compatible input").replace("{0}", &ty.to_string());
                                        }
                                        if response.clicked() {
                                            let active = *pending == Some((id,output_index));
                                            *pending = if active {None} else {Some((id,output_index))};
                                            *selected = Some(id);
                                            *status = if active {maker_text("maker.dynamic.11", "Connection cancelled")} else {runtime_text_or_factory_english("maker.workspace.select_input").replace("{type}", ty)};
                                        }
                                    }
                                }
                                // Reserve the staggered last output row inside the frame.
                                if !outputs.is_empty() && outputs.len() >= inputs.len() {
                                    ui.add_space(output_offset);
                                }
                            });
                        });
                    // The module's context menu is separate from its drag, port,
                    // and parameter interactions. Defer mutation until all nodes
                    // have been rendered so iteration and connector layout remain valid.
                    area.response.context_menu(|ui| {
                        if ui.button(maker_text("maker.ui.3a025ccee39f", "Examine Module Code")).clicked() {
                            context_examine_module = Some(module.id.clone());
                            ui.close_menu();
                        }
                        if !module.terminal && ui.button(maker_text("maker.ui.02c2e4fb7a3e", "Remove Module")).clicked() {
                            context_remove_node = Some(id);
                            ui.close_menu();
                        }
                    });
                    if let Some((pulse_id, started)) = pinpoint_pulse.as_ref() {
                        if *pulse_id == id {
                            let elapsed = started.elapsed().as_secs_f32();
                            if elapsed < 0.72 {
                                // Three bright 120 ms flashes, each followed by 120 ms off.
                                if (elapsed / 0.12).floor() as u32 % 2 == 0 {
                                    let painter = ctx.layer_painter(egui::LayerId::new(
                                        egui::Order::Foreground, egui::Id::new("maker_pinpoint_pulse")));
                                    let border = area.response.rect.expand(2.0);
                                    let stroke = egui::Stroke::new(3.0,
                                        if graph.node(id).is_some_and(|n|n.unresolved()) {
                                            egui::Color32::from_rgb(0xff,0x38,0x38)
                                        }else{egui::Color32::from_rgb(0x39,0xff,0x14)});
                                    painter.line_segment([border.left_top(),border.right_top()],stroke);
                                    painter.line_segment([border.right_top(),border.right_bottom()],stroke);
                                    painter.line_segment([border.right_bottom(),border.left_bottom()],stroke);
                                    painter.line_segment([border.left_bottom(),border.left_top()],stroke);
                                }
                                ctx.request_repaint();
                            }
                        }
                    }
                    module_boxes.insert(id,Box2{min:[(area.response.rect.min.x-origin.x)/ *canvas_zoom,(area.response.rect.min.y-origin.y)/ *canvas_zoom],
                        max:[(area.response.rect.max.x-origin.x)/ *canvas_zoom,(area.response.rect.max.y-origin.y)/ *canvas_zoom]});
                    pinpoint_boxes.insert(id, Box2 {
                        min: [(area.response.rect.min.x-origin.x)/ *canvas_zoom,
                              (area.response.rect.min.y-origin.y)/ *canvas_zoom],
                        max: [(area.response.rect.max.x-origin.x)/ *canvas_zoom,
                              (area.response.rect.max.y-origin.y)/ *canvas_zoom],
                    });
                    // Use the measured outer module rectangle as the single
                    // authoritative left/right sidewall for connector centers.
                    // Port-row rects are inset by egui Frame margins; using their
                    // x coordinates for routing caused all wires to fail validation.
                    let wall = area.response.rect;
                    for (&(port_node, _), center) in input_ports.iter_mut() {
                        if port_node == id { center.x = wall.left(); }
                    }
                    for (&(port_node, _), center) in output_ports.iter_mut() {
                        if port_node == id { center.x = wall.right(); }
                    }
                    // Draw on the node's own layer so later Areas still occlude
                    // earlier nodes. The disc center straddles the actual border.
                    let disc_painter=ctx.layer_painter(area.response.layer_id).with_clip_rect(canvas);
                    for (&(owner,row),&center) in &input_ports {
                        if owner==id {
                            if let Some(port)=graph.node(id).and_then(|n|n.input_port(row)) {
                                disc_painter.circle_filled(center,5.0* *canvas_zoom,port_color(&port.ty));
                            }
                        }
                    }
                    for (&(owner,row),&center) in &output_ports {
                        if owner==id {
                            if let Some(port)=graph.node(id).and_then(|n|n.output_port(row)) {
                                disc_painter.circle_filled(center,5.0* *canvas_zoom,port_color(&port.ty));
                                if let Some(WireDrag::Existing(wire)) = *dragging_wire {
                                    let compatible = graph.check_connection(id, row, wire.to, wire.to_port).is_ok();
                                    disc_painter.circle_stroke(center, 10.0 * *canvas_zoom,
                                        egui::Stroke::new(1.5 * *canvas_zoom,
                                            if compatible { egui::Color32::GREEN } else { egui::Color32::RED }));
                                }
                            }
                        }
                    }
                    if let Some((from,from_port))=dragging_wire.map(WireDrag::source).or(*pending) {
                        for (&(owner,to_port),&center) in &input_ports {
                            if owner==id {
                                let compatible=graph.check_connection(from,from_port,id,to_port).is_ok();
                                disc_painter.circle_stroke(center,10.0* *canvas_zoom,
                                    egui::Stroke::new(1.5* *canvas_zoom,
                                        if compatible {egui::Color32::GREEN}else{egui::Color32::RED}));
                            }
                        }
                    }
                    // Anchor the editor to the *bottom of the whole module*, not
                    // to the Parameters button or title bar.
                    if *parameter_popup == Some(id) {
                        editor_anchor = Some((id, area.response.rect.left_bottom()));
                    }
                    // A click on the module background also dismisses its editor;
                    // child controls and wiring ports retain their own interactions.
                    if area.response.clicked() && *parameter_popup == Some(id) {
                        *parameter_popup = None;
                    }
                }
                if let Some(module_id) = context_examine_module {
                    *examine_module = Some(module_id);
                }
                if let Some(id) = context_remove_node {
                    let previous = graph.clone();
                    match graph.remove(id) {
                        Ok(()) => {
                            if *selected == Some(id) { *selected = None; }
                            if *parameter_popup == Some(id) { *parameter_popup = None; }
                            *pending = None;
                            *dragging_wire = None;
                            edit_history.push(EditAction::RemoveModule, EditState::Graph { previous, orphan_pending: *orphan_restore_pending });
                            *status = maker_text("maker.audit.module_removed", "Removed module #{0}").replace("{0}", &id.to_string());
                        }
                        Err(error) => *status = error,
                    }
                }
                // Resolve a wire drop after collecting all port rectangles. This also
                // supports dropping on a port in a node drawn earlier in the frame.
                let pointer_pos = ctx.input(|i| i.pointer.interact_pos());
                let pointer_released = ctx.input(|i| i.pointer.button_released(egui::PointerButton::Primary));
                let drop_point = pointer_pos.filter(|p| canvas.contains(*p));
                let output_drop = match *dragging_wire {
                    Some(WireDrag::Existing(_)) => drop_point.and_then(|p| wire_drop_port(&output_ports, p, *canvas_zoom)),
                    _ => None,
                };
                if dragging_wire.is_some() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                    *dragging_wire = None;
                    *status = runtime_text_or_factory_english("maker.wire.drag_cancelled");
                } else if pointer_released {
                    if let Some(drag) = dragging_wire.take() {
                        let old = match drag { WireDrag::Existing(wire) => Some(wire), _ => None };
                        let next = if let (Some(wire), Some((from, from_port))) = (old, output_drop) {
                            Some(Connection { from, from_port, ..wire })
                        } else {
                            drop_point.and_then(|p| wire_drop_port(&input_ports, p, *canvas_zoom))
                                .map(|(to, to_port)| {
                                    let (from, from_port) = drag.source();
                                    Connection { from, from_port, to, to_port }
                                })
                        };
                        if let Some(next) = next {
                            match commit_wire(graph, edit_history, old, next) {
                                Ok(true) => {
                                    *selected = Some(next.to);
                                    *status = if old.is_some() {
                                        runtime_text_or_factory_english("maker.wire.moved")
                                    } else {
                                        maker_text("maker.audit.wire_connected_arrow", "Connected #{0}:{1} → #{2}:{3}").replace("{0}", &next.from.to_string()).replace("{1}", &next.from_port.to_string()).replace("{2}", &next.to.to_string()).replace("{3}", &next.to_port.to_string())
                                    };
                                }
                                Ok(false) => *status = runtime_text_or_factory_english("maker.wire.drag_cancelled"),
                                Err(error) => *status = maker_text("maker.dynamic.24", "Connection rejected: {0}").replace("{0}", &error),
                            }
                        } else {
                            *status = runtime_text_or_factory_english("maker.wire.drag_cancelled");
                        }
                    }
                } else if !ctx.input(|i| i.pointer.primary_down()) {
                    *dragging_wire = None;
                }
                // Measure actual port locations after drawing modules; never guess
                // their offsets from the JSON module definitions.
                let measured_ports: BTreeMap<maker_routing::ConnectionKey,PortPair> = {
                    graph.connections.iter().filter_map(|c|{
                        let a=output_ports.get(&(c.from,c.from_port))?;
                        let b=input_ports.get(&(c.to,c.to_port))?;
                        Some((maker_routing::key(c),PortPair{from:[(a.x-origin.x)/ *canvas_zoom,(a.y-origin.y)/ *canvas_zoom],to:[(b.x-origin.x)/ *canvas_zoom,(b.y-origin.y)/ *canvas_zoom]}))
                    }).collect()
                };
                let boxes_now:Vec<_>=module_boxes.iter().map(|(&id,&rect)|(id,rect)).collect();
                if optimize_requested {
                    let saved_layout = EditState::Layout {
                        positions: graph.nodes.iter().map(|node| (node.id, node.pos)).collect(),
                        pan: *canvas_pan, min: *workspace_min, max: *workspace_max,
                    };
                    let sizes:BTreeMap<_,_>=module_boxes.iter().map(|(&id,b)|(id,[b.max[0]-b.min[0],b.max[1]-b.min[1]])).collect();
                    // Evaluate several deterministic row widths using the real router.
                    // The footprint includes every routed wire, not just module boxes.
                    let baseline=maker_routing::compact_positions(graph,&sizes);
                    let mut ordered:Vec<_>=baseline.iter().map(|(&id,&p)|(id,p)).collect();
                    ordered.sort_by(|a,b|a.1[0].total_cmp(&b.1[0]).then_with(||a.1[1].total_cmp(&b.1[1])).then_with(||a.0.cmp(&b.0)));
                    let ids:Vec<NodeId>=ordered.into_iter().map(|(id,_)|id).collect();
                    let margin=24.0_f32;
                    let mut best:Option<(f64,Graph,Routes)>=None;
                    let mut rejected=0usize;
                    for columns in 1..=ids.len().min(12) {
                        for &gap_x in &[60.0_f32,90.0,130.0] {
                            for &gap_y in &[70.0_f32,110.0,160.0] {
                                let mut candidate=BTreeMap::new();
                                let mut y=margin;
                                for row_ids in ids.chunks(columns) {
                                    let mut x=margin;
                                    let mut row_height=0.0_f32;
                                    for &id in row_ids {
                                        let size=sizes[&id];
                                        candidate.insert(id,[x,y]);
                                        x+=size[0]+gap_x;
                                        row_height=row_height.max(size[1]);
                                    }
                                    y+=row_height+gap_y;
                                }
                                let candidate_boxes:Vec<_>=boxes_now.iter().map(|&(id,b)|{
                                    let old=graph.node(id).map(|n|n.pos).unwrap_or([0.0,0.0]);
                                    let new=candidate.get(&id).copied().unwrap_or(old);
                                    let dx=new[0]-old[0];let dy=new[1]-old[1];
                                    (id,Box2{min:[b.min[0]+dx,b.min[1]+dy],max:[b.max[0]+dx,b.max[1]+dy]})
                                }).collect();
                                let shifted:BTreeMap<_,_>=measured_ports.iter().map(|(&k,p)|{
                                    let shift=|id:NodeId,pt:[f32;2]|{
                                        let old=graph.node(id).map(|n|n.pos).unwrap_or([0.0,0.0]);
                                        let new=candidate.get(&id).copied().unwrap_or(old);
                                        [pt[0]+new[0]-old[0],pt[1]+new[1]-old[1]]
                                    };
                                    (k,PortPair{from:shift(k.0,p.from),to:shift(k.2,p.to)})
                                }).collect();
                                let mut proposed=graph.clone();
                                for n in &mut proposed.nodes {if let Some(&pos)=candidate.get(&n.id){n.pos=pos;}}
                                let Ok(mut new_routes)=maker_routing::route_all_separated(&proposed,&shifted,&candidate_boxes,*canvas_zoom) else {rejected+=1;continue};
                                let mut min=[f32::INFINITY;2];let mut max=[f32::NEG_INFINITY;2];
                                for &(_,b) in &candidate_boxes {
                                    for axis in 0..2 {min[axis]=min[axis].min(b.min[axis]);max[axis]=max[axis].max(b.max[axis]);}
                                }
                                let mut wire_length=0.0_f64;
                                let mut bends=0usize;
                                for path in new_routes.values(){
                                    for &pt in path {for axis in 0..2 {min[axis]=min[axis].min(pt[axis]);max[axis]=max[axis].max(pt[axis]);}}
                                    for seg in path.windows(2) {wire_length+=((seg[1][0]-seg[0][0]).abs()+(seg[1][1]-seg[0][1]).abs()) as f64;}
                                    bends+=path.len().saturating_sub(2);
                                }
                                let w=(max[0]-min[0]).max(1.0);let h=(max[1]-min[1]).max(1.0);
                                let fits=w+2.0*margin<=canvas.width()/ *canvas_zoom && h+2.0*margin<=canvas.height()/ *canvas_zoom;
                                let ratio=(w.max(h)/w.min(h)) as f64;
                                let area=(w as f64)*(h as f64);
                                // Fit first, then favor a square compact footprint;
                                // routing length and bends break near ties.
                                let score=(if fits {0.0} else {1.0e12})
                                    +area*(1.0+0.6*(ratio-1.0))
                                    +wire_length*8.0+(bends as f64)*300.0;
                                // Translate both modules and routes so the entire
                                // geometry (including returning wires) has a margin.
                                let dx=margin-min[0];let dy=margin-min[1];
                                for n in &mut proposed.nodes {n.pos[0]+=dx;n.pos[1]+=dy;}
                                for path in new_routes.values_mut(){for pt in path {pt[0]+=dx;pt[1]+=dy;}}
                                if best.as_ref().is_none_or(|(value,_,_)|score<*value) {
                                    best=Some((score,proposed,new_routes));
                                }
                            }
                        }
                    }
                    if let Some((_,proposed,new_routes))=best {
                        edit_history.push(EditAction::Optimize, saved_layout);
                        *graph=proposed;*routes=new_routes;graph.revision+=1;
                        // Refit the virtual workspace to the optimized layout.
                        // The routing operation must never inherit previously
                        // expanded scrollbar ranges or grow them on its own.
                        let mut bounds_min=[f32::INFINITY;2];
                        let mut bounds_max=[f32::NEG_INFINITY;2];
                        for node in &graph.nodes {
                            let port_extent=staggered_port_height(node);
                            let size=[186.0,110.0_f32.max(55.0+port_extent)];
                            for axis in 0..2 {
                                bounds_min[axis]=bounds_min[axis].min(node.pos[axis]);
                                bounds_max[axis]=bounds_max[axis].max(node.pos[axis]+size[axis]);
                            }
                        }
                        // Include routed wires so no connector is clipped.
                        for path in routes.values() {
                            for point in path {
                                for axis in 0..2 {
                                    bounds_min[axis]=bounds_min[axis].min(point[axis]);
                                    bounds_max[axis]=bounds_max[axis].max(point[axis]);
                                }
                            }
                        }
                        // Normalize the actual final layout, not merely the candidate
                        // layout: node and routed-wire bounds must begin at +24 px.
                        // This keeps the optimized workspace origin at (0, 0),
                        // regardless of negative coordinates before optimization.
                        let margin=24.0_f32;
                        let offset=[margin-bounds_min[0],margin-bounds_min[1]];
                        for node in &mut graph.nodes {
                            node.pos[0]+=offset[0];
                            node.pos[1]+=offset[1];
                        }
                        for path in routes.values_mut() {
                            for point in path {
                                point[0]+=offset[0];
                                point[1]+=offset[1];
                            }
                        }
                        for axis in 0..2 {
                            let visible=if axis==0 {canvas.width()/ *canvas_zoom}
                                else {canvas.height()/ *canvas_zoom};
                            // At minimum show the full layout plus a 24 px margin
                            // on both sides; if it fits, show the viewport width.
                            let content_size=bounds_max[axis]-bounds_min[axis]+2.0*margin;
                            workspace_min[axis]=0.0;
                            workspace_max[axis]=content_size.max(visible);
                        }
                        // Center the normalized contents within the available view,
                        // while the subsequent common clamp enforces scroll bounds.
                        let cx=(margin+(bounds_max[0]-bounds_min[0])*0.5);
                        let cy=(margin+(bounds_max[1]-bounds_min[1])*0.5);
                        *canvas_pan=egui::vec2(canvas.width()*0.5-cx* *canvas_zoom,
                            canvas.height()*0.5-cy* *canvas_zoom);
                        *status=maker_text("maker.audit.routing_fitted", "Optimized routing and fitted graph workspace to its contents (Undo available)");
                    } else {
                        *status=maker_text("maker.audit.routing_no_candidate", "Routing unchanged: no valid candidate ({0} tested)").replace("{0}", &rejected.to_string());
                    }
                } else {
                    // Repair only geometry when modules are moved or wired. Never
                    // rearrange modules except via the explicit toolbar action.
                    // A blocked connection must never erase routes for other wires.
                    // Recompute from the measured port geometry on every frame,
                    // including the first one, without requiring module movement.
                    let separated=maker_routing::route_all_separated(graph,&measured_ports,&boxes_now,*canvas_zoom);
                    match separated {
                        Ok(updated)=>*routes=updated,
                        Err(separation_error)=>{
                            // The all-graph validator rejects layouts containing
                            // overlapping module rectangles, even when individual
                            // connections have perfectly valid routes. Candidate
                            // selection must never depend on Optimize Routing to
                            // make the first set of wires visible.
                            let mut repaired=Routes::new();
                            let mut failures=Vec::new();
                            for connection in &graph.connections {
                                let k=maker_routing::key(connection);
                                match measured_ports.get(&k) {
                                    Some(pair)=>match maker_routing::route(
                                        pair.from,pair.to,&boxes_now,connection.from,connection.to) {
                                        Ok(path)=>{repaired.insert(k,path);},
                                        Err(error)=>failures.push(format!("{k:?}: {error}")),
                                    },
                                    None=>failures.push(maker_text("maker.audit.routing_port_geometry", "{0}: port geometry missing").replace("{0}", &format!("{k:?}"))),
                                }
                            }
                            // Retain a previously computed path only for the same
                            // connection; never carry a route over to a different
                            // candidate connection key.
                            for connection in &graph.connections {
                                let k=maker_routing::key(connection);
                                if !repaired.contains_key(&k) {
                                    if let Some(path)=routes.get(&k) {
                                        repaired.insert(k,path.clone());
                                    }
                                }
                            }
                            let visible=repaired.len();
                            *routes=repaired;
                            if !failures.is_empty() {
                                *status=maker_text("maker.audit.routing_summary", "Routing: {0}/{1} wires visible; {2} failed. First: {3}. Lane routing: {4}").replace("{0}", &visible.to_string()).replace("{1}", &graph.connections.len().to_string()).replace("{2}", &failures.len().to_string()).replace("{3}", &failures[0]).replace("{4}", &separation_error.to_string());
                            }
                        }
                    }
                }
                let painter=ctx.layer_painter(egui::LayerId::new(egui::Order::Background,egui::Id::new("maker_wire_layer"))).with_clip_rect(canvas);
                let wire_paths: Vec<(Vec<egui::Pos2>,egui::Color32)> = graph.connections.iter().filter_map(|c| {
                    if matches!(*dragging_wire, Some(WireDrag::Existing(wire)) if wire == *c) { return None; }
                    let a=*output_ports.get(&(c.from,c.from_port))?;
                    let b=*input_ports.get(&(c.to,c.to_port))?;
                    let ty=graph.node(c.from)?.output_port(c.from_port)?.ty;
                    let color=port_color(&ty);
                    // Never draw a fallback path that could cross a module or
                    // appear to connect anywhere other than its actual port.
                    let path:Vec<egui::Pos2>=routes.get(&maker_routing::key(c))?
                        .iter().map(|v|egui::pos2(v[0]* *canvas_zoom+origin.x,v[1]* *canvas_zoom+origin.y)).collect();
                    Some((path,color))
                }).collect();
                for (index,(path,color)) in wire_paths.iter().enumerate() {
                    let bridged = bridge_crossings(index, path, &wire_paths);
                    painter.add(egui::Shape::line(bridged,egui::Stroke::new(2.5,*color)));
                }
                // Compatibility rings are drawn in a separate foreground pass below.
                // Drawing them on the Middle wire layer hides them behind node bodies.
                if let (Some(drag), Some(pointer)) = (*dragging_wire, pointer_pos) {
                    let endpoints = match (drag, output_drop) {
                        (WireDrag::Existing(old), Some(_)) => input_ports.get(&(old.to, old.to_port)).map(|&end| (pointer, end)),
                        _ => output_ports.get(&drag.source()).map(|&start| (start, pointer)),
                    };
                    if let Some((start, end)) = endpoints {
                        painter.add(egui::Shape::line(
                            orthogonal_wire(start, end),
                            egui::Stroke::new(2.5, egui::Color32::from_rgb(255, 196, 92)),
                        ));
                    }
                }
                // Edge-triggered auto-pan during an actual node-header drag.
                // Move the viewport and the dragged node by equal screen-space
                // amounts: the node stays under the pointer without jumping.
                if active_node_drag {
                    if let Some(pointer)=ctx.input(|i|i.pointer.interact_pos()) {
                        let zone=32.0_f32;
                        let edge_speed=|distance:f32| -> f32 {
                            if distance>=zone {0.0} else {
                                let strength=((zone-distance)/zone).clamp(0.0,1.0);
                                100.0*strength+500.0*strength*strength
                            }
                        };
                        let dx=edge_speed(pointer.x-canvas.left())
                            -edge_speed(canvas.right()-pointer.x);
                        let dy=edge_speed(pointer.y-canvas.top())
                            -edge_speed(canvas.bottom()-pointer.y);
                        let dt=ctx.input(|i|i.stable_dt).clamp(0.0,0.05);
                        let movement=egui::vec2(dx,dy)*dt;
                        if movement.length_sq()>0.0 {
                            *canvas_pan+=movement;
                            if let Some(id)=*selected {
                                if let Some(n)=graph.node_mut(id) {
                                    n.pos[0]-=movement.x/ *canvas_zoom;
                                    n.pos[1]-=movement.y/ *canvas_zoom;
                                }
                            }
                            ctx.request_repaint();
                        }
                    }
                }
                // Keep the scrollable workspace large enough for every module,
                // including rows created by Add All, candidate restoration, and
                // automatic layout. Previously only node dragging expanded it,
                // so the vertical thumb could reach its end above the last rows.
                // Bounds are monotonic: ordinary scrolling must not grow them.
                const WORKSPACE_CLEARANCE: f32 = 64.0;
                for node in &graph.nodes {
                    let port_extent=staggered_port_height(node);
                    let height=110.0_f32.max(55.0+port_extent);
                    workspace_min[0]=workspace_min[0].min(node.pos[0]-WORKSPACE_CLEARANCE);
                    workspace_min[1]=workspace_min[1].min(node.pos[1]-WORKSPACE_CLEARANCE);
                    workspace_max[0]=workspace_max[0].max(node.pos[0]+186.0+WORKSPACE_CLEARANCE);
                    workspace_max[1]=workspace_max[1].max(node.pos[1]+height+WORKSPACE_CLEARANCE);
                }
                // Wire detours can extend beyond module frames, and must also
                // be reachable with the scrollbars at every supported zoom.
                for path in routes.values() {
                    for point in path {
                        workspace_min[0]=workspace_min[0].min(point[0]-WORKSPACE_CLEARANCE);
                        workspace_min[1]=workspace_min[1].min(point[1]-WORKSPACE_CLEARANCE);
                        workspace_max[0]=workspace_max[0].max(point[0]+WORKSPACE_CLEARANCE);
                        workspace_max[1]=workspace_max[1].max(point[1]+WORKSPACE_CLEARANCE);
                    }
                }
                // Workspace boundaries are stable under scrollbar movement.
                // Only a node being actively dragged may grow the workspace
                // beyond the actual graph content.
                let view_size=[canvas.width()/ *canvas_zoom,canvas.height()/ *canvas_zoom];
                if active_node_drag {
                    for node in &graph.nodes {
                        let port_extent=staggered_port_height(node);
                        let height=110.0_f32.max(55.0+port_extent);
                        workspace_min[0]=workspace_min[0].min(node.pos[0]-48.0);
                        workspace_min[1]=workspace_min[1].min(node.pos[1]-48.0);
                        workspace_max[0]=workspace_max[0].max(node.pos[0]+186.0+48.0);
                        workspace_max[1]=workspace_max[1].max(node.pos[1]+height+48.0);
                    }
                    // Grow in the direction of an edge-triggered drag only.
                    // Do not expand merely because the viewport is near an edge.
                    if let Some(pointer)=ctx.input(|i|i.pointer.interact_pos()) {
                        let edge=32.0;
                        let view_min=[-canvas_pan.x/ *canvas_zoom,-canvas_pan.y/ *canvas_zoom];
                        for axis in 0..2 {
                            let (coord,lo,hi)=if axis==0 {(pointer.x,canvas.left(),canvas.right())}
                                else {(pointer.y,canvas.top(),canvas.bottom())};
                            if coord<=lo+edge && view_min[axis]<=workspace_min[axis]+view_size[axis]*0.2 {
                                workspace_min[axis]-=view_size[axis].max(250.0);
                            }
                            if coord>=hi-edge && view_min[axis]+view_size[axis]>=workspace_max[axis]-view_size[axis]*0.2 {
                                workspace_max[axis]+=view_size[axis].max(250.0);
                            }
                        }
                    }
                }
                // Keep the visible region inside the finite current workspace.
                // This also handles zooming out beyond the current workspace size.
                for axis in 0..2 {
                    let extent=workspace_max[axis]-workspace_min[axis];
                    if extent<view_size[axis] {
                        let center=(workspace_min[axis]+workspace_max[axis])*0.5;
                        workspace_min[axis]=center-view_size[axis]*0.5;
                        workspace_max[axis]=center+view_size[axis]*0.5;
                    }
                    // Do not clamp the viewport here. Center Graph and
                    // Optimize Routing intentionally position graph content
                    // independently of scrollbar limits, particularly when
                    // zoomed in. The scrollbar interaction itself clamps its
                    // own requested position. A per-frame clamp here caused
                    // one-frame centering followed by a snap to the corner.
                }
                // Scrollbar widgets normally win hit testing over graph-node
                // Areas, but must stay below modal dialogs. Optimization owns
                // its modal even when the worker has finished (terminal status
                // or A/B review), so use dialog_open, not waiting/reviewing.
                let optimization_modal_open = optimization.dialog_open();
                let scrollbars_interactive = glsl_export_dialog.is_none() && mp4_export_dialog.is_none()
                    && !*about_open && !optimization_modal_open;
                ui.with_layer_id(egui::LayerId::new(
                    if *about_open || project_dialog.is_some() || unsaved_action.is_some() || glsl_export_dialog.is_some() || mp4_export_dialog.is_some()
                        || optimization_modal_open {
                        egui::Order::Background
                    } else {
                        egui::Order::Foreground
                    },
                    egui::Id::new("maker_graph_scrollbar_interaction")), |ui| {
                    graph_scrollbar(ui,canvas,available,true,canvas_pan,*canvas_zoom,
                        workspace_min[0],workspace_max[0],scrollbars_interactive);
                    graph_scrollbar(ui,canvas,available,false,canvas_pan,*canvas_zoom,
                        workspace_min[1],workspace_max[1],scrollbars_interactive);
                });
                ui.allocate_rect(available,egui::Sense::hover());
            });
            // Node Areas use Middle order so their painted bodies are above the
            // Background CentralPanel. They are non-interactable whenever the
            // pointer is outside the graph canvas, including the header region.
            // Do not reorder the header or node layers after widget interaction:
            // that changes paint order without updating already-computed responses.
            // Module-attached editor is a foreground Area, not a Popup. Its
            // lifetime is independent of nested color-picker popups.
            // The contents are only interactive while the editor is open.
            let editor_id = egui::Id::new("maker_attached_parameter_editor");
            let is_open = parameter_popup.is_some();
            let progress = ctx.animate_bool_with_time(editor_id, is_open, 0.18);
            if let Some(id) = *parameter_popup {
                if graph.node(id).is_none() { *parameter_popup = None; }
            }
            *parameter_wheel_rect = egui::Rect::NOTHING;
            let mut alias_editor = ctx.data(|data| data.get_temp::<(usize, NodeId, String, String)>(alias_editor_id))
                .filter(|(tab, node, _, _)| *tab == active_tab_index && *parameter_popup == Some(*node));
            if let Some(id) = *parameter_popup {
                if let Some((anchor_id, anchor_pos)) = editor_anchor {
                    if anchor_id == id {
                        let bounds = *canvas_rect;
                        let width = 360.0_f32.min((bounds.width() - 16.0).max(200.0));
                        let max_height = (bounds.height() - 16.0).max(120.0);
                        let target_height = 410.0_f32.min(max_height);
                        // The panel unfolds directly below the module. Keep its
                        // horizontal origin aligned with the module's left edge.
                        let x = anchor_pos.x.clamp(bounds.left() + 8.0,
                            (bounds.right() - width - 8.0).max(bounds.left() + 8.0));
                        // Preserve the bottom-edge attachment. If the module is
                        // near the bottom, reduce the panel's visible height and
                        // scroll its controls rather than overlay the module.
                        let y = anchor_pos.y;
                        let room_below = (bounds.bottom() - y - 8.0).max(0.0);
                        let visible_height = target_height.min(room_below);
                        let parameter_area = egui::Area::new(egui::Id::new(("maker_parameter_area", id)))
                            .order(egui::Order::Foreground)
                            .movable(false)
                            .interactable(ctx.input(|i| {
                                i.pointer.hover_pos().is_some_and(|p| bounds.contains(p))
                            }))
                            .fixed_pos(egui::pos2(x, y))
                            .show(ctx, |ui| {
                                ui.set_clip_rect(ui.clip_rect().intersect(bounds));
                                ui.set_width(width);
                                ui.set_max_height(visible_height);
                                // Clip only the opening animation. Once expanded,
                                // nested widgets use their normal independent layers.
                                if progress < 1.0 || visible_height < target_height {
                                    let clip = egui::Rect::from_min_size(
                                        ui.min_rect().min, egui::vec2(width, visible_height * progress));
                                    ui.set_clip_rect(ui.clip_rect().intersect(clip));
                                }
                                egui::Frame::window(ui.style()).show(ui, |ui| {
                                    ui.set_width(width - 24.0);
                                    ui.horizontal(|ui| {
                                        ui.strong(maker_text("maker.audit.module_parameters", "{0} #{1} — Parameters").replace("{0}", &graph.node(id).unwrap().definition().name).replace("{1}", &id.to_string()));
                                        if ui.button("✕").on_hover_text(maker_text("maker.ui.b550a1a42934", "Close parameter editor")).clicked() {
                                            *parameter_popup = None;
                                        }
                                    });
                                    ui.separator();
                                    egui::ScrollArea::vertical()
                                        .max_height((visible_height - 64.0).max(24.0))
                                        .show(ui, |ui| {
                                            if *parameter_popup == Some(id) {
                                                let exploration = graph.connections.iter().any(|c| {
                                                    (c.from == id && graph.node(c.to).is_some_and(|n| n.module_id == "screenshaver.test.universal_test")) ||
                                                    (c.to == id && graph.node(c.from).is_some_and(|n| n.module_id == "screenshaver.test.universal_test"))
                                                }) && graph.node(id).is_some_and(|n| n.module_id != "screenshaver.test.universal_test");
                                                if let Some(node) = graph.node_mut(id) {
                                                    let current = node_alias(node).unwrap_or_default();
                                                    let (_, _, saved, draft) = alias_editor.get_or_insert_with(|| {
                                                        (active_tab_index, id, current.to_owned(), current.to_owned())
                                                    });
                                                    // Refresh after Undo/Redo or another change to the stored alias.
                                                    if saved.as_str() != current {
                                                        *saved = current.to_owned();
                                                        draft.clone_from(saved);
                                                    }
                                                    edit_module_alias(ui, node, id, saved, draft, edit_history);
                                                    ui.separator();
                                                    edit_parameters(ui, node, exploration, edit_history, active_tab_index);
                                                }

                                            }
                                        });
                                });
                            });
                        *parameter_wheel_rect = parameter_area.response.rect.intersect(bounds);
                    }
                }
            }
            if parameter_popup.is_some() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                *parameter_popup = None;
            }
            ctx.data_mut(|data| {
                if let Some(draft) = alias_editor.filter(|(_, node, _, _)| *parameter_popup == Some(*node)) {
                    data.insert_temp(alias_editor_id, draft);
                } else {
                    data.remove::<(usize, NodeId, String, String)>(alias_editor_id);
                }
            });
            if parameter_popup.is_none() || !ctx.input(|i| i.pointer.primary_down()) {
                edit_history.parameter_gesture = None;
            }
            // The code viewer is read-only and uses the original JSON loaded by
            // Maker (including bundled official definitions), not reconstructed GLSL.
            // A foreground shield prevents clicks reaching the graph and docks.
            if let Some(module_id) = examine_module.clone() {
                let library = maker_library::get();
                let module_name = library.module(&module_id)
                    .map(|module| module.name.as_str()).unwrap_or(module_id.as_str());
                let source = library.source(&module_id).unwrap_or("Module source unavailable");
                let screen = ctx.screen_rect();
                egui::Area::new(egui::Id::new("maker_examine_code_shield"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(screen.min)
                    .interactable(true)
                    .show(ctx, |ui| {
                        ui.allocate_rect(egui::Rect::from_min_size(ui.min_rect().min, screen.size()), egui::Sense::click());
                    });
                let mut window_open = true;
                let mut close_button = false;
                egui::Window::new(maker_text("maker.audit.examine_module_title", "Examine Module Code — {0}").replace("{0}", &module_name))
                    .id(egui::Id::new("maker_examine_module_code"))
                    .order(egui::Order::Foreground)
                    .open(&mut window_open)
                    .collapsible(false)
                    .resizable(true)
                    .movable(true)
                    .default_size(egui::vec2(780.0, 570.0))
                    .show(ctx, |ui| {
                        ui.label(maker_text("maker.audit.module_id", "Module ID: {0}").replace("{0}", &module_id));
                        ui.separator();
                        // The modal shield and the graph's SDL wheel handler
                        // can otherwise keep this ScrollArea from receiving wheel
                        // input. Route wheel movement to the viewer viewport,
                        // consuming it once so the underlying graph cannot pan.
                        let code_viewport = ui.available_rect_before_wrap().intersect(ui.clip_rect());
                        let code_wheel = if ui.ctx().input(|i| i.pointer.hover_pos()
                            .is_some_and(|p| code_viewport.contains(p))) {
                            ui.input_mut(|i| {
                                let delta = i.smooth_scroll_delta;
                                i.smooth_scroll_delta = egui::Vec2::ZERO;
                                delta
                            })
                        } else { egui::Vec2::ZERO };
                        egui::ScrollArea::both().auto_shrink([false, false])
                            .max_height((ui.available_height() - 38.0).max(120.0))
                            .show(ui, |ui| {
                                if code_wheel != egui::Vec2::ZERO {
                                    ui.scroll_with_delta(code_wheel);
                                }
                                ui.add(egui::Label::new(egui::RichText::new(library.source(&module_id).map(str::to_owned).unwrap_or_else(|| maker_text("maker.audit.module_source_unavailable", "Module source unavailable"))).monospace()).selectable(true));
                            });
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.button(maker_text("maker.ui.fa8f2b6c07fb", "Copy to Clipboard")).clicked() {
                                // Maker owns the SDL2 event loop; egui copy_text alone
                                // does not update the native clipboard. Queue the exact
                                // .smmod source for Maker's existing SDL2 clipboard writer.
                                *pending_clipboard=Some(source.to_owned());
                                *pending_clipboard_is_glsl=false;
                                *pending_clipboard_is_module=true;
                                *status=maker_text("maker.audit.copying_module_json", "Copying module JSON to system clipboard");
                            }
                            if ui.button(maker_text("maker.ui.7d9eb7acb13e", "Close")).clicked() { close_button = true; }
                        });
                    });
                if !window_open || close_button || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                    *examine_module = None;
                } else {
                    ctx.move_to_top(egui::LayerId::new(
                        egui::Order::Foreground, egui::Id::new("maker_examine_module_code")));
                }
            }
            // Keep Inspector controls above graph-node Areas within Middle order.
            // ComboBox popups use Foreground order, so they must remain above
            // Inspector controls rather than being occluded by them.
            if project_dialog.is_none() && unsaved_action.is_none() && glsl_export_dialog.is_none() {
                ctx.move_to_top(egui::LayerId::new(
                    egui::Order::Middle, egui::Id::new("maker_inspector_interaction")));
            }
            // Windows are created before panels in this UI pass. Raise the project
            // browser after the menu, Inspector, scrollbars and graph have all been
            // registered. This changes only the browser's z-order, not the node
            // paint order or the foreground protection of underlying controls.
            if project_dialog.is_some() {
                ctx.move_to_top(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("maker_project_file_browser"),
                ));
            }
            // Export shares the foreground order of the project browser.
            if glsl_export_dialog.is_some() {
                ctx.move_to_top(egui::LayerId::new(
                    egui::Order::Foreground, egui::Id::new("maker_export_glsl")));
            }
            // The Unsaved Changes confirmation is modal as well. Raise it above
            // the foreground menu and restore Inspector/scrollbar priority when
            // it closes (the layer choice above is evaluated each frame).
            if unsaved_action.is_some() {
                ctx.move_to_top(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("maker_unsaved_changes"),
                ));
            }

            if let Some(dialog)=mp4_export_dialog.as_mut() {
                if let Some(message)=dialog.show(ctx,graph){
                    *status=message;
                    *mp4_export_dialog=None;
                }
            }
            if *about_open {
                let dialog = egui::Modal::new(egui::Id::new("maker_about")).show(ctx, |ui| {
                    let available = ctx.content_rect().size();
                    let width = (available.x - 48.0).clamp(1.0, 360.0);
                    ui.set_width(width);
                    egui::ScrollArea::vertical()
                        .max_height((available.y - 48.0).max(1.0))
                        .show(ui, |ui| {
                            ui.heading(maker_text("maker.help.about", "About"));
                            ui.add_space(8.0);
                            let logo_width = width.min(110.0 * branding_aspect_ratio);
                            ui.add(egui::Image::new((
                                branding_texture.id(),
                                egui::vec2(logo_width, logo_width / branding_aspect_ratio),
                            )));
                            ui.heading("Screenshaver Maker");
                            ui.label(maker_text("maker.help.version", "Version {0}")
                                .replace("{0}", env!("CARGO_PKG_VERSION")));
                            ui.separator();
                            ui.add(egui::Label::new("screenshaver@proton.me").selectable(true));
                            ui.add(egui::Label::new("https://github.com/bauclair/screenshaver").selectable(true));
                            ui.label(maker_text("maker.help.license", "Open source under the GNU General Public License, version 3 (GPLv3). See LICENSE for the full terms."));
                            ui.add_space(8.0);
                            ui.button(maker_text("maker.ui.7d9eb7acb13e", "Close")).clicked()
                        }).inner
                });
                if dialog.inner || dialog.should_close() {
                    *about_open = false;
                }
            }
            // Show last so the modal stays above all graph/Inspector layers.
            optimization.show_dialog(ctx,graph,edit_history);

        });
        if graph.nodes.iter().any(|n|old_parameters.iter().find(|(id,_)|*id==n.id).is_some_and(|(_,p)|*p!=n.parameters)){graph.revision+=1;}
        if *thumbnail_workspace {
            if let Some(link)=thumbnail_plan_link.as_ref(){update_thumbnail_plan(link,graph);}
        }
        let shapes=self.context.tessellate(output.shapes,output.pixels_per_point);
        self.painter.paint_and_update_textures([dw,dh],output.pixels_per_point,&shapes,&output.textures_delta);
        if saved_thumbnail_this_frame { self.move_saved_thumbnail_to_end(); }
        // Resolve a tab X through the established close command, including its
        // unsaved-changes confirmation. Switching is internal and never saves or
        // discards the target graph; it simply makes that tab the close target.
        if let Some(index)=requested_close_tab_index {
            if self.project_open && index<=self.inactive_tabs.len()
                && self.unsaved_action.is_none() && !self.close_all_running {
                if index!=self.active_tab {self.switch_project_tab(index);}
                self.pending_menu_command=Some("close");
                self.context.request_repaint();
            }
            return self.open;
        }
        if requested_start_close_all {self.close_all_running=true;}
        if let Some(request)=requested_candidate_tab {
            self.optimization.discard();
            self.show_candidate_thumbnail(request.graph);
            self.thumbnail_plan_link=Some(request.link);
            if let Some((index,name))=request.optimize {
                self.candidate_selected=Some(index);
                self.begin_shader_optimization(name);
            }
        }
        else if let Some((name,reason))=requested_optimize_failure {
            self.optimization.start_failed(name,&reason);
            self.context.request_repaint();
        }
        else if requested_close_tab {self.close_active_project_tab();}
        else if let Some((path,graph))=requested_open_project {
            self.open_project_in_tab(path.clone(),graph);
            match maker_record_recent_project(&path) {
                Ok(updated) => self.recent_projects = updated,
                Err(error) => self.status = maker_text(
                    "maker.audit.recent_history_failed",
                    "Opened project {0}, but recent-project history could not be saved: {1}",
                ).replace("{0}", &path.display().to_string()).replace("{1}", &error),
            }
        }
        else if requested_new_tab {self.create_project_tab();}
        else if let Some(index)=requested_tab {self.switch_project_tab(index);}
        else if requested_optimize_project && self.can_optimize_project() {
            // All in-frame graph edits have been applied. Structural tab
            // requests above take precedence so work cannot target the wrong
            // project if two actions are requested in the same frame.
            self.begin_shader_optimization(self.project_name.clone());
        }
        self.advance_close_all();
        self.refresh_optimization();
        self.open
    }
    /// Request a graceful application shutdown through the existing per-project
    /// Save / Discard / Cancel workflow. A canceled confirmation leaves the
    /// editor and its project tabs intact.
    pub fn request_application_close(&mut self) {
        self.mp4_export_dialog=None;
        if !self.close_all_running {
            self.close_all_running = true;
            self.context.request_repaint();
        }
    }

    /// True only after all projects have been closed by the existing workflow.
    /// In particular, canceling a confirmation does not satisfy this condition.
    /// The close-all operation ended without closing every project (Cancel).
    pub fn application_close_cancelled(&self) -> bool {
        !self.close_all_running && self.project_open
    }

    pub fn application_close_ready(&self) -> bool {
        !self.project_open && !self.close_all_running
    }

    pub fn destroy(&mut self){self.discovery_totals.finish();self.painter.destroy();}
}
fn edit_module_alias(
    ui: &mut egui::Ui,
    node: &mut crate::maker_graph::Node,
    id: NodeId,
    saved: &mut String,
    draft: &mut String,
    history: &mut EditHistory,
) {
    ui.strong(maker_text("maker.alias.label", "Module Alias"));
    let editor = ui.add(egui::TextEdit::singleline(draft)
        .hint_text(maker_text("maker.alias.label", "Module Alias"))
        .desired_width(ui.available_width()));
    let enter = editor.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
    let (save, clear) = ui.horizontal(|ui| {
        let save = ui.button(maker_text("maker.ui.1509f561f241", "Save")).clicked();
        let clear = ui.button(maker_text("maker.alias.clear", "Clear Alias")).clicked();
        (save || enter, clear)
    }).inner;
    if save || clear {
        let alias = if clear { "" } else { draft.trim() };
        let value = (!alias.is_empty()).then_some(alias);
        if node_alias(node) != value {
            let previous = replace_node_alias(node, value.map(|value| Value::String(value.to_owned())));
            history.push(EditAction::Alias, EditState::Alias { node: id, previous });
        }
        *saved = alias.to_owned();
        draft.clone_from(saved);
    }
}

// A color input or output port is not necessarily a user-selectable color.
fn module_has_selectable_colors(module: &Module) -> bool {
    module.parameters.iter().any(|parameter| parameter.ty == "color3")
}

fn node_color_indicator_mesh(rect: egui::Rect) -> egui::Mesh {
    // Each horizontal color band spans the swatch's entire width; the
    // spectrum transitions top-to-bottom even when the swatch is narrow.
    const STOPS: [(u8, u8, u8); 7] = [
        (255, 42, 42), (255, 139, 0), (255, 234, 0), (36, 218, 60),
        (0, 215, 255), (45, 98, 255), (177, 55, 255),
    ];
    let mut mesh = egui::Mesh::default();
    for (i, &(r, g, b)) in STOPS.iter().enumerate() {
        let y = rect.top() + rect.height() * i as f32 / (STOPS.len() - 1) as f32;
        let color = egui::Color32::from_rgb(r, g, b);
        mesh.colored_vertex(egui::pos2(rect.left(), y), color);
        mesh.colored_vertex(egui::pos2(rect.right(), y), color);
        if i > 0 {
            let a = (i as u32 - 1) * 2;
            mesh.add_triangle(a, a + 1, a + 2);
            mesh.add_triangle(a + 1, a + 3, a + 2);
        }
    }
    mesh
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct NodeControlIndicators {
    colors: bool,
    speed: bool,
    rotation: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NodeControlIndicator {
    Color,
    Speed,
    Rotation,
}

impl NodeControlIndicators {
    fn for_module(module: &Module) -> Self {
        let mut result = Self { colors: module_has_selectable_colors(module), ..Self::default() };
        for parameter in &module.parameters {
            // Parameter controls, not ports, module titles, descriptions or
            // translated strings. Only editable numeric or choice parameters.
            if !matches!(parameter.ty.as_str(), "float" | "choice") {
                continue;
            }
            let label = parameter.name.to_ascii_lowercase();
            let has = |word: &str| label.split(|c: char| !c.is_ascii_alphanumeric()).any(|part| part == word);
            result.speed |= has("speed") || has("rpm")
                || label == "degrees per time" || label.contains("rotation rate")
                || label.contains("temporal frequency") || label.contains("animation frequency")
                || matches!(label.as_str(),
                    "motion frequency" | "pulse frequency" | "time frequency" |
                    "cycle frequency" | "cycles per second" | "lines per second" |
                    "tempo bpm" | "time scale" | "cycle duration" | "state duration" |
                    "transition duration" | "loop duration" | "expansion rate" |
                    "grain rate" | "shuffle interval (seconds)" | "4d spin")
                || (module.id.starts_with("screenshaver.animation.") && matches!(parameter.id.as_str(),
                    "frequency" | "duration" | "attack" | "decay" | "sustain_time" | "release"))
                // An ordinary frequency, period, rate, or step can be spatial.
                // These audited exceptions identify actual time/velocity controls.
                || matches!((module.id.as_str(), parameter.id.as_str()),
                    ("screenshaver.camera.cinematic_camera_sway", "frequency") |
                    ("screenshaver.camera.sinusoidal_path", "frequency_a" | "frequency_b") |
                    ("screenshaver.fields.capillary_ink_on_paper_2d", "wick" | "dry" | "drop_rate") |
                    ("screenshaver.fields.erosion_sediment_field_2d", "evaporation" | "deposition") |
                    ("screenshaver.fields.magnetic_domain_mosaic_2d", "sweep") |
                    ("screenshaver.fields.reaction_diffusion_field_2d", "feed" | "kill" | "step") |
                    ("screenshaver.fields.truchet_tile_distance_field_2d", "change_frequency") |
                    ("screenshaver.fields.animated_layered_particle_field", "drift") |
                    ("screenshaver.geometry.harmonic_motion_path_2d", "x1_frequency" | "x2_frequency" | "y1_frequency" | "y2_frequency") |
                    ("screenshaver.math.animated_vertical_oscillator", "period") |
                    ("screenshaver.math.periodic_pulse_gate", "frequency"));
            result.rotation |= has("rotation") || has("rotations") || has("rotate") || has("spin")
                || has("rpm") || label == "degrees per time"
                || (parameter.ty == "float" && (has("orientation") || has("yaw")
                    || label == "camera roll" || label == "view tilt"
                    || label == "angular offset" || label == "angular speed"
                    || label == "angular animation speed"))
                || (parameter.ty == "choice" && has("orientation")
                    && parameter.options.iter().any(|option| option.eq_ignore_ascii_case("Rotated")))
                || rotation_parameter_exception(module.id.as_str(), parameter.id.as_str());
            if result.speed && result.rotation {
                break;
            }
        }
        result
    }

    // Compact, independent indicators in a fixed semantic order.
    fn ordered(self) -> impl Iterator<Item = NodeControlIndicator> {
        [
            (self.colors, NodeControlIndicator::Color),
            (self.speed, NodeControlIndicator::Speed),
            (self.rotation, NodeControlIndicator::Rotation),
        ].into_iter().filter_map(|(enabled, indicator)| enabled.then_some(indicator))
    }
}

// Ambiguous labels such as Angle, Pitch, and Twist are not generally rotations.
// Retain the reviewed angle-based rotation controls in the current library.
fn rotation_parameter_exception(module_id: &str, parameter_id: &str) -> bool {
    matches!((module_id, parameter_id),
        ("screenshaver.camera.camera_roll_orientation_transformation", "pitch" | "roll") |
        ("screenshaver.geometry.rotation_3d", "xy" | "yz" | "xz" | "speed") |
        ("screenshaver.geometry.four_dimensional_rotation_transformation", "angle_xy" | "angle_xz" | "angle_xw" | "angle_yz" | "angle_yw" | "angle_zw") |
        ("screenshaver.geometry.domain_fold_3d", "angle_xz" | "angle_yz") |
        ("screenshaver.color.rgb_vector_rotation", "angle_x" | "angle_y" | "angle_z" | "speed_x" | "speed_y" | "speed_z") |
        ("screenshaver.color.yiq_hue_rotation", "angle" | "speed") |
        ("screenshaver.geometry.projected_hypercube_wireframe_field_2d", "angle_xy" | "angle_xz" | "angle_xw" | "angle_yz" | "angle_yw" | "angle_zw") |
        ("screenshaver.geometry.regular_polytope_spatial_projection_field_3d", "angle" | "speed") |
        ("screenshaver.artistic_rendition.luminance_halftone", "angle") |
        ("screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d", "angle") |
        ("screenshaver.fields.cross_shape_field_2d", "arm_angle") |
        ("screenshaver.geometry.generalized_polyhedral_projection_field_3d", "oblique_plane_angle") |
        ("screenshaver.optics.optical_lens_ghost_anamorphic_flare_2d", "angle") |
        ("screenshaver.fields.conoscopic_interference_field_2d", "axis_angle") |
        ("screenshaver.lighting.birefringent_retardation_color", "axis_angle" | "analyzer_angle") |
        ("screenshaver.fields.polarization_stokes_transformation", "axis_angle") |
        ("screenshaver.optics.fractured_dielectric_tracer_3d", "fracture_angle") |
        ("screenshaver.geometry.generalized_girih_geometric_field_2d", "angle") |
        ("screenshaver.geometry.interlaced_geometric_weave_field_2d", "angle") |
        ("screenshaver.procedural_textures.directional_brush_relief_2d", "angle") |
        ("screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d", "angle") |
        ("screenshaver.compositing.twisted_slit_scan_2d", "scan_angle") |
        ("screenshaver.fields.capillary_ink_on_paper_2d", "angle") |
        ("screenshaver.compositing.optical_feedback_chamber_2d", "twist")
    )
}

fn node_control_indicator_rects(
    button: egui::Rect, node_right: f32, indicators: NodeControlIndicators,
) -> impl Iterator<Item = (NodeControlIndicator, egui::Rect)> {
    let count = indicators.ordered().count() as f32;
    let height = button.height();
    let gap = 0.15 * height;
    // All displayed indicators share the same dimensions, including when
    // translation or extreme zoom forces a narrower strip.
    let width = (0.85 * height).min((node_right - button.right() - count * gap) / count.max(1.0));
    indicators.ordered().enumerate().filter_map(move |(index, indicator)| {
        if height <= 0.0 || width <= 0.0 {
            return None;
        }
        let left = button.right() + gap + index as f32 * (width + gap);
        Some((indicator, egui::Rect::from_min_size(
            egui::pos2(left, button.top()), egui::vec2(width, height),
        )))
    })
}

fn paint_node_motion_indicator(painter: &egui::Painter, kind: NodeControlIndicator, rect: egui::Rect) {
    let size = rect.width().min(rect.height());
    let c = rect.center();
    let stroke = egui::Stroke::new(0.105 * size, egui::Color32::WHITE);
    // Geometry is drawn directly, so no font glyphs or platform assets
    // are needed, and the canvas background remains transparent.
    match kind {
        NodeControlIndicator::Speed => {
            let top = c + egui::vec2(0.0, -0.41 * size);
            let bottom = c + egui::vec2(0.0, 0.41 * size);
            painter.line_segment([top, bottom], stroke);
            for (tip, direction) in [(top, 1.0), (bottom, -1.0)] {
                painter.add(egui::Shape::line(vec![
                    tip + egui::vec2(-0.23 * size, direction * 0.23 * size),
                    tip,
                    tip + egui::vec2(0.23 * size, direction * 0.23 * size),
                ], stroke));
            }
        }
        NodeControlIndicator::Rotation => {
            // U+1F5D8 (🗘): clockwise right and left semicircle arrows.
            // Draw the glyph's geometry in white instead of relying on
            // the presence of this rare Unicode character in the UI font.
            // The upper arrow points right; the lower one points left.
            let radius = 0.31 * size;
            for side in [1.0_f32, -1.0] {
                let mut points = Vec::with_capacity(25);
                for step in 0..=24 {
                    let angle = (135.0_f32 + 122.0 * step as f32 / 24.0).to_radians();
                    points.push(c + egui::vec2(
                        side * radius * angle.cos(),
                        side * radius * angle.sin(),
                    ));
                }
                painter.add(egui::Shape::line(points, stroke));
                painter.add(egui::Shape::convex_polygon(vec![
                    c + side * egui::vec2(-0.105 * size, -0.485 * size),
                    c + side * egui::vec2(0.15 * size, -0.31 * size),
                    c + side * egui::vec2(-0.105 * size, -0.135 * size),
                ], egui::Color32::WHITE, egui::Stroke::NONE));
            }
        }
        NodeControlIndicator::Color => {
            painter.add(egui::Shape::mesh(node_color_indicator_mesh(rect)));
        }
    }
}

fn node_parameters_button(ui: &mut egui::Ui, indicators: NodeControlIndicators, node_right: f32) -> (egui::Response, bool) {
    // Icon-only label is intentionally identical in every locale; keep
    // the localized parameter-editor tooltip for discoverability.
    const PARAMETER_BUTTON_ICONS: &str = "⚙ ↗";
    let count = indicators.ordered().count() as f32;
    let height = ui.text_style_height(&egui::TextStyle::Button);
    let room = (node_right - ui.next_widget_position().x).max(0.0);
    // If the strip ever has to shrink, w <= 4 * (room - w - gaps) / count
    // ensures the button is no wider than four of the actual indicator slots.
    let remaining = (room - count * 0.15 * height).max(0.0);
    let max_width = (3.4 * height).min(4.0 * remaining / (count + 4.0)).max(1.0);
    let response = ui.scope(|ui| {
        ui.set_max_width(max_width);
        ui.add(egui::Button::new(PARAMETER_BUTTON_ICONS).small().wrap_mode(egui::TextWrapMode::Truncate))
    }).inner;
    let mut clicked = response.clicked();
    let mut indicator_hovered = false;
    for (indicator, rect) in node_control_indicator_rects(response.rect, node_right, indicators) {
        if ui.is_rect_visible(rect) {
            paint_node_motion_indicator(&ui.painter().with_clip_rect(rect.intersect(ui.clip_rect())), indicator, rect);
        }
        indicator_hovered |= ui.input(|input| input.pointer.hover_pos().is_some_and(|pos| rect.contains(pos)));
        if response.clicked_by(egui::PointerButton::Primary)
            && response.interact_pointer_pos().is_some_and(|pos| rect.contains(pos)) {
            clicked = false;
        }
        let (id, tooltip) = match indicator {
            NodeControlIndicator::Color => ("maker_node_color_indicator",
                maker_text("maker.ui.color_controls_indicator", "This module has user-selectable colors.")),
            NodeControlIndicator::Speed => ("maker_node_speed_indicator",
                maker_text("maker.ui.speed_controls_indicator", "This module has user-selectable speed controls")),
            NodeControlIndicator::Rotation => ("maker_node_rotation_indicator",
                maker_text("maker.ui.rotation_controls_indicator", "This module has user-selectable rotation controls")),
        };
        let _ = ui.interact(rect, response.id.with(id), egui::Sense::hover()).on_hover_text(tooltip);
    }
    let response = if indicator_hovered { response } else {
        response.on_hover_text(maker_text("maker.ui.75c71fef516f", "Open parameter editor"))
    };
    (response, clicked)
}

// Use the definition's order rather than the HashMap insertion/iteration order.
fn color_parameter_ids(node: &crate::maker_graph::Node) -> Vec<String> {
    node.resolved_definition().map(|module| {
        module.parameters.iter().filter(|parameter| parameter.ty == "color3")
            .map(|parameter| parameter.id.clone()).collect()
    }).unwrap_or_default()
}

// One reversible exchange includes every color and no unrelated node state.
fn exchange_color_palette(node: &mut crate::maker_graph::Node, previous: &mut [(String, Option<Value>)]) {
    for (parameter, value) in previous {
        *value = match value.take() {
            Some(saved) => node.parameters.insert(parameter.clone(), saved),
            None => node.parameters.remove(parameter.as_str()),
        };
    }
}

fn reset_color_palette(node: &mut crate::maker_graph::Node, harmony: Harmony, seed: u64, history: &mut EditHistory) -> bool {
    let ids = color_parameter_ids(node);
    let Some(colors) = maker_color_harmony::generate(harmony, ids.len(), seed) else { return false };
    let replacements: Vec<_> = ids.into_iter().zip(colors)
        .map(|(id, rgb)| (id, Some(serde_json::json!(rgb)))).collect();
    if replacements.iter().all(|(id, value)| node.parameters.get(id) == value.as_ref()) {
        return false;
    }
    let mut previous = replacements;
    exchange_color_palette(node, &mut previous);
    history.push(EditAction::ColorReset, EditState::ColorPalette { node: node.id, previous });
    true
}

fn harmony_label(harmony: Harmony) -> String {
    match harmony {
        Harmony::Achromatic => maker_text("maker.color_harmony.achromatic", "Achromatic"),
        Harmony::Analogous => maker_text("maker.color_harmony.analogous", "Analogous"),
        Harmony::Complementary => maker_text("maker.color_harmony.complementary", "Complementary"),
        Harmony::Glasbey => maker_text("maker.color_harmony.glasbey", "Glasbey"),
        Harmony::Monochromatic => maker_text("maker.color_harmony.monochromatic", "Monochromatic"),
        Harmony::Random => maker_text("maker.color_harmony.random", "Random"),
        Harmony::SplitComplementary => maker_text("maker.color_harmony.split_complementary", "Split Complementary"),
        Harmony::Square => maker_text("maker.color_harmony.square", "Square"),
        Harmony::Tetradic => maker_text("maker.color_harmony.tetradic", "Tetradic"),
        Harmony::Triadic => maker_text("maker.color_harmony.triadic", "Triadic"),
    }
}

fn edit_color_harmony(ui: &mut egui::Ui, node: &mut crate::maker_graph::Node, history: &mut EditHistory, tab: usize) {
    let count = color_parameter_ids(node).len();
    if count < 2 {
        return;
    }
    let state_id = ui.make_persistent_id(("maker_color_harmony", tab, node.id, &node.module_id));
    let previous = ui.ctx().data_mut(|data| data.get_temp::<Harmony>(state_id))
        .filter(|harmony| harmony.compatible(count)).unwrap_or(Harmony::Random);
    let mut selected = previous;
    ui.label(maker_text("maker.color_harmony.label", "Color Harmony"));
    let mut reset = false;
    ui.horizontal_wrapped(|ui| {
        egui::ComboBox::from_id_salt(state_id.with("choice"))
            .selected_text(harmony_label(selected))
            .width(160.0)
            .show_ui(ui, |ui| {
                for harmony in Harmony::choices(count) {
                    ui.selectable_value(&mut selected, harmony, harmony_label(harmony));
                }
            });
        reset = ui.button(maker_text("maker.color_harmony.reset", "Reset"))
            .on_hover_text(maker_text("maker.color_harmony.tooltip", "Generate a new palette using the selected color harmony."))
            .clicked();
    });
    // A changed selection and an explicit Reset each generate one fresh palette.
    // Opening the editor or redrawing an unchanged selection does not edit colors.
    ui.ctx().data_mut(|data| data.insert_temp(state_id, selected));
    if reset || selected != previous {
        let seed = RandomState::new().hash_one(("maker_color_harmony", node.id));
        reset_color_palette(node, selected, seed, history);
    }
    ui.separator();
}

fn edit_parameters(ui:&mut egui::Ui,node:&mut crate::maker_graph::Node,exploration:bool, history: &mut EditHistory, tab: usize){
    let module=node.definition();
    let mut color_harmony_shown = false;
    if module.parameters.is_empty(){ui.small(maker_module_text(&module, "description", &module.description));}
    if exploration {ui.small(maker_text("maker.interface4.12", "Test exploration: expanded numeric range (3×), Shift for fine adjustment."));}
    let spur = module.id == "screenshaver.patterns.spur_gear_train_2d";
    let sizing = node.parameters.get("sizing").and_then(Value::as_f64).unwrap_or(0.0).round() as usize;
    let gear_count = node.parameters.get("count").and_then(Value::as_f64).unwrap_or(4.0).round() as usize;
    for p in &module.parameters {
        let spur_style_filter = spur && matches!(p.id.as_str(), "allow_plain" | "allow_spoked" | "allow_hubless");
        if spur_style_filter && sizing==0 { continue; }
        if spur {
            if (p.id == "period" && sizing != 2) || (p.id == "gear_seed" && sizing != 1) {
                continue;
            }
            if let Some(index) = p.id.strip_prefix("size_").or_else(|| p.id.strip_prefix("body_")).and_then(|id| id.parse::<usize>().ok()) {
                if sizing != 0 || index > gear_count { continue; }
            }
        }
        // Keep the palette-wide controls beside the first color parameter, even
        // when numeric/choice controls occupy most of the scrollable editor.
        // Run before borrowing the parameter: Reset must update the whole palette.
        if p.ty == "color3" && !color_harmony_shown {
            edit_color_harmony(ui, node, history, tab);
            color_harmony_shown = true;
        }
        let Some(value)=node.parameters.get_mut(&p.id) else {continue};
        let before = value.clone();
        let mut merge = false;
        match p.ty.as_str(){
            "text"=>{
                let mut text=value.as_str().or_else(|| p.default.as_str()).unwrap_or("").to_owned();
                ui.label(&*module_control_label(module, "parameter", &p.id, &p.name));
                let edit = if module.id == "screenshaver.patterns.perspective_text_crawl_2d" {
                    egui::TextEdit::multiline(&mut text)
                        .desired_rows(6)
                        .char_limit(crate::maker_compiler::text_block::CRAWL_MAX_CHARS)
                } else {
                    egui::TextEdit::singleline(&mut text)
                        .char_limit(crate::maker_compiler::text_block::MAX_CHARS)
                };
                let response=ui.add(edit.id(ui.make_persistent_id((node.id, &p.id, "text"))));
                if response.changed(){
                    *value=Value::String(text);
                    merge=response.has_focus();
                } else if response.lost_focus() {
                    history.parameter_gesture = None;
                }
            }
            "choice"=>{
                let mut selected=value.as_f64().unwrap_or(0.0) as usize;
                selected=selected.min(p.options.len().saturating_sub(1));
                ui.label(&*module_control_label(module, "parameter", &p.id, &p.name));
                let option_label = |index, label: &str| {
                    module_control_label(module, "option", &format!("{}.{index}", p.id), label).into_owned()
                };
                egui::ComboBox::from_id_salt((node.id,&p.id,"choice"))
                    .selected_text(p.options.get(selected).map(|label| option_label(selected,label)).unwrap_or_else(|| maker_text("maker.audit.parameter_select", "Select")))
                    .show_ui(ui,|ui|{
                        for (index,label) in p.options.iter().enumerate(){
                            // Keep the old ring index for saved graphs, but new rings
                            // are selected independently in Tile Arrangement.
                            if module.id == "screenshaver.patterns.mosaic_tiling_field_2d"
                                && p.id == "tile_style" && index == 5 { continue; }
                            ui.selectable_value(&mut selected,index,option_label(index,label));
                        }
                    });
                if value.as_f64()!=Some(selected as f64){*value=serde_json::json!(selected as f64);}
            }
            "float" if spur_style_filter || (spur && p.id == "numbers") => {
                let mut visible = value.as_f64().or_else(|| p.default.as_f64()).unwrap_or(0.0) >= 0.5;
                let label = module_control_label(module, "parameter", &p.id, &p.name);
                if ui.checkbox(&mut visible, label.as_ref()).changed() {
                    *value = serde_json::json!(if visible { 1 } else { 0 });
                }
            }
            "float" if spur && p.id == "gear_seed" => {
                let label = module_control_label(module, "parameter", &p.id, &p.name);
                if ui.button(label.as_ref()).clicked() {
                    let seed = value.as_u64().or_else(|| value.as_f64().map(|v| v.round() as u64)).unwrap_or(0);
                    *value = serde_json::json!((seed + 1) % (p.max as u64 + 1));
                }
            }
            "float" if module.id == "screenshaver.geometry.deforming_hilbert_curve_3d" && p.id == "order" => {
                let mut order = value.as_f64().unwrap_or(2.0).round().clamp(1.0, 4.0) as i32;
                ui.label(&*module_control_label(module, "parameter", &p.id, &p.name));
                let response = ui.add(egui::Slider::new(&mut order, 1..=4));
                if response.changed() {
                    *value = serde_json::json!(order);
                    merge = response.dragged();
                }
            }
            "float" if module.id == "screenshaver.patterns.polyomino_tiling_field_2d" && p.id == "layout" => {
                // Saved graphs use offsets 0–3; the slider displays squares per piece.
                let mut squares = value.as_f64().unwrap_or(2.0).round().clamp(0.0, 3.0) as i32 + 2;
                ui.label(&*module_control_label(module, "parameter", &p.id, &p.name));
                let response = ui.add(egui::Slider::new(&mut squares, 2..=5));
                if response.changed() {
                    *value = serde_json::json!(squares - 2);
                    merge = response.dragged();
                }
            }
            "float"=>{
                // Match Control Center's draw_fine_slider: one authoritative
                // pointer-driven value calculation, with Shift = 10x finer.
                let previous=value.as_f64().unwrap_or(0.0) as f32;
                let span=(p.max-p.min).max(0.0);
                let low=if exploration && p.min<0.0 {p.min-span} else {p.min};
                let high=if exploration {p.max+2.0*span} else {p.max};
                ui.label(&*module_control_label(module, "parameter", &p.id, &p.name));
                let desired_size=egui::vec2(ui.available_width().max(80.0),ui.spacing().interact_size.y);
                let (rect,response)=ui.allocate_exact_size(desired_size,egui::Sense::click_and_drag());
                let state_id=response.id.with("maker_fine_slider_anchor");
                let shift=ui.input(|i|i.modifiers.shift);
                let pointer=response.interact_pointer_pos();
                if response.drag_started() {
                    if let Some(pos)=pointer {
                        ui.ctx().data_mut(|d|d.insert_temp(state_id,(previous,pos.x,shift)));
                    }
                }
                let mut next=previous;
                if response.dragged() {
                    if let Some(pos)=pointer {
                        let mut state=ui.ctx().data_mut(|d|d.get_temp::<(f32,f32,bool)>(state_id));
                        if state.is_none(){state=Some((previous,pos.x,shift));}
                        if let Some((mut anchor,mut anchor_x,mut was_shift))=state {
                            if was_shift!=shift {
                                anchor=previous;
                                anchor_x=pos.x;
                                was_shift=shift;
                            }
                            let sensitivity=if shift {0.1} else {1.0};
                            next=(anchor+(pos.x-anchor_x)/rect.width().max(1.0)
                                *(high-low)*sensitivity).clamp(low,high);
                            ui.ctx().data_mut(|d|d.insert_temp(state_id,(anchor,anchor_x,was_shift)));
                        }
                    }
                } else if response.clicked() {
                    if let Some(pos)=pointer {
                        let fraction=((pos.x-rect.left())/rect.width().max(1.0)).clamp(0.0,1.0);
                        next=low+fraction*(high-low);
                    }
                } else {
                    ui.ctx().data_mut(|d|d.remove::<(f32,f32,bool)>(state_id));
                }
                if (next-previous).abs()>f32::EPSILON {
                    *value=serde_json::json!(next);
                    merge = response.dragged();
                }
                let fraction=((next-low)/(high-low).max(f32::EPSILON)).clamp(0.0,1.0);
                let visuals=if response.dragged(){&ui.visuals().widgets.active}
                    else if response.hovered(){&ui.visuals().widgets.hovered}
                    else {&ui.visuals().widgets.inactive};
                let track=egui::Rect::from_center_size(rect.center(),egui::vec2(rect.width(),4.0));
                ui.painter().rect_filled(track,2.0,visuals.bg_fill);
                let knob=egui::pos2(rect.left()+fraction*rect.width(),rect.center().y);
                ui.painter().circle_filled(knob,7.0,visuals.fg_stroke.color);
                if (module.id=="screenshaver.geometry.spirographic_gear_curve_field_3d"
                    && matches!(p.id.as_str(),"rpm_x"|"rpm_y"|"rpm_z"|"pen_rpm"))
                    || (matches!(module.id.as_str(),"screenshaver.dynamics.geodesic_surface_wave_field_3d"|"screenshaver.geometry.axially_modulated_oblique_lattice_field_3d")
                    && matches!(p.id.as_str(),"rpm_x"|"rpm_y"|"rpm_z"))
                    || (module.id=="screenshaver.volumetrics.supernova_remnant_pulsar_field_3d"
                    && matches!(p.id.as_str(),"rx"|"ry"|"rz"|"pulsar_rpm"|"wobble_rpm")) {
                    let mut rpm=next;
                    let precise=ui.add(egui::DragValue::new(&mut rpm).range(low..=high).speed(0.05).fixed_decimals(2));
                    if precise.changed() {
                        *value=serde_json::json!(rpm);
                        merge=precise.dragged();
                    }
                } else {
                    ui.label(format!("{next:.2}"));
                }
            }
            "color3"=>{
                if let Some(a)=value.as_array(){
                    if a.len()==3{
                        let mut rgb=[a[0].as_f64().unwrap_or(0.0) as f32,a[1].as_f64().unwrap_or(0.0) as f32,a[2].as_f64().unwrap_or(0.0) as f32];
                        ui.label(&*module_control_label(module, "parameter", &p.id, &p.name));
                        if ui.color_edit_button_rgb(&mut rgb).changed(){
                            *value=serde_json::json!(rgb);
                            merge = ui.input(|i| i.pointer.primary_down() || i.pointer.button_released(egui::PointerButton::Primary));
                        }
                    }
                }
            }
            _=>{}
        }
        if before != *value {
            history.record_parameter(node.id, &p.id, before, merge);
        }
    }
}

fn port_color(ty:&str)->egui::Color32{
    match ty {
        "float"=>egui::Color32::from_rgb(104,195,237),
        "vec2"=>egui::Color32::from_rgb(123,207,152),
        "vec3"=>egui::Color32::from_rgb(229,173,96),
        "field2d"|"field3d"=>egui::Color32::from_rgb(224,64,251),
        crate::maker_compiler::resources::PORT_TYPE=>egui::Color32::from_rgb(255,112,138),
        crate::maker_compiler::materials::PORT_TYPE=>egui::Color32::from_rgb(99,212,203),
        crate::maker_compiler::particles2d::PORT_TYPE=>egui::Color32::from_rgb(232,101,174),
        crate::maker_compiler::particles3d::PORT_TYPE=>egui::Color32::from_rgb(197,100,224),
        crate::maker_compiler::volumes::PORT_TYPE=>egui::Color32::from_rgb(84,190,174),
        crate::maker_compiler::meshes::PORT_TYPE=>egui::Color32::from_rgb(255,197,75),
        crate::maker_compiler::curves3d::PORT_TYPE=>egui::Color32::from_rgb(236,137,75),
        crate::maker_compiler::curves::PORT_TYPE=>egui::Color32::from_rgb(236,185,91),
        _=>egui::Color32::GRAY,
    }
}

/// Right-angle routing with two horizontal runs and a vertical middle segment.
fn orthogonal_wire(a: egui::Pos2,b: egui::Pos2)->Vec<egui::Pos2>{
    let mid = if b.x >= a.x + 32.0 { (a.x+b.x)*0.5 } else { a.x+24.0 };
    vec![a,egui::pos2(mid,a.y),egui::pos2(mid,b.y),b]
}

/// Add a semicircular jump on the vertical segment where another wire's
/// horizontal segment crosses it. This is presentation-only, never connectivity.
fn bridge_crossings(index:usize,path:&[egui::Pos2],all:&[(Vec<egui::Pos2>,egui::Color32)])->Vec<egui::Pos2>{
    if path.len()<2{return path.to_vec()}
    let mut result=vec![path[0]];
    for segment in path.windows(2){
        let a=segment[0];let b=segment[1];
        if (a.x-b.x).abs()>0.1 || (a.y-b.y).abs()<18.0 {result.push(b);continue}
        let direction=if b.y>=a.y{1.0}else{-1.0};
        let mut crossings=Vec::new();
        for (other_index,(other,_)) in all.iter().enumerate(){
            if index==other_index {continue}
            for horizontal in other.windows(2){
                let c=horizontal[0];let d=horizontal[1];
                if (c.y-d.y).abs()>0.1{continue}
                if a.x>c.x.min(d.x)+7.0 && a.x<c.x.max(d.x)-7.0 &&
                    c.y>a.y.min(b.y)+9.0 && c.y<a.y.max(b.y)-9.0 {crossings.push(c.y);}
            }
        }
        crossings.sort_by(|x,y|if direction>0.0{x.total_cmp(y)}else{y.total_cmp(x)});
        crossings.dedup_by(|x,y|(*x-*y).abs()<13.0);
        let mut last=a.y;
        for y in crossings {
            if (y-last)*direction<12.0 || (b.y-y)*direction<9.0{continue}
            let radius=6.0;
            result.push(egui::pos2(a.x,y-radius*direction));
            for step in 1..=12{
                let theta=std::f32::consts::PI*(step as f32/12.0);
                result.push(egui::pos2(a.x+radius*theta.sin(),y-radius*direction*theta.cos()));
            }
            last=y+radius*direction;
        }
        result.push(b);
    }
    result
}

// Keep synthetic names from older projects stable on disk and localize them for display.
fn workspace_port_label<'a>(
    module: &Module,
    unresolved: bool,
    port: &'a crate::maker_module::Port,
    index: usize,
    input: bool,
) -> std::borrow::Cow<'a, str> {
    let prefix = if input { "saved_input_" } else { "saved_output_" };
    if matches!(port.ty.as_str(),crate::maker_compiler::resources::PORT_TYPE|crate::maker_compiler::materials::PORT_TYPE|crate::maker_compiler::curves::PORT_TYPE|crate::maker_compiler::curves3d::PORT_TYPE|crate::maker_compiler::particles2d::PORT_TYPE|crate::maker_compiler::particles3d::PORT_TYPE|crate::maker_compiler::volumes::PORT_TYPE|crate::maker_compiler::meshes::PORT_TYPE) {
        let key=match port.id.as_str(){
            "particles_in2d"|"particles_out2d"=>"maker.particle2.port",
            "particles_in3d"|"particles_out3d"=>"maker.particle3.port",
            "density_volume3d"=>"maker.volume.port",
            "indexed_mesh3d"=>"maker.mesh.port",
            "curve_stream3d"=>"maker.curve3d.port",
            "curve_path3d"=>"maker.curve3d.path",
            "curve_a3d"=>"maker.curve3d.a",
            "curve_b3d"=>"maker.curve3d.b",
            "curve_stream2d"=>"maker.curve.port",
            "curve_a2d"=>"maker.curve.a",
            "curve_b2d"=>"maker.curve.b",
            "material3d"=>"maker.material.port",
            "material_a3d"=>"maker.material.a",
            "material_b3d"=>"maker.material.b",
            "scalar_buffer"=>"maker.resource.scalar_buffer",
            "source_buffer"=>"maker.resource.source_buffer",
            "guide_buffer"=>"maker.resource.guide_buffer",
            "filtered_buffer"=>"maker.resource.filtered_buffer",
            "height_buffer"=>"maker.resource.height_buffer",
            "rgb_buffer"=>"maker.resource.rgb_buffer",
            "depth_buffer"=>"maker.resource.depth_buffer",
            "tip_buffer"=>"maker.resource.tip_buffer",
            "source_rgb_buffer"=>"maker.resource.source_rgb_buffer",
            "previous_rgb_buffer"=>"maker.resource.previous_rgb_buffer",
            "scalar_a_buffer"=>"maker.resource.scalar_a_buffer",
            "scalar_b_buffer"=>"maker.resource.scalar_b_buffer",
            "previous_scalar_a_buffer"=>"maker.resource.previous_scalar_a_buffer",
            "previous_scalar_b_buffer"=>"maker.resource.previous_scalar_b_buffer",
            "previous_source_buffer"=>"maker.resource.previous_source_buffer",
            "previous_guide_buffer"=>"maker.resource.previous_guide_buffer",
            "previous_rgb_a_buffer"=>"maker.resource.previous_rgb_a_buffer",
            "previous_rgb_b_buffer"=>"maker.resource.previous_rgb_b_buffer",
            "previous_source_rgb_buffer"=>"maker.resource.previous_source_rgb_buffer",
            "previous_offset_buffer"=>"maker.resource.previous_offset_buffer",
            "warped_rgb_buffer"=>"maker.resource.warped_rgb_buffer",
            "background_buffer"=>"maker.resource.background_buffer",
            "stop_depth_buffer"=>"maker.resource.stop_depth_buffer",
            "offset_buffer"=>"maker.resource.offset_buffer",
            "gradient_buffer"=>"maker.resource.gradient_buffer",
            "normal_buffer"=>"maker.resource.normal_buffer",
            "mask_buffer"=>"maker.resource.mask_buffer",
            "rgb_a_buffer"=>"maker.resource.rgb_a_buffer",
            "rgb_b_buffer"=>"maker.resource.rgb_b_buffer",
            "surface_rgb_buffer"=>"maker.resource.surface_rgb_buffer",
            "surface_mask_buffer"=>"maker.resource.surface_mask_buffer",
            _=>return std::borrow::Cow::Borrowed(&port.name),
        };
        return std::borrow::Cow::Owned(runtime_text_or_factory_english(key));
    }
    if unresolved && port.id.strip_prefix(prefix).and_then(|suffix| suffix.parse::<usize>().ok()) == Some(index) {
        let label = if input {
            runtime_text_or_factory_english("maker.workspace.recovered_input")
        } else {
            runtime_text_or_factory_english("maker.workspace.recovered_output")
        };
        std::borrow::Cow::Owned(label.replace("{number}", &(index + 1).to_string()))
    } else {
        module_control_label(module, if input { "input" } else { "output" }, &port.id, &port.name)
    }
}

/// Explain the port contract and the exact validation outcome for the selected source.
fn port_hint(graph: &Graph, to: NodeId, to_port: usize,
    pending: Option<(NodeId, usize)>, dragging: Option<(NodeId, usize)>) -> String {
    let Some(node) = graph.node(to) else { return maker_text("maker.audit.missing_destination", "Destination node missing") };
    let Some(port) = node.input_port(to_port) else { return maker_text("maker.audit.missing_input_port", "Input port missing") };
    let name = workspace_port_label(node.definition(), node.unresolved(), &port, to_port, true);
    let ty = port.ty.as_str();
    let occupied = graph.input_connection(to, to_port).is_some();
    let mut hint = maker_text("maker.interface4.23", "{0} input ({1})\nOne incoming connection; a new source replaces the old one.").replace("{0}", name.as_ref()).replace("{1}", ty);
    if port.id=="previous_rgb_buffer" && ty==crate::maker_compiler::resources::PORT_TYPE {
        hint.push_str(&runtime_text_or_factory_english("maker.resource.previous_rgb_buffer_tip"));
    }else if ty==crate::maker_compiler::resources::PORT_TYPE && port.id.starts_with("previous_"){
        hint.push_str(&runtime_text_or_factory_english("maker.resource.previous_sample_tip"));
    }
    if ty==crate::maker_compiler::meshes::PORT_TYPE {hint.push_str(&runtime_text_or_factory_english("maker.mesh.tip"));}
    if ty==crate::maker_compiler::volumes::PORT_TYPE {hint.push_str(&runtime_text_or_factory_english("maker.volume.tip"));}
    if ty==crate::maker_compiler::particles3d::PORT_TYPE {
        let key=match node.module_id.as_str(){
            crate::maker_compiler::particles3d::BEZIER=>"maker.particle3.bezier_tip",
            crate::maker_compiler::particles3d::SPHERES=>"maker.particle3.spheres_tip",
            crate::maker_compiler::particles3d::ROTATE=>"maker.particle3.rotate_tip",
            _=>"maker.particle3.envelope_tip",
        };
        hint.push_str(&runtime_text_or_factory_english(key));
    }
    if ty==crate::maker_compiler::particles2d::PORT_TYPE {
        let key=match node.module_id.as_str(){
            "screenshaver.fields.independent_floating_particle_field_2d"=>"maker.particle2.disc_tip",
            "screenshaver.patterns.perspective_streak_field_2d"=>"maker.particle2.streak_tip",
            "screenshaver.animation.particle_lifetime_envelope"=>"maker.particle2.envelope_tip",
            _=>"maker.particle2.vortex_tip",
        };
        hint.push_str(&runtime_text_or_factory_english(key));
    }
    if ty==crate::maker_compiler::curves3d::PORT_TYPE {
        hint.push_str(&runtime_text_or_factory_english(if port.id=="curve_path3d"{"maker.curve3d.path_tip"}else{"maker.curve3d.rail_tip"}));
    }
    if ty==crate::maker_compiler::curves::PORT_TYPE {
        hint.push_str(&runtime_text_or_factory_english("maker.curve.rail_tip"));
    }
    if ty==crate::maker_compiler::materials::PORT_TYPE {
        hint.push_str(&runtime_text_or_factory_english(if node.module_id==crate::maker_compiler::materials::GGX_ID{"maker.material.ggx_tip"}else{"maker.material.pair_tip"}));
    }
    if occupied {
        hint.push_str(&maker_text("maker.interface4.25", "\nCurrently connected."));
        hint.push_str(&runtime_text_or_factory_english("maker.wire.drag_hint"));
    }
    if let Some((from, from_port)) = dragging.or(pending) {
        match graph.check_connection(from, from_port, to, to_port) {
            Ok(()) => hint.push_str(&maker_text("maker.interface4.26", "\nCompatible: connect here.")),
            Err(reason) => hint.push_str(&runtime_text_or_factory_english("maker.workspace.cannot_connect").replace("{reason}", &reason)),
        }
    } else {
        hint.push_str(&maker_text("maker.interface4.27", "\nClick a source output first; click this input without a source to disconnect."));
    }
    hint
}

/// Approved AK-02B Separation palette. Slots are permanent; never reorder or recycle.
/// Each entry is (sRGB background, white foreground). Slots 23–32 are reserved.
const MAKER_CATEGORY_PALETTE: [(u32, bool); 32] = [
    (0x1cf800, false), // 1: animation
    (0xff3cff, false), // 2: artistic_rendition
    (0x0424ff, true), // 3: camera
    (0xa06c00, false), // 4: color
    (0x20c4ff, false), // 5: compositing
    (0x84007c, true), // 6: coordinates
    (0xffc074, false), // 7: dynamics
    (0x085868, true), // 8: environment
    (0xff0c5c, false), // 9: fields
    (0x8c70d0, false), // 10: fractals
    (0x00ac0c, false), // 11: geometry
    (0xecacfc, false), // 12: lighting
    (0x6c2000, true), // 13: materials
    (0x009498, false), // 14: math
    (0x341898, true), // 15: noise
    (0x7ce4b0, false), // 16: optics
    (0x8400ff, true), // 17: particles
    (0x007404, true), // 18: patterns
    (0xd48888, false), // 19: procedural_textures
    (0xcc0ca8, true), // 20: test
    (0xb80418, true), // 21: third-party
    (0xb8a400, false), // 22: volumetrics
    (0x84546c, true), // 23: reserved
    (0x0068c4, true), // 24: reserved
    (0x0c4800, true), // 25: reserved
    (0xc8dc00, false), // 26: reserved
    (0x8cb0a0, false), // 27: reserved
    (0x1c90ff, false), // 28: reserved
    (0xff64b4, false), // 29: reserved
    (0x4c3058, true), // 30: reserved
    (0x645418, true), // 31: reserved
    (0xff6000, false), // 32: reserved
];

fn maker_category_name(category: &str) -> String {
    match category {
        "animation" => maker_text("maker.category.animation.name", "Animation"),
        "artistic_rendition" => maker_text("maker.category.artistic_rendition.name", "Artistic Rendition"),
        "camera" => maker_text("maker.category.camera.name", "Camera"),
        "color" => maker_text("maker.category.color.name", "Color"),
        "compositing" => maker_text("maker.category.compositing.name", "Compositing"),
        "coordinates" => maker_text("maker.category.coordinates.name", "Coordinates"),
        "dynamics" => maker_text("maker.category.dynamics.name", "Dynamics"),
        "environment" => maker_text("maker.category.environment.name", "Environment"),
        "fields" => maker_text("maker.category.fields.name", "Fields"),
        "fractals" => maker_text("maker.category.fractals.name", "Fractals"),
        "geometry" => maker_text("maker.category.geometry.name", "Geometry"),
        "lighting" => maker_text("maker.category.lighting.name", "Lighting"),
        "materials" => maker_text("maker.category.materials.name", "Materials"),
        "math" => maker_text("maker.category.math.name", "Math"),
        "noise" => maker_text("maker.category.noise.name", "Noise"),
        "optics" => maker_text("maker.category.optics.name", "Optics"),
        "particles" => maker_text("maker.category.particles.name", "Particles"),
        "patterns" => maker_text("maker.category.patterns.name", "Patterns"),
        "procedural_textures" => maker_text("maker.category.procedural_textures.name", "Procedural Textures"),
        "test" => maker_text("maker.category.test.name", "Test"),
        "third-party" => maker_text("maker.category.third-party.name", "Third Party"),
        "volumetrics" => maker_text("maker.category.volumetrics.name", "Volumetrics"),
        "Unresolved" => maker_text("maker.category.unresolved.name", "Unresolved"),
        _ => category.to_owned(),
    }
}

fn maker_category_description(category: &str) -> String {
    match category {
        "animation" => maker_text("maker.category.animation.description", "Time-based oscillators, envelopes, timing curves and animation controllers."),
        "artistic_rendition" => maker_text("maker.category.artistic_rendition.description", "Procedural illustration, stylization, engraving and other artistic treatments."),
        "camera" => maker_text("maker.category.camera.description", "Camera paths, orientations and ray projection models."),
        "color" => maker_text("maker.category.color.description", "Palettes, gradients, color conversions and grading operations."),
        "compositing" => maker_text("maker.category.compositing.description", "Blend, mask and combine colors, fields and layers."),
        "coordinates" => maker_text("maker.category.coordinates.description", "Coordinate systems, spatial mappings, warps and transformations."),
        "dynamics" => maker_text("maker.category.dynamics.description", "Analytical motion, flows, chaotic systems and spatial deformation."),
        "environment" => maker_text("maker.category.environment.description", "Procedural surroundings, sky and environmental effects."),
        "fields" => maker_text("maker.category.fields.description", "Scalar and spatial fields for procedural structure and shading."),
        "fractals" => maker_text("maker.category.fractals.description", "Recursive and iterative mathematical structures and self-similar patterns."),
        "geometry" => maker_text("maker.category.geometry.description", "Geometric primitives, curves, surfaces, distance fields and spatial constructions."),
        "lighting" => maker_text("maker.category.lighting.description", "Illumination, shadows and analytical shading responses."),
        "materials" => maker_text("maker.category.materials.description", "Surface reflectance, scattering and material appearance."),
        "math" => maker_text("maker.category.math.description", "Mathematical functions, numerical responses and scalar utilities."),
        "noise" => maker_text("maker.category.noise.description", "Procedural random, coherent and multiscale noise functions."),
        "optics" => maker_text("maker.category.optics.description", "Refraction, diffraction, interference and other optical phenomena."),
        "particles" => maker_text("maker.category.particles.description", "Analytical particle distributions and particle-like procedural effects."),
        "patterns" => maker_text("maker.category.patterns.description", "Repeating motifs, tilings, grids and ornamental structures."),
        "procedural_textures" => maker_text("maker.category.procedural_textures.description", "Self-contained mathematical textures without external image assets."),
        "test" => maker_text("maker.category.test.description", "Diagnostic modules for testing graph and shader behavior."),
        "third-party" => maker_text("maker.category.third-party.description", "Locally installed community modules not provided by Screenshaver."),
        "volumetrics" => maker_text("maker.category.volumetrics.description", "Procedural density, fog, gas and volumetric light effects."),
        "Unresolved" => maker_text("maker.category.unresolved.description", "Missing or invalid module definitions retained in the current project."),
        _ => maker_text("maker.category.other.description", "Other procedural modules."),
    }
}

fn maker_category_slot(category: &str) -> Option<usize> {
    Some(match category.to_ascii_lowercase().as_str() {
        "animation" => 0,
        "artistic_rendition" => 1,
        "camera" => 2,
        "color" => 3,
        "compositing" => 4,
        "coordinates" => 5,
        "dynamics" => 6,
        "environment" => 7,
        "fields" => 8,
        "fractals" => 9,
        "geometry" => 10,
        "lighting" => 11,
        "materials" => 12,
        "math" => 13,
        "noise" => 14,
        "optics" => 15,
        "particles" => 16,
        "patterns" => 17,
        "procedural_textures" => 18,
        "test" => 19,
        "third-party" => 20,
        "volumetrics" => 21,
        _ => return None,
    })
}

fn maker_category_color(category: &str) -> egui::Color32 {
    let rgb = maker_category_slot(category).map(|slot| MAKER_CATEGORY_PALETTE[slot].0)
        .unwrap_or(if category.eq_ignore_ascii_case("output") { 0xbe2d1f } else { 0x535b63 });
    egui::Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

fn maker_category_foreground(category: &str) -> egui::Color32 {
    if maker_category_slot(category).map(|slot| MAKER_CATEGORY_PALETTE[slot].1).unwrap_or(true) {
        egui::Color32::WHITE
    } else { egui::Color32::BLACK }
}

fn node_header_foreground(module: &Module) -> egui::Color32 {
    if module.terminal || module.category == "Unresolved" { return egui::Color32::WHITE; }
    let category = maker_library::get().categories.get(&module.id)
        .map(String::as_str).unwrap_or("Other");
    maker_category_foreground(category)
}

#[cfg(test)]
mod maker_category_palette_tests {
    use super::*;
    #[test]
    fn permanent_assignments_and_reserves() {
        let expected = [
            ("animation", 0x1cf800),
            ("artistic_rendition", 0xff3cff),
            ("camera", 0x0424ff),
            ("color", 0xa06c00),
            ("compositing", 0x20c4ff),
            ("coordinates", 0x84007c),
            ("dynamics", 0xffc074),
            ("environment", 0x085868),
            ("fields", 0xff0c5c),
            ("fractals", 0x8c70d0),
            ("geometry", 0x00ac0c),
            ("lighting", 0xecacfc),
            ("materials", 0x6c2000),
            ("math", 0x009498),
            ("noise", 0x341898),
            ("optics", 0x7ce4b0),
            ("particles", 0x8400ff),
            ("patterns", 0x007404),
            ("procedural_textures", 0xd48888),
            ("test", 0xcc0ca8),
            ("third-party", 0xb80418),
            ("volumetrics", 0xb8a400),
        ];
        for (category, rgb) in expected.into_iter().rev() {
            assert_eq!(MAKER_CATEGORY_PALETTE[maker_category_slot(category).unwrap()].0, rgb);
        }
        assert_eq!(maker_category_slot("future-category"), None);
        assert_eq!(maker_category_slot("output"), None);
        let unique: std::collections::HashSet<_> = MAKER_CATEGORY_PALETTE.iter().map(|entry| entry.0).collect();
        assert_eq!(unique.len(), 32);
    }
}

// Graph-space port pitch includes egui's vertical item spacing at render time.
fn staggered_port_height(node: &crate::maker_graph::Node) -> f32 {
    let inputs = node.input_count() as f32;
    let outputs = node.output_count() as f32;
    (inputs * 25.0).max(if outputs > 0.0 { outputs * 25.0 + 12.5 } else { 0.0 })
}

fn node_header_color(module:&Module)->egui::Color32 {
    // The terminal Output Color node uses a neutral dark-gray header.
    if module.id == "screenshaver.output.color" {
        return egui::Color32::from_rgb(65, 70, 76);
    }
    let category = maker_library::get().categories.get(&module.id)
        .map(String::as_str).unwrap_or("Other");
    maker_category_color(category)
}

// Use the same loader-assigned category as the Module Library and node colors.
fn node_tooltip_details(module: &Module) -> String {
    if module.id == "screenshaver.output.color" { return String::new(); }
    let category = if module.category == "Unresolved" {
        "Unresolved"
    } else {
        maker_library::get().categories.get(&module.id)
            .map(String::as_str).unwrap_or("Other")
    };
    let display = maker_category_name(category);
    let mut details =format!("\n{}", maker_text("maker.detail.category", "Category: {0}").replace("{0}", &display));
    if crate::maker_compiler::is_multipass_module(&module.id) {
        details.push('\n');
        details.push_str(&multi_pass_module_label());
    }
    details
}

// Localize official module prose without changing module definitions or identifiers.
fn maker_module_text(module: &Module, field: &str, english: &str) -> String {
    if module.trust != Trust::Official || module.category == "Unresolved" || english.is_empty() {
        return english.to_owned();
    }
    maker_text(&format!("maker.metadata.{}.{}", module.id, field), english)
}

fn module_control_label<'a>(module: &Module, kind: &str, id: &str, english: &'a str) -> std::borrow::Cow<'a, str> {
    if module.trust == Trust::Official {
        let prefix = match module.id.as_str() {
            crate::maker_compiler::meshes::RASTER => "maker.geometry.indexed_mesh_rasterizer_3d",
            crate::maker_compiler::meshes::BOY => "maker.geometry.boys_surface_mapping_3d",
            crate::maker_compiler::meshes::MORIN => "maker.geometry.morin_surface_mapping_3d",
            crate::maker_compiler::meshes::PRISM => "maker.geometry.generalized_prism_antiprism_retroprism_field_3d",
            "screenshaver.geometry.poncelet_billiard_accumulation_2d" => "maker.geometry.poncelet_billiard_accumulation_2d",
            "screenshaver.geometry.hopf_fibration_fiber_field_3d" => "maker.geometry.hopf_fibration_fiber_field_3d",
            crate::maker_compiler::meshes::JITTERBUG => "maker.geometry.jitterbug_polyhedral_transformation_field_3d",
            crate::maker_compiler::meshes::KLEIN => "maker.geometry.klein_bottle_surface_mapping_3d",
            crate::maker_compiler::meshes::CATENOID => "maker.geometry.catenoid_helicoid_transformation_surface_3d",
            crate::maker_compiler::meshes::COSTA => "maker.geometry.costa_surface_mapping_3d",
            crate::maker_compiler::meshes::DUPIN => "maker.geometry.dupin_cyclide_field_3d",
            crate::maker_compiler::meshes::TORUS_KNOT => "maker.geometry.torus_knot_link_field_3d",
            crate::maker_compiler::meshes::ENNEPER => "maker.geometry.enneper_surface_mapping_3d",
            crate::maker_compiler::meshes::PETAL => "maker.geometry.generalized_petal_surface_mapping_3d",
            crate::maker_compiler::meshes::MOBIUS => "maker.geometry.generalized_mobius_strip_surface_mapping_3d",
            crate::maker_compiler::meshes::RULED => "maker.geometry.generalized_ruled_surface_mapping_3d",
            crate::maker_compiler::meshes::WAVE => "maker.geometry.gerstner_wave_surface_mapping_3d",
            crate::maker_compiler::meshes::DINI => "maker.geometry.dini_surface_mapping_3d",
            crate::maker_compiler::meshes::PROJECTIVE => "maker.geometry.projective_surface_mapping_3d",
            "screenshaver.geometry.constant_width_curve_accumulation_2d" => "maker.geometry.constant_width_curve_accumulation_2d",
            "screenshaver.geometry.pinwheel_substitution_tiling_2d" => "maker.geometry.pinwheel_substitution_tiling_2d",
            crate::maker_compiler::meshes::ROLLER => "maker.geometry.oloid_sphericon_field_3d",
            crate::maker_compiler::meshes::ARCHIM => "maker.geometry.archimedean_catalan_polyhedral_field_3d",
            "screenshaver.geometry.hyperbolic_honeycomb_field_3d" => "maker.geometry.hyperbolic_honeycomb_field_3d",
            INTERNAL_REFLECTION => "maker.optics.internal_reflection",
            "screenshaver.fields.plasma_globe_discharge_field_2d" => "maker.fields.plasma_globe_discharge_field_2d",
            "screenshaver.coordinates.iterative_inversion_fold_3d" => "maker.coordinates.iterative_inversion_fold_3d",
            "screenshaver.coordinates.multiscale_cyclic_vector_warp_3d" => "maker.coordinates.multiscale_cyclic_vector_warp_3d",
            "screenshaver.materials.procedural_opal_flake_field_3d" => "maker.materials.procedural_opal_flake_field_3d",
            "screenshaver.fields.procedural_crack_front_field_2d" => "maker.fields.procedural_crack_front_field_2d",
            "screenshaver.geometry.soap_bubble_cluster_field_3d" => "maker.geometry.soap_bubble_cluster_field_3d",
            "screenshaver.fields.volume_density_ray_integrator" => "maker.fields.volume_density_ray_integrator",
            "screenshaver.dynamics.chaotic_attractor_ribbon_accumulation_3d" => "maker.dynamics.chaotic_attractor_ribbon_accumulation_3d",
            "screenshaver.dynamics.moving_source_wavefront_accumulation_2d" => "maker.dynamics.moving_source_wavefront_accumulation_2d",
            "screenshaver.coordinates.marbling_tine_and_comb_warp_2d" => "maker.coordinates.marbling_tine_and_comb_warp_2d",
            "screenshaver.fields.sequential_pigment_drop_field_2d" => "maker.fields.sequential_pigment_drop_field_2d",
            "screenshaver.geometry.modular_cardioid_web_2d" => "maker.geometry.modular_cardioid_web_2d",
            "screenshaver.dynamics.cymatic_resonance_mandala_2d" => "maker.dynamics.cymatic_resonance_mandala_2d",
            "screenshaver.fields.wave_crest_foam_field_2d" => "maker.fields.wave_crest_foam_field_2d",
            "screenshaver.volumetrics.aurora_curtain_field_3d" => "maker.volumetrics.aurora_curtain_field_3d",
            "screenshaver.fields.aurora_curtain_field_2d" => "maker.fields.aurora_curtain_field_2d",
            "screenshaver.fields.adaptive_procedural_ray_traversal" => "maker.fields.adaptive_procedural_ray_traversal",
            "screenshaver.noise.curl_noise_field_3d" => "maker.noise.curl_noise_field_3d",
            "screenshaver.fields.branching_discharge_field_2d" => "maker.fields.branching_discharge_field_2d",
            "screenshaver.fields.looping_flame_field_2d" => "maker.fields.looping_flame_field_2d",
            "screenshaver.fractals.animated_julia_escape_field_2d" => "maker.fractals.animated_julia_escape_field_2d",
            "screenshaver.fractals.kaleidoscopic_fold_accumulation_2d" => "maker.fractals.kaleidoscopic_fold_accumulation_2d",
            "screenshaver.lighting.directional_light_band_environment_3d" => "maker.lighting.directional_light_band_environment_3d",
            "screenshaver.patterns.lattice_ring_accumulation_2d" => "maker.patterns.lattice_ring_accumulation_2d",
            "screenshaver.patterns.layered_star_field_2d" => "maker.patterns.layered_star_field_2d",
            "screenshaver.patterns.perspective_streak_field_2d" => "maker.patterns.perspective_streak_field_2d",
            "screenshaver.procedural_textures.directional_brush_relief_2d" => "maker.procedural_textures.directional_brush_relief_2d",
            "screenshaver.volumetrics.radial_emission_density_field_3d" => "maker.volumetrics.radial_emission_density_field_3d",
            "screenshaver.optics.projected_water_caustics" => "maker.optics.projected_water_caustics",
            "screenshaver.procedural_textures.marble_vein_field_3d" => "maker.procedural_textures.marble_vein_field_3d",
            "screenshaver.procedural_textures.sparse_cellular_particle_field_3d" => "maker.procedural_textures.sparse_cellular_particle_field_3d",
            "screenshaver.geometry.parametric_bridge_tube_field_3d" => "maker.geometry.parametric_bridge_tube_field_3d",
            "screenshaver.fields.generalized_spatial_braid_field_3d" => "maker.fields.generalized_spatial_braid_field_3d",
            "screenshaver.geometry.polyhedral_edge_network_field_3d" => "maker.geometry.polyhedral_edge_network_field_3d",
            "screenshaver.geometry.recursive_botanical_branch_field_3d" => "maker.geometry.recursive_botanical_branch_field_3d",
            "screenshaver.fields.viviani_curve_field_3d" => "maker.fields.viviani_curve_field_3d",
            "screenshaver.geometry.superquadric_surface_field_3d" => "maker.geometry.superquadric_surface_field_3d",
            "screenshaver.geometry.triply_periodic_surface_field_3d" => "maker.geometry.triply_periodic_surface_field_3d",
            "screenshaver.geometry.gyroid_surface_field_3d" => "maker.geometry.gyroid_surface_field_3d",
            "screenshaver.geometry.depth_coupled_harmonic_surface_field_3d" => "maker.geometry.depth_coupled_harmonic_surface_field_3d",
            "screenshaver.geometry.generalized_annular_cross_section_field_3d" => "maker.geometry.generalized_annular_cross_section_field_3d",
            "screenshaver.geometry.axial_harmonic_tube_field_3d" => "maker.geometry.axial_harmonic_tube_field_3d",
            "screenshaver.fields.villarceau_circle_field_3d" => "maker.fields.villarceau_circle_field_3d",
            "screenshaver.geometry.spherical_loxodrome_field_3d" => "maker.geometry.spherical_loxodrome_field_3d",
            "screenshaver.geometry.regular_polytope_spatial_projection_field_3d" => "maker.geometry.regular_polytope_spatial_projection_field_3d",
            "screenshaver.fields.bidirectional_path_pulse" => "maker.fields.bidirectional_path_pulse",
            "screenshaver.coordinates.polar_coordinate_mapping_2d" => "maker.coordinates.polar_coordinate_mapping_2d",
            "screenshaver.geometry.gothic_vault_tracery_field_3d" => "maker.geometry.gothic_vault_tracery_field_3d",
            "screenshaver.geometry.procedural_city_block_field_3d" => "maker.geometry.procedural_city_block_field_3d",
            "screenshaver.particles.live_fish_school_field_2d" => "maker.particles.live_fish_school_field_2d",
            "screenshaver.particles.interactive_vortex_particles_2d" => "maker.particles.interactive_vortex_particles_2d",
            "screenshaver.particles.live_gravitational_attraction_field_2d" => "maker.particles.live_gravitational_attraction_field_2d",
            "screenshaver.particles.live_murmuration_field_2d" => "maker.particles.live_murmuration_field_2d",
            "screenshaver.materials.stained_glass_material_2d" => "maker.materials.stained_glass_material_2d",
            "screenshaver.geometry.deformed_grid_surface_3d" => "maker.geometry.deformed_grid_surface_3d",
            "screenshaver.geometry.capped_lobed_extrusion_sdf_3d" => "maker.geometry.capped_lobed_extrusion_sdf_3d",
            "screenshaver.compositing.twisted_slit_scan_2d" => "maker.compositing.twisted_slit_scan_2d",
            "screenshaver.compositing.persistent_trail_accumulation_2d" => "maker.compositing.persistent_trail_accumulation_2d",
            "screenshaver.fields.slime_trail_network_2d" => "maker.fields.slime_trail_network_2d",
            "screenshaver.geometry.epicycle_accumulation_2d" => "maker.geometry.epicycle_accumulation_2d",
            "screenshaver.geometry.bouncing_text_block_3d" => "maker.geometry.bouncing_text_block_3d",
            "screenshaver.patterns.perspective_text_crawl_2d" => "maker.patterns.perspective_text_crawl_2d",
            "screenshaver.fields.erosion_sediment_field_2d" => "maker.fields.erosion_sediment_field_2d",
            "screenshaver.fields.damped_ripple_field_2d" => "maker.fields.damped_ripple_field_2d",
            "screenshaver.fields.flow_advected_ink_2d" => "maker.fields.flow_advected_ink_2d",
            "screenshaver.geometry.differential_growth_curve_field_2d" => "maker.geometry.differential_growth_curve_field_2d",
            "screenshaver.geometry.hierarchical_voxel_subdivision_field_3d" => "maker.geometry.hierarchical_voxel_subdivision_field_3d",
            "screenshaver.geometry.indexed_spatial_ring_field_3d" => "maker.geometry.indexed_spatial_ring_field_3d",
            "screenshaver.volumetrics.sdf_to_volumetric_density_field_3d" => "maker.volumetrics.sdf_to_volumetric_density_field_3d",
            "screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d" => "maker.volumetrics.chromatic_emission_absorption_volume_integrator_3d",
            "screenshaver.volumetrics.procedural_cloud_bank_density_field_3d" => "maker.volumetrics.procedural_cloud_bank_density_field_3d",
            "screenshaver.volumetrics.filamentary_nebula_density_field_3d" => "maker.volumetrics.filamentary_nebula_density_field_3d",
            "screenshaver.volumetrics.volumetric_flame_temperature_field_3d" => "maker.volumetrics.volumetric_flame_temperature_field_3d",
            "screenshaver.volumetrics.buoyant_smoke_plume_density_field_3d" => "maker.volumetrics.buoyant_smoke_plume_density_field_3d",
            "screenshaver.volumetrics.vortex_smoke_ring_density_field_3d" => "maker.volumetrics.vortex_smoke_ring_density_field_3d",
            "screenshaver.volumetrics.supernova_remnant_pulsar_field_3d" => "maker.volumetrics.supernova_remnant_pulsar_field_3d",
            "screenshaver.volumetrics.spiral_galaxy_gas_dust_field_3d" => "maker.volumetrics.spiral_galaxy_gas_dust_field_3d",
            "screenshaver.volumetrics.volumetric_local_light_integrator_3d" => "maker.volumetrics.volumetric_local_light_integrator_3d",
            "screenshaver.volumetrics.spherical_planetary_atmosphere_renderer_3d" => "maker.volumetrics.spherical_planetary_atmosphere_renderer_3d",
            "screenshaver.lighting.generalized_sdf_soft_shadow_integrator_3d" => "maker.lighting.generalized_sdf_soft_shadow_integrator_3d",
            "screenshaver.materials.procedural_surface_relief_normal_3d" => "maker.materials.procedural_surface_relief_normal_3d",
            crate::maker_compiler::ENCAPSULATION_ID => "maker.optics.dielectric_encapsulation_tracer_3d",
            "screenshaver.optics.spectral_dispersion_dielectric_tracer_3d" => "maker.optics.spectral_dispersion_dielectric_tracer_3d",
            "screenshaver.optics.sdf_optical_thickness_sampler_3d" => "maker.optics.sdf_optical_thickness_sampler_3d",
            "screenshaver.materials.multilayer_interference_material_response" => "maker.materials.multilayer_interference_material_response",
            "screenshaver.procedural_textures.condensation_rivulet_lens_field_2d" => "maker.procedural_textures.condensation_rivulet_lens_field_2d",
            "screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d" => "maker.artistic_rendition.tonal_crosshatching_stippling_2d",
            "screenshaver.artistic_rendition.watercolor_wash_pigment_granulation_2d" => "maker.artistic_rendition.watercolor_wash_pigment_granulation_2d",
            "screenshaver.geometry.faceted_crystal_cluster_field_3d" => "maker.geometry.faceted_crystal_cluster_field_3d",
            "screenshaver.environment.procedural_planetary_surface_biome_field_3d" => "maker.environment.procedural_planetary_surface_biome_field_3d",
            "screenshaver.environment.lunar_impact_crater_field_3d" => "maker.environment.lunar_impact_crater_field_3d",
            "screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d" => "maker.procedural_textures.woven_yarn_fiber_relief_field_2d",
            "screenshaver.materials.surface_weathering_patina_field_3d" => "maker.materials.surface_weathering_patina_field_3d",
            "screenshaver.optics.optical_lens_ghost_anamorphic_flare_2d" => "maker.optics.optical_lens_ghost_anamorphic_flare_2d",
            "screenshaver.optics.ice_crystal_halo_parhelia_field_3d" => "maker.optics.ice_crystal_halo_parhelia_field_3d",
            "screenshaver.environment.shoreline_foam_wave_break_field_2d" => "maker.environment.shoreline_foam_wave_break_field_2d",
            "screenshaver.volumetrics.planetary_ring_system_density_field_3d" => "maker.volumetrics.planetary_ring_system_density_field_3d",
            "screenshaver.environment.solar_photosphere_granulation_field_3d" => "maker.environment.solar_photosphere_granulation_field_3d",
            "screenshaver.optics.depth_aware_aperture_defocus" => "maker.optics.depth_aware_aperture_defocus",
            "screenshaver.optics.multi_surface_material_integrator_3d" => "maker.optics.multi_surface_material_integrator_3d",
            "screenshaver.fields.competitive_cellular_automaton_field_2d" => "maker.fields.competitive_cellular_automaton_field_2d",
            "screenshaver.fields.phase_separation_coarsening_field_2d" => "maker.fields.phase_separation_coarsening_field_2d",
            "screenshaver.coordinates.iterative_inversion_orbit_statistics_3d" => "maker.coordinates.iterative_inversion_orbit_statistics_3d",
            "screenshaver.geometry.adaptive_sdf_voxelization_field_3d" => "maker.geometry.adaptive_sdf_voxelization_field_3d",
            "screenshaver.geometry.differential_growth_curve_field_3d" => "maker.geometry.differential_growth_curve_field_3d",
            "screenshaver.fields.reaction_diffusion_field_2d" => "maker.fields.reaction_diffusion_field_2d",
            "screenshaver.fields.seeded_streamline_ribbon_accumulation_2d" => "maker.fields.seeded_streamline_ribbon_accumulation_2d",
            "screenshaver.fields.ferrofluid_spike_field_2d" => "maker.fields.ferrofluid_spike_field_2d",
            "screenshaver.fields.jacobs_ladder_2d" => "maker.fields.jacobs_ladder_2d",
            "screenshaver.fields.radial_wave_interference_field_2d" => "maker.fields.radial_wave_interference_field_2d",
            "screenshaver.fields.fiber_optic_splay_2d" => "maker.fields.fiber_optic_splay_2d",
            "screenshaver.compositing.optical_feedback_chamber_2d" => "maker.compositing.optical_feedback_chamber_2d",
            "screenshaver.fields.capillary_ink_on_paper_2d" => "maker.fields.capillary_ink_on_paper_2d",
            "screenshaver.fields.magnetic_domain_mosaic_2d" => "maker.fields.magnetic_domain_mosaic_2d",
            "screenshaver.fields.crystal_frost_growth_2d" => "maker.fields.crystal_frost_growth_2d",
            "screenshaver.geometry.radiolarian_shell_3d" => "maker.geometry.radiolarian_shell_3d",
            "screenshaver.geometry.radial_tapered_primitive_array_field_3d" => "maker.geometry.radial_tapered_primitive_array_field_3d",
            "screenshaver.geometry.beveled_polygon_stack_field_3d" => "maker.geometry.beveled_polygon_stack_field_3d",
            "screenshaver.geometry.finite_cube_cluster_field" => "maker.geometry.finite_cube_cluster_field",
            "screenshaver.geometry.algebraic_implicit_surface_field_3d" => "maker.geometry.algebraic_implicit_surface_field_3d",
            "screenshaver.geometry.superformula_surface_field_3d" => "maker.geometry.superformula_surface_field_3d",
            "screenshaver.geometry.inward_polyp_array_3d" => "maker.geometry.inward_polyp_array_3d",
            "screenshaver.geometry.fractal_tunnel_field_3d" => "maker.geometry.fractal_tunnel_field_3d",
            "screenshaver.geometry.implicit_pleat_surface_3d" => "maker.geometry.implicit_pleat_surface_3d",
            "screenshaver.geometry.animated_pleat_field_3d" => "maker.geometry.animated_pleat_field_3d",
            "screenshaver.coordinates.traveling_band_phase_warp_3d" => "maker.coordinates.traveling_band_phase_warp_3d",
            "screenshaver.fields.harmonic_slice_field_4d" => "maker.fields.harmonic_slice_field_4d",
            "screenshaver.procedural_textures.overlapping_scale_mask_2d" => "maker.procedural_textures.overlapping_scale_mask_2d",
            "screenshaver.geometry.diamond_bond_network_field_3d" => "maker.geometry.diamond_bond_network_field_3d",
            "screenshaver.fields.chaotic_trajectory_proximity_field_3d" => "maker.fields.chaotic_trajectory_proximity_field_3d",
            "screenshaver.geometry.fullerene_cage_field_3d" => "maker.geometry.fullerene_cage_field_3d",
            "screenshaver.geometry.polytope_cross_section_4d" => "maker.geometry.polytope_cross_section_4d",
            "screenshaver.geometry.pursuit_polygon_stack_3d" => "maker.geometry.pursuit_polygon_stack_3d",
            "screenshaver.patterns.moire_grating_accumulation_2d" => "maker.patterns.moire_grating_accumulation_2d",
            "screenshaver.geometry.cassini_oval_accumulation_2d" => "maker.geometry.cassini_oval_accumulation_2d",
            "screenshaver.geometry.pursuit_polygon_color_accumulation_2d" => "maker.geometry.pursuit_polygon_color_accumulation_2d",
            "screenshaver.geometry.dislocated_nested_polygon_field_2d" => "maker.geometry.dislocated_nested_polygon_field_2d",
            "screenshaver.geometry.dislocated_nested_supershape_field_2d" => "maker.geometry.dislocated_nested_supershape_field_2d",
            "screenshaver.geometry.dislocated_polygon_stack_field_3d" => "maker.geometry.dislocated_polygon_stack_field_3d",
            "screenshaver.geometry.dislocated_nested_shell_field_3d" => "maker.geometry.dislocated_nested_shell_field_3d",
            "screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d" => "maker.geometry.dislocated_nested_polyhedral_cage_field_3d",
            "screenshaver.geometry.branching_nested_contour_accumulation_2d" => "maker.geometry.branching_nested_contour_accumulation_2d",
            "screenshaver.geometry.circle_arrangement_intersection_field_2d" => "maker.geometry.circle_arrangement_intersection_field_2d",
            "screenshaver.geometry.tangent_normal_envelope_accumulation_2d" => "maker.geometry.tangent_normal_envelope_accumulation_2d",
            "screenshaver.geometry.proximity_network_accumulation_2d" => "maker.geometry.proximity_network_accumulation_2d",
            "screenshaver.geometry.spherical_geodesic_web_accumulation_3d" => "maker.geometry.spherical_geodesic_web_accumulation_3d",
            "screenshaver.geometry.parametric_curve_bundle_accumulation_2d" => "maker.geometry.parametric_curve_bundle_accumulation_2d",
            "screenshaver.geometry.kinematic_shape_echo_accumulation_2d" => "maker.geometry.kinematic_shape_echo_accumulation_2d",
            "screenshaver.geometry.swept_cross_section_accumulation_field_3d" => "maker.geometry.swept_cross_section_accumulation_field_3d",
            "screenshaver.geometry.multi_slice_polytope_accumulation_field_4d" => "maker.geometry.multi_slice_polytope_accumulation_field_4d",
            "screenshaver.geometry.trochoidal_curve_accumulation_2d" => "maker.geometry.trochoidal_curve_accumulation_2d",
            "screenshaver.geometry.spirographic_gear_curve_field_2d" => "maker.geometry.spirographic_gear_curve_field_2d",
            "screenshaver.geometry.spirographic_gear_curve_field_3d" => "maker.geometry.spirographic_gear_curve_field_3d",
            "screenshaver.optics.spectrally_dispersed_ribbon_field_2d" => "maker.optics.spectrally_dispersed_ribbon_field_2d",
            "screenshaver.geometry.seeded_curved_lattice_bond_field_3d" => "maker.geometry.seeded_curved_lattice_bond_field_3d",
            "screenshaver.coordinates.continuous_plane_to_sphere_projection_3d" => "maker.coordinates.continuous_plane_to_sphere_projection_3d",
            "screenshaver.fields.truchet_tile_distance_field_2d" => "maker.fields.truchet_tile_distance_field_2d",
            "screenshaver.dynamics.radial_surface_runoff_droplet_field_2d" => "maker.dynamics.radial_surface_runoff_droplet_field_2d",
            "screenshaver.dynamics.advected_liquid_jet_field_3d" => "maker.dynamics.advected_liquid_jet_field_3d",
            "screenshaver.optics.spherical_faceted_specular_reflector_3d" => "maker.optics.spherical_faceted_specular_reflector_3d",
            "screenshaver.volumetrics.analytical_volumetric_beam_array_3d" => "maker.volumetrics.analytical_volumetric_beam_array_3d",
            crate::maker_compiler::delaunay::ID => "maker.geometry.spatial_delaunay_edge_network_3d",
            "screenshaver.lighting.orbiting_point_light_array_3d" => "maker.lighting.orbiting_point_light_array_3d",
            "screenshaver.fractals.affine_fold_carpet_accumulation_2d" => "maker.fractals.affine_fold_carpet_accumulation_2d",
            "screenshaver.fields.standing_wave_nodal_field_2d" => "maker.fields.standing_wave_nodal_field_2d",
            "screenshaver.coordinates.component_wise_coordinate_transformation_2d" => "maker.coordinates.component_wise_coordinate_transformation_2d",
            "screenshaver.fractals.generalized_koch_fractal_boundary_field_2d" => "maker.fractals.generalized_koch_fractal_boundary_field_2d",
            crate::maker_compiler::CAUSTIC_ID => "maker.optics.refractive_ray_bundle_caustic_projector_3d",
            crate::maker_compiler::EDGE_FILTER_ID => "maker.compositing.anisotropic_edge_preserving_filter_2d",
            crate::maker_compiler::INSTANCE_LATTICE_ID => "maker.coordinates.neighbor_aware_animated_instance_lattice_field_3d",
            "screenshaver.geometry.generalized_enneper_surface_field_3d" => "maker.geometry.generalized_enneper_surface_field_3d",
            "screenshaver.fields.nonlinear_reaction_advection_feedback_field_2d" => "maker.fields.nonlinear_reaction_advection_feedback_field_2d",
            "screenshaver.optics.spectral_thin_film_interference_response" => "maker.optics.spectral_thin_film_interference_response",
            "screenshaver.lighting.procedural_enclosure_environment_3d" => "maker.lighting.procedural_enclosure_environment_3d",
            "screenshaver.fields.vorticity_streamfunction_fluid_simulation_field_2d" => "maker.fields.vorticity_streamfunction_fluid_simulation_field_2d",
            "screenshaver.geometry.axially_modulated_oblique_lattice_field_3d" => "maker.geometry.axially_modulated_oblique_lattice_field_3d",
            "screenshaver.volumetrics.adaptive_chromatic_proximity_ray_integrator_3d" => "maker.volumetrics.adaptive_chromatic_proximity_ray_integrator_3d",
            "screenshaver.dynamics.geodesic_surface_wave_field_3d" => "maker.dynamics.geodesic_surface_wave_field_3d",
            "screenshaver.geometry.curve_stitching_field_3d" => "maker.geometry.curve_stitching_field_3d",
            "screenshaver.geometry.projected_curve_stitching_field_4d" => "maker.geometry.projected_curve_stitching_field_4d",
            "screenshaver.geometry.projected_pursuit_polygon_field_4d" => "maker.geometry.projected_pursuit_polygon_field_4d",
            "screenshaver.geometry.polygonal_roulette_curve_field_2d" => "maker.geometry.polygonal_roulette_curve_field_2d",
            "screenshaver.geometry.curve_stitching_field_2d" => "maker.geometry.curve_stitching_field_2d",
            "screenshaver.volumetrics.tornadic_vortices_field_3d" => "maker.volumetrics.tornadic_vortices_field_3d",
            "screenshaver.fields.lava_lamp_field_2d" => "maker.fields.lava_lamp_field_2d",
            "screenshaver.geometry.deforming_hilbert_curve_3d" => "maker.geometry.deforming_hilbert_curve_3d",
            "screenshaver.geometry.alexander_horned_sphere" => "maker.geometry.alexander_horned_sphere",
            "screenshaver.geometry.polytope_120_cell_3d" => "maker.geometry.polytope_120_cell_3d",
            "screenshaver.particles.bezier_curve_particle_system_3d" => "maker.particles.bezier_curve_particle_system_3d",
            "screenshaver.patterns.stochastic_maze_field_2d" => "maker.patterns.stochastic_maze_field_2d",
            "screenshaver.patterns.mosaic_tiling_field_2d" => "maker.patterns.mosaic_tiling_field_2d",
            "screenshaver.patterns.poincare_disk_tiling_2d" => "maker.patterns.poincare_disk_tiling_2d",
            "screenshaver.patterns.spur_gear_train_2d" => "maker.patterns.spur_gear_train_2d",
            "screenshaver.patterns.polyomino_tiling_field_2d" => "maker.patterns.polyomino_tiling_field_2d",
            "screenshaver.patterns.edge_matched_ribbon_tiling_2d" => "maker.patterns.edge_matched_ribbon_tiling_2d",
            "screenshaver.geometry.height_field_ray_intersection_3d" => "maker.geometry.height_field_ray_intersection_3d",
            "screenshaver.dynamics.binary_merger_wave_field_2d" => "maker.dynamics.binary_merger_wave_field_2d",
            "screenshaver.artistic_rendition.engraved_contour_accumulation_2d" => "maker.artistic_rendition.engraved_contour_accumulation_2d",
            "screenshaver.patterns.edge_matched_ribbon_accumulation_2d" => "maker.patterns.edge_matched_ribbon_accumulation_2d",
            "screenshaver.procedural_textures.burl_wood_growth_ring_field_3d" => "maker.procedural_textures.burl_wood_growth_ring_field_3d",
            "screenshaver.procedural_textures.ceramic_glaze_crackle_2d" => "maker.procedural_textures.ceramic_glaze_crackle_2d",
            LIT_VOLUMETRIC_FOG => "maker.volumetrics.lit_fog",
            FRACTURED_DIELECTRIC => "maker.optics.fractured_dielectric",
            GRAVITATIONAL_BENDING => "maker.optics.gravitational_bending",
            "screenshaver.artistic_rendition.film_grain" => "maker.artistic_rendition.film_grain",
            "screenshaver.artistic_rendition.luminance_halftone" => "maker.artistic_rendition.luminance_halftone",
            _ => return std::borrow::Cow::Borrowed(english),
        };
        return std::borrow::Cow::Owned(maker_text(&format!("{}.{}.{}", prefix, kind, id), english));
    }
    std::borrow::Cow::Borrowed(english)
}

fn multi_pass_module_label() -> String {
    maker_text("maker.library.multi_pass_module", "Multi-Pass Module")
}

fn module_library_tooltip(ui:&mut egui::Ui,module:&Module){
    if crate::maker_compiler::is_multipass_module(&module.id) {
        ui.strong(multi_pass_module_label());
    }
    ui.heading(&module.name);ui.small(maker_category_name(maker_library::get().categories.get(&module.id).map(String::as_str).unwrap_or(module.category.as_str())));ui.separator();
    ui.label(maker_module_text(module, "description", &module.description));ui.add_space(5.0);
    ui.strong(maker_text("maker.ui.7abc49dfa87b", "Inputs"));
    if crate::maker_graph::Node::module_input_count(module)==0{ui.label(maker_text("maker.ui.dc937b598926", "None"));}
    for p in &module.inputs{ui.label(format!("{} ({})",module_control_label(module, "input", &p.id, &p.name),p.ty));}
    for i in module.inputs.len()..crate::maker_graph::Node::module_input_count(module){
        if let Some(port)=crate::maker_compiler::resources::port_at(module,crate::maker_compiler::resources::Direction::Input,i){
            let p=crate::maker_compiler::resources::descriptor(port);
            ui.label(format!("{} ({})",workspace_port_label(module,false,&p,i,true),p.ty));
        }
    }
    ui.strong(maker_text("maker.ui.e7ce99764a2d", "Outputs"));
    if module.outputs.is_empty(){ui.label(maker_text("maker.ui.66b2710c4c35", "None (terminal node)"));}
    for p in &module.outputs{ui.label(format!("{} ({})",module_control_label(module, "output", &p.id, &p.name),p.ty));}
    for i in module.outputs.len()..crate::maker_graph::Node::module_output_count(module){
        if let Some(port)=crate::maker_compiler::resources::port_at(module,crate::maker_compiler::resources::Direction::Output,i){
            let p=crate::maker_compiler::resources::descriptor(port);
            ui.label(format!("{} ({})",workspace_port_label(module,false,&p,i,false),p.ty));
        }
    }
    ui.strong(maker_text("maker.ui.e68b36b17cbd", "Parameters"));
    if module.parameters.is_empty(){ui.label(maker_text("maker.ui.dc937b598926", "None"));}
    for p in &module.parameters{ui.label(format!("{} ({})",module_control_label(module, "parameter", &p.id, &p.name),p.ty));}
    ui.strong(maker_text("maker.ui.4b54b8f18948", "Typical uses"));ui.label(maker_module_text(module, "uses", &module.uses));
    ui.strong(maker_text("maker.ui.102206f22c80", "Behavioral notes"));ui.label(maker_module_text(module, "notes", &module.notes));
    ui.separator();ui.label(maker_text("maker.detail.created", "Created by: {0}").replace("{0}", &module.created_by));
    if let Some(email)=&module.creator_email {ui.label(maker_text("maker.detail.email", "Creator Email: {0}").replace("{0}", email));}
    for name in &module.attributed_to {ui.label(maker_text("maker.detail.attributed", "Attributed to: {0}").replace("{0}", name));}
    if module.trust==Trust::Community{
        ui.colored_label(egui::Color32::YELLOW,maker_text("maker.detail.third_party", "This is a third-party module, not provided by Screenshaver"));
    }else{ui.small(maker_text("maker.detail.official", "Official Screenshaver Library"));}
}

#[path = "maker_discovery.rs"]
mod maker_discovery;
#[path = "maker_resource_discovery.rs"]
mod maker_resource_discovery;
#[path = "maker_expanded_discovery.rs"]
mod maker_expanded_discovery;
pub fn run_discovery_test()->Result<(),String>{maker_discovery::run()}

/// Scrollbar positions are graph-space values, not node-space mutations.
/// A drag on the track jumps toward the pointer; a drag on the thumb scrolls
/// proportionally to its available travel. The ranges grow as needed.
fn graph_scrollbar(ui:&mut egui::Ui,canvas:egui::Rect,available:egui::Rect,
    horizontal:bool,pan:&mut egui::Vec2,zoom:f32,low:f32,high:f32,interactive:bool) {
    let track=if horizontal {
        egui::Rect::from_min_max(egui::pos2(canvas.left(),canvas.bottom()+2.0),
            egui::pos2(canvas.right(),available.bottom()-2.0))
    } else {
        egui::Rect::from_min_max(egui::pos2(canvas.right()+2.0,canvas.top()),
            egui::pos2(available.right()-2.0,canvas.bottom()))
    };
    let length=if horizontal {track.width()} else {track.height()};
    if length<=4.0 {return;}
    let extent=(high-low).max(1.0);
    let visible=if horizontal {canvas.width()/zoom} else {canvas.height()/zoom};
    let scrollable=(extent-visible).max(0.0);
    let thumb_length=(length*(visible/extent)).clamp(24.0,length);
    let travel=(length-thumb_length).max(0.0);
    let position=if horizontal {-pan.x/zoom} else {-pan.y/zoom};
    let fraction=if scrollable>0.0 {((position-low)/scrollable).clamp(0.0,1.0)} else {0.0};
    let offset=fraction*travel;
    let thumb=if horizontal {
        egui::Rect::from_min_size(egui::pos2(track.left()+offset,track.top()),
            egui::vec2(thumb_length,track.height()))
    } else {
        egui::Rect::from_min_size(egui::pos2(track.left(),track.top()+offset),
            egui::vec2(track.width(),thumb_length))
    };
    let axis=if horizontal {"horizontal"} else {"vertical"};
    #[cfg(test)]
    ui.ctx().data_mut(|data| {
        data.insert_temp(egui::Id::new(("maker_test_graph_scrollbar",axis)),
            (ui.layer_id().order,interactive));
    });
    ui.painter().rect_filled(track,3.0,egui::Color32::from_rgb(48,59,76));
    ui.painter().rect_filled(thumb,3.0,egui::Color32::from_rgb(139,161,190));
    if !interactive {return;}
    let track_response=ui.interact(track,egui::Id::new(("maker_scroll_track",axis)),egui::Sense::click());
    let thumb_response=ui.interact(thumb,egui::Id::new(("maker_scroll_thumb",axis)),egui::Sense::click_and_drag());
    if thumb_response.dragged() && travel>0.0 {
        let delta=ui.input(|i|i.pointer.delta());
        let component=if horizontal {delta.x} else {delta.y};
        // A viewport-sized workspace can round to high-visible < low.
        let upper=(high-visible).max(low);
        let new_position=(position+component*scrollable/travel).clamp(low,upper);
        if horizontal {pan.x=-new_position*zoom;} else {pan.y=-new_position*zoom;}
    } else if track_response.clicked() && scrollable>0.0 {
        if let Some(pointer)=track_response.interact_pointer_pos() {
            let coord=if horizontal {pointer.x-track.left()} else {pointer.y-track.top()};
            let fraction=((coord-thumb_length*0.5)/travel.max(1.0)).clamp(0.0,1.0);
            let new_position=low+fraction*scrollable;
            if horizontal {pan.x=-new_position*zoom;} else {pan.y=-new_position*zoom;}
        }
    }
}

#[cfg(test)]
mod callable_quality_regression {
    #[test]
    fn seeded_curved_lattice_batch4_ports_exports_and_cost(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let id=graph.add("screenshaver.geometry.seeded_curved_lattice_bond_field_3d",[0.0;2]).unwrap();
        let node=graph.node(id).unwrap();
        assert_eq!(node.definition().inputs.len(),4);
        assert_eq!(node.definition().parameters.len(),26);
        assert_eq!(node.output_count(),9);
        assert_eq!(node.callable_spec(),Some((0,"field3d")));
        assert_eq!(node.definition().inputs[0].semantic_role,"position3d");
        assert!(node.definition().inputs[1].semantic_role.is_empty());
        assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        for (slot,(port,ty)) in [
            ("distance","float"),("bond_distance","float"),("junction_distance","float"),
            ("bond_mask","float"),("junction_mask","float"),("pulse","float"),("progress","float"),
            ("color","vec3"),("callable_field","field3d")
        ].iter().enumerate(){
            let p=node.output_port(slot).unwrap();
            assert_eq!(p.id,*port);assert_eq!(p.ty,*ty);
        }
        for axis in ["x","y","z"]{
            let p=node.definition().parameters.iter().find(|p|p.id==format!("rpm_{axis}")).unwrap();
            assert_eq!((p.min,p.max),(-30.0,30.0));
        }
        graph.connect(id,7,output,0).unwrap();
        assert!(graph_time_dependency_hint(&graph));
        let default_work=safety_work(&graph).unwrap().0;
        graph.node_mut(id).unwrap().parameters.insert("samples".into(),serde_json::json!(48.0));
        let low_work=safety_work(&graph).unwrap().0;
        assert!(low_work<default_work);
        graph.node_mut(id).unwrap().parameters.insert("samples".into(),serde_json::json!(144.0));
        assert!(safety_work(&graph).unwrap().0>default_work);
        assert!(adaptive_preview_work(&graph).is_ok());
        graph.node_mut(id).unwrap().parameters.insert("rpm_x".into(),serde_json::json!(-9.0));
        graph.node_mut(id).unwrap().parameters.insert("pulse_speed".into(),serde_json::json!(-0.8));
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_scl_color("));
            assert!(source.contains(&format!("vec3 v{id}_p7=")));
            if format==ExportFormat::Native{
                let (_,rejections)=crate::preprocess_shader::analyze_native_shader(&source);
                assert!(rejections.is_empty(),"{rejections:?}");
            }
        }
        // Two scalar outputs use one audited sample result; direct Color is separate.
        let blend=graph.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        graph.connect(id,7,blend,0).unwrap();
        graph.connect(id,3,blend,2).unwrap();
        graph.connect(id,5,palette,0).unwrap();
        graph.connect(palette,0,blend,1).unwrap();
        graph.connect(blend,0,output,0).unwrap();
        let shared=fragment_source(&graph).unwrap();
        assert!(shared.contains(&format!("MakerSclResult maker_aesthetic_shared_{id}=")));
        graph.connect(id,1,palette,0).unwrap();
        graph.connect(palette,0,output,0).unwrap();
        assert!(safety_work(&graph).unwrap().0<low_work);
        // Both the legacy float distance and explicit callable field connection work.
        let marcher=graph.add("screenshaver.fields.sdf_raymarch",[0.0;2]).unwrap();
        graph.connect(id,0,marcher,0).unwrap();
        graph.connect(marcher,0,output,0).unwrap();
        let native=fragment_source(&graph).unwrap();
        assert!(native.contains(&format!("maker_callable_{id}_0(")));
        assert!(native.contains("maker_scl_eval(maker_position,"));
        let derivative=graph.add("screenshaver.fields.directional_field_derivative_3d",[0.0;2]).unwrap();
        graph.connect(id,8,derivative,0).unwrap();
        graph.connect(derivative,0,palette,0).unwrap();
        graph.connect(palette,0,output,0).unwrap();
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains(&format!("maker_callable_{id}_0(")));
        }
        let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&graph)).unwrap();
        assert!(restored.unresolved_connections.is_empty());
        assert_eq!(restored.connections,graph.connections);
        assert_eq!(restored.node(id).unwrap().parameters,graph.node(id).unwrap().parameters);
    }

    #[test]
    fn continuous_plane_to_sphere_batch3_ports_and_exports(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let id=graph.add("screenshaver.coordinates.continuous_plane_to_sphere_projection_3d",[0.0;2]).unwrap();
        let node=graph.node(id).unwrap();
        assert_eq!(node.definition().inputs.len(),6);
        assert_eq!(node.output_count(),8);
        assert_eq!(node.callable_spec(),None);
        assert_eq!(node.definition().parameters.len(),21);
        assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        for (slot,(port,ty)) in [
            ("position","vec3"),("normal","vec3"),("plane","vec2"),("mask","float"),
            ("morph","float"),("area","float"),("depth","float"),("color","vec3")
        ].iter().enumerate(){
            let p=node.output_port(slot).unwrap();
            assert_eq!(p.id,*port);assert_eq!(p.ty,*ty);
        }
        graph.connect(id,7,output,0).unwrap();
        assert!(graph_time_dependency_hint(&graph));
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_cps_eval("));
            assert!(source.contains("maker_cps_intersect("));
        }
        let blend=graph.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        graph.connect(id,7,blend,0).unwrap();
        graph.connect(id,3,blend,2).unwrap();
        graph.connect(blend,0,output,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("MakerCpsResult maker_aesthetic_shared_{id}=")));
        graph.node_mut(id).unwrap().parameters.insert("sampling".into(),serde_json::json!(1));
        graph.node_mut(id).unwrap().parameters.insert("motion".into(),serde_json::json!(0));
        graph.node_mut(id).unwrap().parameters.insert("rpm_x".into(),serde_json::json!(-6.0));
        let noise3=graph.add("screenshaver.noise.configurable_lattice_value_noise_3d",[0.0;2]).unwrap();
        let noise2=graph.add("screenshaver.noise.value2d",[0.0;2]).unwrap();
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        graph.connect(palette,0,output,0).unwrap();
        graph.connect(noise3,0,palette,0).unwrap();
        graph.connect(id,0,noise3,0).unwrap();
        assert!(fragment_source(&graph).unwrap().contains(&format!("vec3 v{id}_p0=")));
        graph.connect(id,1,noise3,0).unwrap();
        assert!(fragment_source(&graph).unwrap().contains(&format!("vec3 v{id}_p1=")));
        graph.connect(id,2,noise2,0).unwrap();
        graph.connect(noise2,0,palette,0).unwrap();
        assert!(fragment_source(&graph).unwrap().contains(&format!("vec2 v{id}_p2=")));
        let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&graph)).unwrap();
        assert!(restored.unresolved_connections.is_empty());
        assert_eq!(restored.connections,graph.connections);
        assert_eq!(restored.node(id).unwrap().parameters,graph.node(id).unwrap().parameters);
        let source=fragment_source_for_export(&restored,"",ExportFormat::Native).unwrap();
        assert!(source.contains("maker_cps_eval("));
    }


    #[test]
    fn truchet_batch2_append_only_ports_legacy_project_and_exports(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        use crate::maker_module::{Module,Trust};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let id=graph.add("screenshaver.fields.truchet_tile_distance_field_2d",[0.0;2]).unwrap();
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        let node=graph.node(id).unwrap();
        let definition=node.definition();
        assert_eq!(definition.inputs.len(),3);
        assert_eq!(node.output_count(),11);
        assert_eq!(node.callable_spec(),None);
        let names=["pattern_distance","pattern_mask","arc_distance","diagonal_distance",
            "tile_boundary_distance","tile_orientation","uninterrupted_pattern_distance","interruption_mask",
            "path_progress","path_tangent","dash_mask"];
        for (index,name) in names.iter().enumerate(){
            assert_eq!(node.output_port(index).unwrap().id,*name);
        }
        assert_eq!(definition.outputs[9].ty,"vec2");
        assert_eq!(definition.outputs[9].semantic_role,"direction2d");
        assert_eq!(definition.parameters[0].options.len(),9);
        assert_eq!(definition.parameters[0].options[..6],
            ["Circular Arcs","Diagonals","Combined","Random Mix","Rounded Orthogonal Paths","Interrupted Rounded Paths"]);
        assert_eq!(node.parameters["dash_mode"],serde_json::json!(0));
        assert_eq!(NodeControlIndicators::for_module(definition),NodeControlIndicators{colors:false,speed:true,rotation:false});
        graph.connect(id,1,palette,0).unwrap();
        graph.connect(palette,0,output,0).unwrap();
        // Recreate a project saved before the extension, with numeric endpoints.
        let mut legacy=crate::maker::graph_to_wire(&graph);
        let saved=legacy["nodes"].as_array_mut().unwrap().iter_mut().find(|n|n["id"].as_u64()==Some(id)).unwrap();
        saved["saved_outputs"].as_array_mut().unwrap().truncate(8);
        let params=saved["parameters"].as_object_mut().unwrap();
        params.retain(|k,_|!k.starts_with("dash_")&&!k.starts_with("mix_")&&k!="dot_count");
        params.insert("pattern_type".into(),serde_json::json!(5));
        let restored=crate::maker::project_graph_from_wire(&legacy).unwrap();
        assert!(restored.unresolved_connections.is_empty());
        assert_eq!(restored.node(id).unwrap().parameters["pattern_type"],serde_json::json!(5));
        assert_eq!(restored.node(id).unwrap().parameters["dash_mode"],serde_json::json!(0));
        let source=fragment_source_for_export(&restored,"",ExportFormat::Native).unwrap();
        assert!(source.contains("maker_tbp_eval("));
        graph.node_mut(id).unwrap().parameters.insert("pattern_type".into(),serde_json::json!(8));
        graph.node_mut(id).unwrap().parameters.insert("dash_mode".into(),serde_json::json!(1));
        graph.node_mut(id).unwrap().parameters.insert("dash_speed".into(),serde_json::json!(-0.75));
        let blend=graph.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        graph.connect(palette,0,blend,0).unwrap();
        graph.connect(id,10,blend,2).unwrap();
        graph.connect(blend,0,output,0).unwrap();
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_tbp_eval("));
            assert!(source.contains("maker_tbp_weighted_mode("));
            assert!(source.contains(&format!("MakerTbpResult maker_aesthetic_shared_{id}=")));
        }
        graph.connect(id,8,palette,0).unwrap();
        assert!(fragment_source(&graph).unwrap().contains(".path_progress"));
        let magnitude=graph.add("screenshaver.math.vector_magnitude_2d",[0.0;2]).unwrap();
        graph.connect(id,9,magnitude,0).unwrap();
        graph.connect(magnitude,0,palette,0).unwrap();
        assert!(fragment_source(&graph).unwrap().contains(".path_tangent"));
        let mut community:serde_json::Value=serde_json::from_str(include_str!("../assets/maker/modules/patterns/truchet_tile_distance_field_2d.smmod")).unwrap();
        community["id"]=serde_json::json!("example.truchet");
        assert!(Module::parse(&community.to_string(),Trust::Community).is_err());
    }


    #[test]
    fn spectrally_dispersed_ribbon_batch1_ports_cost_and_exports(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let id=graph.add("screenshaver.optics.spectrally_dispersed_ribbon_field_2d",[0.0;2]).unwrap();
        let node=graph.node(id).unwrap();
        assert_eq!(node.callable_spec(),Some((0,"field2d")));
        assert_eq!(node.callable_output_index(),Some(8));
        assert_eq!(node.definition().outputs.len(),8);
        assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        graph.connect(id,7,output,0).unwrap();
        let full=safety_work(&graph).unwrap().0;
        graph.node_mut(id).unwrap().parameters.insert("count".into(),serde_json::json!(32));
        assert_eq!(safety_work(&graph).unwrap().0,full);
        graph.node_mut(id).unwrap().parameters.insert("count".into(),serde_json::json!(1));
        assert!(safety_work(&graph).unwrap().0<full);
        graph.node_mut(id).unwrap().parameters.insert("count".into(),serde_json::json!(7));
        assert!(graph_time_dependency_hint(&graph));
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_srf_eval("));
            assert!(source.contains("for(int j=0;j<3;++j)"));
        }
        let blend=graph.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        graph.connect(id,7,blend,0).unwrap();
        graph.connect(id,2,blend,2).unwrap();
        graph.connect(blend,0,output,0).unwrap();
        let shared=fragment_source(&graph).unwrap();
        assert!(shared.contains(&format!("MakerSrfResult maker_aesthetic_shared_{id}=")));
        let normal=graph.add("screenshaver.geometry.height_field_normal_2d",[0.0;2]).unwrap();
        graph.connect(id,8,normal,0).unwrap();
        graph.connect(normal,0,output,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{id}_0(")));
        assert!(source.contains("maker_srf_eval((maker_position).xy,vec2(0.0),"));
    }


    #[test]
    fn radial_surface_runoff_batch4_ports_cost_and_exports(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let id=graph.add("screenshaver.dynamics.radial_surface_runoff_droplet_field_2d",[0.0;2]).unwrap();
        let node=graph.node(id).unwrap();
        assert_eq!(node.callable_spec(),Some((0,"field2d")));
        assert_eq!(node.callable_output_index(),Some(8));
        assert_eq!(node.definition().outputs.len(),8);
        assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        graph.connect(id,7,output,0).unwrap();
        let full=safety_work(&graph).unwrap().0;
        graph.node_mut(id).unwrap().parameters.insert("count".into(),serde_json::json!(28));
        assert_eq!(safety_work(&graph).unwrap().0,full);
        graph.node_mut(id).unwrap().parameters.insert("mode".into(),serde_json::json!(0));
        assert!(safety_work(&graph).unwrap().0<full);
        graph.node_mut(id).unwrap().parameters.insert("mode".into(),serde_json::json!(2));
        assert!(graph_time_dependency_hint(&graph));
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_rsr_eval("));
            assert!(source.contains("for(int i=0;i<3;++i)"));
        }
        let blend=graph.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        graph.connect(id,7,blend,0).unwrap();
        graph.connect(id,1,blend,2).unwrap();
        graph.connect(blend,0,output,0).unwrap();
        let shared=fragment_source(&graph).unwrap();
        assert!(shared.contains(&format!("MakerRsrResult maker_aesthetic_shared_{id}=")));
        let normal=graph.add("screenshaver.geometry.height_field_normal_2d",[0.0;2]).unwrap();
        graph.connect(id,8,normal,0).unwrap();
        graph.connect(normal,0,output,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{id}_0(")));
        assert!(source.contains("maker_rsr_eval((maker_position).xy,vec2(0.0),"));
    }


    #[test]
    fn advected_liquid_jet_batch3_ports_cost_and_exports(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let id=graph.add("screenshaver.dynamics.advected_liquid_jet_field_3d",[0.0;2]).unwrap();
        let node=graph.node(id).unwrap();
        assert_eq!(node.callable_spec(),Some((0,"field3d")));
        assert_eq!(node.callable_output_index(),Some(7));
        assert_eq!(node.definition().outputs.len(),7);
        assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        graph.connect(id,1,output,0).unwrap();
        let low=safety_work(&graph).unwrap().0;
        graph.node_mut(id).unwrap().parameters.insert("count".into(),serde_json::json!(24));
        assert!(safety_work(&graph).unwrap().0>low);
        assert!(graph_time_dependency_hint(&graph));
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_alj_view("));
            assert!(source.contains("for(int i=0;i<24;++i)"));
        }
        let beam=graph.add("screenshaver.volumetrics.analytical_volumetric_beam_array_3d",[0.0;2]).unwrap();
        let blend=graph.add("screenshaver.compositing.screen_color_blend",[0.0;2]).unwrap();
        graph.connect(id,2,beam,4).unwrap();
        graph.connect(id,1,blend,0).unwrap();
        graph.connect(beam,1,blend,1).unwrap();
        graph.connect(blend,0,output,0).unwrap();
        let shared=fragment_source(&graph).unwrap();
        assert!(shared.contains(&format!("MakerAljView maker_aesthetic_shared_{id}=")));
        let derivative=graph.add("screenshaver.fields.directional_field_derivative_3d",[0.0;2]).unwrap();
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        graph.connect(id,7,derivative,0).unwrap();
        graph.connect(derivative,0,palette,0).unwrap();
        graph.connect(palette,0,output,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{id}_0(")));
        assert!(source.contains("maker_alj_field(maker_position,vec3(0.0,-1.1,0.0),"));
    }

    #[test]
    fn spherical_faceted_specular_reflector_batch2_ports_and_exports(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let id=graph.add("screenshaver.optics.spherical_faceted_specular_reflector_3d",[0.0;2]).unwrap();
        let node=graph.node(id).unwrap();
        assert_eq!(node.callable_spec(),None); // Ray-dependent sampling, not a point field.
        assert_eq!(node.definition().outputs.len(),8);
        assert_eq!(node.definition().outputs[5].id,"hit_distance");
        assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        graph.connect(id,0,output,0).unwrap();
        let low=safety_work(&graph).unwrap().0;
        graph.node_mut(id).unwrap().parameters.insert("subdivisions".into(),serde_json::json!(36));
        assert_eq!(safety_work(&graph).unwrap().0,low); // cell lookup, not one evaluation per facet
        assert!(graph_time_dependency_hint(&graph));
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_sfsr_eval("));
        }
        let beam=graph.add("screenshaver.volumetrics.analytical_volumetric_beam_array_3d",[0.0;2]).unwrap();
        let blend=graph.add("screenshaver.compositing.screen_color_blend",[0.0;2]).unwrap();
        graph.connect(id,5,beam,4).unwrap();
        graph.connect(id,0,blend,0).unwrap();
        graph.connect(beam,1,blend,1).unwrap();
        graph.connect(blend,0,output,0).unwrap();
        let shared=fragment_source(&graph).unwrap();
        assert!(shared.contains(&format!("MakerSfsrResult maker_aesthetic_shared_{id}=")));
        assert!(shared.contains(&format!("maker_aesthetic_shared_{id}.hit_distance")));
        assert!(shared.contains("maker_avba_eval("));
        let env=graph.add("screenshaver.lighting.procedural_enclosure_environment_3d",[0.0;2]).unwrap();
        graph.connect(id,2,env,0).unwrap();
        graph.connect(id,4,env,1).unwrap();
        graph.connect(env,0,output,0).unwrap();
        assert!(fragment_source(&graph).unwrap().contains("maker_sfsr_eval("));
    }

    #[test]
    fn analytical_volumetric_beam_array_batch1_ports_cost_and_exports(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let id=graph.add("screenshaver.volumetrics.analytical_volumetric_beam_array_3d",[0.0;2]).unwrap();
        let node=graph.node(id).unwrap();
        assert_eq!(node.callable_spec(),None); // Results depend on a view ray, not a point.
        assert_eq!(node.definition().outputs[0].id,"color");
        assert_eq!(node.definition().outputs.len(),5);
        assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        graph.connect(id,0,output,0).unwrap();
        let low=safety_work(&graph).unwrap().0;
        graph.node_mut(id).unwrap().parameters.insert("count".into(),serde_json::json!(16));
        let high=safety_work(&graph).unwrap().0;
        assert!(high>low);
        graph.node_mut(id).unwrap().parameters.insert("divergence".into(),serde_json::json!(0.0));
        assert!(safety_work(&graph).unwrap().0<high);
        assert!(graph_time_dependency_hint(&graph));
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_avba_eval("));
            assert!(source.contains("for(int i=0;i<16;++i)"));
            assert!(source.contains("for(int j=0;j<3;++j)"));
        }
        let blend=graph.add("screenshaver.compositing.screen_color_blend",[0.0;2]).unwrap();
        graph.connect(id,2,blend,0).unwrap();
        graph.connect(id,3,blend,1).unwrap();
        graph.connect(blend,0,output,0).unwrap();
        let shared=fragment_source(&graph).unwrap();
        assert!(shared.contains(&format!("MakerAvbaResult maker_aesthetic_shared_{id}=")));
    }

    #[test]
    fn spatial_delaunay_batch3_ports_cost_and_exports(){
        use crate::maker_compiler::{delaunay,fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let id=graph.add(delaunay::ID,[0.0;2]).unwrap();
        let node=graph.node(id).unwrap();
        assert_eq!(node.callable_spec(),Some((0,"field3d")));
        assert_eq!(node.callable_output_index(),Some(4));
        assert_eq!(node.definition().inputs[1].id,"network_center");
        assert!(node.definition().inputs[1].semantic_role.is_empty());
        assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        let original=delaunay::source(node);
        graph.node_mut(id).unwrap().parameters.insert("rpm_x".into(),serde_json::json!(-8.0));
        assert_eq!(original,delaunay::source(graph.node(id).unwrap()));
        graph.connect(id,3,output,0).unwrap();
        let low=safety_work(&graph).unwrap().0;
        graph.node_mut(id).unwrap().parameters.insert("count".into(),serde_json::json!(32));
        assert!(safety_work(&graph).unwrap().0>low);
        assert_ne!(original,delaunay::source(graph.node(id).unwrap()));
        assert!(graph_time_dependency_hint(&graph));
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains(&format!("maker_del_{id}_points[32]")));
            assert!(source.contains(&format!("maker_del_{id}_color(")));
        }
        let derivative=graph.add("screenshaver.fields.directional_field_derivative_3d",[0.0;2]).unwrap();
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        graph.connect(id,4,derivative,0).unwrap();
        graph.connect(derivative,0,palette,0).unwrap();
        graph.connect(palette,0,output,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{id}_0(")));
        assert!(source.contains(&format!("maker_del_{id}_field(maker_position,vec3(0.0),")));
    }


    #[test]
    fn orbiting_point_light_array_batch2_ports_exports_and_cost() {
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let light=graph.add("screenshaver.lighting.orbiting_point_light_array_3d",[0.0;2]).unwrap();
        let node=graph.node(light).unwrap();
        assert_eq!(node.callable_spec(),Some((3,"field3d")));
        assert_eq!(node.callable_output_index(),Some(4));
        assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        assert_eq!(node.parameters["count"],serde_json::json!(6));
        assert_eq!(node.definition().outputs[0].ty,"vec3");
        assert_eq!(node.definition().inputs[4].id,"orbit_center");
        assert!(node.definition().inputs[4].semantic_role.is_empty());
        for key in ["speed","rpm_x","rpm_y","rpm_z"]{
            let p=node.definition().parameters.iter().find(|p|p.id==key).unwrap();
            assert!(p.min<0.0&&p.max>0.0);
        }
        graph.connect(light,0,output,0).unwrap();
        let low=safety_work(&graph).unwrap().0;
        graph.node_mut(light).unwrap().parameters.insert("count".into(),serde_json::json!(16));
        assert!(safety_work(&graph).unwrap().0>low);
        assert!(graph_time_dependency_hint(&graph));
        graph.node_mut(light).unwrap().parameters.insert("rpm_y".into(),serde_json::json!(-9.0));
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_orbit_light_eval("));
            assert!(source.contains("for(int i=0;i<16;++i)"));
        }
        // Multiple illumination outputs share a single bounded lighting evaluation.
        let blend=graph.add("screenshaver.compositing.screen_color_blend",[0.0;2]).unwrap();
        graph.connect(light,1,blend,0).unwrap();
        graph.connect(light,2,blend,1).unwrap();
        graph.connect(blend,0,output,0).unwrap();
        let shared=fragment_source(&graph).unwrap();
        assert!(shared.contains(&format!("MakerOrbitLightResult maker_aesthetic_shared_{light}=")));
        // A scalar field consumer samples light influence, not a signed distance.
        let derivative=graph.add("screenshaver.fields.directional_field_derivative_3d",[0.0;2]).unwrap();
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        graph.connect(light,4,derivative,0).unwrap();
        graph.connect(derivative,0,palette,0).unwrap();
        graph.connect(palette,0,output,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{light}_3(")));
    }


    #[test]
    fn affine_carpet_and_wave_transform_batch1_exports_and_legacy_layout() {
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let carpet=graph.add("screenshaver.fractals.affine_fold_carpet_accumulation_2d",[0.0;2]).unwrap();
        let node=graph.node(carpet).unwrap();
        assert_eq!(node.callable_spec(),Some((0,"field2d")));
        assert_eq!(node.callable_output_index(),Some(6));
        assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        graph.connect(carpet,5,output,0).unwrap();
        let low=safety_work(&graph).unwrap().0;
        graph.node_mut(carpet).unwrap().parameters.insert("depth".into(),serde_json::json!(16));
        assert!(safety_work(&graph).unwrap().0>low);
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf] {
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_affine_carpet_eval("));
            assert!(source.contains("for(int i=0;i<16;++i)"));
        }
        let normal=graph.add("screenshaver.geometry.height_field_normal_2d",[0.0;2]).unwrap();
        graph.connect(carpet,6,normal,0).unwrap();
        graph.connect(normal,0,output,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_field2d_{carpet}_6(")));

        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let coord=graph.add("screenshaver.coordinates.component_wise_coordinate_transformation_2d",[0.0;2]).unwrap();
        let wave=graph.add("screenshaver.fields.standing_wave_nodal_field_2d",[0.0;2]).unwrap();
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        assert_eq!(graph.node(wave).unwrap().callable_output_index(),Some(8));
        assert_eq!(graph.node(wave).unwrap().parameters["frequency_mode"],serde_json::json!(0));
        let mut old_wire=crate::maker::graph_to_wire(&graph);
        let params=old_wire["nodes"].as_array_mut().unwrap().iter_mut()
            .find(|n|n["id"].as_u64()==Some(wave)).unwrap()["parameters"].as_object_mut().unwrap();
        for k in ["frequency_mode","mode_m_excursion","mode_n_excursion","mode_sweep_speed"] {params.remove(k);}
        params.insert("mode_m".into(),serde_json::json!(8.0));
        let restored=crate::maker::graph_from_wire(&old_wire).unwrap();
        let restored_wave=restored.nodes.iter().find(|n|n.module_id=="screenshaver.fields.standing_wave_nodal_field_2d").unwrap();
        assert_eq!(restored_wave.parameters["frequency_mode"],serde_json::json!(0));
        assert_eq!(restored_wave.parameters["mode_m"],serde_json::json!(8.0));
        assert_eq!(restored_wave.parameters.len(),15);

        assert_eq!(graph.node(coord).unwrap().definition().parameters[0].options.len(),18);
        assert_eq!(graph.node(coord).unwrap().definition().parameters[1].options[15],"Base-2 Exponential");
        graph.node_mut(coord).unwrap().parameters.insert("x_operator".into(),serde_json::json!(16));
        graph.node_mut(coord).unwrap().parameters.insert("y_operator".into(),serde_json::json!(17));
        graph.node_mut(wave).unwrap().parameters.insert("frequency_mode".into(),serde_json::json!(1));
        graph.node_mut(wave).unwrap().parameters.insert("mode_m".into(),serde_json::json!(5.5));
        graph.connect(coord,0,wave,0).unwrap();
        graph.connect(wave,0,palette,0).unwrap();
        graph.connect(palette,0,output,0).unwrap();
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf] {
            let source=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_component_op("));
            assert!(source.contains("maker_standing_wave_nodal_field_2d("));
        }
    }

    use super::*;
    fn caustic_dump(name:&str,source:&[u8]){
        if let Some(dir)=std::env::var_os("MAKER_CAUSTIC_GLSL_TEST_DIR"){
            std::fs::write(std::path::Path::new(&dir).join(name),source).unwrap();
        }
    }

    #[test]
    fn geometry_batch4_hyperbolic_honeycomb_ports_and_exports(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,outputs,kind,has_mesh,helper) in [
            ("screenshaver.geometry.hyperbolic_honeycomb_field_3d",8,"field3d",false,"maker_hh_render"),
        ]{
            let scalar=0;
            let color=1;
            let mut graph=Graph::blank();let out=graph.nodes[0].id;
            let n=graph.add(id,[0.;2]).unwrap();
            let node=graph.node(n).unwrap();let m=node.definition();
            assert_eq!(m.outputs.len(),outputs);
            let family=m.parameters.iter().find(|p|p.id=="family").unwrap();
            assert_eq!(family.options.len(),4);
            assert_eq!(m.parameters.iter().find(|p|p.id=="mode").unwrap().options.len(),5);
            for axis in ["x","y","z"]{
                let rpm=m.parameters.iter().find(|p|p.id==format!("rpm_{axis}")).unwrap();
                assert_eq!((rpm.min,rpm.max),(-120.,120.));
            }
            assert_eq!(node.callable_spec(),Some((scalar,kind)));
            assert_eq!(node.callable_output_index(),Some(outputs));
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true});
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!(rgb,outputs+1+usize::from(has_mesh));
            assert_eq!(mask,rgb+1);
            graph.connect(n,color,out,0).unwrap();
            candidate_admission(&graph).unwrap();
            let low=hyperbolic_honeycomb_work_profile(&graph,graph.node(n).unwrap()).unwrap().0;
            graph.node_mut(n).unwrap().parameters.insert("quality".to_owned(),serde_json::json!(2));
            assert!(hyperbolic_honeycomb_work_profile(&graph,graph.node(n).unwrap()).unwrap().0>low);
            graph.node_mut(n).unwrap().parameters.insert("quality".to_owned(),serde_json::json!(1));
            assert!(adaptive_preview_work(&graph).is_ok());
            assert!(graph_time_dependency_hint(&graph));
            for format in ExportFormat::ALL{
                let text=fragment_source_for_export(&graph,"",format).unwrap();
                assert!(text.contains(helper));
                assert!(!text.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
            }
            let saved=crate::maker::project_graph_to_wire(&graph);
            let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());
            let mut typed=Graph::blank();let terminal=typed.nodes[0].id;
            let source=typed.add(id,[0.;2]).unwrap();
            let normal=typed.add(if kind=="field2d"{"screenshaver.geometry.height_field_normal_2d"}else{"screenshaver.geometry.sdf_normal_estimation"},[0.;2]).unwrap();
            typed.connect(source,outputs,normal,0).unwrap();
            typed.connect(normal,0,terminal,0).unwrap();
            let text=fragment_source(&typed).unwrap();
            assert!(text.contains(&format!("maker_callable_{source}_{scalar}(")));
            let mut buffered=Graph::blank();let out=buffered.nodes[0].id;
            let source=buffered.add(id,[0.;2]).unwrap();
            let target=resources::port_id(buffered.node(out).unwrap().definition(),Direction::Input,"rgb_buffer").unwrap().slot;
            buffered.connect(source,rgb,out,target).unwrap();
            let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
            assert!(text.contains("Screenshaver-Multipass-v1:"));
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
            assert!(errors.is_empty(),"{errors:?}");
        }
    }

    #[test]
    fn geometry_batch3_registered_ports_and_direct_exports(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,outputs,kind,has_mesh,helper) in [
            ("screenshaver.geometry.pinwheel_substitution_tiling_2d",7,"field2d",false,"maker_pw_eval"),
            (crate::maker_compiler::meshes::ROLLER,5,"field3d",true,"maker_or_render"),
            (crate::maker_compiler::meshes::ARCHIM,7,"field3d",true,"maker_ac_render"),
        ]{
            let scalar=0;
            let color=1;
            let mut graph=Graph::blank();let out=graph.nodes[0].id;
            let n=graph.add(id,[0.;2]).unwrap();
            let node=graph.node(n).unwrap();let m=node.definition();
            assert_eq!(m.outputs.len(),outputs);
            assert_eq!(node.callable_spec(),Some((scalar,kind)));
            assert_eq!(node.callable_output_index(),Some(outputs));
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true});
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!(rgb,outputs+1+usize::from(has_mesh));
            assert_eq!(mask,rgb+1);
            graph.connect(n,color,out,0).unwrap();
            candidate_admission(&graph).unwrap();
            assert!(adaptive_preview_work(&graph).is_ok());
            assert!(graph_time_dependency_hint(&graph));
            for format in ExportFormat::ALL{
                let text=fragment_source_for_export(&graph,"",format).unwrap();
                assert!(text.contains(helper));
                assert!(!text.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
            }
            let saved=crate::maker::project_graph_to_wire(&graph);
            let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());
            let mut typed=Graph::blank();let terminal=typed.nodes[0].id;
            let source=typed.add(id,[0.;2]).unwrap();
            let normal=typed.add(if kind=="field2d"{"screenshaver.geometry.height_field_normal_2d"}else{"screenshaver.geometry.sdf_normal_estimation"},[0.;2]).unwrap();
            typed.connect(source,outputs,normal,0).unwrap();
            typed.connect(normal,0,terminal,0).unwrap();
            let text=fragment_source(&typed).unwrap();
            assert!(text.contains(&format!("maker_callable_{source}_{scalar}(")));
            let mut buffered=Graph::blank();let out=buffered.nodes[0].id;
            let source=buffered.add(id,[0.;2]).unwrap();
            let target=resources::port_id(buffered.node(out).unwrap().definition(),Direction::Input,"rgb_buffer").unwrap().slot;
            buffered.connect(source,rgb,out,target).unwrap();
            let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
            assert!(text.contains("Screenshaver-Multipass-v1:"));
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
            assert!(errors.is_empty(),"{errors:?}");
        }
    }

    #[test]
    fn geometry_retrofit_batch5c_ports_exports_and_old_projects(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,slot,color,normal,mask,helper,axes) in [
            ("screenshaver.geometry.hierarchical_voxel_subdivision_field_3d",7,1,8,9,"maker_hvox_render",false),
            ("screenshaver.geometry.adaptive_sdf_voxelization_field_3d",7,1,8,9,"maker_avox_",false),
            ("screenshaver.geometry.indexed_spatial_ring_field_3d",7,8,9,10,"maker_b5c_ring_render",true),
        ]{
            let adaptive=id.contains("adaptive_sdf");
            let voxel=!axes;
            let mut graph=Graph::blank();let out=graph.nodes[0].id;
            let n=graph.add(id,[0.;2]).unwrap_or_else(|e|panic!("{id}: {e}"));
            let sphere=if adaptive{
                let source=graph.add("screenshaver.geometry.sdf_sphere",[0.;2]).unwrap();graph.connect(source,0,n,0).unwrap();Some(source)
            }else{None};
            let node=graph.node(n).unwrap();let m=node.definition();
            assert_eq!(node.callable_spec(),Some((0,"field3d")),"{id}");
            assert_eq!(node.callable_output_index(),Some(slot),"{id}");
            assert_eq!(m.outputs[color].id,"color");assert_eq!(m.outputs[normal].id,"surface_normal");assert_eq!(m.outputs[mask].id,"coverage_mask");
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true},"{id}");
            for key in ["rpm_x","rpm_y","rpm_z"]{
                let p=m.parameters.iter().find(|p|p.id==key).unwrap();
                assert_eq!(p.default.as_f64(),Some(0.));assert_eq!((p.min,p.max),(-120.,120.));
            }
            assert_eq!(m.parameters.iter().filter(|p|p.ty=="color3").count(),4);
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mb=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!((rgb,mb),(m.outputs.len(),m.outputs.len()+1));
            graph.connect(n,color,out,0).unwrap();
            let profile=|g:&Graph|if voxel{voxel_work_profile(g,g.node(n).unwrap()).unwrap()}else{geometry_retrofit5c_ring_work_profile(g,g.node(n).unwrap()).unwrap()};
            let stem=id.rsplit('.').next().unwrap();
            let export=|g:&Graph,suffix:&str,format:ExportFormat|{
                let text=fragment_source_for_export(g,"",format).unwrap_or_else(|e|panic!("{id} {format:?}: {e}"));
                if format==ExportFormat::Native && suffix!="_legacy"{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{id}: {errors:?}");
                }
                if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT5C_EXPORT_DIR"){
                    std::fs::write(std::path::Path::new(&dir).join(format!("{stem}{suffix}_{format:?}.glsl")),&text).unwrap();
                }
                text
            };
            for format in ExportFormat::ALL{
                let text=export(&graph,"",format);assert!(text.contains(helper));assert!(!text.contains("Screenshaver-Multipass-v1:"));
                if let Some(s)=sphere{assert!(text.contains(&format!("maker_callable_{s}_0(c)")));assert!(text.contains("haveLeaf&&previousLeaf.halfSize"));}
            }
            if !voxel {candidate_admission(&graph).unwrap_or_else(|e|panic!("{id}: {e}"));assert!(adaptive_preview_work(&graph).is_ok());}
            let mut both=graph.clone();let blend=both.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();
            both.disconnect_input(out,0);both.connect(n,color,blend,0).unwrap();both.connect(n,mask,blend,2).unwrap();both.connect(blend,0,out,0).unwrap();
            let text=fragment_source(&both).unwrap();
            assert!(text.contains(if adaptive{"maker_voxel_view_shared_"}else{"maker_curve_view_shared_"}),"{id}: repeated direct renderer");
            let mut dense=graph.clone();dense.node_mut(n).unwrap().parameters.insert(if voxel{"max_depth"}else{"ring_count"}.into(),serde_json::json!(if voxel{4}else{32}));
            assert!(profile(&dense).0>profile(&graph).0,"{id}");export(&dense,"_dense",ExportFormat::Native);
            for mode in [0,1,2]{
                let mut variant=graph.clone();variant.node_mut(n).unwrap().parameters.insert("render_mode".into(),serde_json::json!(mode));
                export(&variant,&format!("_mode{mode}"),ExportFormat::Native);
            }
            for axis in ["x","y","z"]{
                for sign in [-1,1]{
                    let mut variant=graph.clone();let p=&mut variant.node_mut(n).unwrap().parameters;
                    for key in ["speed_x","speed_y","speed_z","orientation_animation_speed","center_animation_speed","radius_animation_speed"]{
                        if let Some(v)=p.get_mut(key){*v=serde_json::json!(0);}
                    }
                    p.insert(format!("rpm_{axis}"),serde_json::json!(13*sign));
                    export(&variant,&format!("_rpm_{axis}_{sign}"),ExportFormat::Native);
                }
            }
            if adaptive{
                let mut variant=graph.clone();variant.node_mut(n).unwrap().parameters.insert("mode".into(),serde_json::json!(1));
                export(&variant,"_shell",ExportFormat::Native);
            }
            if !voxel{
                for distribution in [1,2]{
                    let mut variant=graph.clone();variant.node_mut(n).unwrap().parameters.insert("distribution_mode".into(),serde_json::json!(distribution));
                    export(&variant,&format!("_distribution{distribution}"),ExportFormat::Native);
                }
            }
            let mut typed=graph.clone();typed.disconnect_input(out,0);
            let norm=typed.add("screenshaver.geometry.sdf_normal_estimation",[0.;2]).unwrap();
            typed.connect(n,slot,norm,0).unwrap();typed.connect(norm,0,out,0).unwrap();
            let text=export(&typed,"_legacy",ExportFormat::Native);
            assert!(text.contains(&format!("maker_callable_{n}_0(")),"{id}");
            if !voxel{assert!(!text.contains("MAKER_B4B_DIRECT_VIEW_START"));assert!(!text.contains("maker_position,maker_position"));}
            let old_inputs=typed.node(n).unwrap().definition().inputs.len()-usize::from(!voxel);
            let mut wire=crate::maker::graph_to_wire(&typed);
            for node in wire["nodes"].as_array_mut().unwrap(){
                if node["module_id"]==id{
                    node["saved_outputs"].as_array_mut().unwrap().truncate(slot);
                    node["saved_inputs"].as_array_mut().unwrap().truncate(old_inputs);
                    for key in ["rpm_x","rpm_y","rpm_z","angle_x","angle_y","angle_z","view_size","render_mode","wire_width","front","back","wire","background"]{
                        node["parameters"].as_object_mut().unwrap().remove(key);
                    }
                }
            }
            for c in wire["connections"].as_array_mut().unwrap(){
                for key in ["from_port_id","to_port_id","from_callable_output_id","from_port_type","to_port_type"]{c.as_object_mut().unwrap().remove(key);}
            }
            let restored=crate::maker::graph_from_wire(&wire).unwrap();
            assert_eq!(restored.connections,typed.connections,"{id}");
            assert_eq!(restored.node(n).unwrap().parameters["rpm_x"],serde_json::json!(0));
            assert_eq!(fragment_source(&restored).unwrap(),fragment_source(&typed).unwrap());
            for (port,destination) in [(rgb,"rgb_buffer"),(mb,"mask_buffer")]{
                let mut buffered=graph.clone();buffered.disconnect_input(out,0);
                let target=if port==mb{let blend=buffered.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();buffered.connect(blend,0,out,0).unwrap();blend}else{out};
                let input=resources::port_id(buffered.node(target).unwrap().definition(),Direction::Input,destination).unwrap().slot;
                buffered.connect(n,port,target,input).unwrap();
                let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
                assert!(text.contains("Screenshaver-Multipass-v1:"));
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);assert!(errors.is_empty(),"{id}: {errors:?}");
                assert!(fragment_source_for_export(&buffered,"",ExportFormat::Shadertoy).is_err());
            }
        }
    }

    #[test]
    fn geometry_retrofit_batch5b_ports_exports_and_old_projects(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,slot,view_id,helper,legacy_count_key,max_count) in [
            ("screenshaver.geometry.dislocated_polygon_stack_field_3d",8,"color","maker_b5b_polygon_render","layers",16.),
            ("screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d",8,"color","maker_b5b_cage_render","layers",8.),
            ("screenshaver.geometry.dislocated_nested_shell_field_3d",8,"color","maker_b5b_shell_render","layers",12.),
            ("screenshaver.geometry.pursuit_polygon_stack_3d",4,"color","maker_b5b_pursuit_render","layers",12.),
        ]{
            let mut graph=Graph::blank();let out=graph.nodes[0].id;let n=graph.add(id,[0.;2]).unwrap_or_else(|e|panic!("{id}: {e}"));
            let node=graph.node(n).unwrap();let m=node.definition();let color=slot+1;
            assert_eq!(node.callable_spec(),Some((0,"field3d")),"{id}");
            assert_eq!(node.callable_output_index(),Some(slot),"{id}");
            assert_eq!(m.outputs[color].id,view_id);
            assert_eq!(m.outputs[color+1].id,"surface_normal");assert_eq!(m.outputs[color+2].id,"coverage_mask");
            assert_eq!(m.inputs.last().unwrap().id,"view_position");
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true},"{id}");
            for axis in ["rpm_x","rpm_y","rpm_z"]{
                let p=m.parameters.iter().find(|p|p.id==axis).unwrap();
                assert_eq!(p.default.as_f64(),Some(0.));assert_eq!((p.min,p.max),(-120.,120.));
            }
            assert_eq!(m.parameters.iter().filter(|p|p.ty=="color3").count(),4);
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!((rgb,mask),(m.outputs.len(),m.outputs.len()+1));
            graph.connect(n,color,out,0).unwrap();
            candidate_admission(&graph).unwrap_or_else(|e|panic!("{id}: {e}"));
            assert!(adaptive_preview_work(&graph).is_ok(),"{id}");
            assert!(graph_time_dependency_hint(&graph),"{id}");
            let stem=id.rsplit('.').next().unwrap();
            let export=|g:&Graph,suffix:&str,format:ExportFormat|{
                let text=fragment_source_for_export(g,"",format).unwrap_or_else(|e|panic!("{id} {format:?}: {e}"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{id}: {errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
                if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT5B_EXPORT_DIR"){
                    std::fs::write(std::path::Path::new(&dir).join(format!("{stem}{suffix}_{format:?}.glsl")),&text).unwrap();
                }
                text
            };
            for format in ExportFormat::ALL{
                let text=export(&graph,"",format);assert!(text.contains(helper));assert!(!text.contains("Screenshaver-Multipass-v1:"));
            }
            let mut both=graph.clone();let blend=both.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();
            both.disconnect_input(out,0);both.connect(n,color,blend,0).unwrap();both.connect(n,color+2,blend,2).unwrap();both.connect(blend,0,out,0).unwrap();
            assert!(fragment_source(&both).unwrap().contains("maker_curve_view_shared_"),"{id}: repeated direct renderer");
            let defaultwork=geometry_retrofit5b_work_profile(&graph,graph.node(n).unwrap()).unwrap().0;
            let mut dense=graph.clone();dense.node_mut(n).unwrap().parameters.insert(legacy_count_key.into(),serde_json::json!(max_count));
            assert!(geometry_retrofit5b_work_profile(&dense,dense.node(n).unwrap()).unwrap().0>defaultwork);
            export(&dense,"_dense",ExportFormat::Native);
            // Each mode and both signed RPM directions on each axis are sampled by the GL test harness.
            for mode in [0,1,2]{
                let mut variant=graph.clone();variant.node_mut(n).unwrap().parameters.insert("render_mode".into(),serde_json::json!(mode));
                export(&variant,&format!("_mode{mode}"),ExportFormat::Native);
            }
            // Existing degrees/s animations are unchanged but disabled in this
            // isolated RPM test so opposite signs are unambiguous.
            for axis in ["x","y","z"]{
                for sign in [-1,1]{
                    let mut variant=graph.clone();let p=&mut variant.node_mut(n).unwrap().parameters;
                    for old in ["spin_x","spin_y","spin_z","offset_spin"]{if let Some(v)=p.get_mut(old){*v=serde_json::json!(0.);}}
                    p.insert(format!("rpm_{axis}"),serde_json::json!(13*sign));
                    export(&variant,&format!("_rpm_{axis}_{sign}"),ExportFormat::Native);
                }
            }
            if id.ends_with("shell_field_3d"){
                for shape in 0..5{
                    let mut v=graph.clone();let p=&mut v.node_mut(n).unwrap().parameters;
                    p.insert("shape".into(),serde_json::json!(shape));p.insert("layers".into(),serde_json::json!(3));p.insert("cutaway".into(),serde_json::json!(1.));
                    export(&v,&format!("_shape{shape}"),ExportFormat::Native);
                }
            }else if id.ends_with("cage_field_3d"){
                for solid in 0..5{
                    let mut v=graph.clone();let p=&mut v.node_mut(n).unwrap().parameters;
                    p.insert("solid".into(),serde_json::json!(solid));p.insert("connect".into(),serde_json::json!(1));
                    export(&v,&format!("_solid{solid}"),ExportFormat::Native);
                }
            }
            graph.node_mut(n).unwrap().parameters.insert("rpm_y".into(),serde_json::json!(-10.));
            let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&graph)).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());
            let mut typed=Graph::blank();let term=typed.nodes[0].id;let source=typed.add(id,[0.;2]).unwrap();
            let normal=typed.add("screenshaver.geometry.sdf_normal_estimation",[0.;2]).unwrap();
            typed.connect(source,slot,normal,0).unwrap();typed.connect(normal,0,term,0).unwrap();
            let text=export(&typed,"_legacy",ExportFormat::Native);
            assert!(text.contains(&format!("maker_callable_{source}_0(")),"{id}");
            assert!(!text.contains("MAKER_B4B_DIRECT_VIEW_START"),"{id}: unused direct-view code reached legacy field graph");
            if id.ends_with("pursuit_polygon_stack_3d"){
                assert!(!text.contains("maker_position,maker_position"),"{id}: collapsed fixed center");
            }
            let raw=geometry_retrofit5b_work_profile(&typed,typed.node(source).unwrap()).unwrap();
            assert_eq!(raw,node_safety_profile(typed.node(source).unwrap()).unwrap());
            let legacy_inputs=typed.node(source).unwrap().definition().inputs.len()-1;
            let mut wire=crate::maker::graph_to_wire(&typed);
            for node in wire["nodes"].as_array_mut().unwrap(){
                if node["module_id"]==id{
                    node["saved_outputs"].as_array_mut().unwrap().truncate(slot);
                    node["saved_inputs"].as_array_mut().unwrap().truncate(legacy_inputs);
                    if id.ends_with("pursuit_polygon_stack_3d"){for key in ["angle_x","angle_y","angle_z"]{node["parameters"].as_object_mut().unwrap().remove(key);}}
                    for key in ["rpm_x","rpm_y","rpm_z","object_angle_x","object_angle_y","object_angle_z","cutaway","view_size","grid_divisions","render_mode","wire_width","front","back","wire","background"]{
                        node["parameters"].as_object_mut().unwrap().remove(key);
                    }
                }
            }
            for c in wire["connections"].as_array_mut().unwrap(){
                for key in ["from_port_id","to_port_id","from_callable_output_id","from_port_type","to_port_type"]{c.as_object_mut().unwrap().remove(key);}
            }
            let legacy=crate::maker::graph_from_wire(&wire).unwrap();
            assert_eq!(legacy.connections,typed.connections,"{id}");
            assert_eq!(legacy.node(source).unwrap().parameters["rpm_x"],serde_json::json!(0));
            for (output,destination) in [(rgb,"rgb_buffer"),(mask,"mask_buffer")]{
                let mut buffered=Graph::blank();let term=buffered.nodes[0].id;let source=buffered.add(id,[0.;2]).unwrap();
                let target=if output==mask{let blend=buffered.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();buffered.connect(blend,0,term,0).unwrap();blend}else{term};
                let input=resources::port_id(buffered.node(target).unwrap().definition(),Direction::Input,destination).unwrap().slot;
                buffered.connect(source,output,target,input).unwrap();
                let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
                assert!(text.contains("Screenshaver-Multipass-v1:"));
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);assert!(errors.is_empty(),"{id}: {errors:?}");
                assert!(fragment_source_for_export(&buffered,"",ExportFormat::Shadertoy).is_err());
            }
        }
    }

    #[test]
    fn geometry_retrofit_batch5a_ports_exports_and_old_projects(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,slot,view_id,helper,legacy_count_key,max_count) in [
            ("screenshaver.geometry.finite_cube_cluster_field",1,"color","maker_b5a_cubes_render","count_x",4.),
            ("screenshaver.geometry.beveled_polygon_stack_field_3d",6,"color","maker_b5a_bevel_render","layers",16.),
            ("screenshaver.geometry.faceted_crystal_cluster_field_3d",5,"view_color","maker_b5a_crystal_render","count",12.),
            ("screenshaver.geometry.radial_tapered_primitive_array_field_3d",4,"color","maker_b5a_taper_render","count",32.),
        ]{
            let mut graph=Graph::blank();let out=graph.nodes[0].id;let n=graph.add(id,[0.;2]).unwrap_or_else(|e|panic!("{id}: {e}"));
            let node=graph.node(n).unwrap();let m=node.definition();let color=slot+1;
            assert_eq!(node.callable_spec(),Some((0,"field3d")),"{id}");
            assert_eq!(node.callable_output_index(),Some(slot),"{id}");
            assert_eq!(m.outputs[color].id,view_id);
            assert_eq!(m.outputs[color+1].id,"surface_normal");assert_eq!(m.outputs[color+2].id,"coverage_mask");
            if view_id=="view_color"{assert_eq!(m.outputs[1].id,"color");}
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true},"{id}");
            for axis in ["rpm_x","rpm_y","rpm_z"]{
                let p=m.parameters.iter().find(|p|p.id==axis).unwrap();
                assert_eq!(p.default.as_f64(),Some(0.));assert_eq!((p.min,p.max),(-120.,120.));
            }
            assert_eq!(m.parameters.iter().filter(|p|p.ty=="color3").count(),4);
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!((rgb,mask),(m.outputs.len(),m.outputs.len()+1));
            graph.connect(n,color,out,0).unwrap();
            candidate_admission(&graph).unwrap_or_else(|e|panic!("{id}: {e}"));
            assert!(adaptive_preview_work(&graph).is_ok(),"{id}");
            assert!(graph_time_dependency_hint(&graph),"{id}");
            let stem=id.rsplit('.').next().unwrap();
            let export=|g:&Graph,suffix:&str,format:ExportFormat|{
                let text=fragment_source_for_export(g,"",format).unwrap_or_else(|e|panic!("{id} {format:?}: {e}"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{id}: {errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
                if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT5A_EXPORT_DIR"){
                    std::fs::write(std::path::Path::new(&dir).join(format!("{stem}{suffix}_{format:?}.glsl")),&text).unwrap();
                }
                text
            };
            for format in ExportFormat::ALL{
                let text=export(&graph,"",format);assert!(text.contains(helper));assert!(!text.contains("Screenshaver-Multipass-v1:"));
            }
            let mut both=graph.clone();let blend=both.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();
            both.disconnect_input(out,0);both.connect(n,color,blend,0).unwrap();both.connect(n,color+2,blend,2).unwrap();both.connect(blend,0,out,0).unwrap();
            assert!(fragment_source(&both).unwrap().contains("maker_curve_view_shared_"),"{id}: repeated direct renderer");
            let defaultwork=geometry_retrofit5a_work_profile(&graph,graph.node(n).unwrap()).unwrap().0;
            let mut dense=graph.clone();dense.node_mut(n).unwrap().parameters.insert(legacy_count_key.into(),serde_json::json!(max_count));
            assert!(geometry_retrofit5a_work_profile(&dense,dense.node(n).unwrap()).unwrap().0>defaultwork);
            export(&dense,"_dense",ExportFormat::Native);
            // Each mode and both signed RPM directions on each axis are sampled by the GL test harness.
            for mode in [0,1,2]{
                let mut variant=graph.clone();variant.node_mut(n).unwrap().parameters.insert("render_mode".into(),serde_json::json!(mode));
                export(&variant,&format!("_mode{mode}"),ExportFormat::Native);
            }
            // Existing degrees/s animations are unchanged but disabled in this
            // isolated RPM test so opposite signs are unambiguous.
            for axis in ["x","y","z"]{
                for sign in [-1,1]{
                    let mut variant=graph.clone();let p=&mut variant.node_mut(n).unwrap().parameters;
                    for old in ["speed_x","speed_y","speed_z"]{if let Some(v)=p.get_mut(old){*v=serde_json::json!(0.);}}
                    p.insert(format!("rpm_{axis}"),serde_json::json!(13*sign));
                    export(&variant,&format!("_rpm_{axis}_{sign}"),ExportFormat::Native);
                }
            }
            graph.node_mut(n).unwrap().parameters.insert("rpm_y".into(),serde_json::json!(-10.));
            let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&graph)).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());
            let mut typed=Graph::blank();let term=typed.nodes[0].id;let source=typed.add(id,[0.;2]).unwrap();
            let normal=typed.add("screenshaver.geometry.sdf_normal_estimation",[0.;2]).unwrap();
            typed.connect(source,slot,normal,0).unwrap();typed.connect(normal,0,term,0).unwrap();
            let text=export(&typed,"_legacy",ExportFormat::Native);
            assert!(text.contains(&format!("maker_callable_{source}_0(")),"{id}");
            assert!(!text.contains("MAKER_B4B_DIRECT_VIEW_START"),"{id}: unused direct-view code reached legacy field graph");
            if id.ends_with("radial_tapered_primitive_array_field_3d"){
                assert!(!text.contains("maker_position,maker_position"),"{id}: collapsed fixed center");
            }
            let raw=geometry_retrofit5a_work_profile(&typed,typed.node(source).unwrap()).unwrap();
            assert_eq!(raw,node_safety_profile(typed.node(source).unwrap()).unwrap());
            let legacy_inputs=typed.node(source).unwrap().definition().inputs.len()-1;
            let mut wire=crate::maker::graph_to_wire(&typed);
            for node in wire["nodes"].as_array_mut().unwrap(){
                if node["module_id"]==id{
                    node["saved_outputs"].as_array_mut().unwrap().truncate(slot);
                    node["saved_inputs"].as_array_mut().unwrap().truncate(legacy_inputs);
                    for key in ["rpm_x","rpm_y","rpm_z","view_size","grid_divisions","render_mode","wire_width","front","back","wire","background"]{
                        node["parameters"].as_object_mut().unwrap().remove(key);
                    }
                }
            }
            for c in wire["connections"].as_array_mut().unwrap(){
                for key in ["from_port_id","to_port_id","from_callable_output_id","from_port_type","to_port_type"]{c.as_object_mut().unwrap().remove(key);}
            }
            let legacy=crate::maker::graph_from_wire(&wire).unwrap();
            assert_eq!(legacy.connections,typed.connections,"{id}");
            assert_eq!(legacy.node(source).unwrap().parameters["rpm_x"],serde_json::json!(0));
            for (output,destination) in [(rgb,"rgb_buffer"),(mask,"mask_buffer")]{
                let mut buffered=Graph::blank();let term=buffered.nodes[0].id;let source=buffered.add(id,[0.;2]).unwrap();
                let target=if output==mask{let blend=buffered.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();buffered.connect(blend,0,term,0).unwrap();blend}else{term};
                let input=resources::port_id(buffered.node(target).unwrap().definition(),Direction::Input,destination).unwrap().slot;
                buffered.connect(source,output,target,input).unwrap();
                let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
                assert!(text.contains("Screenshaver-Multipass-v1:"));
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);assert!(errors.is_empty(),"{id}: {errors:?}");
                assert!(fragment_source_for_export(&buffered,"",ExportFormat::Shadertoy).is_err());
            }
        }
    }

    #[test]
    fn geometry_retrofit_batch4c_ports_exports_and_old_projects(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,slot,color,helper,legacy_cost) in [
            ("screenshaver.geometry.algebraic_implicit_surface_field_3d",7,8,"maker_b4c_algebraic_render",2048),
            ("screenshaver.geometry.radiolarian_shell_3d",1,2,"maker_b4c_radiolarian_render",768),
            ("screenshaver.geometry.soap_bubble_cluster_field_3d",3,4,"maker_b4c_bubbles_render",2048),
            ("screenshaver.geometry.superformula_surface_field_3d",6,7,"maker_b4c_supershape_render",4096),
        ]{
            let mut graph=Graph::blank();let out=graph.nodes[0].id;let n=graph.add(id,[0.;2]).unwrap_or_else(|e|panic!("{id}: {e}"));
            let node=graph.node(n).unwrap();let m=node.definition();
            assert_eq!(node.callable_spec(),Some((0,"field3d")),"{id}");
            assert_eq!(node.callable_output_index(),Some(slot),"{id}");
            assert_eq!(m.outputs[color].id,"color");
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true},"{id}");
            for axis in ["rpm_x","rpm_y","rpm_z"]{
                let p=m.parameters.iter().find(|p|p.id==axis).unwrap();
                assert_eq!(p.default.as_f64(),Some(0.));assert_eq!((p.min,p.max),(-120.,120.));
            }
            assert_eq!(m.parameters.iter().filter(|p|p.ty=="color3").count(),4);
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!((rgb,mask),(m.outputs.len(),m.outputs.len()+1));
            graph.connect(n,color,out,0).unwrap();
            candidate_admission(&graph).unwrap_or_else(|e|panic!("{id}: {e}"));
            assert!(adaptive_preview_work(&graph).is_ok(),"{id}");
            assert!(graph_time_dependency_hint(&graph),"{id}");
            for format in ExportFormat::ALL{
                let text=fragment_source_for_export(&graph,"",format).unwrap_or_else(|e|panic!("{id} {format:?}: {e}"));
                assert!(text.contains(helper));assert!(!text.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{id}: {errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
                if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT4C_EXPORT_DIR"){
                    std::fs::write(std::path::Path::new(&dir).join(format!("{}_{format:?}.glsl",id.rsplit('.').next().unwrap())),text).unwrap();
                }
            }
            let mut both=graph.clone();
            let blend=both.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();
            both.disconnect_input(out,0);
            both.connect(n,color,blend,0).unwrap();
            both.connect(n,color+2,blend,2).unwrap();
            both.connect(blend,0,out,0).unwrap();
            let combined=fragment_source(&both).unwrap();
            assert!(combined.contains("maker_curve_view_shared_"),"{id}: repeated direct renderer");
            let directwork=geometry_retrofit4b_work_profile(&graph,graph.node(n).unwrap()).unwrap().0;
            graph.node_mut(n).unwrap().parameters.insert("rpm_y".into(),serde_json::json!(-10.));
            let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&graph)).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());

            let mut typed=Graph::blank();let term=typed.nodes[0].id;let source=typed.add(id,[0.;2]).unwrap();
            let normal=typed.add("screenshaver.geometry.sdf_normal_estimation",[0.;2]).unwrap();
            typed.connect(source,slot,normal,0).unwrap();typed.connect(normal,0,term,0).unwrap();
            let text=fragment_source(&typed).unwrap();
            assert!(text.contains(&format!("maker_callable_{source}_0(")),"{id}");
            assert!(!text.contains("MAKER_B4B_DIRECT_VIEW_START"),"{id}: unused direct-view code reached legacy field graph");
            if matches!(id,"screenshaver.geometry.algebraic_implicit_surface_field_3d"|"screenshaver.geometry.superformula_surface_field_3d"){
                assert!(text.contains("maker_position,vec3(0.0)"),"{id}: fixed center must not be rebound to the sample");
                assert!(!text.contains("maker_position,maker_position"),"{id}: collapsed callable center");
            }
            assert_eq!(geometry_retrofit4b_work_profile(&typed,typed.node(source).unwrap()).unwrap(),(legacy_cost,1));
            if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT4C_EXPORT_DIR"){
                std::fs::write(std::path::Path::new(&dir).join(format!("{}_Legacy.glsl",id.rsplit('.').next().unwrap())),&text).unwrap();
            }
            if id=="screenshaver.geometry.superformula_surface_field_3d"{
                assert!(directwork<legacy_cost);
                let mut shaped=graph.clone();
                shaped.node_mut(n).unwrap().parameters.insert("lon_n2".into(),serde_json::json!(4.));
                let one=geometry_retrofit4b_work_profile(&shaped,shaped.node(n).unwrap()).unwrap().0;
                assert!(one>directwork);
                candidate_admission(&shaped).unwrap();
                shaped.node_mut(n).unwrap().parameters.insert("lat_n2".into(),serde_json::json!(4.));
                let two=geometry_retrofit4b_work_profile(&shaped,shaped.node(n).unwrap()).unwrap().0;
                assert!(two>one);
                candidate_admission(&shaped).unwrap();
                let mut dense=shaped.clone();
                dense.node_mut(n).unwrap().parameters.insert("lon_symmetry".into(),serde_json::json!(24.));
                assert!(geometry_retrofit4b_work_profile(&dense,dense.node(n).unwrap()).unwrap().0>two);
                if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT4C_EXPORT_DIR"){
                    for format in ExportFormat::ALL{
                        let text=fragment_source_for_export(&shaped,"",format).unwrap();
                        std::fs::write(std::path::Path::new(&dir).join(format!("supershape_variant_{format:?}.glsl")),text).unwrap();
                    }
                }
            }else{
                assert!(geometry_retrofit4b_work_profile(&typed,typed.node(source).unwrap()).unwrap().0<directwork);
            }
            let legacy_inputs=typed.node(source).unwrap().definition().inputs.len()-1;
            let mut wire=crate::maker::graph_to_wire(&typed);
            for node in wire["nodes"].as_array_mut().unwrap(){
                if node["module_id"]==id{
                    node["saved_outputs"].as_array_mut().unwrap().truncate(slot);
                    node["saved_inputs"].as_array_mut().unwrap().truncate(legacy_inputs);
                    for key in ["rpm_x","rpm_y","rpm_z","angle_x","angle_y","angle_z","branch_layout","view_size","view_length","patch_extent","film_opacity","grid_divisions","render_mode","wire_width","front","back","wire","background"]{
                        node["parameters"].as_object_mut().unwrap().remove(key);
                    }
                }
            }
            for c in wire["connections"].as_array_mut().unwrap(){
                for key in ["from_port_id","to_port_id","from_callable_output_id","from_port_type","to_port_type"]{
                    c.as_object_mut().unwrap().remove(key);
                }
            }
            let legacy=crate::maker::graph_from_wire(&wire).unwrap();
            assert_eq!(legacy.connections,typed.connections,"{id}");
            assert_eq!(legacy.node(source).unwrap().parameters["rpm_x"],serde_json::json!(0));
            for (output,destination) in [(rgb,"rgb_buffer"),(mask,"mask_buffer")]{
                let mut buffered=Graph::blank();let out=buffered.nodes[0].id;let source=buffered.add(id,[0.;2]).unwrap();
                let target=if output==mask{let blend=buffered.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();buffered.connect(blend,0,out,0).unwrap();blend}else{out};
                let input=resources::port_id(buffered.node(target).unwrap().definition(),Direction::Input,destination).unwrap().slot;
                buffered.connect(source,output,target,input).unwrap();
                let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
                assert!(text.contains("Screenshaver-Multipass-v1:"));
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);assert!(errors.is_empty(),"{id}: {errors:?}");
            }
        }
    }

    #[test]
    fn geometry_retrofit_batch4b_ports_exports_and_old_projects(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,slot,color,helper) in [
            ("screenshaver.geometry.implicit_pleat_surface_3d",1,2,"maker_b4b_curlpleat_render"),
            ("screenshaver.geometry.depth_coupled_harmonic_surface_field_3d",6,7,"maker_b4b_depth_render"),
            ("screenshaver.geometry.gyroid_surface_field_3d",2,3,"maker_b4b_gyroid_render"),
            ("screenshaver.geometry.triply_periodic_surface_field_3d",3,4,"maker_b4b_tpms_render"),
        ]{
            let mut graph=Graph::blank();let out=graph.nodes[0].id;let n=graph.add(id,[0.;2]).unwrap_or_else(|e|panic!("{id}: {e}"));
            let node=graph.node(n).unwrap();let m=node.definition();
            assert_eq!(node.callable_spec(),Some((0,"field3d")),"{id}");
            assert_eq!(node.callable_output_index(),Some(slot),"{id}");
            assert_eq!(m.outputs[color].id,"color");
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true},"{id}");
            for axis in ["rpm_x","rpm_y","rpm_z"]{
                let p=m.parameters.iter().find(|p|p.id==axis).unwrap();
                assert_eq!(p.default.as_f64(),Some(0.));assert_eq!((p.min,p.max),(-120.,120.));
            }
            assert_eq!(m.parameters.iter().filter(|p|p.ty=="color3").count(),4);
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!((rgb,mask),(m.outputs.len(),m.outputs.len()+1));
            graph.connect(n,color,out,0).unwrap();
            candidate_admission(&graph).unwrap_or_else(|e|panic!("{id}: {e}"));
            assert!(adaptive_preview_work(&graph).is_ok(),"{id}");
            assert!(graph_time_dependency_hint(&graph),"{id}");
            for format in ExportFormat::ALL{
                let text=fragment_source_for_export(&graph,"",format).unwrap_or_else(|e|panic!("{id} {format:?}: {e}"));
                assert!(text.contains(helper));assert!(!text.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{id}: {errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
                if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT4B_EXPORT_DIR"){
                    std::fs::write(std::path::Path::new(&dir).join(format!("{}_{format:?}.glsl",id.rsplit('.').next().unwrap())),text).unwrap();
                }
            }
            let directwork=geometry_retrofit4b_work_profile(&graph,graph.node(n).unwrap()).unwrap().0;
            graph.node_mut(n).unwrap().parameters.insert("rpm_y".into(),serde_json::json!(-10.));
            let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&graph)).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());

            let mut typed=Graph::blank();let term=typed.nodes[0].id;let source=typed.add(id,[0.;2]).unwrap();
            let normal=typed.add("screenshaver.geometry.sdf_normal_estimation",[0.;2]).unwrap();
            typed.connect(source,slot,normal,0).unwrap();typed.connect(normal,0,term,0).unwrap();
            let text=fragment_source(&typed).unwrap();
            assert!(text.contains(&format!("maker_callable_{source}_0(")),"{id}");
            assert!(!text.contains("MAKER_B4B_DIRECT_VIEW_START"),"{id}: unused direct-view code reached legacy field graph");
            if id=="screenshaver.geometry.gyroid_surface_field_3d"{
                assert_eq!(geometry_retrofit4b_work_profile(&typed,typed.node(source).unwrap()).unwrap(),(14,1));
            }
            if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT4B_EXPORT_DIR"){
                std::fs::write(std::path::Path::new(&dir).join(format!("{}_Legacy.glsl",id.rsplit('.').next().unwrap())),&text).unwrap();
            }
            assert!(geometry_retrofit4b_work_profile(&typed,typed.node(source).unwrap()).unwrap().0<directwork);
            let mut wire=crate::maker::graph_to_wire(&typed);
            for node in wire["nodes"].as_array_mut().unwrap(){
                if node["module_id"]==id{
                    node["saved_outputs"].as_array_mut().unwrap().truncate(slot);
                    for key in ["rpm_x","rpm_y","rpm_z","angle_x","angle_y","angle_z","branch_layout","view_size","view_length","patch_extent","grid_divisions","render_mode","wire_width","front","back","wire","background"]{
                        node["parameters"].as_object_mut().unwrap().remove(key);
                    }
                }
            }
            for c in wire["connections"].as_array_mut().unwrap(){
                for key in ["from_port_id","to_port_id","from_callable_output_id","from_port_type","to_port_type"]{
                    c.as_object_mut().unwrap().remove(key);
                }
            }
            let legacy=crate::maker::graph_from_wire(&wire).unwrap();
            assert_eq!(legacy.connections,typed.connections,"{id}");
            assert_eq!(legacy.node(source).unwrap().parameters["rpm_x"],serde_json::json!(0));
            for (output,destination) in [(rgb,"rgb_buffer"),(mask,"mask_buffer")]{
                let mut buffered=Graph::blank();let out=buffered.nodes[0].id;let source=buffered.add(id,[0.;2]).unwrap();
                let target=if output==mask{let blend=buffered.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();buffered.connect(blend,0,out,0).unwrap();blend}else{out};
                let input=resources::port_id(buffered.node(target).unwrap().definition(),Direction::Input,destination).unwrap().slot;
                buffered.connect(source,output,target,input).unwrap();
                let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
                assert!(text.contains("Screenshaver-Multipass-v1:"));
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);assert!(errors.is_empty(),"{id}: {errors:?}");
            }
        }
    }

    #[test]
    fn geometry_retrofit_batch4a_ports_exports_and_old_projects(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,slot,color,helper) in [
            ("screenshaver.geometry.animated_pleat_field_3d",3,4,"maker_b4_pleat_render"),
            ("screenshaver.geometry.axial_harmonic_tube_field_3d",5,6,"maker_b4_axial_render"),
            ("screenshaver.geometry.capped_lobed_extrusion_sdf_3d",1,2,"maker_b4_lobed_render"),
            ("screenshaver.geometry.generalized_annular_cross_section_field_3d",5,6,"maker_b4_annular_render"),
            ("screenshaver.geometry.superquadric_surface_field_3d",4,5,"maker_b4_superquad_render"),
        ]{
            let mut graph=Graph::blank();let out=graph.nodes[0].id;let n=graph.add(id,[0.;2]).unwrap();
            let node=graph.node(n).unwrap();let m=node.definition();
            assert_eq!(node.callable_spec(),Some((0,"field3d")),"{id}");
            assert_eq!(node.callable_output_index(),Some(slot),"{id}");
            assert_eq!(m.outputs[color].id,"color");
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true},"{id}");
            for axis in ["rpm_x","rpm_y","rpm_z"]{
                let p=m.parameters.iter().find(|p|p.id==axis).unwrap();
                assert_eq!(p.default.as_f64(),Some(0.));assert_eq!((p.min,p.max),(-120.,120.));
            }
            assert_eq!(m.parameters.iter().filter(|p|p.ty=="color3").count(),4);
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!((rgb,mask),(m.outputs.len(),m.outputs.len()+1));
            graph.connect(n,color,out,0).unwrap();
            candidate_admission(&graph).unwrap_or_else(|e|panic!("{id}: {e}"));
            assert!(adaptive_preview_work(&graph).is_ok(),"{id}");
            assert!(graph_time_dependency_hint(&graph),"{id}");
            for format in ExportFormat::ALL{
                let text=fragment_source_for_export(&graph,"",format).unwrap_or_else(|e|panic!("{id} {format:?}: {e}"));
                assert!(text.contains(helper));assert!(!text.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{id}: {errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
                if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT4A_EXPORT_DIR"){
                    std::fs::write(std::path::Path::new(&dir).join(format!("{}_{format:?}.glsl",id.rsplit('.').next().unwrap())),text).unwrap();
                }
            }
            let directwork=geometry_retrofit4a_work_profile(&graph,graph.node(n).unwrap()).unwrap().0;
            graph.node_mut(n).unwrap().parameters.insert("rpm_y".into(),serde_json::json!(-10.));
            let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&graph)).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());

            let mut typed=Graph::blank();let term=typed.nodes[0].id;let source=typed.add(id,[0.;2]).unwrap();
            let normal=typed.add("screenshaver.geometry.sdf_normal_estimation",[0.;2]).unwrap();
            typed.connect(source,slot,normal,0).unwrap();typed.connect(normal,0,term,0).unwrap();
            let text=fragment_source(&typed).unwrap();
            assert!(text.contains(&format!("maker_callable_{source}_0(")),"{id}");
            assert!(geometry_retrofit4a_work_profile(&typed,typed.node(source).unwrap()).unwrap().0<directwork);
            let mut wire=crate::maker::graph_to_wire(&typed);
            for node in wire["nodes"].as_array_mut().unwrap(){
                if node["module_id"]==id{
                    node["saved_outputs"].as_array_mut().unwrap().truncate(slot);
                    for key in ["rpm_x","rpm_y","rpm_z","angle_x","angle_y","angle_z","branch_layout","view_size","view_length","patch_extent","grid_divisions","render_mode","wire_width","front","back","wire","background"]{
                        node["parameters"].as_object_mut().unwrap().remove(key);
                    }
                }
            }
            for c in wire["connections"].as_array_mut().unwrap(){
                for key in ["from_port_id","to_port_id","from_callable_output_id","from_port_type","to_port_type"]{
                    c.as_object_mut().unwrap().remove(key);
                }
            }
            let legacy=crate::maker::graph_from_wire(&wire).unwrap();
            assert_eq!(legacy.connections,typed.connections,"{id}");
            assert_eq!(legacy.node(source).unwrap().parameters["rpm_x"],serde_json::json!(0));
            for (output,destination) in [(rgb,"rgb_buffer"),(mask,"mask_buffer")]{
                let mut buffered=Graph::blank();let out=buffered.nodes[0].id;let source=buffered.add(id,[0.;2]).unwrap();
                let target=if output==mask{let blend=buffered.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();buffered.connect(blend,0,out,0).unwrap();blend}else{out};
                let input=resources::port_id(buffered.node(target).unwrap().definition(),Direction::Input,destination).unwrap().slot;
                buffered.connect(source,output,target,input).unwrap();
                let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
                assert!(text.contains("Screenshaver-Multipass-v1:"));
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);assert!(errors.is_empty(),"{id}: {errors:?}");
            }
        }
    }

    #[test]
    fn geometry_retrofit_batch3c_ports_exports_and_old_projects(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,slot,color,helper) in [
            ("screenshaver.geometry.regular_polytope_spatial_projection_field_3d",5,6,"maker_polytope_view"),
            ("screenshaver.geometry.spherical_geodesic_web_accumulation_3d",8,9,"maker_geodesic_web_view"),
            ("screenshaver.geometry.spherical_loxodrome_field_3d",5,6,"maker_loxodrome_view"),
            ("screenshaver.fields.villarceau_circle_field_3d",5,6,"maker_villarceau_view"),
            ("screenshaver.fields.viviani_curve_field_3d",4,6,"maker_viviani_view"),
        ]{
            let mut graph=Graph::blank();let out=graph.nodes[0].id;let n=graph.add(id,[0.;2]).unwrap();
            let node=graph.node(n).unwrap();let m=node.definition();
            assert_eq!(node.callable_spec(),Some((0,"field3d")),"{id}");
            assert_eq!(node.callable_output_index(),Some(slot),"{id}");
            assert_eq!(m.outputs[color].id,"color");
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true},"{id}");
            for axis in ["rpm_x","rpm_y","rpm_z"]{
                let p=m.parameters.iter().find(|p|p.id==axis).unwrap();
                assert_eq!(p.default.as_f64(),Some(0.));assert_eq!((p.min,p.max),(-120.,120.));
            }
            assert_eq!(m.parameters.iter().filter(|p|p.ty=="color3").count(),4);
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!((rgb,mask),(m.outputs.len(),m.outputs.len()+1));
            if id.ends_with("viviani_curve_field_3d"){
                assert_eq!(resources::port_id(m,Direction::Output,"curve_stream3d").unwrap().slot,5);
            }
            graph.connect(n,color,out,0).unwrap();
            candidate_admission(&graph).unwrap_or_else(|e|panic!("{id}: {e}"));
            assert!(adaptive_preview_work(&graph).is_ok(),"{id}");
            assert!(graph_time_dependency_hint(&graph),"{id}");
            for format in ExportFormat::ALL{
                let text=fragment_source_for_export(&graph,"",format).unwrap_or_else(|e|panic!("{id} {format:?}: {e}"));
                assert!(text.contains(helper));assert!(!text.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{id}: {errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
                if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT3C_EXPORT_DIR"){
                    std::fs::write(std::path::Path::new(&dir).join(format!("{}_{format:?}.glsl",id.rsplit('.').next().unwrap())),text).unwrap();
                }
            }
            let directwork=geometry_retrofit3c_work_profile(&graph,graph.node(n).unwrap()).unwrap().0;
            graph.node_mut(n).unwrap().parameters.insert("rpm_y".into(),serde_json::json!(-10.));
            let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&graph)).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());

            let mut typed=Graph::blank();let term=typed.nodes[0].id;let source=typed.add(id,[0.;2]).unwrap();
            let normal=typed.add("screenshaver.geometry.sdf_normal_estimation",[0.;2]).unwrap();
            typed.connect(source,slot,normal,0).unwrap();typed.connect(normal,0,term,0).unwrap();
            let text=fragment_source(&typed).unwrap();
            assert!(text.contains(&format!("maker_callable_{source}_0(")),"{id}");
            assert!(geometry_retrofit3c_work_profile(&typed,typed.node(source).unwrap()).unwrap().0<directwork);
            let mut wire=crate::maker::graph_to_wire(&typed);
            for node in wire["nodes"].as_array_mut().unwrap(){
                if node["module_id"]==id{
                    node["saved_outputs"].as_array_mut().unwrap().truncate(slot);
                    for key in ["rpm_x","rpm_y","rpm_z","angle_x","angle_y","angle_z","branch_layout","view_size","view_length","render_mode","wire_width","front","back","wire","background"]{
                        node["parameters"].as_object_mut().unwrap().remove(key);
                    }
                }
            }
            for c in wire["connections"].as_array_mut().unwrap(){
                for key in ["from_port_id","to_port_id","from_callable_output_id","from_port_type","to_port_type"]{
                    c.as_object_mut().unwrap().remove(key);
                }
            }
            let legacy=crate::maker::graph_from_wire(&wire).unwrap();
            assert_eq!(legacy.connections,typed.connections,"{id}");
            assert_eq!(legacy.node(source).unwrap().parameters["rpm_x"],serde_json::json!(0));
            for (output,destination) in [(rgb,"rgb_buffer"),(mask,"mask_buffer")]{
                let mut buffered=Graph::blank();let out=buffered.nodes[0].id;let source=buffered.add(id,[0.;2]).unwrap();
                let target=if output==mask{let blend=buffered.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();buffered.connect(blend,0,out,0).unwrap();blend}else{out};
                let input=resources::port_id(buffered.node(target).unwrap().definition(),Direction::Input,destination).unwrap().slot;
                buffered.connect(source,output,target,input).unwrap();
                let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
                assert!(text.contains("Screenshaver-Multipass-v1:"));
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);assert!(errors.is_empty(),"{id}: {errors:?}");
            }
        }
    }

    #[test]
    fn geometry_retrofit_batch3b_ports_exports_and_old_projects(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,slot,color,helper) in [
            ("screenshaver.fields.generalized_spatial_braid_field_3d",4,5,"maker_braid_view"),
            ("screenshaver.geometry.parametric_bridge_tube_field_3d",2,4,"maker_bridge_view"),
            ("screenshaver.geometry.polyhedral_edge_network_field_3d",5,6,"maker_poly_edge_view"),
            ("screenshaver.geometry.projected_curve_stitching_field_4d",4,5,"maker_projected_stitch_view"),
            ("screenshaver.geometry.recursive_botanical_branch_field_3d",5,6,"maker_botanical_view"),
        ]{
            let mut graph=Graph::blank();let out=graph.nodes[0].id;let n=graph.add(id,[0.;2]).unwrap();
            let node=graph.node(n).unwrap();let m=node.definition();
            assert_eq!(node.callable_spec(),Some((0,"field3d")),"{id}");
            assert_eq!(node.callable_output_index(),Some(slot),"{id}");
            assert_eq!(m.outputs[color].id,"color");
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true},"{id}");
            for axis in ["rpm_x","rpm_y","rpm_z"]{
                let p=m.parameters.iter().find(|p|p.id==axis).unwrap();
                assert_eq!(p.default.as_f64(),Some(0.));assert_eq!((p.min,p.max),(-120.,120.));
            }
            assert_eq!(m.parameters.iter().filter(|p|p.ty=="color3").count(),4);
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!((rgb,mask),(m.outputs.len(),m.outputs.len()+1));
            if id.ends_with("parametric_bridge_tube_field_3d"){
                assert_eq!(resources::port_id(m,Direction::Input,"curve_path3d").unwrap().slot,4);
                assert_eq!(resources::port_id(m,Direction::Output,"curve_stream3d").unwrap().slot,3);
            }
            if id.ends_with("recursive_botanical_branch_field_3d"){assert_eq!(node.parameters["branch_layout"],serde_json::json!(1));}
            graph.connect(n,color,out,0).unwrap();
            candidate_admission(&graph).unwrap_or_else(|e|panic!("{id}: {e}"));
            assert!(adaptive_preview_work(&graph).is_ok(),"{id}");
            assert!(graph_time_dependency_hint(&graph),"{id}");
            for format in ExportFormat::ALL{
                let text=fragment_source_for_export(&graph,"",format).unwrap_or_else(|e|panic!("{id} {format:?}: {e}"));
                assert!(text.contains(helper));assert!(!text.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{id}: {errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
                if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT3B_EXPORT_DIR"){
                    std::fs::write(std::path::Path::new(&dir).join(format!("{}_{format:?}.glsl",id.rsplit('.').next().unwrap())),text).unwrap();
                }
            }
            let directwork=geometry_retrofit3b_work_profile(&graph,graph.node(n).unwrap()).unwrap().0;
            graph.node_mut(n).unwrap().parameters.insert("rpm_y".into(),serde_json::json!(-10.));
            let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&graph)).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());

            let mut typed=Graph::blank();let term=typed.nodes[0].id;let source=typed.add(id,[0.;2]).unwrap();
            let normal=typed.add("screenshaver.geometry.sdf_normal_estimation",[0.;2]).unwrap();
            typed.connect(source,slot,normal,0).unwrap();typed.connect(normal,0,term,0).unwrap();
            let text=fragment_source(&typed).unwrap();
            assert!(text.contains(&format!("maker_callable_{source}_0(")),"{id}");
            assert!(geometry_retrofit3b_work_profile(&typed,typed.node(source).unwrap()).unwrap().0<directwork);
            let mut wire=crate::maker::graph_to_wire(&typed);
            for node in wire["nodes"].as_array_mut().unwrap(){
                if node["module_id"]==id{
                    node["saved_outputs"].as_array_mut().unwrap().truncate(slot);
                    for key in ["rpm_x","rpm_y","rpm_z","angle_x","angle_y","angle_z","branch_layout","view_size","view_length","render_mode","wire_width","front","back","wire","background"]{
                        node["parameters"].as_object_mut().unwrap().remove(key);
                    }
                }
            }
            for c in wire["connections"].as_array_mut().unwrap(){
                for key in ["from_port_id","to_port_id","from_callable_output_id","from_port_type","to_port_type"]{
                    c.as_object_mut().unwrap().remove(key);
                }
            }
            let legacy=crate::maker::graph_from_wire(&wire).unwrap();
            assert_eq!(legacy.connections,typed.connections,"{id}");
            assert_eq!(legacy.node(source).unwrap().parameters["rpm_x"],serde_json::json!(0));
            if id.ends_with("recursive_botanical_branch_field_3d"){assert_eq!(legacy.node(source).unwrap().parameters["branch_layout"],serde_json::json!(0));}
            for (output,destination) in [(rgb,"rgb_buffer"),(mask,"mask_buffer")]{
                let mut buffered=Graph::blank();let out=buffered.nodes[0].id;let source=buffered.add(id,[0.;2]).unwrap();
                let target=if output==mask{let blend=buffered.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();buffered.connect(blend,0,out,0).unwrap();blend}else{out};
                let input=resources::port_id(buffered.node(target).unwrap().definition(),Direction::Input,destination).unwrap().slot;
                buffered.connect(source,output,target,input).unwrap();
                let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
                assert!(text.contains("Screenshaver-Multipass-v1:"));
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);assert!(errors.is_empty(),"{id}: {errors:?}");
            }
        }
    }

    #[test]
    fn geometry_retrofit_batch3a_ports_exports_and_old_projects(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,slot,color,scalar,kind,helper,feedback) in [
            ("screenshaver.fields.chaotic_trajectory_proximity_field_3d",5,6,0,"field3d","maker_chaotic_view",false),
            ("screenshaver.geometry.curve_stitching_field_3d",4,5,0,"field3d","maker_stitch_view",false),
            ("screenshaver.geometry.deforming_hilbert_curve_3d",4,3,0,"field2d","maker_hilbert_curve",false),
            ("screenshaver.geometry.differential_growth_curve_field_3d",6,1,0,"field3d","maker_dgc3_render",true),
            ("screenshaver.geometry.fullerene_cage_field_3d",8,9,0,"field3d","maker_full_view",false),
        ]{
            let mut graph=Graph::blank();let out=graph.nodes[0].id;
            let n=graph.add(id,[0.;2]).unwrap();
            let node=graph.node(n).unwrap();let m=node.definition();
            assert_eq!(node.callable_spec(),Some((scalar,kind)), "{id}");
            assert_eq!(node.callable_output_index(),Some(slot), "{id}");
            assert_eq!(m.outputs[color].id,"color");
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true}, "{id}");
            for axis in ["rpm_x","rpm_y","rpm_z"] {
                let p=m.parameters.iter().find(|p|p.id==axis).unwrap();
                assert_eq!(p.default.as_f64(),Some(0.));
            }
            let short=id.rsplit('.').next().unwrap();
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").map(|p|p.slot);
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").map(|p|p.slot);
            if feedback {assert!(rgb.is_none() && mask.is_none());}
            else {assert_eq!(rgb,Some(m.outputs.len()));assert_eq!(mask,Some(m.outputs.len()+1));}
            graph.connect(n,color,out,0).unwrap();
            candidate_admission(&graph).unwrap_or_else(|e|panic!("{id}: {e}"));
            assert!(adaptive_preview_work(&graph).is_ok(),"{id}");
            assert!(graph_time_dependency_hint(&graph),"{id}");
            let formats:&[ExportFormat]=if feedback{&[ExportFormat::Native]}else{&ExportFormat::ALL};
            for &format in formats{
                let text=fragment_source_for_export(&graph,"",format).unwrap_or_else(|e|panic!("{id} {format:?}: {e}"));
                assert!(text.contains(helper));
                assert_eq!(text.contains("Screenshaver-Multipass-v1:"),feedback);
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{id}: {errors:?}");
                }
                if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT3_EXPORT_DIR"){
                    std::fs::write(std::path::Path::new(&dir).join(format!("{short}_{format:?}.glsl")),text).unwrap();
                }
            }
            graph.node_mut(n).unwrap().parameters.insert("rpm_y".into(),serde_json::json!(-10.));
            let saved=crate::maker::project_graph_to_wire(&graph);
            let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());
            let mut typed=Graph::blank();let terminal=typed.nodes[0].id;
            let source=typed.add(id,[0.;2]).unwrap();
            let normal=typed.add(if kind=="field2d"{"screenshaver.geometry.height_field_normal_2d"}else{"screenshaver.geometry.sdf_normal_estimation"},[0.;2]).unwrap();
            typed.connect(source,slot,normal,0).unwrap();
            typed.connect(normal,0,terminal,0).unwrap();
            let text=fragment_source(&typed).unwrap();
            assert!(text.contains(&format!("maker_callable_{source}_{scalar}(")),"{id}");
            // A numeric-only legacy project has no new rotation/style keys.
            let mut wire=crate::maker::graph_to_wire(&typed);
            for node in wire["nodes"].as_array_mut().unwrap(){
                if node["module_id"]==id{
                    for key in ["rpm_x","rpm_y","rpm_z","render_mode","wire_width","wire"] {
                        node["parameters"].as_object_mut().unwrap().remove(key);
                    }
                }
            }
            for c in wire["connections"].as_array_mut().unwrap(){
                for key in ["from_port_id","to_port_id","from_callable_output_id","from_port_type","to_port_type"] {
                    c.as_object_mut().unwrap().remove(key);
                }
            }
            let legacy=crate::maker::graph_from_wire(&wire).unwrap();
            assert_eq!(legacy.connections,typed.connections,"{id}");
            assert_eq!(legacy.node(source).unwrap().parameters["rpm_x"].as_f64(),Some(0.));
            if let Some(rgb)=rgb{
                let mut buffered=Graph::blank();let out=buffered.nodes[0].id;
                let source=buffered.add(id,[0.;2]).unwrap();
                let target=resources::port_id(buffered.node(out).unwrap().definition(),Direction::Input,"rgb_buffer").unwrap().slot;
                buffered.connect(source,rgb,out,target).unwrap();
                let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
                assert!(text.contains("Screenshaver-Multipass-v1:"));
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                assert!(errors.is_empty(),"{id}: {errors:?}");
            }
        }
    }

    #[test]
    fn geometry_retrofit_batch2_indicators_and_cost(){
        use crate::maker_compiler::meshes;
        let _=crate::maker_library::initialize();
        for id in [meshes::ENNEPER,meshes::PETAL,meshes::MOBIUS,meshes::RULED,meshes::WAVE]{
            let mut g=Graph::blank();let out=g.nodes[0].id;let n=g.add(id,[0.;2]).unwrap();
            let node=g.node(n).unwrap();
            assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
            let color=node.definition().outputs.iter().position(|p|p.id=="color").unwrap();
            g.connect(n,color,out,0).unwrap();
            let medium=geometry_batch2_work_profile(&g,g.node(n).unwrap()).unwrap().0;
            g.node_mut(n).unwrap().parameters.insert("detail".into(),serde_json::json!(2));
            let fine=geometry_batch2_work_profile(&g,g.node(n).unwrap()).unwrap().0;
            assert!(fine>medium && medium<12000,"{id}: {medium} {fine}");
            g.disconnect_input(out,0);g.connect(n,0,out,0).unwrap();
            assert!(geometry_batch2_work_profile(&g,g.node(n).unwrap()).unwrap().0 < medium);
        }
    }

    #[test]
    fn geometry_retrofit_batch1_indicators_and_cost(){
        let _=crate::maker_library::initialize();
        for id in [crate::maker_compiler::meshes::DINI,crate::maker_compiler::meshes::PROJECTIVE]{
            let mut g=Graph::blank();let terminal=g.nodes[0].id;let n=g.add(id,[0.;2]).unwrap();
            assert_eq!(NodeControlIndicators::for_module(g.node(n).unwrap().definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
            g.connect(n,5,terminal,0).unwrap();
            let before=geometry_batch2_work_profile(&g,g.node(n).unwrap()).unwrap().0;
            g.node_mut(n).unwrap().parameters.insert("detail".into(),serde_json::json!(2));
            let after=geometry_batch2_work_profile(&g,g.node(n).unwrap()).unwrap().0;
            assert!(after>before && before<12000);
        }
    }
    #[test]
    fn torus_knot_standard_indicators_and_output_cost(){
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let n=graph.add(crate::maker_compiler::meshes::TORUS_KNOT,[0.;2]).unwrap();
        let m=graph.node(n).unwrap().definition();
        assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true});
        graph.connect(n,8,out,0).unwrap();
        let baseline=geometry_batch2_work_profile(&graph,graph.node(n).unwrap()).unwrap().0;
        let node=graph.node_mut(n).unwrap();node.parameters.insert("segments".into(),serde_json::json!(512));
        node.parameters.insert("winding_p".into(),serde_json::json!(5));
        node.parameters.insert("winding_q".into(),serde_json::json!(5));
        let high=geometry_batch2_work_profile(&graph,graph.node(n).unwrap()).unwrap().0;
        assert!(high>baseline);
        assert!(baseline<12000);
    }
    #[test]
    fn geometry_batch2_registered_ports_and_direct_exports(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,outputs,color,scalar,has_mesh,helper) in [
            (crate::maker_compiler::meshes::KLEIN,6,4,2,true,"maker_kb_render"),
            (crate::maker_compiler::meshes::CATENOID,7,4,2,true,"maker_ch_render"),
            (crate::maker_compiler::meshes::COSTA,6,4,2,true,"maker_costa_render"),
            ("screenshaver.geometry.constant_width_curve_accumulation_2d",5,1,0,false,"maker_cw_eval"),
        ]{
            let mut graph=Graph::blank();let out=graph.nodes[0].id;
            let n=graph.add(id,[0.;2]).unwrap();
            let node=graph.node(n).unwrap();let m=node.definition();
            assert_eq!(m.outputs.len(),outputs);
            assert_eq!(node.callable_spec(),Some((scalar,"field2d")));
            assert_eq!(node.callable_output_index(),Some(outputs));
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true});
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!(rgb,outputs+1+usize::from(has_mesh));
            assert_eq!(mask,rgb+1);
            graph.connect(n,color,out,0).unwrap();
            candidate_admission(&graph).unwrap();
            assert!(adaptive_preview_work(&graph).is_ok());
            assert!(graph_time_dependency_hint(&graph));
            for format in ExportFormat::ALL{
                let text=fragment_source_for_export(&graph,"",format).unwrap();
                assert!(text.contains(helper));
                assert!(!text.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
            }
            let saved=crate::maker::project_graph_to_wire(&graph);
            let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());
            let mut typed=Graph::blank();let terminal=typed.nodes[0].id;
            let source=typed.add(id,[0.;2]).unwrap();
            let normal=typed.add("screenshaver.geometry.height_field_normal_2d",[0.;2]).unwrap();
            typed.connect(source,outputs,normal,0).unwrap();
            typed.connect(normal,0,terminal,0).unwrap();
            let text=fragment_source(&typed).unwrap();
            assert!(text.contains(&format!("maker_callable_{source}_{scalar}(")));
            let mut buffered=Graph::blank();let out=buffered.nodes[0].id;
            let source=buffered.add(id,[0.;2]).unwrap();
            let target=resources::port_id(buffered.node(out).unwrap().definition(),Direction::Input,"rgb_buffer").unwrap().slot;
            buffered.connect(source,rgb,out,target).unwrap();
            let text=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
            assert!(text.contains("Screenshaver-Multipass-v1:"));
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
            assert!(errors.is_empty(),"{errors:?}");
        }
    }

    #[test]
    fn geometry_batch1_ports_controls_and_direct_exports(){
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat,resources::{self,Direction}};
        let _=crate::maker_library::initialize();
        for (id,ty,outputs,helper) in [
            ("screenshaver.geometry.poncelet_billiard_accumulation_2d","field2d",6,"maker_pb_eval"),
            ("screenshaver.geometry.hopf_fibration_fiber_field_3d","field3d",10,"maker_hf_render"),
            (crate::maker_compiler::meshes::JITTERBUG,"field3d",7,"maker_jb_render"),
        ]{
            let mut graph=Graph::blank();let out=graph.nodes[0].id;
            let n=graph.add(id,[0.0;2]).unwrap();
            let node=graph.node(n).unwrap();let m=node.definition();
            assert_eq!(m.outputs.len(),outputs);
            assert_eq!(node.callable_spec(),Some((0,ty)));
            assert_eq!(node.callable_output_index(),Some(outputs));
            assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true});
            if ty=="field3d"{
                for axis in ["x","y","z"]{
                    let p=m.parameters.iter().find(|p|p.id==format!("rpm_{axis}")).unwrap();
                    assert_eq!((p.min,p.max),(-120.,120.));
                }
            }
            let rgb=resources::port_id(m,Direction::Output,"rgb_buffer").unwrap().slot;
            let mask=resources::port_id(m,Direction::Output,"mask_buffer").unwrap().slot;
            assert_eq!(rgb,outputs+1+usize::from(id==crate::maker_compiler::meshes::JITTERBUG));
            assert_eq!(mask,rgb+1);
            graph.connect(n,1,out,0).unwrap();
            candidate_admission(&graph).unwrap();
            assert!(adaptive_preview_work(&graph).is_ok());
            assert!(graph_time_dependency_hint(&graph));
            for format in ExportFormat::ALL{
                let src=fragment_source_for_export(&graph,"",format).unwrap();
                assert!(src.contains(helper));
                assert!(!src.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&src);
                    assert!(errors.is_empty(),"{errors:?}");
                    crate::maker::candidate_complexity_gate(&src).unwrap();
                }
            }
            let saved=crate::maker::project_graph_to_wire(&graph);
            let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
            assert_eq!(fragment_source(&graph).unwrap(),fragment_source(&restored).unwrap());
            // The first scalar is the actual spatial distance, not direct render depth.
            let mut field=Graph::blank();let out=field.nodes[0].id;
            let source=field.add(id,[0.0;2]).unwrap();
            if ty=="field3d"{
                let march=field.add("screenshaver.fields.sdf_raymarch",[0.0;2]).unwrap();
                field.connect(source,0,march,0).unwrap();
                field.connect(march,0,out,0).unwrap();
            }else{
                let filter=field.add(crate::maker_compiler::EDGE_FILTER_ID,[0.0;2]).unwrap();
                let pal=field.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
                field.connect(source,0,filter,0).unwrap();
                field.connect(filter,0,pal,0).unwrap();
                field.connect(pal,0,out,0).unwrap();
            }
            let src=fragment_source(&field).unwrap();
            assert!(src.contains(&format!("maker_callable_{source}_0(")));
            assert!(safety_work(&field).is_ok());
            // Exercise the actual synthetic field port against a typed field input.
            let mut typed=Graph::blank();let terminal=typed.nodes[0].id;
            let source=typed.add(id,[0.0;2]).unwrap();
            let normal=typed.add(if ty=="field3d"{"screenshaver.geometry.sdf_normal_estimation"}else{"screenshaver.geometry.height_field_normal_2d"},[0.0;2]).unwrap();
            typed.connect(source,outputs,normal,0).unwrap();
            typed.connect(normal,0,terminal,0).unwrap();
            let src=fragment_source(&typed).unwrap();
            assert!(src.contains(&format!("maker_callable_{source}_0(")));
            let mut buffered=Graph::blank();let out=buffered.nodes[0].id;
            let source=buffered.add(id,[0.0;2]).unwrap();
            let target=resources::port_id(buffered.node(out).unwrap().definition(),Direction::Input,"rgb_buffer").unwrap().slot;
            buffered.connect(source,rgb,out,target).unwrap();
            let src=fragment_source_for_export(&buffered,"",ExportFormat::Native).unwrap();
            assert!(src.contains("Screenshaver-Multipass-v1:"));
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(&src);
            assert!(errors.is_empty(),"{errors:?}");
        }
    }

    #[test]
    fn caustic_projector_registration_and_current_frame_exports(){
        use crate::maker_compiler::{CAUSTIC_ID,fragment_source,fragment_source_for_export,export_file,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let n=graph.add(CAUSTIC_ID,[0.0;2]).unwrap();
        assert_eq!(NodeControlIndicators::for_module(graph.node(n).unwrap().definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        graph.connect(n,4,out,0).unwrap();
        let src=fragment_source(&graph).unwrap();
        let manifest:serde_json::Value=serde_json::from_str(src.lines().find_map(|line|line.strip_prefix("// Screenshaver-Multipass-v1: ")).unwrap()).unwrap();
        assert_eq!(manifest["buffers"].as_array().unwrap().len(),4);
        assert_eq!(manifest["buffers"][0]["size"],serde_json::json!([96,96]));
        assert_eq!(manifest["buffers"][2]["channels"][1]["buffer"],1);
        assert_eq!(manifest["image"][0]["buffer"],3);
        assert!(manifest["buffers"][0]["source"].as_str().unwrap().contains("maker_rc_trace("));
        assert!(adaptive_preview_work(&graph).is_ok());
        assert!(candidate_admission(&graph).is_err());
        assert!(crate::maker::candidate_complexity_gate(&src).is_ok());
        caustic_dump("projector_native.glsl",src.as_bytes());
        caustic_dump("projector_shadertoy.zip",&export_file(&graph,"",ExportFormat::Shadertoy).unwrap());
        assert!(fragment_source_for_export(&graph,"",ExportFormat::Sandbox).is_err());
        assert!(fragment_source_for_export(&graph,"",ExportFormat::Isf).is_err());
        let lens=graph.add("screenshaver.geometry.sdf_sphere",[0.0;2]).unwrap();
        graph.node_mut(lens).unwrap().parameters.insert("radius".into(),serde_json::json!(0.7));
        graph.connect(lens,0,n,0).unwrap();
        let src=fragment_source(&graph).unwrap();
        assert!(src.contains(&format!("maker_callable_{lens}_0(q)")));
        caustic_dump("projector_sphere_native.glsl",src.as_bytes());
        graph.node_mut(n).unwrap().parameters.insert("dispersion".into(),serde_json::json!(0.0));
        graph.node_mut(n).unwrap().parameters.insert("filter".into(),serde_json::json!(0.0));
        caustic_dump("projector_mono_native.glsl",fragment_source(&graph).unwrap().as_bytes());
        // Spatial consumers may resample the resolved map, but not the
        // refractor's geometry at their own image coordinates.
        let filter=graph.add(crate::maker_compiler::EDGE_FILTER_ID,[0.0;2]).unwrap();
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        graph.connect(n,0,filter,0).unwrap();
        graph.connect(filter,0,palette,0).unwrap();
        graph.connect(palette,0,out,0).unwrap();
        let src=fragment_source(&graph).unwrap();
        assert!(src.contains(&format!("maker_callable_{n}_0(vec3(p,0.0))")));
        assert!(crate::maker::candidate_complexity_gate(&src).is_ok());
        caustic_dump("projector_composed_native.glsl",src.as_bytes());
        let n2=graph.add(CAUSTIC_ID,[0.0;2]).unwrap();
        graph.connect(n2,0,n,0).unwrap();
        assert!(fragment_source(&graph).is_err());
    }

    #[test]
    fn caustic_batch_callable_filter_and_lattice_export(){
        use crate::maker_compiler::{EDGE_FILTER_ID,INSTANCE_LATTICE_ID,fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        assert_eq!(crate::maker_library::get().modules.len(),791);
        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let source=graph.add("screenshaver.noise.rotating_gradient_noise_2d",[0.0;2]).unwrap();
        graph.node_mut(source).unwrap().parameters.insert("frequency".into(),serde_json::json!(8.0));
        let filter=graph.add(EDGE_FILTER_ID,[0.0;2]).unwrap();
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        assert_eq!(graph.node(filter).unwrap().callable_spec(),Some((0,"field2d")));
        assert_eq!(NodeControlIndicators::for_module(graph.node(filter).unwrap().definition()),NodeControlIndicators{colors:false,speed:false,rotation:false});
        graph.connect(source,0,filter,0).unwrap();
        graph.connect(filter,0,palette,0).unwrap();
        graph.connect(palette,0,out,0).unwrap();
        let src=fragment_source(&graph).unwrap();
        assert!(src.contains(&format!("maker_callable_{source}_0(vec3(p,0.0))")));
        assert!(adaptive_preview_work(&graph).is_ok());
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let src=fragment_source_for_export(&graph,"",format).unwrap();
            caustic_dump(&format!("filter_{format:?}.glsl").to_lowercase(),src.as_bytes());
        }
        graph.connect(source,1,filter,1).unwrap();
        let normal=graph.add("screenshaver.geometry.height_field_normal_2d",[0.0;2]).unwrap();
        graph.connect(filter,5,normal,0).unwrap();
        graph.connect(normal,0,out,0).unwrap();
        let src=fragment_source(&graph).unwrap();
        assert!(src.contains(&format!("maker_field2d_{filter}_5(")));
        assert!(src.contains(&format!("maker_callable_{source}_1(vec3(p,0.0))")));
        caustic_dump("filter_guided_native.glsl",fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap().as_bytes());

        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let box_node=graph.add("screenshaver.geometry.sdf_box",[0.0;2]).unwrap();
        for key in ["size_x","size_y","size_z"]{graph.node_mut(box_node).unwrap().parameters.insert(key.into(),serde_json::json!(0.28));}
        let lattice=graph.add(INSTANCE_LATTICE_ID,[0.0;2]).unwrap();
        assert_eq!(graph.node(lattice).unwrap().callable_spec(),Some((0,"field3d")));
        assert_eq!(NodeControlIndicators::for_module(graph.node(lattice).unwrap().definition()),NodeControlIndicators{colors:false,speed:true,rotation:true});
        let marcher=graph.add("screenshaver.fields.sdf_raymarch",[0.0;2]).unwrap();
        graph.connect(box_node,0,lattice,0).unwrap();
        graph.connect(lattice,0,marcher,0).unwrap();
        graph.connect(marcher,0,out,0).unwrap();
        graph.node_mut(lattice).unwrap().parameters.insert("origin_x".into(),serde_json::json!(0.8));
        graph.node_mut(lattice).unwrap().parameters.insert("origin_y".into(),serde_json::json!(0.8));
        graph.node_mut(marcher).unwrap().parameters.insert("max_distance".into(),serde_json::json!(12.0));
        let src=fragment_source(&graph).unwrap();
        assert!(src.contains(&format!("maker_callable_{box_node}_0(p)")));
        assert!(adaptive_preview_work(&graph).is_ok());
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            let src=fragment_source_for_export(&graph,"",format).unwrap();
            caustic_dump(&format!("lattice_{format:?}.glsl").to_lowercase(),src.as_bytes());
        }
    }


    #[test]
    fn generalized_koch_boundary_registration_export_callable_and_budget() {
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let id="screenshaver.fractals.generalized_koch_fractal_boundary_field_2d";
        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let fractal=graph.add(id,[0.0;2]).unwrap();
        let node=graph.node(fractal).unwrap();
        assert_eq!(node.definition().category,"Fractals");
        assert_eq!(node.callable_spec(),Some((0,"field2d")));
        assert_eq!(NodeControlIndicators::for_module(node.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        assert!(!crate::maker_library::get().errors.iter().any(|e|e.contains(id)));
        assert_eq!(node.output_port(7).unwrap().name,"Field 2D");
        graph.connect(fractal,6,out,0).unwrap();
        assert!(adaptive_preview_work(&graph).is_ok());
        assert!(candidate_admission(&graph).is_ok());
        let baseline=safety_work(&graph).unwrap().0;
        let dump=|name:&str,format:ExportFormat,source:String|{
            if let Some(dir)=std::env::var_os("MAKER_KOCH_GLSL_TEST_DIR"){
                let suffix=match format{ExportFormat::Native=>"native",ExportFormat::Shadertoy=>"shadertoy",ExportFormat::Sandbox=>"sandbox",ExportFormat::Isf=>"isf"};
                std::fs::write(std::path::Path::new(&dir).join(format!("{name}_{suffix}.glsl")),source).unwrap();
            }
        };
        for mode in 0..=6 {
            graph.node_mut(fractal).unwrap().parameters.insert("mode".into(),serde_json::json!(mode));
            for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf] {
                let src=fragment_source_for_export(&graph,"",format).unwrap();
                assert!(src.contains("maker_koch_eval("));
                assert!(src.contains("4096"));
                dump(&format!("koch_mode{mode}"),format,src);
            }
        }
        graph.node_mut(fractal).unwrap().parameters.insert("sides".into(),serde_json::json!(12));
        graph.node_mut(fractal).unwrap().parameters.insert("depth".into(),serde_json::json!(5));
        assert!(safety_work(&graph).unwrap().0>baseline);
        assert!(candidate_admission(&graph).is_err());
        assert!(adaptive_preview_work(&graph).is_ok());
        dump("koch_maximum",ExportFormat::Native,fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap());
        graph.node_mut(fractal).unwrap().parameters.insert("sides".into(),serde_json::json!(3));
        graph.node_mut(fractal).unwrap().parameters.insert("depth".into(),serde_json::json!(2));
        graph.node_mut(fractal).unwrap().parameters.insert("mode".into(),serde_json::json!(0));
        let normal=graph.add("screenshaver.geometry.height_field_normal_2d",[0.0;2]).unwrap();
        graph.connect(fractal,7,normal,0).unwrap();
        graph.connect(normal,0,out,0).unwrap();
        let src=fragment_source(&graph).unwrap();
        assert!(src.contains(&format!("maker_field2d_{fractal}_7(")));
        assert!(src.contains("maker_koch_eval("));
        assert!(safety_work(&graph).is_ok());
        dump("koch_callable",ExportFormat::Native,fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap());
    }

    #[test]
    fn shader_deconstruction_batch2_enn_render_and_callable() {
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let enn=graph.add("screenshaver.geometry.generalized_enneper_surface_field_3d",[0.0;2]).unwrap();
        let module=graph.node(enn).unwrap().definition();
        assert_eq!(NodeControlIndicators::for_module(module),NodeControlIndicators{colors:true,speed:true,rotation:true});
        graph.connect(enn,1,out,0).unwrap();
        assert!(adaptive_preview_work(&graph).is_ok());
        // The default direct renderer is allowed in adaptive preview, but intentionally
        // deferred under the stricter discovery frame budget.
        assert!(candidate_admission(&graph).is_err());
        let dump=|name:&str,format:ExportFormat,source:String|{
            if let Some(dir)=std::env::var_os("MAKER_BATCH2_GLSL_TEST_DIR"){
                let suffix=match format{ExportFormat::Native=>"native",ExportFormat::Shadertoy=>"shadertoy",ExportFormat::Sandbox=>"sandbox",ExportFormat::Isf=>"isf"};
                std::fs::write(std::path::Path::new(&dir).join(format!("{name}_{suffix}.glsl")),source).unwrap();
            }
        };
        for order in [1,2,4] {
            graph.node_mut(enn).unwrap().parameters.insert("order".into(),serde_json::json!(order));
            for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf] {
                let src=fragment_source_for_export(&graph,"",format).unwrap();
                assert!(src.contains("maker_genenn_render("));
                dump(&format!("enneper_order{order}"),format,src);
            }
        }
        graph.node_mut(enn).unwrap().parameters.insert("order".into(),serde_json::json!(2));
        let ray=graph.add("screenshaver.fields.sdf_raymarch",[0.0;2]).unwrap();
        let camera=graph.add("screenshaver.camera.orthographic_camera_ray_generator",[0.0;2]).unwrap();
        graph.node_mut(camera).unwrap().parameters.insert("vertical_size".into(),serde_json::json!(1.9));
        graph.node_mut(ray).unwrap().parameters.insert("camera_source".into(),serde_json::json!(1));
        graph.connect(enn,0,ray,0).unwrap();graph.connect(camera,0,ray,2).unwrap();graph.connect(camera,1,ray,3).unwrap();graph.connect(ray,0,out,0).unwrap();
        let src=fragment_source(&graph).unwrap();
        assert!(src.contains("maker_genenn_field(maker_position,vec3(0.0),"));
        assert!(src.contains(&format!("maker_callable_{enn}_0(")));
        assert!(safety_work(&graph).is_ok());
        dump("enneper_callable",ExportFormat::Native,fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap());
    }

    #[test]
    fn oblique_lattice_and_proximity_integrator_callable_exports_and_budget() {
        use crate::maker_compiler::{fragment_source_for_export,ExportFormat,fragment_source};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let lattice=graph.add("screenshaver.geometry.axially_modulated_oblique_lattice_field_3d",[0.0;2]).unwrap();
        let n=graph.node(lattice).unwrap();
        assert_eq!(n.callable_spec(),Some((0,"field3d")));
        assert_eq!(NodeControlIndicators::for_module(n.definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        for axis in ["x","y","z"] {
            let p=n.definition().parameters.iter().find(|p|p.id==format!("rpm_{axis}")).unwrap();
            assert_eq!((p.min,p.max),(-120.0,120.0));
        }
        let dump=|label:&str,format:ExportFormat,source:String|{
            if format==ExportFormat::Native {
                let (_,rejections)=crate::preprocess_shader::analyze_native_shader(&source);
                assert!(rejections.is_empty(),"{label}: {rejections:?}");
            }
            if let Some(path)=std::env::var_os("MAKER_LATTICE_TEST_DIR"){
                let suffix=match format{ExportFormat::Native=>"native",ExportFormat::Shadertoy=>"shadertoy",ExportFormat::Sandbox=>"sandbox",ExportFormat::Isf=>"isf"};
                std::fs::write(std::path::Path::new(&path).join(format!("{label}_{suffix}.glsl")),source).unwrap();
            }
        };
        let formats=[ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf];
        graph.connect(lattice,1,out,0).unwrap();
        assert!(fragment_source(&graph).unwrap().contains("maker_aol_render("));
        assert!(adaptive_preview_work(&graph).is_ok());
        for format in formats {dump("lattice",format,fragment_source_for_export(&graph,"",format).unwrap());}
        let volume=graph.add("screenshaver.volumetrics.adaptive_chromatic_proximity_ray_integrator_3d",[0.0;2]).unwrap();
        assert_eq!(NodeControlIndicators::for_module(graph.node(volume).unwrap().definition()),NodeControlIndicators{colors:true,speed:true,rotation:false});
        graph.connect(volume,0,out,0).unwrap();
        assert!(fragment_source(&graph).is_err());
        graph.connect(lattice,0,volume,0).unwrap();
        graph.connect(lattice,6,volume,1).unwrap();
        let live=fragment_source(&graph).unwrap();
        assert!(live.contains(&format!("maker_callable_{lattice}_0(p)")));
        assert!(live.contains(&format!("maker_callable_{lattice}_6(p)")));
        assert!(!live.contains("MAKER_ACP_"));
        assert!(!live.contains(&format!("float v{lattice}_p0=")));
        let (_,samples,color)=adaptive_proximity_work_profile(&graph,graph.node(volume).unwrap()).unwrap();
        let (_,details)=safety_work(&graph).unwrap();
        assert!(details.iter().any(|(id,count,_)|*id==lattice&&*count>=samples+color));
        assert!(adaptive_preview_work(&graph).is_ok());
        for format in formats {dump("adaptive",format,fragment_source_for_export(&graph,"",format).unwrap());}
        graph.node_mut(volume).unwrap().parameters.insert("mode".into(),serde_json::json!(1));
        dump("opacity",ExportFormat::Native,fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap());
        let second=graph.add("screenshaver.volumetrics.adaptive_chromatic_proximity_ray_integrator_3d",[0.0;2]).unwrap();
        let sphere=graph.add("screenshaver.geometry.sdf_sphere",[0.0;2]).unwrap();
        graph.connect(sphere,0,second,0).unwrap();
        let blend=graph.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        graph.connect(volume,0,blend,0).unwrap();graph.connect(second,0,blend,1).unwrap();
        graph.connect(volume,3,blend,2).unwrap();graph.connect(blend,0,out,0).unwrap();
        let src=fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap();
        assert!(src.contains(&format!("maker_acp_{volume}_integrate")));
        assert!(src.contains(&format!("maker_acp_{second}_integrate")));
        assert!(src.contains(&format!("maker_proximity_shared_{volume}")));
        dump("two_integrators",ExportFormat::Native,src);
    }


    #[test]
    fn geodesic_surface_wave_registered_callable_and_exportable() {
        use crate::maker_compiler::{fragment_source_for_export,ExportFormat,fragment_source};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let wave=graph.add("screenshaver.dynamics.geodesic_surface_wave_field_3d",[0.0;2]).unwrap();
        let node=graph.node(wave).unwrap();let m=node.definition();
        assert_eq!(node.callable_spec(),Some((0,"field3d")));
        assert_eq!(m.outputs.len(),8);
        assert_eq!(NodeControlIndicators::for_module(m),NodeControlIndicators{colors:true,speed:true,rotation:true});
        for axis in ["x","y","z"] {
            let key=format!("rpm_{axis}");
            let p=m.parameters.iter().find(|p|p.id==key).unwrap();
            assert_eq!(p.min,-120.0);assert_eq!(p.max,120.0);
        }
        assert_eq!(m.parameters.iter().filter(|p|p.ty=="color3").count(),4);
        let dump=|label:&str,format:ExportFormat,source:String|{
            if let Some(path)=std::env::var_os("MAKER_GEODESIC_GLSL_TEST_DIR"){
                let suffix=match format{ExportFormat::Native=>"native",ExportFormat::Shadertoy=>"shadertoy",ExportFormat::Sandbox=>"sandbox",ExportFormat::Isf=>"isf"};
                std::fs::write(std::path::Path::new(&path).join(format!("{label}_{suffix}.glsl")),source).unwrap();
            }
        };
        graph.connect(wave,1,out,0).unwrap();
        candidate_admission(&graph).unwrap();
        assert!(adaptive_preview_work(&graph).is_ok());
        let live=fragment_source(&graph).unwrap();
        assert!(live.contains("maker_gsw_render("));
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf] {
            dump("direct",format,fragment_source_for_export(&graph,"",format).unwrap());
        }
        for mode in [1,2] {
            graph.node_mut(wave).unwrap().parameters.insert("mode".into(),serde_json::json!(mode));
            dump(&format!("mode{mode}"),ExportFormat::Native,fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap());
        }
        graph.node_mut(wave).unwrap().parameters.insert("mode".into(),serde_json::json!(0));
        let march=graph.add("screenshaver.fields.sdf_raymarch",[0.0;2]).unwrap();
        let camera=graph.add("screenshaver.camera.orthographic_camera_ray_generator",[0.0;2]).unwrap();
        graph.node_mut(camera).unwrap().parameters.insert("vertical_size".into(),serde_json::json!(2.65));
        graph.node_mut(camera).unwrap().parameters.insert("aspect".into(),serde_json::json!(1.0));
        graph.node_mut(march).unwrap().parameters.insert("camera_source".into(),serde_json::json!(1));
        graph.node_mut(march).unwrap().parameters.insert("epsilon".into(),serde_json::json!(0.001));
        graph.connect(camera,0,march,2).unwrap();graph.connect(camera,1,march,3).unwrap();
        graph.connect(wave,0,march,0).unwrap();graph.connect(march,0,out,0).unwrap();
        let src=fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap();
        assert!(src.contains(&format!("maker_callable_{wave}_0(sample_position)")));
        assert!(src.contains("maker_gsw_distance(maker_position,"));
        assert!(safety_work(&graph).is_ok());
        dump("callable",ExportFormat::Native,src);
        // Sample color on the hit positions of a separate (identical) wave
        // node; this is acyclic and can be used for custom materials.
        let surface=graph.add("screenshaver.dynamics.geodesic_surface_wave_field_3d",[0.0;2]).unwrap();
        graph.connect(march,5,surface,0).unwrap();
        let blend=graph.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        graph.connect(march,0,blend,0).unwrap();graph.connect(surface,2,blend,1).unwrap();
        graph.connect(march,7,blend,2).unwrap();graph.connect(blend,0,out,0).unwrap();
        let src=fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap();
        assert!(src.contains("maker_gsw_surface_color(maker_gsw_sample("));
        dump("surface",ExportFormat::Native,src);
    }

    #[test]
    fn spectral_enclosure_and_streamfunction_fluid_registered_and_exportable() {
        use crate::maker_compiler::{fragment_source_for_export,export_file,ExportFormat};
        let _=crate::maker_library::initialize();
        for (module, expected, indicators) in [
            ("screenshaver.optics.spectral_thin_film_interference_response", "maker_stfi_eval", NodeControlIndicators{colors:false,speed:false,rotation:false}),
            ("screenshaver.lighting.procedural_enclosure_environment_3d", "maker_pec_eval", NodeControlIndicators{colors:true,speed:true,rotation:true}),
            ("screenshaver.fields.vorticity_streamfunction_fluid_simulation_field_2d", "maker_vsf_sample", NodeControlIndicators{colors:true,speed:true,rotation:false}),
        ] {
            let mut graph=Graph::blank();let out=graph.nodes[0].id;
            let id=graph.add(module,[0.0;2]).unwrap();
            assert_eq!(NodeControlIndicators::for_module(graph.node(id).unwrap().definition()),indicators);
            graph.connect(id,0,out,0).unwrap();
            let native=fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap();
            assert!(native.contains(expected));
            let dump=|suffix:&str,data:&[u8]|{
                if let Some(path)=std::env::var_os("MAKER_GK_GLSL_TEST_DIR"){
                    let file=std::path::Path::new(&path).join(format!("{}_{}",module.rsplit('.').next().unwrap(),suffix));
                    std::fs::write(file,data).unwrap();
                }
            };
            dump("native.glsl",native.as_bytes());
            if crate::maker_compiler::is_feedback_module(module) {
                graph.node_mut(id).unwrap().parameters.insert("grid".into(),serde_json::json!(96));
                let source=fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap();
                let manifest_line=source.lines().last().unwrap();
                let start=manifest_line.find('{').unwrap();
                let manifest:serde_json::Value=serde_json::from_str(&manifest_line[start..]).unwrap();
                assert_eq!(manifest["buffers"].as_array().unwrap().len(),2);
                for i in 0..2 {
                    assert_eq!(manifest["buffers"][i]["size"],serde_json::json!([96,96]));
                }
                assert_eq!(manifest["buffers"][0]["channels"][0],serde_json::json!({"buffer":1,"previous":true}));
                assert_eq!(manifest["buffers"][1]["channels"][0],serde_json::json!({"buffer":0,"previous":false}));
                assert_eq!(manifest["image"][0]["buffer"],1);
                assert!(manifest["buffers"][0]["source"].as_str().unwrap().contains("vsfLinearVelocity"));
                assert!(manifest["buffers"][1]["source"].as_str().unwrap().contains("vsfJacobi"));
                let archive=export_file(&graph,"",ExportFormat::Shadertoy).unwrap();
                assert!(archive.starts_with(b"PK"));
                dump("shadertoy.zip",&archive);
                assert!(fragment_source_for_export(&graph,"",ExportFormat::Sandbox).is_err());
                assert!(fragment_source_for_export(&graph,"",ExportFormat::Isf).is_err());
                let film=graph.add("screenshaver.optics.spectral_thin_film_interference_response",[0.0;2]).unwrap();
                graph.connect(id,1,film,2).unwrap();
                graph.connect(film,0,out,0).unwrap();
                let combined=fragment_source_for_export(&graph,"",ExportFormat::Native).unwrap();
                assert!(combined.contains("maker_vsf_sample"));
                assert!(combined.contains("maker_stfi_eval"));
                assert!(combined.contains("Screenshaver-Multipass-v1"));
                dump("combined.glsl",combined.as_bytes());
            } else {
                for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf] {
                    let source=fragment_source_for_export(&graph,"",format).unwrap();
                    assert!(source.contains(expected));
                    let suffix=match format{ExportFormat::Shadertoy=>"shadertoy.glsl",ExportFormat::Sandbox=>"sandbox.glsl",ExportFormat::Isf=>"isf.glsl",ExportFormat::Native=>"native.glsl"};
                    dump(suffix,source.as_bytes());
                }
            }
        }
    }

    #[test]
    fn shader_deconstruction_batch2_feedback_and_pigment_backwards_compatible() {
        use crate::maker_compiler::{fragment_source_for_export,export_file,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let radv=graph.add("screenshaver.fields.nonlinear_reaction_advection_feedback_field_2d",[0.0;2]).unwrap();
        assert_eq!(NodeControlIndicators::for_module(graph.node(radv).unwrap().definition()),NodeControlIndicators{colors:true,speed:true,rotation:true});
        graph.connect(radv,1,out,0).unwrap();
        assert!(crate::maker_compiler::is_feedback_module(&graph.node(radv).unwrap().module_id));
        let dump=|graph:&Graph,name:&str|{
            let native=fragment_source_for_export(graph,"",ExportFormat::Native).unwrap();
            let (img,manifest)=native.split_once("// Screenshaver-Multipass-v1: ").unwrap();
            let manifest:serde_json::Value=serde_json::from_str(manifest).unwrap();
            let isf=fragment_source_for_export(graph,"",ExportFormat::Isf).unwrap();
            let archive=export_file(graph,"",ExportFormat::Shadertoy).unwrap();
            assert!(fragment_source_for_export(graph,"",ExportFormat::Sandbox).is_err());
            if let Some(dir)=std::env::var_os("MAKER_BATCH2_GLSL_TEST_DIR") {
                let dir=std::path::Path::new(&dir);
                std::fs::write(dir.join(format!("{name}_image.glsl")),img).unwrap();
                std::fs::write(dir.join(format!("{name}_manifest.json")),manifest.to_string()).unwrap();
                std::fs::write(dir.join(format!("{name}_isf.glsl")),isf).unwrap();
                std::fs::write(dir.join(format!("{name}_shadertoy.zip")),archive).unwrap();
            }
            manifest
        };
        let manifest=dump(&graph,"radv");
        assert_eq!(manifest["buffers"][0]["size"],serde_json::json!([256,256]));
        assert_eq!(manifest["buffers"][0]["channels"][0]["previous"],true);
        assert_eq!(manifest["image"][0]["buffer"],0);
        assert!(manifest["buffers"][0]["source"].as_str().unwrap().contains("radvStep"));
        assert!(adaptive_preview_work(&graph).is_ok());
        let trail=graph.add("screenshaver.compositing.persistent_trail_accumulation_2d",[0.0;2]).unwrap();
        graph.connect(radv,1,trail,0).unwrap();graph.connect(trail,0,out,0).unwrap();
        assert!(fragment_source_for_export(&graph,"",ExportFormat::Native).is_err());
        graph.disconnect_input(trail,0);
        // Missing new parameter keys reproduce the exact legacy mode defaults.
        let node=graph.node_mut(trail).unwrap();
        node.parameters.retain(|k,_|k=="retention"||k=="black_level");
        let manifest=dump(&graph,"trail_legacy");
        let source=manifest["buffers"][1]["source"].as_str().unwrap();
        assert!(source.contains("TRAIL_MODE=0"));
        assert!(source.contains("TRAIL_RETENTION=9.65e-1"));
        assert_eq!(manifest["buffers"][1]["channels"][1]["previous"],true);
        assert_eq!(manifest["image"][0]["buffer"],1);
        for mode in 1..=3{
            graph.node_mut(trail).unwrap().parameters.insert("mode".into(),serde_json::json!(mode));
            let manifest=dump(&graph,&format!("trail_mode{mode}"));
            assert!(manifest["buffers"][1]["source"].as_str().unwrap().contains(&format!("TRAIL_MODE={mode},")));
        }
        assert!(adaptive_preview_work(&graph).is_ok());
    }

    #[test]
    fn spatial_fields_batch1_registration_callable_render_and_exports() {
        let _=crate::maker_library::initialize();
        use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
        let stack_id="screenshaver.geometry.beveled_polygon_stack_field_3d";
        let ifs_id="screenshaver.fractals.kaleidoscopic_ifs_transformation_3d";
        let section_id="screenshaver.fields.animated_spatial_field_section_contour_sampler_2d";
        let lib=crate::maker_library::get();
        for (id,colors) in [(stack_id,true),(ifs_id,false),(section_id,true)] {
            let module=lib.module(id).unwrap();
            assert_eq!(NodeControlIndicators::for_module(module),NodeControlIndicators{colors,speed:true,rotation:true});
            assert!(safety_profile(id).is_some());
            assert!(!lib.errors.iter().any(|e|e.contains(id)));
        }
        let dump=|graph:&Graph,name:&str|{
            for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf] {
                let source=fragment_source_for_export(graph,"",format).unwrap();
                assert!(!source.contains("MAKER_SECTION_FIELD"));
                if let Some(dir)=std::env::var_os("MAKER_BATCH1_GLSL_TEST_DIR") {
                    let suffix=match format{ExportFormat::Native=>"native",ExportFormat::Shadertoy=>"shadertoy",ExportFormat::Sandbox=>"sandbox",ExportFormat::Isf=>"isf"};
                    std::fs::write(std::path::Path::new(&dir).join(format!("{name}_{suffix}.glsl")),source).unwrap();
                }
            }
        };
        let mut graph=Graph::blank();let output=graph.nodes[0].id;
        let stack=graph.add(stack_id,[0.0;2]).unwrap();
        let ray=graph.add("screenshaver.fields.sdf_raymarch",[0.0;2]).unwrap();
        graph.connect(stack,0,ray,0).unwrap();graph.connect(ray,0,output,0).unwrap();
        let camera=graph.add("screenshaver.camera.orthographic_camera_ray_generator",[0.0;2]).unwrap();
        graph.node_mut(camera).unwrap().parameters.insert("vertical_size".into(),serde_json::json!(2.2));
        graph.node_mut(ray).unwrap().parameters.insert("camera_source".into(),serde_json::json!(1));
        graph.connect(camera,0,ray,2).unwrap();graph.connect(camera,1,ray,3).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains("maker_bps_eval(maker_position,vec3(0.0),"));
        assert!(source.contains(&format!("maker_callable_{stack}_0(")));
        assert!(safety_work(&graph).unwrap().0>0);dump(&graph,"stack");
        graph.connect(stack,1,ray,0).unwrap(); // The seam must be independently sampled.
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{stack}_1(")));
        dump(&graph,"seams");

        let mut graph=Graph::blank();let output=graph.nodes[0].id;
        let fold=graph.add(ifs_id,[0.0;2]).unwrap();
        let primitive=graph.add("screenshaver.geometry.sdf_box",[0.0;2]).unwrap();
        let scale=graph.add("screenshaver.compositing.scalar_field_compositor",[0.0;2]).unwrap();
        let ray=graph.add("screenshaver.fields.sdf_raymarch",[0.0;2]).unwrap();
        graph.node_mut(scale).unwrap().parameters.insert("mode".into(),serde_json::json!(1));
        graph.node_mut(fold).unwrap().parameters.insert("iterations".into(),serde_json::json!(4));
        graph.connect(fold,0,primitive,0).unwrap();
        graph.connect(primitive,0,scale,0).unwrap();graph.connect(fold,3,scale,1).unwrap();
        graph.connect(scale,0,ray,0).unwrap();graph.connect(ray,0,output,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains("maker_kifs_eval(maker_position,"));
        assert!(source.contains(&format!("maker_callable_{fold}_0(")));
        assert!(source.contains(&format!("maker_callable_{fold}_3(")));
        dump(&graph,"ifs");

        let mut graph=Graph::blank();let output=graph.nodes[0].id;
        let fractal=graph.add("screenshaver.fields.spherical_power_fractal_field_3d",[0.0;2]).unwrap();
        let section=graph.add(section_id,[0.0;2]).unwrap();
        graph.connect(section,1,output,0).unwrap();
        assert!(fragment_source(&graph).is_err()); // Source Field is required.
        graph.connect(fractal,0,section,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{fractal}_0(p)")));
        assert!(source.contains(&format!("maker_section_{section}_eval(")));
        assert!(!source.contains(&format!("float v{fractal}_p0=")));
        assert!(source.contains("maker_position,vec3(0.0),"),"fractal center must stay fixed");
        let (_,detail)=safety_work(&graph).unwrap();
        assert!(detail.iter().any(|(id,count,_)|*id==fractal && *count>=9));
        dump(&graph,"section");
        graph.node_mut(section).unwrap().parameters.insert("quality".into(),serde_json::json!(0));
        let (_,detail)=safety_work(&graph).unwrap();
        assert!(detail.iter().any(|(id,count,_)|*id==fractal && *count>=5 && *count<9));
        // Also verify an arbitrary non-first scalar output and an independent second sampler.
        let section2=graph.add(section_id,[0.0;2]).unwrap();
        graph.connect(fractal,1,section2,0).unwrap();
        graph.connect(section2,1,output,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{fractal}_1(p)")));
        // Use a second section downstream of the first to exercise callable-on-callable sampling.
        graph.connect(section,0,section2,0).unwrap();
        graph.connect(section2,1,output,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_section_{section}_eval(")));
        assert!(source.contains(&format!("maker_section_{section2}_eval(")));
        dump(&graph,"section_nested");
    }

    #[test]
    fn edit_history_handles_moves_replacements_and_rejected_drops() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let module = "screenshaver.color.angular_wave_background";
        let source = graph.add(module, [0.0; 2]).unwrap();
        let replacement = graph.add(module, [0.0; 2]).unwrap();
        let former_target = graph.add(module, [0.0; 2]).unwrap();
        let target = graph.nodes.iter().find(|n| n.definition().terminal).unwrap().id;
        let mut history = EditHistory::default();
        let first = Connection { from: source, from_port: 0, to: former_target, to_port: 0 };
        let occupied = Connection { from: replacement, from_port: 0, to: target, to_port: 0 };
        assert!(commit_wire(&mut graph, &mut history, None, first).unwrap());
        assert!(commit_wire(&mut graph, &mut history, None, occupied).unwrap());

        let snapshot = WireSnapshot::capture(&graph);
        let invalid = Connection { to: source, ..first };
        assert!(commit_wire(&mut graph, &mut history, Some(first), invalid).is_err());
        assert!(snapshot.matches(&graph));
        assert!(!commit_wire(&mut graph, &mut history, Some(first), first).unwrap());
        assert_eq!(history.undo.len(), 2);

        let moved = Connection { to: target, ..first };
        assert!(commit_wire(&mut graph, &mut history, Some(first), moved).unwrap());
        assert_eq!(graph.connections, vec![moved]);
        graph.node_mut(source).unwrap().pos = [42.0, 18.0];
        assert!(history.step(false, |_, state| { if let EditState::Wires(wires) = state { wires.exchange(&mut graph); } }).is_some());
        assert_eq!(graph.connections, vec![first, occupied]);
        assert_eq!(graph.node(source).unwrap().pos, [42.0, 18.0]);
        assert!(history.step(true, |_, state| { if let EditState::Wires(wires) = state { wires.exchange(&mut graph); } }).is_some());
        assert_eq!(graph.connections, vec![moved]);

        assert!(history.step(false, |_, state| { if let EditState::Wires(wires) = state { wires.exchange(&mut graph); } }).is_some());
        let rewired = Connection { from: replacement, ..first };
        assert!(commit_wire(&mut graph, &mut history, Some(first), rewired).unwrap());
        assert_eq!(graph.input_connection(former_target, 0), Some(rewired));
        assert!(history.redo.is_empty());
        let before = WireSnapshot::capture(&graph);
        graph.disconnect_input(former_target, 0);
        assert!(history.record_wires(before, &graph));
        assert!(history.step(false, |_, state| { if let EditState::Wires(wires) = state { wires.exchange(&mut graph); } }).is_some());
        assert_eq!(graph.input_connection(former_target, 0), Some(rewired));
    }

    #[test]
    fn edit_history_steps_through_mixed_actions_in_order() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let module = "screenshaver.color.angular_wave_background";
        let source = graph.add(module, [0.0; 2]).unwrap();
        let orphan = graph.add(module, [0.0; 2]).unwrap();
        let target = graph.nodes.iter().find(|node| node.definition().terminal).unwrap().id;
        let wire = Connection { from: source, from_port: 0, to: target, to_port: 0 };
        let mut history = EditHistory::default();
        assert!(commit_wire(&mut graph, &mut history, None, wire).unwrap());
        let before_remove = graph.clone();
        assert_eq!(graph.remove_orphans(), vec![orphan]);
        history.push(EditAction::RemoveOrphans, EditState::Graph { previous: before_remove, orphan_pending: false });
        let mut pan = egui::vec2(100.0, 80.0);
        history.push(EditAction::Center, EditState::Pan(egui::Vec2::ZERO));

        let mut step = |redo| history.step(redo, |action, state| match state {
            EditState::Wires(wires) => wires.exchange(&mut graph),
            EditState::Graph { previous, .. } => exchange_graph_edit(&mut graph, previous, action),
            EditState::Pan(previous) => std::mem::swap(previous, &mut pan),
            EditState::Layout { .. } | EditState::Parameter { .. } | EditState::ColorPalette { .. } | EditState::Alias { .. } | EditState::Zoom(_) | EditState::ShaderOptimization { .. } => unreachable!(),
        });
        assert_eq!(step(false), Some(EditAction::Center));
        assert_eq!(step(false), Some(EditAction::RemoveOrphans));
        assert_eq!(step(false), Some(EditAction::Wire));
        assert_eq!(step(false), None);
        assert_eq!(step(true), Some(EditAction::Wire));
        assert_eq!(step(true), Some(EditAction::RemoveOrphans));
        assert_eq!(step(true), Some(EditAction::Center));
        assert_eq!(step(true), None);
        assert_eq!(pan, egui::vec2(100.0, 80.0));
        assert!(graph.node(orphan).is_none());
        assert_eq!(graph.connections, vec![wire]);
    }

    #[test]
    fn wheel_zoom_groups_steps_and_restores_view() {
        let mut history = EditHistory::default();
        let initial = ZoomView { scale: 1.0, pan: egui::vec2(20.0, -30.0), min: [-100.0; 2], max: [200.0; 2] };
        let middle = ZoomView { scale: 1.2, pan: egui::vec2(12.0, -54.0), ..initial };
        let final_view = ZoomView { scale: 1.44, pan: egui::vec2(4.0, -72.0), max: [300.0; 2], ..initial };
        let now = Instant::now();
        history.record_zoom(EditAction::Zoom, initial, Some(now));
        history.record_zoom(EditAction::Zoom, middle, Some(now + std::time::Duration::from_millis(100)));
        assert_eq!(history.undo.len(), 1);
        let ZoomView { mut scale, mut pan, mut min, mut max } = final_view;
        assert_eq!(history.step(false, |_, state| {
            if let EditState::Zoom(view) = state { view.exchange(&mut scale, &mut pan, &mut min, &mut max); }
        }), Some(EditAction::Zoom));
        assert_eq!(ZoomView { scale, pan, min, max }, initial);
        assert_eq!(history.step(true, |_, state| {
            if let EditState::Zoom(view) = state { view.exchange(&mut scale, &mut pan, &mut min, &mut max); }
        }), Some(EditAction::Zoom));
        assert_eq!(ZoomView { scale, pan, min, max }, final_view);
        history.record_zoom(EditAction::ZoomFit, final_view, None);
        assert_eq!(history.undo.last().unwrap().0, EditAction::ZoomFit);
    }

    #[test]
    fn spatial_spirographic_gear_curve_registered_rpm_and_exports() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let spiro=graph.add("screenshaver.geometry.spirographic_gear_curve_field_3d",[0.0;2]).unwrap();
        let node=graph.node(spiro).unwrap();
        let module=node.definition();
        assert_eq!(module.outputs.len(),8);
        assert_eq!(module.outputs[0].id,"distance");
        assert_eq!(module.outputs[1].id,"color");
        assert_eq!(node.callable_spec(),Some((0,"field3d")));
        assert_eq!(module.parameters.iter().filter(|p|p.ty=="color3").count(),4);
        assert!(module_has_selectable_colors(module));
        for axis in ["x","y","z"] {
            let key=format!("rpm_{axis}");
            let p=module.parameters.iter().find(|p|p.id==key).unwrap();
            assert_eq!(p.min,-120.0);
            assert_eq!(p.max,120.0);
            assert!(p.name.contains("RPM"));
        }
        graph.connect(spiro,1,output,0).unwrap();
        let default_work=spirographic_3d_work_profile(&graph,graph.node(spiro).unwrap()).unwrap().0;
        assert_eq!(default_work,5376);
        candidate_admission(&graph).unwrap();
        let (work,limit)=adaptive_preview_work(&graph).unwrap();
        assert!(work*1280*720<=limit);
        for format in [crate::maker_compiler::ExportFormat::Native,crate::maker_compiler::ExportFormat::Shadertoy,
            crate::maker_compiler::ExportFormat::Sandbox,crate::maker_compiler::ExportFormat::Isf] {
            let source=crate::maker_compiler::fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains(&format!("v{spiro}_p1=maker_sg3_render(")));
        }
        // Shared field results, when consumed in the same evaluation context.
        let blend=graph.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        graph.connect(spiro,2,blend,0).unwrap();
        graph.connect(spiro,0,blend,2).unwrap();
        graph.connect(blend,0,output,0).unwrap();
        let source=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("MakerSG3Field maker_shared_{spiro}=maker_sg3_field(")));
        let march=graph.add("screenshaver.fields.sdf_raymarch",[0.0;2]).unwrap();
        graph.connect(spiro,0,march,0).unwrap();
        graph.connect(march,0,output,0).unwrap();
        let source=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{spiro}_0(sample_position)")));
        assert!(source.contains("maker_sg3_field(maker_position,vec3(0.0),"));
        // The built-in raymarch repeatedly samples the field, not the direct
        // preview. Retain the existing admission limit for expensive graphs.
        assert!(safety_work(&graph).is_ok());
        graph.connect(spiro,1,output,0).unwrap();
        let node=graph.node_mut(spiro).unwrap();
        node.parameters.insert("fixed_teeth".into(),serde_json::json!(127));
        node.parameters.insert("rolling_teeth".into(),serde_json::json!(35));
        node.parameters.insert("pen_count".into(),serde_json::json!(4));
        node.parameters.insert("segments".into(),serde_json::json!(128));
        node.parameters.insert("trace_mode".into(),serde_json::json!(2));
        assert!(spirographic_3d_work_profile(&graph,graph.node(spiro).unwrap()).unwrap().0>default_work);
    }

    #[test]
    fn spirographic_gear_curve_registered_exports_and_respects_budget() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let output = graph.nodes[0].id;
        let spiro = graph.add("screenshaver.geometry.spirographic_gear_curve_field_2d", [0.0;2]).unwrap();
        let node = graph.node(spiro).unwrap();
        let module = node.definition();
        assert_eq!(module.outputs.iter().map(|p| (p.id.as_str(),p.ty.as_str())).collect::<Vec<_>>(),
            vec![("color","vec3"),("mask","float"),("distance","float"),("progress","float")]);
        assert_eq!(module.parameters.iter().filter(|p| p.ty=="color3").count(),4);
        assert!(module_has_selectable_colors(module));
        let default_work = node_safety_profile(node).unwrap().0;
        graph.connect(spiro,0,output,0).unwrap();
        candidate_admission(&graph).unwrap();
        let (work,limit)=adaptive_preview_work(&graph).unwrap();
        assert!(work*1280*720<=limit);
        for format in [crate::maker_compiler::ExportFormat::Native,crate::maker_compiler::ExportFormat::Shadertoy,
            crate::maker_compiler::ExportFormat::Sandbox,crate::maker_compiler::ExportFormat::Isf] {
            let source=crate::maker_compiler::fragment_source_for_export(&graph,"",format).unwrap();
            assert!(source.contains("maker_spiro_eval"));
        }
        graph.node_mut(spiro).unwrap().parameters.insert("pen_count".into(),serde_json::json!(4));
        graph.node_mut(spiro).unwrap().parameters.insert("samples".into(),serde_json::json!(192));
        graph.node_mut(spiro).unwrap().parameters.insert("trace_mode".into(),serde_json::json!(2));
        assert!(node_safety_profile(graph.node(spiro).unwrap()).unwrap().0>default_work);
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        for port in 1..4 {
            graph.connect(spiro,port,palette,0).unwrap();
            graph.connect(palette,0,output,0).unwrap();
            assert!(crate::maker_compiler::fragment_source(&graph).unwrap().contains("maker_spiro_eval"));
        }
    }

    #[test]
    fn node_color_indicator_detects_single_and_multiple_selectable_colors() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        for (id, expected_count) in [
            ("screenshaver.fields.neon_filament_extractor", 0),
            ("screenshaver.optics.sdf_optical_thickness_sampler_3d", 1),
            ("screenshaver.color.cosine_palette", 5),
        ] {
            let node = graph.add(id, [0.0; 2]).unwrap();
            let module = graph.node(node).unwrap().definition();
            assert_eq!(module.parameters.iter().filter(|p| p.ty == "color3").count(), expected_count, "{id}");
            assert_eq!(module_has_selectable_colors(module), expected_count > 0, "{id}");
        }
    }

    #[test]
    fn node_color_indicator_horizontal_bands_survive_narrow_width() {
        let expected = [
            (255, 42, 42), (255, 139, 0), (255, 234, 0), (36, 218, 60),
            (0, 215, 255), (45, 98, 255), (177, 55, 255),
        ];
        for width in [0.5, 1.0, 3.0, 10.0] {
            let rect = egui::Rect::from_min_size(egui::pos2(20.0, 30.0), egui::vec2(width, 15.0));
            let mesh = node_color_indicator_mesh(rect);
            assert_eq!(mesh.vertices.len(), 14);
            assert_eq!(mesh.indices.len(), 36);
            assert_eq!(mesh.calc_bounds(), rect);
            for (i, &(r, g, b)) in expected.iter().enumerate() {
                let y = rect.top() + rect.height() * i as f32 / 6.0;
                let left = &mesh.vertices[2 * i];
                let right = &mesh.vertices[2 * i + 1];
                assert_eq!(left.pos, egui::pos2(rect.left(), y));
                assert_eq!(right.pos, egui::pos2(rect.right(), y));
                let color = egui::Color32::from_rgb(r, g, b);
                assert_eq!(left.color, color);
                assert_eq!(right.color, color);
            }
        }
    }

    #[test]
    fn node_color_indicator_geometry_and_hover_only_interaction() {
        fn find_mesh(shape: &egui::Shape) -> Option<&egui::Mesh> {
            match shape {
                egui::Shape::Mesh(mesh) if mesh.vertices.len() == 14 && mesh.indices.len() == 36 => Some(mesh),
                egui::Shape::Vec(shapes) => shapes.iter().find_map(find_mesh),
                _ => None,
            }
        }
        fn has_text(shape: &egui::Shape, label: &str) -> bool {
            match shape {
                egui::Shape::Text(text) => text.galley.job.text == label,
                egui::Shape::Vec(shapes) => shapes.iter().any(|shape| has_text(shape, label)),
                _ => false,
            }
        }
        fn render(ctx: &egui::Context, colored: bool, zoom: f32, events: Vec<egui::Event>) -> (egui::FullOutput, egui::Rect, f32, bool, f32) {
            let mut button = egui::Rect::NOTHING;
            let mut next_y = 0.0;
            let mut clicked = false;
            let mut right = 0.0;
            let out = ctx.run(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0))),
                events, ..Default::default()
            }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut style = (**ui.style()).clone();
                    for font in style.text_styles.values_mut() { font.size *= zoom; }
                    style.spacing.item_spacing *= zoom;
                    style.spacing.button_padding *= zoom;
                    ui.set_style(style);
                    egui::Frame::window(ui.style()).show(ui, |ui| {
                        let width = 170.0 * zoom;
                        ui.set_min_width(width);
                        ui.set_max_width(width);
                        let (header, _) = ui.allocate_exact_size(egui::vec2(width, 27.0 * zoom), egui::Sense::click_and_drag());
                        right = header.right();
                        let (response, button_clicked) = node_parameters_button(ui, NodeControlIndicators { colors: colored, ..Default::default() }, right);
                        button = response.rect;
                        clicked = button_clicked;
                        let (row, _) = ui.allocate_exact_size(egui::vec2(width, 25.0 * zoom), egui::Sense::hover());
                        next_y = row.top();
                    });
                });
            });
            (out, button, next_y, clicked, right)
        }
        let tooltip_label = maker_text("maker.ui.color_controls_indicator", "This module has user-selectable colors.");
        for zoom in [0.4, 0.7, 1.0, 1.3, 2.0] {
            let ctx = egui::Context::default();
            let (output, button, next_y, _, right) = render(&ctx, true, zoom, vec![]);
            let mesh = output.shapes.iter().find_map(|s| find_mesh(&s.shape)).expect("Missing rainbow indicator");
            let rect = mesh.calc_bounds();
            assert!((rect.height() - button.height()).abs() < 0.01);
            assert!((rect.top() - button.top()).abs() < 0.01);
            assert!(rect.width() > 0.0 && rect.width() <= rect.height() + 0.01);
            assert!(rect.left() > button.right() && rect.right() <= right + 0.01);
            let (plain, _, plain_next_y, _, _) = render(&egui::Context::default(), false, zoom, vec![]);
            assert!((plain_next_y - next_y).abs() < 0.01);
            assert!(plain.shapes.iter().all(|s| find_mesh(&s.shape).is_none()));
            let pos = rect.center();
            let _ = render(&ctx, true, zoom, vec![egui::Event::PointerMoved(pos)]);
            let mut tooltip = false;
            for _ in 0..60 {
                let (out, _, _, _, _) = render(&ctx, true, zoom, vec![]);
                if out.shapes.iter().any(|s| has_text(&s.shape, &tooltip_label)) {
                    tooltip = true; break;
                }
            }
            assert!(tooltip, "Missing indicator tooltip at zoom {zoom}");
            let event = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
            assert!(!render(&ctx, true, zoom, vec![event(true)]).3);
            assert!(!render(&ctx, true, zoom, vec![event(false)]).3);
            let pos = button.center();
            let _ = render(&ctx, true, zoom, vec![egui::Event::PointerMoved(pos)]);
            let event = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
            let _ = render(&ctx, true, zoom, vec![event(true)]);
            assert!(render(&ctx, true, zoom, vec![event(false)]).3);
        }
    }

    #[test]
    fn node_motion_indicator_catalog_classification() {
        let _ = crate::maker_library::initialize();
        let library = crate::maker_library::get();
        let check = |name: &str, color: bool, speed: bool, rotation: bool| {
            let module = library.modules.values().find(|m| m.name == name).expect(name);
            let found = NodeControlIndicators::for_module(module);
            assert_eq!(found, NodeControlIndicators { colors: color, speed, rotation }, "{name}");
        };
        check("Cosine Palette", true, true, false);
        check("Modular Cardioid Web", true, true, true);
        check("Generalized Prism, Antiprism & Retroprism Field 3D", true, true, true);
        check("Vortex Smoke Ring Density Field 3D", true, true, true);
        check("Supernova Remnant & Pulsar Field 3D", false, true, true);
        check("3-Axis Rotation", false, true, true);
        check("Camera Roll and Orientation Transformation", false, false, true);
        check("Ping-Pong Oscillator", false, true, false);
        check("Three-Point Surface Normal 3D", false, false, false);
        check("Dini Surface Mapping 3D", true, true, true);
        check("Projective Surface Mapping 3D", true, true, true);
        check("Moiré Grating Accumulation 2D", true, false, false);
        check("Animated Layered Particle Field", false, true, false);
        // An explicit, global rotation input port does not qualify as a parameter.
        check("4D Polytope Cross-Section", false, false, false);
        for module in library.modules.values() {
            let indicators = NodeControlIndicators::for_module(module);
            assert_eq!(indicators.colors, module_has_selectable_colors(module));
            if module.parameters.is_empty() {
                assert_eq!(indicators, NodeControlIndicators::default(), "{}", module.id);
            }
        }
    }

    #[test]
    fn node_motion_indicator_white_transparent_arrows() {
        let ctx = egui::Context::default();
        let rect = egui::Rect::from_min_size(egui::pos2(40.0, 40.0), egui::vec2(12.0, 15.0));
        for kind in [NodeControlIndicator::Speed, NodeControlIndicator::Rotation] {
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    paint_node_motion_indicator(&ui.painter().with_clip_rect(rect), kind, rect);
                });
            });
            let shapes = output.shapes.iter().filter(|shape| shape.clip_rect == rect).map(|shape| &shape.shape).collect::<Vec<_>>();
            let mut paths = Vec::new();
            let mut filled = Vec::new();
            let mut lines = 0;
            for shape in shapes {
                match shape {
                    egui::Shape::LineSegment { points, stroke } => {
                        assert_eq!(stroke.color, egui::Color32::WHITE);
                        assert!(points.iter().all(|pos| rect.contains(*pos)));
                        assert!((points[0].x - points[1].x).abs() < 0.001);
                        assert!(points[0].y < rect.center().y && points[1].y > rect.center().y);
                        lines += 1;
                    }
                    egui::Shape::Path(path) => {
                        assert!(path.points.iter().all(|pos| rect.contains(*pos)));
                        if path.fill == egui::Color32::TRANSPARENT {
                            assert_eq!(path.stroke.color, egui::epaint::ColorMode::Solid(egui::Color32::WHITE));
                            assert!(!path.closed);
                            paths.push(path);
                        } else {
                            assert_eq!(path.fill, egui::Color32::WHITE);
                            assert!(path.closed && path.points.len() == 3 && path.stroke.is_empty());
                            filled.push(path);
                        }
                    }
                    _ => panic!("Unexpected background or glyph for {kind:?}"),
                }
            }
            if kind == NodeControlIndicator::Speed {
                assert_eq!(lines, 1);
                assert!(filled.is_empty());
                assert_eq!(paths.len(), 2);
                assert!(paths.iter().all(|p| p.points.len() == 3));
                assert!(paths[0].points[1].y < rect.center().y && paths[1].points[1].y > rect.center().y);
                assert!(paths[0].points[1].y < paths[0].points[0].y && paths[0].points[1].y < paths[0].points[2].y);
                assert!(paths[1].points[1].y > paths[1].points[0].y && paths[1].points[1].y > paths[1].points[2].y);
            } else {
                assert_eq!(lines, 0);
                assert_eq!(paths.iter().map(|p| p.points.len()).collect::<Vec<_>>(), vec![25, 25]);
                assert_eq!(filled.len(), 2);
                // Upper triangle points right, lower points left: clockwise.
                let upper = &filled[0].points;
                let lower = &filled[1].points;
                assert!(upper.iter().all(|pos| pos.y < rect.center().y));
                assert!(lower.iter().all(|pos| pos.y > rect.center().y));
                assert!(upper[1].x > upper[0].x && upper[1].x > upper[2].x);
                assert!(lower[1].x < lower[0].x && lower[1].x < lower[2].x);
            }
        }
    }

    #[test]
    fn node_motion_indicator_order_geometry_and_hover_only() {
        fn render(ctx: &egui::Context, indicators: NodeControlIndicators, zoom: f32, events: Vec<egui::Event>)
            -> (egui::FullOutput, egui::Rect, f32, bool, f32) {
            let mut button = egui::Rect::NOTHING;
            let mut next_y = 0.0;
            let mut clicked = false;
            let mut right = 0.0;
            let out = ctx.run(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 500.0))),
                events, ..Default::default()
            }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut style = (**ui.style()).clone();
                    for font in style.text_styles.values_mut() { font.size *= zoom; }
                    style.spacing.item_spacing *= zoom;
                    style.spacing.button_padding *= zoom;
                    ui.set_style(style);
                    egui::Frame::window(ui.style()).show(ui, |ui| {
                        let width = 170.0 * zoom;
                        ui.set_min_width(width);
                        ui.set_max_width(width);
                        let (header, _) = ui.allocate_exact_size(egui::vec2(width, 27.0 * zoom), egui::Sense::click_and_drag());
                        right = header.right();
                        let (response, button_clicked) = node_parameters_button(ui, indicators, right);
                        button = response.rect;
                        clicked = button_clicked;
                        let (row, _) = ui.allocate_exact_size(egui::vec2(width, 25.0 * zoom), egui::Sense::hover());
                        next_y = row.top();
                    });
                });
            });
            (out, button, next_y, clicked, right)
        }
        fn has_text(shape: &egui::Shape, label: &str) -> bool {
            match shape {
                egui::Shape::Text(text) => text.galley.job.text == label && !text.galley.elided,
                egui::Shape::Vec(shapes) => shapes.iter().any(|shape| has_text(shape, label)),
                _ => false,
            }
        }
        for zoom in [0.4, 0.7, 1.0, 1.3, 2.0] {
            let (_, _, plain_y, _, _) = render(&egui::Context::default(), NodeControlIndicators::default(), zoom, vec![]);
            for bits in 0..8 {
                let flags = NodeControlIndicators { colors: bits & 1 != 0, speed: bits & 2 != 0, rotation: bits & 4 != 0 };
                let expected = [
                    (flags.colors, NodeControlIndicator::Color),
                    (flags.speed, NodeControlIndicator::Speed),
                    (flags.rotation, NodeControlIndicator::Rotation),
                ].into_iter().filter_map(|(on, kind)| on.then_some(kind)).collect::<Vec<_>>();
                let ctx = egui::Context::default();
                let (output, button, next_y, _, right) = render(&ctx, flags, zoom, vec![]);
                let rects = node_control_indicator_rects(button, right, flags).collect::<Vec<_>>();
                let indicator_width = rects.first().map(|(_, rect)| rect.width()).unwrap_or(0.85 * button.height());
                assert!(button.width() <= 4.0 * indicator_width + 0.01,
                    "Button exceeds four indicator widths: {}, limit {}, zoom {zoom}, mask {bits}", button.width(), 4.0 * indicator_width);
                assert!(output.shapes.iter().any(|shape| has_text(&shape.shape, "⚙ ↗")), "Missing icon-only button label");
                assert_eq!(rects.iter().map(|(kind, _)| *kind).collect::<Vec<_>>(), expected);
                assert!((plain_y - next_y).abs() < 0.01, "row height: zoom {zoom}, flags {bits}, {plain_y} -> {next_y}");
                let mut previous_right = button.right();
                for (kind, rect) in &rects {
                    assert!((rect.top() - button.top()).abs() < 0.01 && (rect.height() - button.height()).abs() < 0.01);
                    assert!(rect.width() > 0.0 && rect.width() <= rect.height());
                    assert!((rect.width() - rects[0].1.width()).abs() < 0.01);
                    assert!(rect.left() > previous_right && rect.right() <= right + 0.01);
                    previous_right = rect.right();
                    // The actual painter must emit geometry on the corresponding
                    // clipped icon rectangle, not just calculate the rectangle.
                    assert!(output.shapes.iter().any(|shape| shape.clip_rect == *rect), "{kind:?} not painted");
                }
                for (kind, rect) in rects {
                    let label = match kind {
                        NodeControlIndicator::Color => maker_text("maker.ui.color_controls_indicator", "This module has user-selectable colors."),
                        NodeControlIndicator::Speed => maker_text("maker.ui.speed_controls_indicator", "This module has user-selectable speed controls"),
                        NodeControlIndicator::Rotation => maker_text("maker.ui.rotation_controls_indicator", "This module has user-selectable rotation controls"),
                    };
                    let pos = rect.center();
                    let _ = render(&ctx, flags, zoom, vec![egui::Event::PointerMoved(pos)]);
                    let mut tooltip = false;
                    for _ in 0..90 {
                        let (out, _, _, _, _) = render(&ctx, flags, zoom, vec![]);
                        if out.shapes.iter().any(|shape| has_text(&shape.shape, &label)) {
                            tooltip = true;
                            break;
                        }
                    }
                    assert!(tooltip, "Missing {kind:?} tooltip at zoom {zoom}, flags {bits}");
                    let event = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
                    assert!(!render(&ctx, flags, zoom, vec![event(true)]).3);
                    assert!(!render(&ctx, flags, zoom, vec![event(false)]).3);
                    // egui suppresses tooltips after a click until a later pointer
                    // movement (with a 100 ms grace period). Advance idle frames.
                    for _ in 0..10 { let _ = render(&ctx, flags, zoom, vec![]); }
                }
                let pos = button.center();
                let _ = render(&ctx, flags, zoom, vec![egui::Event::PointerMoved(pos)]);
                let event = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
                let _ = render(&ctx, flags, zoom, vec![event(true)]);
                assert!(render(&ctx, flags, zoom, vec![event(false)]).3);
            }
        }
    }

    #[test]
    fn color_harmony_selection_applies_immediately_once() {
        let _ = crate::maker_library::initialize();
        fn draw(ctx: &egui::Context, node: &mut crate::maker_graph::Node, history: &mut EditHistory, events: Vec<egui::Event>) -> egui::FullOutput {
            ctx.run(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(420.0, 900.0))),
                events, ..Default::default()
            }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| edit_color_harmony(ui, node, history, 0));
            })
        }
        fn position(shape: &egui::Shape, label: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(text) if text.galley.job.text == label => Some(text.pos + text.galley.rect.center().to_vec2()),
                egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| position(shape, label)),
                _ => None,
            }
        }
        fn label_pos(output: &egui::FullOutput, label: &str) -> egui::Pos2 {
            output.shapes.iter().find_map(|s| position(&s.shape, label)).unwrap_or_else(|| panic!("Missing label: {label}"))
        }
        fn click(ctx: &egui::Context, node: &mut crate::maker_graph::Node, history: &mut EditHistory, pos: egui::Pos2) -> egui::FullOutput {
            let event = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
            let _ = draw(ctx, node, history, vec![egui::Event::PointerMoved(pos)]);
            let _ = draw(ctx, node, history, vec![event(true)]);
            draw(ctx, node, history, vec![event(false)])
        }
        let mut graph = Graph::blank();
        let id = graph.add("screenshaver.color.cosine_palette", [0.0; 2]).unwrap();
        let node = graph.node_mut(id).unwrap();
        let mut history = EditHistory::default();
        let ctx = egui::Context::default();
        let original = node.parameters.clone();
        let random_label = harmony_label(Harmony::Random);
        let glasbey_label = harmony_label(Harmony::Glasbey);
        let reset_label = maker_text("maker.color_harmony.reset", "Reset");

        let frame = draw(&ctx, node, &mut history, vec![]);
        assert!(history.undo.is_empty());
        assert_eq!(node.parameters, original);
        let combo = label_pos(&frame, &random_label);
        let _ = click(&ctx, node, &mut history, combo);
        // The popup paints on the following frame.
        let open = draw(&ctx, node, &mut history, vec![]);
        assert!(history.undo.is_empty());
        assert_eq!(node.parameters, original);
        let target = label_pos(&open, &glasbey_label);
        let _ = click(&ctx, node, &mut history, target);
        assert_eq!(history.undo.len(), 1);
        assert_eq!(history.undo[0].0, EditAction::ColorReset);
        assert_ne!(node.parameters, original);
        let palette = node.parameters.clone();
        let frame = draw(&ctx, node, &mut history, vec![]);
        assert_eq!(node.parameters, palette);
        assert_eq!(history.undo.len(), 1);

        let reset = label_pos(&frame, &reset_label);
        let _ = click(&ctx, node, &mut history, reset);
        assert_eq!(history.undo.len(), 2);
        assert_eq!(history.undo[1].0, EditAction::ColorReset);
        assert_ne!(node.parameters, palette);
        let regenerated = node.parameters.clone();
        let _ = draw(&ctx, node, &mut history, vec![]);
        assert_eq!(node.parameters, regenerated);
        assert_eq!(history.undo.len(), 2);
        // Both dropdown application and Reset use the same reversible palette
        // exchange. The selected harmony is still a UI-only preference.
        let mut step = |redo, node: &mut crate::maker_graph::Node| history.step(redo, |_, state| {
            if let EditState::ColorPalette { previous, .. } = state {
                exchange_color_palette(node, previous);
            } else { panic!("Expected a color palette history entry"); }
        });
        assert_eq!(step(false, node), Some(EditAction::ColorReset));
        assert_eq!(node.parameters, palette);
        assert_eq!(step(false, node), Some(EditAction::ColorReset));
        assert_eq!(node.parameters, original);
        assert_eq!(step(true, node), Some(EditAction::ColorReset));
        assert_eq!(node.parameters, palette);
        assert_eq!(step(true, node), Some(EditAction::ColorReset));
        assert_eq!(node.parameters, regenerated);
    }

    #[test]
    fn color_harmony_controls_are_next_to_palette() {
        let _ = crate::maker_library::initialize();
        fn collect_text(shape: &egui::Shape, labels: &mut Vec<(String, f32)>) {
            match shape {
                egui::Shape::Text(text) => labels.push((text.galley.job.text.clone(), text.pos.y)),
                egui::Shape::Vec(shapes) => for shape in shapes { collect_text(shape, labels); },
                _ => {}
            }
        }
        for (id, preceding_parameter, first_color) in [
            ("screenshaver.patterns.moire_grating_accumulation_2d", "beat", "first_color"),
            ("screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d", "sheen", "warp"),
            ("screenshaver.color.cosine_palette", "frequency", "color"),
        ] {
            let mut graph = Graph::blank();
            let node_id = graph.add(id, [0.0; 2]).unwrap();
            let node = graph.node_mut(node_id).unwrap();
            let module = node.definition();
            let parameter_label = |id: &str| {
                let p = module.parameters.iter().find(|p| p.id == id).unwrap();
                module_control_label(module, "parameter", &p.id, &p.name).into_owned()
            };
            let preceding_label = parameter_label(preceding_parameter);
            let color_label = parameter_label(first_color);
            let harmony_label = maker_text("maker.color_harmony.label", "Color Harmony");
            let reset_label = maker_text("maker.color_harmony.reset", "Reset");
            let mut history = EditHistory::default();
            let ctx = egui::Context::default();
            let output = ctx.run(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 1200.0))),
                ..Default::default()
            }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    edit_parameters(ui, node, false, &mut history, 0);
                });
            });
            let mut labels = Vec::new();
            for shape in output.shapes { collect_text(&shape.shape, &mut labels); }
            let positions = |label: &str| labels.iter().filter(|(s, _)| s == label)
                .map(|(_, y)| *y).collect::<Vec<_>>();
            let harmony = positions(&harmony_label);
            let reset = positions(&reset_label);
            assert_eq!(harmony.len(), 1, "{id}");
            assert_eq!(reset.len(), 1, "{id}");
            assert!(positions(&preceding_label)[0] < harmony[0], "{id}");
            assert!(harmony[0] < reset[0] && reset[0] < positions(&color_label)[0], "{id}");
            assert!(history.undo.is_empty(), "{id}");
        }
    }

    #[test]
    fn color_harmony_reset_has_atomic_undo_and_redo() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let output = graph.nodes[0].id;
        let id = graph.add("screenshaver.color.cosine_palette", [0.0; 2]).unwrap();
        graph.connect(id, 0, output, 0).unwrap();
        let mut history = EditHistory::default();
        let colors = color_parameter_ids(graph.node(id).unwrap());
        assert!(colors.len() >= 2);
        let before = graph.node(id).unwrap().parameters.clone();
        let wires = graph.connections.iter().map(|c| (c.from, c.from_port, c.to, c.to_port)).collect::<Vec<_>>();

        // Five colors must not accept a fixed-size harmony; rejection must
        // leave the original palette and history untouched.
        assert_eq!(colors.len(), 5);
        for incompatible in [Harmony::Complementary, Harmony::SplitComplementary,
            Harmony::Triadic, Harmony::Square, Harmony::Tetradic] {
            assert!(!reset_color_palette(graph.node_mut(id).unwrap(), incompatible, 42, &mut history));
            assert_eq!(graph.node(id).unwrap().parameters, before);
            assert!(history.undo.is_empty());
        }
        assert!(reset_color_palette(graph.node_mut(id).unwrap(), Harmony::Glasbey, 42, &mut history));
        assert_eq!(history.undo.len(), 1);
        assert_eq!(history.undo[0].0, EditAction::ColorReset);
        let after = graph.node(id).unwrap().parameters.clone();
        assert_ne!(before, after);
        for (key, value) in &before {
            if !colors.contains(key) { assert_eq!(after.get(key), Some(value)); }
        }
        for key in &colors {
            assert_eq!(after[key].as_array().unwrap().len(), 3);
        }
        let mut step = |redo, graph: &mut Graph| history.step(redo, |_, state| {
            if let EditState::ColorPalette { node, previous } = state {
                exchange_color_palette(graph.node_mut(*node).unwrap(), previous);
            } else {
                panic!("Expected a single color-palette history entry");
            }
        });
        assert_eq!(step(false, &mut graph), Some(EditAction::ColorReset));
        assert_eq!(graph.node(id).unwrap().parameters, before);
        assert_eq!(step(false, &mut graph), None);
        assert_eq!(step(true, &mut graph), Some(EditAction::ColorReset));
        assert_eq!(graph.node(id).unwrap().parameters, after);
        assert_eq!(step(true, &mut graph), None);
        assert_eq!(graph.connections.iter().map(|c| (c.from, c.from_port, c.to, c.to_port)).collect::<Vec<_>>(), wires);
        assert!(!reset_color_palette(graph.node_mut(output).unwrap(), Harmony::Random, 7, &mut history));
        assert_eq!(history.undo.len(), 1);
    }

    #[test]
    fn color_harmony_reset_restores_missing_color_parameters() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let id = graph.add("screenshaver.color.cosine_palette", [0.0; 2]).unwrap();
        let node = graph.node_mut(id).unwrap();
        let colors = color_parameter_ids(node);
        assert!(colors.len() >= 2);
        node.parameters.remove(&colors[0]);
        let before = node.parameters.clone();
        let mut history = EditHistory::default();
        assert!(reset_color_palette(node, Harmony::Achromatic, 5, &mut history));
        assert!(node.parameters.contains_key(&colors[0]));
        assert_eq!(history.step(false, |_, state| {
            if let EditState::ColorPalette { previous, .. } = state {
                exchange_color_palette(node, previous);
            }
        }), Some(EditAction::ColorReset));
        assert_eq!(node.parameters, before);
    }

    #[test]
    fn parameter_gestures_share_history_with_other_edits() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let id = graph.add("screenshaver.color.angular_wave_background", [0.0; 2]).unwrap();
        let mut history = EditHistory::default();
        let first = graph.node_mut(id).unwrap().parameters.insert("speed".into(), serde_json::json!(2.0)).unwrap();
        history.record_parameter(id, "speed", first.clone(), true);
        let previous = graph.node_mut(id).unwrap().parameters.insert("speed".into(), serde_json::json!(3.0)).unwrap();
        history.record_parameter(id, "speed", previous, true);
        assert_eq!(history.undo.len(), 1);
        history.push(EditAction::Center, EditState::Pan(egui::Vec2::ZERO));
        let mut step = |redo| history.step(redo, |_, state| {
            if let EditState::Parameter { node, parameter, previous } = state {
                std::mem::swap(graph.node_mut(*node).unwrap().parameters.get_mut(parameter.as_str()).unwrap(), previous);
            }
        });
        assert_eq!(step(false), Some(EditAction::Center));
        assert_eq!(step(false), Some(EditAction::Parameter));
        assert_eq!(graph.node(id).unwrap().parameters["speed"], first);
        assert_eq!(history.redo.last().unwrap().0, EditAction::Parameter);
    }

    #[test]
    fn feedback_colors_are_admitted_for_preview_and_discovery() {
        let _ = crate::maker_library::initialize();
        for (module, color_port) in [
            ("screenshaver.fields.reaction_diffusion_field_2d", 2),
            ("screenshaver.fields.flow_advected_ink_2d", 1),
            ("screenshaver.fields.damped_ripple_field_2d", 3),
            ("screenshaver.fields.erosion_sediment_field_2d", 4),
            ("screenshaver.fields.slime_trail_network_2d", 1),
            ("screenshaver.compositing.persistent_trail_accumulation_2d", 0),
        ] {
            let mut graph = Graph::blank();
            let output = graph.nodes[0].id;
            let feedback = graph.add(module, [0.0; 2]).unwrap();
            graph.connect(feedback, color_port, output, 0).unwrap();

            let (work, _) = adaptive_preview_work(&graph).unwrap();
            assert!(work > 0);
            rendering_admission_with_limit(&graph, 1280, 720, MAX_FRAME_WORK).unwrap();
            candidate_admission(&graph).unwrap();
            let source = crate::maker_compiler::fragment_source(&graph).unwrap();
            assert!(crate::compile_shader::multipass::has_marker(&source));
            assert_eq!(crate::maker_compiler::export_extension(&graph,
                crate::maker_compiler::ExportFormat::Shadertoy), "zip");
        }
    }

    #[test]
    fn dielectric_encapsulation_direct_and_callable_exports() {
        use crate::maker_compiler::{ENCAPSULATION_ID,fragment_source,fragment_source_for_export,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let out=graph.nodes[0].id;
        let node=graph.add(ENCAPSULATION_ID,[0.0;2]).unwrap();
        assert_eq!(graph.node(node).unwrap().definition().category,"Optics");
        assert_eq!(graph.node(node).unwrap().input_port(0).unwrap().ty,"field3d");
        assert_eq!(graph.node(node).unwrap().output_port(0).unwrap().ty,"vec3");
        assert_eq!(graph.node(node).unwrap().output_count(),7);
        assert_eq!(NodeControlIndicators::for_module(graph.node(node).unwrap().definition()),
            NodeControlIndicators{colors:true,speed:true,rotation:true});
        graph.connect(node,0,out,0).unwrap();
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains("length(position)-0.65"));
        assert!(!source.contains("MAKER_DEC_"));
        assert!(source.contains(&format!("maker_dec_{node}_eval(")));
        assert!(adaptive_preview_work(&graph).is_ok());
        assert!(safety_work(&graph).is_ok());
        assert!(candidate_admission(&graph).is_ok());
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf] {
            let src=fragment_source_for_export(&graph,"",format).unwrap();
            assert!(!src.contains("MAKER_DEC_"));
            caustic_dump(&format!("encapsulation_default_{format:?}.glsl").to_lowercase(),src.as_bytes());
        }

        let sphere=graph.add("screenshaver.geometry.sdf_sphere",[0.0;2]).unwrap();
        let field=graph.node(sphere).unwrap().callable_output_index().unwrap();
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        let background=graph.add("screenshaver.color.angular_wave_background",[0.0;2]).unwrap();
        graph.connect(sphere,field,node,0).unwrap();
        graph.connect(sphere,0,palette,0).unwrap();
        graph.connect(palette,0,node,1).unwrap();
        graph.connect(palette,0,node,2).unwrap();
        graph.connect(background,0,node,3).unwrap();
        let low=encapsulation_work_profile(graph.node(node).unwrap()).unwrap();
        let (_,work)=safety_work(&graph).unwrap();
        assert!(work.iter().any(|(id,count,_)|*id==sphere && *count>=low.1));
        assert_eq!(low.1,30);
        for (id,value) in [("dispersion",0.12),("bounces",2.0),("rpm_x",-6.0),("rpm_y",4.0),("rpm_z",-2.0)] {
            graph.node_mut(node).unwrap().parameters.insert(id.into(),serde_json::json!(value));
        }
        let high=encapsulation_work_profile(graph.node(node).unwrap()).unwrap();
        assert!(high.0>low.0 && high.1>low.1 && high.3>low.3);
        let source=fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{sphere}_0(position)")));
        assert!(source.contains(&format!("maker_callable_{palette}_0(position)")));
        assert!(source.contains(&format!("maker_callable_{background}_0(p)")));
        assert!(!source.contains("MAKER_DEC_"));
        let restored=crate::maker::graph_from_wire(&crate::maker::graph_to_wire(&graph)).unwrap();
        assert_eq!(restored.connections.len(),graph.connections.len());
        assert_eq!(restored.node(node).unwrap().parameters["rpm_x"],serde_json::json!(-6.0));
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf] {
            let src=fragment_source_for_export(&restored,"",format).unwrap();
            assert!(src.contains(&format!("maker_callable_{sphere}_0(position)")));
            caustic_dump(&format!("encapsulation_connected_{format:?}.glsl").to_lowercase(),src.as_bytes());
        }
    }

    #[test]
    fn aesthetic_sampling_modules_use_real_callable_sources() {
        let _=crate::maker_library::initialize();
        for (module,port,prefix) in [
            ("screenshaver.lighting.generalized_sdf_soft_shadow_integrator_3d",2,"maker_ash_"),
            ("screenshaver.materials.procedural_surface_relief_normal_3d",0,"maker_arel_"),
            ("screenshaver.optics.spectral_dispersion_dielectric_tracer_3d",0,"maker_asp_"),
            ("screenshaver.optics.sdf_optical_thickness_sampler_3d",3,"maker_ath_"),
        ] {
            let mut graph=Graph::blank();
            let output=graph.nodes[0].id;
            let sphere=graph.add("screenshaver.geometry.sdf_sphere",[0.0;2]).unwrap();
            let sampler=graph.add(module,[0.0;2]).unwrap();
            graph.connect(sphere,0,sampler,0).unwrap();
            graph.connect(sampler,port,output,0).unwrap();
            let shader=crate::maker_compiler::fragment_source(&graph).unwrap();
            assert!(shader.contains(&format!("maker_callable_{sphere}_0(p)")));
            assert!(shader.contains(&format!("{prefix}{sampler}_eval(")));
            assert!(!shader.contains(&format!("float v{sphere}_p0=")));
            let (_,calls,_)=aesthetic_sampling_profile(&graph,graph.node(sampler).unwrap()).unwrap();
            let (_,detail)=safety_work(&graph).unwrap();
            assert!(detail.iter().any(|(id,count,_)|*id==sphere && *count>=calls));
            if module=="screenshaver.optics.spectral_dispersion_dielectric_tracer_3d" {
                let bg=graph.add("screenshaver.color.angular_wave_background",[0.0;2]).unwrap();
                graph.connect(bg,0,sampler,1).unwrap();
                let shader=crate::maker_compiler::fragment_source(&graph).unwrap();
                assert!(shader.contains(&format!("maker_callable_{bg}_0(p)")));
            }
        }
    }

    #[test]
    fn aesthetic_batch2_modules_register_and_generate_color() {
        let _=crate::maker_library::initialize();
        for (module,port,helper) in [
            ("screenshaver.environment.lunar_impact_crater_field_3d",1,"maker_lunar_eval"),
            ("screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d",0,"maker_yarn_eval"),
            ("screenshaver.materials.surface_weathering_patina_field_3d",0,"maker_patina_eval"),
            ("screenshaver.optics.optical_lens_ghost_anamorphic_flare_2d",0,"maker_lghost_eval"),
            ("screenshaver.optics.ice_crystal_halo_parhelia_field_3d",0,"maker_ice_eval"),
            ("screenshaver.environment.shoreline_foam_wave_break_field_2d",0,"maker_shore_eval"),
            ("screenshaver.environment.solar_photosphere_granulation_field_3d",0,"maker_solar_eval"),
        ] {
            let mut graph=Graph::blank();
            let output=graph.nodes[0].id;
            let node=graph.add(module,[0.0;2]).unwrap();
            graph.connect(node,port,output,0).unwrap();
            assert!(crate::maker_compiler::fragment_source(&graph).unwrap().contains(helper));
            assert!(safety_work(&graph).is_ok());
        }
    }

    #[test]
    fn aesthetic_batch2_lunar_distance_is_spatial_and_center_is_fixed() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let moon=graph.add("screenshaver.environment.lunar_impact_crater_field_3d",[0.0;2]).unwrap();
        let march=graph.add("screenshaver.fields.sdf_raymarch",[0.0;2]).unwrap();
        graph.connect(moon,0,march,0).unwrap();
        graph.connect(march,0,output,0).unwrap();
        let shader=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(shader.contains(&format!("maker_callable_{moon}_0(sample_position)")));
        assert!(shader.contains("maker_lunar_eval(maker_position,vec3(0.0),u_time,"));
        assert!(!shader.contains("maker_lunar_eval(maker_position,maker_position,"));
    }

    #[test]
    fn aesthetic_batch2_solar_surface_uses_hit_position_and_incoming_ray() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let sphere=graph.add("screenshaver.geometry.sdf_sphere",[0.0;2]).unwrap();
        let march=graph.add("screenshaver.fields.sdf_raymarch",[0.0;2]).unwrap();
        let solar=graph.add("screenshaver.environment.solar_photosphere_granulation_field_3d",[0.0;2]).unwrap();
        let mask=graph.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        graph.connect(sphere,0,march,0).unwrap();
        graph.connect(march,5,solar,0).unwrap();
        graph.connect(march,6,solar,2).unwrap();
        graph.connect(march,7,mask,2).unwrap();
        graph.connect(solar,0,mask,1).unwrap();
        graph.connect(mask,0,output,0).unwrap();
        let shader=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(shader.contains("maker_solar_eval("));
        assert!(shader.contains(&format!("maker_solar_eval(v{march}_p5,vec3(0.0),v{march}_p6,")));
        assert!(safety_work(&graph).is_ok());
    }

    #[test]
    fn aesthetic_batch2_ring_integrator_uses_spatial_callbacks() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let ring=graph.add("screenshaver.volumetrics.planetary_ring_system_density_field_3d",[0.0;2]).unwrap();
        let volume=graph.add("screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d",[0.0;2]).unwrap();
        for (from,to) in [(0,0),(3,1),(4,2)] {
            graph.connect(ring,from,volume,to).unwrap();
        }
        graph.connect(volume,0,output,0).unwrap();
        let shader=crate::maker_compiler::fragment_source(&graph).unwrap();
        for port in [0,3,4] {
            assert!(shader.contains(&format!("maker_callable_{ring}_{port}(p)")));
        }
        assert!(safety_work(&graph).is_ok());
    }

    #[test]
    fn aesthetic_plain_modules_register_and_generate_color() {
        let _=crate::maker_library::initialize();
        for (module,port,helper) in [
            ("screenshaver.materials.multilayer_interference_material_response",0,"maker_mfilm_eval"),
            ("screenshaver.procedural_textures.condensation_rivulet_lens_field_2d",5,"maker_cond_eval"),
            ("screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d",0,"maker_marks_eval"),
            ("screenshaver.artistic_rendition.watercolor_wash_pigment_granulation_2d",0,"maker_wc_eval"),
            ("screenshaver.geometry.faceted_crystal_cluster_field_3d",1,"maker_crystal_eval"),
            ("screenshaver.environment.procedural_planetary_surface_biome_field_3d",1,"maker_planet_eval"),
        ] {
            let mut graph=Graph::blank();
            let output=graph.nodes[0].id;
            let node=graph.add(module,[0.0;2]).unwrap();
            graph.connect(node,port,output,0).unwrap();
            assert!(crate::maker_compiler::fragment_source(&graph).unwrap().contains(helper));
            assert!(safety_work(&graph).is_ok());
        }
    }

    #[test]
    fn volumetric_local_light_uses_callable_density_and_occluder() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let smoke=graph.add("screenshaver.volumetrics.buoyant_smoke_plume_density_field_3d",[0.0;2]).unwrap();
        let light=graph.add("screenshaver.volumetrics.volumetric_local_light_integrator_3d",[0.0;2]).unwrap();
        graph.connect(smoke,0,light,0).unwrap();
        graph.connect(light,0,output,0).unwrap();
        let shader=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(shader.contains(&format!("maker_callable_{smoke}_0(p)")));
        assert!(!shader.contains(&format!("float v{smoke}_p0=")));
        assert!(shader.contains("maker_smoke_eval(maker_position,vec3(0.0,-1.0,0.0),"));
        let sphere=graph.add("screenshaver.geometry.sdf_sphere",[0.0;2]).unwrap();
        graph.connect(sphere,0,light,1).unwrap();
        let shader=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(shader.contains(&format!("maker_callable_{sphere}_0(p)")));
        for (id,call) in [
            ("screenshaver.volumetrics.volumetric_flame_temperature_field_3d","maker_flame_eval(maker_position,vec3(0.0,-0.94,0.0),"),
            ("screenshaver.volumetrics.spiral_galaxy_gas_dust_field_3d","maker_galaxy_eval(maker_position,vec3(0.0),"),
            ("screenshaver.volumetrics.procedural_cloud_bank_density_field_3d","maker_cloud_eval(maker_position,vec3(0.0),"),
            ("screenshaver.volumetrics.filamentary_nebula_density_field_3d","maker_neb_eval(maker_position,vec3(0.0),"),
        ] {
            let field=graph.add(id,[0.0;2]).unwrap();
            graph.connect(field,0,light,0).unwrap();
            assert!(crate::maker_compiler::fragment_source(&graph).unwrap().contains(call));
        }
        graph.connect(smoke,0,light,0).unwrap();
        let (_,density,geometry)=local_light_volume_work_profile(&graph,graph.node(light).unwrap()).unwrap();
        let (_,details)=safety_work(&graph).unwrap();
        assert!(details.iter().any(|(id,count,_)|*id==smoke && *count>=density));
        assert!(details.iter().any(|(id,count,_)|*id==sphere && *count>=geometry));
    }

    #[test]
    fn supernova_remnant_morphologies_and_callable_volume() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let sn=graph.add("screenshaver.volumetrics.supernova_remnant_pulsar_field_3d",[0.0;2]).unwrap();
        let n=graph.node(sn).unwrap();
        assert_eq!(n.callable_spec(),Some((0,"field3d")));
        assert_eq!(n.output_count(),6);
        let def=n.definition();
        let shape=def.parameters.iter().find(|p|p.id=="nebula_shape").unwrap();
        assert_eq!(shape.options.len(),6);
        assert_eq!(shape.options.last().map(String::as_str),Some("Randomized Loop"));
        assert!(shape.options.iter().all(|s|!s.contains("Globules")));
        assert_eq!(shape.default.as_f64(),Some(4.0));
        assert!(def.parameters.iter().all(|p|p.ty!="color3"));
        let remnant=def.parameters.iter().find(|p|p.id=="pulsar").unwrap();
        assert_eq!(remnant.options.iter().map(String::as_str).collect::<Vec<_>>(),vec!["None","Pulsar","Black Hole","White Dwarf"]);
        assert_eq!(remnant.default.as_f64(),Some(1.0));
        for (id,value) in [("hole_size",0.1),("lens_strength",1.0)] {
            assert_eq!(def.parameters.iter().find(|p|p.id==id).unwrap().default.as_f64(),Some(value));
        }
        let mapping=def.parameters.iter().find(|p|p.id=="mapping").unwrap();
        assert_eq!(mapping.options.iter().map(String::as_str).collect::<Vec<_>>(),vec!["Hubble Palette (SHO)","CFHT-style Palette (HOS)"]);
        assert_eq!(mapping.default.as_f64(),Some(0.0));
        for (id,default,min,max) in [("dark_coverage",0.55,0.0,1.0),("dark_width",0.10,0.025,0.22),("dark_opacity",6.0,0.0,12.0)] {
            let p=def.parameters.iter().find(|p|p.id==id).unwrap();
            assert_eq!(p.default.as_f64(),Some(default));
            assert!((p.min-min).abs()<0.000001 && (p.max-max).abs()<0.000001);
        }
        let wobble=def.parameters.iter().find(|p|p.id=="wobble_degrees").unwrap();
        assert_eq!((wobble.min,wobble.max),(0.0,60.0));
        for id in ["rx","ry","rz","pulsar_rpm","wobble_rpm"] {
            let p=def.parameters.iter().find(|p|p.id==id).unwrap();
            assert!(p.min<0.0 && p.max>0.0);
        }
        graph.connect(sn,1,output,0).unwrap();
        assert!(crate::maker_compiler::fragment_source(&graph).unwrap().contains("maker_sn_preview("));
        assert!(safety_work(&graph).is_ok());
        let work=supernova_work_profile(&graph,graph.node(sn).unwrap()).unwrap().0;
        graph.node_mut(sn).unwrap().parameters.insert("dark_coverage".into(),serde_json::json!(0));
        assert!(supernova_work_profile(&graph,graph.node(sn).unwrap()).unwrap().0<work);
        graph.node_mut(sn).unwrap().parameters.insert("dark_coverage".into(),serde_json::json!(0.55));
        graph.node_mut(sn).unwrap().parameters.insert("pulsar".into(),serde_json::json!(2));
        assert!(supernova_work_profile(&graph,graph.node(sn).unwrap()).unwrap().0>work);
        graph.node_mut(sn).unwrap().parameters.insert("pulsar".into(),serde_json::json!(1));
        graph.node_mut(sn).unwrap().parameters.insert("nebula_shape".into(),serde_json::json!(5));
        assert!(supernova_work_profile(&graph,graph.node(sn).unwrap()).unwrap().0>work);
        graph.node_mut(sn).unwrap().parameters.insert("nebula_shape".into(),serde_json::json!(4));
        graph.node_mut(sn).unwrap().parameters.insert("samples".into(),serde_json::json!(64));
        assert!(supernova_work_profile(&graph,graph.node(sn).unwrap()).unwrap().0>work);
        for format in [crate::maker_compiler::ExportFormat::Native,crate::maker_compiler::ExportFormat::Shadertoy,
                       crate::maker_compiler::ExportFormat::Sandbox,crate::maker_compiler::ExportFormat::Isf] {
            assert!(crate::maker_compiler::fragment_source_for_export(&graph,"Maker",format).unwrap().contains("maker_sn_preview("));
        }
        let fog=graph.add("screenshaver.volumetrics.lit_volumetric_fog_3d",[0.0;2]).unwrap();
        graph.connect(sn,5,fog,0).unwrap();
        graph.connect(fog,0,output,0).unwrap();
        let source=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{sn}_0(position)")));
        assert!(source.contains("maker_sn_sample(maker_position,vec3(0.0),"));
        let volume=graph.add("screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d",[0.0;2]).unwrap();
        graph.connect(sn,0,volume,0).unwrap();
        graph.connect(sn,2,volume,1).unwrap();
        graph.connect(volume,0,output,0).unwrap();
        let source=crate::maker_compiler::fragment_source(&graph).unwrap();
        for port in [0,2] {
            assert!(source.contains(&format!("maker_callable_{sn}_{port}(p)")));
        }
    }

    #[test]
    fn vortex_smoke_ring_registers_direct_and_callable_volume() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let smoke=graph.add("screenshaver.volumetrics.vortex_smoke_ring_density_field_3d",[0.0;2]).unwrap();
        assert_eq!(graph.node(smoke).unwrap().callable_spec(),Some((0,"field3d")));
        assert_eq!(graph.node(smoke).unwrap().output_count(),4);
        graph.connect(smoke,1,output,0).unwrap();
        let source=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(source.contains("maker_vsr_preview("));
        assert!(safety_work(&graph).is_ok());
        let default_work=vortex_smoke_ring_work_profile(&graph,graph.node(smoke).unwrap()).unwrap().0;
        graph.node_mut(smoke).unwrap().parameters.insert("samples".into(),serde_json::json!(64));
        assert!(vortex_smoke_ring_work_profile(&graph,graph.node(smoke).unwrap()).unwrap().0>default_work);
        let light=graph.add("screenshaver.volumetrics.volumetric_local_light_integrator_3d",[0.0;2]).unwrap();
        graph.connect(smoke,0,light,0).unwrap();
        graph.connect(light,0,output,0).unwrap();
        let source=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{smoke}_0(p)")));
        assert!(source.contains("maker_vsr_density(maker_position,"));
        assert!(source.contains("vec3(0.0,-0.2,-1.35)"));
    }

    #[test]
    fn planetary_atmosphere_has_direct_color_and_bounded_work() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let atmosphere=graph.add("screenshaver.volumetrics.spherical_planetary_atmosphere_renderer_3d",[0.0;2]).unwrap();
        graph.connect(atmosphere,0,output,0).unwrap();
        let shader=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(shader.contains("maker_atmos_eval("));
        assert!(atmosphere_work_profile(&graph,graph.node(atmosphere).unwrap()).unwrap().0>0);
        assert!(safety_work(&graph).is_ok());
    }

    #[test]
    fn chromatic_volume_samples_geometry_and_color_fields_at_ray_positions() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let output = graph.nodes[0].id;
        let sphere = graph.add("screenshaver.geometry.sdf_sphere", [0.0;2]).unwrap();
        let adapter = graph.add("screenshaver.volumetrics.sdf_to_volumetric_density_field_3d", [0.0;2]).unwrap();
        let volume = graph.add("screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d", [0.0;2]).unwrap();
        graph.connect(sphere,0,adapter,0).unwrap();
        graph.connect(adapter,0,volume,0).unwrap();
        graph.connect(volume,0,output,0).unwrap();
        let shader=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(shader.contains(&format!("maker_callable_{adapter}_0(p)")));
        assert!(shader.contains(&format!("maker_callable_{sphere}_0(maker_position)")));
        assert!(shader.contains(&format!("maker_cvi_{volume}_emissionAt(vec3 p){{return vec3(1.0);}}")));
        assert!(!shader.contains(&format!("float v{adapter}_p0=")));
        let nebula=graph.add("screenshaver.volumetrics.filamentary_nebula_density_field_3d",[0.0;2]).unwrap();
        graph.connect(nebula,0,volume,0).unwrap();
        graph.connect(nebula,3,volume,1).unwrap();
        graph.connect(nebula,4,volume,2).unwrap();
        let shader=crate::maker_compiler::fragment_source(&graph).unwrap();
        for port in [0,3,4] {
            assert!(shader.contains(&format!("maker_callable_{nebula}_{port}(p)")));
        }
        let (_,calls)=chromatic_volume_work_profile(&graph,graph.node(volume).unwrap()).unwrap();
        let (_,details)=safety_work(&graph).unwrap();
        assert!(details.iter().any(|(id,count,_)|*id==nebula && *count>=3*calls));
    }

    #[test]
    fn voxel_fields_use_real_callable_source_and_budget_repeated_samples() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let output = graph.nodes[0].id;
        let sphere = graph.add("screenshaver.geometry.sdf_sphere", [0.0;2]).unwrap();
        let adaptive = graph.add("screenshaver.geometry.adaptive_sdf_voxelization_field_3d", [0.0;2]).unwrap();
        graph.connect(sphere, 0, adaptive, 0).unwrap();
        graph.connect(adaptive, 1, output, 0).unwrap();
        let shader = crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(shader.contains(&format!("maker_callable_{sphere}_0(c)")));
        assert!(shader.contains(&format!("maker_avox_{adaptive}_render")));
        assert!(!shader.contains(&format!("float v{sphere}_p0=")));
        let (_, calls) = voxel_work_profile(&graph, graph.node(adaptive).unwrap()).unwrap();
        assert!(calls >= 88);
        let (_, details) = safety_work(&graph).unwrap();
        assert!(details.iter().any(|(id,count,_)| *id == sphere && *count >= calls));
        let march = graph.add("screenshaver.fields.sdf_raymarch", [0.0;2]).unwrap();
        graph.connect(adaptive, 0, march, 0).unwrap();
        graph.connect(march, 0, output, 0).unwrap();
        let shader = crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(shader.contains(&format!("maker_callable_{adaptive}_0(sample_position)")));
        assert!(shader.contains(&format!("maker_avox_{adaptive}_distance")));
        assert!(candidate_admission(&graph).is_err());
    }

    // Reproduce the relevant topology and numeric defaults in the two
    // performance reports, including the unused inline particle background.
    fn output_aware_performance_graph(shell:bool)->(Graph,NodeId,NodeId,NodeId,NodeId,NodeId) {
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let gyroid=g.add("screenshaver.geometry.gyroid_surface_field_3d",[0.0;2]).unwrap();
        let msi=g.add(crate::maker_compiler::MULTI_SURFACE_ID,[0.0;2]).unwrap();
        let spheres=g.add("screenshaver.geometry.animated_smooth_sphere_union_field_3d",[0.0;2]).unwrap();
        let particles=g.add("screenshaver.particles.bezier_curve_particle_system_3d",[0.0;2]).unwrap();
        let spectral=g.add("screenshaver.optics.spectral_thin_film_interference_response",[0.0;2]).unwrap();
        let src=g.node(spheres).unwrap();
        let stream=(0..src.output_count()).find(|&i|src.output_port(i).is_some_and(|p|p.id=="particles_out3d")).unwrap();
        let dst=g.node(particles).unwrap();
        let input=(0..dst.input_count()).find(|&i|dst.input_port(i).is_some_and(|p|p.id=="particles_in3d")).unwrap();
        g.connect(spheres,stream,particles,input).unwrap();
        g.connect(gyroid,usize::from(shell),msi,0).unwrap();
        g.connect(particles,0,msi,7).unwrap();
        g.connect(msi,3,spectral,0).unwrap();
        g.connect(spectral,2,out,0).unwrap();
        (g,gyroid,msi,spheres,particles,spectral)
    }

    fn output_aware_compact(g:&Graph)->CompactCandidate{
        CompactCandidate{connections:g.connections.clone(),revision:g.revision,callable:false}
    }

    #[test]
    fn output_aware_first_hit_elides_particle_background_and_preserves_export_graph(){
        use crate::maker_compiler::{self as compiler,ExportFormat};
        for shell in [false,true] {
            let (g,gyroid,msi,spheres,particles,_)=output_aware_performance_graph(shell);
            let record=crate::deconstruct_shader::export_comment(&g).unwrap();
            let revision=g.revision;
            let projection=compiler::output_aware_graph(&g);
            assert_eq!(projection.connections.len(),4);
            assert!(!projection.output_reachable_ids().contains(&particles));
            assert!(!projection.output_reachable_ids().contains(&spheres));
            assert!(g.output_reachable_ids().contains(&particles));
            assert!(compiler::multi_surface_first_hit(&g,msi));
            let source=compiler::fragment_source_for_file_export(&g,"",ExportFormat::Native).unwrap();
            assert!(source.contains("Maker output-aware first-hit-only"));
            assert!(source.contains(&record));
            assert!(!source.contains(&format!("maker_particle3_result_{particles}")));
            assert!(!source.contains(&format!("maker_msi_{msi}_color(")));
            assert!(source.contains(&format!("maker_callable_{gyroid}_{}(p)",usize::from(shell))));
            let (work,field,materials)=multi_surface_work_profile(&g,g.node(msi).unwrap()).unwrap();
            assert_eq!((work,field,materials),(2592,108,0));
            let (cost,detail)=safety_work(&g).unwrap();
            assert!(!detail.iter().any(|(id,_,_)|*id==particles || *id==spheres));
            assert_eq!(cost,safety_work(&projection).unwrap().0);
            assert_eq!(graph_compile_cost(&g),graph_compile_cost(&projection));
            assert_eq!(graph_source_cost(&g),graph_source_cost(&projection));
            assert_eq!(g.revision,revision);
            assert_eq!(crate::deconstruct_shader::export_comment(&g).unwrap(),record);
            // Optional fixture output for independent offscreen GLSL regression.
            if let Some(dir)=std::env::var_os("MAKER_OUTPUT_AWARE_GLSL_TEST_DIR"){
                let name=if shell{"Performance03_optimized.glsl"}else{"Performance01_optimized.glsl"};
                std::fs::write(std::path::Path::new(&dir).join(name),source).unwrap();
            }
        }
    }

    #[test]
    fn output_aware_full_material_and_shared_ancestors_are_preserved(){
        use crate::maker_compiler as compiler;
        let (mut g,_,msi,_,particles,spectral)=output_aware_performance_graph(false);
        let out=g.nodes[0].id;
        let blend=g.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        g.connect(spectral,2,blend,0).unwrap();
        g.connect(particles,0,blend,1).unwrap();
        g.connect(blend,0,out,0).unwrap();
        // The background wire is dead, but the particle stream is shared.
        let projected=compiler::output_aware_graph(&g);
        assert!(projected.output_reachable_ids().contains(&particles));
        assert!(projected.input_connection(msi,7).is_none());
        assert!(compiler::fragment_source(&g).unwrap().contains(&format!("maker_particle3_result_{particles}")));
        g.connect(msi,0,blend,1).unwrap();
        assert!(!compiler::multi_surface_first_hit(&g,msi));
        assert!(matches!(compiler::output_aware_graph(&g),std::borrow::Cow::Borrowed(_)));
        assert_eq!(multi_surface_work_profile(&g,g.node(msi).unwrap()).unwrap(),(3392,168,6));
        let full=compiler::fragment_source(&g).unwrap();
        assert!(!full.contains("Maker output-aware first-hit-only"));
        assert!(full.contains(&format!("maker_msi_{msi}_color(")));
        assert!(full.contains(&format!("maker_particle3_result_{particles}")));
        assert!(safety_work(&g).unwrap().1.iter().any(|(id,_,_)|*id==particles));
        // Individually verify every declared output; only four can specialize.
        for (port,expected) in [(0,false),(1,true),(2,true),(3,true),(4,false),(5,false),(6,true)]{
            let (mut single,_,m,_,_,_)=output_aware_performance_graph(false);
            let out=single.nodes[0].id;
            if matches!(port,1|4|6){
                let palette=single.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
                single.connect(m,port,palette,0).unwrap();
                single.connect(palette,0,out,0).unwrap();
            }else{single.connect(m,port,out,0).unwrap();}
            assert_eq!(compiler::multi_surface_first_hit(&single,m),expected,"port {port}");
            assert_eq!(compiler::fragment_source(&single).unwrap().contains("Maker output-aware first-hit-only"),expected);
        }
    }

    #[test]
    fn output_aware_discovery_screen_does_not_change_authored_connections(){
        let (mut g,gyroid,msi,_,_,_)=output_aware_performance_graph(false);
        let mut base=g.clone();base.connections.clear();
        assert!(discovery_output_conflict(&base,&output_aware_compact(&g)));
        g.disconnect_input(msi,7);
        assert!(!discovery_output_conflict(&base,&output_aware_compact(&g)));
        // Shell Mask remains legal in manually connected and saved projects.
        g.connect(gyroid,1,msi,0).unwrap();
        assert!(g.validate_renderable().is_ok());
        assert!(crate::maker_compiler::fragment_source(&g).is_ok());
        assert!(discovery_output_conflict(&base,&output_aware_compact(&g)));
        // Explicitly allow a mask to a mask input.
        let blend=g.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        let mut base=g.clone();base.connections.clear();
        let mask_only=CompactCandidate{connections:vec![crate::maker_graph::Connection{from:gyroid,from_port:1,to:blend,to_port:2}],revision:g.revision,callable:false};
        assert!(!discovery_output_conflict(&base,&mask_only));
    }

    #[test]
    fn discovery_totals_survive_search_replacement_and_are_scope_specific(){
        let mut totals=DiscoveryTotals::default();
        let key=(DiscoveryScope::CurrentResources,6,8);
        let other=(DiscoveryScope::Spatial,6,8);
        totals.observe(key,100,20);
        totals.observe(key,120,10);
        // Replacement inventory opens an independent checkpoint at zero.
        totals.observe(key,0,3);
        totals.observe(key,0,0);
        assert_eq!(totals.total(key),133);
        totals.observe(other,50,5);
        assert_eq!(totals.total(other),55);
        assert_eq!(totals.total((DiscoveryScope::CurrentResources,4,8)),0);
        totals.reset(key).unwrap();
        assert_eq!(totals.total(key),0);
        assert_eq!(totals.total(other),55);
        totals.observe(key,0,2);
        assert_eq!(totals.total(key),2);
        for scope in [DiscoveryScope::Conventional,DiscoveryScope::Spatial,DiscoveryScope::CurrentResources]{
            assert_eq!(DiscoveryScope::from_storage(scope.storage()),scope);
        }
        assert_eq!(DiscoveryScope::from_storage("unknown"),DiscoveryScope::Conventional);
    }

    struct DiscoveryTotalsTestDirectory(std::path::PathBuf);
    impl DiscoveryTotalsTestDirectory {
        fn new()->Self{
            static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
            let path=std::env::temp_dir().join(format!("maker-discovery-totals-test-{}-{}",
                std::process::id(),NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed)));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn ledger(&self)->std::path::PathBuf{self.0.join("discovery_totals.json")}
        fn checkpoint(&self,family:&str,min:usize,max:usize,examined:u64){
            let file=self.0.join(format!("discovery-{family}-minwires-{min}-maxwires-{max}.json"));
            let mut value=serde_json::json!({"version":17,"scale":1,"min_wire_limit":min,"wire_limit":max,
                "catalog":12345,"examined":examined});
            if family!="canonical-v17"{value["resource_schedule"]=serde_json::json!({});}
            std::fs::write(file,serde_json::to_vec(&value).unwrap()).unwrap();
        }
    }
    impl Drop for DiscoveryTotalsTestDirectory {fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}

    #[test]
    fn discovery_totals_persist_immediately_and_restore_after_restart(){
        let dir=DiscoveryTotalsTestDirectory::new();
        let key=(DiscoveryScope::CurrentResources,6,8);
        let other=(DiscoveryScope::Conventional,4,7);
        let range=(DiscoveryScope::CurrentResources,4,8);
        let same_range_other_scope=(DiscoveryScope::Spatial,6,8);
        {
            let mut totals=DiscoveryTotals::open_at(dir.ledger());
            totals.observe(key,100,25);
            totals.observe(other,0,50);
            totals.observe(range,0,75);
            totals.observe(same_range_other_scope,0,32);
            assert_eq!(totals.total(key),125);
            assert!(totals.error().is_none());
            // Check the actual file even before the original ledger closes.
            let file:DiscoveryTotalsFile=serde_json::from_slice(&std::fs::read(dir.ledger()).unwrap()).unwrap();
            assert_eq!(file.totals.len(),4);
            assert_eq!(file.totals.iter().find(|r|r.scope==key.0&&r.min_wires==key.1&&r.max_wires==key.2).unwrap().examined,125);
        }
        {
            let mut restarted=DiscoveryTotals::open_at(dir.ledger());
            assert_eq!(restarted.total(key),125);
            // The checkpoint can be replaced after a graph/inventory change.
            restarted.observe(key,0,14);
            restarted.observe(key,0,0);
            assert_eq!(restarted.total(key),139);
            assert_eq!(restarted.total(other),50);
            assert_eq!(restarted.total(range),75);
            assert_eq!(restarted.total(same_range_other_scope),32);
            let failed=restarted.reset_with_checkpoint(key,||Err("checkpoint cannot be removed".into()));
            assert!(failed.is_err());
            assert_eq!(restarted.total(key),139);
            assert_eq!(DiscoveryTotals::open_at(dir.ledger()).total(key),139);
            dir.checkpoint("current-resources-diverse-v2",6,8,9);
            dir.checkpoint("current-resources-diverse-v2",4,8,75);
            let target=dir.0.join("discovery-current-resources-diverse-v2-minwires-6-maxwires-8.json");
            let sibling=dir.0.join("discovery-current-resources-diverse-v2-minwires-4-maxwires-8.json");
            restarted.reset_with_checkpoint(key,||std::fs::remove_file(&target).map_err(|e|e.to_string())).unwrap();
            assert!(!target.exists());
            assert!(sibling.exists());
        }
        let mut restarted=DiscoveryTotals::open_at(dir.ledger());
        assert_eq!(restarted.total(key),0);
        assert_eq!(restarted.total(other),50);
        assert_eq!(restarted.total(range),75);
        assert_eq!(restarted.total(same_range_other_scope),32);
        // A persisted explicit zero must not be re-seeded from a stale checkpoint.
        restarted.observe(key,125,2);
        assert_eq!(restarted.total(key),2);
        drop(restarted);
        assert_eq!(DiscoveryTotals::open_at(dir.ledger()).total(key),2);
    }

    #[test]
    fn discovery_totals_migrate_existing_checkpoints_once_without_catalog_dependency(){
        let dir=DiscoveryTotalsTestDirectory::new();
        dir.checkpoint("canonical-v17",2,5,123);
        dir.checkpoint("resource-diverse-v2",4,6,456);
        dir.checkpoint("current-resources-diverse-v2",6,8,789);
        let key=(DiscoveryScope::CurrentResources,6,8);
        {
            let mut totals=DiscoveryTotals::open_at(dir.ledger());
            assert_eq!(totals.total((DiscoveryScope::Conventional,2,5)),123);
            assert_eq!(totals.total((DiscoveryScope::Spatial,4,6)),456);
            assert_eq!(totals.total(key),789);
            totals.observe(key,789,20);
            assert_eq!(totals.total(key),809);
            totals.reset(key).unwrap();
        }
        // The migration must not be repeated over persisted explicit zeros.
        dir.checkpoint("current-resources-diverse-v2",6,8,999);
        let restarted=DiscoveryTotals::open_at(dir.ledger());
        assert_eq!(restarted.total(key),0);
        assert_eq!(restarted.total((DiscoveryScope::Spatial,4,6)),456);
    }

    #[test]
    fn discovery_totals_invalid_file_is_not_overwritten_or_reset(){
        let dir=DiscoveryTotalsTestDirectory::new();
        let path=dir.ledger();
        let original=b"{not valid JSON";
        std::fs::write(&path,original).unwrap();
        {
            let mut totals=DiscoveryTotals::open_at(path.clone());
            assert!(totals.error().is_some());
            let key=(DiscoveryScope::CurrentResources,6,8);
            totals.observe(key,0,10);
            assert!(totals.reset(key).is_err());
        }
        assert_eq!(std::fs::read(path).unwrap(),original);
    }

    #[test]
    #[ignore = "requires an OpenGL context; run with SDL offscreen or desktop"]
    fn discovery_thumbnail_tab_retains_scope_and_total(){
        let _=crate::maker_library::initialize();
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let attr=video.gl_attr();attr.set_context_profile(sdl2::video::GLProfile::Core);attr.set_context_version(3,3);}
        let win=video.window("Maker discovery tab test",32,32).hidden().opengl().build().unwrap();
        let _ctx=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let dir=DiscoveryTotalsTestDirectory::new();
        let mut ui=MakerUi::new_with_discovery_totals(&video,DiscoveryTotals::open_at(dir.ledger())).unwrap();
        if !ui.project_open {ui.create_project_tab();}
        ui.resource_discovery=DiscoveryScope::CurrentResources;
        ui.min_wire_connections=6;ui.max_wire_connections=8;
        ui.max_enumerations=25_000;ui.max_candidates=250;
        let key=(DiscoveryScope::CurrentResources,6,8);
        ui.discovery_totals.observe(key,100,25);
        let source_index=ui.active_tab;
        ui.show_candidate_thumbnail(Graph::blank());
        assert!(ui.thumbnail_workspace);
        assert_eq!(ui.resource_discovery,DiscoveryScope::CurrentResources);
        assert_eq!((ui.min_wire_connections,ui.max_wire_connections,ui.max_enumerations,ui.max_candidates),(6,8,25_000,250));
        assert_eq!(ui.discovery_totals.total(key),125);
        ui.graph.add("screenshaver.geometry.bilinear_surface_intersection",[0.0;2]).unwrap();
        ui.connection_search=None;
        assert_eq!(ui.discovery_totals.total(key),125);
        ui.switch_project_tab(source_index);
        assert!(!ui.thumbnail_workspace);
        ui.discovery_totals.observe(key,0,10);
        ui.show_candidate_thumbnail(Graph::blank());
        assert_eq!(ui.resource_discovery,DiscoveryScope::CurrentResources);
        assert_eq!(ui.discovery_totals.total(key),135);
        // Tear down the complete editor, then construct a fresh one from disk.
        ui.destroy();
        drop(ui);
        let mut restarted=MakerUi::new_with_discovery_totals(&video,DiscoveryTotals::open_at(dir.ledger())).unwrap();
        assert_eq!(restarted.discovery_totals.total(key),135);
        restarted.destroy();
    }

    #[test]
    fn discovery_bilinear_ray_hit_is_not_a_volume_density(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();
        let hit=g.add("screenshaver.geometry.bilinear_surface_intersection",[0.0;2]).unwrap();
        let local=g.add("screenshaver.volumetrics.volumetric_local_light_integrator_3d",[0.0;2]).unwrap();
        let chromatic=g.add("screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d",[0.0;2]).unwrap();
        let blend=g.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        for (target,port,rejected) in [(local,0,true),(chromatic,0,true),(blend,2,false)]{
            let candidate=CompactCandidate{connections:vec![crate::maker_graph::Connection{from:hit,from_port:3,to:target,to_port:port}],revision:g.revision,callable:false};
            assert_eq!(discovery_output_conflict(&g,&candidate),rejected);
        }
        // The restriction does not change manual wire compatibility.
        g.connect(hit,3,local,0).unwrap();
        assert_eq!(g.connections.len(),1);
    }

    fn performance_wire(g:&mut Graph,src:NodeId,output:&str,dst:NodeId,input:&str){
        let s=g.node(src).unwrap();
        let a=(0..s.output_count()).find(|&i|s.output_port(i).is_some_and(|p|p.id==output)).unwrap();
        let d=g.node(dst).unwrap();
        let b=(0..d.input_count()).find(|&i|d.input_port(i).is_some_and(|p|p.id==input)).unwrap();
        g.connect(src,a,dst,b).unwrap();
    }

    #[test]
    fn particle_batch1_work_estimates_track_audited_loop_counts(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let palette=g.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        g.connect(palette,0,out,0).unwrap();
        for (module,key,max,default_count,default_cost,max_cost) in [
            ("screenshaver.fields.independent_floating_particle_field_2d","count",256,64,12544,49792),
            ("screenshaver.patterns.perspective_streak_field_2d","density",64,32,8256,16384),
            ("screenshaver.fields.animated_layered_particle_field","layers",8,4,224,416),
            ("screenshaver.geometry.animated_smooth_sphere_union_field_3d","sphere_count",32,8,8288,32768),
            ("screenshaver.particles.bezier_curve_particle_system_3d","count",64,24,3456,7296),
        ]{
            let id=g.add(module,[0.0;2]).unwrap();
            let n=g.node(id).unwrap();
            assert_eq!(n.parameters[key].as_f64().unwrap(),default_count as f64);
            assert_eq!(node_safety_profile(n).unwrap().0,default_cost);
            let output=if module=="screenshaver.particles.bezier_curve_particle_system_3d"{1}else{0};
            g.connect(id,output,palette,0).unwrap();
            let default_work=safety_work(&g).unwrap().0;
            g.node_mut(id).unwrap().parameters.insert(key.into(),serde_json::json!(1));
            let low=safety_work(&g).unwrap().0;assert!(low<default_work);
            g.node_mut(id).unwrap().parameters.insert(key.into(),serde_json::json!(max));
            assert_eq!(node_safety_profile(g.node(id).unwrap()).unwrap().0,max_cost);
            assert!(safety_work(&g).unwrap().0>default_work);
            g.node_mut(id).unwrap().parameters.insert(key.into(),serde_json::json!(1.5));
            assert_eq!(bounded_particle_count(g.node(id).unwrap(),key,max),2);
            g.node_mut(id).unwrap().parameters.remove(key);
            assert_eq!(node_safety_profile(g.node(id).unwrap()).unwrap().0,max_cost);
            g.disconnect_input(palette,0);
            g.remove(id).unwrap();
        }
    }

    #[test]
    fn output_aware_dead_spatial_background_preserves_authored_resource_graph(){
        use crate::maker_compiler::{self as compiler,resources,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let ring=g.add("screenshaver.geometry.sdf_twisted_ring",[0.0;2]).unwrap();
        let msi=g.add(compiler::MULTI_SURFACE_ID,[0.0;2]).unwrap();
        let fiber=g.add("screenshaver.fields.fiber_optic_splay_2d",[0.0;2]).unwrap();
        let mosaic=g.add("screenshaver.patterns.mosaic_tiling_field_2d",[0.0;2]).unwrap();
        let spectral=g.add("screenshaver.optics.spectral_thin_film_interference_response",[0.0;2]).unwrap();
        performance_wire(&mut g,ring,"distance",msi,"field");
        performance_wire(&mut g,mosaic,"rgb_buffer",fiber,"tip_buffer");
        performance_wire(&mut g,fiber,"color",msi,"background");
        performance_wire(&mut g,msi,"first_normal",spectral,"normal");
        performance_wire(&mut g,spectral,"color",out,"color");
        assert!(resources::active(&g));
        let record=crate::deconstruct_shader::export_comment(&g).unwrap();
        let revision=g.revision;
        let projection=compiler::output_aware_graph(&g);
        assert!(!resources::active(&projection));
        assert!(compiler::multi_surface_first_hit(&projection,msi));
        assert!(!projection.output_reachable_ids().contains(&fiber));
        assert!(!projection.output_reachable_ids().contains(&mosaic));
        let source=compiler::fragment_source_for_file_export(&g,"",ExportFormat::Native).unwrap();
        assert!(source.contains("Maker output-aware first-hit-only"));
        assert!(source.contains(&record));
        assert!(!source.contains("Screenshaver-Multipass-v1:"));
        assert!(!source.contains("maker_fiber_"));
        assert_eq!(safety_work(&g).unwrap().0,safety_work(&projection).unwrap().0);
        assert!(!safety_work(&g).unwrap().1.iter().any(|(id,_,_)|*id==fiber || *id==mosaic));
        assert_eq!(g.revision,revision);
        assert_eq!(crate::deconstruct_shader::export_comment(&g).unwrap(),record);
        assert!(compiler::fragment_source_for_file_export(&g,"",ExportFormat::Shadertoy).is_err());
        // The same authored buffer is useful again when the background can be seen.
        let blend=g.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
        performance_wire(&mut g,spectral,"color",blend,"color_a");
        performance_wire(&mut g,fiber,"color",blend,"color_b");
        performance_wire(&mut g,blend,"color",out,"color");
        assert!(matches!(compiler::output_aware_graph(&g),std::borrow::Cow::Borrowed(_)));
        assert!(compiler::fragment_source(&g).unwrap().contains("Screenshaver-Multipass-v1:"));
        g.connect(msi,0,out,0).unwrap();
        assert!(matches!(compiler::output_aware_graph(&g),std::borrow::Cow::Borrowed(_)));
        assert!(compiler::fragment_source(&g).unwrap().contains("Screenshaver-Multipass-v1:"));
    }

    #[test]
    fn spatial_zero_motion_default_clock_preserves_wired_time_and_live_controls(){
        use crate::maker_compiler::{self as compiler,ExportFormat};
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let web=g.add("screenshaver.geometry.modular_cardioid_web_2d",[0.0;2]).unwrap();
        let comb=g.add("screenshaver.coordinates.marbling_tine_and_comb_warp_2d",[0.0;2]).unwrap();
        let warp=g.add("screenshaver.coordinates.vector_coordinate_displacement_2d",[0.0;2]).unwrap();
        performance_wire(&mut g,web,"rgb_buffer",warp,"source_rgb_buffer");
        performance_wire(&mut g,comb,"displacement",warp,"displacement");
        performance_wire(&mut g,warp,"warped_rgb_buffer",out,"rgb_buffer");
        let native=compiler::fragment_source_for_file_export(&g,"",ExportFormat::Native).unwrap();
        let manifest:serde_json::Value=serde_json::from_str(native.lines().find_map(|s|s.strip_prefix("// Screenshaver-Multipass-v1: ")).unwrap()).unwrap();
        let first=manifest["buffers"][0]["source"].as_str().unwrap();
        let second=manifest["buffers"][1]["source"].as_str().unwrap();
        assert!(first.contains(&format!("((u_n{web}_sweep==0.0 && u_n{web}_offset_speed==0.0 && u_n{web}_spin==0.0)?0.0:u_time)")));
        assert!(second.contains(&format!("(u_n{comb}_speed==0.0?0.0:u_time)")));
        // The same clock expression is conditional, never a frozen parameter snapshot.
        g.node_mut(web).unwrap().parameters.insert("spin".into(),serde_json::json!(-12.0));
        g.node_mut(comb).unwrap().parameters.insert("speed".into(),serde_json::json!(0.5));
        let changed=compiler::fragment_source(&g).unwrap();
        assert!(changed.contains(&format!("u_n{web}_spin = -1.2e1")));
        assert!(changed.contains(&format!("u_n{comb}_speed = 5e-1")));
        // Use a real upstream float output: connected time must bypass the default.
        let value=g.add("screenshaver.geometry.modular_cardioid_web_2d",[0.0;2]).unwrap();
        performance_wire(&mut g,value,"distance",web,"time");
        performance_wire(&mut g,value,"distance",comb,"time");
        let wired=compiler::fragment_source(&g).unwrap();
        assert!(!wired.contains(&format!("u_n{web}_spin==0.0)?0.0:u_time")));
        assert!(!wired.contains(&format!("u_n{comb}_speed==0.0?0.0:u_time")));
    }

    // Optional reproduction using an actual export's topology and exact numeric
    // constants. It is test-only and is not a shader-import feature.
    fn performance_export_graph(source:&str)->Graph{
        let _=crate::maker_library::initialize();
        let record:serde_json::Value=serde_json::from_str(source.lines().find_map(|s|s.strip_prefix("// Screenshaver-Maker-Graph-v1: ")).unwrap()).unwrap();
        let manifest:serde_json::Value=serde_json::from_str(source.lines().find_map(|s|s.strip_prefix("// Screenshaver-Multipass-v1: ")).unwrap()).unwrap();
        let mut g=Graph::blank();let mut mapping=std::collections::HashMap::new();
        let out=g.nodes[0].id;
        for n in record["nodes"].as_array().unwrap(){
            let id=n["id"].as_u64().unwrap();let module=n["module_id"].as_str().unwrap();
            mapping.insert(id,if module=="screenshaver.output.color"{out}else{g.add(module,[0.0;2]).unwrap()});
        }
        for c in record["connections"].as_array().unwrap(){
            let from=&c["from"];let to=&c["to"];
            performance_wire(&mut g,mapping[&from["node"].as_u64().unwrap()],from["id"].as_str().unwrap(),
                mapping[&to["node"].as_u64().unwrap()],to["id"].as_str().unwrap());
        }
        let stages=std::iter::once(source).chain(manifest["buffers"].as_array().unwrap().iter().filter_map(|s|s["source"].as_str()));
        for stage in stages{
            for line in stage.lines(){
                let Some(rest)=line.strip_prefix("const float u_n").or_else(||line.strip_prefix("const vec3 u_n")) else{continue};
                let (name,value)=rest.split_once(" = ").unwrap();
                let (id,key)=name.split_once('_').unwrap();
                let id=id.parse::<u64>().unwrap();
                let Some(&target)=mapping.get(&id) else{continue};
                let v=value.trim_end_matches(';');
                let val=if let Some(vec)=v.strip_prefix("vec3(").and_then(|v|v.strip_suffix(')')){
                    serde_json::json!(vec.split(',').map(|v|v.parse::<f32>().unwrap()).collect::<Vec<_>>())
                }else{serde_json::json!(v.parse::<f32>().unwrap())};
                g.node_mut(target).unwrap().parameters.insert(key.to_owned(),val);
            }
        }
        g
    }

    #[test]
    #[ignore = "requires OpenGL and MAKER_LATEST_PERFORMANCE_FIXTURES with supplied exports"]
    fn output_aware_reported_performance_exports_match_pixels(){
        use crate::maker_compiler::{self as compiler,ExportFormat};
        let dir=std::env::var_os("MAKER_LATEST_PERFORMANCE_FIXTURES").expect("fixture directory");
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Output-aware performance regression",16,16).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();gl::load_with(|s|video.gl_get_proc_address(s) as *const _);
        let vert="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        unsafe{
            let(mut vao,mut fbo,mut tex)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
            for i in [15,16,17]{
                let name=format!("Performance{i}.glsl");
                let source=std::fs::read_to_string(std::path::Path::new(&dir).join(&name)).unwrap();
                let g=performance_export_graph(&source);
                let new_source=compiler::fragment_source_for_file_export(&g,"Test",ExportFormat::Native).unwrap();
                let (pa,mut a)=crate::compile_shader::multipass::build(vert,&source).unwrap();
                let (pb,mut b)=crate::compile_shader::multipass::build(vert,&new_source).unwrap();
                assert_eq!(b.is_none(),i==17);
                for (w,h) in [(192,108),(384,216),(640,360)]{
                    gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
                    gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA8 as i32,w,h,0,gl::RGBA,gl::UNSIGNED_BYTE,std::ptr::null());
                    gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);
                    gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
                    assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
                    gl::BindTexture(gl::TEXTURE_2D,0);
                    let draw=|p:u32,r:&mut Option<crate::compile_shader::multipass::Runtime>,t:f32|{
                        gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::Viewport(0,0,w,h);
                        for ch in 0..4{gl::ActiveTexture(gl::TEXTURE0+ch);gl::BindTexture(gl::TEXTURE_2D,0);}
                        gl::Finish();let start=std::time::Instant::now();
                        if let Some(rt)=r{rt.draw(p,(w,h),t).unwrap();}else{
                            gl::UseProgram(p);
                            gl::Uniform3f(gl::GetUniformLocation(p,b"iResolution\0".as_ptr().cast()),w as f32,h as f32,1.0);
                            gl::Uniform1f(gl::GetUniformLocation(p,b"iTime\0".as_ptr().cast()),t);
                            gl::DrawArrays(gl::TRIANGLES,0,3);
                        }
                        gl::Finish();let ms=start.elapsed().as_secs_f64()*1000.0;
                        let mut pixels=vec![0u8;(w*h*4)as usize];
                        gl::ReadPixels(0,0,w,h,gl::RGBA,gl::UNSIGNED_BYTE,pixels.as_mut_ptr().cast());
                        (ms,pixels)
                    };
                    let mut before=Vec::new();let mut after=Vec::new();
                    for (index,t) in [0.0,2.0,5.0,6.0,1.0,3.0].into_iter().enumerate(){
                        let (ma,old)=draw(pa,&mut a,t);let (mb,new)=draw(pb,&mut b,t);
                        let changed=old.iter().zip(&new).filter(|(x,y)|x!=y).count();
                        let max=old.iter().zip(&new).map(|(x,y)|x.abs_diff(*y)).max().unwrap();
                        assert_eq!(changed,0,"{name} {w}x{h} t={t}: {changed} changed bytes, max delta {max}");
                        if i==15{
                            assert_eq!(b.as_ref().unwrap().populated_spatial_cache(),index==0||index==4);
                        }
                        if matches!(index,1|2|3|5){before.push(ma);after.push(mb);}
                    }
                    before.sort_by(f64::total_cmp);after.sort_by(f64::total_cmp);
                    eprintln!("[LATEST PERFORMANCE] {name} {w}x{h} before={:.3}ms after={:.3}ms exact_pixels=yes",(before[1]+before[2])*0.5,(after[1]+after[2])*0.5);
                }
                gl::DeleteProgram(pa);gl::DeleteProgram(pb);
            }
            gl::DeleteFramebuffers(1,&fbo);gl::DeleteTextures(1,&tex);gl::DeleteVertexArrays(1,&vao);
        }
    }

    #[test]
    fn output_aware_stored_capture_keeps_full_material_path(){
        use crate::maker_compiler::{self as compiler,resources::{self,Direction}};
        let (mut g,_,msi,_,particles,spectral)=output_aware_performance_graph(false);
        let out=g.nodes[0].id;
        let sm=g.node(spectral).unwrap().definition();
        let om=g.node(out).unwrap().definition();
        let ports=(0..g.node(spectral).unwrap().output_count()).filter_map(|i|resources::port_at(sm,Direction::Output,i).map(|p|(i,p)));
        let mut compatible=None;
        for (i,_) in ports{
            for j in 1..g.node(out).unwrap().input_count(){
                if resources::port_at(om,Direction::Input,j).is_none(){continue}
                let mut trial=g.clone();trial.disconnect_input(out,0);
                if trial.connect(spectral,i,out,j).is_ok() && resources::active(&trial){compatible=Some(trial);break}
            }
            if compatible.is_some(){break}
        }
        g=compatible.expect("spectral stored RGB output to terminal");
        assert!(!compiler::multi_surface_first_hit(&g,msi));
        assert!(matches!(compiler::output_aware_graph(&g),std::borrow::Cow::Borrowed(_)));
        assert!(g.output_reachable_ids().contains(&particles));
    }

    #[test]
    fn simulation_batch2_multi_surface_samples_material_fields() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let output=graph.nodes[0].id;
        let sphere=graph.add("screenshaver.geometry.sdf_sphere",[0.0;2]).unwrap();
        let color=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        graph.connect(sphere,0,color,0).unwrap();
        let integrator=graph.add(crate::maker_compiler::MULTI_SURFACE_ID,[0.0;2]).unwrap();
        graph.connect(sphere,0,integrator,0).unwrap();
        graph.connect(color,0,integrator,1).unwrap();
        graph.connect(integrator,0,output,0).unwrap();
        let source=crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_callable_{sphere}_0(p)")));
        assert!(source.contains(&format!("maker_callable_{color}_0(p)")));
        assert!(source.contains(&format!("maker_msi_{integrator}_eval(")));
        assert!(!source.contains("MAKER_MSI_"));
        assert!(!source.contains(&format!("float v{sphere}_p0=")));
        let (_,field,materials)=multi_surface_work_profile(&graph,graph.node(integrator).unwrap()).unwrap();
        let (_,detail)=safety_work(&graph).unwrap();
        assert!(detail.iter().any(|(id,count,_)|*id==sphere && *count>=field));
        assert!(detail.iter().any(|(id,count,_)|*id==color && *count>=materials));
        for format in crate::maker_compiler::ExportFormat::ALL {
            assert!(crate::maker_compiler::fragment_source_for_export(&graph,"",format).is_ok());
        }
    }

    #[test]
    fn simulation_batch2_defocus_captures_color_and_depth_then_resolves() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let output=graph.nodes[0].id;
        let sphere=graph.add("screenshaver.geometry.sdf_sphere",[0.0;2]).unwrap();
        let integrator=graph.add(crate::maker_compiler::MULTI_SURFACE_ID,[0.0;2]).unwrap();
        graph.connect(sphere,0,integrator,0).unwrap();
        let defocus=graph.add(crate::maker_compiler::DEFOCUS_ID,[0.0;2]).unwrap();
        graph.connect(integrator,0,defocus,0).unwrap();
        graph.connect(integrator,1,defocus,1).unwrap();
        graph.connect(defocus,0,output,0).unwrap();
        assert!(crate::maker_compiler::is_multipass_module(crate::maker_compiler::DEFOCUS_ID));
        assert!(!crate::maker_compiler::is_feedback_module(crate::maker_compiler::DEFOCUS_ID));
        let source=crate::maker_compiler::fragment_source(&graph).unwrap();
        let (image,manifest)=source.split_once("// Screenshaver-Multipass-v1: ").unwrap();
        let m:serde_json::Value=serde_json::from_str(manifest).unwrap();
        assert_eq!(m["buffers"].as_array().unwrap().len(),1);
        assert!(m["buffers"][0].get("size").is_none());
        assert_eq!(m["buffers"][0]["channels"],serde_json::json!([null,null,null,null]));
        assert_eq!(m["image"][0],serde_json::json!({"buffer":0,"previous":false}));
        let scene=m["buffers"][0]["source"].as_str().unwrap();
        assert!(scene.contains(&format!("float maker_scene_depth=v{integrator}_p1;")));
        assert!(scene.contains(&format!("fragColor=vec4(clamp(v{integrator}_p0")));
        assert!(image.contains("maker_dof_resolve(iChannel0"));
        assert!(!image.contains("maker_msi_"));
        let bytes=crate::maker_compiler::export_file(&graph,"",crate::maker_compiler::ExportFormat::Shadertoy).unwrap();
        let mut zip=zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        assert!(zip.by_name("Buffer_A.glsl").is_ok());
        assert!(zip.by_name("Image.glsl").is_ok());
        assert!(crate::maker_compiler::fragment_source_for_export(&graph,"",crate::maker_compiler::ExportFormat::Isf).is_err());
        assert!(crate::maker_compiler::fragment_source_for_export(&graph,"",crate::maker_compiler::ExportFormat::Sandbox).is_err());
        let feedback=graph.add("screenshaver.fields.competitive_cellular_automaton_field_2d",[0.0;2]).unwrap();
        graph.connect(feedback,0,defocus,0).unwrap();
        assert!(crate::maker_compiler::validate_defocus_graph(&graph).is_err());
        assert!(crate::maker_compiler::fragment_source(&graph).is_err());
    }

    #[test]
    fn simulation_batch1_feedback_registers_and_exports() {
        let _=crate::maker_library::initialize();
        for (module,constant) in [
            ("screenshaver.fields.competitive_cellular_automaton_field_2d","CA_GRID"),
            ("screenshaver.fields.phase_separation_coarsening_field_2d","PS_GRID"),
        ] {
            assert!(crate::maker_compiler::is_feedback_module(module));
            let mut graph=Graph::blank();
            let output=graph.nodes[0].id;
            let sim=graph.add(module,[0.0;2]).unwrap();
            graph.connect(sim,0,output,0).unwrap();
            candidate_admission(&graph).unwrap();
            let shader=crate::maker_compiler::fragment_source(&graph).unwrap();
            let (_,manifest)=shader.split_once("// Screenshaver-Multipass-v1: ").unwrap();
            let m:serde_json::Value=serde_json::from_str(manifest).unwrap();
            assert_eq!(m["buffers"].as_array().unwrap().len(),1);
            assert_eq!(m["buffers"][0]["size"],serde_json::json!([128,128]));
            assert_eq!(m["buffers"][0]["channels"][0]["previous"],true);
            assert_eq!(m["image"][0]["buffer"],0);
            assert!(m["buffers"][0]["source"].as_str().unwrap().contains(constant));
            let bytes=crate::maker_compiler::export_file(&graph,"",crate::maker_compiler::ExportFormat::Shadertoy).unwrap();
            let mut zip=zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
            assert!(zip.by_name("Buffer_A.glsl").is_ok());
            assert!(zip.by_name("Image.glsl").is_ok());
            assert!(crate::maker_compiler::fragment_source_for_export(&graph,"",crate::maker_compiler::ExportFormat::Isf).is_err());
            assert!(crate::maker_compiler::fragment_source_for_export(&graph,"",crate::maker_compiler::ExportFormat::Sandbox).is_err());
        }
    }

    #[test]
    fn simulation_batch1_preserves_original_inversion_port_and_companion() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let output=graph.nodes[0].id;
        let old=graph.add("screenshaver.coordinates.iterative_inversion_fold_3d",[0.0;2]).unwrap();
        let new=graph.add("screenshaver.coordinates.iterative_inversion_orbit_statistics_3d",[0.0;2]).unwrap();
        assert_eq!(graph.node(old).unwrap().output_port(3).unwrap().ty,"field3d");
        assert_eq!(graph.node(new).unwrap().output_port(7).unwrap().ty,"field3d");
        for p in 0..3 {
            assert_eq!(graph.node(old).unwrap().output_port(p).unwrap().id,graph.node(new).unwrap().output_port(p).unwrap().id);
        }
        // Orbit radii are scalar; use a palette to produce the terminal vec3 color.
        let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
        graph.connect(new,3,palette,0).unwrap();
        graph.connect(palette,0,output,0).unwrap();
        assert!(crate::maker_compiler::fragment_source(&graph).unwrap().contains("maker_invstats_eval"));
        assert!(safety_work(&graph).is_ok());
    }

    #[test]
    fn differential_growth_feedback_manifests_and_exports() {
        let _ = crate::maker_library::initialize();
        for module in [
            "screenshaver.geometry.differential_growth_curve_field_2d",
            "screenshaver.geometry.differential_growth_curve_field_3d",
        ] {
            let mut graph = Graph::blank();
            let output = graph.nodes[0].id;
            let growth = graph.add(module, [0.0; 2]).unwrap();
            graph.connect(growth, 1, output, 0).unwrap();
            candidate_admission(&graph).unwrap();
            let shader = crate::maker_compiler::fragment_source(&graph).unwrap();
            let (_, manifest) = shader.split_once("// Screenshaver-Multipass-v1: ").unwrap();
            let manifest: serde_json::Value = serde_json::from_str(manifest).unwrap();
            assert_eq!(manifest["buffers"].as_array().unwrap().len(), 1);
            assert_eq!(manifest["buffers"][0]["size"], serde_json::json!([16, 13]));
            assert_eq!(manifest["buffers"][0]["channels"][0]["previous"], true);
            assert_eq!(manifest["image"][0]["buffer"], 0);
            let archive = crate::maker_compiler::export_file(&graph, "",
                crate::maker_compiler::ExportFormat::Shadertoy).unwrap();
            let mut zip = zip::ZipArchive::new(std::io::Cursor::new(archive)).unwrap();
            assert!(zip.by_name("Buffer_A.glsl").is_ok());
            assert!(zip.by_name("Image.glsl").is_ok());
            assert!(crate::maker_compiler::fragment_source_for_export(&graph, "",
                crate::maker_compiler::ExportFormat::Isf).is_err());
        }
    }

    #[test]
    fn differential_growth_tube_compiles_as_callable_distance() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let output = graph.nodes[0].id;
        let tube = graph.add("screenshaver.geometry.differential_growth_curve_field_3d", [0.0; 2]).unwrap();
        let march = graph.add("screenshaver.fields.sdf_raymarch", [0.0; 2]).unwrap();
        graph.connect(tube, 0, march, 0).unwrap();
        graph.connect(march, 0, output, 0).unwrap();
        let shader = crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(shader.contains(&format!("maker_callable_{tube}_0")));
        assert!(shader.contains("maker_dgc3_eval"));
        assert!(crate::compile_shader::multipass::has_marker(&shader));
        // Keep the existing discovery budget; the direct Color preview is cheaper.
        assert!(candidate_admission(&graph).is_err());
    }

    #[test]
    fn persistent_trail_compiles_connected_source_into_buffer_a() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let output = graph.nodes[0].id;
        let source = graph.add("screenshaver.color.angular_wave_background", [0.0; 2]).unwrap();
        let trail = graph.add("screenshaver.compositing.persistent_trail_accumulation_2d", [0.0; 2]).unwrap();
        graph.connect(source, 0, trail, 0).unwrap();
        graph.connect(trail, 0, output, 0).unwrap();
        let shader = crate::maker_compiler::fragment_source(&graph).unwrap();
        let (image, manifest) = shader.split_once("// Screenshaver-Multipass-v1: ").unwrap();
        let manifest: serde_json::Value = serde_json::from_str(manifest).unwrap();
        let emitter = manifest["buffers"][0]["source"].as_str().unwrap();
        assert!(emitter.contains(&format!("vec3 v{source}_p0")));
        assert!(!image.contains(&format!("vec3 v{source}_p0")));
        assert_eq!(manifest["buffers"][1]["channels"][1]["previous"], true);
        assert_eq!(manifest["image"][0]["buffer"], 1);
    }

    #[test]
    fn bouncing_text_edits_change_only_numeric_glyph_data() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let out = graph.nodes[0].id;
        let text = graph.add("screenshaver.geometry.bouncing_text_block_3d", [0.0; 2]).unwrap();
        graph.connect(text, 0, out, 0).unwrap();
        rendering_admission_with_limit(&graph, 1280, 720, MAX_FRAME_WORK).unwrap();
        assert_eq!(graph.node(text).unwrap().parameters["text"], "Hello, World!");
        let original = crate::maker_compiler::fragment_source(&graph).unwrap();
        let replacement = "Orbit 42 <tag>";
        graph.node_mut(text).unwrap().parameters.insert("text".into(), serde_json::json!(replacement));
        let edited = crate::maker_compiler::fragment_source(&graph).unwrap();
        assert_ne!(edited, original);
        assert!(!edited.contains(replacement));
        assert!(edited.contains("const uint text_block_mask_"));
    }

    #[test]
    fn radiolarian_ray_march_has_a_bounded_preview_profile() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let output = graph.nodes[0].id;
        let shell = graph.add("screenshaver.geometry.radiolarian_shell_3d", [0.0; 2]).unwrap();
        let march = graph.add("screenshaver.fields.sdf_raymarch", [0.0; 2]).unwrap();
        graph.connect(shell, 0, march, 0).unwrap();
        graph.connect(march, 0, output, 0).unwrap();

        let (work, limit) = adaptive_preview_work(&graph).unwrap();
        assert!(work >= 768 * 1024);
        assert_eq!(limit, MAX_FRAME_WORK);
        rendering_admission_with_limit(&graph, 24, 24, limit).unwrap();
        assert!(rendering_admission_with_limit(&graph, 192, 108, limit).is_err());
    }

    #[test]
    fn lit_fog_compiles_with_optional_shadow_field() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let density = graph.add("screenshaver.fields.modulated_spherical_shell_density_field_3d", [0.0; 2]).unwrap();
        let sphere = graph.add("screenshaver.geometry.sdf_sphere", [0.0; 2]).unwrap();
        let fog = graph.add(LIT_VOLUMETRIC_FOG, [0.0; 2]).unwrap();
        let output = graph.nodes.iter().find(|node| node.definition().terminal).unwrap().id;
        let density_port = graph.node(density).unwrap().definition().outputs.len();
        let shadow_port = graph.node(sphere).unwrap().definition().outputs.len();
        graph.connect(density, density_port, fog, 0).unwrap();
        graph.connect(fog, 0, output, 0).unwrap();
        let without_shadow = crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(without_shadow.contains("if (false)"));
        assert!(without_shadow.contains(&format!("maker_lit_fog_{fog}_integrate")));
        graph.connect(sphere, shadow_port, fog, 1).unwrap();
        let with_shadow = crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(with_shadow.contains("if (true)"));
        assert!(with_shadow.contains(&format!("maker_callable_{sphere}_0(position)")));
        assert!(graph_preflight(&graph).is_err());
    }

    #[test]
    fn fractured_dielectric_compiles_with_callable_glass() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let glass = graph.add("screenshaver.geometry.sdf_sphere", [0.0; 2]).unwrap();
        let background = graph.add("screenshaver.color.angular_wave_background", [0.0; 2]).unwrap();
        let tracer = graph.add(FRACTURED_DIELECTRIC, [0.0; 2]).unwrap();
        let output = graph.nodes.iter().find(|node| node.definition().terminal).unwrap().id;
        let glass_port = graph.node(glass).unwrap().definition().outputs.len();
        graph.connect(glass, glass_port, tracer, 0).unwrap();
        graph.connect(background, 0, tracer, 1).unwrap();
        graph.connect(tracer, 0, output, 0).unwrap();
        let source = crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(source.contains(&format!("maker_fracture_{tracer}_render(maker_uv)")));
        assert!(source.contains(&format!("maker_callable_{glass}_0(position)")));
        assert!(source.contains(&format!("maker_callable_{background}_0(direction)")));
        assert!(graph_preflight(&graph).is_err());
    }

    #[test]
    fn gravitational_bending_compiles_default_and_connected_camera() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let background = graph.add("screenshaver.color.angular_wave_background", [0.0; 2]).unwrap();
        let lens = graph.add(GRAVITATIONAL_BENDING, [0.0; 2]).unwrap();
        let output = graph.nodes.iter().find(|node| node.definition().terminal).unwrap().id;
        graph.connect(background, 0, lens, 0).unwrap();
        graph.connect(lens, 0, output, 0).unwrap();
        let default_camera = crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(default_camera.contains(&format!("maker_gravity_{lens}_trace(vec3(0.0,0.0,u_n{lens}_camera_z)")));
        assert!(default_camera.contains(&format!("maker_callable_{background}_0(sample_direction)")));
        assert!(graph_preflight(&graph).is_err());
        // Use type-compatible values to exercise the external camera wiring.
        graph.connect(background, 0, lens, 1).unwrap();
        graph.connect(background, 0, lens, 2).unwrap();
        let connected_camera = crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(connected_camera.contains(&format!("maker_gravity_{lens}_trace(v{background}_p0,v{background}_p0,")));
    }

    #[test]
    fn internal_reflection_compiles_with_optional_edge_field() {
        let _ = crate::maker_library::initialize();
        let mut graph = Graph::blank();
        let sphere = graph.add("screenshaver.geometry.sdf_sphere", [0.0; 2]).unwrap();
        let background = graph.add("screenshaver.color.angular_wave_background", [0.0; 2]).unwrap();
        let tracer = graph.add(INTERNAL_REFLECTION, [0.0; 2]).unwrap();
        let sphere_callable = graph.node(sphere).unwrap().definition().outputs.len();
        let output = graph.nodes.iter().find(|node| node.definition().terminal).unwrap().id;
        graph.connect(sphere, sphere_callable, tracer, 0).unwrap();
        graph.connect(background, 0, tracer, 1).unwrap();
        graph.connect(tracer, 0, output, 0).unwrap();
        let without_edge = crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(without_edge.contains("false &&"));
        assert!(graph_preflight(&graph).is_err());
        graph.connect(sphere, sphere_callable, tracer, 2).unwrap();
        let with_edge = crate::maker_compiler::fragment_source(&graph).unwrap();
        assert!(with_edge.contains("true &&"));
        assert!(with_edge.contains(&format!("u_n{}_ior", tracer)));
        assert!(with_edge.contains(&format!("maker_glass_{}_render", tracer)));
    }

    #[test]
    fn unconnected_normal_position_is_deprioritized_not_rejected() {
        let _ = crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let sphere=graph.add("screenshaver.geometry.sdf_sphere",[0.0,0.0]).unwrap();
        let normal=graph.add("screenshaver.geometry.sdf_normal_estimation",[0.0,0.0]).unwrap();
        let source=graph.node(sphere).unwrap();
        let callable=source.definition().outputs.len();
        let normal_node=graph.node(normal).unwrap();
        let field=normal_node.definition().inputs.iter().position(|p|p.ty=="field3d").unwrap();
        graph.connect(sphere,callable,normal,field).unwrap();
        // Structural penalty is independent of whether the graph is renderable.
        // The normal still has its documented vec3(0.0) default.
        assert_eq!(callable_sampling_penalty(&graph),0); // not on output path
        let output=graph.nodes.iter().find(|n|n.definition().terminal).unwrap().id;
        graph.connect(normal,0,output,0).unwrap();
        assert_eq!(callable_sampling_penalty(&graph),40);
        assert!(graph.validate_renderable().is_ok());
    }
}

#[cfg(test)]
mod discovery_yield_regression {
    use super::*;

    #[test]
    fn empty_batches_pause_on_third_and_restart_has_fresh_allowance(){
        let mut guard=DiscoveryYieldGuard::default();
        // CPU-selected zero or GPU errors: neither counter increases.
        assert!(!guard.completed_batch(0,0));
        assert!(!guard.completed_batch(0,0));
        assert!(guard.completed_batch(0,0));
        assert_eq!(guard.consecutive_empty,3);
        let mut restarted=DiscoveryYieldGuard::default();
        assert!(!restarted.completed_batch(0,0));
    }

    #[test]
    fn uniform_renders_do_not_count_as_progress(){
        let mut guard=DiscoveryYieldGuard::default();
        assert!(!guard.completed_batch(12,12));
        assert!(!guard.completed_batch(27,27));
        assert!(guard.completed_batch(32,32));
    }

    #[test]
    fn usable_thumbnail_resets_streak_across_automatic_batches(){
        let mut guard=DiscoveryYieldGuard::default();
        assert!(!guard.completed_batch(10,10));
        assert!(!guard.completed_batch(20,20));
        // Copy into the next ConnectionSearch, as automatic continuation does.
        let mut next=guard;
        assert!(!next.completed_batch(30,29));
        assert_eq!(next.consecutive_empty,0);
        assert_eq!(next.last_usable,1);
        assert!(!next.completed_batch(30,29));
        assert!(!next.completed_batch(40,39));
        assert!(next.completed_batch(40,39));
    }

    #[test]
    fn productive_batches_at_gallery_capacity_never_trigger_yield_pause(){
        let mut guard=DiscoveryYieldGuard::default();
        for batch in 1..=10 {
            assert!(!guard.completed_batch(500+batch*32,batch*31));
            assert_eq!(guard.consecutive_empty,0);
        }
    }
}

#[cfg(test)]
mod safety_estimator_regression {
    use super::*;
    #[test]
    fn fold_cost_preserves_maximum_and_tracks_glsl_rounding(){
        assert_eq!(fold_iteration_work(Some(6.0)),4416);
        assert_eq!(fold_iteration_work(Some(24.0)),15360);
        assert_eq!(fold_iteration_work(Some(5.5)),4416);
        assert_eq!(fold_iteration_work(Some(-1.0)),1376);
        assert_eq!(fold_iteration_work(Some(100.0)),15360);
        assert_eq!(fold_iteration_work(None),15360);
        assert_eq!(fold_iteration_work(Some(f64::NAN)),15360);
    }
}


// A read-only traffic-light scale shared by every live preview path.
// Its thresholds mirror Maker's existing 8 ms pacing and 16 ms soft
// recovery thresholds. The marker caps at 32 ms; the number never does.
const LIVE_GPU_GREEN:egui::Color32=egui::Color32::from_rgb(55,205,105);
const LIVE_GPU_YELLOW:egui::Color32=egui::Color32::from_rgb(235,193,56);
const LIVE_GPU_RED:egui::Color32=egui::Color32::from_rgb(238,80,76);
const LIVE_GPU_NEUTRAL:egui::Color32=egui::Color32::from_gray(145);
fn live_gpu_meter_position(ms:f64)->f32{(ms/32.0).clamp(0.0,1.0) as f32}
fn live_gpu_meter_color(ms:f64)->egui::Color32{
    if ms<8.0{LIVE_GPU_GREEN}else if ms<16.0{LIVE_GPU_YELLOW}else{LIVE_GPU_RED}
}
fn live_gpu_meter_label(ms:Option<f64>)->String{
    let value=ms.map_or_else(||"—".to_owned(),|ms|format!("{ms:.2}"));
    maker_text("maker.preview.gauge.label","GPU {ms} ms/frame").replace("{ms}",&value)
}
fn live_gpu_meter_tooltip(sample:Option<(f64,(i32,i32))>)->String{
    let help=maker_text("maker.preview.gauge.help",
        "Measured GPU time per rendered frame (not FPS). Green: below 8 ms; yellow: 8 to below 16 ms; red: 16 ms or more.");
    let detail=match sample{
        Some((_,(w,h)))=>maker_text("maker.preview.gauge.size","Render resolution: {width} × {height} px.")
            .replace("{width}",&w.to_string()).replace("{height}",&h.to_string()),
        None=>maker_text("maker.preview.gauge.unavailable",
            "No current GPU timing. Waiting for a completed live frame or rendering is paused."),
    };
    format!("{help}\n{detail}")
}
fn live_gpu_meter(ui:&mut egui::Ui,sample:Option<(f64,(i32,i32))>)->egui::Response{
    let ms=sample.map(|(ms,_)|ms);
    let font=egui::TextStyle::Monospace.resolve(ui.style());
    let label=ui.painter().layout_no_wrap(live_gpu_meter_label(ms),font.clone(),
        ms.map_or(LIVE_GPU_NEUTRAL,live_gpu_meter_color));
    // Reserve width for the number so small timing changes don't move the bar.
    let nominal=ui.painter().layout_no_wrap(live_gpu_meter_label(Some(250.0)),font,LIVE_GPU_NEUTRAL);
    let label_width=label.size().x.max(nominal.size().x);
    let available=ui.available_width().max(0.0);
    let track_width=(available-label_width-8.0).clamp(0.0,124.0);
    let gap=if track_width>=14.0{8.0}else{0.0};
    let track_width=if gap>0.0{track_width}else{0.0};
    let width=(track_width+gap+label_width).min(available);
    let (rect,response)=ui.allocate_exact_size(
        egui::vec2(width,ui.spacing().interact_size.y.max(label.size().y)),
        egui::Sense::hover());
    let painter=ui.painter().with_clip_rect(rect);
    if track_width>0.0{
        let track=egui::Rect::from_min_size(egui::pos2(rect.left(),rect.center().y-4.5),
            egui::vec2(track_width,9.0));
        if let Some(ms)=ms{
            for (lo,hi,color) in [(0.0,0.25,LIVE_GPU_GREEN),(0.25,0.5,LIVE_GPU_YELLOW),(0.5,1.0,LIVE_GPU_RED)]{
                painter.rect_filled(egui::Rect::from_min_max(
                    egui::pos2(track.left()+lo*track.width(),track.top()),
                    egui::pos2(track.left()+hi*track.width(),track.bottom())),0.0,color);
            }
            let x=(track.left()+track.width()*live_gpu_meter_position(ms))
                .clamp(track.left()+2.0,track.right()-2.0);
            let pointer=egui::Rect::from_center_size(egui::pos2(x,track.center().y),egui::vec2(4.0,15.0));
            painter.rect_filled(pointer,1.0,egui::Color32::BLACK);
            painter.rect_filled(pointer.shrink(1.0),0.0,egui::Color32::WHITE);
        }else{
            painter.rect_filled(track,1.0,egui::Color32::from_gray(65));
        }
    }
    painter.galley(egui::pos2((rect.right()-label.size().x).max(rect.left()),
        rect.center().y-label.size().y*0.5),label,egui::Color32::WHITE);
    response.on_hover_text(live_gpu_meter_tooltip(sample))
}
fn live_preview_header(ui:&mut egui::Ui,timing:Option<crate::maker_preview::LiveGpuFrame>){
    let sample=timing.map(|frame|(frame.ms,frame.size));
    let title=maker_text("maker.live_preview","Live Shader Preview");
    let title_width=ui.painter().layout_no_wrap(title.clone(),egui::TextStyle::Body.resolve(ui.style()),
        egui::Color32::WHITE).size().x+8.0;
    let value_width=ui.painter().layout_no_wrap(live_gpu_meter_label(Some(250.0)),
        egui::TextStyle::Monospace.resolve(ui.style()),egui::Color32::WHITE).size().x;
    // Preserve title and value on narrow windows; only wrap this header
    // when the available width cannot fit both plus a recognizable rail.
    if ui.available_width()>=title_width+value_width+64.0{
        ui.horizontal(|ui|{
            ui.strong(title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                live_gpu_meter(ui,sample);
            });
        });
    }else{
        ui.strong(title);
        ui.horizontal(|ui|{
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                live_gpu_meter(ui,sample);
            });
        });
    }
}

#[cfg(test)]
mod live_gpu_meter_tests{
    use super::*;
    #[test]
    fn performance_thresholds_and_saturated_pointer(){
        assert_eq!(live_gpu_meter_color(0.0),LIVE_GPU_GREEN);
        assert_eq!(live_gpu_meter_color(7.999),LIVE_GPU_GREEN);
        assert_eq!(live_gpu_meter_color(8.0),LIVE_GPU_YELLOW);
        assert_eq!(live_gpu_meter_color(15.999),LIVE_GPU_YELLOW);
        assert_eq!(live_gpu_meter_color(16.0),LIVE_GPU_RED);
        assert_eq!(live_gpu_meter_color(65.25),LIVE_GPU_RED);
        assert_eq!(live_gpu_meter_position(0.0),0.0);
        assert_eq!(live_gpu_meter_position(8.0),0.25);
        assert_eq!(live_gpu_meter_position(16.0),0.5);
        assert_eq!(live_gpu_meter_position(32.0),1.0);
        assert_eq!(live_gpu_meter_position(65.25),1.0);
        assert!(live_gpu_meter_label(Some(65.25)).contains("65.25"));
        assert!(live_gpu_meter_label(None).contains("—"));
        let help=live_gpu_meter_tooltip(Some((6.0,(960,540))));
        assert!(help.contains("960")&&help.contains("540"));
    }
    #[test]
    fn read_only_gauge_fits_both_full_and_narrow_layouts(){
        for (width,sample) in [(500.0,Some((7.25,(960,540)))),(170.0,Some((25.0,(640,360)))),(500.0,None)]{
            let ctx=egui::Context::default();
            let input=egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,egui::vec2(width,160.0))),..Default::default()};
            let _=ctx.run(input,|ctx|{
                egui::CentralPanel::default().show(ctx,|ui|{
                    let available=ui.available_width();
                    let response=live_gpu_meter(ui,sample);
                    assert!(response.rect.width()<=available+0.1);
                    assert!(!response.sense.senses_click()&&!response.sense.senses_drag());
                });
            });
        }
    }
}

fn maker_text(key: &str, english: &str) -> String {
    let text = crate::manage_localization::runtime_text(key);
    if text == format!("[{key}]") || text.is_empty() { english.to_owned() } else { text }
}



#[cfg(test)]
mod resource_thumbnail_diversity_tests{
    use super::*;
    #[test]
    fn all_current_families_are_classified_and_shortlist_prioritizes_novelty(){
        let _=maker_library::initialize();
        let mut base=Graph::blank();
        let out=base.nodes[0].id;
        let mut candidates=Vec::new();
        for (name,fixture) in maker_expanded_discovery::fixtures(){
            assert!(graph_has_current_discovery_resource(&fixture),"{name}");
            let mut ids=HashMap::from([(fixture.nodes[0].id,out)]);
            for n in fixture.nodes.iter().skip(1){
                ids.insert(n.id,base.add(&n.module_id,[0.;2]).unwrap());
            }
            let edges=fixture.connections.iter().map(|c|(ids[&c.from],c.from_port,ids[&c.to],c.to_port)).collect();
            candidates.push(CompactCandidate::from_edges(edges,&base,&std::collections::HashSet::new()));
        }
        assert!(candidates.iter().all(|c|!resource_composition(&base,c).1.is_empty()));
        assert!(!graph_has_current_discovery_resource(&base));
        let mut pool=vec![candidates[0].clone();20];pool.extend(candidates.iter().skip(1).cloned());
        let ranks:Vec<_>=(0..pool.len()).map(|i|(i as u32,i as u64,i)).collect();
        let selected=select_resource_gpu_indices(&base,&pool,&ranks,8,&mut ResourceDiversityHistory::default());
        assert_eq!(selected.len(),8);
        let signatures:std::collections::HashSet<_>=selected.iter().map(|&i|resource_composition(&base,&pool[i])).collect();
        assert_eq!(signatures.len(),8);
        assert!(selected.iter().filter(|&&i|i<20).count()<=1);
    }
    // Reproduce the reported imbalance using actual registered Tonal
    // Crosshatching module instances, not special-case production logic.
    #[test]
    fn tonal_crosshatching_dominance_is_bounded_across_batches(){
        let _=maker_library::initialize();
        const TONAL:&str="screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d";
        let mut base=Graph::blank();let out=base.nodes[0].id;
        let color=base.add("screenshaver.color.procedural_sine_rgb",[0.;2]).unwrap();
        let slot=|g:&Graph,n:NodeId,name:&str,input:bool|->usize{
            let node=g.node(n).unwrap();
            (0..if input{node.input_count()}else{node.output_count()}).find(|&p|
                (if input{node.input_port(p)}else{node.output_port(p)}).is_some_and(|p|p.id==name)).unwrap()
        };
        let rgb=slot(&base,color,"rgb_buffer",false);
        let mut pool=Vec::new();
        for _ in 0..82{
            let tonal=base.add(TONAL,[0.;2]).unwrap();
            let source=slot(&base,tonal,"source_rgb_buffer",true);
            let edges=vec![(color,rgb,tonal,source),(tonal,0,out,0)];
            pool.push(CompactCandidate::from_edges(edges,&base,&std::collections::HashSet::new()));
        }
        let alternative=maker_expanded_discovery::fixtures();
        for k in 0..24{
            let fixture=&alternative[k%alternative.len()].1;
            let mut ids=HashMap::from([(fixture.nodes[0].id,out)]);
            for n in fixture.nodes.iter().skip(1){ids.insert(n.id,base.add(&n.module_id,[0.;2]).unwrap());}
            let edges=fixture.connections.iter().map(|c|(ids[&c.from],c.from_port,ids[&c.to],c.to_port)).collect();
            pool.push(CompactCandidate::from_edges(edges,&base,&std::collections::HashSet::new()));
        }
        let profiles:Vec<_>=pool.iter().map(|c|resource_effect_profile(&base,&c.connections)).collect();
        assert!(profiles[..82].iter().all(|p|p.effects.iter().any(|id|id==TONAL)));
        assert!(profiles[82..].iter().all(|p|p.effects.iter().all(|id|id!=TONAL)));
        let ranks:Vec<_>=(0..pool.len()).map(|i|(i as u32,i as u64,i)).collect();
        let mut history=ResourceDiversityHistory::default();
        let first=select_resource_gpu_indices(&base,&pool,&ranks,32,&mut history);
        assert!(first.iter().filter(|&&i|i<82).count()<=RESOURCE_MODULE_BATCH_LIMIT);
        assert!(first.iter().filter(|&&i|i>=82).count()>=16);
        // Simulate a gallery receiving the same distribution repeatedly.
        // Palette/instance changes cannot increment a saturated effect count.
        let mut gallery:Vec<Vec<String>>=Vec::new();
        let mut next_tonal=0;let mut next_alternative=82;
        for k in 0..106{
            let i=if (k+1)*24/106>k*24/106{
                let i=next_alternative;next_alternative+=1;i
            }else{
                let i=next_tonal;next_tonal+=1;i
            };
            let counts=resource_effect_counts(gallery.iter());
            if saturated_resource_effect(&profiles[i].effects,&counts,resource_effect_limit(gallery.len())).is_none(){
                gallery.push(profiles[i].effects.clone());
            }
        }
        assert_eq!((next_tonal,next_alternative),(82,106));
        let counts=resource_effect_counts(gallery.iter());
        let tonal=counts.get(TONAL).copied().unwrap_or(0);
        assert!(tonal<=16 && tonal<gallery.len()/2,"gallery={} tonal={tonal}",gallery.len());
        // A saturated gallery module is excluded from *later* GPU jobs, even
        // if the current batch has an entirely different resource source.
        history.retained_count=106;
        history.retained_effects.insert(TONAL.to_owned(),16);
        let second=select_resource_gpu_indices(&base,&pool,&ranks,32,&mut history);
        assert!(!second.is_empty());
        assert!(second.iter().all(|&i|i>=82));
        // The rare alternatives survive a tight raw reservoir that is
        // intentionally flooded with instances of the dominant effect.
        let mut reservoir=ResourceReservoir::default();let mut raw=Vec::new();
        for (candidate,profile) in pool.iter().zip(&profiles){
            reservoir.offer(profile.reservoir_key(),candidate.clone(),&mut raw,16);
        }
        assert_eq!(raw.len(),16);
        let retained=raw.iter().map(|c|resource_effect_profile(&base,&c.connections)).collect::<Vec<_>>();
        assert!(retained.iter().filter(|p|p.effects.iter().any(|id|id==TONAL)).count()<=4);
        println!("TONAL_DOMINANCE simulated_input=82/106 shortlist={}/{} gallery={}/{} next_batch_tonal=0 reservoir_tonal={}/16",
            first.iter().filter(|&&i|i<82).count(),first.len(),tonal,gallery.len(),retained.iter().filter(|p|p.effects.iter().any(|id|id==TONAL)).count());
    }
    // A shared density source must not become a new identity just because
    // different downstream artistic stages or generic integrators render it.
    #[test]
    fn upstream_nebula_and_other_visual_sources_share_run_wide_coverage(){
        let _=maker_library::initialize();
        const NEBULA:&str="screenshaver.volumetrics.filamentary_nebula_density_field_3d";
        const INTEGRATORS:[&str;3]=[
            "screenshaver.fields.volume_density_ray_integrator",
            "screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d",
            "screenshaver.volumetrics.volumetric_local_light_integrator_3d"];
        const STYLES:[(&str,&str);3]=[
            ("screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d","source"),
            ("screenshaver.artistic_rendition.luminance_halftone","source_color"),
            ("screenshaver.artistic_rendition.watercolor_wash_pigment_granulation_2d","pigment")];
        fn slot(g:&Graph,n:NodeId,name:&str,input:bool)->usize{
            let node=g.node(n).unwrap();
            (0..if input{node.input_count()}else{node.output_count()}).find(|&p|
                (if input{node.input_port(p)}else{node.output_port(p)}).is_some_and(|p|p.id==name)).unwrap()
        }
        fn wire(g:&mut Graph,a:NodeId,op:&str,b:NodeId,ip:&str){
            let x=slot(g,a,op,false);let y=slot(g,b,ip,true);g.connect(a,x,b,y).unwrap();
        }
        let mut cases=Vec::new();
        for k in 0..18{
            let mut g=Graph::blank();let out=g.nodes[0].id;
            let n=g.add(NEBULA,[0.;2]).unwrap();
            let integrator=INTEGRATORS[k%3];let v=g.add(integrator,[0.;2]).unwrap();
            let (style,input)=STYLES[(k/3)%3];let s=g.add(style,[0.;2]).unwrap();
            wire(&mut g,n,"density_volume3d",v,"density_volume3d");
            wire(&mut g,v,"color",s,input);wire(&mut g,s,"color",out,"color");
            if k>=9{
                let blend=g.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();
                g.disconnect_input(out,0);wire(&mut g,s,"color",blend,"color_a");wire(&mut g,blend,"color",out,"color");
            }
            let _orphan=g.add("screenshaver.volumetrics.buoyant_smoke_plume_density_field_3d",[0.;2]).unwrap();
            assert!(graph_has_current_discovery_resource(&g));g.validate_renderable().unwrap();
            let profile=resource_effect_profile(&g,&g.connections);
            assert_eq!(profile.reservoir_key(),NEBULA);
            assert_eq!(profile.primary,style);
            assert_eq!(profile.effects.len(),2,"{:?}",profile.effects);
            assert!(profile.effects.iter().any(|id|id==NEBULA));
            assert!(profile.effects.iter().any(|id|id==style));
            // The legacy scalar/callable density path must count too.
            let mut legacy=g.clone();
            let input=slot(&legacy,v,"density_volume3d",true);
            legacy.disconnect_input(v,input);wire(&mut legacy,n,"density",v,"density");
            assert_eq!(resource_effect_profile(&legacy,&legacy.connections).effects,profile.effects);
            cases.push(g);
        }
        // Other actual registered resource families provide comparators.
        let alternatives=maker_expanded_discovery::fixtures();
        for k in 0..10{cases.push(alternatives[k%alternatives.len()].1.clone());}
        let mut base=Graph::blank();let out=base.nodes[0].id;let mut pool=Vec::new();
        for graph in cases{
            let mut ids=HashMap::from([(graph.nodes[0].id,out)]);
            for n in graph.nodes.iter().skip(1){ids.insert(n.id,base.add(&n.module_id,[0.;2]).unwrap());}
            let edges=graph.connections.iter().map(|c|(ids[&c.from],c.from_port,ids[&c.to],c.to_port)).collect();
            pool.push(CompactCandidate::from_edges(edges,&base,&std::collections::HashSet::new()));
        }
        let profiles:Vec<_>=pool.iter().map(|c|resource_effect_profile(&base,&c.connections)).collect();
        let ranks:Vec<_>=(0..pool.len()).map(|i|(i as u32,i as u64,i)).collect();
        let mut history=ResourceDiversityHistory::default();
        let selected=select_resource_gpu_indices(&base,&pool,&ranks,32,&mut history);
        let nebula_jobs=selected.iter().filter(|&&i|i<18).count();
        assert!(nebula_jobs<=RESOURCE_MODULE_BATCH_LIMIT);
        assert_eq!(selected.iter().filter(|&&i|i>=18).count(),10);
        // Replay the supplied 18/28 distribution through the exact admission
        // quota (independent of pixel similarity). Distinct styles cannot
        // bypass a saturated upstream source.
        let mut gallery=Vec::new();let(mut a,mut b)=(0,18);
        for k in 0..28{
            let i=if (k+1)*10/28>k*10/28{let i=b;b+=1;i}else{let i=a;a+=1;i};
            let counts=resource_effect_counts(gallery.iter());
            if saturated_resource_effect(&profiles[i].effects,&counts,resource_effect_limit(gallery.len())).is_none(){
                gallery.push(profiles[i].effects.clone());
            }
        }
        assert_eq!((a,b),(18,28));
        let counts=resource_effect_counts(gallery.iter());
        let nebula=counts[NEBULA];
        assert!(nebula<=resource_effect_limit(gallery.len())&&nebula<=7);
        history.retained_count=gallery.len();history.retained_effects=counts;
        assert!(select_resource_gpu_indices(&base,&pool,&ranks,32,&mut history).iter().all(|&i|i>=18));
        let mut reservoir=ResourceReservoir::default();let mut raw=Vec::new();
        for (c,p) in pool.iter().zip(&profiles){reservoir.offer(p.reservoir_key(),c.clone(),&mut raw,16);}
        let raw_nebula=raw.iter().filter(|c|resource_effect_profile(&base,&c.connections).effects.iter().any(|id|id==NEBULA)).count();
        assert_eq!(raw_nebula,6,"all ten alternatives must survive");
        println!("NEBULA_DOMINANCE input=18/28 selected={nebula_jobs}/{} gallery={nebula}/{} raw={raw_nebula}/16",
            selected.len(),gallery.len());
    }
    #[test]
    fn related_effect_shape_is_color_and_gradient_independent(){
        let frame=|variant:u8|->Vec<u8>{
            let mut pixels=Vec::new();
            for y in 0..108{for x in 0..192{
                let hatch=if variant==2{(y/5)%2==0}else if variant==3{(x/11)%2==0}else{(x/5)%2==0};
                let grad=(y/3) as u8;
                let c=if variant==1{
                    if hatch{[20+grad,65+grad,115+grad]}else{[150+grad,100+grad,30+grad]}
                }else if hatch{[25,30,35]}else{[210,215,220]};
                pixels.extend_from_slice(&[c[0],c[1],c[2],255]);
            }}
            pixels
        };
        let original=ThumbnailSignature::new(&frame(0),192,108).unwrap();
        let recolored=ThumbnailSignature::new(&frame(1),192,108).unwrap();
        let rotated=ThumbnailSignature::new(&frame(2),192,108).unwrap();
        assert!(!original.near(&recolored));
        assert!(original.same_structure(&recolored));
        assert!(!original.same_structure(&rotated));
        assert!(!original.same_structure(&ThumbnailSignature::new(&frame(3),192,108).unwrap()));
        assert!(shared_resource_effect(&["effect.one".into()],&["effect.one".into()]));
        assert!(!shared_resource_effect(&["effect.one".into()],&["effect.two".into()]));
    }
    #[test]
    #[ignore="requires offscreen OpenGL 3.3 context"]
    fn tonal_crosshatching_native_recolor_is_rejected_by_gallery(){
        let _=maker_library::initialize();
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let attr=video.gl_attr();attr.set_context_profile(sdl2::video::GLProfile::Core);attr.set_context_version(3,3);}
        let window=video.window("Tonal Discovery test",16,16).hidden().opengl().build().unwrap();
        let _context=window.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        // A real meaningful planar resource path, followed by Tonal
        // Crosshatching. This exercises the native renderer, not a proxy
        // image or artificial shader.
        let mut graph=maker_expanded_discovery::fixtures().into_iter().find(|(n,_)|*n=="planar").unwrap().1;
        let out=graph.nodes[0].id;
        let old=graph.connections.iter().find(|c|c.to==out).unwrap().clone();
        graph.disconnect_input(out,old.to_port);
        let tonal=graph.add("screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d",[0.;2]).unwrap();
        let input=(0..graph.node(tonal).unwrap().input_count()).find(|&p|
            graph.node(tonal).unwrap().input_port(p).is_some_and(|p|p.id=="source_rgb_buffer")).unwrap();
        graph.connect(old.from,old.from_port,tonal,input).unwrap();
        graph.connect(tonal,0,out,0).unwrap();
        candidate_admission(&graph).unwrap();
        assert_eq!(resource_effect_profile(&graph,&graph.connections).effects,vec!["screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d".to_owned()]);
        let source_revision=graph.revision;
        let mut recolored=graph.clone();
        recolored.node_mut(tonal).unwrap().parameters.insert("ink".into(),serde_json::json!([0.03,0.10,0.28]));
        recolored.node_mut(tonal).unwrap().parameters.insert("paper".into(),serde_json::json!([0.82,0.65,0.35]));
        let mut preview=crate::maker_preview::Preview::new().unwrap();
        let original=preview.resource_candidate_thumbnail_with_source(&graph,&crate::maker_compiler::fragment_source(&graph).unwrap()).unwrap().unwrap();
        let changed=preview.resource_candidate_thumbnail_with_source(&recolored,&crate::maker_compiler::fragment_source(&recolored).unwrap()).unwrap().unwrap();
        preview.destroy();
        let a=ThumbnailSignature::new(&original,192,108).unwrap();
        let b=ThumbnailSignature::new(&changed,192,108).unwrap();
        assert!(!a.near(&b),"test must change colors visibly");
        assert!(a.same_structure(&b),"same Tonal effect after changing ink and paper");
        let mut ui=MakerUi::new(&video).unwrap();
        ui.candidate_base=Some(graph.clone());
        let job=|graph:Graph|CandidateJob{graph,name:"Tonal".into(),source_revision,connection_candidate:true};
        ui.receive_candidate(job(graph),original,192,108);
        ui.receive_candidate(job(recolored),changed,192,108);
        assert_eq!(ui.candidates.len(),1);
        assert_eq!(ui.candidate_visual_duplicates,1);
        ui.destroy();
        println!("TONAL_NATIVE_RECOLOR retained=1 duplicate_skips=1");
    }

    #[test]
    fn spatial_signature_rejects_near_copies_not_distinct_images(){
        let frame=|variant:u8|->Vec<u8>{
            let mut pixels=Vec::new();
            for y in 0..108 {for x in 0..192{
                let a=if variant==2{x<96}else{y<54};
                let color=if a{[35u8,110,180]}else{[190,65,25]};
                let color=if variant==3{[color[1],color[2],color[0]]}else{color};
                for c in color{pixels.push(c.saturating_add(if variant==1{3}else{0}));}
                pixels.push(255);
            }}
            pixels
        };
        let original=ThumbnailSignature::new(&frame(0),192,108).unwrap();
        assert!(original.near(&ThumbnailSignature::new(&frame(1),192,108).unwrap()));
        assert!(!original.near(&ThumbnailSignature::new(&frame(2),192,108).unwrap()));
        assert!(!original.near(&ThumbnailSignature::new(&frame(3),192,108).unwrap()));
        assert!(!candidate_thumbnail_usable(&vec![0;192*108*4],192,108));
        assert!(candidate_thumbnail_usable(&frame(0),192,108));
    }
}


#[cfg(test)]
mod optimization_batch5_history_tests{
    use super::*;
    #[test]
    fn accepted_optimization_is_undoable_without_graph_or_worker_changes(){
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let n=graph.add("screenshaver.noise.fbm_2d",[0.0;2]).unwrap();
        let pal=graph.add("screenshaver.color.linear_rgb_gradient",[0.0;2]).unwrap();
        graph.connect(n,0,pal,0).unwrap();graph.connect(pal,0,out,0).unwrap();
        let plan=crate::maker::optimizer::test_plan(&graph);
        let before=crate::maker::project_edit_snapshot(&graph);
        let raw=crate::maker::graph_to_wire(&graph);
        let mut history=EditHistory::default();
        commit_optimization(&mut graph,&mut history,Some(plan.clone()));
        assert_ne!(crate::maker::project_edit_snapshot(&graph),before);
        assert_eq!(crate::maker::graph_to_wire(&graph),raw);
        for (redo,expected) in [(false,None),(true,Some(plan.clone()))]{
            assert_eq!(history.step(redo,|action,state|{
                assert_eq!(action,EditAction::ShaderOptimization);
                let EditState::ShaderOptimization{previous}=state else{panic!("Wrong undo state")};
                std::mem::swap(&mut graph.optimization_plan,previous);
            }),Some(EditAction::ShaderOptimization));
            assert_eq!(graph.optimization_plan,expected);
        }
        commit_optimization(&mut graph,&mut history,None);
        assert_eq!(crate::maker::project_edit_snapshot(&graph),before);
    }
    #[test]
    fn thumbnail_plan_is_bound_to_the_exact_candidate_and_saved_project(){
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let n=graph.add("screenshaver.noise.fbm_2d",[0.0;2]).unwrap();
        let pal=graph.add("screenshaver.color.linear_rgb_gradient",[0.0;2]).unwrap();
        graph.connect(n,0,pal,0).unwrap();graph.connect(pal,0,out,0).unwrap();
        let plan=crate::maker::optimizer::test_plan(&graph);
        let link:ThumbnailPlanLink=(crate::maker::optimizer::authored_sha(&graph),Default::default());
        let unrelated:ThumbnailPlanLink=(link.0.clone(),Default::default());
        graph.optimization_plan=Some(plan.clone());
        update_thumbnail_plan(&link,&graph);
        assert_eq!(*link.1.lock().unwrap(),Some(plan.clone()));
        assert!(unrelated.1.lock().unwrap().is_none());
        // Layout/revision changes preserve plan; rendering changes cannot
        // clear or overwrite an unrelated candidate's stored plan.
        graph.node_mut(n).unwrap().pos=[10.0,20.0];graph.revision+=1;
        let saved_path=std::env::temp_dir().join(format!("maker-batch5-{}-{}.smprj",std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        maker_save_project(&graph,&saved_path).unwrap();
        let restored=maker_load_project(&saved_path).unwrap();
        let _=std::fs::remove_file(&saved_path);
        assert_eq!(restored.optimization_plan,Some(plan));
        let old=graph.node(n).unwrap().parameters["octaves"].clone();
        graph.node_mut(n).unwrap().parameters.insert("octaves".into(),serde_json::json!(1.0));
        graph.optimization_plan=None;
        update_thumbnail_plan(&link,&graph);
        assert!(link.1.lock().unwrap().is_some());
        graph.node_mut(n).unwrap().parameters.insert("octaves".into(),old);
        update_thumbnail_plan(&link,&graph);
        assert!(link.1.lock().unwrap().is_none());
    }

}

#[cfg(test)]
mod optimization_feedback_regression{
    use super::*;
    fn assert_scrollbar_presentation(ui:&MakerUi,order:egui::Order,interactive:bool){
        for axis in ["horizontal","vertical"]{
            let actual=ui.context.data(|data|
                data.get_temp::<(egui::Order,bool)>(egui::Id::new(("maker_test_graph_scrollbar",axis))));
            assert_eq!(actual,Some((order,interactive)),"{axis} scrollbar layer or interaction");
        }
    }
    fn frame(ui:&mut MakerUi){
        assert!(ui.frame(1600,1400,1600,1400,1.0,None,None,None));
    }
    fn click(ui:&mut MakerUi,pos:egui::Pos2){
        ui.pointer=pos;ui.events.push(egui::Event::PointerMoved(pos));frame(ui);
        ui.events.push(egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed:true,modifiers:egui::Modifiers::NONE});frame(ui);
        ui.events.push(egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed:false,modifiers:egui::Modifiers::NONE});frame(ui);
    }
    fn graph()->Graph{
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let out=graph.nodes[0].id;
        let n=graph.add("screenshaver.noise.fbm_2d",[0.0;2]).unwrap();
        let p=graph.add("screenshaver.color.linear_rgb_gradient",[0.0;2]).unwrap();
        graph.connect(n,0,p,0).unwrap();graph.connect(p,0,out,0).unwrap();
        graph
    }
    #[test]
    fn optimize_intent_cannot_be_overwritten_by_thumbnail_selection(){
        let g=graph();
        let request=|index:usize,optimize:bool|CandidateOpenRequest{
            graph:g.clone(),link:(crate::maker::optimizer::authored_sha(&g),Default::default()),
            optimize:optimize.then(||(index,format!("Candidate {index}")))
        };
        let mut slot=None;
        retain_candidate_request(&mut slot,request(0,false));
        retain_candidate_request(&mut slot,request(1,true));
        retain_candidate_request(&mut slot,request(2,false));
        assert_eq!(slot.unwrap().optimize,Some((1,"Candidate 1".into())));
    }
    #[test]
    #[ignore="requires OpenGL 3.3; run separately with SDL offscreen or desktop"]
    fn optimize_button_click_opens_dialog_and_dispatches_only_on_optimize(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let window=video.window("Maker optimization interaction regression",1600,1400).hidden().opengl().build().unwrap();
        let _context=window.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let g=graph();
        let mut ui=MakerUi::new(&video).unwrap();
        ui.candidate_base=Some(g.clone());ui.graph=g.clone();
        ui.receive_candidate(CandidateJob{graph:g.clone(),name:"Interaction test".into(),source_revision:g.revision,connection_candidate:false},
            vec![128u8;192*108*4],192,108);
        assert_eq!(ui.candidates.len(),1);
        fn rect(ui:&MakerUi,kind:&str)->egui::Rect{
            let r=ui.context.data(|d|d.get_temp::<egui::Rect>(egui::Id::new((kind,0usize)))).unwrap();
            assert!(r.is_positive(),"{kind} clipped: {r:?}");r
        }
        frame(&mut ui);frame(&mut ui);frame(&mut ui);
        let p=rect(&ui,"maker_test_thumbnail_rect").center();click(&mut ui,p);
        assert!(ui.thumbnail_workspace);
        assert!(ui.optimization_pending_id().is_none()&&!ui.optimization.dialog_open(),"plain thumbnail click started optimization");
        frame(&mut ui);frame(&mut ui);
        assert_scrollbar_presentation(&ui,egui::Order::Foreground,true);
        let p=rect(&ui,"maker_test_optimize_rect").center();click(&mut ui,p);
        assert!(ui.optimization.dialog_open(),"Optimize button did not open dialog");
        frame(&mut ui);
        assert_scrollbar_presentation(&ui,egui::Order::Background,false);
        let job=ui.next_optimization_job().expect("Optimize button failed to queue benchmark");
        assert!(ui.next_optimization_job().is_none());
        frame(&mut ui);
        assert_scrollbar_presentation(&ui,egui::Order::Background,false);
        // Exercise an actual worker continuation with a synthetic no-rule
        // response. No measured GPU gain is asserted by this test.
        ui.receive_optimization(job.epoch,job.id,Ok(serde_json::json!({"status":"no_applicable_rule","reason":"fixture"})));
        frame(&mut ui);
        assert!(ui.optimization.dialog_open());
        assert_eq!(ui.optimization.progress_text().as_deref(),Some(maker_text("maker.optimize.no_rule","No applicable optimization found; original retained.").as_str()));
        assert!(!ui.optimization_blocks_gpu());
        // The terminal dialog is still modal even though no work is running.
        assert_scrollbar_presentation(&ui,egui::Order::Background,false);
        ui.events.push(egui::Event::Key{key:egui::Key::Escape,physical_key:None,pressed:true,
            repeat:false,modifiers:egui::Modifiers::NONE});
        frame(&mut ui);
        assert!(!ui.optimization.dialog_open());
        frame(&mut ui);
        assert_scrollbar_presentation(&ui,egui::Order::Foreground,true);
        ui.destroy();
    }

    #[test]
    #[ignore="requires OpenGL 3.3; run separately with SDL offscreen or desktop"]
    fn edit_optimize_shader_uses_loaded_project_without_replacing_graph(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let window=video.window("Maker project optimization regression",1600,1400).hidden().opengl().build().unwrap();
        let _context=window.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let path=std::env::temp_dir().join(format!("maker-project-optimize-{}-{}.smprj",std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        maker_save_project(&graph(),&path).unwrap();
        let saved_bytes=std::fs::read(&path).unwrap();
        let mut ui=MakerUi::new(&video).unwrap();
        ui.open_project_in_tab(path.clone(),maker_load_project(&path).unwrap());
        let active_tab=ui.active_tab;
        let count=ui.inactive_tabs.len();
        let epoch=ui.candidate_epoch;
        // An unsaved parameter change in an ordinary saved project is part
        // of the optimization target, not the older on-disk graph.
        let noise=ui.graph.nodes.iter().find(|n|n.module_id=="screenshaver.noise.fbm_2d").unwrap().id;
        let old=ui.graph.node(noise).unwrap().parameters["octaves"].clone();
        ui.edit_history.record_parameter(noise,"octaves",old,false);
        ui.graph.node_mut(noise).unwrap().parameters.insert("octaves".into(),serde_json::json!(2.0));
        ui.graph.revision+=1;
        for _ in 0..3{frame(&mut ui);}
        assert!(!ui.thumbnail_workspace && ui.candidates.is_empty());
        assert!(!ui.optimization.dialog_open() && ui.optimization_pending_id().is_none());
        let before=crate::maker::project_edit_snapshot(&ui.graph);
        let wire=crate::maker::graph_to_wire(&ui.graph);
        let undo=ui.edit_history.undo.len();let redo=ui.edit_history.redo.len();
        let rect=|ui:&MakerUi,key:&str|ui.context.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(key))).unwrap();
        fn menu_click(ui:&mut MakerUi,rect:impl Fn(&MakerUi,&str)->egui::Rect){
            let p=rect(ui,"maker_test_edit_menu").center();
            click(ui,p);
            frame(ui);frame(ui);
            assert_eq!(ui.context.data(|d|d.get_temp::<bool>(egui::Id::new("maker_test_project_optimize_enabled"))),Some(true));
            let p=rect(ui,"maker_test_project_optimize_menu").center();
            click(ui,p);
        }
        menu_click(&mut ui,rect);
        assert!(ui.optimization.dialog_open(),"Edit > Optimize Shader did not open dialog");
        frame(&mut ui);
        assert_scrollbar_presentation(&ui,egui::Order::Background,false);
        let job=ui.next_optimization_job().expect("menu failed to queue project benchmark");
        assert_eq!(job.epoch,epoch);
        assert_eq!(crate::maker_preview::identity(&job.graph),crate::maker_preview::identity(&ui.graph));
        assert_eq!(job.graph.node(noise).unwrap().parameters["octaves"],serde_json::json!(2.0));
        assert!(ui.next_optimization_job().is_none());
        ui.receive_optimization(job.epoch,job.id,Ok(serde_json::json!({"status":"no_applicable_rule","reason":"fixture"})));
        frame(&mut ui);
        assert_eq!(ui.optimization.progress_text().as_deref(),Some(maker_text("maker.optimize.no_rule","No applicable optimization found; original retained.").as_str()));
        assert_eq!(ui.active_tab,active_tab);assert_eq!(ui.inactive_tabs.len(),count);
        assert_eq!(ui.candidate_epoch,epoch);assert!(ui.candidate_selected.is_none());
        assert_eq!(ui.project_path.as_ref(),Some(&path));assert!(!ui.thumbnail_workspace);
        assert_eq!(ui.edit_history.undo.len(),undo);assert_eq!(ui.edit_history.redo.len(),redo);
        assert_eq!(crate::maker::project_edit_snapshot(&ui.graph),before);
        assert_eq!(crate::maker::graph_to_wire(&ui.graph),wire);
        assert_eq!(std::fs::read(&path).unwrap(),saved_bytes);
        assert!(!ui.optimization_recovery_allowed());
        // Changing tabs during a request invalidates its target. A late
        // worker reply cannot alter the previous or newly selected project.
        ui.optimization.discard();
        for _ in 0..3{frame(&mut ui);}
        menu_click(&mut ui,rect);
        let second=ui.next_optimization_job().unwrap();
        assert_ne!(second.id,job.id);
        ui.switch_project_tab(0);ui.refresh_optimization();
        assert_ne!(ui.candidate_epoch,epoch);
        assert!(ui.optimization_pending_id().is_none());
        let other=crate::maker::project_edit_snapshot(&ui.graph);
        ui.receive_optimization(second.epoch,second.id,Err("late worker reply".into()));
        assert_eq!(crate::maker::project_edit_snapshot(&ui.graph),other);
        ui.optimization.discard();
        ui.switch_project_tab(active_tab);ui.refresh_optimization();
        assert_eq!(crate::maker::project_edit_snapshot(&ui.graph),before);
        assert!(ui.can_optimize_project());
        while ui.project_open{ui.close_active_project_tab();}
        assert!(!ui.can_optimize_project());
        ui.destroy();
        std::fs::remove_file(path).unwrap();
    }
}
