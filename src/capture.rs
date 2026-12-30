use super::*;
pub fn run(args: &[PathBuf]) {
    use wgpu::*;
    let instance = Instance::new(&InstanceDescriptor::default());
    let ad = pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default()))
        .expect("graphics adapter");
    eprintln!("{:?}", ad.get_info());
    let (d, q) = pollster::block_on(ad.request_device(&DeviceDescriptor::default(), None)).unwrap();
    let format = TextureFormat::Rgba8Unorm;
    let ctx = eg::Context::default();
    let mut app = Editor::new(Gpu::new(&d, format));
    let info = ad.get_info();
    app.studio.adapter = format!("{}  ·  {:?}", info.name, info.backend);
    if let Some(t) = args.get(1) {
        if t.as_os_str() == "Measure" {
            app.choose("Measure");
            let rect = eg::Rect::from_min_max(eg::pos2(78., 36.), eg::pos2(1408., 846.));
            for pos in [eg::pos2(620., 520.), eg::pos2(840., 365.)] {
                app.viewport_click(rect, pos, false);
            }
            if args.get(2).and_then(|v| v.to_str()) == Some("bookmarks") {
                app.workspace.draft = "Vase width".into();
                app.pin(app.workspace.points.as_slice().try_into().ok());
                app.pin(None);
            }
        }
        if let Some(&name) = TOOLS.iter().find(|&&tool| t.as_os_str() == tool) {
            app.choose(name);
            if name == "Select" && args.get(2).and_then(|v| v.to_str()) == Some("lasso") {
                app.studio.selection_mode = 4;
                let r = eg::Rect::from_min_max(eg::pos2(78., 36.), eg::pos2(1408., 846.));
                app.select_area(
                    r,
                    &[
                        eg::pos2(450., 100.),
                        eg::pos2(970., 100.),
                        eg::pos2(920., 330.),
                        eg::pos2(510., 360.),
                    ],
                );
                app.parts[0].groups.insert(
                    "Vase rim".into(),
                    Arc::new(app.selected.iter().copied().collect()),
                );
            }
            if name == "Select" && args.get(2).and_then(|s| s.to_str()) == Some("patch") {
                let m = &app.parts[0].mesh;
                app.selected = (0..m.f.len()).filter(|&i| m.tri(i)[0].z > 45.).collect();
            }
            if name == "Print" {
                app.print_view.tab = match args.get(2).and_then(|s| s.to_str()) {
                    Some("layers") => 2,
                    Some("material") => 3,
                    Some("supports") => 1,
                    _ => 0,
                };
            }
            if name == "Edit" {
                match args.get(2).and_then(|s| s.to_str()) {
                    Some("align") => {
                        app.duplicate();
                        app.duplicate();
                        app.fit();
                        app.edit_tab(6);
                    }
                    Some("repair") => app.edit_tab(5),
                    Some("cut") => app.edit_tab(1),
                    Some("angled") => {
                        app.s.axis = 2;
                        app.edit_tab(1);
                        app.s.tilt = 28.;
                        app.s.spin = 35.;
                        app.s.both = true;
                    }
                    Some("rotate") => app.studio.mode = 1,
                    Some("reduce") => app.edit_tab(3),
                    Some("hollow") => app.edit_tab(4),
                    _ => {}
                }
            }
        }
    }
    let size = Extent3d {
        width: 1408,
        height: 880,
        depth_or_array_layers: 1,
    };
    let tex = |format| {
        d.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    };
    let target = tex(format);
    let view = target.create_view(&Default::default());
    let depth = tex(TextureFormat::Depth32Float).create_view(&Default::default());
    let mut renderer =
        egui_wgpu::Renderer::new(&d, format, Some(TextureFormat::Depth32Float), 1, false);
    let screen = egui_wgpu::ScreenDescriptor {
        size_in_pixels: [size.width, size.height],
        pixels_per_point: 1.,
    };
    for frame in 0..4 {
        let output = ctx.run(
            eg::RawInput {
                time: Some(frame as f64 * 0.3),
                screen_rect: Some(eg::Rect::from_min_size(
                    eg::Pos2::ZERO,
                    eg::vec2(size.width as f32, size.height as f32),
                )),
                ..Default::default()
            },
            |c| app.ui(c),
        );
        for (id, delta) in output.textures_delta.set {
            renderer.update_texture(&d, &q, id, &delta)
        }
        let jobs = ctx.tessellate(output.shapes, 1.);
        let mut enc = d.create_command_encoder(&Default::default());
        let cmd = renderer.update_buffers(&d, &q, &mut enc, &jobs, &screen);
        let mut pass = enc
            .begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(wgpu::Color::WHITE),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            })
            .forget_lifetime();
        renderer.render(&mut pass, &jobs, &screen);
        drop(pass);
        q.submit(cmd.into_iter().chain(Some(enc.finish())));
    }
    let mut enc = d.create_command_encoder(&Default::default());
    let buf = d.create_buffer(&BufferDescriptor {
        label: None,
        size: (size.width * size.height * 4) as u64,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    enc.copy_texture_to_buffer(
        target.as_image_copy(),
        TexelCopyBufferInfo {
            buffer: &buf,
            layout: TexelCopyBufferLayout {
                bytes_per_row: Some(size.width * 4),
                ..Default::default()
            },
        },
        size,
    );
    q.submit(Some(enc.finish()));
    buf.slice(..).map_async(MapMode::Read, |r| r.unwrap());
    d.poll(Maintain::Wait);
    let mut png = png::Encoder::new(
        std::fs::File::create(&args[0]).unwrap(),
        size.width,
        size.height,
    );
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()
        .unwrap()
        .write_image_data(&buf.slice(..).get_mapped_range())
        .unwrap();
}
