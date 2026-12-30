use mpris::{PlaybackStatus, Player, PlayerFinder};
use serde::Deserialize;
use std::{collections::VecDeque, io::Read};
#[path = "manage_lyrics_dux.rs"]
mod dux;
#[path = "manage_lyrics_timing.rs"]
pub mod timing;
pub use timing::{TimedLyrics, TimedLyricsSnapshot};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Mutex, OnceLock, mpsc,
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const LRCLIB_GET_URL: &str = "https://lrclib.net/api/get";
const LRCMUX_GET_URL: &str = "https://api.lrcmux.dev/get";
const POSITION_POLL_INTERVAL: Duration = Duration::from_millis(50);
const METADATA_POLL_INTERVAL: Duration = Duration::from_millis(500);
const PLAYER_SCAN_INTERVAL: Duration = Duration::from_millis(500);
const FALLBACK_CLOCK_MIN_TRUSTED_POSITION: Duration = Duration::from_secs(5);
const RETRIEVAL_BUDGET: Duration = Duration::from_secs(12);
const HTTP_ATTEMPT_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_LYRICS_BYTES: usize = 2 * 1024 * 1024;
const DUX_CACHE_GRACE: Duration = Duration::from_millis(650);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackProgress {
    pub position: Duration,
    pub duration: Duration,
    pub observed_at: Instant,
    pub playing: bool,
}

impl TrackProgress {
    pub fn fraction(&self) -> f64 {
        if self.duration.is_zero() { return 0.0; }
        (self.position.saturating_add(if self.playing { self.observed_at.elapsed() } else { Duration::ZERO })
            .as_secs_f64() / self.duration.as_secs_f64()).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LyricsState {
    /// Current MPRIS metadata, independent of synchronized lyric availability.
    pub track_metadata: Option<LyricsTrackMetadata>,
    /// Immutable, provider-independent timing for the current track. Existing
    /// renderers continue reading previous/current/next and progress.
    pub timed_lyrics: Option<Arc<TimedLyricsSnapshot>>,
    pub previous: Option<String>,
    pub current: Option<String>,
    pub next: Option<String>,
    pub progress: Option<TrackProgress>,
    pub seekable: bool,
    pub can_go_previous: bool,
    pub can_go_next: bool,
}

/// Metadata for the Windowshader native title; published by the MPRIS worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricsTrackMetadata {
    pub art_url: Option<String>,
    pub media_url: Option<String>,
    pub album: String,
    pub duration_ms: u64,
    pub artist: String,
    pub title: String,
    pub playing: bool,
}

impl LyricsState {
    pub fn same_text(&self, other: &Self) -> bool {
        self.previous == other.previous && self.current == other.current
            && self.next == other.next
    }
}

pub type SharedLyricsState = Arc<Mutex<LyricsState>>;

/// Lightweight title-only MPRIS observer. Used only when the production lyrics
/// manager is disabled, so the two observers never compete for player selection.
/// D-Bus operations stay on the worker thread, never on the render thread.
pub struct WindowTitleMusicMonitor {
    state: Arc<Mutex<Option<LyricsTrackMetadata>>>,
    running: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl WindowTitleMusicMonitor {
    pub fn start() -> Result<Self, String> {
        PlayerFinder::new().map_err(|error| format!(
            "Unable to connect to session D-Bus for Windowshader music metadata: {}", error
        ))?;
        let state = Arc::new(Mutex::new(None));
        let running = Arc::new(AtomicBool::new(true));
        let worker_state = Arc::clone(&state);
        let worker_running = Arc::clone(&running);
        let worker = thread::Builder::new()
            .name("screenshaver-title-mpris".into())
            .spawn(move || {
                let mut active_player: Option<Player> = None;
                while worker_running.load(Ordering::Acquire) {
                    // Follow the same playing-player preference as LyricsManager.
                    if let Some(player) = active_player.as_ref() {
                        match player.get_playback_status() {
                            Ok(PlaybackStatus::Paused)
                                if matches!(find_playing_player(), Ok(Some(ref candidate))
                                    if candidate.identity() != player.identity()) => {
                                active_player = None;
                                if let Ok(mut snapshot) = worker_state.lock() { *snapshot = None; }
                            }
                            Ok(PlaybackStatus::Playing) | Ok(PlaybackStatus::Paused) => {
                                let playing = player.get_playback_status().ok()
                                    == Some(PlaybackStatus::Playing);
                                if let Ok(metadata) = player.get_metadata() {
                                    let artist = metadata.artists()
                                        .and_then(|artists| artists.first().copied())
                                        .unwrap_or("").to_string();
                                    let title = metadata.title().unwrap_or("").to_string();
                                    if let Ok(mut snapshot) = worker_state.lock() {
                                        *snapshot = Some(LyricsTrackMetadata {
                                            artist, title, playing,
                                            art_url: metadata.art_url().filter(|url| !url.trim().is_empty()).map(str::to_owned),
                                            media_url: None,
                                            album: metadata.album_name().unwrap_or("").to_owned(),
                                            duration_ms: metadata.length().map_or(0, |value| value.as_millis() as u64),
                                        });
                                    }
                                }
                            }
                            _ => {
                                active_player = None;
                                if let Ok(mut snapshot) = worker_state.lock() { *snapshot = None; }
                            }
                        }
                    }
                    if active_player.is_none() {
                        if let Ok(Some(player)) = find_playing_player() {
                            active_player = Some(player);
                        }
                    }
                    thread::sleep(METADATA_POLL_INTERVAL);
                }
                if let Ok(mut snapshot) = worker_state.lock() { *snapshot = None; }
            })
            .map_err(|error| format!("Unable to start Windowshader music observer: {}", error))?;
        Ok(Self { state, running, worker: Some(worker) })
    }

    pub fn current_metadata(&self) -> Option<LyricsTrackMetadata> {
        self.state.lock().ok().and_then(|snapshot| snapshot.clone())
    }
}

impl Drop for WindowTitleMusicMonitor {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Release);
        if let Some(worker) = self.worker.take() { let _ = worker.join(); }
    }
}


#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VocalTimingState {
    pub available: bool,
    pub active: bool,
    pub current_line: Option<String>,
}

pub type SharedVocalTimingState = Arc<Mutex<VocalTimingState>>;

pub fn shared_audio_motion_vocal_timing_state() -> SharedVocalTimingState {
    static SHARED: OnceLock<SharedVocalTimingState> = OnceLock::new();
    Arc::clone(SHARED.get_or_init(|| Arc::new(Mutex::new(VocalTimingState::default()))))
}

/// A seek request is interpreted by the MPRIS worker, never by the renderer.
/// `fraction` is normalized to the current track duration.
#[derive(Debug, Clone, Copy)]
struct SeekRequest {
    fraction: f64,
}

#[derive(Debug, Clone)]
pub struct LyricsSeekHandle {
    sender: mpsc::Sender<SeekRequest>,
    state: SharedLyricsState,
}

impl LyricsSeekHandle {
    /// Returns false if the manager is stopped or no usable duration is known.
    pub fn request_fraction(&self, fraction: f64) -> bool {
        if !fraction.is_finite() { return false; }
        let available = self.state.lock().ok()
            .and_then(|snapshot| snapshot.progress.as_ref().map(|p| snapshot.seekable && !p.duration.is_zero()))
            .unwrap_or(false);
        available && self.sender.send(SeekRequest { fraction: fraction.clamp(0.0, 1.0) }).is_ok()
    }
}

/// Navigation requests are handled on the existing MPRIS worker thread.
#[derive(Debug, Clone, Copy)]
enum NavigationRequest { Previous, Next, TogglePlayback }

#[derive(Debug, Clone)]
pub struct LyricsNavigationHandle {
    sender: mpsc::Sender<NavigationRequest>,
    state: SharedLyricsState,
}

impl LyricsNavigationHandle {
    pub fn previous(&self) -> bool { self.request(NavigationRequest::Previous) }
    pub fn next(&self) -> bool { self.request(NavigationRequest::Next) }
    /// Queue an MPRIS playback toggle without blocking the rendering thread.
    pub fn toggle_playback(&self) -> bool { self.request(NavigationRequest::TogglePlayback) }

    fn request(&self, command: NavigationRequest) -> bool {
        let allowed = self.state.lock().ok().is_some_and(|snapshot| match command {
            NavigationRequest::Previous => snapshot.can_go_previous,
            NavigationRequest::Next => snapshot.can_go_next,
            NavigationRequest::TogglePlayback => true,
        });
        allowed && self.sender.send(command).is_ok()
    }
}

pub struct LyricsManager {
    state: SharedLyricsState,
    vocal_timing_state: SharedVocalTimingState,
    seek_sender: mpsc::Sender<SeekRequest>,
    navigation_sender: mpsc::Sender<NavigationRequest>,
    running: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl LyricsManager {
    pub fn start() -> Result<Self, String> {
        // Verify that the session D-Bus is reachable before reporting a
        // successfully started manager. The worker owns all later MPRIS access.
        PlayerFinder::new().map_err(|error| {
            format!(
                "Unable to connect to the session D-Bus for MPRIS discovery: {}",
                error
            )
        })?;

        let state = Arc::new(Mutex::new(LyricsState::default()));
        let vocal_timing_state = shared_audio_motion_vocal_timing_state();
        let running = Arc::new(AtomicBool::new(true));
        let (seek_sender, seek_receiver) = mpsc::channel::<SeekRequest>();
        let (navigation_sender, navigation_receiver) = mpsc::channel::<NavigationRequest>();
        let worker_state = Arc::clone(&state);
        let worker_vocal_timing_state = Arc::clone(&vocal_timing_state);
        let worker_running = Arc::clone(&running);

        let worker = thread::Builder::new()
            .name("screenshaver-lyrics".to_string())
            .spawn(move || {
                run_worker(worker_state, worker_vocal_timing_state, worker_running, seek_receiver, navigation_receiver);
            })
            .map_err(|error| format!("Unable to start lyrics worker: {}", error))?;

        log_information("[LYRICS] Production lyrics manager started");

        Ok(Self {
            state,
            vocal_timing_state,
            seek_sender,
            navigation_sender,
            running,
            worker: Some(worker),
        })
    }

    pub fn seek_handle(&self) -> LyricsSeekHandle {
        LyricsSeekHandle { sender: self.seek_sender.clone(), state: Arc::clone(&self.state) }
    }

    pub fn navigation_handle(&self) -> LyricsNavigationHandle {
        LyricsNavigationHandle { sender: self.navigation_sender.clone(), state: Arc::clone(&self.state) }
    }

    pub fn shared_state(&self) -> SharedLyricsState {
        Arc::clone(&self.state)
    }

    pub fn current_state(&self) -> LyricsState {
        self.state
            .lock()
            .map(|state| state.clone())
            .unwrap_or_default()
    }

    pub fn shared_vocal_timing_state(&self) -> SharedVocalTimingState {
        Arc::clone(&self.vocal_timing_state)
    }

    pub fn current_vocal_timing_state(&self) -> VocalTimingState {
        self.vocal_timing_state
            .lock()
            .map(|state| state.clone())
            .unwrap_or_default()
    }
}

impl Drop for LyricsManager {
    fn drop(&mut self) {
        self.running.store(false, Ordering::SeqCst);

        if let Some(worker) = self.worker.take() {
            if worker.join().is_err() {
                log_warning("[LYRICS] Lyrics worker terminated unexpectedly");
            }
        }

        log_information("[LYRICS] Production lyrics manager stopped");
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LrclibResponse {
    track_name: String,
    artist_name: String,
    album_name: String,
    duration: f64,
    instrumental: bool,
    synced_lyrics: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LrcmuxResponse {
    track: LrcmuxTrack,
    meta: LrcmuxMeta,
    #[serde(default)]
    lines: Option<Vec<LrcmuxLine>>,
}

#[derive(Debug, Deserialize)]
struct LrcmuxTrack {
    title: String,
    artist: String,
    album: String,
    duration: i64,
    #[serde(default)]
    isrc: String,
}

#[derive(Debug, Deserialize)]
struct LrcmuxMeta {
    #[serde(default)]
    source: Option<LrcmuxSource>,
    #[serde(default)]
    level: String,
    #[serde(default)]
    instrumental: bool,
}

#[derive(Debug, Deserialize)]
struct LrcmuxSource {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    url: String,
}

#[derive(Debug, Deserialize)]
struct LrcmuxLine {
    text: String,
    #[serde(default)]
    start: Option<i64>,
    #[serde(default)]
    end: Option<i64>,
    #[serde(default)]
    words: Option<Vec<LrcmuxWord>>,
}

#[derive(Debug, Deserialize)]
struct LrcmuxWord {
    text: String,
    #[serde(default)]
    start: Option<i64>,
    #[serde(default)]
    end: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TrackIdentity {
    title: String,
    artist: String,
    album: String,
    duration_milliseconds: u128,
}

#[derive(Debug, Clone)]
struct TrackInformation {
    art_url: Option<String>,
    media_url: Option<String>,
    identity: TrackIdentity,
    duration: Duration,
}

#[derive(Debug, Clone)]
struct SynchronizedLine {
    timestamp: Duration,
    text: String,
}

#[derive(Debug, Clone)]
struct VocalInterval {
    start: Duration,
    end: Duration,
    text: String,
}

// Retain the immutable normalized result alongside compatibility projections.
// This preserves both source timelines through the worker and cache while the
// current overlay continues to consume the existing line-only interface.
#[derive(Debug, Clone, Default)]
struct ResolvedLyrics {
    lines: Vec<SynchronizedLine>,
    intervals: Vec<VocalInterval>,
    source: String,
    instrumental: bool,
    timed_lyrics: Option<Arc<TimedLyricsSnapshot>>,
}

impl ResolvedLyrics {
    fn from_timing(timed: TimedLyrics) -> Self {
        let mut lines = Vec::new();
        let mut intervals = Vec::new();
        for line in &timed.lines {
            if !line.background {
                // Keep explicit blank stanza markers in the legacy projection.
                lines.push(SynchronizedLine { timestamp: line.start, text: line.text.clone() });
            }
            if line.is_break() { continue; }
            if let Some(end) = line.end {
                // Preserve Batch 1's line endpoint preference. Granular
                // interval projection can be selected separately in Batch 6.
                intervals.push(VocalInterval { start: line.start, end, text: line.text.clone() });
            } else {
                for span in &line.spans {
                    if let (Some(end), Some(text)) = (span.end, line.span_text(span)) {
                        intervals.push(VocalInterval { start: span.start, end, text: text.to_string() });
                    }
                }
            }
        }
        intervals.sort_by_key(|interval| interval.start);
        let source = timed.source.clone();
        let instrumental = timed.instrumental;
        Self {
            lines, intervals, source, instrumental,
            timed_lyrics: Some(Arc::new(TimedLyricsSnapshot {
                primary: Arc::new(timed), alternate: None,
            })),
        }
    }

    fn attach_alternate(&mut self, alternate: &ResolvedLyrics) {
        if let (Some(primary), Some(other)) = (&self.timed_lyrics, &alternate.timed_lyrics) {
            self.timed_lyrics = Some(Arc::new(TimedLyricsSnapshot {
                primary: Arc::clone(&primary.primary),
                alternate: Some(Arc::clone(&other.primary)),
            }));
        }
    }
}

#[derive(Debug, Clone)]
enum ProviderOutcome {
    Found(ResolvedLyrics),
    Miss,
    Unavailable(String),
}

struct LookupContext {
    generation: u64,
    current_generation: Arc<AtomicU64>,
    running: Arc<AtomicBool>,
    deadline: Instant,
}

impl LookupContext {
    fn active(&self) -> bool {
        self.running.load(Ordering::Acquire)
            && self.current_generation.load(Ordering::Acquire) == self.generation
            && Instant::now() < self.deadline
    }

    fn timeout(&self) -> Result<Duration, String> {
        if !self.active() { return Err("Obsolete or expired lyrics request".into()); }
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() { Err("Lyrics request deadline".into()) }
        else { Ok(remaining.min(HTTP_ATTEMPT_TIMEOUT)) }
    }

    // Short cancellation-aware waits for Dux's cache to populate or backoff.
    fn wait(&self, duration: Duration) -> bool {
        let until = (Instant::now() + duration).min(self.deadline);
        while self.active() && Instant::now() < until {
            thread::sleep(until.saturating_duration_since(Instant::now()).min(Duration::from_millis(40)));
        }
        self.active()
    }
}

#[derive(Clone)]
struct SessionCacheEntry {
    identity: TrackIdentity,
    media_url: Option<String>,
    expires: Instant,
    resolved: ResolvedLyrics,
    bytes: usize,
}

#[derive(Default)]
struct SessionCache {
    entries: VecDeque<SessionCacheEntry>,
    bytes: usize,
}

impl SessionCache {
    const MAX_ENTRIES: usize = 128;
    const MAX_BYTES: usize = 8 * 1024 * 1024;

    fn remove_expired(&mut self, now: Instant) {
        self.entries.retain(|entry| entry.expires > now);
        self.bytes = self.entries.iter().map(|entry| entry.bytes).sum();
    }

    fn get(&mut self, track: &TrackInformation, now: Instant) -> Option<ResolvedLyrics> {
        self.remove_expired(now);
        let i = self.entries.iter().position(|entry| entry.identity == track.identity && entry.media_url == track.media_url)?;
        let entry = self.entries.remove(i)?;
        let result = entry.resolved.clone();
        self.entries.push_back(entry);
        Some(result)
    }

    fn insert(&mut self, track: &TrackInformation, lyrics: &ResolvedLyrics, ttl: Duration, now: Instant) {
        self.remove_expired(now);
        // Dux is the authoritative cache for its results. Never reuse a Dux
        // hit for another lookup when its desktop session is no longer live.
        if lyrics.source.starts_with("Dux/") { return; }
        let bytes = lyrics.lines.iter().map(|l| l.text.len() + std::mem::size_of::<SynchronizedLine>()).sum::<usize>()
            .saturating_add(lyrics.intervals.iter().map(|i| i.text.len() + std::mem::size_of::<VocalInterval>()).sum::<usize>())
            .saturating_add(track.identity.title.len() + track.identity.artist.len() + track.identity.album.len())
            .saturating_add(track.media_url.as_ref().map_or(0, String::len))
            .saturating_add(lyrics.source.len() + std::mem::size_of::<SessionCacheEntry>())
            .saturating_add(lyrics.timed_lyrics.as_ref().map_or(0, |timed| timed.estimated_bytes()));
        if bytes > Self::MAX_BYTES { return; }
        if let Some(i) = self.entries.iter().position(|entry| entry.identity == track.identity && entry.media_url == track.media_url) {
            if let Some(old) = self.entries.remove(i) { self.bytes = self.bytes.saturating_sub(old.bytes); }
        }
        while self.entries.len() >= Self::MAX_ENTRIES || self.bytes.saturating_add(bytes) > Self::MAX_BYTES {
            let Some(old) = self.entries.pop_front() else { break };
            self.bytes = self.bytes.saturating_sub(old.bytes);
        }
        self.entries.push_back(SessionCacheEntry {
            identity: track.identity.clone(), media_url: track.media_url.clone(),
            expires: now + ttl, resolved: lyrics.clone(), bytes,
        });
        self.bytes += bytes;
    }
}

fn session_cache() -> &'static Mutex<SessionCache> {
    static CACHE: OnceLock<Mutex<SessionCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(SessionCache::default()))
}

// Network lookups must never run on the MPRIS polling/seek thread.
// A single retrieval worker prevents unbounded requests when tracks change rapidly.
struct RetrievedTrack {
    generation: u64,
    identity: TrackIdentity,
    lines: Vec<SynchronizedLine>,
    intervals: Vec<VocalInterval>,
    timed_lyrics: Option<Arc<TimedLyricsSnapshot>>,
}

fn start_track_retrieval(
    track: TrackInformation,
    generation: u64,
    current_generation: Arc<AtomicU64>,
    running: Arc<AtomicBool>,
    sender: mpsc::Sender<RetrievedTrack>,
) -> Result<JoinHandle<()>, String> {
    thread::Builder::new()
        .name("screenshaver-lyric-retrieval".into())
        .spawn(move || {
            let context = LookupContext {
                generation, current_generation, running,
                deadline: Instant::now() + RETRIEVAL_BUDGET,
            };
            let result = retrieve_track(&track, &context);
            // An expired deadline may still have yielded useful data; only
            // obsolete generations/shutdown must suppress publication.
            if !context.running.load(Ordering::Acquire)
                || context.current_generation.load(Ordering::Acquire) != generation { return; }
            let _ = sender.send(RetrievedTrack {
                generation, identity: track.identity, lines: result.lines, intervals: result.intervals,
                timed_lyrics: result.timed_lyrics,
            });
        })
        .map_err(|error| format!("Unable to start lyric retrieval: {}", error))
}

fn run_worker(
    state: Arc<Mutex<LyricsState>>,
    vocal_timing_state: Arc<Mutex<VocalTimingState>>,
    running: Arc<AtomicBool>,
    seek_receiver: mpsc::Receiver<SeekRequest>,
    navigation_receiver: mpsc::Receiver<NavigationRequest>,
) {
    let mut last_position_poll = Instant::now() - POSITION_POLL_INTERVAL;
    let mut last_metadata_poll = Instant::now() - METADATA_POLL_INTERVAL;
    let mut last_player_scan = Instant::now() - PLAYER_SCAN_INTERVAL;
    let mut active_player: Option<Player> = None;
    let mut current_track: Option<TrackInformation> = None;
    let mut synchronized_lines: Vec<SynchronizedLine> = Vec::new();
    let mut vocal_intervals: Vec<VocalInterval> = Vec::new();
    let mut last_line_index: Option<usize> = None;
    let mut last_vocal_interval_index: Option<usize> = None;
    // Firefox/regular YouTube can keep reporting Playing while MPRIS Position
    // collapses to zero and mpris:length disappears.  Keep the last trustworthy
    // nonzero position and its monotonic observation time so lyrics can continue
    // across that specific broken-MPRIS state.
    let mut last_trusted_position: Option<(Duration, Instant)> = None;
    let mut fallback_clock_active = false;
    let mut last_seekability_poll = Instant::now() - METADATA_POLL_INTERVAL;
    let mut player_can_seek = false;
    let (retrieval_tx, retrieval_rx) = mpsc::channel::<RetrievedTrack>();
    let mut retrieval_generation = 0u64;
    let current_generation = Arc::new(AtomicU64::new(retrieval_generation));
    let mut retrieval_worker: Option<JoinHandle<()>> = None;
    let mut queued_retrieval: Option<(TrackInformation, u64)> = None;


    while running.load(Ordering::SeqCst) {
        // Process navigation independently of lyrics downloads.
        // Coalesce queued navigation clicks into one command per iteration.
        let mut pending_navigation = None;
        while let Ok(command) = navigation_receiver.try_recv() { pending_navigation = Some(command); }
        if let (Some(command), Some(player)) = (pending_navigation, active_player.as_ref()) {
            let result = match command {
                NavigationRequest::Previous if player.can_go_previous().unwrap_or(false) => Some(player.previous()),
                NavigationRequest::Next if player.can_go_next().unwrap_or(false) => Some(player.next()),
                NavigationRequest::TogglePlayback => match player.get_playback_status() {
                    Ok(PlaybackStatus::Playing) if player.can_pause().unwrap_or(false) => Some(player.pause()),
                    Ok(PlaybackStatus::Paused) if player.can_play().unwrap_or(false) => Some(player.play()),
                    _ => None,
                },
                _ => None,
            };
            if let Some(result) = result {
                if let Err(error) = result {
                    log_warning(&format!("[LYRICS] MPRIS navigation rejected: {}", error));
                } else {
                    last_metadata_poll = Instant::now() - METADATA_POLL_INTERVAL;
                    last_position_poll = Instant::now() - POSITION_POLL_INTERVAL;
                }
            }
        }

        // Keep only the newest click if several arrive before a worker iteration.
        let mut pending_seek = None;
        while let Ok(request) = seek_receiver.try_recv() { pending_seek = Some(request); }
        if let Some(request) = pending_seek {
            if let (Some(player), Some(track)) = (active_player.as_ref(), current_track.as_ref()) {
                if !track.duration.is_zero() && player.can_seek().unwrap_or(false) {
                    // Resolve the track ID at execution time. This prevents a stale
                    // click from targeting a previously selected MPRIS track.
                    match player.get_metadata() {
                        Ok(metadata) => {
                            if let Some(track_id) = metadata.track_id() {
                                // Reject a queued request if the song changed since the
                                // last metadata refresh.
                                let same_track = metadata.title() == Some(track.identity.title.as_str())
                                    && metadata.artists().and_then(|a| a.first().copied())
                                        == Some(track.identity.artist.as_str());
                                if !same_track { continue; }
                                let requested = Duration::from_secs_f64(
                                    track.duration.as_secs_f64() * request.fraction
                                );
                                if let Err(error) = player.set_position(track_id, &requested) {
                                    log_warning(&format!("[LYRICS] MPRIS seek rejected: {}", error));
                                } else {
                                    // Do not claim success in the displayed clock; the
                                    // next position poll reconciles actual player state.
                                    last_position_poll = Instant::now() - POSITION_POLL_INTERVAL;
                        last_seekability_poll = Instant::now() - METADATA_POLL_INTERVAL;
                                    last_trusted_position = None;
                                    fallback_clock_active = false;
                                }
                            }
                        }
                        Err(error) => log_warning(&format!("[LYRICS] Cannot inspect track for seek: {}", error)),
                    }
                }
            }
        }

        if let Some(player) = active_player.as_ref() {
            match player.get_playback_status() {
                Ok(PlaybackStatus::Playing) => {
                    if let Ok(mut snapshot) = state.lock() {
                        if let Some(metadata) = snapshot.track_metadata.as_mut() {
                            metadata.playing = true;
                        }
                    }
                }
                // Retain paused playback controls unless another MPRIS player is
                // actively playing. A paused Spotify instance must not monopolize
                // lyrics after kew starts playback.
                Ok(PlaybackStatus::Paused) => {
                    if last_player_scan.elapsed() >= PLAYER_SCAN_INTERVAL {
                        last_player_scan = Instant::now();
                        match find_playing_player() {
                            Ok(Some(candidate)) if candidate.identity() != player.identity() => {
                                log_information(&format!(
                                    "[LYRICS] Handing off from paused '{}' to playing '{}'",
                                    player.identity(), candidate.identity()
                                ));
                                active_player = None;
                                current_track = None;
                                retrieval_generation = retrieval_generation.wrapping_add(1);
                                current_generation.store(retrieval_generation, Ordering::Release);
                                clear_timed_lyrics(&state);
                                queued_retrieval = None;
                                synchronized_lines.clear();
                                vocal_intervals.clear();
                                last_line_index = None;
                                last_vocal_interval_index = None;
                                last_trusted_position = None;
                                fallback_clock_active = false;
                                set_track_metadata(&state, None, false);
                                if let Ok(mut snapshot) = state.lock() {
                                    snapshot.progress = None;
                                    snapshot.seekable = false;
                                }
                                publish_state(&state, LyricsState::default());
                                publish_vocal_timing_state(&vocal_timing_state, VocalTimingState::default());
                                // Allow the existing discovery/initialization path to
                                // load the new player's track and start retrieval.
                                last_player_scan = Instant::now() - PLAYER_SCAN_INTERVAL;
                            }
                            Ok(_) => {}
                            Err(error) => log_warning(&format!(
                                "[LYRICS] Paused-player handoff scan failed: {}", error
                            )),
                        }
                    }
                    if let Ok(mut snapshot) = state.lock() {
                        if let Some(metadata) = snapshot.track_metadata.as_mut() {
                            metadata.playing = false;
                        }
                        if let Some(progress) = snapshot.progress.as_mut() {
                            if progress.playing {
                                progress.position = progress.position.saturating_add(progress.observed_at.elapsed());
                                progress.observed_at = Instant::now();
                                progress.playing = false;
                            }
                        }
                    }
                }
                Ok(status) => {
                    log_information(&format!(
                        "[LYRICS] Active player '{}' is now {:?}; searching for another playing player",
                        player.identity(), status
                    ));
                    active_player = None;
                    current_track = None;
                    set_track_metadata(&state, None, false);
                    retrieval_generation = retrieval_generation.wrapping_add(1);
                    current_generation.store(retrieval_generation, Ordering::Release);
                    clear_timed_lyrics(&state);
                    queued_retrieval = None;
                    synchronized_lines.clear();
                    vocal_intervals.clear();
                    last_line_index = None;
                    last_vocal_interval_index = None;
                    last_trusted_position = None;
                    fallback_clock_active = false;
                    if let Ok(mut snapshot) = state.lock() {
                        if status == PlaybackStatus::Paused {
                            if let Some(progress) = snapshot.progress.as_mut() {
                                progress.position = progress.position.saturating_add(progress.observed_at.elapsed());
                                progress.observed_at = Instant::now();
                                progress.playing = false;
                            }
                        } else { snapshot.progress = None; }
                    }
                    publish_state(&state, LyricsState::default());
                    publish_vocal_timing_state(&vocal_timing_state, VocalTimingState::default());
                    last_player_scan = Instant::now() - PLAYER_SCAN_INTERVAL;
                }
                Err(error) => {
                    log_warning(&format!(
                        "[LYRICS] Active player '{}' is no longer readable: {}",
                        player.identity(), error
                    ));
                    active_player = None;
                    current_track = None;
                    set_track_metadata(&state, None, false);
                    retrieval_generation = retrieval_generation.wrapping_add(1);
                    current_generation.store(retrieval_generation, Ordering::Release);
                    clear_timed_lyrics(&state);
                    queued_retrieval = None;
                    synchronized_lines.clear();
                    vocal_intervals.clear();
                    last_line_index = None;
                    last_vocal_interval_index = None;
                    last_trusted_position = None;
                    fallback_clock_active = false;
                    if let Ok(mut snapshot) = state.lock() { snapshot.progress = None; }
    publish_state(&state, LyricsState::default());
                    publish_vocal_timing_state(&vocal_timing_state, VocalTimingState::default());
                    last_player_scan = Instant::now() - PLAYER_SCAN_INTERVAL;
                }
            }
        }

        if active_player.is_none() && last_player_scan.elapsed() >= PLAYER_SCAN_INTERVAL {
            last_player_scan = Instant::now();

            match find_playing_player() {
                Ok(Some(player)) => match load_player_track(&player) {
                    Ok(track) => {
                        log_information(&format!(
                            "[LYRICS] Following MPRIS player '{}' for '{}' by '{}'",
                            player.identity(), track.identity.title, track.identity.artist
                        ));
                        retrieval_generation = retrieval_generation.wrapping_add(1);
                        current_generation.store(retrieval_generation, Ordering::Release);
                        clear_timed_lyrics(&state);
                        queued_retrieval = Some((track.clone(), retrieval_generation));
                        set_track_metadata(&state, Some(&track), true);
                        current_track = Some(track);
                        synchronized_lines.clear();
                        vocal_intervals.clear();
                        last_line_index = None;
                        last_vocal_interval_index = None;
                        active_player = Some(player);
                        last_trusted_position = None;
                        fallback_clock_active = false;
                        last_metadata_poll = Instant::now();
                        last_position_poll = Instant::now() - POSITION_POLL_INTERVAL;
                        if let Ok(mut snapshot) = state.lock() { snapshot.progress = None; snapshot.seekable = false; }
                    publish_state(&state, LyricsState::default());
                        publish_vocal_timing_state(
                            &vocal_timing_state,
                            VocalTimingState {
                                available: !vocal_intervals.is_empty(),
                                active: false,
                                current_line: None,
                            },
                        );
                    }
                    Err(error) => {
                        log_warning(&format!("[LYRICS] Playing player could not be used: {}", error));
                    }
                },
                Ok(None) => {}
                Err(error) => log_warning(&format!("[LYRICS] MPRIS discovery failed: {}", error)),
            }
        }

        if last_metadata_poll.elapsed() >= METADATA_POLL_INTERVAL {
            last_metadata_poll = Instant::now();

            if let (Some(player), Some(track)) =
                (active_player.as_ref(), current_track.as_mut())
            {
                match read_track_information(player, Some(track)) {
                    Ok(observed_track) => {
                        if observed_track.identity == track.identity
                            && (observed_track.art_url != track.art_url || observed_track.media_url != track.media_url)
                        {
                            track.art_url = observed_track.art_url.clone();
                            track.media_url = observed_track.media_url.clone();
                            let playing = player.get_playback_status().ok() == Some(PlaybackStatus::Playing);
                            set_track_metadata(&state, Some(track), playing);
                        }
                        if observed_track.identity != track.identity {
                            log_information(&format!(
                                "[LYRICS] Track change detected on '{}': '{}' by '{}'",
                                player.identity(),
                                observed_track.identity.title,
                                observed_track.identity.artist
                            ));

                            *track = observed_track;
                            set_track_metadata(&state, Some(track), true);
                            retrieval_generation = retrieval_generation.wrapping_add(1);
                            current_generation.store(retrieval_generation, Ordering::Release);
                            clear_timed_lyrics(&state);
                            queued_retrieval = Some((track.clone(), retrieval_generation));
                            synchronized_lines.clear();
                            vocal_intervals.clear();
                            last_line_index = None;
                            last_vocal_interval_index = None;
                            last_trusted_position = None;
                            fallback_clock_active = false;
                            last_seekability_poll = Instant::now() - METADATA_POLL_INTERVAL;
                            if let Ok(mut snapshot) = state.lock() { snapshot.progress = None; snapshot.seekable = false; }
                    publish_state(&state, LyricsState::default());
                            publish_vocal_timing_state(
                                &vocal_timing_state,
                                VocalTimingState {
                                    available: !vocal_intervals.is_empty(),
                                    active: false,
                                    current_line: None,
                                },
                            );
                        }
                    }
                    Err(error) => log_warning(&format!(
                        "[LYRICS] Unable to refresh track metadata from '{}': {}",
                        player.identity(), error
                    )),
                }
            }
        }

        // Install only the newest matching retrieval result. Old network requests
        // may finish after a track change and must never replace current lyrics.
        while let Ok(result) = retrieval_rx.try_recv() {
            if result.generation != retrieval_generation
                || current_track.as_ref().is_none_or(|track| track.identity != result.identity)
            { continue; }
            synchronized_lines = result.lines;
            vocal_intervals = result.intervals;
            if let Ok(mut snapshot) = state.lock() {
                snapshot.timed_lyrics = result.timed_lyrics;
            }
            last_line_index = None;
            last_vocal_interval_index = None;
            publish_vocal_timing_state(&vocal_timing_state, VocalTimingState {
                available: !vocal_intervals.is_empty(), active: false, current_line: None,
            });
            if let Some((position, at)) = last_trusted_position {
                let effective = if fallback_clock_active { position.saturating_add(at.elapsed()) } else { position };
                let active = find_active_line(&synchronized_lines, effective);
                publish_display_line_state(&state, &synchronized_lines, active);
                last_line_index = active;
                let vocal = find_active_vocal_interval(&vocal_intervals, effective);
                publish_vocal_interval_state(&vocal_timing_state, &vocal_intervals, vocal);
                last_vocal_interval_index = vocal;
            }
        }
        // Never wait for a previous HTTP request: queue the newest track and
        // launch it when the single retrieval slot becomes available.
        if retrieval_worker.as_ref().is_some_and(|worker| worker.is_finished()) {
            if let Some(worker) = retrieval_worker.take() { let _ = worker.join(); }
        }
        if retrieval_worker.is_none() {
            if let Some((track, generation)) = queued_retrieval.take() {
                match start_track_retrieval(track.clone(), generation, Arc::clone(&current_generation), Arc::clone(&running), retrieval_tx.clone()) {
                    Ok(worker) => retrieval_worker = Some(worker),
                    Err(error) => log_warning(&format!("[LYRICS] {}", error)),
                }
            }
        }

        if last_seekability_poll.elapsed() >= METADATA_POLL_INTERVAL {
            last_seekability_poll = Instant::now();
            player_can_seek = active_player.as_ref()
                .and_then(|player| player.can_seek().ok()).unwrap_or(false);
            let can_go_previous = active_player.as_ref()
                .and_then(|player| player.can_go_previous().ok()).unwrap_or(false);
            let can_go_next = active_player.as_ref()
                .and_then(|player| player.can_go_next().ok()).unwrap_or(false);
            if let Ok(mut snapshot) = state.lock() {
                snapshot.can_go_previous = can_go_previous;
                snapshot.can_go_next = can_go_next;
            }
        }

        if last_position_poll.elapsed() >= POSITION_POLL_INTERVAL {
            last_position_poll = Instant::now();

            if let Some(player) = active_player.as_ref() {
                let position_result = player.get_position();

                if let Ok(reported_position) = position_result {
                    let now = Instant::now();

                    // A normal nonzero MPRIS position is always authoritative.
                    // It also ends any temporary fallback immediately.
                    let effective_position = if reported_position > Duration::ZERO {
                        if fallback_clock_active {
                            log_information(&format!(
                                "[LYRICS] MPRIS position recovered on '{}'; returning to the player clock at {:.3}s",
                                player.identity(),
                                reported_position.as_secs_f64()
                            ));
                        }
                        fallback_clock_active = false;
                        last_trusted_position = Some((reported_position, now));
                        reported_position
                    } else {
                        let duration_missing = player
                            .get_metadata()
                            .ok()
                            .and_then(|metadata| metadata.length())
                            .is_none();

                        let fallback_candidate = last_trusted_position
                            .filter(|(position, _)| {
                                *position >= FALLBACK_CLOCK_MIN_TRUSTED_POSITION
                            });

                        if duration_missing {
                            if let Some((trusted_position, trusted_at)) = fallback_candidate {
                                if !fallback_clock_active {
                                    log_warning(&format!(
                                        "[LYRICS] MPRIS position collapsed to zero while '{}' remains Playing and duration is missing; continuing with guarded fallback clock from {:.3}s",
                                        player.identity(),
                                        trusted_position.as_secs_f64()
                                    ));
                                }
                                fallback_clock_active = true;
                                if player.get_playback_status().ok() == Some(PlaybackStatus::Playing) {
                                    trusted_position.saturating_add(trusted_at.elapsed())
                                } else { trusted_position }
                            } else {
                                reported_position
                            }
                        } else {
                            // Duration is still present, so zero is treated as a real seek/start
                            // rather than the Firefox failure signature.
                            fallback_clock_active = false;
                            last_trusted_position = Some((reported_position, now));
                            reported_position
                        }
                    };

                    if let Some(track) = current_track.as_ref() {
                        if let Ok(mut snapshot) = state.lock() {
                            snapshot.seekable = track.duration > Duration::ZERO
                                && player_can_seek
                                && !fallback_clock_active;
                            snapshot.progress = (track.duration > Duration::ZERO).then_some(TrackProgress {
                                position: effective_position,
                                duration: track.duration,
                                observed_at: now,
                                playing: player.get_playback_status().ok() == Some(PlaybackStatus::Playing),
                            });
                        }
                    }

                    let active = find_active_line(&synchronized_lines, effective_position);
                    if active != last_line_index {
                        last_line_index = active;
                        publish_display_line_state(
                            &state, &synchronized_lines, active,
                        );
                    }

                    let vocal_active =
                        find_active_vocal_interval(&vocal_intervals, effective_position);
                    if vocal_active != last_vocal_interval_index {
                        last_vocal_interval_index = vocal_active;
                        publish_vocal_interval_state(
                            &vocal_timing_state,
                            &vocal_intervals,
                            vocal_active,
                        );
                    }
                }
            }
        }

        thread::sleep(Duration::from_millis(10));
    }

    set_track_metadata(&state, None, false);
    if let Ok(mut snapshot) = state.lock() { snapshot.progress = None; }
    publish_state(&state, LyricsState::default());
    publish_vocal_timing_state(&vocal_timing_state, VocalTimingState::default());
}

fn publish_display_line_state(
    state: &Arc<Mutex<LyricsState>>,
    originals: &[SynchronizedLine],
    active: Option<usize>,
) {
    let Some(active) = active else {
        publish_state(state, LyricsState::default());
        return;
    };
    publish_state(state, LyricsState {
        track_metadata: None,
        timed_lyrics: None, // publish_state preserves the current track's immutable timing
        previous: active.checked_sub(1).and_then(|i| originals.get(i)).map(|l| l.text.clone()),
        current: originals.get(active).map(|l| l.text.clone()),
        next: originals.get(active + 1).map(|l| l.text.clone()),
        progress: None,
        seekable: false,
        can_go_previous: false,
        can_go_next: false,
    });
}

fn clear_timed_lyrics(state: &SharedLyricsState) {
    if let Ok(mut state) = state.lock() { state.timed_lyrics = None; }
}

fn set_track_metadata(
    state: &Arc<Mutex<LyricsState>>,
    track: Option<&TrackInformation>,
    playing: bool,
) {
    if let Ok(mut snapshot) = state.lock() {
        // Replace metadata and clear rich data together on track changes.
        // Art-only or playback-state updates do not invalidate the timeline.
        let same_track = track.zip(snapshot.track_metadata.as_ref()).is_some_and(|(new, old)|
            new.identity.title == old.title && new.identity.artist == old.artist
            && new.identity.album == old.album && new.duration.as_millis() == old.duration_ms as u128);
        if !same_track { snapshot.timed_lyrics = None; }
        snapshot.track_metadata = track.map(|track| LyricsTrackMetadata {
            art_url: track.art_url.clone(),
            media_url: track.media_url.clone(),
            album: track.identity.album.clone(),
            duration_ms: track.duration.as_millis() as u64,
            artist: track.identity.artist.clone(),
            title: track.identity.title.clone(),
            playing,
        });
    }
}

fn publish_state(state: &Arc<Mutex<LyricsState>>, next_state: LyricsState) {
    if let Ok(mut state) = state.lock() {
        let mut next_state = next_state;
        next_state.track_metadata = state.track_metadata.clone();
        next_state.timed_lyrics = state.timed_lyrics.clone();
        next_state.progress = state.progress.take();
        next_state.seekable = state.seekable;
        next_state.can_go_previous = state.can_go_previous;
        next_state.can_go_next = state.can_go_next;
        *state = next_state;
    }
}

fn publish_vocal_timing_state(
    state: &Arc<Mutex<VocalTimingState>>,
    next_state: VocalTimingState,
) {
    if let Ok(mut state) = state.lock() {
        *state = next_state;
    }
}

fn publish_vocal_interval_state(
    state: &Arc<Mutex<VocalTimingState>>,
    intervals: &[VocalInterval],
    active: Option<usize>,
) {
    let current_line =
        active
            .and_then(|index| intervals.get(index))
            .map(|interval| interval.text.clone());

    publish_vocal_timing_state(
        state,
        VocalTimingState {
            available: !intervals.is_empty(),
            active: active.is_some(),
            current_line,
        },
    );
}

fn find_playing_player() -> Result<Option<Player>, String> {
    let finder = PlayerFinder::new().map_err(|error| {
        format!(
            "Unable to connect to the session D-Bus for MPRIS discovery: {}",
            error
        )
    })?;

    let players = finder
        .find_all()
        .map_err(|error| format!("Unable to enumerate MPRIS media players: {}", error))?;

    for player in players {
        match player.get_playback_status() {
            Ok(PlaybackStatus::Playing) => return Ok(Some(player)),
            Ok(_) => {}
            Err(error) => log_warning(&format!(
                "[LYRICS] Unable to read playback status from '{}': {}",
                player.identity(), error
            )),
        }
    }

    Ok(None)
}

fn load_player_track(player: &Player) -> Result<TrackInformation, String> {
    read_track_information(player, None)
}

fn read_track_information(
    player: &Player,
    previous_track: Option<&TrackInformation>,
) -> Result<TrackInformation, String> {
    let metadata = player.get_metadata().map_err(|error| {
        format!(
            "Unable to obtain metadata from {}: {}",
            player.identity(), error
        )
    })?;

    let title = metadata
        .title()
        .ok_or_else(|| "The selected MPRIS player did not provide a track title.".to_string())?
        .to_string();

    let artist = metadata
        .artists()
        .and_then(|artists| artists.first().copied())
        .ok_or_else(|| "The selected MPRIS player did not provide an artist.".to_string())?
        .to_string();

    let album = metadata.album_name().unwrap_or("").to_string();
    let duration = match metadata.length() {
        Some(duration) => duration,
        None => previous_track
            .map(|track| track.duration)
            .ok_or_else(|| {
                "The selected MPRIS player did not provide a track duration.".to_string()
            })?,
    };

    Ok(TrackInformation {
        art_url: metadata.art_url().filter(|url| !url.trim().is_empty()).map(str::to_owned),
        media_url: metadata.url().filter(|url| !url.trim().is_empty()).map(str::to_owned),
        identity: TrackIdentity {
            title,
            artist,
            album,
            duration_milliseconds: duration.as_millis(),
        },
        duration,
    })
}

fn recording_matches(track: &TrackInformation, title: &str, artist: &str, album: &str, duration_seconds: f64) -> bool {
    fn folded(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase() }
    let matches = |actual: &str, expected: &str| actual.trim().is_empty() || expected.trim().is_empty() || folded(actual) == folded(expected);
    matches(title, &track.identity.title)
        && matches(artist, &track.identity.artist)
        && matches(album, &track.identity.album)
        && duration_seconds.is_finite() && duration_seconds >= 0.0
        && (duration_seconds == 0.0 || (duration_seconds - track.duration.as_secs_f64()).abs() <= 8.0)
}

fn log_resolved(result: &ResolvedLyrics) {
    if !result.source.is_empty() {
        let primary = result.timed_lyrics.as_ref().map_or("none", |timing| timing.primary.granularity.label());
        let alternate = result.timed_lyrics.as_ref().and_then(|timing| timing.alternate.as_ref())
            .map_or("none", |timing| timing.granularity.label());
        log_information(&format!("[LYRICS] Lyrics provider: {}; synchronized lines={}; vocal intervals={}; instrumental={}; timing={}; alternate timing={}",
            result.source, result.lines.len(), result.intervals.len(), result.instrumental, primary, alternate));
    }
}

fn prefer_dux(
    local: impl FnOnce() -> Option<ResolvedLyrics>,
    fallback: impl FnOnce() -> ResolvedLyrics,
) -> ResolvedLyrics {
    local().unwrap_or_else(fallback)
}

fn retrieve_track(track: &TrackInformation, context: &LookupContext) -> ResolvedLyrics {
    if !context.active() { return ResolvedLyrics::default(); }
    let cached = session_cache().lock().ok().and_then(|mut cache| cache.get(track, Instant::now()));
    let had_cached = cached.is_some();
    let lyrics = prefer_dux(
        || {
            let endpoint = dux::discover()?;
            // A cache hit is sufficient to serve both consumers. Never query an
            // online provider merely to enrich a Dux cache hit; if no reliable
            // vocal intervals exist, the existing Audio Motion FFT fallback applies.
            match dux::lookup(&endpoint, track) {
                Ok(Some(lyrics)) => return Some(lyrics),
                Ok(None) if !had_cached && context.wait(DUX_CACHE_GRACE) => {
                    if let Ok(Some(lyrics)) = dux::lookup(&endpoint, track) { return Some(lyrics); }
                }
                Ok(None) => {}
                Err(error) => {
                    log_information(&format!("[LYRICS] Dux cache unavailable; using configured providers: {error}"));
                    return None;
                }
            }
            log_information("[LYRICS] Dux cache miss; using configured providers");
            None
        },
        || {
            if !context.active() { return ResolvedLyrics::default(); }
            if let Some(lyrics) = cached {
                log_information("[LYRICS] Direct provider session-cache hit");
                return lyrics;
            }
            let (lyrics, ttl) = resolve_direct(
                || retrieve_lrclib(track, context),
                || if context.active() { retrieve_lrcmux(track, context) }
                    else { ProviderOutcome::Unavailable("Obsolete or expired lyrics lookup".into()) },
            );
            if let Some(ttl) = ttl.filter(|_| context.active()) {
                if let Ok(mut cache) = session_cache().lock() { cache.insert(track, &lyrics, ttl, Instant::now()); }
            }
            lyrics
        },
    );
    log_resolved(&lyrics);
    lyrics
}

// LRCLIB remains first for display. If it succeeds without explicit vocal
// intervals, LRCMUX may enrich the result after independent recording matching.
// If LRCLIB misses, the single LRCMUX result supplies both display and timing.
fn resolve_direct(
    lrclib: impl FnOnce() -> ProviderOutcome,
    lrcmux: impl FnOnce() -> ProviderOutcome,
) -> (ResolvedLyrics, Option<Duration>) {
    let primary = lrclib();
    if let ProviderOutcome::Found(lyrics) = &primary {
        if lyrics.instrumental || (!lyrics.lines.is_empty() && !lyrics.intervals.is_empty()) {
            return (lyrics.clone(), Some(Duration::from_secs(900)));
        }
    }
    let secondary = lrcmux(); // at most one ordinary LRCMUX response per lookup
    match (primary, secondary) {
        (ProviderOutcome::Found(mut primary), ProviderOutcome::Found(secondary)) => {
            if !secondary.instrumental { primary.attach_alternate(&secondary); }
            if !secondary.instrumental && !secondary.intervals.is_empty() {
                primary.intervals = secondary.intervals;
                primary.source.push_str(" + LRCMUX vocal timing");
                (primary, Some(Duration::from_secs(900)))
            } else {
                (primary, Some(Duration::from_secs(120)))
            }
        }
        (ProviderOutcome::Found(primary), secondary) => {
            if let ProviderOutcome::Unavailable(error) = secondary {
                log_warning(&format!("[LYRICS] LRCMUX vocal timing unavailable: {error}"));
            }
            (primary, Some(Duration::from_secs(60)))
        }
        (_, ProviderOutcome::Found(secondary)) => (secondary, Some(Duration::from_secs(900))),
        (ProviderOutcome::Miss, ProviderOutcome::Miss) => (ResolvedLyrics::default(), Some(Duration::from_secs(30))),
        (primary, secondary) => {
            for outcome in [primary, secondary] {
                if let ProviderOutcome::Unavailable(error) = outcome {
                    log_warning(&format!("[LYRICS] {error}"));
                }
            }
            (ResolvedLyrics::default(), None)
        }
    }
}

fn track_limit(track: &TrackInformation) -> Duration {
    track.duration.saturating_add(Duration::from_secs(2))
}

fn retrieve_lrclib(track: &TrackInformation, context: &LookupContext) -> ProviderOutcome {
    let result = match query_lrclib(track, context) {
        Ok(Some(result)) => result,
        Ok(None) => return ProviderOutcome::Miss,
        Err(error) => return ProviderOutcome::Unavailable(error),
    };
    normalize_lrclib(track, result)
}

fn normalize_lrclib(track: &TrackInformation, result: LrclibResponse) -> ProviderOutcome {
    if !recording_matches(track, &result.track_name, &result.artist_name, &result.album_name, result.duration) {
        return ProviderOutcome::Miss;
    }
    let mut timed = if result.instrumental {
        TimedLyrics { instrumental: true, ..Default::default() }
    } else {
        let Some(text) = result.synced_lyrics.as_deref().filter(|s| has_text(Some(s))) else {
            return ProviderOutcome::Miss;
        };
        let Ok(timed) = timing::parse_lrc(text, track_limit(track)) else {
            return ProviderOutcome::Miss;
        };
        timed
    };
    timed.source = "LRCLIB".into();
    timed.attribution = timing::LyricsAttribution { name: "LRCLIB".into(), url: "https://lrclib.net/".into(), ..Default::default() };
    ProviderOutcome::Found(ResolvedLyrics::from_timing(timed))
}

fn retrieve_lrcmux(track: &TrackInformation, context: &LookupContext) -> ProviderOutcome {
    let result = match query_lrcmux(track, context) {
        Ok(Some(result)) => result,
        Ok(None) => return ProviderOutcome::Miss,
        Err(error) => return ProviderOutcome::Unavailable(error),
    };
    normalize_lrcmux(track, result)
}

fn normalize_lrcmux(track: &TrackInformation, result: LrcmuxResponse) -> ProviderOutcome {
    if !recording_matches(track, &result.track.title, &result.track.artist, &result.track.album, result.track.duration as f64) {
        return ProviderOutcome::Miss;
    }
    let (source, upstream_source, attribution) = match result.meta.source {
        Some(source) if !source.id.is_empty() => (
            format!("LRCMUX/{}", source.id),
            Some(source.id),
            timing::LyricsAttribution { name: source.name, url: source.url, ..Default::default() },
        ),
        _ => ("LRCMUX".into(), None, timing::LyricsAttribution::default()),
    };
    let mut timed = TimedLyrics {
        source, upstream_source, attribution,
        isrc: (!result.track.isrc.trim().is_empty()).then_some(result.track.isrc),
        instrumental: result.meta.instrumental,
        ..Default::default()
    };
    if !timed.instrumental {
        // Unsynchronized text is not a timestamped match. An absent level
        // in an older response still permits validated explicit timestamps.
        if result.meta.level.eq_ignore_ascii_case("none") { return ProviderOutcome::Miss; }
        let granularity = match result.meta.level.to_ascii_lowercase().as_str() {
            "word" => timing::TimingGranularity::Word,
            "syllable" => timing::TimingGranularity::Syllable,
            _ => timing::TimingGranularity::Segment,
        };
        for line in result.lines.unwrap_or_default() {
            let Some(start) = timing::millis(line.start) else { continue };
            if start > track_limit(track) { continue; }
            let spans = timing::aligned_spans(&line.text, line.words.unwrap_or_default().into_iter().map(|word| (
                word.text, timing::millis(word.start), timing::millis(word.end),
            )), granularity);
            timed.lines.push(timing::TimedLyricLine {
                text: line.text, start, end: timing::millis(line.end), spans,
                ..Default::default()
            });
        }
    }
    match timed.validated(track_limit(track)) {
        Some(timed) => ProviderOutcome::Found(ResolvedLyrics::from_timing(timed)),
        None => ProviderOutcome::Miss,
    }
}

fn find_active_line(lines: &[SynchronizedLine], position: Duration) -> Option<usize> {
    if lines.is_empty() || position < lines[0].timestamp {
        return None;
    }

    lines.partition_point(|line| line.timestamp <= position).checked_sub(1)
}

fn find_active_vocal_interval(
    intervals: &[VocalInterval],
    position: Duration,
) -> Option<usize> {
    if intervals.is_empty() || position < intervals[0].start {
        return None;
    }

    // A later-starting backing part can end before an earlier lead part.
    // Search earlier overlapping intervals rather than treating silence at
    // the last start as proof that no vocal is active.
    let upper = intervals.partition_point(|interval| interval.start <= position);
    (0..upper).rev().find(|&i| position < intervals[i].end)
}

fn http_client() -> Result<&'static reqwest::blocking::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::blocking::Client, String>> = OnceLock::new();
    CLIENT.get_or_init(|| reqwest::blocking::Client::builder()
        .user_agent(concat!("Screenshaver/", env!("CARGO_PKG_VERSION"), " lyrics"))
        .connect_timeout(Duration::from_secs(2))
        .timeout(HTTP_ATTEMPT_TIMEOUT)
        .build().map_err(|error| format!("Unable to create lyrics HTTP client: {}", error.without_url())))
        .as_ref().map_err(Clone::clone)
}

fn decode_response<T: serde::de::DeserializeOwned>(response: reqwest::blocking::Response, provider: &str) -> Result<T, String> {
    if response.content_length().is_some_and(|length| length > MAX_LYRICS_BYTES as u64) {
        return Err(format!("{provider}: oversized lyrics response"));
    }
    let mut bytes = Vec::new();
    response.take(MAX_LYRICS_BYTES as u64 + 1).read_to_end(&mut bytes)
        .map_err(|_| format!("{provider}: incomplete lyrics response"))?;
    if bytes.len() > MAX_LYRICS_BYTES { return Err(format!("{provider}: oversized lyrics response")); }
    serde_json::from_slice(&bytes).map_err(|_| format!("{provider}: invalid lyrics response"))
}

fn query_lrclib(track: &TrackInformation, context: &LookupContext) -> Result<Option<LrclibResponse>, String> {
    let client = http_client()?;
    let mut query = vec![
        ("track_name", track.identity.title.clone()),
        ("artist_name", track.identity.artist.clone()),
        ("duration", format!("{:.3}", track.duration.as_secs_f64())),
    ];
    if !track.identity.album.trim().is_empty() { query.push(("album_name", track.identity.album.clone())); }
    // One bounded retry for temporary failures. Rate limiting is not retried
    // immediately, regardless of Retry-After, so fallback can run promptly.
    for attempt in 0..2 {
        let timeout = context.timeout()?;
        match client.get(LRCLIB_GET_URL).query(&query).timeout(timeout).send() {
            Ok(response) => {
                let status = response.status();
                if status == reqwest::StatusCode::NOT_FOUND { return Ok(None); }
                if status.is_success() { return decode_response(response, "LRCLIB").map(Some); }
                if status.is_server_error() && attempt == 0 && context.wait(Duration::from_millis(300)) { continue; }
                return Err(format!("LRCLIB HTTP status {status}"));
            }
            Err(error) => {
                if attempt == 0 && context.wait(Duration::from_millis(300)) { continue; }
                return Err(format!("LRCLIB request failed: {}", error.without_url()));
            }
        }
    }
    Err("LRCLIB lookup exhausted".into())
}

fn query_lrcmux(track: &TrackInformation, context: &LookupContext) -> Result<Option<LrcmuxResponse>, String> {
    let client = http_client()?;
    let mut query = vec![
        ("artist", track.identity.artist.clone()),
        ("title", track.identity.title.clone()),
        ("duration", track.duration.as_secs().to_string()),
    ];
    if !track.identity.album.trim().is_empty() { query.push(("album", track.identity.album.clone())); }
    let response = client.get(LRCMUX_GET_URL).query(&query).timeout(context.timeout()?).send()
        .map_err(|error| format!("LRCMUX request failed: {}", error.without_url()))?;
    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND { return Ok(None); }
    if !status.is_success() { return Err(format!("LRCMUX HTTP status {status}")); }
    decode_response(response, "LRCMUX").map(Some)
}

fn has_text(value: Option<&str>) -> bool {
    value.is_some_and(|value| !value.trim().is_empty())
}

fn log_information(message: &str) {
    crate::logger::information(&crate::locate_paths::runtime_log_path(), message);
}

fn log_warning(message: &str) {
    crate::logger::warning(&crate::locate_paths::runtime_log_path(), message);
}

#[cfg(test)]
mod retrieval_batch1_tests {
    use super::*;
    use std::cell::Cell;

    fn fixture_track() -> TrackInformation {
        TrackInformation { art_url: None, media_url: None,
            identity: TrackIdentity { title: "Fixture".into(), artist: "Test artist".into(), album: "Test album".into(), duration_milliseconds: 60_000 },
            duration: Duration::from_secs(60) }
    }
    fn fixture(source: &str, with_intervals: bool) -> ResolvedLyrics {
        ResolvedLyrics {
            source: source.to_string(),
            lines: vec![SynchronizedLine { timestamp: Duration::from_secs(2), text: "test line".into() }],
            intervals: if with_intervals { vec![VocalInterval { start: Duration::from_secs(2), end: Duration::from_secs(4), text: "test line".into() }] } else { Vec::new() },
            instrumental: false,
            timed_lyrics: None,
        }
    }
    #[test]
    fn dux_hit_does_not_run_direct_retrieval_even_for_line_only() {
        let result = prefer_dux(|| Some(fixture("Dux/lrclib", false)), || panic!("Dux hit must prevent all direct HTTP calls"));
        assert_eq!(result.source, "Dux/lrclib");
        assert!(result.intervals.is_empty());
        let result = prefer_dux(|| None, || fixture("LRCLIB", false));
        assert_eq!(result.source, "LRCLIB");
    }
    #[test]
    fn fallback_lrcmux_called_once_for_display_and_vocals() {
        let calls = Cell::new(0);
        let (result, _) = resolve_direct(|| ProviderOutcome::Miss, || {
            calls.set(calls.get()+1);
            ProviderOutcome::Found(fixture("LRCMUX/test", true))
        });
        assert_eq!(calls.get(), 1);
        assert_eq!(result.lines.len(), 1);
        assert_eq!(result.intervals.len(), 1);
    }
    #[test]
    fn lrclib_primary_and_single_lrcmux_vocal_enrichment() {
        let calls = Cell::new(0);
        let (result, _) = resolve_direct(|| ProviderOutcome::Found(fixture("LRCLIB", false)), || {
            calls.set(calls.get()+1);
            ProviderOutcome::Found(fixture("LRCMUX/test", true))
        });
        assert_eq!(calls.get(), 1);
        assert_eq!(result.lines.len(), 1);
        assert_eq!(result.intervals.len(), 1);
        assert!(result.source.starts_with("LRCLIB"));
    }
    #[test]
    fn instrumental_and_rich_results_need_no_enrichment() {
        let (result, _) = resolve_direct(|| ProviderOutcome::Found(ResolvedLyrics {
            instrumental: true, source: "LRCLIB".into(), ..Default::default()
        }), || panic!("should not query LRCMUX for an explicit instrumental"));
        assert!(result.instrumental);
        let (result, _) = resolve_direct(|| ProviderOutcome::Found(fixture("LRCLIB", true)), || panic!("already has both outputs"));
        assert_eq!(result.intervals.len(), 1);
    }
    #[test]
    fn temporary_errors_are_not_negative_cached() {
        let (_, ttl) = resolve_direct(|| ProviderOutcome::Unavailable("fixture error".into()), || ProviderOutcome::Miss);
        assert!(ttl.is_none());
        let (_, ttl) = resolve_direct(|| ProviderOutcome::Miss, || ProviderOutcome::Miss);
        assert_eq!(ttl, Some(Duration::from_secs(30)));
    }
    #[test]
    fn session_cache_expiration_identity_and_no_dux_persistence() {
        let track = fixture_track();
        let now = Instant::now();
        let mut cache = SessionCache::default();
        cache.insert(&track, &fixture("Dux/lrclib", true), Duration::from_secs(30), now);
        assert!(cache.get(&track, now).is_none());
        cache.insert(&track, &fixture("LRCLIB", false), Duration::from_secs(30), now);
        assert!(cache.get(&track, now).is_some());
        let mut other = track.clone();
        other.identity.album = "Other recording".into();
        assert!(cache.get(&other, now).is_none());
        assert!(cache.get(&track, now + Duration::from_secs(30)).is_none());
    }
    #[test]
    fn cache_is_bounded_and_uses_recently_accessed_entry() {
        let now = Instant::now();
        let mut cache = SessionCache::default();
        let mut track = fixture_track();
        for i in 0..SessionCache::MAX_ENTRIES + 1 {
            track.identity.title = format!("Fixture {i}");
            cache.insert(&track, &fixture("LRCLIB", false), Duration::from_secs(30), now);
        }
        assert_eq!(cache.entries.len(), SessionCache::MAX_ENTRIES);
        assert!(cache.bytes <= SessionCache::MAX_BYTES);
        track.identity.title = "Fixture 0".into();
        assert!(cache.get(&track, now).is_none());
    }
    #[test]
    fn rejects_mismatched_recordings_and_cancels_obsolete_lookup() {
        let track = fixture_track();
        assert!(recording_matches(&track, " fixture ", "TEST ARTIST", "Test album", 61.0));
        assert!(!recording_matches(&track, "Fixture (live)", "Test artist", "Test album", 60.0));
        assert!(!recording_matches(&track, "Fixture", "Test artist", "Test album", 100.0));
        let generation = Arc::new(AtomicU64::new(1));
        let context = LookupContext { generation: 1, current_generation: Arc::clone(&generation),
            running: Arc::new(AtomicBool::new(true)), deadline: Instant::now() + Duration::from_secs(1) };
        assert!(context.timeout().is_ok());
        generation.store(2, Ordering::Release);
        assert!(context.timeout().is_err());
        assert!(!context.wait(Duration::from_secs(1)));
    }
    #[test]
    fn overlapping_vocal_lines_do_not_hide_active_earlier_voice() {
        let intervals = vec![
            VocalInterval { start: Duration::from_secs(1), end: Duration::from_secs(7), text: "lead".into() },
            VocalInterval { start: Duration::from_secs(3), end: Duration::from_secs(4), text: "backing".into() },
        ];
        assert_eq!(find_active_vocal_interval(&intervals, Duration::from_secs(5)), Some(0));
        assert_eq!(find_active_vocal_interval(&intervals, Duration::from_secs(7)), None);
    }
}

#[cfg(test)]
mod timing_batch2_tests {
    use super::*;

    fn ms(n: u64) -> Duration { Duration::from_millis(n) }
    fn track() -> TrackInformation {
        TrackInformation {
            art_url: None, media_url: None,
            identity: TrackIdentity { title: "Fixture".into(), artist: "Synthetic artist".into(), album: "Test release".into(), duration_milliseconds: 60_000 },
            duration: Duration::from_secs(60),
        }
    }
    fn found(outcome: ProviderOutcome) -> ResolvedLyrics {
        match outcome { ProviderOutcome::Found(result) => result, other => panic!("expected synthetic match, got {other:?}") }
    }
    fn lrclib() -> ResolvedLyrics {
        found(normalize_lrclib(&track(), serde_json::from_str(r#"{"trackName":"Fixture","artistName":"Synthetic artist","albumName":"Test release","duration":60,"instrumental":false,"syncedLyrics":"[00:01]Primary text\n[00:04]"}"#).unwrap()))
    }
    fn lrcmux() -> ResolvedLyrics {
        found(normalize_lrcmux(&track(), serde_json::from_str(r#"{
          "track":{"title":"Fixture","artist":"Synthetic artist","album":"Test release","duration":60,"isrc":"TEST01234567"},
          "meta":{"source":{"id":"fixture","name":"Fixture Source","url":"https://example.invalid"},"level":"word"},
          "lines":[{"start":1000,"end":2000,"text":"Alternate text","words":[{"start":1000,"end":1500,"text":"Alternate "},{"start":1500,"end":2000,"text":"text "}]},
                   {"start":4000,"text":""},{"start":5000,"text":"Next","words":[{"start":5000,"text":"Next"}]}]
        }"#).unwrap()))
    }

    #[test]
    fn lrcmux_preserves_provenance_word_times_break_and_unknown_end() {
        let result = lrcmux();
        let timing = &result.timed_lyrics.as_ref().unwrap().primary;
        assert_eq!(timing.granularity, timing::TimingGranularity::Word);
        assert_eq!(timing.upstream_source.as_deref(), Some("fixture"));
        assert_eq!(timing.isrc.as_deref(), Some("TEST01234567"));
        assert_eq!(timing.attribution.name, "Fixture Source");
        assert_eq!(timing.lines[0].end, Some(ms(2000)));
        assert_eq!(timing.lines[0].spans.len(), 2);
        assert_eq!(timing.lines[0].span_text(&timing.lines[0].spans[1]), Some("text"));
        assert_eq!(timing.lines[0].spans[1].start, ms(1500));
        assert_eq!(timing.lines[1].start, ms(4000));
        assert!(timing.lines[1].is_break());
        assert!(timing.lines[2].end.is_none());
        assert!(timing.lines[2].spans[0].end.is_none());
        assert_eq!(result.intervals.len(), 1);
    }

    #[test]
    fn lrcmux_instrumental_without_source_and_no_sync_are_distinct() {
        let instrumental: LrcmuxResponse = serde_json::from_str(r#"{"track":{"title":"Fixture","artist":"Synthetic artist","album":"Test release","duration":60},"meta":{"level":"none","instrumental":true},"lines":null}"#).unwrap();
        let result = found(normalize_lrcmux(&track(), instrumental));
        assert!(result.instrumental);
        assert!(result.timed_lyrics.as_ref().unwrap().primary.instrumental);
        let plain: LrcmuxResponse = serde_json::from_str(r#"{"track":{"title":"Fixture","artist":"Synthetic artist","album":"Test release","duration":60},"meta":{"level":"none"},"lines":[{"start":0,"text":"plain"}]}"#).unwrap();
        assert!(matches!(normalize_lrcmux(&track(), plain), ProviderOutcome::Miss));
    }

    #[test]
    fn invalid_word_alignment_or_negative_start_does_not_destroy_valid_lines() {
        let provider: LrcmuxResponse = serde_json::from_str(r#"{"track":{"title":"Fixture","artist":"Synthetic artist","album":"Test release","duration":60},"meta":{"level":"word"},"lines":[{"start":-20,"text":"bad"},{"start":1000,"text":"valid","words":[{"start":1000,"end":2000,"text":"different"}]},{"start":2000,"end":1500,"text":"fine","words":[{"start":2000,"end":1999,"text":"fine"}]}]}"#).unwrap();
        let result = found(normalize_lrcmux(&track(), provider));
        let data = &result.timed_lyrics.as_ref().unwrap().primary;
        assert_eq!(data.lines.len(), 2);
        assert!(data.lines[0].spans.is_empty());
        assert!(data.lines[1].end.is_none());
        assert!(data.lines[1].spans[0].end.is_none());
    }

    #[test]
    fn independent_alternate_timeline_survives_resolution_and_cache() {
        let (result, _) = resolve_direct(|| ProviderOutcome::Found(lrclib()), || ProviderOutcome::Found(lrcmux()));
        let snapshot = result.timed_lyrics.as_ref().unwrap();
        assert_eq!(result.lines[0].text, "Primary text");
        assert_eq!(snapshot.primary.granularity, timing::TimingGranularity::Line);
        let alternate = snapshot.alternate.as_ref().unwrap();
        assert_eq!(alternate.lines[0].text, "Alternate text");
        assert_eq!(alternate.granularity, timing::TimingGranularity::Word);
        assert_eq!(result.intervals.len(), 1);
        let now = Instant::now();
        let mut cache = SessionCache::default();
        cache.insert(&track(), &result, Duration::from_secs(60), now);
        assert!(cache.bytes >= snapshot.estimated_bytes());
        let cached = cache.get(&track(), now).unwrap();
        assert!(Arc::ptr_eq(cached.timed_lyrics.as_ref().unwrap(), snapshot));
    }

    #[test]
    fn legacy_overlay_publication_keeps_snapshot_and_track_changes_clear_it() {
        let state: SharedLyricsState = Arc::new(Mutex::new(LyricsState::default()));
        let old = track();
        set_track_metadata(&state, Some(&old), true);
        let result = lrclib();
        let snapshot = result.timed_lyrics.clone().unwrap();
        state.lock().unwrap().timed_lyrics = Some(snapshot.clone());
        publish_display_line_state(&state, &result.lines, Some(0));
        assert!(Arc::ptr_eq(state.lock().unwrap().timed_lyrics.as_ref().unwrap(), &snapshot));
        assert_eq!(state.lock().unwrap().current.as_deref(), Some("Primary text"));
        // Keep the same data through normal metadata/playback/line updates.
        let mut artwork = old.clone();
        artwork.art_url = Some("fixture".into());
        set_track_metadata(&state, Some(&artwork), false);
        assert!(state.lock().unwrap().timed_lyrics.is_some());
        publish_display_line_state(&state, &result.lines, None);
        assert!(state.lock().unwrap().timed_lyrics.is_some());
        let mut new = old;
        new.identity.title = "New fixture".into();
        set_track_metadata(&state, Some(&new), true);
        assert!(state.lock().unwrap().timed_lyrics.is_none());
    }

    #[test]
    fn blank_marker_does_not_hide_a_real_line_at_the_same_time() {
        let result = ResolvedLyrics::from_timing(timing::parse_lrc("[00:01]test\n[00:01]\n[00:02]\n[00:03]next", Duration::from_secs(10)).unwrap());
        assert_eq!(result.lines[find_active_line(&result.lines, ms(1000)).unwrap()].text, "test");
        assert!(result.lines[find_active_line(&result.lines, ms(2500)).unwrap()].text.is_empty());
    }
}
