mod area;
mod capture;
mod compute;
mod cut;
mod drag;
mod files;
mod gpu;
mod history;
mod inspector;
mod layout;
mod mesh;
mod objects;
mod preferences;
mod printing;
mod recovery;
mod studio;
mod ui;
mod workspace;
use eframe::egui::{self as eg, *};
use glam::{Mat4, Quat, Vec3};
use gpu::*;
use manifold3d::Manifold as Solid;
use mesh::Mesh;
use mesh::*;
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
};
const BLUE: Color32 = Color32::from_rgb(15, 125, 182);
const INK: Color32 = Color32::from_rgb(44, 59, 72);
const PAPER: Color32 = Color32::from_rgb(244, 246, 248);
const TOOLS: [&str; 9] = [
    "Import", "Meshmix", "Select", "Sculpt", "Edit", "Analysis", "Shaders", "Export", "Print",
];
type Scene = Vec<Part>;
enum JobResult {
    Scene(Scene, usize),
    Surface(Scene, usize),
    Thickness(Vec<f32>),
}
struct Pending {
    progress: Arc<std::sync::atomic::AtomicUsize>,
    total: usize,
    rx: mpsc::Receiver<Result<JobResult>>,
    cancel: Arc<AtomicBool>,
    name: String,
}
#[derive(Clone)]
struct Settings {
    size: f32,
    brush: &'static str,
    radius: f32,
    strength: f32,
    adaptive: bool,
    shift: Vec3,
    rot: Vec3,
    scale: f32,
    stretch: Vec3,
    reverse: bool,
    axis: usize,
    plane: f32,
    tilt: f32,
    spin: f32,
    both: bool,
    wall: f32,
    res: f32,
    keep_other: bool,
    repair_inputs: bool,
    edge_length: f32,
    hole_limit: bool,
    hole_span: f32,
    ratio: f32,
    limit_error: bool,
    tolerance: f32,
    angle: f32,
    layout: layout::Layout,
    bed: Vec3,
    gap: f32,
    post: f32,
    depth: f32,
    other: usize,
}
impl Settings {
    fn matrix(&self, c: Vec3) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            self.stretch * self.scale,
            Quat::from_euler(
                glam::EulerRot::ZYX,
                self.rot.z.to_radians(),
                self.rot.y.to_radians(),
                self.rot.x.to_radians(),
            ),
            c + self.shift,
        ) * Mat4::from_translation(-c)
    }
    fn reset(&mut self) {
        self.shift = Vec3::ZERO;
        self.rot = Vec3::ZERO;
        self.stretch = Vec3::ONE;
        self.reverse = false;
        self.tilt = 0.;
        self.spin = 0.;
        self.both = false;
        self.scale = 1.
    }
}
struct Dialog {
    action: &'static str,
    dir: PathBuf,
    file: String,
    confirm: bool,
}
struct Editor {
    book: workspace::Book,
    workspace: workspace::Workspace,
    studio: studio::Studio,
    gpu: Arc<Gpu>,
    cam: Camera,
    parts: Scene,
    index: usize,
    tool: &'static str,
    s: Settings,
    history: Vec<history::Entry>,
    future: Vec<history::Entry>,
    selected: HashSet<usize>,
    colour: [f32; 3],
    buffers: Option<Arc<Vec<(wgpu::Buffer, u32, u32)>>>,
    area: area::AreaSelect,
    cut_bounds: std::cell::OnceCell<(Vec3, Vec3)>,
    tree: Option<Bvh>,
    stats: inspector::Inspector,
    thickness: Vec<f32>,
    grid: bool,
    wire: bool,
    browser: bool,
    patch: Option<drag::Drag>,
    stroke: bool,
    print_view: printing::PrintView,
    compute: Option<Arc<compute::Compute>>,
    last_engine: String,
    missed: Option<f32>,
    brush_options: BrushOptions,
    stroke_center: Vec3,
    edited: bool,
    closing: bool,
    allow_close: bool,
    overhang: bool,
    dialog: Option<Dialog>,
    message: String,
    job: Option<Pending>,
    gizmo: Option<usize>,
    preview: Option<Mesh>,
    last: Option<Pos2>,
    hover_hit: Option<Vec3>,
    recovery: Option<recovery::Recovery>,
    diagnostics: String,
    help: bool,
}
impl Editor {
    fn new(gpu: Arc<Gpu>) -> Self {
        Self {
            book: vec![],
            workspace: Default::default(),
            studio: studio::Studio::new(),
            gpu,
            cam: Camera {
                at: Vec3::Z * 44.,
                yaw: 0.52,
                tilt: 0.37,
                span: 130.,
                ortho: false,
            },
            parts: vec![Part::new("Twist vase", Mesh::vase())],
            index: 0,
            tool: "",
            s: Settings {
                size: 40.,
                brush: "Inflate",
                radius: 8.,
                strength: 0.5,
                adaptive: true,
                shift: Vec3::ZERO,
                rot: Vec3::ZERO,
                scale: 1.,
                stretch: Vec3::ONE,
                reverse: false,
                axis: 2,
                plane: 0.,
                tilt: 0.,
                spin: 0.,
                both: false,
                wall: 2.,
                res: 64.,
                keep_other: false,
                repair_inputs: false,
                edge_length: 5.,
                hole_limit: false,
                hole_span: 5.,
                ratio: 0.5,
                limit_error: false,
                tolerance: 0.1,
                angle: 45.,
                layout: Default::default(),
                bed: Vec3::new(220., 220., 250.),
                gap: 8.,
                post: 1.,
                depth: 8.,
                other: 0,
            },
            history: vec![],
            future: vec![],
            selected: HashSet::new(),
            colour: [0.94, 0.87, 0.74],
            buffers: None,
            area: Default::default(),
            cut_bounds: Default::default(),
            tree: None,
            stats: Default::default(),
            thickness: vec![],
            grid: true,
            wire: false,
            browser: true,
            patch: None,
            stroke: false,
            print_view: Default::default(),
            compute: None,
            last_engine: String::new(),
            missed: None,
            brush_options: BrushOptions::default(),
            stroke_center: Vec3::ZERO,
            edited: false,
            closing: false,
            allow_close: false,
            overhang: true,
            dialog: None,
            message: String::new(),
            job: None,
            gizmo: None,
            preview: None,
            last: None,
            hover_hit: None,
            recovery: None,
            diagnostics: String::new(),
            help: false,
        }
    }
    fn record(&mut self) {
        self.studio.sample = false;
        self.history.push(history::Entry::Scene(
            self.parts.clone(),
            self.index,
            self.book.clone(),
        ));
        if self.history.len() > 20 {
            self.history.remove(0);
        }
        self.future.clear();
        self.mark_changed();
    }
    fn mark_changed(&mut self) {
        self.edited = true;
        if let Some(r) = &mut self.recovery {
            r.dirty = true
        }
    }
    fn saved(&mut self) {
        self.edited = false;
        if let Some(r) = &mut self.recovery {
            r.clear()
        }
    }
    fn reset(&mut self) {
        self.area.cancel();
        self.patch = None;
        self.workspace.points.clear();
        self.workspace.rename = None;
        self.last_engine.clear();
        self.missed = None;
        self.studio.stage = None;
        self.studio.mode = 0;
        self.studio.clip = false;
        self.studio.tab = 0;
        self.index = self.index.min(self.parts.len().saturating_sub(1));
        self.selected.clear();
        self.invalidate();
        self.preview = None;
        self.gizmo = None;
        self.s.reset();
        self.s.other = usize::from(self.index == 0 && self.parts.len() > 1);
        self.message.clear()
    }
    fn invalidate(&mut self) {
        self.cut_bounds.take();
        self.print_view.clear();
        self.buffers = None;

        self.tree = None;
        self.thickness.clear();
        self.hover_hit = None
    }
    fn undo(&mut self, redo: bool) {
        let (a, b) = if redo {
            (&mut self.future, &mut self.history)
        } else {
            (&mut self.history, &mut self.future)
        };
        if let Some(delta) = a.pop() {
            b.push(delta.swap(&mut self.parts, &mut self.index, &mut self.book));
            self.reset();
            if self.tool != "Sculpt" || self.parts.is_empty() {
                self.tool = "";
            }
            self.mark_changed()
        }
    }
    fn fit(&mut self) {
        let (l, h) = bounds(
            self.shown()
                .0
                .iter()
                .filter(|p| p.visible)
                .flat_map(|p| p.mesh.p.iter().copied()),
        );
        if l.is_finite() {
            self.cam.at = (l + h) * 0.5;
            self.cam.span = ((h - l).length() * 1.28).max(0.01)
        }
    }
    fn choose(&mut self, t: &'static str) {
        if t == "Import" || t == "Export" {
            self.dialog(t);
            return;
        }
        let old = self.tool;
        self.reset();
        self.tool = if old == t { "" } else { t };
        if self.tool == "Edit" {
            if let Some(p) = self.parts.get(self.index) {
                self.s.plane = p.mesh.center()[self.s.axis]
            }
        }
    }
    fn dialog(&mut self, action: &'static str) {
        self.dialog = Some(Dialog {
            action,
            dir: std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_default(),
            file: match action {
                "Import" => "",
                "Save project" => "scene.mb3",
                "Export visible" => "scene.stl",
                _ => "model.stl",
            }
            .into(),
            confirm: false,
        })
    }
    fn file(&mut self, action: &str, path: PathBuf) -> Result<()> {
        if action == "Import" {
            let (parts, book) = std::panic::catch_unwind(|| files::open_scene(&path))
                .map_err(|_| "The file parser rejected this mesh")??;
            let project = files::ext(&path) == "mb3";
            let replace = self.studio.sample && !self.edited;
            self.record();
            if replace {
                self.parts.clear()
            }
            if project {
                self.parts = parts;
                self.book = book;
                self.workspace.draft.clear();
                self.saved()
            } else {
                self.parts.extend(parts)
            }
            self.index = self.parts.len().saturating_sub(1);
            self.tool = "";
            self.reset();
            self.fit()
        } else if action == "Save project" {
            if files::ext(&path) != "mb3" {
                return Err("Use .mb3 for projects".into());
            }
            files::save_scene(&path, &self.parts, &self.book)?;
            self.saved()
        } else if action == "Export visible" {
            files::save(
                &path,
                &self
                    .parts
                    .iter()
                    .filter(|p| p.visible)
                    .cloned()
                    .collect::<Scene>(),
            )?
        } else {
            files::save(
                &path,
                std::slice::from_ref(self.parts.get(self.index).ok_or("No active object")?),
            )?
        }
        self.message = format!("{action}   •   {}", path.display());
        Ok(())
    }
    fn add(&mut self, p: Part) {
        let replace = self.studio.sample && !self.edited;
        self.record();
        if replace {
            self.parts.clear()
        }
        self.parts.push(p);
        self.index = self.parts.len() - 1;
        self.reset();
        self.fit()
    }
    fn remove(&mut self, faces: bool) {
        if self.parts.is_empty() {
            return;
        }
        if faces && !self.selected.is_empty() {
            let m = self.parts[self.index].mesh.subset(&self.selected, false);
            if m.f.is_empty() {
                self.message = "Use Object Browser to delete the entire object".into();
                return;
            }
            self.record();
            self.parts[self.index].remap_removed(&self.selected);
            self.parts[self.index].mesh = Arc::new(m)
        } else {
            self.record();
            self.parts.remove(self.index);
        }
        self.reset()
    }
    fn duplicate(&mut self) {
        if let Some(obj) = self.parts.get(self.index) {
            let mut p = obj.clone();
            let (l, h) = p.mesh.bounds();
            p.name.push_str(" copy");
            Arc::make_mut(&mut p.mesh)
                .transform(Mat4::from_translation(Vec3::X * (h.x - l.x + 4.)));
            self.studio.sample = false;
            self.add(p)
        }
    }
    fn preview(&mut self) {
        if let Some(p) = self.parts.get(self.index) {
            let mut m = (*p.mesh).clone();
            m.transform(self.s.matrix(m.center()));
            self.preview = Some(m);
            self.buffers = None
        }
    }
    fn apply(&mut self) {
        if let Some(mut st) = self.studio.stage.take() {
            if st.name == "Plane cut" && st.parts.len() > self.parts.len() {
                st.parts[st.index].visible = true;
                st.parts.last_mut().unwrap().visible = true;
            }
            self.record();
            self.parts = st.parts;
            self.index = st.index;
            self.reset();
            self.message = format!("{} applied", st.name);
            return;
        }
        if let Some(m) = self.preview.take() {
            self.record();
            self.parts[self.index].mesh = Arc::new(m);
            self.reset()
        }
    }
    fn start(&mut self, name: &'static str) {
        if self.job.is_some() || self.parts.is_empty() {
            return;
        }
        if self.studio.stage.is_some() {
            return;
        }
        self.apply();
        let mut parts = self.parts.clone();
        let i = self.index;
        let s = self.s.clone();
        let bridge = (name == "Bridge").then(|| self.selected.clone());
        let selection = (name == "Separate faces").then(|| self.selected.clone());
        let extrusion = (name == "Extrude").then(|| {
            (
                self.selected.clone(),
                self.studio.distance,
                self.studio.extrude_axis,
                self.studio.segments,
            )
        });
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        self.job = Some(Pending {
            progress: progress.clone(),
            total: parts[i].mesh.f.len(),
            rx,
            cancel: cancel.clone(),
            name: name.into(),
        });
        std::thread::spawn(move || {
            let work = || -> Result<JobResult> {
                if name != "Arrange" && layout::placement(name) {
                    s.layout.run(&mut parts, i, s.other, name)?;
                    return Ok(JobResult::Scene(parts, i));
                }
                if name == "Join visible" {
                    return objects::join(parts, i);
                }
                if matches!(name, "Separate faces" | "Split shells") {
                    return objects::divide(parts, i, selection.as_ref());
                }
                let m = &parts[i].mesh;
                if name == "Thickness" {
                    return Ok(JobResult::Thickness(m.measure(&progress, &cancel)));
                }
                // Allocate a private copy only for operations that edit it in place.
                let mut out = match name {
                    "Append"
                    | "Mirror"
                    | "Subdivide"
                    | "Reduce"
                    | "Smooth"
                    | "Flip normals"
                    | "Repair"
                    | "Drop to bed"
                    | "Minimise height"
                    | "Optimise orientation" => (**m).clone(),
                    _ => Mesh::default(),
                };
                let mut surface = false;
                let mut j = i;
                match name {
                    "Union" | "Subtract" | "Intersect" | "Append" => {
                        if i == s.other || s.other >= parts.len() {
                            return Err("Choose a second object".into());
                        }
                        let other = &parts[s.other].mesh;
                        if name == "Append" {
                            out.append(other)
                        } else {
                            let (a, b) = (
                                m.boolean_input(s.repair_inputs, "Target")?,
                                other.boolean_input(s.repair_inputs, "Second object")?,
                            );
                            out = Mesh::from(match name {
                                "Union" => a.union(&b),
                                "Subtract" => a.difference(&b),
                                _ => a.intersection(&b),
                            });
                            if out.f.is_empty() {
                                return Err(
                                    "Boolean result is empty. Check overlap and operand order."
                                        .into(),
                                );
                            }
                        }
                        if name == "Append" {
                            let offset = m.f.len();
                            for (key, ids) in parts[s.other].groups.clone() {
                                let mut label = key.clone();
                                let mut n = 2;
                                while parts[i].groups.contains_key(&label) {
                                    label = format!("{key} ({n})");
                                    n += 1;
                                }
                                parts[i].groups.insert(
                                    label,
                                    Arc::new(ids.iter().map(|id| id + offset).collect()),
                                );
                            }
                        }
                        if s.keep_other && name != "Append" {
                            parts[s.other].visible = false;
                        } else {
                            parts.remove(s.other);
                            if s.other < i {
                                j -= 1
                            }
                        }
                    }
                    "Extrude" => {
                        let (faces, depth, axis, segments) = extrusion.as_ref().unwrap();
                        out = m.extrude_steps(faces, *depth, *axis, *segments)?;
                    }
                    "Plane cut" => {
                        let (first, second) = s.cut(m)?;
                        parts[i].groups.clear();
                        out = first;
                        if let Some(other) = second {
                            let name = parts[i].name.clone();
                            parts[i].name = format!("{name} · A");
                            let mut part = Part::new(&format!("{name} · B"), other);
                            part.visible = false;
                            parts.push(part);
                        }
                    }
                    "Mirror" => {
                        let mut scale = Vec3::ONE;
                        scale[s.axis] = -1.;
                        out.transform(
                            Mat4::from_translation(m.center())
                                * Mat4::from_scale(scale)
                                * Mat4::from_translation(-m.center()),
                        )
                    }
                    "Subdivide" => {
                        if m.f.len() > 1_000_000 {
                            return Err("Reduce below one million faces first".into());
                        }
                        out.refine(None)
                    }
                    "Reduce" => {
                        if s.limit_error {
                            out.simplify(s.ratio, Some(s.tolerance))?
                        } else {
                            out.reduce(s.ratio)?
                        }
                    }
                    "Smooth" => out.smooth(),
                    "Flip normals" => out.flip(),
                    "Repair" => out.repair_limited(if s.hole_limit {
                        s.hole_span
                    } else {
                        f32::INFINITY
                    }),
                    "Remesh" | "Surface" => {
                        surface = name == "Surface" || m.manifold().is_err();
                        out = if surface {
                            m.surface_refine(s.edge_length, &cancel)?
                        } else {
                            m.remesh(s.edge_length)?
                        };
                    }
                    "Bridge" => out = m.bridge(bridge.as_ref().unwrap())?,
                    "Largest shell" => {
                        out = Mesh::from(
                            m.manifold()?
                                .decompose()
                                .into_iter()
                                .max_by(|a, b| a.volume().abs().total_cmp(&b.volume().abs()))
                                .ok_or("No shells")?,
                        )
                    }
                    "Hollow" | "Make solid" => {
                        out =
                            m.offset(if name == "Hollow" { s.wall } else { 0. }, s.res, &cancel)?
                    }
                    "Drain hole" => {
                        let c = m.center();
                        let z = m.bounds().0.z;
                        let bore = Solid::cylinder(
                            s.depth as f64 + 1.,
                            s.post as f64,
                            s.post as f64,
                            48,
                            false,
                        )
                        .translate(c.x as f64, c.y as f64, z as f64 - 1.);
                        out = Mesh::from(m.manifold()?.difference(&bore))
                    }
                    "Drop to bed" => {
                        out.transform(Mat4::from_translation(-Vec3::Z * m.bounds().0.z))
                    }
                    "Minimise height" => out.orient(),
                    "Arrange" => {
                        printing::pack_options(
                            &mut parts,
                            s.bed,
                            s.gap,
                            s.layout.margin,
                            s.layout.rotate,
                        )?;
                        return Ok(JobResult::Scene(parts, i));
                    }
                    "Optimise orientation" => printing::orient_for_bed(&mut out, s.bed, s.angle)?,
                    "Supports" | "Branching supports" => {
                        let posts =
                            m.supports(s.gap, s.post, s.angle, name == "Branching supports")?;
                        parts.push(Part::new(name, posts));
                        let idx = parts.len() - 1;
                        return Ok(JobResult::Scene(parts, idx));
                    }
                    _ => return Err("Unknown operation".into()),
                }
                out.check()?;
                if let Some(removed) = bridge.as_ref() {
                    parts[j].remap_removed(removed);
                } else if !matches!(name, "Extrude" | "Mirror" | "Flip normals" | "Append")
                    && parts[j].mesh.f != out.f
                {
                    parts[j].groups.clear();
                }
                parts[j].mesh = Arc::new(out);
                if surface {
                    Ok(JobResult::Surface(parts, j))
                } else {
                    Ok(JobResult::Scene(parts, j))
                }
            };
            let _ = tx.send(
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
                    .unwrap_or_else(|_| Err("Geometry operation failed".into())),
            );
        });
    }
    fn poll(&mut self, ctx: &Context) {
        if let Some(job) = &self.job {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
            let name = job.name.clone();
            match job.rx.try_recv() {
                Ok(result) => {
                    self.job = None;
                    let name = if matches!(&result, Ok(JobResult::Surface(..))) {
                        "Surface".to_string()
                    } else {
                        name
                    };
                    match result {
                        Ok(JobResult::Scene(parts, i)) | Ok(JobResult::Surface(parts, i)) => {
                            if layout::placement(&name)
                                || matches!(
                                    name.as_str(),
                                    "Hollow"
                                        | "Plane cut"
                                        | "Extrude"
                                        | "Repair"
                                        | "Remesh"
                                        | "Surface"
                                        | "Make solid"
                                        | "Bridge"
                                        | "Optimise orientation"
                                        | "Supports"
                                        | "Branching supports"
                                        | "Union"
                                        | "Subtract"
                                        | "Intersect"
                                        | "Reduce"
                                )
                            {
                                self.studio.clip = name == "Hollow";
                                if self.studio.clip {
                                    self.s.axis = 0;
                                    self.s.plane = parts[i].mesh.center().x;
                                    self.s.reverse = true
                                }
                                let placement = layout::placement(&name);
                                self.studio.stage = Some(studio::Stage {
                                    prior_camera: placement.then_some(self.cam),
                                    counts: Default::default(),
                                    name,
                                    parts,
                                    index: i,
                                });
                                self.buffers = None;
                                self.message.clear();
                                if placement {
                                    self.fit();
                                }
                                return;
                            }
                            self.record();
                            self.parts = parts;
                            self.index = i;
                            self.reset();

                            self.message = format!("{name} complete")
                        }
                        Ok(JobResult::Thickness(t)) => {
                            self.thickness = t;
                            self.overhang = false;
                            self.buffers = None
                        }
                        Err(e) => self.message = e,
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.job = None;
                    self.message = "Background worker stopped".into()
                }
                _ => {}
            }
        }
    }
}
impl eframe::App for Editor {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.ui(ctx)
    }
}
fn main() -> eframe::Result<()> {
    recovery::install_log();
    let paths: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if paths.len() == 1 && paths[0].as_os_str() == "--self-test" {
        if let Err(e) = recovery::self_test() {
            eprintln!("FAILED {e}");
            std::process::exit(1)
        }
        return Ok(());
    }
    if paths.first().is_some_and(|v| v.as_os_str() == "--render") {
        if paths.len() < 2 {
            eprintln!("Usage: meshbench-rs --render image.png [tool]");
            std::process::exit(2)
        }
        capture::run(&paths[1..]);
        return Ok(());
    }
    eframe::run_native(
        "MeshBench",
        eframe::NativeOptions {
            renderer: eframe::Renderer::Wgpu,
            depth_buffer: 32,
            viewport: ViewportBuilder::default()
                .with_inner_size([1320., 840.])
                .with_min_inner_size([960., 680.]),
            ..Default::default()
        },
        Box::new(move |cc| {
            let rs = cc.wgpu_render_state.as_ref().unwrap();
            let mut app = Editor::new(Gpu::new(&rs.device, rs.target_format));
            let info = rs.adapter.get_info();
            if matches!(
                info.device_type,
                wgpu::DeviceType::DiscreteGpu
                    | wgpu::DeviceType::IntegratedGpu
                    | wgpu::DeviceType::VirtualGpu
            ) {
                app.compute = Some(Arc::new(compute::Compute::new(&rs.device, &rs.queue)));
            }
            app.studio.adapter = format!("{}  ·  {:?}", info.name, info.backend);
            app.diagnostics = format!(
                "{}  •  {:?}  •  {:?}\n{} {}  •  PCI vendor {:04x}",
                info.name,
                info.backend,
                info.device_type,
                info.driver,
                info.driver_info,
                info.vendor
            );
            if let Err(e) = app.load_preferences() {
                app.message = format!("Preferences ignored: {e}");
            }
            match recovery::state_dir()
                .ok_or("No local state folder".to_string())
                .and_then(recovery::Recovery::open)
            {
                Ok(r) => app.recovery = Some(r),
                Err(e) => app.message = format!("Autosave disabled. {e}"),
            }

            if !paths.is_empty() {
                app.parts.clear();
                app.studio.sample = false;
                for path in paths {
                    if let Err(e) = app.file("Import", path) {
                        app.message = e
                    }
                }
            }
            Ok(Box::new(app))
        }),
    )
}
#[cfg(test)]
mod tests;
