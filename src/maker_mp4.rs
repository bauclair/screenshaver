//! Isolated Maker video export: persistent deterministic shader rendering in
//! a child process, progress/cancellation in the editor, atomic publication.
#[path = "maker_mp4_codec.rs"]
mod codec;
use crate::maker_graph::Graph;
use crate::manage_localization::{format_named_parameters, runtime_text_or_factory_english as text};
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{atomic::{AtomicU64, Ordering}, mpsc};
use std::time::{Duration, Instant};

const REQUEST_LIMIT: usize = 2_000_000;
const START_TIMEOUT: Duration = Duration::from_secs(90);
const FRAME_TIMEOUT: Duration = Duration::from_secs(30);
static TEMP_ID: AtomicU64 = AtomicU64::new(0);

fn formatted(key: &str, pairs: &[(&str, &str)]) -> String {
    format_named_parameters(&text(key), pairs)
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('/') && !name.contains('\\')
        && Path::new(name).extension().and_then(|s| s.to_str()) == Some("mp4")
}

fn temporary_directory(parent: &Path) -> Result<PathBuf, String> {
    for _ in 0..1000 {
        let id = TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!(".screenshaver-mp4-{}-{id}", std::process::id()));
        match fs::DirBuilder::new().mode(0o700).create(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("Unable to reserve an MP4 temporary directory".into())
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ExistingFile {
    dev: u64, inode: u64, size: u64, mtime: i64, mtime_ns: i64, ctime: i64, ctime_ns: i64,
}
impl ExistingFile {
    fn from_metadata(m: Metadata) -> Result<Self, String> {
        if !m.is_file() || m.file_type().is_symlink() {
            return Err(text("maker.mp4.not_regular"));
        }
        Ok(Self { dev: m.dev(), inode: m.ino(), size: m.len(), mtime: m.mtime(),
            mtime_ns: m.mtime_nsec(), ctime: m.ctime(), ctime_ns: m.ctime_nsec() })
    }
}
// Atomic no-replace rename, including on Linux filesystems that don't
// support hard links. Fall back to hard-link publication only if the kernel
// or filesystem lacks RENAME_NOREPLACE. Never use an overwriting rename here.
fn publish_new(source: &Path, destination: &Path) -> Result<(), String> {
    let from = std::ffi::CString::new(source.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
    let to = std::ffi::CString::new(destination.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
    let rc = unsafe { libc::syscall(libc::SYS_renameat2,
        libc::AT_FDCWD, from.as_ptr(), libc::AT_FDCWD, to.as_ptr(),
        libc::RENAME_NOREPLACE) };
    if rc == 0 { return Ok(()); }
    let error = std::io::Error::last_os_error();
    if matches!(error.raw_os_error(), Some(libc::ENOSYS) | Some(libc::EINVAL) | Some(libc::EOPNOTSUPP)) {
        fs::hard_link(source, destination).map_err(|e| e.to_string())
    } else {
        Err(error.to_string())
    }
}
fn existing_file(path: &Path) -> Result<Option<ExistingFile>, String> {
    match fs::symlink_metadata(path) {
        Ok(m) => ExistingFile::from_metadata(m).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

struct Job {
    child: Option<Child>,
    temp: PathBuf,
    destination: PathBuf,
    existing: Option<ExistingFile>,
    messages: mpsc::Receiver<serde_json::Value>,
    frames: u32,
    completed: u32,
    last_progress: Instant,
    worker_error: Option<String>,
}

impl Job {
    fn start(graph: &Graph, destination: PathBuf, seconds: u32,
             existing: Option<ExistingFile>) -> Result<Self, String> {
        let frames = codec::frame_count(seconds)?;
        graph.validate_renderable()?;
        let parent = destination.parent().ok_or_else(|| text("maker.audit.bad_export_directory"))?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        // The temporary output and final destination share a filesystem.
        let parent = fs::canonicalize(parent).map_err(|e| e.to_string())?;
        let destination = parent.join(destination.file_name().ok_or("Missing filename")?);
        if existing_file(&destination)? != existing {
            return Err(text("maker.mp4.destination_changed"));
        }
        let data = serde_json::to_vec(&serde_json::json!({
            "seconds": seconds, "graph": super::project_edit_snapshot(graph),
        })).map_err(|e| e.to_string())?;
        if data.len() > REQUEST_LIMIT { return Err("MP4 graph request too large".into()); }
        let temp = temporary_directory(&parent)?;
        let result = (|| -> Result<Self, String> {
            let request = temp.join("request.json");
            fs::write(&request, data).map_err(|e| e.to_string())?;
            let mut child = Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
                .arg("--maker-candidate-worker").arg("--mp4-export").arg(&request)
                .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::inherit())
                .spawn().map_err(|e| e.to_string())?;
            let (tx, messages) = mpsc::channel();
            // Only pipe I/O happens here. SDL and GL stay in the child.
            let output = child.stdout.take();
            let spawned = std::thread::Builder::new().name("maker-mp4-progress".into()).spawn(move || {
                if let Some(output) = output {
                    for line in BufReader::new(output).lines().map_while(Result::ok) {
                        if let Ok(message) = serde_json::from_str(&line) {
                            if tx.send(message).is_err() { break; }
                        }
                    }
                }
            });
            if let Err(e) = spawned {
                let _ = child.kill(); let _ = child.wait();
                return Err(e.to_string());
            }
            Ok(Self { child: Some(child), temp: temp.clone(), destination, existing,
                messages, frames, completed: 0, last_progress: Instant::now(), worker_error: None })
        })();
        if result.is_err() { let _ = fs::remove_dir_all(&temp); }
        result
    }

    fn drain(&mut self) {
        while let Ok(message) = self.messages.try_recv() {
            if let Some(n) = message["progress"].as_u64()
                && n <= u64::from(self.frames) && n > u64::from(self.completed) {
                self.completed = n as u32;
                self.last_progress = Instant::now();
            }
            if let Some(e) = message["error"].as_str() {
                self.worker_error = Some(e.into());
            }
        }
    }

    // Called from egui. Neither encoding, GPU readback nor pipe I/O occurs here.
    fn poll(&mut self) -> Option<Result<PathBuf, String>> {
        self.drain();
        let child = self.child.as_mut()?;
        match child.try_wait() {
            Ok(None) => {
                let timeout = if self.completed == 0 { START_TIMEOUT } else { FRAME_TIMEOUT };
                if self.last_progress.elapsed() > timeout {
                    return Some(Err(text("maker.mp4.timeout")));
                }
                None
            }
            Err(e) => Some(Err(e.to_string())),
            Ok(Some(status)) => {
                self.child = None; // already reaped
                self.drain();
                if !status.success() {
                    let detail = self.worker_error.take().or_else(|| {
                        let mut detail = String::new();
                        File::open(self.temp.join("error.txt")).ok()?.take(64 * 1024)
                            .read_to_string(&mut detail).ok()?;
                        Some(detail)
                    });
                    return Some(Err(detail.unwrap_or_else(|| status.to_string())));
                }
                Some(self.publish())
            }
        }
    }

    fn publish(&self) -> Result<PathBuf, String> {
        let video = self.temp.join("video.mp4");
        if fs::metadata(&video).map_err(|e| e.to_string())?.len() == 0 {
            return Err("Empty MP4 output".into());
        }
        if existing_file(&self.destination)? != self.existing {
            return Err(text("maker.mp4.destination_changed"));
        }
        if self.existing.is_some() {
            // The original stays intact until every frame and the MP4 index
            // have been written. Have the OS atomically replace it.
            fs::rename(&video, &self.destination).map_err(|e| e.to_string())?;
        } else {
            // Atomically publish without replacing a file created meanwhile.
            publish_new(&video, &self.destination)?;
        }
        Ok(self.destination.clone())
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            // An unresponsive graphics driver must not block closing Maker.
            let _ = std::thread::Builder::new().name("maker-mp4-reap".into())
                .spawn(move || { let _ = child.wait(); });
        }
        let _ = fs::remove_dir_all(&self.temp);
    }
}

pub(crate) struct Dialog {
    directory: String,
    filename: String,
    seconds: u32,
    overwrite: Option<ExistingFile>,
    error: Option<String>,
    job: Option<Job>,
}
impl Dialog {
    pub(crate) fn new(project_name: &str) -> Self {
        let directory = std::env::var_os("HOME")
            .map(|home| PathBuf::from(home).join("Videos"))
            .unwrap_or_else(|| PathBuf::from(".")).to_string_lossy().into_owned();
        let stem = project_name.trim_end_matches(".smprj").replace(['/', '\\'], "_");
        Self { directory, filename: format!("{stem}.mp4"),
            seconds: codec::DEFAULT_SECONDS, overwrite: None, error: None, job: None }
    }
    pub(crate) fn running(&self) -> bool { self.job.is_some() }

    fn start(&mut self, graph: &Graph) -> Result<(), String> {
        let dir = self.directory.trim();
        let name = self.filename.trim();
        if dir.is_empty() { return Err(text("maker.dynamic.13")); }
        if !valid_name(name) { return Err(text("maker.mp4.filename_error")); }
        let path = PathBuf::from(dir).join(name);
        let existing = existing_file(&path)?;
        if existing.is_some() && self.overwrite != existing {
            self.overwrite = existing;
            return Ok(());
        }
        self.job = Some(Job::start(graph, path, self.seconds, existing)?);
        Ok(())
    }

    // Return Some(status) when the dialog should close, including cancellation.
    pub(crate) fn show(&mut self, ctx: &egui::Context, graph: &Graph) -> Option<String> {
        if let Some(result) = self.job.as_mut().and_then(Job::poll) {
            self.job = None;
            match result {
                Ok(path) => return Some(formatted("maker.mp4.saved", &[("path", &path.display().to_string())])),
                Err(e) => { self.error = Some(e); self.overwrite = None; }
            }
        }
        let mut close = false;
        egui::Modal::new(egui::Id::new("maker_export_mp4")).show(ctx, |ui| {
            ui.set_min_width(350.0);
            ui.heading(text("maker.mp4.title"));
            ui.label(text("maker.mp4.format"));
            if let Some(job) = &self.job {
                ui.label(text("maker.mp4.rendering"));
                let progress = formatted("maker.mp4.progress", &[
                    ("current", &job.completed.to_string()), ("total", &job.frames.to_string()),
                ]);
                ui.add(egui::ProgressBar::new(job.completed as f32 / job.frames as f32).text(progress));
                ui.label(text("maker.mp4.not_realtime"));
                ctx.request_repaint_after(Duration::from_millis(50));
            } else {
                ui.label(text("maker.mp4.duration"));
                ui.add(egui::Slider::new(&mut self.seconds, codec::MIN_SECONDS..=codec::MAX_SECONDS));
                ui.label(text("maker.ui.01315e14a32c"));
                if ui.add(egui::TextEdit::singleline(&mut self.directory).desired_width(350.0)).changed() {
                    self.overwrite = None; self.error = None;
                }
                ui.label(text("maker.ui.8b30574455fb"));
                if ui.add(egui::TextEdit::singleline(&mut self.filename).desired_width(350.0)).changed() {
                    self.overwrite = None; self.error = None;
                }
                if self.overwrite.is_some() {
                    ui.colored_label(ui.visuals().warn_fg_color, text("maker.audit.replace_file"));
                }
                if let Some(error) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color,
                        formatted("maker.mp4.failed", &[("error", error)]));
                }
            }
            ui.horizontal(|ui| {
                if !self.running() {
                    let action = if self.overwrite.is_some() { text("maker.ui.421c37653ead") }
                        else { text("maker.ui.3664895579f0") };
                    if ui.button(action).clicked() {
                        self.error = None;
                        if let Err(error) = self.start(graph) { self.error = Some(error); }
                    }
                }
                if ui.button(text("maker.ui.19766ed6ccb2")).clicked() { close = true; }
            });
        });
        if close {
            self.job = None;
            Some(text("maker.mp4.cancelled"))
        } else { None }
    }
}

// Private child entry. The ordinary candidate worker protocol is untouched.
pub(super) fn run_worker(request_path: &Path) -> Result<(), String> {
    super::worker_limits::child_setup()?;
    let mut encoded = Vec::new();
    File::open(request_path).map_err(|e| e.to_string())?
        .take((REQUEST_LIMIT + 1) as u64).read_to_end(&mut encoded).map_err(|e| e.to_string())?;
    if encoded.len() > REQUEST_LIMIT { return Err("MP4 graph request too large".into()); }
    let request: serde_json::Value = serde_json::from_slice(&encoded).map_err(|e| e.to_string())?;
    let seconds = request["seconds"].as_u64().and_then(|s| u32::try_from(s).ok())
        .ok_or("Missing MP4 duration")?;
    let frames = codec::frame_count(seconds)?;
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    { let attr = video.gl_attr(); attr.set_context_profile(sdl2::video::GLProfile::Core); attr.set_context_version(3, 3); }
    let window = video.window("Screenshaver Maker MP4 renderer", 16, 16)
        .hidden().opengl().build().map_err(|e| e.to_string())?;
    let _context = window.gl_create_context()?;
    gl::load_with(|name| video.gl_get_proc_address(name) as *const _);
    crate::maker_library::initialize()?;
    let mut graph = super::graph_from_wire(&request["graph"])?;
    graph.optimization_plan=request["graph"].get("accepted_optimization")
        .and_then(|value|super::optimizer::decode_plan(value).ok());
    graph.validate_renderable()?;
    let variant=match super::optimizer::live_plan(&graph){
        Ok(value)=>value,
        Err(reason)=>{super::operational_log(format_args!("[MAKER OPTIMIZE] MP4 uses original: {reason}"));None}
    };
    let output_path = request_path.with_file_name("video.mp4");
    let file = OpenOptions::new().write(true).create_new(true).open(output_path).map_err(|e| e.to_string())?;
    let mut encoder = codec::Video::new(file)?;
    let stdout = std::io::stdout();
    let mut pipe = stdout.lock();
    let render_graph=variant.as_ref().map_or(&graph,|v|&v.graph);
    let source=variant.as_ref().map(|v|(v.source.as_str(),v.source_sha256.as_str()));
    crate::maker_preview::render_mp4_frames_with_source(render_graph, codec::WIDTH as i32, codec::HEIGHT as i32,
        frames, codec::FPS, source, |index, pixels| {
            encoder.write_frame(pixels)?;
            writeln!(pipe, "{}", serde_json::json!({"progress": index + 1})).map_err(|e| e.to_string())?;
            pipe.flush().map_err(|e| e.to_string())
        })?;
    encoder.finish(frames)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mock_job(parent: &Path, existing: Option<ExistingFile>) -> Job {
        let temp = temporary_directory(parent).unwrap();
        fs::write(temp.join("video.mp4"), b"new video").unwrap();
        let (_, messages) = mpsc::channel();
        Job { child: None, temp, destination: parent.join("clip.mp4"), existing,
            messages, frames: 150, completed: 150, last_progress: Instant::now(),
            worker_error: None }
    }

    #[test]
    fn publication_and_cleanup_are_guarded() {
        let parent = temporary_directory(&std::env::temp_dir()).unwrap();
        let destination = parent.join("clip.mp4");
        let job = mock_job(&parent, None);
        let temp = job.temp.clone();
        // Preserve a destination created after the export began.
        fs::write(&destination, b"late original").unwrap();
        assert!(job.publish().is_err());
        assert_eq!(fs::read(&destination).unwrap(), b"late original");
        drop(job);
        assert!(!temp.exists());
        fs::remove_file(&destination).unwrap();

        let job = mock_job(&parent, None);
        assert_eq!(job.publish().unwrap(), destination);
        assert_eq!(fs::read(&destination).unwrap(), b"new video");
        drop(job);

        // Existing file is kept until final publication; a changed original
        // cannot be replaced under an earlier overwrite confirmation.
        let original = existing_file(&destination).unwrap();
        let job = mock_job(&parent, original);
        fs::write(&destination, b"edited original").unwrap();
        assert!(job.publish().is_err());
        assert_eq!(fs::read(&destination).unwrap(), b"edited original");
        drop(job);
        let job = mock_job(&parent, existing_file(&destination).unwrap());
        assert_eq!(job.publish().unwrap(), destination);
        assert_eq!(fs::read(&destination).unwrap(), b"new video");
        drop(job);
        fs::remove_dir_all(&parent).unwrap();
    }

    #[test]
    fn dialog_defaults_to_ten_seconds() {
        let dialog = Dialog::new("Example.smprj");
        assert_eq!(dialog.seconds, 10);
        assert_eq!(dialog.filename, "Example.mp4");
        assert!(!dialog.running());
    }

    #[test]
    fn filename_validation() {
        assert!(valid_name("Shader clip.mp4"));
        for name in ["", "../x.mp4", "/x.mp4", "x\\y.mp4", "x.glsl", ".mp4"] {
            assert!(!valid_name(name), "{name}");
        }
    }
}
