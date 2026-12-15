//! Persistent policy-list warnings from sustained production rendering shortfalls.

use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const SAMPLE_WINDOW: Duration = Duration::from_secs(5);
const CONFIRMATION: Duration = Duration::from_secs(10);
const REFRESH: Duration = Duration::from_secs(60);
const EXPIRY_SECONDS: u64 = 7 * 24 * 60 * 60;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ShaderRevision {
    shader_id: i64,
    source_hash: String,
    target: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Warning {
    shader: ShaderRevision,
    pub policy_id: i64,
    pub policy_name: String,
    pub width: u32,
    pub height: u32,
    pub target_fps: u32,
    pub observed_fps: u32,
    pub observed_at: u64,
}

impl Warning {
    pub(crate) fn matches(&self, shader_id: i64, source_hash: &str) -> bool {
        self.shader.shader_id == shader_id && self.shader.source_hash == source_hash
    }

    pub(crate) fn target(&self) -> &str {
        &self.shader.target
    }
}

#[derive(Serialize, Deserialize)]
struct Cache {
    version: u32,
    warnings: Vec<Warning>,
}

fn cache_path() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| crate::locate_paths::home_dir().join(".cache"))
        .join("screenshaver/fps-warnings.json")
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn read_cache(path: &Path) -> io::Result<Cache> {
    match fs::read(path) {
        Ok(bytes) => {
            let cache: Cache = serde_json::from_slice(&bytes)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
            if cache.version != 1 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Unknown FPS cache version",
                ));
            }
            Ok(cache)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Cache {
            version: 1,
            warnings: Vec::new(),
        }),
        Err(error) => Err(error),
    }
}

pub(crate) fn warnings() -> Vec<Warning> {
    let now = unix_now();
    read_cache(&cache_path()).map_or_else(
        |_| Vec::new(),
        |cache| {
            cache
                .warnings
                .into_iter()
                .filter(|warning| now.saturating_sub(warning.observed_at) < EXPIRY_SECONDS)
                .collect()
        },
    )
}

fn update(path: &Path, warning: Warning, slow: bool) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;

    fs::create_dir_all(path.parent().expect("cache directory"))?;
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path.with_extension("lock"))?;
    // A busy writer must never block a rendering thread.
    fs2::FileExt::try_lock_exclusive(&lock)?;
    let mut cache = match read_cache(path) {
        Err(error) if error.kind() == io::ErrorKind::InvalidData => Cache {
            version: 1,
            warnings: Vec::new(),
        },
        result => result?,
    };
    let old_len = cache.warnings.len();
    cache.warnings.retain(|old| {
        let same_pass = old.policy_id == warning.policy_id
            && old.shader == warning.shader
            && (old.width, old.height, old.target_fps)
                == (warning.width, warning.height, warning.target_fps);
        !same_pass && warning.observed_at.saturating_sub(old.observed_at) < EXPIRY_SECONDS
    });
    if slow {
        cache.warnings.push(warning);
    } else if old_len == cache.warnings.len() {
        return Ok(());
    }
    let temporary = path.with_extension("tmp");
    let file: File = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&temporary)?;
    serde_json::to_writer(&file, &cache).map_err(io::Error::other)?;
    file.sync_all()?;
    fs::rename(temporary, path)
}

fn revision(policy_id: i64) -> Option<(ShaderRevision, String)> {
    let connection = rusqlite::Connection::open_with_flags(
        crate::locate_paths::database_path(),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .ok()?;
    connection.busy_timeout(Duration::ZERO).ok()?;
    connection
        .query_row(
            "SELECT s.shader_id, s.source_hash, p.policy_target, p.policy_name
         FROM shader_policies p JOIN shaders s ON s.shader_id = p.shader_id
         WHERE p.policy_id = ?1 AND s.source_hash IS NOT NULL
           AND p.policy_target IN ('screensaver', 'wallpaper', 'windowshader')",
            [policy_id],
            |row| {
                Ok((
                    ShaderRevision {
                        shader_id: row.get(0)?,
                        source_hash: row.get(1)?,
                        target: row.get(2)?,
                    },
                    row.get(3)?,
                ))
            },
        )
        .ok()
}

#[derive(Default)]
pub(crate) struct Monitor {
    settings: Option<(i64, u32, u32, u32)>,
    shader: Option<(ShaderRevision, String)>,
    previous: Option<Instant>,
    sample_start: Option<Instant>,
    frames: u32,
    trend: Option<(bool, Instant)>,
    reported: Option<(bool, Instant)>,
}

impl Monitor {
    pub(crate) fn frame(&mut self, policy_id: i64, width: u32, height: u32, target_fps: u32) {
        if policy_id <= 0 || width == 0 || height == 0 || target_fps == 0 {
            *self = Self::default();
            return;
        }
        let now = Instant::now();
        let settings = (policy_id, width, height, target_fps);
        let gap = Duration::from_secs(2).max(Duration::from_secs_f64(4.0 / f64::from(target_fps)));
        if self.settings != Some(settings)
            || self
                .previous
                .is_some_and(|previous| now.duration_since(previous) > gap)
        {
            *self = Self {
                settings: Some(settings),
                shader: revision(policy_id),
                previous: Some(now),
                sample_start: Some(now),
                ..Self::default()
            };
            return;
        }
        self.previous = Some(now);
        self.frames += 1;
        let start = *self.sample_start.get_or_insert(now);
        let elapsed = now.duration_since(start);
        if elapsed < SAMPLE_WINDOW {
            return;
        }
        let fps = f64::from(self.frames) / elapsed.as_secs_f64();
        self.frames = 0;
        self.sample_start = Some(now);

        // Match the existing FPS warning threshold. Require a higher recovery
        // threshold so marginal workloads cannot repeatedly clear the warning.
        let target = f64::from(target_fps);
        let slow = if fps < target / 1.5 {
            true
        } else if fps >= target * 0.9 {
            false
        } else {
            self.trend = None;
            return;
        };
        let since = match self.trend {
            Some((previous, since)) if previous == slow => since,
            _ => {
                self.trend = Some((slow, start));
                start
            }
        };
        if now.duration_since(since) < CONFIRMATION
            || self.reported.is_some_and(|(previous, at)| {
                previous == slow && (!slow || now.duration_since(at) < REFRESH)
            })
        {
            return;
        }
        let Some((shader, policy_name)) = self.shader.clone().or_else(|| revision(policy_id))
        else {
            return;
        };
        if update(
            &cache_path(),
            Warning {
                shader,
                policy_id,
                policy_name,
                width,
                height,
                target_fps,
                observed_fps: fps.round() as u32,
                observed_at: unix_now(),
            },
            slow,
        )
        .is_ok()
        {
            self.reported = Some((slow, now));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_keeps_other_policies_and_revisions_on_recovery() {
        let directory = std::env::temp_dir().join(format!(
            "screenshaver-fps-test-{}-{:?}",
            std::process::id(),
            std::thread::current().id(),
        ));
        let path = directory.join("fps-warnings.json");
        let initial = Warning {
            shader: ShaderRevision {
                shader_id: 7,
                source_hash: "first".into(),
                target: "wallpaper".into(),
            },
            policy_id: 15,
            policy_name: "Test wallpaper".into(),
            width: 1920,
            height: 1080,
            target_fps: 30,
            observed_fps: 17,
            observed_at: unix_now(),
        };
        let mut another_policy = initial.clone();
        another_policy.policy_id = 16;
        let mut another_revision = initial.clone();
        another_revision.shader.source_hash = "second".into();

        update(&path, initial.clone(), true).unwrap();
        update(&path, another_policy, true).unwrap();
        update(&path, another_revision, true).unwrap();
        assert_eq!(read_cache(&path).unwrap().warnings.len(), 3);

        let lock = OpenOptions::new()
            .write(true)
            .open(path.with_extension("lock"))
            .unwrap();
        fs2::FileExt::lock_exclusive(&lock).unwrap();
        assert!(update(&path, initial.clone(), false).is_err());
        assert_eq!(read_cache(&path).unwrap().warnings.len(), 3);
        drop(lock);

        update(&path, initial, false).unwrap();

        let remaining = read_cache(&path).unwrap().warnings;
        fs::remove_dir_all(directory).unwrap();
        assert_eq!(remaining.len(), 2);
        assert_eq!(
            remaining
                .iter()
                .filter(|warning| warning.matches(7, "first"))
                .count(),
            1
        );
        assert_eq!(
            remaining
                .iter()
                .filter(|warning| warning.matches(7, "second"))
                .count(),
            1
        );
    }
}
