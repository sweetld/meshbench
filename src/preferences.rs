use super::*;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub struct Preferences {
    grid: bool,
    wire: bool,
    browser: bool,
    ortho: bool,
    floating: bool,
    shadows: bool,
    gloss: f32,
    bed: Vec3,
    snap: bool,
    step: f32,
    radius: f32,
    strength: f32,
    hardness: f32,
    detail: usize,
    front_only: bool,
    adaptive: bool,
    gpu: bool,
}
fn path() -> Result<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|s| PathBuf::from(s).join(".config")))
        .map(|p| p.join("meshbench/preferences.json"))
        .ok_or("No configuration directory".into())
}
impl Editor {
    pub fn preferences(&self) -> Preferences {
        Preferences {
            grid: self.grid,
            wire: self.wire,
            browser: self.browser,
            ortho: self.cam.ortho,
            floating: self.studio.floating,
            shadows: self.studio.shadows,
            gloss: self.studio.gloss,
            bed: self.s.bed,
            snap: self.studio.snap,
            step: self.studio.step,
            radius: self.s.radius,
            strength: self.s.strength,
            hardness: self.brush_options.hardness,
            detail: self.brush_options.detail,
            front_only: self.brush_options.front_only,
            adaptive: self.s.adaptive,
            gpu: self.brush_options.compute.is_some(),
        }
    }
    pub fn restore_preferences(&mut self, p: Preferences) {
        self.grid = p.grid;
        self.wire = p.wire;
        self.browser = p.browser;
        self.cam.ortho = p.ortho;
        self.studio.floating = p.floating;
        self.studio.shadows = p.shadows;
        self.studio.gloss = p.gloss.clamp(0., 1.);
        self.s.bed = p.bed.clamp(Vec3::splat(10.), Vec3::splat(2000.));
        self.studio.snap = p.snap;
        self.studio.step = p.step.clamp(0.01, 1000.);
        self.s.radius = p.radius.clamp(0.05, 10000.);
        self.s.strength = p.strength.clamp(0.01, 1.);
        self.brush_options.hardness = p.hardness.clamp(0., 0.95);
        self.brush_options.detail = p.detail.min(2);
        self.brush_options.front_only = p.front_only;
        self.s.adaptive = p.adaptive;
        self.brush_options.compute = if p.gpu { self.compute.clone() } else { None };
    }
    pub fn load_preferences(&mut self) -> Result<()> {
        match std::fs::read(path()?) {
            Ok(bytes) => {
                self.restore_preferences(serde_json::from_slice(&bytes).map_err(|e| e.to_string())?)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
        Ok(())
    }
    pub fn save_preferences(&self) -> Result<()> {
        let p = path()?;
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        let data = serde_json::to_vec_pretty(&self.preferences()).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(p.parent().unwrap())
            .and_then(|_| std::fs::write(&tmp, data))
            .and_then(|_| std::fs::rename(tmp, p))
            .map_err(|e| e.to_string())
    }
}
