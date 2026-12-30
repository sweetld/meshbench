use super::*;

// Freeze weights and original positions so pointer frequency cannot change the result.
pub struct Drag {
    start: Pos2,
    hit: Vec3,
    normal: Vec3,
    axis: Vec3,
    samples: Vec<(usize, Vec3, f32, f32)>,
}
impl Drag {
    pub fn new(start: Pos2, hit: Vec3, normal: Vec3) -> Self {
        Self {
            start,
            hit,
            normal,
            axis: Vec3::ZERO,
            samples: vec![],
        }
    }
    fn prepare(&mut self, m: &Mesh, center: Vec3, r: f32, opt: &BrushOptions) {
        self.axis = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z][opt.mirror];
        let reflect = |v: Vec3| v - 2. * self.axis * v.dot(self.axis);
        let other = center + reflect(self.hit - center);
        let normals = opt.front_only.then(|| m.normals());
        for (i, &p) in m.p.iter().enumerate() {
            let weight = |q: Vec3, n: Vec3| {
                if normals.as_ref().is_some_and(|ns| ns[i].dot(n) <= 0.) {
                    return 0.;
                }
                let t = ((1. - p.distance(q) / r) / (1. - opt.hardness).max(0.01)).clamp(0., 1.);
                t * t * (3. - 2. * t)
            };
            let a = weight(self.hit, self.normal);
            let b = if opt.mirror != 0 {
                weight(other, reflect(self.normal))
            } else {
                0.
            };
            if a + b > 0. {
                let scale = a.max(b) / (a + b);
                self.samples.push((i, p, a * scale, b * scale));
            }
        }
    }
    fn apply(&self, m: &mut Mesh, delta: Vec3) {
        let other = delta - 2. * self.axis * delta.dot(self.axis);
        for &(i, p, a, b) in &self.samples {
            m.p[i] = p + delta * a + other * b;
        }
    }
}
impl Editor {
    pub fn drag_patch(&mut self, r: Rect, pos: Pos2, shift: bool) {
        let Some(mut drag) = self.patch.take() else {
            return;
        };
        let start = std::time::Instant::now();
        let (o, d) = self.cam.ray(r, pos);
        let view = self.cam.dir();
        let point = o + d * ((drag.hit - o).dot(view) / d.dot(view));
        let movement = if self.s.brush == "Move" {
            let up = view.cross(Vec3::Z).cross(view).normalize_or_zero();
            drag.normal * (point - drag.hit).dot(up)
        } else {
            point - drag.hit
        };
        let delta = movement * self.s.strength * if shift { -1. } else { 1. };
        if drag.samples.is_empty() {
            if drag.start.distance(pos) < 2. || delta.length_squared() < 1e-12 {
                self.patch = Some(drag);
                return;
            }
            let part = &self.parts[self.index];
            let center = part.mesh.center();
            let mut refined = None;
            if self.s.adaptive && part.groups.is_empty() {
                let mut m = (*part.mesh).clone();
                m.refine_dab(drag.hit, self.s.radius, &self.brush_options, center);
                refined = Some(m);
            }
            let m = refined.as_ref().unwrap_or(&part.mesh);
            drag.prepare(m, center, self.s.radius, &self.brush_options);
            if drag.samples.is_empty() {
                self.missed = Some(
                    m.p.iter()
                        .map(|p| p.distance(drag.hit))
                        .fold(f32::INFINITY, f32::min),
                );
                return;
            }
            self.record();
            if let Some(m) = refined {
                self.parts[self.index].mesh = Arc::new(m);
            }
            self.stroke = true;
            self.stroke_center = center;
        }
        drag.apply(Arc::make_mut(&mut self.parts[self.index].mesh), delta);
        self.invalidate();
        self.last_engine = format!(
            "CPU · {:.3} ms/sample\n{} vertices in patch",
            start.elapsed().as_secs_f64() * 1000.,
            drag.samples.len()
        );
        self.missed = None;
        self.hover_hit = Some(drag.hit + delta);
        self.last = Some(pos);
        self.patch = Some(drag);
    }
}
