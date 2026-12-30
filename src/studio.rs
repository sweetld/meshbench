use super::*;
use std::f32::consts::{PI, TAU};
pub struct Stage {
    pub prior_camera: Option<Camera>,
    pub counts: std::cell::OnceCell<((usize, usize), (usize, usize))>,
    pub parts: Scene,
    pub index: usize,
    pub name: String,
}
pub struct Studio {
    pub stage: Option<Stage>,
    pub group_name: String,
    pub tab: usize,
    pub mode: usize,
    pub clip: bool,
    pub sample: bool,
    pub adapter: String,
    pub shadows: bool,
    pub gloss: f32,
    pub floating: bool,
    pub selection_mode: usize,
    pub distance: f32,
    pub extrude_axis: usize,
    pub segments: usize,
    pub snap: bool,
    pub step: f32,
    pub remainder: f32,
}
impl Studio {
    pub fn new() -> Self {
        Self {
            stage: None,
            group_name: String::new(),
            tab: 0,
            mode: 0,
            clip: false,
            sample: true,
            adapter: "Offscreen preview".into(),
            shadows: true,
            gloss: 0.44,
            floating: true,
            selection_mode: 0,
            distance: 5.,
            extrude_axis: 0,
            segments: 1,
            snap: false,
            step: 1.,
            remainder: 0.,
        }
    }
}
const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
const RGB: [Color32; 3] = [
    Color32::from_rgb(211, 59, 48),
    Color32::from_rgb(29, 144, 89),
    BLUE,
];
fn action(ui: &mut Ui, name: &str, hint: &str) -> bool {
    ui.add_sized(
        [ui.available_width(), 30.],
        Button::new(RichText::new(name).strong().color(Color32::WHITE)).fill(BLUE),
    )
    .on_hover_text(hint)
    .clicked()
}
pub fn hint(tool: &str) -> &'static str {
    match tool {
        "Meshmix" => "Create a solid shape. The first one replaces the untouched sample.",
        "Select" => "Paint faces with the left mouse button. Shift removes faces.",
        "Sculpt" => "Deform the surface. Shift reverses the brush.",
        "Edit" => "Transform, cut, subtract, simplify or hollow the active object.",
        "Analysis" => "Inspect open edges, thickness and overhangs.",
        "Shaders" => "Adjust colour, surface gloss and ground shadows.",
        "Export" => "Write the active mesh. Use File → Export visible for all objects.",
        "Print" => "Place parts on the bed or generate experimental support posts.",
        _ => "Load a mesh or project. An untouched demo vase is removed.",
    }
}
impl Editor {
    pub fn shown(&self) -> (&Scene, usize) {
        if let Some(st) = &self.studio.stage {
            (&st.parts, st.index)
        } else {
            (&self.parts, self.index)
        }
    }
    pub fn discard(&mut self) {
        if let Some(c) = self.studio.stage.as_ref().and_then(|v| v.prior_camera) {
            self.cam = c;
        }
        self.studio.stage = None;
        self.studio.clip = self.studio.tab == 1;
        self.preview = None;
        self.s.shift = Vec3::ZERO;
        self.s.rot = Vec3::ZERO;
        self.s.stretch = Vec3::ONE;
        self.s.scale = 1.;
        self.buffers = None;
    }
    pub fn clip_plane(&self) -> [f32; 4] {
        if self.tool != "Edit" || !self.studio.clip {
            return [0., 0., 0., 1.];
        }
        if self.studio.tab == 1 && self.studio.stage.is_none() {
            if self.index < self.parts.len() {
                let (n, d) = self.s.equation(self.plane_center());
                return n.extend(-d).to_array();
            }
        }
        let sign = if self.s.reverse { -1. } else { 1. };
        (AXES[self.s.axis] * sign)
            .extend(-self.s.plane * sign)
            .to_array()
    }
    pub fn edit_tab(&mut self, i: usize) {
        if self.tool != "Edit" {
            self.choose("Edit")
        }
        self.studio.tab = i;
        self.studio.clip = i == 1;
        if let Some(p) = self.parts.get(self.index) {
            self.s.plane = p.mesh.center()[self.s.axis]
        }
    }
    fn plane_widget(&mut self, ui: &mut Ui) {
        let (scene, i) = self.shown();
        let (l, h) = scene[i].mesh.bounds();
        ui.horizontal(|ui| {
            ui.label("Axis");
            for (i, label) in ["X", "Y", "Z"].iter().enumerate() {
                if ui.selectable_value(&mut self.s.axis, i, *label).changed() {
                    self.s.plane = (l[i] + h[i]) * 0.5
                }
            }
        });
        let axis = self.s.axis;
        ui.label("Plane position");
        ui.add(
            Slider::new(&mut self.s.plane, l[axis]..=h[axis])
                .suffix(" mm")
                .max_decimals(2),
        )
        .on_hover_text("Drag to inspect the inside. The orange surface is the back of the mesh.");
        ui.checkbox(&mut self.s.reverse, "Keep lower side");
        if ui.small_button("Centre plane").clicked() {
            self.s.plane = (l[axis] + h[axis]) * 0.5
        }
    }
    pub fn operation_panel(&mut self, ui: &mut Ui) {
        ui.set_width(236.);
        if self.parts.is_empty() {
            ui.label("Choose Meshmix or Import to begin.");
            return;
        }
        if let Some(st) = &mut self.studio.stage {
            if st.name == "Plane cut" && st.parts.len() > self.parts.len() {
                let last = st.parts.len() - 1;
                ui.label("Inspect a capped half. Apply keeps both.");
                ui.horizontal(|ui| {
                    for (index, label) in [(st.index, "Half A"), (last, "Half B")] {
                        if ui
                            .selectable_label(st.parts[index].visible, label)
                            .clicked()
                        {
                            st.parts[st.index].visible = index == st.index;
                            st.parts[last].visible = index == last;
                            self.buffers = None;
                        }
                    }
                });
                ui.label(format!(
                    "A {} · B {} triangles",
                    st.parts[st.index].mesh.f.len(),
                    st.parts[last].mesh.f.len()
                ));
            }
        }
        if let Some(st) = &self.studio.stage {
            let name = st.name.clone();
            let m = &st.parts[st.index].mesh;
            ui.heading(format!("{} preview", name));
            if name == "Repair" {
                self.stats.panel(ui, m);
            }
            let supports = matches!(name.as_str(), "Supports" | "Branching supports");
            if layout::placement(&name) {
                ui.label(format!(
                    "{} visible objects",
                    st.parts.iter().filter(|p| p.visible).count()
                ));
                let d = m.center() - self.parts[self.index].mesh.center();
                ui.label(format!(
                    "Active shift (mm)\nX {:+.2}   Y {:+.2}   Z {:+.2}",
                    d.x, d.y, d.z
                ));
                if name == "Arrange" {
                    ui.label(format!(
                        "Edge margin {:.2} mm · gap {:.2} mm",
                        self.s.layout.margin, self.s.gap
                    ));
                } else {
                    ui.small("Check for overlaps and bed clearance before printing.");
                }
            } else if supports {
                ui.label(format!("{} new support triangles", m.f.len()));
                ui.label("Apply adds a separate support object. Inspect contacts in a slicer.");
            } else if name != "Plane cut" || st.parts.len() == self.parts.len() {
                ui.label(format!(
                    "{} → {} triangles",
                    self.parts[self.index].mesh.f.len(),
                    m.f.len()
                ));
            }
            if name == "Optimise orientation" {
                ui.label(
                    "Centres this part on the bed. Arrange visible parts again to avoid overlap.",
                );
            }
            if matches!(name.as_str(), "Subtract" | "Union" | "Intersect") {
                ui.label(if self.s.keep_other {
                    "Apply keeps the second object hidden. Show it again in Object Browser."
                } else {
                    "Apply replaces both objects."
                });
            }
            if name == "Surface" {
                ui.label("Long edges split on the existing surface. Openings and non-manifold edges are retained.");
                ui.checkbox(&mut self.wire, "Wireframe");
            }
            if matches!(
                name.as_str(),
                "Bridge" | "Repair" | "Remesh" | "Surface" | "Make solid"
            ) {
                let counts = |mesh: &Mesh| {
                    let edges = mesh.edges();
                    (
                        edges.values().filter(|e| e.0 == 1).count(),
                        edges.values().filter(|e| e.0 > 2).count(),
                    )
                };
                let &((a, b), (x, y)) = st
                    .counts
                    .get_or_init(|| (counts(&self.parts[self.index].mesh), counts(m)));
                ui.label(format!("Boundary edges  {a} → {x}"));
                ui.label(format!("Non-manifold edges  {b} → {y}"));
                if x + y > 0 {
                    ui.colored_label(Color32::DARK_RED, "Open or non-manifold edges remain.");
                }
            }
            if !supports && self.parts[self.index].groups.len() > st.parts[st.index].groups.len() {
                ui.colored_label(
                    Color32::DARK_RED,
                    "Applying removes face groups that cannot be mapped.",
                );
            }
            if name == "Hollow" {
                ui.label(format!("Wall target  {:.2} mm", self.s.wall));
                ui.checkbox(&mut self.studio.clip, "Inspect cross-section");
                if self.studio.clip {
                    self.plane_widget(ui)
                }
                ui.label("Apply keeps the entire shell. The inspection plane is temporary.");
            } else {
                ui.label("Orbit to inspect the result. Cancel restores your original objects.");
            }
            ui.separator();
            if action(ui, "Apply result", "Commit as one undoable edit") {
                self.apply()
            }
            if ui.button("Cancel preview").clicked() {
                self.discard()
            }
            return;
        }
        let pending = self.preview.is_some();
        ui.add_enabled_ui(!pending, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (i, label) in [
                    "Transform",
                    "Plane cut",
                    "Boolean",
                    "Reduce",
                    "Hollow",
                    "Repair",
                    "Align",
                ]
                .iter()
                .enumerate()
                {
                    if ui.selectable_label(self.studio.tab == i, *label).clicked() {
                        self.edit_tab(i)
                    }
                }
            });
        });
        ui.separator();
        if !self.parts[self.index].visible {
            ui.label("Show the active object in Object Browser to edit it.");
            return;
        }
        match self.studio.tab {
            6 => self.layout_panel(ui),
            0 => {
                ui.horizontal(|ui| {
                    for (i, n) in ["Move", "Rotate", "Scale"].iter().enumerate() {
                        ui.selectable_value(&mut self.studio.mode, i, *n);
                    }
                });
                ui.label(
                    [
                        "Drag an arrow tip to move along its axis.",
                        "Drag a coloured ring to rotate around its axis.",
                        "Drag a square to resize. The centre scales all axes.",
                    ][self.studio.mode],
                );
                if self.studio.mode == 0 {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.workspace.absolute, false, "Offset");
                        ui.selectable_value(&mut self.workspace.absolute, true, "World centre");
                    });
                }
                let absolute = self.studio.mode == 0 && self.workspace.absolute;
                let origin = if absolute {
                    self.parts[self.index].mesh.center()
                } else {
                    Vec3::ZERO
                };
                let mut position = self.s.shift + origin;
                let mut changed = false;
                for i in 0..3 {
                    ui.horizontal(|ui| {
                        ui.colored_label(RGB[i], ["X", "Y", "Z"][i]);
                        let f = match self.studio.mode {
                            0 => DragValue::new(&mut position[i])
                                .max_decimals(4)
                                .speed(0.1)
                                .suffix(" mm"),
                            1 => DragValue::new(&mut self.s.rot[i]).speed(0.5).suffix("°"),
                            _ => DragValue::new(&mut self.s.stretch[i])
                                .speed(0.01)
                                .range(0.001..=1000.)
                                .suffix(" ×"),
                        };
                        changed |= ui
                            .add_sized([168., 25.], f)
                            .on_hover_text("Drag to change or click to type a value")
                            .changed();
                    });
                }
                if changed && self.studio.mode == 0 {
                    self.s.shift = position - origin;
                }
                if self.studio.mode == 2 {
                    ui.horizontal(|ui| {
                        ui.label("Uniform");
                        changed |= ui
                            .add(
                                DragValue::new(&mut self.s.scale)
                                    .speed(0.01)
                                    .range(0.001..=1000.)
                                    .suffix(" ×"),
                            )
                            .changed();
                    });
                }
                if self.studio.mode == 0 {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.studio.snap, "Snap moves");
                        ui.add(
                            DragValue::new(&mut self.studio.step)
                                .range(0.01..=1000.)
                                .speed(0.1)
                                .suffix(" mm"),
                        );
                    });
                }
                if changed {
                    self.preview()
                }
                if self.studio.mode == 0 {
                    let source = self
                        .preview
                        .as_ref()
                        .unwrap_or(&self.parts[self.index].mesh);
                    let (lo, hi) = source.bounds();
                    let center = (lo + hi) * 0.5;
                    if ui.button("Centre on bed").clicked() {
                        self.s.shift -= Vec3::new(center.x, center.y, lo.z);
                        self.preview();
                    }
                    if self.parts.len() > 1 {
                        ui.label("Align to object");
                        ComboBox::from_id_salt("alignment")
                            .selected_text(&self.parts[self.s.other].name)
                            .show_ui(ui, |ui| {
                                for (j, p) in self.parts.iter().enumerate() {
                                    if j != self.index {
                                        ui.selectable_value(&mut self.s.other, j, &p.name);
                                    }
                                }
                            });
                        let (a, b) = self.parts[self.s.other].mesh.bounds();
                        for i in 0..3 {
                            ui.horizontal(|ui| {
                                ui.colored_label(RGB[i], ["X", "Y", "Z"][i]);
                                for (label, d) in [
                                    ("Min", a[i] - lo[i]),
                                    ("Centre", (a[i] + b[i]) * 0.5 - center[i]),
                                    ("Max", b[i] - hi[i]),
                                ] {
                                    if ui.small_button(label).clicked() {
                                        self.s.shift[i] += d;
                                        self.preview();
                                    }
                                }
                            });
                        }
                    }
                }
                ui.separator();
                ui.add_enabled_ui(self.preview.is_some(), |ui| {
                    if action(ui, "Apply transform", "Enter to apply") {
                        self.apply()
                    }
                    if ui.button("Reset transform").clicked() {
                        self.discard()
                    }
                });
                if pending {
                    ui.label("Apply or reset before changing tools.");
                }
            }
            1 => {
                ui.heading("Plane cut");
                self.cut_panel(ui);
                ui.checkbox(&mut self.studio.clip, "Live cutaway");
                ui.label("Slide to position the cut. Preview adds the flat cap on a closed mesh.");
                if action(
                    ui,
                    "Preview cut",
                    "Compute the closed result without changing the original",
                ) {
                    self.start("Plane cut")
                }
                if ui
                    .button("Mirror on base axis")
                    .on_hover_text("Reflect about the object centre on this axis")
                    .clicked()
                {
                    self.start("Mirror")
                }
            }
            2 => {
                ui.heading("Boolean");
                ui.label(format!("Target   {}", self.parts[self.index].name));
                if self.parts.len() < 2 {
                    ui.label("Add a second, overlapping solid with Meshmix, then select the target in Object Browser.");
                    return;
                }
                ui.label("Second object");
                ComboBox::from_id_salt("operand")
                    .selected_text(format!(
                        "{}  {}",
                        self.s.other + 1,
                        self.parts[self.s.other].name
                    ))
                    .show_ui(ui, |ui| {
                        for (i, p) in self.parts.iter().enumerate() {
                            if i != self.index {
                                ui.selectable_value(
                                    &mut self.s.other,
                                    i,
                                    format!("{}  {}", i + 1, p.name),
                                );
                            }
                        }
                    });
                ui.label("Subtract cuts the second object out of the target.");
                ui.checkbox(&mut self.s.keep_other, "Keep second object hidden");
                ui.checkbox(&mut self.s.repair_inputs,"Repair invalid inputs").on_hover_text("Attempts to close holes on temporary copies. Inspect the preview carefully.");
                for (n, h) in [
                    ("Subtract", "Carve the second object out of the target"),
                    ("Union", "Fuse the two solids"),
                    ("Intersect", "Keep only the shared volume"),
                ] {
                    if action(ui, &format!("Preview {}", n.to_lowercase()), h) {
                        self.start(n)
                    }
                }
                if ui
                    .button("Append shells")
                    .on_hover_text("Combine without fusing, applies immediately")
                    .clicked()
                {
                    self.start("Append")
                }
            }
            3 => {
                ui.heading("Reduce triangles");
                let n = self.parts[self.index].mesh.f.len();
                let mut pct = (self.s.ratio * 100.).round();
                ui.label("Percentage to keep");
                ui.add(Slider::new(&mut pct, 1.0..=99.).integer().suffix("%"));
                self.s.ratio = pct / 100.;
                ui.label(format!(
                    "{n} → approx. {} triangles",
                    (n as f32 * self.s.ratio).round() as usize
                ));
                ui.checkbox(&mut self.s.limit_error, "Limit geometric error");
                if self.s.limit_error {
                    ui.add(
                        DragValue::new(&mut self.s.tolerance)
                            .range(0.001..=100.)
                            .speed(0.01)
                            .suffix(" mm"),
                    );
                    ui.label("The simplifier can retain extra triangles to meet its estimated error target.");
                }
                ui.label("Open borders are protected. Check fine supports in the preview.");
                if action(
                    ui,
                    "Preview reduction",
                    "Compare the actual triangle count before applying",
                ) {
                    self.start("Reduce")
                }
            }
            4 => {
                ui.heading("Hollow");
                ui.label("Wall thickness");
                ui.add(
                    Slider::new(&mut self.s.wall, 0.1..=25.)
                        .logarithmic(true)
                        .suffix(" mm"),
                );
                ui.add(
                    Slider::new(&mut self.s.res, 16.0..=192.)
                        .integer()
                        .text("Resolution"),
                );
                let (l, h) = self.parts[self.index].mesh.bounds();
                let pitch = (h - l).max_element() / self.s.res;
                ui.label(format!("Sample spacing  {pitch:.2} mm"));
                if pitch > self.s.wall {
                    ui.colored_label(Color32::DARK_RED, "Raise resolution or wall thickness.");
                }
                ui.add_enabled_ui(pitch <= self.s.wall, |ui| {
                    if action(
                        ui,
                        "Preview hollow",
                        "Inspect the shell with a movable cross-section",
                    ) {
                        self.start("Hollow")
                    }
                });
                ui.separator();
                ui.label("Drain from bottom centre");
                ui.add(
                    DragValue::new(&mut self.s.post)
                        .prefix("Radius  ")
                        .suffix(" mm")
                        .speed(0.1)
                        .range(0.1..=100.),
                );
                ui.add(
                    DragValue::new(&mut self.s.depth)
                        .prefix("Depth  ")
                        .suffix(" mm")
                        .speed(0.1)
                        .range(0.1..=10000.),
                );
                if ui.button("Drill hole").clicked() {
                    self.start("Drain hole")
                }
            }
            _ => {
                ui.heading("Repair and remesh");
                self.stats.panel(ui, &self.parts[self.index].mesh);
                ui.checkbox(&mut self.s.hole_limit, "Limit hole filling");
                if self.s.hole_limit {
                    ui.add(
                        DragValue::new(&mut self.s.hole_span)
                            .range(0.0..=100000.)
                            .speed(0.1)
                            .suffix(" mm"),
                    );
                    ui.label("Maximum bounding box diagonal. Zero preserves openings.");
                }
                if action(
                    ui,
                    "Preview repair",
                    "Correct winding and weld duplicate points",
                ) {
                    self.start("Repair");
                }
                ui.separator();
                ui.label("Target edge length");
                ui.add(
                    DragValue::new(&mut self.s.edge_length)
                        .range(0.01..=100000.)
                        .speed(0.1)
                        .suffix(" mm"),
                );
                if action(
                    ui,
                    "Preview remesh",
                    "Falls back to surface refinement on meshes rejected by the solid tool",
                ) {
                    self.start("Remesh");
                }
                if ui.button("Preview surface only").clicked() {
                    self.start("Surface");
                }
                ui.label("Open meshes use surface refinement. Holes stay open.");
                ui.separator();
                ui.add(
                    Slider::new(&mut self.s.res, 16.0..=192.)
                        .integer()
                        .text("Resolution"),
                );
                if ui.button("Preview Make solid").clicked() {
                    self.start("Make solid");
                }
                ui.separator();
                ui.label("Immediate edits · Ctrl+Z to undo");
                for (n, h) in [
                    ("Flip normals", "Reverse all triangle windings"),
                    ("Subdivide", "Add triangles for finer sculpting"),
                    ("Smooth", "Relax surface noise"),
                    ("Largest shell", "Keep the largest closed component"),
                ] {
                    if ui
                        .add_sized([216., 28.], Button::new(n))
                        .on_hover_text(h)
                        .clicked()
                    {
                        self.start(n)
                    }
                }
            }
        }
    }
    pub fn cube(&mut self, ctx: &Context, r: Rect) {
        Area::new("orientation".into())
            .fixed_pos(r.right_top() + vec2(-151., 61.))
            .movable(false)
            .show(ctx, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(vec2(135., 135.), Sense::click_and_drag());
                let c = rect.center();
                let painter = ui.painter();
                let dir = self.cam.dir();
                let right = Vec3::Z.cross(dir).normalize();
                let up = dir.cross(right);
                let project = |q: Vec3| c + vec2(q.dot(right), -q.dot(up)) * 34.;
                let cursor = response.hover_pos();
                let mut face = None;
                for i in 0..3 {
                    let a = AXES[i];
                    if dir.dot(a).abs() < 0.001 {
                        continue;
                    }
                    let normal = a * dir.dot(a).signum();
                    let u = AXES[(i + 1) % 3];
                    let v = AXES[(i + 2) % 3];
                    let pts = [
                        normal - u - v,
                        normal + u - v,
                        normal + u + v,
                        normal - u + v,
                    ]
                    .map(project);
                    let hover = cursor.is_some_and(|p| points_inside(&pts, p));
                    if hover {
                        face = Some(normal)
                    }
                    let base = [
                        Color32::from_rgb(190, 205, 218),
                        Color32::from_rgb(222, 232, 241),
                        Color32::WHITE,
                    ][i];
                    painter.add(Shape::convex_polygon(
                        pts.to_vec(),
                        if hover {
                            Color32::from_rgb(140, 211, 248)
                        } else {
                            base
                        },
                        (1.3, INK),
                    ));
                    let name = if dir[i] > 0. {
                        ["Right", "Back", "Top"][i]
                    } else {
                        ["Left", "Front", "Bottom"][i]
                    };
                    if dir[i].abs() > 0.34 {
                        painter.text(
                            project(normal),
                            Align2::CENTER_CENTER,
                            name,
                            FontId::proportional(11.),
                            INK,
                        );
                    }
                }
                if response.dragged() {
                    let d = ctx.input(|i| i.pointer.delta());
                    self.cam.yaw -= d.x * 0.015;
                    self.cam.tilt = (self.cam.tilt + d.y * 0.015).clamp(-1.5706, 1.5706)
                }
                if response.clicked() {
                    if let Some(v) = face {
                        self.cam.yaw = if v.z.abs() > 0.9 { 0. } else { v.x.atan2(-v.y) };
                        self.cam.tilt = v.z * 1.5706
                    }
                }
                response.on_hover_text("Click a face to align the view or drag to orbit");
            });
    }
    pub fn ring(&self, r: Rect, i: usize) -> Vec<Pos2> {
        let c = self.parts[self.index].mesh.center() + self.s.shift;
        let (u, v) = (AXES[(i + 1) % 3], AXES[(i + 2) % 3]);
        (0..=80)
            .map(|j| {
                let a = TAU * j as f32 / 80.;
                self.cam
                    .screen(r, c + (u * a.cos() + v * a.sin()) * self.cam.span * 0.134)
            })
            .collect()
    }
    pub fn show_handles(&self, r: Rect, p: &Painter) {
        self.draw_cut(r, p);
        if self.studio.tab != 0 || self.studio.stage.is_some() {
            return;
        }
        let handles = self.handles(r);
        let center = handles[0].0;
        for (i, &(a, b)) in handles.iter().enumerate() {
            let col = RGB[i];
            if self.studio.mode == 1 {
                let ring = self.ring(r, i);
                p.add(Shape::line(
                    ring.clone(),
                    (4., Color32::from_white_alpha(130)),
                ));
                p.add(Shape::line(ring, (2.5, col)));
                continue;
            }
            if self.studio.mode == 2 {
                p.line_segment([a, b], (2.5, col));
                p.rect_filled(Rect::from_center_size(b, Vec2::splat(13.)), 2, col);
            } else {
                p.arrow(a, b - a, (3., col));
                p.circle_filled(b, 5., col);
            }
            p.text(
                b + (b - a).normalized() * 16.,
                Align2::CENTER_CENTER,
                ["X", "Y", "Z"][i],
                FontId::proportional(15.),
                col,
            );
        }
        if self.studio.mode == 2 {
            p.rect_filled(Rect::from_center_size(center, Vec2::splat(16.)), 2, INK);
        }
    }
    pub fn handle_hit(&self, r: Rect, pos: Pos2) -> Option<usize> {
        if self.studio.tab == 1 {
            return self.cut_hit(r, pos);
        }
        if self.studio.tab != 0 || self.studio.stage.is_some() {
            return None;
        }
        let handles = self.handles(r);
        if self.studio.mode == 2 && handles[0].0.distance(pos) < 12. {
            return Some(3);
        }
        if self.studio.mode == 1 {
            let mut best = (10., None);
            for i in 0..3 {
                for point in self.ring(r, i) {
                    let d = point.distance(pos);
                    if d < best.0 {
                        best = (d, Some(i))
                    }
                }
            }
            return best.1;
        }
        handles.iter().position(|(_, b)| b.distance(pos) < 13.)
    }
    pub fn drag_handle(&mut self, r: Rect, pos: Pos2, delta: Vec2, i: usize) {
        if self.studio.tab == 1 {
            self.move_cut(r, delta, i);
            return;
        }
        let (a, b) = self.handles(r)[i.min(2)];
        let along = delta.dot((b - a).normalized());
        match self.studio.mode {
            0 => {
                let movement = along * self.cam.span / r.height();
                if self.studio.snap {
                    self.studio.remainder += movement;
                    let step = self.studio.step;
                    let shift = (self.studio.remainder / step).round() * step;
                    self.studio.remainder -= shift;
                    if shift == 0. {
                        return;
                    }
                    self.s.shift[i] += shift;
                } else {
                    self.s.shift[i] += movement;
                }
            }
            1 => {
                let q = pos - a;
                let old = q - delta;
                let angle = (old.x * q.y - old.y * q.x).atan2(old.dot(q));
                let d = self.cam.dir()[i];
                self.s.rot[i] += if d.abs() < 0.15 {
                    delta.x - delta.y
                } else {
                    -angle * 180. / PI * d.signum()
                };
            }
            _ => {
                let (factor, motion) = if i == 3 {
                    (&mut self.s.scale, delta.x - delta.y)
                } else {
                    (&mut self.s.stretch[i], along)
                };
                *factor = (*factor * (motion * 0.009).exp()).clamp(0.001, 1000.)
            }
        }
        self.preview();
    }
}
fn points_inside(pts: &[Pos2; 4], p: Pos2) -> bool {
    let cross = |i: usize| {
        let a = pts[(i + 1) % 4] - pts[i];
        let b = p - pts[i];
        a.x * b.y - a.y * b.x
    };
    (0..4).all(|i| cross(i) >= 0.) || (0..4).all(|i| cross(i) <= 0.)
}
