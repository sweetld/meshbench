use super::*;
const COLORS: [Color32; 3] = [
    Color32::from_rgb(0, 102, 210),
    Color32::from_rgb(201, 20, 60),
    Color32::from_rgb(132, 38, 167),
];
const LIMIT: usize = 4000;
#[derive(Default)]
pub struct Inspector {
    source: std::sync::Weak<Mesh>,
    counts: [usize; 3],
    lines: [Vec<[u32; 2]>; 3],
    volume: f64,
    hidden: [bool; 3],
}
impl Inspector {
    fn scan(&mut self, m: &Arc<Mesh>) {
        if self.source.ptr_eq(&Arc::downgrade(m)) {
            return;
        }
        self.source = Arc::downgrade(m);
        self.volume = m.volume();
        self.lines.iter_mut().for_each(Vec::clear);
        self.counts = [0; 3];
        let mut edges = std::collections::HashMap::<_, (u32, i32)>::new();
        for &[a, b, c] in &m.f {
            for (u, v) in [(a, b), (b, c), (c, a)] {
                let e = edges.entry(edge(u, v)).or_default();
                e.0 += 1;
                e.1 += if u < v { 1 } else { -1 };
            }
        }
        for (pair, kind) in edges {
            let k = match kind {
                (1, _) => 0,
                (2, 0) => continue,
                (2, _) => 2,
                _ => 1,
            };
            self.counts[k] += 1;
            if self.lines[k].len() < LIMIT {
                self.lines[k].push(pair);
            }
        }
    }
    pub fn panel(&mut self, ui: &mut Ui, m: &Arc<Mesh>) {
        self.scan(m);
        for (i, label) in ["Open edges", "Non-manifold edges", "Winding conflicts"]
            .iter()
            .enumerate()
        {
            let mut on = !self.hidden[i];
            ui.checkbox(
                &mut on,
                RichText::new(format!("{}   {}", label, self.counts[i]))
                    .color(COLORS[i])
                    .strong(),
            );
            self.hidden[i] = !on;
        }
        if self.counts == [0; 3] {
            ui.label(format!("Signed volume    {:.2} cm³", self.volume / 1000.));
        } else {
            ui.small("Highlights show through the object.");
            if self.counts.iter().any(|&n| n > LIMIT) {
                ui.small("Showing up to 4,000 edges per type.");
            }
            if self.counts[1] > 0 {
                ui.label("Three or more faces share an edge. Inspect junctions before Make solid.");
            }
            if self.counts[0] > 0 {
                ui.label("Limit hole filling to protect intentional openings.");
            }
            if self.counts[2] > 0 {
                ui.label("Preview repair to align adjacent faces.");
            }
        }
    }
}
impl Editor {
    pub fn draw_issues(&self, r: Rect, p: &Painter) {
        let mesh = if let Some(st) = &self.studio.stage {
            if st.name != "Repair" {
                return;
            }
            st.parts.get(st.index)
        } else if self.tool == "Analysis" || (self.tool == "Edit" && self.studio.tab == 5) {
            self.parts.get(self.index)
        } else {
            return;
        };
        let Some(part) = mesh.filter(|part| part.visible) else {
            return;
        };
        if !self.stats.source.ptr_eq(&Arc::downgrade(&part.mesh)) {
            return;
        }
        let mat = self.cam.matrix(r);
        for (i, lines) in self.stats.lines.iter().enumerate() {
            if self.stats.hidden[i] {
                continue;
            }
            for line in lines {
                let q = line.map(|v| mat.project_point3(part.mesh.p[v as usize]));
                if q.iter().all(|v| v.is_finite() && (0.0..=1.).contains(&v.z)) {
                    p.line_segment(
                        q.map(|v| r.center() + vec2(v.x * r.width(), -v.y * r.height()) * 0.5),
                        (2.5, COLORS[i]),
                    );
                }
            }
        }
    }
}
#[test]
fn issue_types_and_cache() {
    let mut m = Arc::new(Mesh::primitive("Cube", 20.));
    let mut scan = Inspector::default();
    scan.scan(&m);
    assert_eq!(scan.counts, [0; 3]);
    Arc::make_mut(&mut m).f[0].swap(1, 2);
    scan.scan(&m);
    assert_eq!(scan.counts, [0, 0, 3]);
    let f = m.f[0];
    Arc::make_mut(&mut m).f.push(f);
    scan.scan(&m);
    assert_eq!(scan.counts, [0, 3, 0]);
    Arc::make_mut(&mut m).repair();
    scan.scan(&m);
    assert_eq!(scan.counts, [0; 3]);
}
