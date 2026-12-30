use super::*;
use glam::vec3;

pub struct PrintView {
    pub tab: usize,
    layer: usize,
    height: f32,
    material: usize,
    diameter: f32,
    cached: Option<(Arc<Mesh>, f32, Vec<[Vec3; 2]>)>,
}
impl Default for PrintView {
    fn default() -> Self {
        Self {
            tab: 0,
            layer: 1,
            height: 0.2,
            material: 0,
            diameter: 1.75,
            cached: None,
        }
    }
}

pub fn section_at(mesh: &Mesh, z: f32) -> Vec<[Vec3; 2]> {
    let mut lines = Vec::new();
    for i in 0..mesh.f.len() {
        let [a, b, c] = mesh.tri(i);
        let mut first = None;
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if (p.z > z) != (q.z > z) {
                let v = p.lerp(q, (z - p.z) / (q.z - p.z));
                if let Some(u) = first {
                    if u != v {
                        lines.push([u, v]);
                    }
                    break;
                }
                first = Some(v);
            }
        }
    }
    lines
}

pub fn filament(volume: f64, density: f64, dia: f64) -> (f64, f64) {
    (
        volume.abs() * density / 1000.,
        volume.abs() / (std::f64::consts::PI * dia * dia * 0.25) / 1000.,
    )
}

// Fit the largest footprints first. Commit only if every visible part fits.
#[cfg(test)]
pub fn pack(parts: &mut [Part], bed: Vec3, gap: f32) -> Result<()> {
    pack_options(parts, bed, gap, 0., true)
}
pub fn pack_options(
    parts: &mut [Part],
    bed: Vec3,
    gap: f32,
    margin: f32,
    rotate: bool,
) -> Result<()> {
    let bed = bed - vec3(2. * margin, 2. * margin, 0.);
    if bed.min_element() <= 0. || margin < 0. || gap < 0. {
        return Err("Check edge margin, spacing and bed dimensions.".into());
    }

    let mut jobs: Vec<_> = parts
        .iter()
        .enumerate()
        .filter(|(_, p)| p.visible)
        .map(|(i, p)| {
            let (l, h) = p.mesh.bounds();
            (i, l, h - l)
        })
        .collect();
    jobs.sort_by(|a, b| (b.2.x * b.2.y).total_cmp(&(a.2.x * a.2.y)));
    if jobs.is_empty() {
        return Err("Show at least one object.".into());
    }
    let mut rows: Vec<(f32, f32, f32)> = vec![];
    let mut transforms = vec![];
    let mut used = Vec3::ZERO;
    for (i, l, d) in jobs {
        let mut choice = None;
        for (w, h, turn) in [(d.x, d.y, false), (d.y, d.x, true)] {
            if (turn && !rotate) || w > bed.x || d.z > bed.z {
                continue;
            }
            for k in 0..=rows.len() {
                let (x, y, depth) = rows.get(k).copied().unwrap_or((
                    0.,
                    if rows.is_empty() { 0. } else { used.y + gap },
                    h,
                ));
                if x + w > bed.x || y + h > bed.y || h > depth {
                    continue;
                }
                let score = if k == rows.len() {
                    bed.y + h
                } else {
                    depth - h
                };
                if choice.is_none_or(|(s, _, _, _, _, _, _)| score < s) {
                    choice = Some((score, k, x, y, w, h, turn));
                }
            }
        }
        let (_, k, x, y, w, h, turn) = choice
            .ok_or_else(|| format!("Cannot fit {}. Check bed size and spacing.", parts[i].name))?;
        if k == rows.len() {
            rows.push((0., y, h));
        }
        rows[k].0 = x + w + gap;
        used = used.max(vec3(x + w, y + h, 0.));
        let rot = if turn {
            Mat4::from_cols(
                Vec3::Y.extend(0.),
                (-Vec3::X).extend(0.),
                Vec3::Z.extend(0.),
                glam::Vec4::W,
            )
        } else {
            Mat4::IDENTITY
        };
        transforms.push((
            i,
            Mat4::from_translation(vec3(if turn { x + w } else { x }, y, 0.))
                * rot
                * Mat4::from_translation(-l),
        ));
    }
    for (i, t) in transforms {
        Arc::make_mut(&mut parts[i].mesh).transform(Mat4::from_translation(-used * 0.5) * t);
    }
    Ok(())
}

pub fn orient_for_bed(m: &mut Mesh, bed: Vec3, angle: f32) -> Result<()> {
    let mut best = None;
    let limit = angle.to_radians().cos();
    for up in [Vec3::Z, -Vec3::Z, Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y] {
        let rot = Mat4::from_quat(Quat::from_rotation_arc(up, Vec3::Z));
        let (lo, hi) = bounds(m.p.iter().map(|p| rot.transform_point3(*p)));
        let d = hi - lo;
        if d.z > bed.z + 0.001 {
            continue;
        }
        let mut score = 0.;
        for i in 0..m.f.len() {
            let normal = m.normal(i);
            let projected = -normal.dot(up);
            if projected <= 0. {
                continue;
            }
            let height = m
                .tri(i)
                .map(|p| (p.dot(up) - lo.z).max(0.))
                .iter()
                .sum::<f32>()
                / 3.;
            if height < 0.001 {
                score -= projected * 0.25;
            } else if projected > normal.length() * limit {
                score += height * projected;
            }
        }
        let turn = if d.x <= bed.x + 0.001 && d.y <= bed.y + 0.001 {
            Mat4::IDENTITY
        } else if d.y <= bed.x + 0.001 && d.x <= bed.y + 0.001 {
            Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2)
        } else {
            continue;
        };
        if best.is_none_or(|(s, _)| score < s) {
            best = Some((
                score,
                turn * Mat4::from_translation(-vec3(
                    (lo.x + hi.x) * 0.5,
                    (lo.y + hi.y) * 0.5,
                    lo.z,
                )) * rot,
            ));
        }
    }
    m.transform(
        best.ok_or("No axis-aligned orientation fits this printer.")?
            .1,
    );
    Ok(())
}

impl PrintView {
    pub fn clear(&mut self) {
        self.cached = None;
    }
    pub fn layers(&mut self, ui: &mut Ui, m: &Arc<Mesh>) {
        ui.label("Active object · XY cross-section");
        ui.add(
            DragValue::new(&mut self.height)
                .speed(0.01)
                .range(0.02..=2.)
                .prefix("Layer height  ")
                .suffix(" mm"),
        );
        let (lo, hi) = m.bounds();
        let count = ((hi.z - lo.z) / self.height).ceil().max(1.) as usize;
        self.layer = self.layer.clamp(1, count);
        ui.add(Slider::new(&mut self.layer, 1..=count));
        ui.horizontal(|ui| {
            if ui.button("−").clicked() {
                self.layer = self.layer.saturating_sub(1).max(1)
            }
            ui.label(format!("{} / {count}", self.layer));
            if ui.button("+").clicked() {
                self.layer = (self.layer + 1).min(count)
            }
        });
        let z0 = lo.z + (self.layer - 1) as f32 * self.height;
        let z = (z0 + (z0 + self.height).min(hi.z)) * 0.5;
        if self
            .cached
            .as_ref()
            .is_none_or(|(old, h, _)| !Arc::ptr_eq(old, m) || *h != z)
        {
            self.cached = Some((m.clone(), z, section_at(m, z)));
        }
        let lines = &self.cached.as_ref().unwrap().2;
        let (rect, _) = ui.allocate_exact_size(vec2(215., 215.), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4., INK);
        let scale = 197. / (hi.x - lo.x).max(hi.y - lo.y).max(0.001);
        let center = (hi + lo) * 0.5;
        for line in lines {
            painter.line_segment(
                line.map(|p| rect.center() + vec2(p.x - center.x, center.y - p.y) * scale),
                (1.6, Color32::from_rgb(105, 226, 211)),
            );
        }
        ui.label(format!("Z {z:.3} mm · {} segments", lines.len()));
        ui.label("From object base. Geometry only, without toolpaths.");
    }
    pub fn estimate(&mut self, ui: &mut Ui, m: &Mesh) {
        ui.label("Active object · solid fill");
        let materials = [("PLA", 1.24), ("PETG", 1.27), ("ABS", 1.04), ("TPU", 1.21)];
        ui.horizontal_wrapped(|ui| {
            for (i, (name, _)) in materials.iter().enumerate() {
                ui.selectable_value(&mut self.material, i, *name);
            }
        });
        ui.add(
            DragValue::new(&mut self.diameter)
                .range(0.5..=4.)
                .speed(0.01)
                .prefix("Filament  ")
                .suffix(" mm"),
        );
        let v = m.volume().abs();
        let density = materials[self.material].1;
        let (g, len) = filament(v, density, self.diameter as f64);
        ui.heading(format!("{g:.1} g  ·  {len:.2} m"));
        ui.label(format!("{:.2} cm³ at {density} g/cm³", v / 1000.));
        ui.label("Assumes a closed solid. Excludes supports, waste and slicer infill settings.");
    }
}
