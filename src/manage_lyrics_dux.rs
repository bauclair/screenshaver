// Screenshaver's optional, cache-only Dux Shell adapter.
// This talks to the running session's backend, never to a lyrics website
// and never directly to Dux's on-disk lyrics cache.
use super::{TrackInformation, ResolvedLyrics, recording_matches, track_limit, timing, TimedLyrics};
use serde::Deserialize;
use serde_json::json;
use std::{
    fs, io::{self, BufRead, BufReader, Read, Write},
    os::{fd::{AsRawFd, FromRawFd, OwnedFd}, unix::{ffi::OsStrExt, fs::{FileTypeExt, MetadataExt, OpenOptionsExt}, net::UnixStream}},
    path::{Path, PathBuf}, time::{Duration, Instant},
};

const MAX_FRAME: usize = 2 * 1024 * 1024;
const IPC_TIMEOUT: Duration = Duration::from_millis(450);
// The cache-only parameter and line response were checked in released
// Dux 2.0.0 through 2.2.2 and the reviewed upstream (API 47).
const KNOWN_APIS: &[u32] = &[38, 40, 47];
const BUILTINS: &[&str] = &["betterlyrics", "unison", "lyricsplus", "kugou", "lrclib", "youtubemusic"];

#[derive(Debug, Clone)]
pub(super) struct Endpoint {
    socket: PathBuf,
    parent: u32,
    ui: u32,
    parent_start: u64,
    ui_start: u64,
}

fn proc_start(pid: u32, uid: u32) -> Option<u64> {
    if pid == 0 || pid > i32::MAX as u32 { return None; }
    let proc = PathBuf::from("/proc").join(pid.to_string());
    if fs::metadata(&proc).ok()?.uid() != uid { return None; }
    let stat = fs::read_to_string(proc.join("stat")).ok()?;
    let tail = stat.rsplit_once(") ")?.1;
    let mut fields = tail.split_whitespace();
    if matches!(fields.next()?, "Z" | "X" | "x") { return None; }
    fields.nth(18)?.parse().ok() // /proc/PID/stat field 22 (starttime)
}

fn owned_file(path: &Path, uid: u32, limit: usize) -> Option<Vec<u8>> {
    let mut file = fs::OpenOptions::new().read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.uid() != uid || meta.len() > limit as u64 { return None; }
    let mut data = Vec::new();
    (&mut file).take(limit as u64 + 1).read_to_end(&mut data).ok()?;
    (data.len() <= limit).then_some(data)
}

fn owned_text(path: &Path, uid: u32) -> Option<String> {
    String::from_utf8(owned_file(path, uid, 1024)?).ok()
}

fn discover_in(runtime: &Path, display: &str, uid: u32) -> Option<Endpoint> {
    if display.is_empty() || !runtime.is_absolute() { return None; }
    let dir = fs::symlink_metadata(runtime).ok()?;
    if !dir.is_dir() || dir.uid() != uid { return None; }
    let mut found = Vec::new();
    for entry in fs::read_dir(runtime).ok()?.take(4096).flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Some(stem) = name.strip_suffix(".session") else { continue };
        let Some(pid) = stem.strip_prefix("dms-").or_else(|| stem.strip_prefix("danklinux-")) else { continue };
        let Ok(parent) = pid.parse::<u32>() else { continue };
        if owned_text(&entry.path(), uid).is_none_or(|s| s.trim() != display) { continue; }
        let Some(ui) = owned_text(&runtime.join(format!("{stem}.pid")), uid).and_then(|s| s.trim().parse::<u32>().ok()) else { continue };
        let Some(parent_start) = proc_start(parent, uid) else { continue };
        let Some(ui_start) = proc_start(ui, uid) else { continue };
        // Newer Dux versions record both process start times. Reject stale
        // reused PIDs when present. Older versions are checked using live
        // PIDs plus SO_PEERCRED and rechecked immediately before access.
        let start_path = runtime.join(format!("{stem}.start"));
        if fs::symlink_metadata(&start_path).is_ok() {
            let Some(text) = owned_text(&start_path, uid) else { continue };
            let parts: Vec<_> = text.split_whitespace().collect();
            if parts.len() != 2 || parts[0].parse::<u64>().ok() != Some(parent_start)
                || parts[1].parse::<u64>().ok() != Some(ui_start) { continue; }
        }
        let socket = runtime.join(format!("{stem}.sock"));
        let Ok(meta) = fs::symlink_metadata(&socket) else { continue };
        if !meta.file_type().is_socket() || meta.uid() != uid { continue; }
        found.push(Endpoint { socket, parent, ui, parent_start, ui_start });
    }
    // Do not guess if multiple live backends claim the same Wayland display.
    (found.len() == 1).then(|| found.remove(0))
}

pub(super) fn discover() -> Option<Endpoint> {
    // Temporary diagnostic opt-out until the preferences UI in Batch 3.
    if std::env::var_os("SCREENSHAVER_DISABLE_DUX_LYRICS").is_some_and(|v| v == "1") { return None; }
    let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    let display = std::env::var("WAYLAND_DISPLAY").ok()?;
    discover_in(&runtime, &display, unsafe { libc::geteuid() })
}

fn live(endpoint: &Endpoint, uid: u32) -> bool {
    proc_start(endpoint.parent, uid) == Some(endpoint.parent_start)
        && proc_start(endpoint.ui, uid) == Some(endpoint.ui_start)
        && fs::symlink_metadata(&endpoint.socket).is_ok_and(|m| m.uid() == uid && m.file_type().is_socket())
}

fn remaining(deadline: Instant) -> io::Result<Duration> {
    deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())
        .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "Dux IPC deadline"))
}

// Nonblocking connect, bounded even if a local server has a full accept queue.
fn connect(endpoint: &Endpoint, deadline: Instant, uid: u32) -> io::Result<UnixStream> {
    if !live(endpoint, uid) {
        return Err(io::Error::new(io::ErrorKind::NotConnected, "Dux session not live"));
    }
    let bytes = endpoint.socket.as_os_str().as_bytes();
    let mut addr: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    if bytes.is_empty() || bytes.len() >= addr.sun_path.len() || bytes.contains(&0) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid Dux socket path"));
    }
    addr.sun_family = libc::AF_UNIX as libc::sa_family_t;
    for (dst, byte) in addr.sun_path.iter_mut().zip(bytes) { *dst = *byte as libc::c_char; }
    let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC, 0) };
    if fd < 0 { return Err(io::Error::last_os_error()); }
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    let raw = fd.as_raw_fd();
    let addr_len = (std::mem::offset_of!(libc::sockaddr_un, sun_path) + bytes.len() + 1) as libc::socklen_t;
    let status = unsafe { libc::connect(raw, (&addr as *const libc::sockaddr_un).cast(), addr_len) };
    if status < 0 {
        let err = io::Error::last_os_error();
        // AF_UNIX EAGAIN means the queue is full: fall back rather than wait.
        if err.raw_os_error() != Some(libc::EINPROGRESS) { return Err(err); }
        let mut pollfd = libc::pollfd { fd: raw, events: libc::POLLOUT, revents: 0 };
        let ms = remaining(deadline)?.as_millis().max(1).min(i32::MAX as u128) as i32;
        let ready = unsafe { libc::poll(&mut pollfd, 1, ms) };
        if ready <= 0 {
            return Err(if ready == 0 { io::Error::new(io::ErrorKind::TimedOut, "Dux IPC connect") } else { io::Error::last_os_error() });
        }
        let mut error: libc::c_int = 0;
        let mut len = std::mem::size_of_val(&error) as libc::socklen_t;
        if unsafe { libc::getsockopt(raw, libc::SOL_SOCKET, libc::SO_ERROR, (&mut error as *mut libc::c_int).cast(), &mut len) } < 0 {
            return Err(io::Error::last_os_error());
        }
        if error != 0 { return Err(io::Error::from_raw_os_error(error)); }
    }
    let mut cred: libc::ucred = unsafe { std::mem::zeroed() };
    let mut len = std::mem::size_of_val(&cred) as libc::socklen_t;
    if unsafe { libc::getsockopt(raw, libc::SOL_SOCKET, libc::SO_PEERCRED, (&mut cred as *mut libc::ucred).cast(), &mut len) } < 0 {
        return Err(io::Error::last_os_error());
    }
    if cred.uid != uid || cred.pid != endpoint.parent as libc::pid_t || !live(endpoint, uid) {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Dux peer does not match current session"));
    }
    let stream = UnixStream::from(fd);
    stream.set_nonblocking(false)?;
    Ok(stream)
}

// Each frame is newline-delimited JSON. Limit both bytes and wall time,
// including when a peer sends an unterminated or very slowly dripped frame.
fn read_frame(reader: &mut BufReader<UnixStream>, deadline: Instant) -> io::Result<Vec<u8>> {
    let mut frame = Vec::new();
    loop {
        reader.get_ref().set_read_timeout(Some(remaining(deadline)?))?;
        let buf = reader.fill_buf()?;
        if buf.is_empty() { return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "Dux IPC closed")); }
        let newline = buf.iter().position(|b| *b == b'\n');
        let n = newline.map_or(buf.len(), |i| i + 1);
        if frame.len().saturating_add(n) > MAX_FRAME {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "oversized Dux response"));
        }
        frame.extend_from_slice(&buf[..n]);
        reader.consume(n);
        if newline.is_some() { return Ok(frame); }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Greeting { api_version: u32, capabilities: Vec<String> }
#[derive(Deserialize)]
struct Reply { id: Option<u32>, result: Option<DuxResult>, error: Option<String> }

#[derive(Deserialize)]
struct DuxResult {
    #[serde(default)] found: bool,
    #[serde(default)] cached: bool,
    #[serde(default)] source: String,
    #[serde(default)] instrumental: bool,
    #[serde(default)] title: String,
    #[serde(default)] artist: String,
    #[serde(default)] album: String,
    #[serde(default)] duration_ms: u64,
    #[serde(default)] synced: Option<Vec<DuxLine>>,
    #[serde(default)] attribution: Option<timing::LyricsAttribution>,
    #[serde(default)] voices: Option<std::collections::BTreeMap<String, timing::LyricsVoice>>,
}

#[derive(Deserialize)]
struct DuxLine {
    #[serde(default)] t: Option<f64>,
    #[serde(default)] e: Option<f64>,
    x: String,
    #[serde(default)] background: bool,
    #[serde(default)] voice: Option<String>,
    #[serde(default)] group: Option<i64>,
    #[serde(default)] w: Option<Vec<DuxWord>>,
}
#[derive(Deserialize)]
struct DuxWord {
    #[serde(default)] t: Option<f64>,
    #[serde(default)] e: Option<f64>,
    x: String,
}

#[derive(Deserialize)]
struct ProviderSetting { id: String, #[serde(default)] enabled: bool }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings { media_lyrics_providers: Option<Vec<ProviderSetting>> }

fn providers_from_settings(bytes: &[u8]) -> Option<Vec<String>> {
    let settings: Settings = serde_json::from_slice(bytes).ok()?;
    let Some(rows) = settings.media_lyrics_providers else {
        return Some(BUILTINS.iter().map(|s| s.to_string()).collect());
    };
    let mut ids = Vec::new();
    for row in rows {
        if row.enabled && BUILTINS.contains(&row.id.as_str()) && !ids.contains(&row.id) {
            ids.push(row.id);
        }
    }
    Some(ids)
}

// Match the enabled built-in provider order supplied by Dux's own UI.
// Do not request an external provider plugin or read any lyrics cache files.
fn enabled_providers(uid: u32) -> Option<Vec<String>> {
    let home = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))?;
    let path = home.join("dms/settings.json");
    match fs::symlink_metadata(&path) {
        Ok(_) => providers_from_settings(&owned_file(&path, uid, MAX_FRAME)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Some(BUILTINS.iter().map(|s| s.to_string()).collect()),
        Err(_) => None,
    }
}

fn request_json(track: &TrackInformation, providers: &[String]) -> serde_json::Value {
    // Dux uses Math.round(track duration in seconds) as part of its cache key.
    let duration = (track.duration.as_secs_f64() + 0.5).floor() as u64;
    json!({"id": 1, "method": "lyrics.get", "params": {
        "title": track.identity.title, "artist": track.identity.artist,
        "album": track.identity.album, "duration": duration,
        "fileUrl": track.media_url.as_deref().filter(|s| s.starts_with("file://")).unwrap_or(""),
        "allowNetwork": false, "providers": providers
    }})
}

fn request(endpoint: &Endpoint, track: &TrackInformation, providers: &[String], deadline: Instant) -> io::Result<Option<DuxResult>> {
    let uid = unsafe { libc::geteuid() };
    let stream = connect(endpoint, deadline, uid)?;
    let result = exchange(stream, track, providers, deadline)?;
    if !live(endpoint, uid) {
        return Err(io::Error::new(io::ErrorKind::NotConnected, "Dux session stopped"));
    }
    Ok(result)
}

fn exchange(stream: UnixStream, track: &TrackInformation, providers: &[String], deadline: Instant) -> io::Result<Option<DuxResult>> {
    let mut reader = BufReader::new(stream);
    let greeting: Greeting = serde_json::from_slice(&read_frame(&mut reader, deadline)?)?;
    if !KNOWN_APIS.contains(&greeting.api_version) || !greeting.capabilities.iter().any(|c| c == "lyrics") {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "Dux cache-only lyrics API not verified"));
    }
    let mut bytes = serde_json::to_vec(&request_json(track, providers))?;
    bytes.push(b'\n');
    reader.get_ref().set_write_timeout(Some(remaining(deadline)?))?;
    reader.get_mut().write_all(&bytes)?;
    let reply: Reply = serde_json::from_slice(&read_frame(&mut reader, deadline)?)?;
    if reply.id != Some(1) || reply.error.is_some() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Dux lyrics reply unavailable"));
    }
    Ok(reply.result)
}

fn normalize(track: &TrackInformation, result: DuxResult, providers: &[String]) -> Option<ResolvedLyrics> {
    // Only use a cache hit or strictly local sidecar; no automatic online
    // delegated lookup, even if a future implementation returns other data.
    if !result.found || (!result.cached && result.source != "sidecar") || result.source.is_empty() { return None; }
    if result.source != "sidecar" && !providers.contains(&result.source) { return None; }
    let from_unison=super::presentation::identifies_unison(&result.source,&result.attribution.clone().unwrap_or_default());
    if from_unison && (!super::settings::UNISON_CREDITS_READY||!providers.iter().any(|p|p=="unison")||
        result.attribution.as_ref().and_then(super::presentation::validated_credits).is_none()){return None}
    if !recording_matches(track, &result.title, &result.artist, &result.album,
        result.duration_ms as f64 / 1000.0) { return None; }
    let source = result.source;
    let mut timed = TimedLyrics {
        source: format!("Dux/{source}"),
        upstream_source: Some(source),
        attribution: result.attribution.unwrap_or_default(),
        voices: result.voices.unwrap_or_default(),
        instrumental: result.instrumental,
        ..Default::default()
    };
    if !timed.instrumental {
        for line in result.synced.unwrap_or_default() {
            let Some(start) = timing::seconds(line.t) else { continue };
            if start > track_limit(track) { continue; }
            // Dux's generic w array does not label each fragment as a word
            // or syllable; retain its precise timestamps without guessing.
            let spans = timing::aligned_spans(&line.x, line.w.unwrap_or_default().into_iter().map(|word| (
                word.x, timing::seconds(word.t), timing::seconds(word.e),
            )), timing::TimingGranularity::Segment);
            timed.lines.push(timing::TimedLyricLine {
                text: line.x, start, end: timing::seconds(line.e), spans,
                background: line.background, voice: line.voice,
                group: line.group.and_then(|g| u64::try_from(g).ok()).filter(|g| *g > 0),
            });
        }
    }
    Some(ResolvedLyrics::from_timing(timed.validated(track_limit(track))?))
}

// Ok(None) is a verified cache miss; Err means the socket/API was not
// available. The caller only waits through a short grace period on a miss.
pub(super) fn lookup(endpoint: &Endpoint, track: &TrackInformation, policy: &super::settings::LookupPolicy) -> io::Result<Option<ResolvedLyrics>> {
    let uid = unsafe { libc::geteuid() };
    if !policy.reuse_dux_cache || policy.online.is_empty() { return Ok(None); }
    let mut providers = enabled_providers(uid).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Dux provider settings unavailable"))?;
    // Dux-only cache providers remain available under explicit reuse permission;
    // disabled direct LRCLIB is also removed from its cache lookup.
    providers.retain(|id| id != "lrclib" || policy.online.iter().any(|enabled| enabled == "lrclib"));
    providers.retain(|id| id != "unison" || (super::settings::UNISON_CREDITS_READY && policy.online.iter().any(|p|p=="unison")));
    if providers.is_empty() { return Ok(None); }
    let mut requested = track.clone();
    if !policy.local.enabled { requested.media_url = None; }
    let result = request(endpoint, &requested, &providers, Instant::now() + IPC_TIMEOUT)?
        .filter(|result| policy.local.enabled || result.source != "sidecar");
    Ok(result.and_then(|result| normalize(track, result, &providers)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{os::unix::net::UnixListener, sync::atomic::{AtomicUsize, Ordering}, thread};

    fn track() -> TrackInformation {
        TrackInformation {
            art_url: None, media_url: None,
            identity: super::super::TrackIdentity {
                title: "Test composition".into(), artist: "Synthetic artist".into(), album: "Fixture".into(),
                duration_milliseconds: 61_600,
            }, duration: Duration::from_millis(61_600),
        }
    }
    fn fixture(s: &str) -> DuxResult { serde_json::from_str(s).unwrap() }
    #[test]
    fn unison_cache_replies_require_opt_in_and_linked_credits() {
        let result=fixture(r#"{"found":true,"cached":true,"source":"unison","title":"Test composition","artist":"Synthetic artist","album":"Fixture","durationMs":61600,"synced":[{"t":1,"e":2,"x":"fixture"}]}"#);
        assert!(normalize(&track(),result,&["unison".into()]).is_none());
        let good=||fixture(r#"{"found":true,"cached":true,"source":"unison","title":"Test composition","artist":"Synthetic artist","album":"Fixture","durationMs":61600,"synced":[{"t":1,"e":2,"x":"fixture"}],"attribution":{"name":"Unison","url":"https://unison.betterlyrics.org/song/AbcDEF123_-","contributor":"Fixture","contributor_url":"https://unison.betterlyrics.org/curator/fixture-key"}}"#);
        assert!(normalize(&track(),good(),&["unison".into()]).is_some());
        assert!(normalize(&track(),good(),&["lrclib".into()]).is_none());
    }
    #[test]
    fn dux_request_explicitly_cache_only_and_rounded() {
        let req = request_json(&track(), &["lrclib".into()]);
        assert_eq!(req["method"], "lyrics.get");
        assert_eq!(req["params"]["allowNetwork"], false);
        assert_eq!(req["params"]["duration"], 62);
        assert_eq!(req["params"]["providers"], json!(["lrclib"]));
    }
    #[test]
    fn dux_settings_only_enabled_builtin_sources() {
        assert_eq!(providers_from_settings(br#"{"mediaLyricsProviders":[{"id":"lrclib","enabled":true},{"id":"betterlyrics","enabled":false},{"id":"plugin_example","enabled":true}]}"#),
            Some(vec!["lrclib".into()]));
        assert_eq!(providers_from_settings(br#"{"mediaLyricsProviders":[]}"#), Some(vec![]));
        assert!(providers_from_settings(b"malformed").is_none());
    }
    #[test]
    fn dux_cache_hit_normalizes_line_and_explicit_timing() {
        let result = fixture(r#"{"found":true,"source":"lrclib","cached":true,"synced":[{"t":1.5,"e":2.3,"x":"fixture one"},{"t":5,"x":"fixture two","w":[{"t":5.1,"e":5.4,"x":"fixture"}]}]}"#);
        let lyrics = normalize(&track(), result, &["lrclib".into()]).unwrap();
        assert_eq!(lyrics.lines.len(), 2);
        assert_eq!(lyrics.intervals.len(), 2);
        assert_eq!(lyrics.lines[0].timestamp, Duration::from_millis(1500));
        assert_eq!(lyrics.intervals[1].end, Duration::from_millis(5400));
    }
    #[test]
    fn dux_preserves_generic_segments_backing_parts_and_attribution() {
        let result = fixture(r#"{"found":true,"cached":true,"source":"betterlyrics",
          "attribution":{"name":"Fixture contributor","url":"https://example.invalid"},
          "voices":{"lead":{"name":"Lead","type":"person"},"back":{"name":"Backing"}},
          "synced":[
            {"t":1,"e":3,"x":"é 日","voice":"lead","group":4,"w":[{"t":1,"e":1.25,"x":"é "},{"t":1.25,"e":2,"x":"日"}]},
            {"t":1.2,"e":1.8,"x":"back","background":true,"voice":"back","group":4},
            {"t":4,"x":""}
          ]}"#);
        let result = normalize(&track(), result, &["betterlyrics".into()]).unwrap();
        let timing = &result.timed_lyrics.as_ref().unwrap().primary;
        assert_eq!(timing.granularity, super::timing::TimingGranularity::Segment);
        assert_eq!(timing.attribution.name, "Fixture contributor");
        assert_eq!(timing.voices["lead"].name, "Lead");
        assert_eq!(timing.lines[0].group, Some(4));
        assert_eq!(timing.lines[0].spans[1].start, Duration::from_millis(1250));
        assert_eq!(timing.lines[0].span_text(&timing.lines[0].spans[1]), Some("日"));
        assert!(timing.lines[1].background);
        assert_eq!(timing.lines[1].voice.as_deref(), Some("back"));
        assert!(timing.lines[2].is_break());
        assert_eq!(result.lines.len(), 2); // main text and explicit break only
        assert_eq!(result.intervals.len(), 2);
    }

    #[test]
    fn dux_rejects_uncached_online_and_wrong_recording() {
        let providers = ["lrclib".into()];
        assert!(normalize(&track(), fixture(r#"{"found":true,"source":"lrclib","synced":[{"t":1,"x":"fixture"}]}"#), &providers).is_none());
        assert!(normalize(&track(), fixture(r#"{"found":true,"cached":true,"source":"lrclib","title":"other","synced":[{"t":1,"x":"fixture"}]}"#), &providers).is_none());
        assert!(normalize(&track(), fixture(r#"{"found":true,"cached":true,"source":"lrclib","synced":[{"t":1,"x":"fixture"}]}"#), &[]).is_none());
    }

    struct FixtureDir(PathBuf);
    impl Drop for FixtureDir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    fn endpoint_fixture() -> (FixtureDir, Endpoint, UnixListener) {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let pid = std::process::id();
        let root = std::env::temp_dir().join(format!("ss-dux-{pid}-{}", COUNTER.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&root).unwrap();
        let dir = FixtureDir(root);
        let base = dir.0.join(format!("dms-{pid}"));
        fs::write(base.with_extension("session"), "wayland-test").unwrap();
        fs::write(base.with_extension("pid"), pid.to_string()).unwrap();
        let socket = base.with_extension("sock");
        let server = UnixListener::bind(socket).unwrap();
        let uid = unsafe { libc::geteuid() };
        assert!(discover_in(&dir.0, "other-display", uid).is_none());
        let endpoint = discover_in(&dir.0, "wayland-test", uid).unwrap();
        (dir, endpoint, server)
    }

    #[test]
    fn dux_ipc_requests_cache_only() {
        let (client, mut peer) = UnixStream::pair().unwrap();
        let worker = thread::spawn(move || {
            peer.write_all(concat!(r#"{"apiVersion":47,"capabilities":["lyrics"]}"#, "\n").as_bytes()).unwrap();
            let mut line = String::new();
            BufReader::new(&peer).read_line(&mut line).unwrap();
            let request: serde_json::Value = serde_json::from_str(&line).unwrap();
            assert_eq!(request["params"]["allowNetwork"], false);
            peer.write_all(concat!(r#"{"id":1,"result":{"found":true,"cached":true,"source":"lrclib","synced":[{"t":1,"e":2,"x":"fixture"}]}}"#, "\n").as_bytes()).unwrap();
        });
        let result = exchange(client, &track(), &["lrclib".into()], Instant::now() + Duration::from_secs(2)).unwrap().unwrap();
        assert!(result.found);
        worker.join().unwrap();
    }

    #[test]
    fn dux_unknown_api_does_not_send_lyrics_request() {
        let (client, mut peer) = UnixStream::pair().unwrap();
        let worker = thread::spawn(move || {
            peer.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
            peer.write_all(concat!(r#"{"apiVersion":999,"capabilities":["lyrics"]}"#, "\n").as_bytes()).unwrap();
            assert_eq!(peer.read(&mut [0u8; 1]).unwrap(), 0);
        });
        assert!(exchange(client, &track(), &["lrclib".into()], Instant::now() + Duration::from_secs(2)).is_err());
        worker.join().unwrap();
    }

    #[test]
    fn dux_stalled_greeting_has_bounded_deadline() {
        let (client, _peer) = UnixStream::pair().unwrap();
        let now = Instant::now();
        assert!(exchange(client, &track(), &["lrclib".into()], now + Duration::from_millis(80)).is_err());
        assert!(now.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn dux_does_not_select_stale_session_without_live_socket() {
        let uid = unsafe { libc::geteuid() };
        let pid = std::process::id();
        let root = std::env::temp_dir().join(format!("ss-dux-stale-{pid}"));
        fs::create_dir(&root).unwrap();
        let dir = FixtureDir(root);
        let base = dir.0.join(format!("dms-{pid}"));
        fs::write(base.with_extension("session"), "wayland-test").unwrap();
        fs::write(base.with_extension("pid"), pid.to_string()).unwrap();
        fs::write(base.with_extension("sock"), "not a socket").unwrap();
        assert!(discover_in(&dir.0, "wayland-test", uid).is_none());
        assert!(discover_in(&dir.0, "other", uid).is_none());
    }

    #[test]
    #[ignore = "requires filesystem Unix socket bind; run explicitly on the development host"]
    fn dux_live_session_socket_peer_verification() {
        let (_dir, endpoint, listener) = endpoint_fixture();
        let worker = thread::spawn(move || {
            let (mut peer, _) = listener.accept().unwrap();
            peer.write_all(concat!(r#"{"apiVersion":47,"capabilities":["lyrics"]}"#, "\n").as_bytes()).unwrap();
            let mut line = String::new();
            BufReader::new(&peer).read_line(&mut line).unwrap();
            let request: serde_json::Value = serde_json::from_str(&line).unwrap();
            assert_eq!(request["params"]["allowNetwork"], false);
            peer.write_all(concat!(r#"{"id":1,"result":{"found":true,"cached":true,"source":"lrclib","synced":[{"t":1,"e":2,"x":"fixture"}]}}"#, "\n").as_bytes()).unwrap();
        });
        let result = request(&endpoint, &track(), &["lrclib".into()], Instant::now() + Duration::from_secs(2)).unwrap().unwrap();
        assert!(result.found);
        worker.join().unwrap();
    }
}
