# MeshBench roadmap

## 0.3 — stability
Local checkpoints and recovery, diagnostics, selective undo storage and package regression tests. Follow up with profiling on large meshes and interruptible native operations.

## 0.4 — interaction
Orientation cube, floating tools, rotation and scale handles, live cutting planes, staged geometry previews, context menus and lighting.

## 0.5 — geometry
0.5.0 adds flat face and shell selection, outward patch extrusion, bounding box alignment and incremental move snapping.

0.5.1 adds pinch, crease, variable hardness, mirrored strokes, normal filtering and adaptive local subdivision.

0.5.2 adds persistent named face groups, matching-rim bridges, winding correction and repair previews.

Remaining geometry work includes adaptive edge collapse, remeshing, unequal-rim bridging and more robust handling of self-intersections and booleans.

## 0.6 — printing
0.6.0 adds configurable bed presets, packing and orientation, experimental paired branches, thickness heatmaps, cross-section previews and solid-fill material estimates. Follow up with persistent custom profiles, multi-object clearance checks and support interfaces.

## 0.7 — performance and preferences
Optional GPU brush deformation with CPU fallback, indexed brush selection, selection outlines, persistent preferences and error-limited reduction. Follow up with hardware benchmarks, fewer GPU transfers and large-project profiling.

## 0.8 — surface editing
Target-length refinement for closed solids, size-limited hole filling, optional Boolean input repair and retention of the second operand. Spatially filtered deformation for four brushes and reduced temporary mesh allocation. Follow up with hardware measurements and handling of self-intersecting inputs.

## 0.9 — measurement and positioning
Two-point measurements, vertex snapping, orthographic scale bar, absolute positioning, viewport picking, focus, isolation and object renaming. Follow up with saved annotations and hardware compatibility testing.

## 1.0 — release
Stress testing and benchmarks, user manual, signed packages and an optional user-initiated update check. Preserve offline operation and avoid telemetry.

## After 1.0

* 1.1 — Show problematic edges and explain failed repairs. Test thin beams,
  open roofs and disconnected shells before expanding repair options.
* 1.2 — Explore persistent measurements and named views with project
  compatibility tests. Preserve the ability to load 1.0 MB3 scenes.
* Release engineering — Verify maintainer signatures on a signing host,
  test NVIDIA and Mesa drivers and retain the 22.04 ABI checks.
