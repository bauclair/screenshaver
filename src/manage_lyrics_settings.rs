// SPDX-License-Identifier: GPL-3.0-or-later
//! Global, separately versioned lyrics preferences; never stored in shader policies.
use serde::{Deserialize, Serialize};
use std::{fs, io::{self, Read, Write}, os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf}, sync::{Mutex, OnceLock, atomic::{AtomicU64, Ordering}},
    time::Duration};

const VERSION: u32 = 1;
const MAX_BYTES: u64 = 64 * 1024;
pub const MAX_OFFSET_MS: i32 = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SelectionMode { #[default] FirstSuitable, HighestPrecision }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SynchronizationMode { #[default] Line, Word, Syllable, BestAvailable }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderPreference { pub id: String, pub enabled: bool }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocalPreference { pub enabled: bool, pub directory: Option<PathBuf> }
impl Default for LocalPreference {
    fn default() -> Self { Self { enabled: true, directory: None } }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LyricsPreferences {
    pub version: u32,
    pub selection_mode: SelectionMode,
    pub synchronization_mode: SynchronizationMode,
    pub offset_ms: i32,
    pub local: LocalPreference,
    pub reuse_dux_cache: bool,
    pub providers: Vec<ProviderPreference>,
}
impl Default for LyricsPreferences {
    fn default() -> Self {
        Self { version: VERSION, selection_mode: SelectionMode::FirstSuitable,
            synchronization_mode: SynchronizationMode::Line, offset_ms: 0,
            local: LocalPreference::default(), reuse_dux_cache: true,
            providers: ["lrclib", "lrcmux", "better_lyrics", "unison"].into_iter().map(|id| ProviderPreference {
                id: id.into(), enabled: matches!(id,"lrclib"|"lrcmux"),
            }).collect() }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LookupPolicy {
    pub local: LocalPreference,
    pub online: Vec<String>,
    pub selection_mode: SelectionMode,
    pub reuse_dux_cache: bool,
}
impl LyricsPreferences {
    pub fn online_enabled(&self) -> bool {
        self.providers.iter().any(|p| supported(&p.id) && p.enabled)
    }
    pub(super) fn policy(&self) -> LookupPolicy {
        LookupPolicy {
            local: self.local.clone(),
            online: self.providers.iter().filter(|p| supported(&p.id) && p.enabled)
                .map(|p| p.id.clone()).collect(),
            selection_mode: self.selection_mode,
            reuse_dux_cache: self.reuse_dux_cache && self.online_enabled(),
        }
    }
    fn fail_closed() -> Self {
        let mut out = Self::default();
        for p in &mut out.providers { p.enabled = false; }
        out.reuse_dux_cache = false;
        out
    }
}
pub(crate) fn lookup_changed(a:&LyricsPreferences,b:&LyricsPreferences)->bool { a.policy()!=b.policy() }
// All interactive Windowshader paths and the diagnostic use the linked
// credits panel. Unison remains opt-in; the gate protects future integrations.
pub(super) const UNISON_CREDITS_READY: bool = true;
pub fn known_provider(id: &str) -> bool { matches!(id, "lrclib" | "lrcmux" | "better_lyrics" | "unison") }
pub fn supported(id: &str) -> bool { known_provider(id) && (id != "unison" || UNISON_CREDITS_READY) }

fn validate(p: &LyricsPreferences) -> Result<(), &'static str> {
    if p.version != VERSION { return Err("unsupported settings version"); }
    if !(-MAX_OFFSET_MS..=MAX_OFFSET_MS).contains(&p.offset_ms) { return Err("offset out of range"); }
    if p.providers.len() > 64 { return Err("too many provider rows"); }
    let mut seen = std::collections::HashSet::new();
    for row in &p.providers {
        if row.id.is_empty() || row.id.len() > 64 || !seen.insert(row.id.as_str()) {
            return Err("invalid or duplicate provider ID");
        }
    }
    if p.local.directory.as_ref().is_some_and(|p| !p.is_absolute() || p.as_os_str().as_encoded_bytes().len()>4096) {
        return Err("lyrics directory must be absolute");
    }
    Ok(())
}
fn parse(text: &str) -> Result<LyricsPreferences, &'static str> {
    // The version is mandatory even though optional fields have defaults.
    let value: toml::Value = toml::from_str(text).map_err(|_| "invalid TOML")?;
    if value.get("version").and_then(toml::Value::as_integer) != Some(VERSION.into()) {
        return Err("missing or unsupported settings version");
    }
    let mut p: LyricsPreferences = value.try_into().map_err(|_| "invalid preferences")?;
    validate(&p)?;
    for id in ["lrclib","lrcmux","better_lyrics","unison"] {
        if !p.providers.iter().any(|row| row.id==id) {
            p.providers.push(ProviderPreference{id:id.into(),enabled:false});
        }
    }
    if !UNISON_CREDITS_READY {
        if let Some(row)=p.providers.iter_mut().find(|row|row.id=="unison"){row.enabled=false;}
    }
    validate(&p)?;
    Ok(p)
}
pub fn path() -> PathBuf { crate::locate_paths::screenshaver_dir().join("lyrics.toml") }

#[derive(Debug, Clone, PartialEq, Eq)]
enum Fingerprint { Missing, Present(u64,u64,u64,i64,i64,i64,i64), Error(io::ErrorKind) }
fn fingerprint(path: &Path) -> Fingerprint {
    match fs::symlink_metadata(path) {
        Ok(m) => Fingerprint::Present(m.dev(),m.ino(),m.len(),m.mtime(),m.mtime_nsec(),m.ctime(),m.ctime_nsec()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Fingerprint::Missing,
        Err(e) => Fingerprint::Error(e.kind()),
    }
}
#[derive(Debug, Clone)]
pub struct SettingsSnapshot { pub preferences: LyricsPreferences, pub invalid: bool }

fn read_path(path: &Path, stamp: &Fingerprint) -> SettingsSnapshot {
    if *stamp == Fingerprint::Missing {
        return SettingsSnapshot { preferences: LyricsPreferences::default(), invalid: false };
    }
    let read = || -> Option<LyricsPreferences> {
        let file = fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path).ok()?;
        let m = file.metadata().ok()?;
        if !m.is_file() || m.len() > MAX_BYTES { return None; }
        let mut buf = Vec::new();
        file.take(MAX_BYTES + 1).read_to_end(&mut buf).ok()?;
        if buf.len() as u64 > MAX_BYTES { return None; }
        parse(std::str::from_utf8(&buf).ok()?).ok()
    };
    match read() {
        Some(preferences) => SettingsSnapshot { preferences, invalid: false },
        None => SettingsSnapshot { preferences: LyricsPreferences::fail_closed(), invalid: true },
    }
}

#[derive(Default)]
struct Cached { entry: Option<(Fingerprint, SettingsSnapshot)> }
impl Cached {
    fn refresh(&mut self, path: &Path) -> SettingsSnapshot {
        let stamp = fingerprint(path);
        if let Some((old, snap)) = &self.entry {
            if stamp == *old { return snap.clone(); }
        }
        let snap = read_path(path, &stamp);
        if snap.invalid { super::log_warning("[LYRICS] Invalid lyrics.toml; online lyrics disabled until corrected"); }
        self.entry = Some((stamp, snap.clone()));
        snap
    }
}
pub fn snapshot() -> SettingsSnapshot {
    static CACHE: OnceLock<Mutex<Cached>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(Cached::default())).lock()
        .map(|mut cached| cached.refresh(&path()))
        .unwrap_or_else(|_| SettingsSnapshot { preferences: LyricsPreferences::fail_closed(), invalid: true })
}

pub fn save(p: &LyricsPreferences) -> io::Result<()> {
    save_path(&path(), p)
}
fn save_path(path: &Path, p: &LyricsPreferences) -> io::Result<()> {
    validate(p).map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
    let bytes = toml::to_string_pretty(p).map_err(io::Error::other)?;
    if bytes.len() as u64 > MAX_BYTES { return Err(io::Error::new(io::ErrorKind::InvalidInput,"oversized lyrics preferences")); }
    let parent = path.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput,"missing parent"))?;
    fs::create_dir_all(parent)?;
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let temp = parent.join(format!(".lyrics.toml.{}.{}.tmp", std::process::id(), SEQUENCE.fetch_add(1, Ordering::Relaxed)));
    let mut file = fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&temp)?;
    let result = (|| {
        file.write_all(bytes.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)?;
        // Match the existing same-directory atomic replacement pattern.
        Ok(())
    })();
    if result.is_err() { let _ = fs::remove_file(&temp); }
    result
}

/// Positive offsets advance lyrics; the underlying MPRIS position is untouched.
pub(crate) fn lyric_position(position: Duration, offset_ms: i32) -> Option<Duration> {
    let delta = Duration::from_millis(offset_ms.unsigned_abs().into());
    if offset_ms >= 0 { Some(position.saturating_add(delta)) } else { position.checked_sub(delta) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn roundtrip_order_offline_and_unknown_ids() {
        let mut p = LyricsPreferences::default();
        p.providers.reverse();
        p.providers.iter_mut().for_each(|p| p.enabled = false);
        p.providers.push(ProviderPreference { id:"future".into(), enabled:true });
        p.offset_ms = -1234;
        p.local.directory = Some("/music/lyrics".into());
        let result = parse(&toml::to_string_pretty(&p).unwrap()).unwrap();
        assert_eq!(p, result);
        assert!(!result.online_enabled());
        assert!(!result.policy().reuse_dux_cache);
        assert!(result.policy().online.is_empty());
    }
    #[test] fn new_providers_opt_in_and_unison_is_available() {
        let new=LyricsPreferences::default();
        assert_eq!(new.policy().online,vec!["lrclib","lrcmux"]);
        let mut p=new;
        p.providers.iter_mut().for_each(|p|p.enabled=p.id=="unison");
        assert!(p.online_enabled());
        assert!(p.policy().reuse_dux_cache);
        assert_eq!(p.policy().online,vec!["unison"]);
        let migrated=parse("version=1\n[[providers]]\nid='lrclib'\nenabled=true").unwrap();
        assert_eq!(migrated.policy().online,vec!["lrclib"]);
        assert_eq!(migrated.providers.len(),4);
        let mut p=LyricsPreferences::default();
        p.providers.iter_mut().for_each(|p|p.enabled=p.id=="better_lyrics");
        assert_eq!(p.policy().online,vec!["better_lyrics"]);
    }
    #[test] fn fail_closed_and_invalid_versions() {
        assert!(parse("version=2").is_err());
        assert!(parse("offset_ms=25").is_err());
        assert!(parse("version=1\noffset_ms=2001").is_err());
        assert!(parse("version=1\n[local]\ndirectory='relative'").is_err());
        assert!(!LyricsPreferences::fail_closed().online_enabled());
    }
    #[test] fn offset_applies_only_to_lyrics() {
        assert_eq!(lyric_position(Duration::from_millis(1000), 200), Some(Duration::from_millis(1200)));
        assert_eq!(lyric_position(Duration::from_millis(1000), -200), Some(Duration::from_millis(800)));
        assert_eq!(lyric_position(Duration::ZERO, -200), None);
    }
    #[test] fn atomic_save_and_reload_preserve_invalid_file() {
        let dir=std::env::temp_dir().join(format!("screenshaver-lyrics-prefs-{}",std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path=dir.join("lyrics.toml");
        fs::write(&path,"invalid TOML").unwrap();
        let mut cache=Cached::default();
        assert!(cache.refresh(&path).invalid);
        assert_eq!(fs::read_to_string(&path).unwrap(),"invalid TOML");
        let mut p=LyricsPreferences::default();
        p.providers.reverse(); p.offset_ms=-500;
        save_path(&path,&p).unwrap();
        let snap=cache.refresh(&path);
        assert!(!snap.invalid); assert_eq!(snap.preferences,p);
        let _=fs::remove_dir_all(dir);
    }
}
