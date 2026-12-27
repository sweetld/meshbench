//! Per-session checkpoints. A single writer owns the atomic replacement.
//! Older snapshots remain available until explicitly dismissed or recovered.
use super::*;
use std::{
    fs,
    thread::JoinHandle,
    time::{Duration, Instant},
};
pub fn state_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_STATE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|s| PathBuf::from(s).join(".local/state")))
        .map(|p| p.join("meshbench"))
}
pub fn install_log() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(dir) = state_dir() {
            let _ = fs::create_dir_all(&dir);
            let _ = fs::write(
                dir.join("last-panic.txt"),
                format!("MeshBench {}\n{}\n", env!("CARGO_PKG_VERSION"), info),
            );
        }
        default(info);
    }))
}
pub struct Recovery {
    path: PathBuf,
    pub offer: Option<PathBuf>,
    pub recovered: Option<PathBuf>,
    timer: Instant,
    worker: Option<JoinHandle<Result<()>>>,
    pub dirty: bool,
}
impl Recovery {
    pub fn open(dir: PathBuf) -> Result<Self> {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)
            .map_err(|e| e.to_string())?;
        let offer = fs::read_dir(&dir)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                let Some(pid) = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .and_then(|n| n.strip_prefix("session-"))
                    .and_then(|n| n.split('-').next())
                    .and_then(|n| n.parse::<u32>().ok())
                else {
                    return false;
                };
                files::ext(p) == "mb3" && !PathBuf::from(format!("/proc/{pid}")).exists()
            })
            .max_by_key(|p| p.metadata().and_then(|v| v.modified()).ok());
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        Ok(Self {
            path: dir.join(format!("session-{}-{nonce}.mb3", std::process::id())),
            offer,
            recovered: None,
            timer: Instant::now(),
            worker: None,
            dirty: false,
        })
    }
    fn finish(&mut self) -> Result<()> {
        if let Some(w) = self.worker.take() {
            w.join().map_err(|_| "Autosave worker stopped")??
        }
        Ok(())
    }
    pub fn clear(&mut self) {
        let _ = self.finish();
        let _ = fs::remove_file(&self.path);
        if let Some(path) = self.recovered.take() {
            let _ = fs::remove_file(path);
        }
        self.dirty = false;
    }
    pub fn tick(&mut self, parts: &Scene, ctx: &Context) -> Result<()> {
        if self.worker.as_ref().is_some_and(|w| w.is_finished()) {
            if let Err(e) = self.finish() {
                self.dirty = true;
                return Err(e);
            }
        }
        if self.worker.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
            return Ok(());
        }
        if !self.dirty {
            return Ok(());
        }
        let wait = Duration::from_secs(30).saturating_sub(self.timer.elapsed());
        if !wait.is_zero() {
            ctx.request_repaint_after(wait);
            return Ok(());
        }
        self.timer = Instant::now();
        self.dirty = false;
        let path = self.path.clone();
        let snapshot = parts.clone();
        self.worker = Some(std::thread::spawn(move || files::save(&path, &snapshot)));
        ctx.request_repaint_after(Duration::from_millis(250));
        Ok(())
    }
}
#[test]
fn checkpoint_round_trip() {
    let dir = std::env::temp_dir().join(format!("mb-recovery-{}", std::process::id()));
    let mut rec = Recovery::open(dir.clone()).unwrap();
    rec.timer -= Duration::from_secs(31);
    rec.dirty = true;
    rec.tick(
        &vec![Part::new("Autosave", Mesh::primitive("Cube", 20.))],
        &Context::default(),
    )
    .unwrap();
    rec.finish().unwrap();
    assert!(Recovery::open(dir.clone()).unwrap().offer.is_none());
    fs::rename(&rec.path, dir.join("session-99999999-old.mb3")).unwrap();
    let path = Recovery::open(dir.clone()).unwrap().offer.unwrap();
    assert_eq!(files::load(&path).unwrap()[0].name, "Autosave");
    fs::remove_dir_all(dir).unwrap();
}
