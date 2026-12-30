use super::*;
#[derive(Clone)]
pub struct Layout {
    axis: usize,
    gap: f32,
    centre: bool,
    pub margin: f32,
    pub rotate: bool,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            axis: 0,
            gap: 2.,
            centre: true,
            margin: 0.,
            rotate: true,
        }
    }
}
impl Layout {
    pub fn run(&self, parts: &mut [Part], active: usize, target: usize, op: &str) -> Result<()> {
        let axis = self.axis;
        let mut boxes: Vec<_> = parts
            .iter()
            .enumerate()
            .filter(|(_, p)| p.visible)
            .map(|(i, p)| {
                let (lo, hi) = p.mesh.bounds();
                (i, lo, hi)
            })
            .collect();
        if boxes.is_empty() {
            return Err("Show at least one object.".into());
        }
        let mut moves = vec![];
        match op {
            "Centre group" => {
                let (lo, hi) = bounds(boxes.iter().flat_map(|&(_, l, h)| [l, h]));
                let mut d = -(lo + hi) * 0.5;
                d.z = -lo.z;
                for &(i, _, _) in &boxes {
                    moves.push((i, d));
                }
            }
            "Equal gaps" | "Fixed gaps" => {
                let equal = op == "Equal gaps";
                if boxes.len() < if equal { 3 } else { 2 } {
                    return Err("Show more objects to distribute.".into());
                }
                boxes.sort_by(|a, b| (a.1[axis] + a.2[axis]).total_cmp(&(b.1[axis] + b.2[axis])));
                let mut cursor = boxes[0].1[axis];
                let gap = if equal {
                    let total: f32 = boxes.iter().map(|(_, l, h)| h[axis] - l[axis]).sum();
                    let free = boxes.last().unwrap().2[axis] - cursor - total;
                    if free < -0.0001 {
                        return Err(
                            "Too little room between the outer objects. Try Fixed gaps.".into()
                        );
                    }
                    free.max(0.) / (boxes.len() - 1) as f32
                } else {
                    self.gap
                };
                for (k, &(i, l, h)) in boxes.iter().enumerate() {
                    if k > 0 && (!equal || k + 1 < boxes.len()) {
                        let mut d = Vec3::ZERO;
                        d[axis] = cursor - l[axis];
                        moves.push((i, d));
                    }
                    cursor += h[axis] - l[axis] + gap;
                }
            }
            _ => {
                let find = |id: usize| {
                    boxes
                        .iter()
                        .copied()
                        .find(|x| x.0 == id)
                        .ok_or("Show both objects first.")
                };
                if active == target {
                    return Err("Choose another object.".into());
                }
                let (_, l, h) = find(active)?;
                let (_, a, b) = find(target)?;
                let centres = ((a + b) - (l + h)) * 0.5;
                let mut d = if self.centre || op == "Match centres" {
                    centres
                } else {
                    Vec3::ZERO
                };
                d[axis] = match op {
                    "Snap before" => a[axis] - h[axis] - self.gap,
                    "Snap after" => b[axis] - l[axis] + self.gap,
                    "Align min" => a[axis] - l[axis],
                    "Align max" => b[axis] - h[axis],
                    "Align centre" | "Match centres" => centres[axis],
                    _ => return Err("Unknown layout operation".into()),
                };
                moves.push((active, d));
            }
        }
        for (i, d) in moves {
            if d != Vec3::ZERO {
                Arc::make_mut(&mut parts[i].mesh).transform(Mat4::from_translation(d));
            }
        }
        Ok(())
    }
}
pub fn placement(op: &str) -> bool {
    matches!(
        op,
        "Arrange"
            | "Snap before"
            | "Snap after"
            | "Align min"
            | "Align max"
            | "Align centre"
            | "Match centres"
            | "Centre group"
            | "Equal gaps"
            | "Fixed gaps"
    )
}
impl Editor {
    pub fn layout_panel(&mut self, ui: &mut Ui) {
        let count = self.parts.iter().filter(|p| p.visible).count();
        ui.heading("Align and space");
        ui.horizontal(|ui| {
            ui.label("Axis");
            for (k, name) in ["X", "Y", "Z"].iter().enumerate() {
                ui.selectable_value(&mut self.s.layout.axis, k, *name);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Gap");
            ui.add(
                DragValue::new(&mut self.s.layout.gap)
                    .range(0.0..=10000.)
                    .speed(0.1)
                    .suffix(" mm"),
            );
            if ui.small_button("Touch").clicked() {
                self.s.layout.gap = 0.;
            }
        });
        if count >= 2 {
            ui.separator();
            ui.label(format!("Move  {}", self.parts[self.index].name));
            ui.label("Reference object");
            if self.s.other == self.index
                || !self.parts.get(self.s.other).is_some_and(|p| p.visible)
            {
                self.s.other = self
                    .parts
                    .iter()
                    .enumerate()
                    .find(|(i, p)| *i != self.index && p.visible)
                    .unwrap()
                    .0;
            }
            let label = |i: usize| format!("{}  {}", i + 1, self.parts[i].name);
            ComboBox::from_id_salt("reference")
                .selected_text(label(self.s.other))
                .show_ui(ui, |ui| {
                    for (i, p) in self.parts.iter().enumerate() {
                        if i != self.index && p.visible {
                            ui.selectable_value(&mut self.s.other, i, label(i));
                        }
                    }
                });
            ui.checkbox(&mut self.s.layout.centre, "Centre on other two axes");
            ui.horizontal(|ui| {
                for op in ["Snap before", "Snap after"] {
                    if ui.button(op).clicked() {
                        self.start(op);
                    }
                }
            });
            ui.small("Before uses the negative side, after the positive. Gap uses bounding boxes.");
            ui.horizontal(|ui| {
                ui.label("Align");
                for (name, op) in [
                    ("Min", "Align min"),
                    ("Centre", "Align centre"),
                    ("Max", "Align max"),
                ] {
                    if ui.button(name).clicked() {
                        self.start(op);
                    }
                }
            });
            if ui.button("Match centres").clicked() {
                self.start("Match centres");
            }
        } else {
            ui.label("Show a second object to snap or align.");
        }
        ui.separator();
        ui.strong(format!("All visible objects ({count})"));
        ui.horizontal(|ui| {
            for (op, min) in [("Fixed gaps", 2), ("Equal gaps", 3)] {
                if ui.add_enabled(count >= min, Button::new(op)).clicked() {
                    self.start(op);
                }
            }
        });
        ui.small("Fixed keeps the first part in place. Equal keeps both ends fixed.");
        if ui.button("Centre group on bed").clicked() {
            self.start("Centre group");
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn block(x: f32, w: f32) -> Part {
        let mut m = Mesh::primitive("Cube", 10.);
        m.transform(
            Mat4::from_translation(Vec3::new(x, 0., 0.))
                * Mat4::from_scale(Vec3::new(w / 10., 1., 1.)),
        );
        Part::new("Block", m)
    }
    #[test]
    fn spacing_and_hidden_parts() {
        let mut parts = vec![
            block(0., 10.),
            block(14., 20.),
            block(60., 10.),
            block(35., 4.),
        ];
        parts[3].visible = false;
        let hidden = parts[3].mesh.clone();
        let cfg = Layout::default();
        cfg.run(&mut parts, 0, 1, "Equal gaps").unwrap();
        assert_eq!(parts[1].mesh.center().x, 30.);
        assert_eq!(parts[2].mesh.center().x, 60.);
        cfg.run(&mut parts, 0, 1, "Fixed gaps").unwrap();
        assert_eq!(parts[1].mesh.center().x, 17.);
        assert_eq!(parts[2].mesh.center().x, 34.);
        cfg.run(&mut parts, 0, 1, "Centre group").unwrap();
        assert_eq!(parts[0].mesh.center().x, -17.);
        assert!(Arc::ptr_eq(&hidden, &parts[3].mesh));
    }
    #[test]
    fn snap_at_each_end() {
        for axis in 0..3 {
            let mut parts = vec![block(0., 10.), block(20., 20.)];
            let cfg = Layout {
                axis,
                gap: 3.25,
                ..Default::default()
            };
            let (l, h) = parts[1].mesh.bounds();
            cfg.run(&mut parts, 0, 1, "Snap before").unwrap();
            assert_eq!(l[axis] - parts[0].mesh.bounds().1[axis], 3.25);
            cfg.run(&mut parts, 0, 1, "Snap after").unwrap();
            assert_eq!(parts[0].mesh.bounds().0[axis] - h[axis], 3.25);
            cfg.run(&mut parts, 0, 1, "Match centres").unwrap();
            assert_eq!(parts[0].mesh.center(), parts[1].mesh.center());
        }
    }
    #[test]
    fn bed_clearance_and_rotation() {
        let mut parts = vec![block(40., 30.)];
        let bed = Vec3::new(14., 34., 20.);
        assert!(printing::pack_options(&mut parts, bed, 2., 2., false).is_err());
        assert!(printing::pack_options(&mut parts, bed, 2., 3., true).is_err());
        assert_eq!(parts[0].mesh.center().x, 40.);
        printing::pack_options(&mut parts, bed, 2., 2., true).unwrap();
        assert_eq!(parts[0].mesh.bounds().0, Vec3::new(-5., -15., 0.));
    }
}
