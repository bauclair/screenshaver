//! Centralized, cross-process-safe runtime state storage.
//! All writers must use update_state; do not write state.json independently.
use fs2::FileExt;
use serde_json::{Map, Value};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn read_from_disk(path: &Path) -> Result<Value, String> {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(Value::Object(Map::new()));
        }
        Err(error) => return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.read"), &[("path", &path.display().to_string()), ("error", &error.to_string())])),
    };
    let root: Value = serde_json::from_str(&contents)
        .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.invalid"), &[("path", &path.display().to_string()), ("error", &error.to_string())]))?;
    if !root.is_object() {
        return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.object"), &[("path", &path.display().to_string())]));
    }
    Ok(root)
}

/// Read the latest complete state snapshot. Writers publish via atomic rename.
pub fn read_state() -> Result<Value, String> {
    read_from_disk(&crate::locate_paths::state_path())
}

/// Lock, read, mutate and durably replace the runtime state as one transaction.
/// The stable .lock file must never be deleted during normal operation.
pub fn update_state<F>(update: F) -> Result<(), String>
where
    F: FnOnce(&mut Value) -> Result<(), String>,
{
    let path = crate::locate_paths::state_path();
    let parent = path.parent().ok_or_else(|| crate::manage_localization::runtime_text_or_factory_english("runtime.state.parent"))?;
    fs::create_dir_all(parent)
        .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.create"), &[("path", &parent.display().to_string()), ("error", &error.to_string())]))?;
    let lock_path = path.with_extension("json.lock");
    let lock = OpenOptions::new().create(true).read(true).write(true).open(&lock_path)
        .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.lock_open"), &[("path", &lock_path.display().to_string()), ("error", &error.to_string())]))?;
    lock.lock_exclusive()
        .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.lock"), &[("path", &lock_path.display().to_string()), ("error", &error.to_string())]))?;
    let result = (|| {
        let mut root = read_from_disk(&path)?;
        update(&mut root)?;
        if !root.is_object() {
            return Err(crate::manage_localization::runtime_text_or_factory_english("runtime.state.updated_object"));
        }
        let payload = serde_json::to_vec_pretty(&root)
            .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.serialize"), &[("error", &error.to_string())]))?;
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let name = format!(".state.json.{}.{}.tmp", std::process::id(), sequence);
        let temp_path = parent.join(name);
        let result = (|| {
            let mut temporary = OpenOptions::new().write(true).create_new(true).open(&temp_path)
                .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.create"), &[("path", &temp_path.display().to_string()), ("error", &error.to_string())]))?;
            temporary.write_all(&payload)
                .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.write"), &[("path", &temp_path.display().to_string()), ("error", &error.to_string())]))?;
            temporary.sync_all()
                .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.sync"), &[("path", &temp_path.display().to_string()), ("error", &error.to_string())]))?;
            fs::rename(&temp_path, &path)
                .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.replace"), &[("path", &path.display().to_string()), ("error", &error.to_string())]))?;
            File::open(parent).and_then(|directory| directory.sync_all())
                .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.sync_directory"), &[("path", &parent.display().to_string()), ("error", &error.to_string())]))?;
            Ok(())
        })();
        if result.is_err() { let _ = fs::remove_file(&temp_path); }
        result
    })();
    let unlock_result = FileExt::unlock(&lock)
        .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.state.unlock"), &[("path", &lock_path.display().to_string()), ("error", &error.to_string())]));
    result.and(unlock_result)
}
