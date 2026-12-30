use super::*;

#[derive(Default)]
pub struct Workspace {
    pub draft: String,
    pub points: Vec<Vec3>,
    snap: bool,
    pub absolute: bool,
    pub rename: Option<String>,
}

impl Editor {
    // Cast on click, not on every pointer movement. Retain the active object's tree.
    pub fn pick_visible(&mut self, rect: Rect, pos: Pos2, snap: bool) -> Option<(usize, Vec3)> {
        let (eye, dir) = self.cam.ray(rect, pos);
        let mut nearest = f32::INFINITY;
        let mut hit = None;
        for (j, part) in self.parts.iter().enumerate().filter(|(_, p)| p.visible) {
            let mesh = &part.mesh;
            let candidate = if j == self.index {
                self.tree
                    .get_or_insert_with(|| Bvh::build(mesh))
                    .hit(mesh, eye, dir)
            } else {
                Bvh::build(mesh).hit(mesh, eye, dir)
            };
            if let Some((t, i)) = candidate {
                if t >= nearest {
                    continue;
                }
                nearest = t;
                let p = eye + dir * t;
                let p = if snap {
                    mesh.tri(i)
                        .into_iter()
                        .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
                        .unwrap()
                } else {
                    p
                };
                hit = Some((j, p));
            }
        }
        hit
    }
    pub fn viewport_click(&mut self, r: Rect, pos: Pos2, double: bool) {
        let measuring = self.workspace_active();
        if !measuring && !self.tool.is_empty() {
            return;
        }
        if let Some((j, p)) = self.pick_visible(r, pos, measuring && self.workspace.snap) {
            if measuring {
                if self.workspace.points.len() == 2 {
                    self.workspace.points.clear();
                }
                self.workspace.points.push(p);
            } else {
                if j != self.index {
                    self.index = j;
                    self.reset();
                }
                if double {
                    self.focus_object()
                }
            }
        }
    }
    fn workspace_active(&self) -> bool {
        self.tool == "Measure"
    }
    pub fn measure_panel(&mut self, ui: &mut Ui) {
        ui.set_width(224.);
        ui.label(match self.workspace.points.len() {
            0 => "Click a surface to place A.",
            1 => "Click a second surface to place B.",
            _ => "Click again to start a new measurement.",
        });
        ui.checkbox(&mut self.workspace.snap, "Snap to triangle vertex");
        ui.separator();
        if let [a, b] = self.workspace.points.as_slice() {
            let d = *b - *a;
            ui.heading(format!("{:.3} mm", d.length()));
            ui.label("Straight-line distance");
            for (i, axis) in ["X", "Y", "Z"].iter().enumerate() {
                ui.monospace(format!("Δ{axis}  {:+.3} mm", d[i]));
            }
            ui.separator();
        }
        for (label, point) in ["A", "B"].iter().zip(&self.workspace.points) {
            ui.strong(format!("{label} · mm"));
            ui.label(format!("{:.2}, {:.2}, {:.2}", point.x, point.y, point.z));
        }
        ui.horizontal(|ui| {
            if ui.button("Back").clicked() {
                self.workspace.points.pop();
            }
            if ui.button("Clear").clicked() {
                self.workspace.points.clear();
            }
        });
        self.bookmarks(ui);
    }
    pub fn draw_measure(&self, r: Rect, p: &Painter) {
        if self.cam.ortho {
            let units = self.cam.span / r.height();
            let raw = units * 145.;
            let base = 10f32.powf(raw.log10().floor());
            let length = base
                * if raw >= 5. * base {
                    5.
                } else if raw >= 2. * base {
                    2.
                } else {
                    1.
                };
            let mid = r.center_bottom() - vec2(0., 26.);
            let half = vec2(length / units * 0.5, 0.);
            let tick = vec2(0., 5.);
            p.line_segment([mid - half, mid + half], (2., INK));
            for end in [mid - half, mid + half] {
                p.line_segment([end - tick, end + tick], (2., INK));
            }
            p.text(
                mid - tick,
                Align2::CENTER_BOTTOM,
                format!("{length:.4} mm").replace(".0000 ", " "),
                FontId::proportional(13.),
                INK,
            );
        }
        let points = &self.workspace.points;
        let project = |v: Vec3| self.cam.screen(r, v);
        if points
            .iter()
            .any(|v| (self.cam.matrix(r) * v.extend(1.)).w <= 0.)
        {
            return;
        }
        if let [a, b] = points.as_slice() {
            let line = [project(*a), project(*b)];
            p.line_segment(line, (4., INK));
            p.line_segment(line, (2., Color32::WHITE));
            let mid = line[0].lerp(line[1], 0.5) + vec2(0., -22.);
            let label = format!("{:.3} mm", a.distance(*b));
            let galley = p.layout_no_wrap(label, FontId::proportional(15.), Color32::WHITE);
            let box_rect = Rect::from_center_size(mid, galley.size());
            p.rect_filled(box_rect.expand2(vec2(8., 4.)), 5., INK);
            p.galley(box_rect.min, galley, Color32::WHITE);
        }
        for (v, name) in points.iter().zip(["A", "B"]) {
            let q = project(*v);
            p.circle_filled(q, 6., BLUE);
            p.circle_stroke(q, 6., (2., Color32::WHITE));
            let tag = q + vec2(0., 19.);
            p.circle_filled(tag, 10., INK);
            p.text(
                tag,
                Align2::CENTER_CENTER,
                name,
                FontId::proportional(13.),
                Color32::WHITE,
            );
        }
    }
    pub fn focus_object(&mut self) {
        if let Some(p) = self.parts.get(self.index) {
            if !p.visible {
                self.message = "Show this object before focusing it.".into();
                return;
            }
            let (l, h) = p.mesh.bounds();
            self.cam.at = (l + h) * 0.5;
            self.cam.span = ((h - l).length() * 1.28).max(0.01);
        }
    }
    pub fn set_visibility(&mut self, only_active: bool) {
        if !self
            .parts
            .iter()
            .enumerate()
            .any(|(j, p)| p.visible != (!only_active || j == self.index))
        {
            return;
        }
        self.record();
        for (j, p) in self.parts.iter_mut().enumerate() {
            p.visible = !only_active || j == self.index;
        }
        self.buffers = None;
        self.hover_hit = None;
        if only_active {
            self.focus_object()
        } else {
            self.fit()
        }
    }
    pub fn rename_object(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() || self.parts.is_empty() || self.parts[self.index].name == name {
            return;
        }
        self.record();
        self.parts[self.index].name = name.to_owned();
    }
    pub fn object_actions(&mut self, ui: &mut Ui) {
        if self.parts.is_empty() {
            return;
        }
        ui.horizontal(|ui| {
            if ui.small_button("Rename").clicked() {
                self.workspace.rename = Some(self.parts[self.index].name.clone());
            }
            if ui.small_button("Isolate").clicked() {
                self.set_visibility(true)
            }
            if ui.small_button("Show all").clicked() {
                self.set_visibility(false)
            }
        });
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    self.parts[self.index].visible
                        && self.parts.iter().filter(|p| p.visible).count() > 1,
                    Button::new("Join visible"),
                )
                .on_hover_text("Combine visible objects without welding or solid union")
                .clicked()
            {
                self.start("Join visible");
            }
            if ui
                .button("Split shells")
                .on_hover_text("Separate edge-connected components of the active object")
                .clicked()
            {
                self.start("Split shells");
            }
        });
        if let Some(name) = &mut self.workspace.rename {
            let resp = ui.add(
                TextEdit::singleline(name)
                    .desired_width(202.)
                    .char_limit(100),
            );
            let mut apply = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let mut cancel = false;
            ui.horizontal(|ui| {
                apply |= ui
                    .add_enabled(!name.trim().is_empty(), Button::new("Save name"))
                    .clicked();
                cancel = ui.button("Cancel").clicked();
            });
            if apply || cancel {
                let name = self.workspace.rename.take().unwrap();
                if apply {
                    self.rename_object(&name);
                }
            }
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Bookmark {
    pub name: String,
    pub camera: Camera,
    pub pair: Option<[Vec3; 2]>,
}
pub type Book = Vec<Bookmark>;
impl Editor {
    pub(crate) fn pin(&mut self, pair: Option<[Vec3; 2]>) {
        let mut name = self.workspace.draft.trim().to_string();
        if name.is_empty() {
            let prefix = if pair.is_some() { "Distance" } else { "View" };
            let mut i = 1;
            while self.book.iter().any(|b| b.name == format!("{prefix} {i}")) {
                i += 1;
            }
            name = format!("{prefix} {i}");
        }
        if self.book.iter().any(|b| b.name == name) {
            self.message = "Choose a different bookmark name.".into();
            return;
        }
        self.record();
        self.book.push(Bookmark {
            name,
            camera: self.cam,
            pair,
        });
        self.workspace.draft.clear();
    }
    pub(crate) fn recall(&mut self, i: usize) {
        self.cam = self.book[i].camera;
        self.workspace.points = self.book[i].pair.map(Vec::from).unwrap_or_default();
    }
    fn bookmarks(&mut self, ui: &mut Ui) {
        ui.separator();
        ui.strong("Project bookmarks");
        ui.add(
            TextEdit::singleline(&mut self.workspace.draft)
                .hint_text("Optional name")
                .char_limit(48)
                .desired_width(210.),
        );
        ui.horizontal(|ui| {
            if ui.button("Save view").clicked() {
                self.pin(None);
            }
            let pair: Option<[Vec3; 2]> = self.workspace.points.as_slice().try_into().ok();
            if ui
                .add_enabled(pair.is_some(), Button::new("Save distance"))
                .clicked()
            {
                self.pin(pair);
            }
        });
        ui.small("Fixed world points. Ctrl+S saves the project.");
        let mut open = None;
        let mut remove = None;
        ScrollArea::vertical()
            .id_salt("bookmarks")
            .max_height(135.)
            .show(ui, |ui| {
                for (i, b) in self.book.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui
                            .small_button("×")
                            .on_hover_text("Remove bookmark")
                            .clicked()
                        {
                            remove = Some(i);
                        }
                        let label = if let Some([a, c]) = b.pair {
                            format!("{} · {:.3} mm", b.name, a.distance(c))
                        } else {
                            b.name.clone()
                        };
                        if ui
                            .add(Button::new(&label).truncate())
                            .on_hover_text(&label)
                            .clicked()
                        {
                            open = Some(i);
                        }
                    });
                }
            });
        if let Some(i) = open {
            self.recall(i);
        }
        if let Some(i) = remove {
            self.record();
            self.book.remove(i);
        }
    }
}
