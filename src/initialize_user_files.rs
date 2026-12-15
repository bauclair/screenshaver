use std::collections::HashSet;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const BUNDLED_SHADERS: &[(&str, &[u8])] =
    include!(concat!(env!("OUT_DIR"), "/bundled_shaders.rs"));

const DEFAULT_CONFIG: &str = r#"# Screenshaver configuration

################################
# SCREENSAVER
################################
[screensaver]
  enabled = true           # Enable automatic screensaver activation

################################
# WALLPAPER
################################
[wallpaper]
  enabled = true           # Enable wallpaper rendering mode

# Initial multi-monitor support renders the same shader independently on
# every monitor. Each monitor uses its own native resolution while sharing
# the shader, timeline, rotation schedule, textures, palettes, and policies.
#
# Supported values:
#     mirror
  monitor_mode = "mirror"

################################
# WINDOWSHADER
################################
[windowshader]
 enabled = true            # Enable windowshader rendering mode

################################
# SCREEN LOCKING
################################
[locking]
  # Securely lock the session when the screensaver idle timeout is reached.
  #
  # When enabled, the configured screensaver idle timeout must be
  # at least 60 seconds.
  screen_lock_enabled = false
  # NOTE: You may need to disable the automatic screen lock feature on
  # some Linux distributions for Screenshaver's lock screen to work.

################################
# DEBUGGING
################################
[debug]
  debug_log = true         # Enable screenshaver.log
  log_level = 1

"#;

const DEFAULT_SHADER: &str = r#"#version 330 core

uniform float iTime;
uniform vec3 iResolution;

out vec4 fragColor;

void main()
{
    vec2 uv = gl_FragCoord.xy / iResolution.xy;

    float red = uv.x;
    float green = uv.y;
    float blue = 0.5 + 0.5 * sin(iTime);

    fragColor = vec4(red, green, blue, 1.0);
}
"#;

/// Returns the user's Screenshaver configuration directory.
///
/// Uses:
///
///   $XDG_CONFIG_HOME/screenshaver
///
/// or, when XDG_CONFIG_HOME is unset:
///
///   $HOME/.config/screenshaver
///
pub fn config_directory() -> io::Result<PathBuf> {
    if let Some(xdg_config_home) = env::var_os("XDG_CONFIG_HOME") {
        return Ok(PathBuf::from(xdg_config_home).join("screenshaver"));
    }

    let home = env::var_os("HOME").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "Unable to locate the user configuration directory because \
             neither XDG_CONFIG_HOME nor HOME is defined",
        )
    })?;

    Ok(PathBuf::from(home)
        .join(".config")
        .join("screenshaver"))
}

/// Creates a file only when it does not already exist.
///
/// `create_new(true)` guarantees that an existing user file will never be
/// overwritten, even if another process creates it between the existence
/// check and the file-open operation.
fn create_file_if_missing(path: &Path, contents: &str) -> io::Result<bool> {
    if path.exists() {
        return Ok(false);
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(mut file) => {
            file.write_all(contents.as_bytes())?;
            file.sync_all()?;
            Ok(true)
        }

        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            // Another process created the file after path.exists() was checked.
            Ok(false)
        }

        Err(error) => Err(error),
    }
}

/// Publish a complete shader without replacing an existing user copy.
fn install_bundled_shader(directory: &Path, name: &str, contents: &[u8]) -> io::Result<()> {
    let destination = directory.join(name);
    match fs::symlink_metadata(&destination) {
        Ok(_) => return Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let (temporary, mut file) = loop {
        let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let path = directory.join(format!(".screenshaver-seed-{}-{}.tmp", std::process::id(), sequence));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => break (path, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };

    let result = (|| {
        file.write_all(contents)?;
        file.sync_all()?;
        match fs::hard_link(&temporary, &destination) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            Err(error) => Err(error),
        }
    })();
    drop(file);
    let cleanup = fs::remove_file(temporary);
    result.and(cleanup)
}

// Older installations have no marker directory yet. Reconciliation keeps
// catalog rows for missing shaders, so those names are also prior offers.
fn previously_cataloged_shaders(database: &Path, directory: &Path) -> rusqlite::Result<HashSet<String>> {
    let connection = rusqlite::Connection::open_with_flags(
        database,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    connection.busy_timeout(std::time::Duration::from_millis(150))?;
    let mut statement = connection.prepare("SELECT filename FROM shaders WHERE source_path = ?1")?;
    let source_path = directory.to_string_lossy();
    let rows = statement.query_map([source_path.as_ref()], |row| row.get(0))?;
    rows.collect()
}

fn provision_bundled_shaders(
    directory: &Path,
    installed: &Path,
    database: &Path,
    shaders: &[(&str, &[u8])],
) -> io::Result<()> {
    fs::create_dir_all(directory)?;
    fs::create_dir_all(installed)?;
    // Serialize first-time offers across separate Screenshaver processes.
    let lock = OpenOptions::new().write(true).create(true).truncate(false)
        .open(installed.join(".lock"))?;
    fs2::FileExt::lock_exclusive(&lock)?;
    let mut previous = None;
    for &(name, contents) in shaders {
        let marker = installed.join(name);
        if marker.try_exists()? {
            continue;
        }
        let destination = directory.join(name);
        let exists = match fs::symlink_metadata(&destination) {
            Ok(_) => true,
            Err(error) if error.kind() == io::ErrorKind::NotFound => false,
            Err(error) => return Err(error),
        };
        // The database can be absent before first launch or still use an
        // older schema. The per-name markers are authoritative once seeded.
        if !exists && !previous.get_or_insert_with(|| {
            previously_cataloged_shaders(database, directory).unwrap_or_default()
        }).contains(name) {
            install_bundled_shader(directory, name, contents).map_err(|error| {
                io::Error::new(error.kind(), format!("{}: {error}", destination.display()))
            })?;
        }
        create_file_if_missing(&marker, "")?;
    }
    Ok(())
}

/// Ensures that all required Screenshaver user directories and files exist.
///
/// Existing directories and files are preserved unchanged.
pub fn initialize() -> io::Result<PathBuf> {
    let config_dir = config_directory()?;

    let shaders_dir = config_dir.join("shaders");

    let config_file = config_dir.join("screenshaver.toml");
    let default_shader_file = shaders_dir.join("default.glsl");

    // create_dir_all() creates missing parents and succeeds when the
    // directories already exist.
    fs::create_dir_all(&shaders_dir)?;

    create_file_if_missing(&config_file, DEFAULT_CONFIG)?;
    create_file_if_missing(&default_shader_file, DEFAULT_SHADER)?;

    if !BUNDLED_SHADERS.is_empty() {
        // Reconciliation and the policy dialog use the managed shader directory.
        let managed_shaders = crate::locate_paths::shader_dir();
        provision_bundled_shaders(
            &managed_shaders,
            &crate::locate_paths::screenshaver_dir().join("bundled-shaders-installed"),
            &crate::locate_paths::database_path(),
            BUNDLED_SHADERS,
        )?;
    }

    Ok(config_dir)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_new_shader_and_preserves_existing_copy() -> io::Result<()> {
        let directory = env::temp_dir().join(format!("screenshaver-shader-seed-{}", std::process::id()));
        fs::create_dir(&directory)?;
        let result = (|| {
            let name = "seed-test.glsl";
            let path = directory.join(name);
            install_bundled_shader(&directory, name, b"first")?;
            assert_eq!(fs::read(&path)?, b"first");
            fs::write(&path, b"user edit")?;
            install_bundled_shader(&directory, name, b"second")?;
            install_bundled_shader(&directory, "new-test.glsl", b"new")?;
            assert_eq!(fs::read(&path)?, b"user edit");
            assert_eq!(fs::read(directory.join("new-test.glsl"))?, b"new");
            assert_eq!(fs::read_dir(&directory)?.count(), 2);
            Ok(())
        })();
        let cleanup = fs::remove_dir_all(directory);
        result.and(cleanup)
    }

    #[test]
    fn deleted_bundle_stays_deleted_and_new_bundle_is_offered() -> io::Result<()> {
        let root = env::temp_dir().join(format!("screenshaver-bundle-history-{}", std::process::id()));
        fs::create_dir(&root)?;
        let result = (|| {
            let directory = root.join("shaders");
            let installed = root.join("installed");
            let database = root.join("missing.db");
            provision_bundled_shaders(&directory, &installed, &database, &[("old.glsl", b"old")])?;
            fs::remove_file(directory.join("old.glsl"))?;
            provision_bundled_shaders(&directory, &installed, &database,
                &[("old.glsl", b"replacement"), ("new.glsl", b"new")])?;
            assert!(!directory.join("old.glsl").exists());
            assert_eq!(fs::read(directory.join("new.glsl"))?, b"new");
            Ok(())
        })();
        result.and(fs::remove_dir_all(root))
    }

    #[test]
    fn missing_cataloged_bundle_is_not_recreated_on_upgrade() -> Result<(), Box<dyn std::error::Error>> {
        let root = env::temp_dir().join(format!("screenshaver-bundle-upgrade-{}", std::process::id()));
        fs::create_dir(&root)?;
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            let directory = root.join("shaders");
            let installed = root.join("installed");
            let database = root.join("catalog.db");
            let connection = rusqlite::Connection::open(&database)?;
            connection.execute_batch("CREATE TABLE shaders (filename TEXT, source_path TEXT)")?;
            connection.execute("INSERT INTO shaders VALUES (?1, ?2)",
                ["old.glsl", directory.to_string_lossy().as_ref()])?;
            drop(connection);
            provision_bundled_shaders(&directory, &installed, &database,
                &[("old.glsl", b"old"), ("new.glsl", b"new")])?;
            assert!(!directory.join("old.glsl").exists());
            assert!(installed.join("old.glsl").is_file());
            assert!(directory.join("new.glsl").is_file());
            Ok(())
        })();
        let cleanup = fs::remove_dir_all(root);
        result?;
        cleanup?;
        Ok(())
    }

}
