use super::*;
use rayon::prelude::*;

#[derive(Default)]
pub struct AreaSelect {
    pub through: bool,
    path: Vec<Pos2>,
    subtract: bool,
}
fn inside(path: &[Pos2], q: Pos2) -> bool {
    let mut hit = false;
    let mut a = path[path.len() - 1];
    for &b in path {
        if (a.y > q.y) != (b.y > q.y) && q.x < (b.x - a.x) * (q.y - a.y) / (b.y - a.y) + a.x {
            hit = !hit
        }
        a = b;
    }
    hit
}
fn edges([a, b, c]: Tri) -> [TriEdge; 3] {
    [edge(a, b), edge(b, c), edge(c, a)]
}
type TriEdge = [u32; 2];
fn ring(m: &Mesh, set: &mut HashSet<usize>, grow: bool) {
    let shared: HashSet<_> =
        m.f.iter()
            .enumerate()
            .filter(|(i, _)| set.contains(i) == grow)
            .flat_map(|(_, &f)| edges(f))
            .collect();
    for (i, &f) in m.f.iter().enumerate() {
        if edges(f).iter().any(|e| shared.contains(e)) {
            if grow {
                set.insert(i);
            } else {
                set.remove(&i);
            }
        }
    }
}
impl AreaSelect {
    pub fn cancel(&mut self) {
        self.path.clear();
    }
    fn polygon(&self, mode: usize) -> Vec<Pos2> {
        if mode == 3 && self.path.len() > 1 {
            let b = Rect::from_two_pos(self.path[0], *self.path.last().unwrap());
            vec![
                b.left_top(),
                b.right_top(),
                b.right_bottom(),
                b.left_bottom(),
            ]
        } else {
            self.path.clone()
        }
    }
    pub fn draw(&self, mode: usize, p: &Painter) {
        if self.path.len() < 2 {
            return;
        }
        let poly = self.polygon(mode);
        let color = if self.subtract {
            Color32::from_rgb(255, 95, 60)
        } else {
            Color32::from_rgb(0, 195, 255)
        };
        p.add(Shape::closed_line(
            poly.clone(),
            Stroke::new(4., Color32::from_black_alpha(155)),
        ));
        p.add(Shape::closed_line(poly, Stroke::new(2., color)));
    }
}
impl Editor {
    pub fn selection_ring(&mut self, grow: bool) {
        ring(&self.parts[self.index].mesh, &mut self.selected, grow);
        self.buffers = None;
    }
    pub fn area_input(&mut self, ctx: &Context, r: Rect, active: bool) {
        let mode = self.studio.selection_mode;
        if mode < 3
            || self.tool != "Select"
            || self.studio.stage.is_some()
            || !self.parts.get(self.index).is_some_and(|p| p.visible)
        {
            self.area.cancel();
            return;
        }
        let (pressed, down, released, pos, shift, ctrl) = ctx.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
                i.pointer.interact_pos(),
                i.modifiers.shift,
                i.modifiers.ctrl,
            )
        });
        if pressed {
            self.area.cancel();
            if active && !ctrl {
                if let Some(start) = ctx.input(|i| i.pointer.press_origin()).or(pos) {
                    self.area.path.push(start);
                    self.area.subtract = shift;
                }
            }
        }
        if self.area.path.is_empty() {
            return;
        }
        if let Some(q) = pos {
            if mode == 3 {
                self.area.path.truncate(1);
            }
            if released || self.area.path.last().unwrap().distance(q) >= 2. {
                self.area.path.push(q);
            }
        }
        if released {
            let poly = self.area.polygon(mode);
            self.area.cancel();
            self.select_area(r, &poly);
        } else if !down {
            self.area.cancel();
        }
    }
    pub fn select_area(&mut self, r: Rect, poly: &[Pos2]) {
        if poly.len() < 3 {
            return;
        }
        let bounds = Rect::from_points(poly).intersect(r);
        if bounds.width() < 2. || bounds.height() < 2. {
            return;
        }
        let mesh = &self.parts[self.index].mesh;
        let camera = self.cam;
        let mat = camera.matrix(r);
        let tree = if self.area.through {
            None
        } else {
            Some(&*self.tree.get_or_insert_with(|| Bvh::build(mesh)))
        };
        let others: Vec<_> = self
            .parts
            .iter()
            .enumerate()
            .filter(|(j, o)| tree.is_some() && *j != self.index && o.visible)
            .map(|(_, o)| (&o.mesh, Bvh::build(&o.mesh)))
            .collect();
        let ids: Vec<_> = (0..mesh.f.len())
            .into_par_iter()
            .filter(|&i| {
                let [a, b, c] = mesh.tri(i);
                let world = (a + b + c) / 3.;
                let q = mat.project_point3(world);
                if !(0.0..=1.).contains(&q.z) {
                    return false;
                }
                let pos = r.center() + vec2(q.x * r.width(), -q.y * r.height()) * 0.5;
                if !bounds.contains(pos) || !inside(poly, pos) {
                    return false;
                }
                if let Some(t) = tree {
                    let (o, d) = camera.ray(r, pos);
                    let Some((depth, face)) = t.hit(mesh, o, d) else {
                        return false;
                    };
                    if face != i
                        || others
                            .iter()
                            .any(|(m, bvh)| bvh.hit(m, o, d).is_some_and(|(z, _)| z < depth))
                    {
                        return false;
                    }
                }
                true
            })
            .collect();
        for i in ids {
            if self.area.subtract {
                self.selected.remove(&i);
            } else {
                self.selected.insert(i);
            }
        }
        self.buffers = None;
    }
}
#[test]
fn concave_lasso_and_edge_rings() {
    let poly = [
        pos2(0., 0.),
        pos2(10., 0.),
        pos2(10., 4.),
        pos2(4., 4.),
        pos2(4., 10.),
        pos2(0., 10.),
    ];
    assert!(inside(&poly, pos2(2., 7.)));
    assert!(!inside(&poly, pos2(7., 7.)));
    let m = Mesh {
        p: vec![],
        f: vec![[0, 1, 2], [2, 1, 3], [3, 1, 4], [0, 5, 6]],
    };
    let mut ids = HashSet::from([0]);
    ring(&m, &mut ids, true);
    assert_eq!(ids, HashSet::from([0, 1]));
    ring(&m, &mut ids, false);
    assert_eq!(ids, HashSet::from([0]));
}
#[test]
#[ignore = "Requires a wgpu adapter"]
fn viewport_box_lasso_and_occlusion() {
    let instance = wgpu::Instance::new(&Default::default());
    let ad = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, _q) = pollster::block_on(ad.request_device(&Default::default(), None)).unwrap();
    let mut app = Editor::new(Gpu::new(&device, wgpu::TextureFormat::Rgba8Unorm));
    let mut front = Mesh::primitive("Cube", 20.);
    front.transform(Mat4::from_translation(-Vec3::Y * 30.));
    app.parts = vec![
        Part::new("Rear", Mesh::primitive("Cube", 20.)),
        Part::new("Front", front),
    ];
    app.index = 0;
    app.choose("Select");
    let ctx = Context::default();
    let r = Rect::from_min_size(Pos2::ZERO, vec2(1408., 880.));
    let poly = [
        pos2(450., 120.),
        pos2(1040., 120.),
        pos2(1040., 755.),
        pos2(450., 755.),
    ];
    let frame = |a: &mut Editor, events: Vec<Event>| {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(r),
                events,
                ..Default::default()
            },
            |c| a.ui(c),
        );
    };
    for _ in 0..4 {
        frame(&mut app, vec![]);
    }
    for ortho in [true, false] {
        app.cam = Camera {
            at: Vec3::Z * 10.,
            yaw: 0.,
            tilt: 0.,
            span: 100.,
            ortho,
        };
        app.selected.clear();
        app.parts[1].visible = true;
        app.area.through = false;
        app.select_area(r, &poly);
        assert!(app.selected.is_empty());
        app.parts[1].visible = false;
        app.select_area(r, &poly);
        assert_eq!(app.selected.len(), 2);
        app.area.through = true;
        app.select_area(r, &poly);
        assert_eq!(app.selected.len(), 12);
        app.area.subtract = true;
        app.select_area(r, &poly);
        assert!(app.selected.is_empty());
        app.area.subtract = false;
    }
    for mode in [3, 4] {
        app.studio.selection_mode = mode;
        app.selected.clear();
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![Event::PointerMoved(poly[0])]);
        frame(&mut app, vec![button(poly[0], true)]);
        for &pos in &poly[1..=if mode == 3 { 2 } else { 3 }] {
            frame(&mut app, vec![Event::PointerMoved(pos)]);
        }
        frame(
            &mut app,
            vec![button(poly[if mode == 3 { 2 } else { 3 }], false)],
        );
        assert_eq!(app.selected.len(), 12, "mode {mode}");
    }
}
