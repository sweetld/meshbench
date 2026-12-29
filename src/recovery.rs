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
    pub fn tick(&mut self, parts: &Scene, book: &workspace::Book, ctx: &Context) -> Result<()> {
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
        let book = book.clone();
        self.worker = Some(std::thread::spawn(move || {
            files::save_scene(&path, &snapshot, &book)
        }));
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
        &vec![workspace::Bookmark {
            name: "Rim".into(),
            camera: Camera {
                at: Vec3::ZERO,
                yaw: 0.,
                tilt: 0.3,
                span: 100.,
                ortho: true,
            },
            pair: Some([Vec3::ZERO, Vec3::X]),
        }],
        &Context::default(),
    )
    .unwrap();
    rec.finish().unwrap();
    assert!(Recovery::open(dir.clone()).unwrap().offer.is_none());
    fs::rename(&rec.path, dir.join("session-99999999-old.mb3")).unwrap();
    let path = Recovery::open(dir.clone()).unwrap().offer.unwrap();
    let (parts, book) = files::open_scene(&path).unwrap();
    assert_eq!(parts[0].name, "Autosave");
    assert_eq!(book[0].name, "Rim");
    assert!(book[0].camera.ortho);
    assert_eq!(book[0].pair, Some([Vec3::ZERO, Vec3::X]));
    fs::remove_dir_all(dir).unwrap();
}

/// Run the same checkpoint writer as the editor, in an isolated session.
pub fn self_test() -> Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("meshbench-check-{}-{nonce}", std::process::id()));
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&dir)
        .map_err(|e| e.to_string())?;
    let scratch = Scratch(dir);
    println!("MeshBench {}  Linux self-test", env!("CARGO_PKG_VERSION"));
    let scene = vec![Part::new("Checkpoint", Mesh::primitive("Twist vase", 88.))];
    let start = Instant::now();
    let mut rec = Recovery::open(scratch.0.clone())?;
    rec.timer -= Duration::from_secs(31);
    rec.dirty = true;
    rec.tick(&scene, &vec![], &Context::default())?;
    rec.finish()?;
    let loaded = files::load(&rec.path)?;
    if loaded.len() != 1
        || loaded[0].name != scene[0].name
        || loaded[0].mesh.f != scene[0].mesh.f
        || loaded[0].mesh.p != scene[0].mesh.p
    {
        return Err("Checkpoint mismatch".into());
    }
    println!(
        "PASS  Checkpoint write and reload, {} triangles in {} ms",
        loaded[0].mesh.f.len(),
        start.elapsed().as_millis()
    );
    let stl = scratch.0.join("roundtrip.stl");
    files::save(&stl, &scene)?;
    let imported = files::load(&stl)?;
    if imported.len() != 1 || imported[0].mesh.f.len() != scene[0].mesh.f.len() {
        return Err("STL triangle count changed".into());
    }
    println!("PASS  STL export and import");
    let image = scratch.0.join("measure.png");
    let start = Instant::now();
    capture::run(&[image.clone(), "Measure".into()]);
    let mut reader = png::Decoder::new(fs::File::open(image).map_err(|e| e.to_string())?)
        .read_info()
        .map_err(|e| e.to_string())?;
    let mut data = vec![0; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut data).map_err(|e| e.to_string())?;
    if data[..frame.buffer_size()]
        .chunks_exact(4)
        .all(|p| p == &data[..4])
    {
        return Err("Blank frame".into());
    }
    println!(
        "PASS  Measure view {} x {} in {} ms (includes graphics startup)",
        frame.width,
        frame.height,
        start.elapsed().as_millis()
    );
    Ok(())
}
