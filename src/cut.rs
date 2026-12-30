use super::*;
const BASIS: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
impl Settings {
    fn frame(&self) -> [Vec3; 3] {
        let a = BASIS[self.axis];
        let b = BASIS[(self.axis + 1) % 3];
        let (s, c) = self.spin.to_radians().sin_cos();
        let radial = b * c + a.cross(b) * s;
        let (t, u) = self.tilt.to_radians().sin_cos();
        let n = (a * u + radial * t).normalize();
        let v = a.cross(radial);
        [n, v.cross(n), v]
    }
    pub fn equation(&self, center: Vec3) -> (Vec3, f32) {
        let n = self.frame()[0];
        let sign = if self.reverse { -1. } else { 1. };
        (
            n * sign,
            (center.dot(n) + (self.plane - center[self.axis])) * sign,
        )
    }
    pub fn cut(&self, m: &Mesh) -> Result<(Mesh, Option<Mesh>)> {
        let (n, d) = self.equation(m.center());
        let solid = m.manifold()?;
        let side = |sign: f64| -> Result<Mesh> {
            let out =
                Mesh::from(solid.trim_by_plane((n.as_dvec3() * sign).to_array(), d as f64 * sign));
            if out.f.is_empty() {
                return Err("Move the plane through the solid to create both sides.".into());
            }
            out.check()?;
            out.manifold()?;
            Ok(out)
        };
        Ok((side(1.)?, if self.both { Some(side(-1.)?) } else { None }))
    }
}
impl Editor {
    fn plane_bounds(&self) -> (Vec3, Vec3) {
        *self
            .cut_bounds
            .get_or_init(|| self.parts[self.index].mesh.bounds())
    }
    pub fn plane_center(&self) -> Vec3 {
        let (lo, hi) = self.plane_bounds();
        (lo + hi) * 0.5
    }

    fn cutting(&self) -> bool {
        self.tool == "Edit"
            && self.studio.tab == 1
            && self.studio.stage.is_none()
            && self.parts.get(self.index).is_some_and(|o| o.visible)
    }
    pub fn cut_panel(&mut self, ui: &mut Ui) {
        let (l, h) = self.plane_bounds();
        let center = (l + h) * 0.5;
        ui.horizontal(|ui| {
            ui.label("Base axis");
            for (i, label) in ["X", "Y", "Z"].iter().enumerate() {
                if ui.selectable_label(self.s.axis == i, *label).clicked() {
                    self.s.axis = i;
                    self.s.plane = center[i];
                    self.s.tilt = 0.;
                    self.s.spin = 0.;
                }
            }
        });
        ui.add(
            Slider::new(&mut self.s.tilt, -90.0..=90.)
                .text("Tilt")
                .suffix("°"),
        );
        ui.add(
            Slider::new(&mut self.s.spin, -180.0..=180.)
                .text("Spin")
                .suffix("°"),
        );
        let radius = (h - l).dot(self.s.frame()[0].abs()) * 0.5;
        let base = center[self.s.axis];
        let mut offset = self.s.plane - base;
        ui.label("Offset from centre");
        ui.add(
            Slider::new(&mut offset, -radius..=radius)
                .suffix(" mm")
                .max_decimals(3),
        );
        self.s.plane = base + offset.clamp(-radius, radius);
        if ui.small_button("Centre plane").clicked() {
            self.s.plane = base;
        }
        ui.checkbox(&mut self.s.reverse, "Reverse side");
        ui.checkbox(&mut self.s.both, "Keep both halves");
        ui.small("Drag blue to slide, orange vertically to tilt, purple horizontally to spin.");
    }
    pub fn control_points(&self, r: Rect) -> [Pos2; 4] {
        let c = self.plane_center();
        let n = self.s.frame()[0];
        let at = c + n * (self.s.plane - c[self.s.axis]);
        let a = self.cam.screen(r, at);
        let d = self.cam.screen(r, at + n * self.cam.span * 0.025) - a;
        let unit = if d.length() < 1. {
            vec2(0., -1.)
        } else {
            d.normalized()
        };
        let wing = vec2(-unit.y, unit.x);
        [a, a + unit * 82., a + wing * 74., a - wing * 74.]
    }
    pub fn cut_hit(&self, r: Rect, pos: Pos2) -> Option<usize> {
        if !self.cutting() {
            return None;
        }
        self.control_points(r)
            .iter()
            .skip(1)
            .position(|p| p.distance(pos) < 15.)
    }
    pub fn move_cut(&mut self, r: Rect, delta: Vec2, i: usize) {
        match i {
            0 => {
                let [a, b, ..] = self.control_points(r);
                let (l, h) = self.plane_bounds();
                let radius = (h - l).dot(self.s.frame()[0].abs()) * 0.5;
                let base = (l[self.s.axis] + h[self.s.axis]) * 0.5;
                self.s.plane = (self.s.plane
                    + delta.dot((b - a).normalized()) * self.cam.span / r.height())
                .clamp(base - radius, base + radius);
            }
            1 => self.s.tilt = (self.s.tilt - delta.y * 0.5).clamp(-90., 90.),
            _ => self.s.spin = (self.s.spin + delta.x * 0.75 + 180.).rem_euclid(360.) - 180.,
        }
    }
    pub fn draw_cut(&self, r: Rect, p: &Painter) {
        if !self.cutting() {
            return;
        }
        let [n, u, v] = self.s.frame();
        let c = self.plane_center();
        let at = c + n * (self.s.plane - c[self.s.axis]);
        let radius = self.cam.span * 0.28;
        let corners = [-u - v, u - v, u + v, -u + v].map(|d| self.cam.screen(r, at + d * radius));
        if corners.iter().all(|p| p.is_finite()) {
            p.add(Shape::convex_polygon(
                corners.to_vec(),
                Color32::from_rgba_unmultiplied(35, 152, 208, 28),
                (1.5, Color32::from_rgb(26, 129, 178)),
            ));
        }
        let [a, b, t, s] = self.control_points(r);
        for (q, color, label) in [
            (b, Color32::from_rgb(0, 106, 177), "Slide"),
            (t, Color32::from_rgb(183, 77, 3), "Tilt"),
            (s, Color32::from_rgb(109, 62, 160), "Spin"),
        ] {
            p.line_segment([a, q], (2., color));
            p.circle_filled(q, 8., color);
            p.circle_stroke(q, 8., (1.5, Color32::WHITE));
            p.text(
                q + (q - a).normalized() * 29.,
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(14.),
                color,
            );
        }
    }
}
