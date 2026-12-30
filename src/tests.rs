use super::*;
fn cube() -> Mesh {
    Mesh::primitive("Cube", 20.)
}
#[test]
fn primitives() {
    for n in ["Cube", "Twist vase", "Cone", "Cylinder", "Sphere"] {
        let m = Mesh::primitive(n, 20.);
        m.check().unwrap();
        assert!(m.manifold().is_ok(), "{n}");
        assert!(m.volume() > 0.);
        assert!(m.bounds().0.z.abs() < 0.001)
    }
}
#[test]
fn files_round_trip() {
    let dir = std::env::temp_dir().join(format!("meshbench-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut parts = vec![Part::new("First", cube()), Part::new("Second", cube())];
    parts[1].visible = false;
    parts[0].groups.insert("Top".into(), Arc::new(vec![0, 1]));
    for ext in ["stl", "obj", "off", "ply", "glb", "mb3"] {
        let p = dir.join(format!("mesh.{ext}"));
        let project = ext == "mb3";
        files::save(&p, if project { &parts } else { &parts[..1] }).unwrap();
        let m = files::load(&p).unwrap();
        assert!((m[0].mesh.volume() - 8000.).abs() < 0.01, "{ext}");
        assert!(m[0].mesh.manifold().is_ok());
        if project {
            assert!(!m[1].visible);
            assert_eq!(m[0].groups, parts[0].groups);
            assert_eq!(m[1].name, "Second")
        }
    }
    std::fs::remove_dir_all(dir).unwrap()
}
#[test]
fn sculpt_and_repair() {
    let mut m = cube();
    m.refine(None);
    m.refine(Some((Vec3::Z * 20., 2.)));
    assert!(m.manifold().is_ok());
    let v = m.volume();
    m.sculpt(
        Vec3::Z * 20.,
        Vec3::Z,
        8.,
        0.5,
        "Draw",
        true,
        &BrushOptions::default(),
        Vec3::ZERO,
    );
    assert!(m.volume() > v);
    assert!(m.manifold().is_ok());
    m.f.remove(0);
    m.repair();
    assert!(m.manifold().is_ok())
}
#[test]
fn pick_and_thickness() {
    let m = cube();
    let b = Bvh::build(&m);
    let (t, _) = b.hit(&m, Vec3::Z * 30., -Vec3::Z).unwrap();
    assert_eq!(t, 10.);
    assert!(m.thickness().iter().all(|v| (v - 20.).abs() < 0.01));
}
#[test]
fn boolean_and_cut() {
    let a = cube().manifold().unwrap();
    let b = a.translate(10., 0., 0.);
    assert_eq!(a.union(&b).volume().round(), 12000.);
    assert_eq!(a.difference(&b).volume().round(), 4000.);
    assert_eq!(a.intersection(&b).volume().round(), 4000.);
    assert_eq!(a.trim_by_plane([0., 0., 1.], 10.).volume().round(), 4000.)
}
#[test]
fn solid_shell() {
    let m = cube();
    let c = AtomicBool::new(false);
    let shell = m.offset(2., 32., &c).unwrap();
    assert!((shell.volume() - 3904.).abs() < 200.);
    let solid = m.offset(0., 32., &c).unwrap();
    assert!((solid.volume() - 8000.).abs() < 200.)
}
#[test]
fn print_prep() {
    let mut m = Mesh::primitive("Sphere", 20.);
    let n = m.f.len();
    m.reduce(0.45).unwrap();
    assert!(m.f.len() < n);
    let posts = m.supports(3., 0.5, 45., false).unwrap();
    assert!(posts.volume() > 0.);
    let mut parts = [Part::new("A", m), Part::new("B", cube())];
    printing::pack(&mut parts, Vec3::splat(220.), 3.).unwrap();
    let (a, b) = parts[0].mesh.bounds();
    let (c, d) = parts[1].mesh.bounds();
    assert!(b.x + 2.99 <= c.x || d.x + 2.99 <= a.x || b.y + 2.99 <= c.y || d.y + 2.99 <= a.y)
}
#[test]
fn camera_projection() {
    let mut cam = Camera {
        at: Vec3::Z * 10.,
        yaw: 0.3,
        tilt: 0.4,
        span: 50.,
        ortho: false,
    };
    let r = Rect::from_min_size(pos2(200., 30.), vec2(900., 680.));
    for ortho in [true, false] {
        cam.ortho = ortho;
        let pt = glam::vec3(3., -4., 10.);
        let (o, d) = cam.ray(r, cam.screen(r, pt));
        assert!((pt - o).cross(d).length() < 0.01)
    }
}

#[test]
#[ignore = "Requires a wgpu adapter"]
fn viewport_stroke_undo() {
    let instance = wgpu::Instance::new(&Default::default());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, _q) =
        pollster::block_on(adapter.request_device(&Default::default(), None)).unwrap();
    let mut app = Editor::new(Gpu::new(&device, wgpu::TextureFormat::Rgba8Unorm));
    let ctx = Context::default();
    let frame = |a: &mut Editor, events: Vec<Event>| {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1408., 880.))),
                events,
                ..Default::default()
            },
            |ctx| a.ui(ctx),
        );
    };
    let click = |a: &mut Editor, pos: Pos2| {
        frame(a, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                a,
                vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                }],
            )
        }
    };
    for _ in 0..4 {
        frame(&mut app, vec![])
    }
    click(&mut app, pos2(35., 217.));
    assert_eq!(app.tool, "Select");
    click(&mut app, pos2(857., 440.));
    assert!(!app.selected.is_empty());
    click(&mut app, pos2(35., 290.));
    assert_eq!(app.tool, "Sculpt");
    let original_camera = app.cam;
    let previous_settings = app.s.clone();
    let original = app.parts[0].mesh.clone();
    app.parts[0].mesh = Arc::new(Mesh::primitive("Cube", 2150.));
    app.fit();
    app.invalidate();
    app.s.brush = "Draw";
    app.s.radius = 10.;
    app.s.adaptive = false;
    let history = app.history.len();
    click(&mut app, pos2(857., 440.));
    assert!(app.missed.unwrap() > 10.);
    assert_eq!(app.history.len(), history);
    assert!(!app.edited);
    app.s.adaptive = true;
    click(&mut app, pos2(857., 440.));
    assert!(app.missed.is_none());
    assert_eq!(app.history.len(), history + 1);
    app.undo(false);
    assert_eq!(app.parts[0].mesh.f.len(), 12);
    assert_eq!(app.tool, "Sculpt");
    app.s.adaptive = false;
    click(&mut app, pos2(857., 440.));
    assert!(app.missed.is_some());
    assert!(!app.future.is_empty());
    app.parts[0].mesh = original;
    app.cam = original_camera;
    app.s = previous_settings;
    app.reset();
    app.invalidate();
    app.s.adaptive = true;
    let old = app.parts[0].mesh.clone();
    click(&mut app, pos2(857., 440.));
    assert_ne!(app.parts[0].mesh.volume(), old.volume());
    app.undo(false);
    assert_eq!(app.parts[0].mesh.volume(), old.volume());
    assert_eq!(app.parts[0].mesh.f, old.f);
    assert_eq!(app.parts[0].mesh.p, old.p);
    app.undo(true);
    assert_ne!(app.parts[0].mesh.volume(), old.volume());
    for (kind, offset) in [("Grab", vec2(50., 0.)), ("Move", vec2(0., -45.))] {
        app.s.brush = kind;
        app.s.adaptive = false;
        app.s.radius = 12.;
        let pos = pos2(857., 440.);
        let original = app.parts[0].mesh.clone();
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![Event::PointerMoved(pos), button(pos, true)]);
        assert_eq!(app.parts[0].mesh.p, original.p);
        frame(&mut app, vec![Event::PointerMoved(pos + offset)]);
        let moved = app.parts[0].mesh.clone();
        assert_ne!(moved.p, original.p);
        frame(&mut app, vec![Event::PointerMoved(pos + offset * 1.5)]);
        frame(&mut app, vec![Event::PointerMoved(pos + offset)]);
        assert_eq!(app.parts[0].mesh.p, moved.p);
        frame(&mut app, vec![button(pos + offset, false)]);
        app.undo(false);
        assert_eq!(app.parts[0].mesh.p, original.p);
    }
}

#[test]
fn sparse_history_and_structural_fallback() {
    let mut parts = vec![Part::new("Test", cube())];
    let mut idx = 0;
    let mut entry = history::Entry::Scene(parts.clone(), 0, vec![]);
    let old = parts[0].mesh.p[0];
    Arc::make_mut(&mut parts[0].mesh).p[0] += Vec3::X;
    entry.compact(&parts, 0);
    assert!(matches!(&entry,history::Entry::Stroke{points,..} if points.len()==1));
    let redo = entry.swap(&mut parts, &mut idx, &mut vec![]);
    assert_eq!(parts[0].mesh.p[0], old);
    redo.swap(&mut parts, &mut idx, &mut vec![]);
    assert_eq!(parts[0].mesh.p[0], old + Vec3::X);
    let mut topology = history::Entry::Scene(parts.clone(), 0, vec![]);
    Arc::make_mut(&mut parts[0].mesh).refine(None);
    topology.compact(&parts, 0);
    assert!(matches!(topology, history::Entry::Scene(..)));
}
#[test]
fn refit_after_deformation() {
    let mut m = cube();
    let mut tree = Bvh::build(&m);
    m.transform(Mat4::from_translation(Vec3::X * 100.));
    tree.refit(&m);
    assert_eq!(
        tree.hit(&m, glam::vec3(100., 0., 25.), -Vec3::Z).unwrap().0,
        5.
    );
    assert!(tree.hit(&m, Vec3::Z * 25., -Vec3::Z).is_none());
}
#[test]
fn cancellation_and_progress() {
    let progress = std::sync::atomic::AtomicUsize::new(0);
    let m = cube();
    let cancel = AtomicBool::new(true);
    assert!(m
        .measure(&progress, &cancel)
        .iter()
        .all(|v| v.is_infinite()));
    assert_eq!(progress.load(Ordering::Relaxed), 0);
    cancel.store(false, Ordering::Relaxed);
    m.measure(&progress, &cancel);
    assert_eq!(progress.load(Ordering::Relaxed), m.f.len());
}
#[test]
fn stl_fixtures() {
    let Some(dir) = std::env::var_os("MESHBENCH_STL_FIXTURES") else {
        return;
    };
    let mut count = 0;
    let mut faces = 0;
    for file in std::fs::read_dir(dir).unwrap().flatten() {
        let path = file.path();
        if files::ext(&path) != "stl" {
            continue;
        }
        let objects = files::load(&path).unwrap_or_else(|e| panic!("{} {e}", path.display()));
        let m = &objects[0].mesh;
        let mut tree = Bvh::build(m);
        tree.refit(m);
        count += 1;
        faces += m.f.len();
    }
    assert!(count > 0);
    println!("Validated {count} imported STL files with {faces} faces");
}

#[test]
#[ignore = "Stress test with one million triangles"]
fn million_triangle_stl() {
    let mut mesh = Mesh::default();
    let sample = Mesh::vase();
    for i in 0..25 {
        let mut part = sample.clone();
        part.transform(Mat4::from_translation(glam::vec3(
            (i % 5) as f32 * 90.,
            (i / 5) as f32 * 90.,
            0.,
        )));
        mesh.append(&part);
    }
    let n = mesh.f.len();
    assert!(n >= 1_000_000);
    let path = std::env::temp_dir().join(format!("meshbench-large-{}.stl", std::process::id()));
    files::save(&path, &[Part::new("Test", mesh)]).unwrap();
    let parts = files::load(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    let m = &parts[0].mesh;
    assert_eq!(m.f.len(), n);
    let mut tree = Bvh::build(m);
    tree.refit(m);
    assert!(tree.hit(m, glam::vec3(0., 0., 110.), -Vec3::Z).is_some());
    println!("STL round trip and ray test passed for {n} triangles");
}

#[test]
#[ignore = "Requires a wgpu adapter"]
fn staged_edits() {
    let instance = wgpu::Instance::new(&Default::default());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, _q) =
        pollster::block_on(adapter.request_device(&Default::default(), None)).unwrap();
    let editor = || Editor::new(Gpu::new(&device, wgpu::TextureFormat::Rgba8Unorm));
    let mut demo = editor();
    demo.s.bed = Vec3::new(110., 125., 190.);
    demo.brush_options.detail = 2;
    demo.grid = false;
    let prefs = serde_json::to_vec(&demo.preferences()).unwrap();
    let mut restored = editor();
    restored.restore_preferences(serde_json::from_slice(&prefs).unwrap());
    assert_eq!(restored.s.bed, demo.s.bed);
    assert_eq!(restored.brush_options.detail, 2);
    assert!(!restored.grid);
    demo.duplicate();
    assert_eq!(demo.parts.len(), 2);
    let mut a = editor();
    let ctx = Context::default();
    let stage = |a: &mut Editor, name: &'static str| {
        a.start(name);
        for _ in 0..3000 {
            a.poll(&ctx);
            if a.job.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(a.studio.stage.is_some(), "{name} failed {}", a.message);
    };
    let mut obj = editor();
    obj.add(Part::new("Block", cube()));
    obj.selected.insert(0);
    for op in ["Separate faces", "Join visible", "Split shells"] {
        obj.start(op);
        for _ in 0..1000 {
            obj.poll(&ctx);
            if obj.job.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(
            obj.parts.len(),
            if op == "Join visible" { 1 } else { 2 },
            "{op} {}",
            obj.message
        );
    }
    for count in [1, 2, 1] {
        obj.undo(false);
        assert_eq!(obj.parts.len(), count);
    }
    assert_eq!(obj.parts[0].mesh.f, cube().f);
    assert_eq!(obj.parts[0].mesh.p, cube().p);
    let mut layout = editor();
    layout.add(Part::new("First", cube()));
    layout.duplicate();
    layout.duplicate();
    layout.edit_tab(6);
    let original = layout.parts.clone();
    let camera = layout.cam;
    stage(&mut layout, "Snap after");
    layout.discard();
    assert_eq!(layout.cam.at, camera.at);
    assert_eq!(layout.cam.span, camera.span);
    stage(&mut layout, "Fixed gaps");
    layout.apply();
    assert_ne!(layout.parts[2].mesh.p, original[2].mesh.p);
    layout.undo(false);
    for (p, q) in original.iter().zip(&layout.parts) {
        assert_eq!(p.mesh.p, q.mesh.p);
    }
    layout.choose("Print");
    stage(&mut layout, "Arrange");
    layout.apply();
    layout.undo(false);
    for (p, q) in original.iter().zip(&layout.parts) {
        assert_eq!(p.mesh.p, q.mesh.p);
    }
    let mut open = editor();
    let mut m = cube();
    m.f.remove(0);
    open.add(Part::new("Open", m));
    open.edit_tab(5);
    open.s.edge_length = 3.;
    stage(&mut open, "Remesh");
    assert_eq!(open.studio.stage.as_ref().unwrap().name, "Surface");
    assert!(open.shown().0[0].mesh.f.len() > 11);
    open.discard();
    assert_eq!(open.parts[0].mesh.f.len(), 11);
    stage(&mut open, "Surface");
    open.apply();
    assert!(open.parts[0].mesh.f.len() > 11);
    open.undo(false);
    assert_eq!(open.parts[0].mesh.f.len(), 11);
    let volume = |a: &Editor| {
        let (p, i) = a.shown();
        p[i].mesh.manifold().unwrap().volume().round()
    };
    a.add(Part::new("A", cube()));
    assert_eq!(a.parts.len(), 1);
    a.parts[0]
        .groups
        .insert("Saved".into(), Arc::new(vec![0, 1]));
    stage(&mut a, "Repair");
    a.discard();
    assert_eq!(a.parts[0].groups.len(), 1);
    a.edit_tab(0);
    a.studio.snap = true;
    a.studio.step = 2.;
    let rect = Rect::from_min_size(Pos2::ZERO, vec2(1200., 800.));
    let (origin, end) = a.handles(rect)[0];
    let movement = (end - origin).normalized() * 0.7 * rect.height() / a.cam.span;
    a.drag_handle(rect, end, movement, 0);
    assert_eq!(a.s.shift.x, 0.);
    a.drag_handle(rect, end, movement, 0);
    assert_eq!(a.s.shift.x, 2.);
    a.discard();
    a.choose("Select");
    a.selected = a.parts[0].mesh.region(0, true);
    stage(&mut a, "Extrude");
    assert_eq!(volume(&a), 10000.);
    a.discard();
    assert_eq!(a.selected.len(), 2);
    a.edit_tab(1);
    a.s.axis = 2;
    a.s.plane = 10.;
    stage(&mut a, "Plane cut");
    assert_eq!(volume(&a), 4000.);
    a.discard();
    assert_eq!(volume(&a), 8000.);
    stage(&mut a, "Plane cut");
    a.apply();
    assert_eq!(volume(&a), 4000.);
    a.undo(false);
    assert_eq!(a.parts[0].groups.len(), 1);
    assert_eq!(volume(&a), 8000.);
    a.edit_tab(1);
    a.s.both = true;
    let [origin, slide, tilt, spin] = a.control_points(rect);
    assert_eq!(a.handle_hit(rect, tilt), Some(1));
    a.drag_handle(rect, tilt, vec2(0., -54.), 1);
    a.drag_handle(rect, spin, vec2(60., 0.), 2);
    assert_eq!((a.s.tilt, a.s.spin), (27., 45.));
    a.drag_handle(rect, slide, (slide - origin).normalized() * 2., 0);
    a.s.plane = 12.;
    let (n, d) = a.s.equation(a.parts[0].mesh.center());
    assert_eq!(a.clip_plane(), n.extend(-d).to_array());
    stage(&mut a, "Plane cut");
    let preview = a.shown().0;
    assert_eq!(preview.len(), 2);
    assert!(!preview[1].visible);
    for (j, part) in preview.iter().enumerate() {
        assert!(part.mesh.edges().values().all(|e| e.0 == 2));
        assert!(part
            .mesh
            .p
            .iter()
            .all(|v| (v.dot(n) - d) * if j == 0 { 1. } else { -1. } > -0.001));
    }
    let total: f64 = preview.iter().map(|p| p.mesh.volume()).sum();
    assert!((total - 8000.).abs() < 0.02);
    a.apply();
    assert!(a.parts.iter().all(|p| p.visible));
    a.undo(false);
    assert_eq!(a.parts.len(), 1);
    assert_eq!(a.parts[0].groups.len(), 1);
    assert_eq!(volume(&a), 8000.);
    a.edit_tab(4);
    a.s.res = 32.;
    a.s.wall = 2.;
    stage(&mut a, "Hollow");
    assert!(a.studio.clip);
    assert!((3000.0..5000.0).contains(&volume(&a)));
    a.discard();
    let mut b = cube();
    b.transform(Mat4::from_translation(Vec3::X * 10.));
    a.add(Part::new("B", b));
    a.edit_tab(2);
    a.s.other = 0;
    a.s.keep_other = true;
    stage(&mut a, "Subtract");
    assert!(a.parts[0].visible);
    assert!(!a.shown().0[0].visible);
    a.apply();
    assert_eq!(a.parts.len(), 2);
    assert!(!a.parts[0].visible);
    a.undo(false);
    assert!(a.parts[0].visible);
    a.edit_tab(2);
    a.s.other = 0;
    a.s.keep_other = false;
    stage(&mut a, "Subtract");
    assert_eq!(a.parts.len(), 2);
    assert_eq!(volume(&a), 4000.);
    a.apply();
    assert_eq!(a.parts.len(), 1);
    a.undo(false);
    assert_eq!(a.parts.len(), 2);
    a.add(Part::new("Sphere", Mesh::primitive("Sphere", 20.)));
    a.edit_tab(3);
    let n = a.parts[a.index].mesh.f.len();
    stage(&mut a, "Reduce");
    assert!(a.shown().0[a.index].mesh.f.len() < n);
    a.discard();
    assert_eq!(a.parts[a.index].mesh.f.len(), n);
}

#[test]
#[ignore = "Requires a wgpu adapter"]
fn floating_tools_grow_after_short_panel() {
    let instance = wgpu::Instance::new(&Default::default());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, _q) =
        pollster::block_on(adapter.request_device(&Default::default(), None)).unwrap();
    let mut app = Editor::new(Gpu::new(&device, wgpu::TextureFormat::Rgba8Unorm));
    let ctx = Context::default();
    let height = |app: &mut Editor| {
        for _ in 0..5 {
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1320., 808.))),
                    ..Default::default()
                },
                |ctx| app.ui(ctx),
            );
        }
        ctx.memory(|m| m.area_rect(Id::new("tool window")).unwrap().height())
    };
    app.edit_tab(2);
    let short = height(&mut app);
    app.edit_tab(4);
    let hollow = height(&mut app);
    assert!(
        hollow > short && hollow > 320.,
        "short={short} hollow={hollow}"
    );
}

#[test]
fn region_and_extrusion() {
    let mut m = cube();
    let top = (0..m.f.len()).find(|&i| m.normal(i).z > 0.).unwrap();
    let patch = m.region(top, true);
    assert_eq!(patch.len(), 2);
    let result = m.extrude(&patch, 5.).unwrap();
    assert_eq!(result.manifold().unwrap().volume().round(), 10000.);
    assert_eq!(result.bounds().1.z, 25.);
    assert!(result.edges().values().all(|(n, _)| *n == 2));
    assert!(m.extrude(&m.region(top, false), 5.).is_err());
    assert!(m.extrude(&patch, 0.).is_err());
    let mut second = cube();
    second.transform(Mat4::from_translation(Vec3::X * 40.));
    m.append(&second);
    assert_eq!(m.region(top, false).len(), 12);
    assert_eq!(
        m.extrude(&patch, 5.)
            .unwrap()
            .manifold()
            .unwrap()
            .volume()
            .round(),
        18000.
    );
}

#[test]
fn mirrored_brush_blends_and_respects_back_faces() {
    let mut mesh = Mesh {
        p: vec![Vec3::X, -Vec3::X, Vec3::ZERO],
        f: vec![],
    };
    let options = BrushOptions {
        mirror: 1,
        hardness: 0.7,
        ..Default::default()
    };
    mesh.sculpt(
        Vec3::X,
        Vec3::Z,
        2.,
        1.,
        "Draw",
        false,
        &options,
        Vec3::ZERO,
    );
    for v in mesh.p {
        assert!((v.z - 0.32).abs() < 1e-5);
    }
    let mut mesh = cube();
    mesh.refine(None);
    let original = mesh.p.clone();
    mesh.sculpt(
        Vec3::Z * 20.,
        Vec3::Z,
        30.,
        0.1,
        "Draw",
        false,
        &BrushOptions {
            front_only: true,
            ..Default::default()
        },
        Vec3::ZERO,
    );
    assert!(mesh
        .p
        .iter()
        .zip(&original)
        .all(|(after, before)| before.z != 0. || after == before));
    assert!(mesh.bounds().1.z > 20.);
}
#[test]
fn adaptive_detail_and_brush_shapes() {
    let mut previous = 0;
    for detail in 0..3 {
        let mut m = cube();
        let center = m.center();
        m.sculpt(
            Vec3::Z * 20.,
            Vec3::Z,
            16.,
            0.2,
            "Crease",
            true,
            &BrushOptions {
                detail,
                ..Default::default()
            },
            center,
        );
        assert!(
            m.f.len() > previous,
            "detail {detail} yielded {} after {previous}",
            m.f.len()
        );
        assert!(m.volume() < 8000.);
        assert!(m.manifold().is_ok());
        assert!(m.edges().values().all(|(count, _)| *count == 2));
        previous = m.f.len();
    }
    let mut m = Mesh {
        p: vec![Vec3::X],
        f: vec![],
    };
    m.sculpt(
        Vec3::ZERO,
        Vec3::Z,
        2.,
        1.,
        "Pinch",
        false,
        &BrushOptions::default(),
        Vec3::ZERO,
    );
    assert!(m.p[0].x < 1. && m.p[0].z == 0.);
}

#[test]
fn bridge_pair_and_repair_winding() {
    let mut m = cube();
    let mut second = cube();
    second.transform(Mat4::from_translation(Vec3::Z * 30.));
    m.append(&second);
    let sel: HashSet<_> = (0..m.f.len())
        .filter(|&i| m.tri(i).iter().all(|v| v.z == 20.) || m.tri(i).iter().all(|v| v.z == 30.))
        .collect();
    assert_eq!(sel.len(), 4);
    let result = m.bridge(&sel).unwrap();
    assert_eq!(result.manifold().unwrap().volume().round(), 20000.);
    assert!(result.edges().values().all(|e| e.0 == 2));
    let holes = m.subset(&sel, false);
    assert_eq!(holes.bridge(&HashSet::new()).unwrap().f, result.f);
    assert!(cube().bridge(&HashSet::new()).is_err());
    let mut bad = cube();
    bad.f[3].swap(0, 1);
    bad.f.push(bad.f[0]);
    bad.repair();
    assert_eq!(bad.manifold().unwrap().volume().round(), 8000.);
}
#[test]
fn group_remapping_and_compatibility() {
    let mut part = Part::new("example", cube());
    let mut old = serde_json::to_value(&part).unwrap();
    old.as_object_mut().unwrap().remove("groups");
    assert!(serde_json::from_value::<Part>(old)
        .unwrap()
        .groups
        .is_empty());
    part.groups.insert("rim".into(), Arc::new(vec![1, 3, 4, 8]));
    part.remap_removed(&HashSet::from([0, 3, 5]));
    assert_eq!(*part.groups["rim"], vec![0, 2, 5]);
}

#[test]
fn print_layers_and_mass() {
    let m = cube();
    let ring = printing::section_at(&m, 10.);
    let perimeter: f32 = ring.iter().map(|[a, b]| a.distance(*b)).sum();
    assert!((perimeter - 80.).abs() < 0.001);
    assert!(printing::section_at(&m, 21.).is_empty());
    let (grams, metres) = printing::filament(m.volume(), 1.24, 1.75);
    assert!((grams - 9.92).abs() < 0.001 && (metres - 3.326).abs() < 0.01);
}
#[test]
fn custom_plate_is_atomic_and_rotates() {
    let mut long = cube();
    long.transform(Mat4::from_scale(Vec3::new(2., 1., 1.)));
    let mut parts = vec![Part::new("long", long), Part::new("extra", cube())];
    let original = parts[0].mesh.clone();
    let bed = Vec3::new(21., 42., 30.);
    assert!(printing::pack(&mut parts, bed, 3.).is_err());
    assert!(Arc::ptr_eq(&original, &parts[0].mesh));
    parts[1].visible = false;
    printing::pack(&mut parts, bed, 3.).unwrap();
    let (l, h) = parts[0].mesh.bounds();
    assert_eq!(h - l, Vec3::new(20., 40., 20.));
    assert_eq!(l, Vec3::new(-10., -20., 0.));
    let mut m = (*original).clone();
    printing::orient_for_bed(&mut m, bed, 45.).unwrap();
    assert!(m.bounds().0.z.abs() < 0.001);
    assert!(printing::orient_for_bed(&mut m, Vec3::splat(5.), 45.).is_err());
}
#[test]
fn forked_posts_share_a_trunk() {
    let mut model = cube();
    model.transform(Mat4::from_translation(Vec3::Z * 30.));
    let straight = model.supports(5., 0.5, 45., false).unwrap();
    let fork = model.supports(5., 0.5, 45., true).unwrap();
    assert!(fork.volume() > 0. && fork.volume() < straight.volume());
    assert!(fork.bounds().0.z.abs() < 0.001);
    assert!(fork.edges().values().all(|e| e.0 == 2));
}

#[test]
#[ignore = "Requires a wgpu adapter"]
fn compute_brush_parity() {
    let instance = wgpu::Instance::new(&Default::default());
    let ad = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(ad.request_device(&Default::default(), None)).unwrap();
    let engine = Arc::new(compute::Compute::new(&device, &queue));
    for mode in ["Draw", "Inflate", "Flatten", "Pinch", "Crease", "Smooth"] {
        for front in [false, true] {
            let mut cpu = Mesh::primitive("Sphere", 20.);
            let mut gpu = cpu.clone();
            let mut options = BrushOptions {
                front_only: front,
                mirror: 1,
                hardness: 0.25,
                ..Default::default()
            };
            let run = |m: &mut Mesh, opt: &BrushOptions| {
                m.sculpt(
                    Vec3::new(3., 0., 19.),
                    Vec3::Z,
                    8.,
                    -0.4,
                    mode,
                    false,
                    opt,
                    Vec3::Z * 10.,
                )
            };
            assert!(!run(&mut cpu, &options).0);
            options.compute = Some(engine.clone());
            assert!(run(&mut gpu, &options).0, "{mode} used CPU");
            for (a, b) in cpu.p.iter().zip(gpu.p) {
                assert!(a.distance(b) < 0.00002, "{mode} {a} {b}");
            }
        }
    }
}

#[test]
fn indexed_selection_matches_scan() {
    let m = Mesh::vase();
    let tree = Bvh::build(&m);
    let pos = m.p[0];
    let mut ids = Vec::new();
    tree.near(pos, 5., &mut ids);
    assert!(ids.len() < m.f.len() / 2);
    let within = |i: &usize| {
        let [a, b, c] = m.tri(*i);
        ((a + b + c) / 3.).distance(pos) < 5.
    };
    ids.retain(within);
    ids.sort_unstable();
    assert_eq!(ids, (0..m.f.len()).filter(within).collect::<Vec<_>>());
}
#[test]
fn error_limited_reduction() {
    let mut coarse = Mesh::primitive("Sphere", 40.);
    let mut fine = coarse.clone();
    coarse.simplify(0.1, Some(2.)).unwrap();
    fine.simplify(0.1, Some(0.001)).unwrap();
    assert!(fine.f.len() > coarse.f.len());
    assert!(fine.manifold().is_ok());
}

#[test]
fn sparse_roof_draw() {
    let mut m = Mesh::primitive("Cube", 2150.);
    let p = Vec3::new(333., 115., 2150.);
    let draw = |m: &mut Mesh, adaptive| {
        m.sculpt(
            p,
            Vec3::Z,
            10.,
            0.5,
            "Draw",
            adaptive,
            &BrushOptions::default(),
            Vec3::ZERO,
        )
    };
    assert_eq!(draw(&mut m, false), (false, 0));
    assert!(draw(&mut m, true).1 > 0);
    assert!(m.bounds().1.z > 2150.35);
    assert!(m.manifold().is_ok());
}

#[test]
fn sized_repair_and_boolean_retry() {
    let mut open = cube();
    open.f.remove(0);
    assert!(open.boolean_input(false, "Test").is_err());
    let mut keep = open.clone();
    keep.repair_limited(5.);
    assert!(keep.manifold().is_err());
    let mut closed = open.clone();
    closed.repair_limited(30.);
    assert_eq!(closed.manifold().unwrap().volume().round(), 8000.);
    assert_eq!(
        open.boolean_input(true, "Test").unwrap().volume().round(),
        8000.
    );
    assert_eq!(open.f.len(), 11);
}
#[test]
fn remesh_preserves_block_and_checks_budget() {
    let m = cube();
    let dense = m.remesh(3.).unwrap();
    assert!(dense.f.len() > m.f.len());
    assert_eq!(dense.manifold().unwrap().volume().round(), 8000.);
    assert!(dense.edges().values().all(|e| e.0 == 2));
    assert!(m.remesh(0.001).is_err());
    assert!(Mesh::primitive("Cube", 2150.).remesh(35.).unwrap().f.len() > 10000);
}

#[test]
fn indexed_mirrored_deformation_matches_full_mesh() {
    let original = Mesh::vase();
    let tree = Bvh::build(&original);
    let center = original.center();
    for kind in ["Draw", "Flatten", "Pinch", "Crease"] {
        let mut full = original.clone();
        let mut indexed = original.clone();
        let options = BrushOptions {
            mirror: 1,
            ..Default::default()
        };
        let p = original.p[440] + Vec3::Z * 0.3;
        let expected = full.sculpt(p, Vec3::Z, 4., 0.6, kind, false, &options, center);
        assert!(expected.1 > 0);
        assert_eq!(
            expected,
            indexed.sculpt_indexed(&tree, p, Vec3::Z, 4., 0.6, kind, false, &options, center)
        );
        assert_eq!(full.p, indexed.p);
    }
}

#[test]
fn open_roof_refinement() {
    let r = 1075.;
    let mut roof = Mesh::default();
    roof.p.push(Vec3::ZERO);
    for i in 0..32 {
        let a = i as f32 * std::f32::consts::TAU / 32.;
        roof.p.push(Vec3::new(r * a.cos(), r * a.sin(), 0.));
        roof.f.push([0, i + 1, (i + 1) % 32 + 1]);
    }
    let area = |m: &Mesh| {
        (0..m.f.len())
            .map(|i| m.normal(i).z as f64 * 0.5)
            .sum::<f64>()
    };
    let c = AtomicBool::new(false);
    assert!(roof.manifold().is_err());
    let mut out = roof.surface_refine(35.8, &c).unwrap();
    assert!((area(&roof) - area(&out)).abs() < area(&roof) * 1e-5);
    let mut border = 0.;
    for ([a, b], (uses, _)) in out.edges() {
        let d = out.p[a as usize].distance(out.p[b as usize]);
        assert!(d <= 35.8);
        assert!(uses <= 2);
        if uses == 1 {
            border += d;
        }
    }
    assert!((border - 32. * roof.p[1].distance(roof.p[2])).abs() < 1.);
    assert!(
        out.sculpt(
            Vec3::new(300., 125., 0.),
            Vec3::Z,
            100.,
            0.75,
            "Draw",
            false,
            &BrushOptions::default(),
            Vec3::ZERO
        )
        .1 > 0
    );
    assert!(out.bounds().1.z > 5.);
    assert!(roof.surface_refine(35.8, &AtomicBool::new(true)).is_err());
}

#[test]
fn shared_nonmanifold_junction() {
    let mesh = Mesh {
        p: vec![Vec3::ZERO, Vec3::X * 2., Vec3::Y, -Vec3::Y, Vec3::Z],
        f: vec![[0, 1, 2], [1, 0, 3], [0, 1, 4]],
    };
    let out = mesh.surface_refine(1.5, &AtomicBool::new(false)).unwrap();
    assert_eq!(out.p.iter().filter(|&&p| p == Vec3::X).count(), 1);
    assert_eq!(out.edges().values().filter(|e| e.0 == 3).count(), 2);
}

#[test]
#[ignore = "Requires a wgpu adapter"]
fn workspace_measure_focus_and_manage() {
    let instance = wgpu::Instance::new(&Default::default());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, _q) =
        pollster::block_on(adapter.request_device(&Default::default(), None)).unwrap();
    let mut a = Editor::new(Gpu::new(&device, wgpu::TextureFormat::Rgba8Unorm));
    a.add(Part::new("Back", cube()));
    let mut front = cube();
    front.transform(Mat4::from_translation(-Vec3::Y * 30.));
    a.add(Part::new("Front", front));
    a.index = 0;
    a.cam = Camera {
        at: Vec3::Z * 10.,
        yaw: 0.,
        tilt: 0.,
        span: 100.,
        ortho: false,
    };
    let rect = Rect::from_min_size(Pos2::ZERO, vec2(1408., 880.));
    for ortho in [false, true] {
        a.cam.ortho = ortho;
        a.choose("Measure");
        for x in [-6., 6.] {
            let world = Vec3::new(x, -40., 8.);
            let pos = a.cam.screen(rect, world);
            let (id, v) = a.pick_visible(rect, pos, false).unwrap();
            assert_eq!(id, 1);
            assert!(v.distance(world) < 0.01);
            let (_, snap) = a.pick_visible(rect, pos, true).unwrap();
            assert!(a.parts[1].mesh.p.contains(&snap));
            a.viewport_click(rect, pos, false);
        }
        let pts = &a.workspace.points;
        assert_eq!(pts.len(), 2);
        assert!((pts[0].distance(pts[1]) - 12.).abs() < 0.01);
        a.viewport_click(rect, rect.center(), false);
        assert_eq!(a.workspace.points.len(), 1);
        assert_eq!(a.index, 0);
        a.choose("");
    }
    a.viewport_click(rect, rect.center(), true);
    assert_eq!(a.index, 1);
    assert_eq!(a.cam.at, a.parts[1].mesh.center());
    a.rename_object("  Foreground  ");
    assert_eq!(a.parts[1].name, "Foreground");
    a.undo(false);
    assert_eq!(a.parts[1].name, "Front");
    a.index = 0;
    a.set_visibility(true);
    assert!(!a.parts[1].visible);
    assert_eq!(a.pick_visible(rect, rect.center(), false).unwrap().0, 0);
    a.undo(false);
    assert!(a.parts[1].visible);
    a.edit_tab(0);
    let target = Vec3::new(42.125, -91., 15.);
    a.s.shift = target - a.parts[0].mesh.center();
    a.preview();
    a.apply();
    assert_eq!(a.parts[0].mesh.center(), target);
}

#[test]
fn invalid_save_preserves_project() {
    let path = std::env::temp_dir().join(format!("saved-{}.mb3", std::process::id()));
    files::save(&path, &[Part::new("Safe", cube())]).unwrap();
    let mut bad = cube();
    bad.p[0].x = f32::NAN;
    assert!(files::save(&path, &[Part::new("Bad", bad)]).is_err());
    assert_eq!(files::load(&path).unwrap()[0].name, "Safe");
    std::fs::remove_file(path).unwrap();
}
#[test]
fn stale_temp_does_not_block_save() {
    let path = std::env::temp_dir().join(format!("stale-{}.mb3", std::process::id()));
    let stale = path.with_extension(format!("mbtmp-{}", std::process::id()));
    std::fs::write(&stale, b"old").unwrap();
    files::save(&path, &[Part::new("Fresh", cube())]).unwrap();
    assert_eq!(std::fs::read(&stale).unwrap(), b"old");
    assert_eq!(files::load(&path).unwrap()[0].name, "Fresh");
    std::fs::remove_file(stale).unwrap();
    std::fs::remove_file(path).unwrap();
}
#[test]
fn isolated_hole_beside_branching_rim() {
    let mut m = cube();
    m.f.pop();
    let mut beam = cube();
    for p in &mut beam.p {
        p.x = 40. + p.x * 0.01;
    }
    m.append(&beam);
    let j = m.p.len() as u32;
    m.p.extend([Vec3::ZERO, Vec3::X, Vec3::Y, -Vec3::X, -Vec3::Y].map(|v| v + Vec3::splat(75.)));
    m.f.extend([[j, j + 1, j + 2], [j, j + 3, j + 4]]);
    let open = |m: &Mesh| m.edges().values().filter(|e| e.0 == 1).count();
    assert_eq!(open(&m), 9);
    m.repair();
    assert_eq!(open(&m), 6);
    assert_eq!(m.p.iter().filter(|p| (p.x - 40.).abs() < 0.2).count(), 8);
}

#[test]
#[ignore = "Requires a wgpu adapter"]
fn bookmarks_legacy_and_undo() {
    let instance = wgpu::Instance::new(&Default::default());
    let ad = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, _q) = pollster::block_on(ad.request_device(&Default::default(), None)).unwrap();
    let mut app = Editor::new(Gpu::new(&device, wgpu::TextureFormat::Rgba8Unorm));
    app.add(Part::new("Block", cube()));
    let path = std::env::temp_dir().join(format!("mb-book-{}.mb3", std::process::id()));
    app.file("Save project", path.clone()).unwrap();
    assert_eq!(std::fs::read(&path).unwrap()[0], b'[');
    app.cam.ortho = true;
    app.cam.span = 67.;
    app.workspace.draft = "Top".into();
    app.pin(None);
    assert!(app.edited);
    app.file("Import", path.clone()).unwrap();
    assert!(app.book.is_empty());
    app.undo(false);
    assert_eq!(app.book[0].name, "Top");
    app.cam.ortho = false;
    let pair = [Vec3::ZERO, Vec3::Y * 12.];
    app.pin(Some(pair));
    app.undo(false);
    assert_eq!(app.book.len(), 1);
    app.undo(true);
    app.file("Save project", path.clone()).unwrap();
    app.book.clear();
    app.file("Import", path.clone()).unwrap();
    app.recall(1);
    assert_eq!(app.workspace.points, pair);
    assert!(!app.cam.ortho);
    app.cam.span = 13.;
    app.recall(0);
    assert!(app.workspace.points.is_empty() && app.cam.ortho);
    assert_eq!(app.cam.span, 67.);
    assert!(!app.edited);
    std::fs::remove_file(path).unwrap();
}
#[test]
fn invalid_camera_rejected() {
    let path = std::env::temp_dir().join(format!("invalid-book-{}.mb3", std::process::id()));
    std::fs::write(&path,r#"{"parts":[],"bookmarks":[{"name":"Bad","camera":{"at":[0,0,0],"yaw":0,"tilt":0,"span":0,"ortho":false},"pair":null}]}"#).unwrap();
    assert!(files::open_scene(&path).is_err());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn scrape_and_polish_sidedness() {
    for height in [-0.2, 0.2] {
        for kind in ["Scrape", "Polish"] {
            let mut mesh = Mesh {
                p: vec![Vec3::Z * height, Vec3::X, Vec3::Y, -Vec3::X, -Vec3::Y],
                f: vec![[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 1]],
            };
            let at = mesh.p[0];
            mesh.sculpt(
                at,
                Vec3::Z,
                0.9,
                1.,
                kind,
                false,
                &BrushOptions::default(),
                Vec3::ZERO,
            );
            if kind == "Scrape" && height < 0. {
                assert_eq!(mesh.p[0], at)
            } else {
                assert!(mesh.p[0].z.abs() < height.abs());
            }
            assert_eq!(mesh.p[1], Vec3::X);
        }
    }
}

#[test]
fn brush_refines_sparse_centre_and_mirror() {
    let mut m = Mesh::primitive("Cube", 2150.);
    let center = m.center();
    let at = Vec3::new(330., 111., 2150.);
    let opt = BrushOptions {
        mirror: 1,
        detail: 1,
        ..Default::default()
    };
    m.refine_dab(at, 10., &opt, center);
    for x in [330., -330.] {
        let p = Vec3::new(x, 111., 2150.);
        assert!(m.p.iter().filter(|v| v.distance(p) < 10.).count() > 25);
    }
    assert!(m.manifold().is_ok());
}

#[test]
fn joined_shells_groups_and_hidden_objects() {
    let mut a = Part::new("A", cube());
    a.groups.insert("Rim".into(), Arc::new(vec![0, 2]));
    let mut b = a.clone();
    b.name = "B".into();
    let mut hidden = a.clone();
    hidden.visible = false;
    let JobResult::Scene(parts, i) = objects::join(vec![b, hidden, a], 2).unwrap() else {
        panic!()
    };
    assert_eq!(i, 1);
    assert!(!parts[0].visible);
    assert_eq!(parts[1].mesh.f.len(), 24);
    assert_eq!(*parts[1].groups["Rim (2)"], vec![12, 14]);
    let JobResult::Scene(p, j) = objects::divide(parts, i, None).unwrap() else {
        panic!()
    };
    assert_eq!(j, 1);
    assert_eq!(p.len(), 3);
    assert_eq!(*p[2].groups["Rim (2)"], vec![0, 2]);
    assert_eq!(*p[1].groups["Rim"], vec![0, 2]);
    assert!(p.iter().all(|part| part.mesh.manifold().is_ok()));
}
#[test]
fn split_open_corner_and_separate() {
    let mut m = cube();
    m.f = vec![[0, 1, 2], [2, 3, 4], [4, 3, 5]];
    let mut a = Part::new("Open", m);
    a.groups.insert("Both".into(), Arc::new(vec![0, 2]));
    let JobResult::Scene(p, _) = objects::divide(vec![a.clone()], 0, None).unwrap() else {
        panic!()
    };
    assert_eq!(p.len(), 2);
    assert_eq!(p[0].mesh.f.len(), 2);
    assert_eq!(*p[0].groups["Both"], vec![1]);
    let JobResult::Scene(p, i) = objects::divide(vec![a], 0, Some(&HashSet::from([0, 1]))).unwrap()
    else {
        panic!()
    };
    assert_eq!(i, 1);
    assert_eq!(p[0].name, "Open");
    assert_eq!(p[1].mesh.f.len(), 2);
    assert!(p.iter().all(|o| *o.groups["Both"] == vec![0]));
}
#[test]
fn segmented_extrusion() {
    let m = cube();
    for axis in 1..=3 {
        for sign in [-1., 1.] {
            let f = (0..m.f.len())
                .find(|&i| m.normal(i)[axis - 1] * sign > 0.)
                .unwrap();
            let patch = m.region(f, true);
            let result = m.extrude_steps(&patch, 5., axis, 4).unwrap();
            assert_eq!(result.f.len(), 44);
            assert_eq!(result.manifold().unwrap().volume().round(), 10000.);
            assert!(result.edges().values().all(|(n, _)| *n == 2));
            assert!(m.extrude_steps(&patch, 5., axis % 3 + 1, 4).is_err());
        }
    }
}

#[test]
#[ignore = "Requires a wgpu adapter"]
fn oblique_offset_reverse_and_missed_cut() {
    let instance = wgpu::Instance::new(&Default::default());
    let ad = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, _q) = pollster::block_on(ad.request_device(&Default::default(), None)).unwrap();
    let mut a = Editor::new(Gpu::new(&device, wgpu::TextureFormat::Rgba8Unorm));
    let mut m = cube();
    m.transform(Mat4::from_translation(Vec3::new(120., -25., 30.)));
    for axis in 0..3 {
        a.s.axis = axis;
        a.s.tilt = -42.;
        a.s.spin = 65.;
        a.s.plane = m.center()[axis] + 3.;
        a.s.both = true;
        a.s.reverse = false;
        let (x, y) = a.s.cut(&m).unwrap();
        a.s.reverse = true;
        a.s.both = false;
        let (rev, other) = a.s.cut(&m).unwrap();
        assert!(other.is_none());
        assert!(x.volume() < 4000.);
        assert!((rev.volume() - y.unwrap().volume()).abs() < 0.05);
        a.s.both = true;
        a.s.plane += 100.;
        assert!(a.s.cut(&m).is_err());
    }
}
