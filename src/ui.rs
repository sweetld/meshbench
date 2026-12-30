use super::*;
use eg::epaint::Vertex;
const AX: [Color32; 3] = [
    Color32::from_rgb(206, 66, 50),
    Color32::from_rgb(51, 149, 93),
    BLUE,
];
fn icon(p: &Painter, c: Pos2, k: usize, col: Color32) {
    let line = |v: &[(i8, i8)]| {
        p.add(Shape::line(
            v.iter()
                .map(|&(x, y)| c + vec2(x as f32, y as f32))
                .collect(),
            Stroke::new(1.65, col),
        ));
    };
    match k {
        0 | 7 => {
            let s = if k == 0 { 1 } else { -1 };
            line(&[(0, -12 * s), (0, 5 * s)]);
            line(&[(-6, -s), (0, 5 * s), (6, -s)]);
            line(&[(-11, 4), (-11, 11), (11, 11), (11, 4)])
        }
        1 => {
            line(&[
                (0, -12),
                (11, -6),
                (11, 6),
                (0, 12),
                (-11, 6),
                (-11, -6),
                (0, -12),
            ]);
            line(&[(-11, -6), (0, 0), (11, -6)]);
            line(&[(0, 0), (0, 12)])
        }
        2 => line(&[
            (-8, -11),
            (10, 2),
            (3, 3),
            (7, 10),
            (3, 12),
            (-2, 5),
            (-7, 10),
            (-8, -11),
        ]),
        3 => line(&[
            (-5, 2),
            (8, -12),
            (11, -9),
            (-1, 6),
            (-5, 2),
            (-9, 4),
            (-12, 11),
            (-5, 10),
            (-1, 6),
        ]),
        4 => {
            line(&[
                (-10, 5),
                (6, -11),
                (11, -6),
                (-5, 10),
                (-11, 11),
                (-10, 5),
                (-5, 10),
            ]);
            line(&[(2, -7), (7, -2)])
        }
        5 => {
            line(&[(-12, 9), (0, -11), (12, 9), (-12, 9)]);
            line(&[(0, -4), (0, 2)]);
            p.circle_filled(c + vec2(0., 5.), 1.25, col);
        }
        6 => {
            p.circle_stroke(c, 10., (1.6, col));
            for i in -4..5 {
                let y = i as f32 * 2.;
                p.line_segment(
                    [c + vec2(0., y), c + vec2((95. - y * y).sqrt(), y)],
                    (1.4, col),
                );
            }
        }
        _ => line(&[
            (-7, -4),
            (-7, -11),
            (7, -11),
            (7, -4),
            (-11, -4),
            (-11, 6),
            (-7, 6),
            (-7, 1),
            (7, 1),
            (7, 11),
            (-7, 11),
            (-7, 6),
            (11, 6),
            (11, -4),
            (7, -4),
        ]),
    }
}
fn gradient(p: &Painter, r: Rect) {
    let mut m = eg::Mesh::default();
    for (pos, color) in [
        (r.left_top(), [159, 175, 190]),
        (r.right_top(), [159, 175, 190]),
        (r.right_bottom(), [244, 246, 248]),
        (r.left_bottom(), [244, 246, 248]),
    ] {
        m.vertices.push(Vertex {
            pos,
            uv: epaint::WHITE_UV,
            color: Color32::from_rgb(color[0], color[1], color[2]),
        })
    }
    m.indices = vec![0, 1, 2, 0, 2, 3];
    p.add(Shape::mesh(m));
}
fn section(ui: &mut Ui, s: &str) {
    ui.add_space(5.);
    ui.label(RichText::new(s).strong().color(BLUE));
    ui.separator();
}
fn button(ui: &mut Ui, s: &str) -> bool {
    ui.add_sized([ui.available_width(), 28.], Button::new(s))
        .clicked()
}
fn number(ui: &mut Ui, s: &str, v: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
    ui.horizontal(|ui| {
        ui.add_sized([103., 21.], Label::new(s));
        ui.add_sized(
            [82., 22.],
            DragValue::new(v).speed(0.1).range(range).max_decimals(3),
        )
        .changed()
    })
    .inner
}
impl Editor {
    pub fn ui(&mut self, ctx: &Context) {
        if ctx.cumulative_pass_nr() == 0 {
            let mut st = Style::default();
            st.visuals = Visuals::light();
            st.visuals.override_text_color = Some(INK);
            st.visuals.widgets.inactive.weak_bg_fill = Color32::WHITE;
            st.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(206, 231, 246);
            st.visuals.selection.bg_fill = Color32::from_rgb(173, 216, 240);
            st.spacing.item_spacing = vec2(6., 5.);
            st.spacing.button_padding = vec2(9., 5.);
            ctx.set_style(st)
        }
        self.poll(ctx);
        if let Some(r) = &mut self.recovery {
            if !self.stroke {
                if let Err(e) = r.tick(&self.parts, &self.book, ctx) {
                    self.message = format!("Autosave failed. {e}")
                }
            }
        }
        if self.stroke && !ctx.input(|i| i.pointer.primary_down()) {
            if let Some(entry) = self.history.last_mut() {
                entry.compact(&self.parts, self.index)
            }
            self.stroke = false;
        }

        if ctx.input(|i| i.viewport().close_requested()) && self.edited && !self.allow_close {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.closing = true
        }
        let free = !self.recovery.as_ref().is_some_and(|r| r.offer.is_some())
            && self.job.is_none()
            && self.dialog.is_none()
            && !self.closing
            && !self.help;
        let locked = self.studio.stage.is_some() || self.preview.is_some();
        if free && locked && !ctx.wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.discard()
            }
            if ctx.input(|i| i.key_pressed(Key::Enter)) {
                self.apply()
            }
        }
        if free && !locked && !ctx.wants_keyboard_input() {
            for f in ctx.input(|i| i.raw.dropped_files.clone()) {
                if let Some(p) = f.path {
                    if let Err(e) = self.file("Import", p) {
                        self.message = e
                    }
                }
            }
            ctx.input(|i| {
                if i.modifiers.command {
                    if i.key_pressed(Key::A) && !self.parts.is_empty() {
                        self.choose("");
                        self.choose("Select");
                        self.selected = (0..self.parts[self.index].mesh.f.len()).collect();
                        self.buffers = None;
                    }
                    if i.key_pressed(Key::I) && self.tool == "Select" && !self.parts.is_empty() {
                        self.selected = (0..self.parts[self.index].mesh.f.len())
                            .filter(|n| !self.selected.contains(n))
                            .collect();
                        self.buffers = None
                    }
                    if i.key_pressed(Key::Z) {
                        self.undo(i.modifiers.shift)
                    }
                    if i.key_pressed(Key::Y) {
                        self.undo(true)
                    }
                    if i.key_pressed(Key::D) {
                        self.duplicate()
                    }
                    if i.key_pressed(Key::S) {
                        self.dialog("Save project")
                    }
                    if i.key_pressed(Key::O) {
                        self.dialog("Import")
                    }
                    if i.key_pressed(Key::E) {
                        self.dialog("Export")
                    }
                } else {
                    if i.key_pressed(Key::S) {
                        self.choose("Select")
                    }
                    if i.key_pressed(Key::T) {
                        self.choose("Edit")
                    }
                    if i.key_pressed(Key::Enter) && self.preview.is_some() {
                        self.apply()
                    }
                    if i.key_pressed(Key::M) {
                        self.choose("Measure");
                    }
                    if i.key_pressed(Key::F2) && !self.parts.is_empty() {
                        self.browser = true;
                        self.workspace.rename = Some(self.parts[self.index].name.clone());
                    }
                    if i.key_pressed(Key::F) && i.modifiers.shift {
                        self.focus_object();
                    } else if i.key_pressed(Key::F) {
                        self.fit()
                    }
                    if i.key_pressed(Key::W) {
                        self.wire = !self.wire
                    }
                    if i.key_pressed(Key::O) {
                        self.cam.ortho = !self.cam.ortho
                    }
                    if i.key_pressed(Key::G) {
                        self.grid = !self.grid
                    }
                    if i.key_pressed(Key::B) {
                        self.browser = !self.browser
                    }
                    if i.key_pressed(Key::Delete) {
                        self.remove(true)
                    }
                    if i.key_pressed(Key::Escape) {
                        self.choose("")
                    }
                    if i.key_pressed(Key::F1) {
                        self.help = true
                    }
                }
            })
        }
        TopBottomPanel::top("main")
            .frame(
                Frame::new()
                    .fill(Color32::WHITE)
                    .inner_margin(Margin::symmetric(12, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if locked {
                        ui.disable()
                    }
                    ui.label(
                        RichText::new(format!("MeshBench {}{}",env!("CARGO_PKG_VERSION"), if self.edited {" *"} else {""}))
                            .size(17.)
                            .strong()
                            .color(INK),
                    );
                    ui.separator();
                    ui.menu_button("File", |ui| {
                        if ui.button("New scene").clicked() {
                            self.record();
                            self.parts.clear();self.book.clear();self.workspace.draft.clear();
                            self.reset();
                            ui.close_menu()
                        }
                        for n in ["Import", "Save project", "Export", "Export visible"] {
                            if ui.button(n).clicked() {
                                self.dialog(n);
                                ui.close_menu()
                            }
                        }
                        if ui.button("Quit").clicked() {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                            ui.close_menu()
                        }
                    });
                    ui.menu_button("Edit", |ui| {
                        for n in ["Undo", "Redo", "Duplicate", "Delete"] {
                            if ui.button(n).clicked() {
                                match n {
                                    "Undo" => self.undo(false),
                                    "Redo" => self.undo(true),
                                    "Duplicate" => self.duplicate(),
                                    _ => self.remove(true),
                                }
                                ui.close_menu()
                            }
                        }
                    });
                    ui.menu_button("View", |ui| {
                        ui.checkbox(&mut self.grid, "Show bed");
                        ui.checkbox(&mut self.wire, "Wireframe");
                        ui.checkbox(&mut self.browser, "Object Browser");
                        ui.checkbox(&mut self.cam.ortho, "Orthographic");
                        ui.separator();if ui.button("Save preferences").on_hover_text("Use current display, printer bed, snapping and brush settings at startup").clicked(){self.message=match self.save_preferences(){Ok(())=>"Preferences saved".into(),Err(e)=>format!("Could not save preferences: {e}")};ui.close_menu();}
                    });
                    if ui.button("Help").clicked() {
                        self.help = true
                    }
                    ui.separator();
                    if ui
                        .add_enabled(
                            !self.history.is_empty(),
                            Button::new("⟲  Undo").frame(false),
                        )
                        .clicked()
                    {
                        self.undo(false)
                    }
                    if ui
                        .add_enabled(!self.future.is_empty(), Button::new("⟳  Redo").frame(false))
                        .clicked()
                    {
                        self.undo(true)
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                Button::new(RichText::new("Save project").color(Color32::WHITE))
                                    .fill(BLUE),
                            )
                            .clicked()
                        {
                            self.dialog("Save project")
                        }
                        if ui.button("Fit view").clicked() {
                            self.fit()
                        }
                        ui.toggle_value(&mut self.wire, "Wireframe");
                        ui.toggle_value(&mut self.grid, "Grid");
                        if ui.selectable_label(self.tool=="Measure","Measure").on_hover_text("Measure two surface points (M)").clicked(){self.choose("Measure");}
                    });
                });
            });
        TopBottomPanel::bottom("info").frame(Frame::new().fill(INK).inner_margin(Margin::symmetric(12,7))).show(ctx,|ui|{
 ui.visuals_mut().override_text_color=Some(Color32::WHITE);
 ui.horizontal(|ui|{let(parts,i)=self.shown();if let Some(obj)=parts.get(i){let m=self.preview.as_ref().unwrap_or(&obj.mesh);let(l,h)=m.bounds();let d=h-l;
 ui.label(format!("{:.2} × {:.2} × {:.2} mm    |    {} vertices    |    {} triangles    |    {} selected",d.x,d.y,d.z,m.p.len(),m.f.len(),self.selected.len()));}
 ui.with_layout(Layout::right_to_left(Align::Center),|ui|{ui.label(&self.studio.adapter).on_hover_text("Graphics adapter • F1 for driver details");});});});
        SidePanel::left("rail")
            .exact_width(76.)
            .resizable(false)
            .frame(Frame::new().fill(INK))
            .show(ctx, |ui| {
                if locked {
                    ui.disable()
                }
                ui.spacing_mut().item_spacing.y = 0.;
                let h = (ui.available_height() / 9.).min(73.);
                for (k, &tool) in TOOLS.iter().enumerate() {
                    let (r, response) = ui.allocate_exact_size(vec2(76., h), Sense::click());
                    let p = ui.painter();
                    let active = self.tool == tool;
                    if active || response.hovered() {
                        p.rect_filled(
                            r,
                            0,
                            if active {
                                BLUE
                            } else {
                                Color32::from_rgb(65, 84, 99)
                            },
                        );
                    }
                    let col = Color32::from_rgb(239, 245, 251);
                    icon(p, r.center() - vec2(0., 9.), k, col);
                    p.text(
                        r.center() + vec2(0., 15.),
                        Align2::CENTER_CENTER,
                        tool,
                        FontId::proportional(13.),
                        col,
                    );
                    if response.on_hover_text(studio::hint(tool)).clicked() {
                        self.choose(tool)
                    }
                }
            });
        if !self.tool.is_empty() {
            let floating = self.studio.floating;
            let panel = |ui: &mut Ui| {
                // An Area inherits its previous size. Let longer tools grow again
                // after displaying a short tab or a compact result preview.
                let limit = (ctx.screen_rect().height() - 182.).max(100.);
                if floating {
                    ui.set_max_height(limit + 50.);
                }
                ui.set_width(240.);
                ui.horizontal(|ui| {
                    ui.heading(self.tool);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add_enabled(!locked, Button::new("Done")).clicked() {
                            self.choose("")
                        }
                        if ui
                            .small_button(if self.studio.floating {
                                "Dock"
                            } else {
                                "Float"
                            })
                            .clicked()
                        {
                            self.studio.floating = !self.studio.floating
                        }
                    });
                });
                ui.separator();
                ScrollArea::vertical()
                    .id_salt((self.tool, self.studio.tab, self.studio.stage.is_some()))
                    .max_height(limit)
                    .show(ui, |ui| self.properties(ui));
            };
            if floating {
                Area::new("tool window".into())
                    .default_pos(pos2(92., 58.))
                    .movable(true)
                    .show(ctx, |ui| {
                        Frame::window(ui.style())
                            .fill(PAPER)
                            .inner_margin(13)
                            .show(ui, panel);
                    });
            } else {
                SidePanel::left("properties")
                    .exact_width(266.)
                    .resizable(false)
                    .frame(Frame::new().fill(PAPER).inner_margin(13))
                    .show(ctx, panel);
            }
        }
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            let r = ui.max_rect();
            let resp = ui.allocate_rect(r, Sense::click_and_drag());
            let p = ui.painter_at(r);
            if free && !locked && !self.parts.is_empty() {
                if resp.clicked() && !ctx.input(|i| i.modifiers.ctrl) {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        self.viewport_click(r, pos, resp.double_clicked());
                    }
                }
                resp.context_menu(|ui| {
                    ui.strong(&self.parts[self.index].name);
                    for (i, label) in [
                        "Transform",
                        "Plane cut",
                        "Boolean",
                        "Reduce",
                        "Hollow",
                        "Repair",
                    ]
                    .iter()
                    .enumerate()
                    {
                        if ui.button(*label).clicked() {
                            self.edit_tab(i);
                            ui.close_menu()
                        }
                    }
                    ui.separator();
                    if ui.button("Duplicate").clicked() {
                        self.duplicate();
                        ui.close_menu()
                    }
                    if ui.button("Measure").clicked() {
                        self.choose("Measure");
                        ui.close_menu();
                    }
                    if ui.button("Focus object").clicked() {
                        self.focus_object();
                        ui.close_menu();
                    }
                    if ui.button("Fit scene").clicked() {
                        self.fit();
                        ui.close_menu()
                    }
                });
            }
            if free && !locked {
                self.area_input(
                    ctx,
                    r,
                    resp.hovered() || resp.dragged_by(PointerButton::Primary),
                );
            } else {
                self.area.cancel();
            }
            if resp.hovered() || resp.dragged() {
                if free {
                    self.interact(ctx, r)
                }
            }
            if !ctx.input(|i| i.pointer.primary_down()) {
                self.stroke = false;
                self.gizmo = None;
                self.patch = None;
                self.last = None
            }
            gradient(&p, r);
            if self.grid {
                let bed = self.s.bed;
                let ticks = (bed.x.max(bed.y) / 20.).ceil() as i32;
                for i in -ticks..=ticks {
                    for dim in [true, false] {
                        let (limit, span) = if dim {
                            (bed.x / 2., bed.y / 2.)
                        } else {
                            (bed.y / 2., bed.x / 2.)
                        };
                        if i.abs() > (limit / 10.).ceil() as i32 {
                            continue;
                        }
                        let pos = (i as f32 * 10.).clamp(-limit, limit);
                        let xy = |v: f32| {
                            if dim {
                                glam::vec3(pos, v, 0.)
                            } else {
                                glam::vec3(v, pos, 0.)
                            }
                        };
                        let (a, b) = (xy(-span), xy(span));
                        let mat = self.cam.matrix(r);
                        if mat.project_point3(a).z > 0.
                            && mat.project_point3(b).z > 0.
                            && (mat * a.extend(1.)).w > 0.
                            && (mat * b.extend(1.)).w > 0.
                        {
                            p.line_segment(
                                [self.cam.screen(r, a), self.cam.screen(r, b)],
                                (
                                    if i % 5 == 0 { 1.1 } else { 0.65 },
                                    Color32::from_black_alpha(if i == 0 { 72 } else { 46 }),
                                ),
                            );
                        }
                    }
                }
            }
            if self.buffers.is_none() {
                let (parts, active) = self.shown();
                let mut scene = parts.clone();
                if let Some(m) = &self.preview {
                    scene[self.index].mesh = Arc::new(m.clone())
                }
                let empty = HashSet::new();
                self.buffers = Some(Arc::new(self.gpu.upload(
                    &scene,
                    active,
                    if self.studio.stage.is_some() {
                        &empty
                    } else {
                        &self.selected
                    },
                    self.colour,
                    (self.tool == "Analysis" && self.overhang).then_some(self.s.angle),
                    &self.thickness,
                    self.s.wall,
                )))
            }
            p.add(egui_wgpu::Callback::new_paint_callback(
                r,
                Draw {
                    gpu: self.gpu.clone(),
                    buffers: self.buffers.clone().unwrap(),
                    cam: self.cam,
                    rect: r,
                    wire: self.wire,
                    clip: self.clip_plane(),
                    shadow: self.grid && self.studio.shadows,
                    gloss: self.studio.gloss,
                },
            ));
            self.draw_issues(r, &p);
            self.overlay(ctx, r, &p);
            self.area.draw(self.studio.selection_mode, &p);
        });
        self.modals(ctx);
    }
    fn overlay(&mut self, ctx: &Context, r: Rect, p: &Painter) {
        let origin = r.left_bottom() + vec2(55., -51.);
        for (i, v) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().enumerate() {
            let d = (self.cam.screen(r, self.cam.at + v * self.cam.span * 0.02) - r.center())
                .normalized();
            p.arrow(origin, d * 26., (2., AX[i]));
            p.text(
                origin + d * 36.,
                Align2::CENTER_CENTER,
                ["X", "Y", "Z"][i],
                FontId::proportional(13.),
                AX[i],
            );
        }
        if self.tool == "Edit" && !self.parts.is_empty() {
            self.show_handles(r, p);
        }
        if self.tool == "Measure" {
            self.draw_measure(r, p);
        }
        self.cube(ctx, r);
        if self.studio.stage.is_none()
            && (self.tool == "Sculpt" || (self.tool == "Select" && self.studio.selection_mode == 0))
        {
            if let Some(pt) = self.hover_hit {
                let c = self.cam.screen(r, pt);
                let radius = self.s.radius * r.height() / self.cam.span;
                if self.tool == "Sculpt" {
                    if self.brush_options.hardness > 0. {
                        p.circle_stroke(c, radius * self.brush_options.hardness, (1., BLUE));
                    }
                    if self.brush_options.mirror != 0 {
                        let axis = self.brush_options.mirror - 1;
                        let mut reflected = pt;
                        let center = if self.stroke {
                            self.stroke_center
                        } else {
                            self.parts[self.index].mesh.center()
                        };
                        reflected[axis] = 2. * center[axis] - pt[axis];
                        p.circle_stroke(
                            self.cam.screen(r, reflected),
                            radius,
                            (1.5, Color32::from_rgb(215, 100, 30)),
                        );
                    }
                }
                p.circle_stroke(c, radius, (1.6, BLUE));
                p.circle_stroke(c, radius + 1.8, (1., Color32::WHITE));
            }
        }
        if self.parts.is_empty() {
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                "Drop a mesh here or choose Meshmix to add a shape",
                FontId::proportional(21.),
                INK,
            );
        }
        Area::new("camera".into())
            .fixed_pos(r.right_top() + vec2(-284., 14.))
            .movable(false)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(PAPER)
                    .inner_margin(4)
                    .corner_radius(4)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (n, y, t) in [
                                ("Front", 0., 0.),
                                ("Right", 1.5708, 0.),
                                ("Top", 0., 1.5706),
                                ("Iso", 0.65, 0.54),
                            ] {
                                if ui.button(n).clicked() {
                                    self.cam.yaw = y;
                                    self.cam.tilt = t
                                }
                            }
                            ui.toggle_value(&mut self.cam.ortho, "Ortho");
                        });
                    });
            });
        if self.browser && self.studio.stage.is_none() && self.preview.is_none() {
            Area::new("objects".into())
                .movable(false)
                .pivot(Align2::RIGHT_BOTTOM)
                .fixed_pos(r.right_bottom() - vec2(16., 16.))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(PAPER)
                        .stroke((1., Color32::from_gray(153)))
                        .corner_radius(4)
                        .show(ui, |ui| {
                            ui.set_width(232.);
                            Frame::new().fill(INK).inner_margin(8).show(ui, |ui| {
                                ui.set_width(216.);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Object Browser")
                                            .strong()
                                            .color(Color32::WHITE),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.small_button("×").clicked() {
                                            self.browser = false
                                        }
                                    });
                                });
                            });
                            Frame::new().inner_margin(7).show(ui, |ui| {
                                ScrollArea::vertical()
                                    .max_height(160.)
                                    .min_scrolled_height(64.)
                                    .show(ui, |ui| {
                                        ui.set_min_height(54.);
                                        for i in 0..self.parts.len() {
                                            ui.horizontal(|ui| {
                                                if ui
                                                    .checkbox(&mut self.parts[i].visible, "")
                                                    .on_hover_text("Visible")
                                                    .changed()
                                                {
                                                    self.buffers = None;
                                                    self.mark_changed()
                                                }
                                                if ui
                                                    .add_sized(
                                                        [182., 25.],
                                                        SelectableLabel::new(
                                                            i == self.index,
                                                            &self.parts[i].name,
                                                        ),
                                                    )
                                                    .clicked()
                                                {
                                                    self.index = i;
                                                    self.reset()
                                                }
                                            });
                                        }
                                    });
                                ui.separator();
                                ui.horizontal(|ui| {
                                    if ui.button("Duplicate").clicked() {
                                        self.duplicate()
                                    }
                                    if ui.button("Delete").clicked() {
                                        self.remove(false)
                                    }
                                    if ui.button("Focus").clicked() {
                                        self.focus_object()
                                    }
                                });
                                self.object_actions(ui);
                            });
                        });
                });
        }
        if !self.message.is_empty() {
            Area::new("notice".into())
                .fixed_pos(r.center_top() + vec2(-130., 12.))
                .movable(false)
                .show(ctx, |ui| {
                    Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_max_width(360.);
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("×").clicked() {
                                self.message.clear()
                            }
                            ui.label(&self.message);
                        });
                    });
                });
        }
    }
    pub fn handles(&self, r: Rect) -> [(Pos2, Pos2); 3] {
        let c = self.parts[self.index].mesh.center() + self.s.shift;
        let a = self.cam.screen(r, c);
        [Vec3::X, Vec3::Y, Vec3::Z].map(|v| {
            let d = self.cam.screen(r, c + v * self.cam.span * 0.03) - a;
            (a, a + d.normalized() * 84.)
        })
    }
    fn interact(&mut self, ctx: &Context, r: Rect) {
        let Some(pos) = ctx.pointer_hover_pos() else {
            return;
        };
        let (delta, zoom, right, middle, left, press, shift, ctrl) = ctx.input(|i| {
            (
                i.pointer.delta(),
                i.smooth_scroll_delta.y,
                i.pointer.secondary_down(),
                i.pointer.middle_down(),
                i.pointer.primary_down(),
                i.pointer.primary_pressed(),
                i.modifiers.shift,
                i.modifiers.ctrl,
            )
        });
        self.cam.span = (self.cam.span * (-zoom * 0.003).exp()).clamp(0.01, 1e6);
        if press && self.tool == "Edit" && !self.parts.is_empty() {
            self.studio.remainder = 0.;
            self.gizmo = self.handle_hit(r, pos);
        }
        if middle || left && ctrl {
            let x = self.cam.dir().cross(Vec3::Z).normalize();
            self.cam.at +=
                (x * delta.x - x.cross(self.cam.dir()) * delta.y) * self.cam.span / r.height();
            return;
        }
        if let Some(i) = self.gizmo {
            if left && delta != Vec2::ZERO {
                if !press {
                    self.drag_handle(r, pos, delta, i)
                }
            }
            return;
        }
        let brush = self.studio.stage.is_none() && (self.tool == "Sculpt" || self.tool == "Select");
        if right || left && !brush && !press && self.tool != "Measure" {
            self.cam.yaw -= delta.x * 0.008;
            self.cam.tilt = (self.cam.tilt + delta.y * 0.008).clamp(-1.5706, 1.5706);
            return;
        }
        if !brush || self.parts.is_empty() || !self.parts[self.index].visible {
            return;
        }
        if self.tool == "Select" && self.studio.selection_mode >= 3 {
            self.hover_hit = None;
            return;
        }
        if left && !press && self.last.is_some_and(|last| pos.distance(last) < 2.) {
            return;
        }
        let dragging = self.tool == "Sculpt" && matches!(self.s.brush, "Grab" | "Move");
        if dragging && left && !press {
            self.drag_patch(r, pos, shift);
            return;
        }
        let (o, d) = self.cam.ray(r, pos);
        let m = &self.parts[self.index].mesh;
        let tree = self.tree.get_or_insert_with(|| Bvh::build(m));
        let Some((t, i)) = tree.hit(m, o, d) else {
            self.hover_hit = None;
            return;
        };
        let pt = o + d * t;
        self.hover_hit = Some(pt);
        if !left {
            return;
        }
        self.last = Some(pos);
        if dragging {
            self.patch = Some(drag::Drag::new(pos, pt, m.normal(i).normalize_or_zero()));
            return;
        }
        if self.tool == "Select" {
            if self.studio.selection_mode != 0 {
                if press {
                    let region = m.region(i, self.studio.selection_mode == 1);
                    if shift {
                        self.selected.retain(|k| !region.contains(k));
                    } else {
                        self.selected.extend(region);
                    }
                    self.buffers = None;
                }
                return;
            }
            let mut candidates = Vec::new();
            tree.near(pt, self.s.radius, &mut candidates);
            candidates.push(i);
            for j in candidates {
                let [a, b, c] = m.tri(j);
                if j == i || ((a + b + c) / 3.).distance(pt) < self.s.radius {
                    if shift {
                        self.selected.remove(&j);
                    } else {
                        self.selected.insert(j);
                    }
                }
            }
            self.buffers = None
        } else {
            let n = m.normal(i).normalize_or_zero();
            let count = m.f.len();
            if !self.stroke {
                self.stroke_center = m.center();
            }
            let adaptive = self.s.adaptive && self.parts[self.index].groups.is_empty();
            let started = std::time::Instant::now();
            // Keep first sample provisional. Empty dabs must not clear redo or mark a project dirty.
            let mut provisional = (!self.stroke).then(|| self.parts[self.index].mesh.clone());
            let mesh = provisional
                .as_mut()
                .unwrap_or(&mut self.parts[self.index].mesh);
            let (computed, moved) = Arc::make_mut(mesh).sculpt_indexed(
                tree,
                pt,
                n,
                self.s.radius,
                self.s.strength * if shift { -1. } else { 1. },
                self.s.brush,
                adaptive,
                &self.brush_options,
                self.stroke_center,
            );
            let engine = if computed {
                "GPU"
            } else if self.brush_options.compute.is_some() {
                "CPU fallback"
            } else {
                "CPU"
            };
            self.last_engine = format!(
                "{engine} · {:.3} ms/sample\n{moved} vertices moved",
                started.elapsed().as_secs_f64() * 1000.
            );
            if moved == 0 && !self.stroke {
                let nearest = self.parts[self.index]
                    .mesh
                    .p
                    .iter()
                    .map(|p| p.distance(pt))
                    .fold(f32::INFINITY, f32::min);
                self.missed = Some(nearest);
                return;
            }
            self.missed = None;
            if let Some(result) = provisional {
                self.record();
                self.parts[self.index].mesh = result;
                self.stroke = true;
            }
            let mut tree = self.tree.take();
            self.invalidate();
            let m = &self.parts[self.index].mesh;
            if count == m.f.len() {
                if let Some(t) = &mut tree {
                    t.refit(m)
                }
                self.tree = tree
            }
            self.hover_hit = Some(pt)
        }
    }
    fn properties(&mut self, ui: &mut Ui) {
        ui.set_width(200.);
        macro_rules! ops{($($label:literal),*)=>{$(if button(ui,$label){self.start($label)})*}}
        if self.tool == "Meshmix" {
            section(ui, "Add primitive");
            number(ui, "Size (mm)", &mut self.s.size, 0.1..=10000.);
            for n in ["Cube", "Sphere", "Cylinder", "Cone", "Twist vase"] {
                if button(ui, n) {
                    self.add(Part::new(n, Mesh::primitive(n, self.s.size)))
                }
            }
            return;
        }
        if self.parts.is_empty() {
            ui.label("Import or add a mesh first.");
            return;
        }
        if self.studio.stage.is_some() {
            self.operation_panel(ui);
            return;
        }
        match self.tool {
            "Measure" => self.measure_panel(ui),
            "Select" | "Sculpt" => {
                if self.tool == "Select" {
                    ui.horizontal_wrapped(|ui| {
                        for (i, label) in ["Brush", "Flat face", "Shell", "Rectangle", "Lasso"]
                            .iter()
                            .enumerate()
                        {
                            ui.selectable_value(&mut self.studio.selection_mode, i, *label);
                        }
                    });
                }
                if self.tool == "Sculpt" {
                    section(ui, "Brush");
                    ui.horizontal_wrapped(|ui| {
                        for b in [
                            "Inflate", "Draw", "Smooth", "Flatten", "Pinch", "Crease", "Grab",
                            "Move", "Scrape", "Polish",
                        ] {
                            ui.selectable_value(&mut self.s.brush, b, b);
                        }
                    });
                }
                if self.tool == "Sculpt" || self.studio.selection_mode == 0 {
                    section(ui, "Brush radius");
                    ui.add(
                        Slider::new(&mut self.s.radius, 0.05..=10000.)
                            .logarithmic(true)
                            .text("mm"),
                    );
                }
                if self.tool == "Select" {
                    if self.studio.selection_mode >= 3 {
                        ui.checkbox(&mut self.area.through, "Select through");
                        ui.small("Drag around triangle centres. Shift-drag subtracts.");
                    }
                    ui.label(format!("{} faces selected", self.selected.len()));
                    ui.horizontal(|ui| {
                        if ui.button("Grow").clicked() {
                            self.selection_ring(true);
                        }
                        if ui.button("Shrink").clicked() {
                            self.selection_ring(false);
                        }
                    });
                    let n = self.parts[self.index].mesh.f.len();
                    if button(ui, "Select all") {
                        self.selected = (0..n).collect();
                        self.buffers = None
                    }
                    if button(ui, "Invert selection") {
                        self.selected = (0..n).filter(|j| !self.selected.contains(j)).collect();
                        self.buffers = None
                    }
                    if button(ui, "Clear") {
                        self.selected.clear();
                        self.buffers = None
                    }
                    section(ui, "Face groups");
                    ui.add(
                        TextEdit::singleline(&mut self.studio.group_name)
                            .hint_text("Group name")
                            .char_limit(48)
                            .desired_width(180.),
                    );
                    let key = self.studio.group_name.trim().to_owned();
                    let exists = self.parts[self.index].groups.contains_key(&key);
                    if ui
                        .add_enabled(
                            !key.is_empty() && !self.selected.is_empty(),
                            Button::new(if exists {
                                "Replace group"
                            } else {
                                "Save selection"
                            }),
                        )
                        .clicked()
                    {
                        self.record();
                        let mut ids: Vec<_> = self.selected.iter().copied().collect();
                        ids.sort_unstable();
                        self.parts[self.index].groups.insert(key, Arc::new(ids));
                        self.studio.group_name.clear();
                    }
                    let names: Vec<_> = self.parts[self.index].groups.keys().cloned().collect();
                    if !names.is_empty() {
                        ui.small("Click to recall. Enter a new name above, then choose Rename.");
                    }
                    for name in names {
                        ui.push_id(&name, |ui| {
                            let ids = self.parts[self.index].groups[&name].clone();
                            ui.horizontal(|ui| {
                                if ui
                                    .add_sized(
                                        [144., 23.],
                                        Button::new(format!("{} ({})", name, ids.len())).truncate(),
                                    )
                                    .on_hover_text(&name)
                                    .clicked()
                                {
                                    self.selected = ids.iter().copied().collect();
                                    self.buffers = None;
                                }
                                if ui
                                    .small_button("×")
                                    .on_hover_text("Delete group only")
                                    .clicked()
                                {
                                    self.record();
                                    self.parts[self.index].groups.remove(&name);
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui
                                    .small_button("Add")
                                    .on_hover_text("Add group to selection")
                                    .clicked()
                                {
                                    self.selected.extend(ids.iter().copied());
                                    self.buffers = None;
                                }
                                if ui
                                    .small_button("Subtract")
                                    .on_hover_text("Subtract group from selection")
                                    .clicked()
                                {
                                    for i in ids.iter() {
                                        self.selected.remove(i);
                                    }
                                    self.buffers = None;
                                }
                                let target = self.studio.group_name.trim().to_owned();
                                if ui
                                    .add_enabled(
                                        !target.is_empty()
                                            && !self.parts[self.index].groups.contains_key(&target),
                                        Button::new("Rename").small(),
                                    )
                                    .clicked()
                                {
                                    self.record();
                                    let groups = &mut self.parts[self.index].groups;
                                    groups.remove(&name);
                                    groups.insert(target, ids);
                                    self.studio.group_name.clear();
                                }
                            });
                        });
                    }
                    section(ui, "Bridge");
                    ui.label("Use two open rims or select two patches on this object. Edge counts must match.");
                    if button(ui, "Preview bridge") {
                        self.start("Bridge");
                    }
                    if ui
                        .add_enabled(
                            !self.selected.is_empty() && self.selected.len() < n,
                            Button::new("Separate faces"),
                        )
                        .on_hover_text(
                            "Move selected faces to a new object. Cut edges remain open.",
                        )
                        .clicked()
                    {
                        self.start("Separate faces");
                    }
                    section(ui, "Extrude outwards");
                    ui.horizontal_wrapped(|ui| {
                        for (i, label) in ["Normal", "X", "Y", "Z"].iter().enumerate() {
                            ui.selectable_value(&mut self.studio.extrude_axis, i, *label);
                        }
                    });
                    ui.add(Slider::new(&mut self.studio.segments, 1..=32).text("Wall segments"));
                    ui.add(
                        DragValue::new(&mut self.studio.distance)
                            .range(0.01..=10000.)
                            .speed(0.1)
                            .suffix(" mm"),
                    );
                    if ui
                        .add_enabled(!self.selected.is_empty(), Button::new("Preview extrusion"))
                        .clicked()
                    {
                        self.start("Extrude");
                    }
                    ui.label("Use a patch on a closed solid. Check for overlaps before applying.");
                    ui.separator();
                    if button(ui, "Extract copy") && !self.selected.is_empty() {
                        self.studio.sample = false;
                        self.add(Part::new(
                            "Extract",
                            self.parts[self.index].mesh.subset(&self.selected, true),
                        ))
                    }
                    if button(ui, "Delete selected") && !self.selected.is_empty() {
                        self.remove(true)
                    }
                } else {
                    let mut use_gpu = self.brush_options.compute.is_some();
                    if ui.add_enabled(self.compute.is_some() && !matches!(self.s.brush,"Grab"|"Move"|"Scrape"|"Polish"),Checkbox::new(&mut use_gpu,"GPU brush (experimental)")).on_hover_text("Only deformation runs on the GPU. Data transfer may be slower than CPU sculpting.").changed(){
                        self.brush_options.compute=if use_gpu{self.compute.clone()}else{None};
                        self.last_engine.clear();
                    }
                    if !self.last_engine.is_empty() {
                        ui.label(&self.last_engine);
                    }
                    if let Some(nearest) = self.missed {
                        if nearest >= self.s.radius {
                            ui.colored_label(
                                Color32::DARK_RED,
                                format!("No vertex in reach. Nearest: {nearest:.1} mm."),
                            );
                            if !self.s.adaptive
                                && self.parts[self.index].groups.is_empty()
                                && ui.button("Enable subdivision").clicked()
                            {
                                self.s.adaptive = true;
                                self.missed = None;
                                self.last_engine.clear();
                            }
                            let suggested = (nearest * 1.5).min(10000.);
                            if suggested > nearest
                                && ui.button(format!("Use {suggested:.1} mm radius")).clicked()
                            {
                                self.s.radius = suggested;
                                self.missed = None;
                                self.last_engine.clear();
                            }
                        } else {
                            ui.label("No movement. Try Draw or check front-facing filtering.");
                        }
                    }
                    ui.label("Strength");
                    ui.add(Slider::new(&mut self.s.strength, 0.01..=1.));
                    ui.label("Hardness");
                    ui.add(Slider::new(&mut self.brush_options.hardness, 0.0..=0.95))
                        .on_hover_text("A harder brush has a larger full-strength centre.");
                    ui.checkbox(&mut self.brush_options.front_only, "Front-facing only")
                        .on_hover_text(
                            "Skip vertices whose normals point away from the hit surface.",
                        );
                    section(ui, "Mirror across object centre");
                    ui.horizontal(|ui| {
                        for (i, label) in ["Off", "X", "Y", "Z"].iter().enumerate() {
                            ui.selectable_value(&mut self.brush_options.mirror, i, *label);
                        }
                    });
                    let grouped = !self.parts[self.index].groups.is_empty();
                    if grouped {
                        ui.label("Subdivision paused to preserve face groups.");
                    } else {
                        ui.checkbox(&mut self.s.adaptive, "Adaptive subdivision");
                    }
                    if self.s.adaptive && !grouped {
                        ui.horizontal_wrapped(|ui| {
                            for (i, label) in ["Coarse", "Fine", "Extra fine"].iter().enumerate() {
                                ui.selectable_value(&mut self.brush_options.detail, i, *label);
                            }
                        });
                        let target = self.s.radius * [0.32, 0.18, 0.09][self.brush_options.detail];
                        ui.label(format!("Target edge  {target:.3} mm"));
                        ui.label("Splits long edges locally. Limit 1.5M triangles.");
                    }
                    ui.label(match self.s.brush {
                        "Grab" => "Drag a patch across the screen.",
                        "Move" => "Drag up to pull out or down to push in.",
                        "Scrape" => "Shave high points above their neighbours.",
                        "Polish" => "Soften ridges and dimples along local normals.",
                        "Pinch" => "Pull material towards the stroke.",
                        "Crease" => "Carve a narrow groove.",
                        "Flatten" => "Level the surface at the contact point.",
                        "Inflate" => "Expand along surface normals.",
                        "Smooth" => "Relax uneven areas.",
                        _ => "Raise the surface along the stroke normal.",
                    });
                }
                ui.separator();
                ui.label(
                    if self.tool == "Select" && self.studio.selection_mode >= 3 {
                        "Right drag rotates the view."
                    } else if self.tool == "Select" && self.studio.selection_mode != 0 {
                        "Click to add. Shift-click to remove a region."
                    } else {
                        "Drag to paint. Hold Shift to reverse. Right drag rotates the view."
                    },
                );
            }
            "Edit" => self.operation_panel(ui),
            "Analysis" => {
                let m = &self.parts[self.index].mesh;
                section(ui, "Inspector");
                self.stats.panel(ui, m);
                ops!("Repair");
                section(ui, "Overhangs");
                if ui
                    .checkbox(&mut self.overhang, "Highlight in red")
                    .changed()
                {
                    self.thickness.clear();
                    self.buffers = None
                }
                if ui
                    .add(Slider::new(&mut self.s.angle, 0.0..=90.).text("°"))
                    .changed()
                {
                    self.buffers = None
                }
                section(ui, "Wall thickness");
                if number(ui, "Limit (mm)", &mut self.s.wall, 0.01..=1e3) {
                    self.buffers = None
                }
                ops!("Thickness");
                if !self.thickness.is_empty() {
                    ui.label(format!(
                        "{} faces below limit",
                        self.thickness.iter().filter(|&&t| t < self.s.wall).count()
                    ));
                }
                ui.label("One inward ray per face. Red is thin, yellow is at the limit, teal is at least twice the limit. Grey means no hit.");
            }
            "Shaders" => {
                section(ui, "Lighting");
                ui.add(Slider::new(&mut self.studio.gloss, 0.0..=1.0).text("Gloss"));
                ui.checkbox(&mut self.studio.shadows, "Ground shadows")
                    .on_hover_text("Projected shadows appear above the grid");
                section(ui, "Surface colour");
                for (name, c) in [
                    ("Ivory", [0.94, 0.87, 0.74]),
                    ("Porcelain", [0.93, 0.96, 1.]),
                    ("Clay", [0.91, 0.54, 0.34]),
                    ("Graphite", [0.33, 0.39, 0.46]),
                    ("Glacier", [0.38, 0.76, 0.90]),
                    ("Sage", [0.58, 0.78, 0.65]),
                ] {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(22., 22.), Sense::hover());
                        ui.painter().circle_filled(
                            r.center(),
                            10.,
                            Color32::from_rgb(
                                (c[0] * 255.) as u8,
                                (c[1] * 255.) as u8,
                                (c[2] * 255.) as u8,
                            ),
                        );
                        if ui.selectable_label(self.colour == c, name).clicked() {
                            self.colour = c;
                            self.buffers = None
                        }
                    });
                }
                ui.checkbox(&mut self.wire, "Wireframe");
            }
            "Print" => {
                ui.set_width(232.);
                ui.horizontal_wrapped(|ui| {
                    for (i, n) in ["Bed", "Supports", "Layers", "Material"].iter().enumerate() {
                        ui.selectable_value(&mut self.print_view.tab, i, *n);
                    }
                });
                ui.separator();
                match self.print_view.tab {
                    0 => {
                        section(ui, "Printer presets · mm");
                        ui.horizontal_wrapped(|ui| {
                            for (name, x, z) in [
                                ("Mini", 180., 180.),
                                ("Standard", 220., 250.),
                                ("Large", 300., 400.),
                            ] {
                                if ui.button(name).clicked() {
                                    self.s.bed = Vec3::new(x, x, z);
                                }
                            }
                        });
                        number(ui, "Width", &mut self.s.bed.x, 10.0..=2000.);
                        number(ui, "Depth", &mut self.s.bed.y, 10.0..=2000.);
                        number(ui, "Height", &mut self.s.bed.z, 10.0..=2000.);
                        section(ui, "Active object");
                        ops!("Drop to bed", "Minimise height");
                        number(ui, "Angle (°)", &mut self.s.angle, 1.0..=90.);
                        if button(ui, "Preview best orientation") {
                            self.start("Optimise orientation");
                        }
                        ui.label("Tests six directions for bed contact and overhangs.");
                        section(ui, "All visible objects");
                        number(ui, "Gap (mm)", &mut self.s.gap, 0.5..=100.);
                        number(
                            ui,
                            "Edge margin (mm)",
                            &mut self.s.layout.margin,
                            0.0..=1000.,
                        );
                        ui.checkbox(&mut self.s.layout.rotate, "Allow 90° rotation");
                        if button(ui, "Preview bed layout") {
                            self.start("Arrange");
                        }
                        ui.label("Hidden parts stay in place. Arrange before generating supports.");
                    }
                    1 => {
                        section(ui, "Active object");
                        number(ui, "Spacing", &mut self.s.gap, 0.5..=100.);
                        number(ui, "Post radius", &mut self.s.post, 0.1..=50.);
                        number(ui, "Angle (°)", &mut self.s.angle, 1.0..=90.);
                        if button(ui, "Preview posts") {
                            self.start("Supports");
                        }
                        if button(ui, "Preview branches") {
                            self.start("Branching supports");
                        }
                        ui.label("Experimental. Pairs nearby tips where possible. Check overlaps, clearances and contact in your slicer.");
                    }
                    2 => self.print_view.layers(ui, &self.parts[self.index].mesh),
                    _ => self.print_view.estimate(ui, &self.parts[self.index].mesh),
                }
                ui.separator();
                if button(ui, "Export visible") {
                    self.dialog("Export visible")
                }
            }
            _ => {}
        }
    }
    fn modals(&mut self, ctx: &Context) {
        if let Some(job) = &self.job {
            let mut stop = false;
            Modal::new("work".into()).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(format!("{} in progress", job.name));
                });
                if job.name == "Thickness" {
                    ui.add(
                        ProgressBar::new(
                            job.progress.load(Ordering::Relaxed) as f32 / job.total.max(1) as f32,
                        )
                        .show_percentage(),
                    );
                }
                stop = ui.button("Cancel and discard").clicked();
            });
            if stop {
                job.cancel.store(true, Ordering::Relaxed);
                self.job = None;
                self.message = "Result discarded".into()
            }
        }
        if let Some(path) = self.recovery.as_ref().and_then(|r| r.offer.clone()) {
            Modal::new("recover".into()).show(ctx, |ui| {
                ui.heading("Recover interrupted session?");
                ui.label("An earlier session left an autosave on this device.");
                ui.horizontal(|ui| {
                    if ui.button("Recover").clicked() {
                        match self.file("Import", path.clone()) {
                            Ok(()) => {
                                self.mark_changed();
                                self.recovery.as_mut().unwrap().recovered = Some(path.clone());
                                self.message = "Recovered. Save the project with Ctrl+S.".into();
                                self.recovery.as_mut().unwrap().offer = None;
                            }
                            Err(e) => {
                                self.message = e;
                                self.recovery.as_mut().unwrap().offer = None
                            }
                        }
                    }
                    if ui.button("Later").clicked() {
                        self.recovery.as_mut().unwrap().offer = None;
                    }
                    if ui.button("Delete autosave").clicked() {
                        if let Err(e) = std::fs::remove_file(&path) {
                            self.message = e.to_string()
                        }
                        self.recovery.as_mut().unwrap().offer = None;
                    }
                });
            });
        }
        if self.closing {
            Modal::new("quit".into()).show(ctx, |ui| {
                ui.heading("Close without saving the project?");
                ui.horizontal(|ui| {
                    if ui.button("Keep editing").clicked() {
                        self.closing = false
                    }
                    if ui.button("Discard and close").clicked() {
                        self.saved();
                        self.allow_close = true;
                        ctx.send_viewport_cmd(ViewportCommand::Close)
                    }
                });
            });
        }
        if self.help {
            Modal::new("help".into()).show(ctx,|ui|{ui.heading(concat!("MeshBench ",env!("CARGO_PKG_VERSION")));ui.label(&self.diagnostics);ui.label("S  Select     T  Transform     Enter  Apply     Ctrl+A  All     Ctrl+I  Invert");ui.separator();ui.label("Right drag to orbit   •   Middle drag to pan   •   Wheel to zoom\nM  Measure      Shift+F  Focus object      F2  Rename\nClick an object with no tool active to select it. Double-click to focus.\nF  Fit      G  Grid      B  Browser      W  Wireframe      O  Orthographic\nCtrl+O  Import      Ctrl+S  Save project      Ctrl+E  Export\nCtrl+Z  Undo      Ctrl+Shift+Z  Redo      Esc  Leave tool\n\nImport replaces an untouched demo. Further meshes are added.\nEdit previews use Enter to apply and Esc to cancel.\nRight-click the view for tools. Drag the panel header to move it.");
 if ui.button("Close").clicked(){self.help=false}});
        }
        if let Some(mut d) = self.dialog.take() {
            let mut submit = false;
            let mut cancel = false;
            Modal::new("files".into()).show(ctx, |ui| {
                ui.set_width(510.);
                ui.heading(d.action);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("↑ Parent").clicked() {
                        d.dir.pop();
                        d.confirm = false
                    }
                    ui.label(d.dir.to_string_lossy());
                });
                let mut entries: Vec<_> = std::fs::read_dir(&d.dir)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter(|e| {
                        !e.file_name().to_string_lossy().starts_with('.')
                            && (e.path().is_dir()
                                || ["stl", "obj", "off", "ply", "glb", "mb3"]
                                    .contains(&files::ext(&e.path()).as_str()))
                    })
                    .collect();
                entries.sort_by_cached_key(|e| (!e.path().is_dir(), e.file_name()));
                ScrollArea::vertical().max_height(275.).show(ui, |ui| {
                    ui.set_min_height(220.);
                    for e in entries {
                        let folder = e.path().is_dir();
                        let name = e.file_name().to_string_lossy().into_owned();
                        let res = ui.selectable_label(
                            name == d.file,
                            if folder {
                                format!("▸   {name}/")
                            } else {
                                name.clone()
                            },
                        );
                        if res.clicked() || res.double_clicked() {
                            d.confirm = false;
                            if folder {
                                d.dir = e.path();
                                if d.action == "Import" {
                                    d.file.clear()
                                }
                                break;
                            } else {
                                d.file = name;
                                submit = res.double_clicked() && d.action == "Import"
                            }
                        }
                    }
                });
                ui.separator();
                if ui
                    .add_sized(
                        [500., 26.],
                        TextEdit::singleline(&mut d.file).hint_text("File name or absolute path"),
                    )
                    .changed()
                {
                    d.confirm = false
                }
                ui.label(if d.action == "Save project" {
                    "MeshBench project (.mb3)"
                } else {
                    "STL   •   OBJ   •   PLY   •   OFF   •   GLB   •   MB3"
                });
                if d.confirm {
                    ui.colored_label(Color32::DARK_RED, "File exists. Replace it?");
                }
                ui.horizontal(|ui| {
                    submit |= ui
                        .button(if d.confirm { "Replace" } else { d.action })
                        .clicked()
                        || ctx.input(|i| i.key_pressed(Key::Enter));
                    cancel =
                        ui.button("Cancel").clicked() || ctx.input(|i| i.key_pressed(Key::Escape));
                });
            });
            if submit && !d.file.is_empty() {
                let path = d.dir.join(&d.file);
                if path.is_dir() {
                    d.dir = path;
                    d.file.clear();
                    d.confirm = false
                } else if path.exists() && d.action != "Import" && !d.confirm {
                    d.confirm = true
                } else {
                    if let Err(e) = self.file(d.action, path) {
                        self.message = e
                    }
                    return;
                }
            }
            if !cancel {
                self.dialog = Some(d)
            }
        }
    }
}
