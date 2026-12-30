# MeshBench Rust 1.7.0

A native Linux triangle editor with an egui desktop interface, a wgpu depth-buffered viewport and Manifold solid operations. This independent project does not read Autodesk .mix files. It can coexist with the earlier Python MeshBench. No Python, cloud service, or Rust toolchain is needed to run the release.

# MeshBench 1.7.0 for Linux x86-64

MeshBench 1.7 adds Edit > Align, bounding-box snapping, fixed and equal gaps and group centring. Print > Bed previews automatic placement with optional quarter turns and edge margins.

MeshBench 1.6 adds angled plane cuts. Tilt and spin the plane, slide it from the object centre and inspect both capped halves before applying.

MeshBench 1.5 adds Separate faces in Select, Join visible and Split shells in the Object Browser, plus axis and wall segment controls for outward extrusion.

MeshBench 1.4 adds Rectangle and Lasso selection, optional Select through, edge-based Grow and Shrink, and named group combination and renaming. Press S to start.

MeshBench 1.3 adds Grab, Move, Scrape and Polish to Sculpt. Adaptive refinement now continues past the first nearby vertex on broad faces. The new brushes run on the CPU and support mirroring.

Press M to save and recall named views and fixed measurements. Bookmarks are included in recovery checkpoints and MB3 saves. Keep a separate copy before adding bookmarks if you also use older versions. Projects without bookmarks retain the original file format.

## Install

Place the file in ~/Applications. From that directory run

    chmod +x MeshBench-1.7.0-x86_64.AppImage
    ./MeshBench-1.7.0-x86_64.AppImage --install-desktop

Use the actual downloaded filename if a suffix was added. Start MeshBench
from the application menu. Use --manual for the guide, --self-test for
diagnostics and --remove-desktop before removing the file.

## Compatibility and limitations

Targets Ubuntu and Pop!_OS 22.04 x86-64 or compatible systems. Vulkan is
recommended. RC3 passed the self-test on a GTX 1070 with NVIDIA 580.196.11.
The AppImage is unsigned. Checksums detect file changes but cannot establish
publisher identity. Signing support is documented in README.md.

Save projects as MB3. Autodesk MIX files, textures and printer control are
unsupported. Inspect repairs and sampled hollow walls before printing.
## 1.0.0-rc.3 — Linux compatibility

Rebuilt for systems without CXXABI_1.3.15. Packaging now checks the required C++ ABI, GLIBCXX and glibc versions before creating either package.

## 1.0.0-rc.2 — offline diagnostics

From the folder containing the executable AppImage, run

    ./MeshBench-1.7.0-x86_64.AppImage --self-test

If FUSE is unavailable, put `--appimage-extract-and-run` before `--self-test`. The Debian command is `meshbench-rs --self-test`.

The check writes a temporary vase checkpoint, compares every vertex and triangle after reload, checks STL triangle counts and renders a Measure view. It prints the adapter, timings and three PASS lines. A failure exits with a nonzero status. Startup time includes device initialisation and PNG processing, so it does not predict interactive frame rates. Software adapters such as llvmpipe can pass. Confirm the intended adapter with F1 in the editor.

### Check your desktop

1. Start a new scene and import a copy of a model. Rename it with F2. Save a new MB3 file and check that the asterisk clears.
2. Rename it again. Wait at least 40 seconds. To test recovery without a forced shutdown, copy the current session MB3 from the state folder described below to another folder. Open the copy in a second instance and check the latest name. Leave the original checkpoint in place.
3. Reopen the saved project. Check the earlier name and geometry, then export a separate STL and reopen it.

### Maintainer verification

After building both packages, run `bash scripts/check-packages.sh`. It compares renders and generates checksums for the version in Cargo.toml. Set `MESHBENCH_SIGNING_KEY` to your GPG signing fingerprint to produce a detached signature. The private key stays in your local keyring. From dist, verify a signed manifest with `gpg --verify SHA256SUMS.txt.asc SHA256SUMS.txt` using the expected key, then run `sha256sum -c SHA256SUMS.txt`. Unsigned builds only have checksums.

## 1.0.0-rc.1 — project safety

An asterisk beside the version shows unsaved changes. Press Ctrl+S to save an MB3 project. Exporting a mesh leaves the project marked as edited. Project saves and background checkpoints now check geometry and face group indices before writing, use independent temporary files and buffer larger writes. If a save fails, keep the editor open and save a copy under another name after correcting any reported geometry errors.

## Changes in 0.9.0

* **Measure (M)** picks two points on visible surfaces, even on different objects. Orbit between clicks. Read the straight-line distance and signed B minus A offsets in millimetres. Snap chooses the closest vertex of the triangle you hit. Back removes the last point. A third click starts over. Unpinned measurements are temporary and markers remain visible through geometry. Press O for an orthographic scale bar.
* With no tool active, click a visible surface to select its object. Double-click to frame it. Shift+F focuses the active object. F fits all visible objects. Esc leaves the tool.
* **Object Browser (B)** supports Rename (F2), Focus, Isolate and Show all. Isolate hides the other objects, Show all makes every object visible and Ctrl+Z restores the previous visibility. Rename and visibility are saved in MB3 projects.
* **Edit → Transform → Move** offers Offset and World centre. World centre sets the model's transformation pivot in millimetres, based on the bounding box centre before the current transform. Type values on any axis and choose Apply transform. The underlying mesh uses single-precision coordinates.

## Changes in 0.8.1

**Edit → Repair → Preview remesh** falls back to surface refinement when the input fails the closed-solid check. Use **Preview surface only** to choose this path directly. Long edges are split at shared midpoints. Inspect the surface preview using its Wireframe checkbox. For a 2,150 mm roof try 35.8 mm edges and a 100 mm Draw brush. Apply before sculpting. Cancel keeps the original object.

This preserves existing openings and non-manifold junctions. The boundary edge count may increase because a long edge becomes multiple short ones. This operation does not make an object watertight, remove intersections or improve the shape of narrow triangles. Increase the target length if the preview reaches the three-million-triangle limit. Save a copy first if you need to retain face groups.

## Changes in 0.8.0

* **Edit → Repair → Preview remesh** removes redundant coplanar edges, then refines a closed solid to an approximate edge length. Try 35 mm for a large surface and a 100 mm sculpting brush. Check the preview in wireframe. Increase the edge length if the estimate exceeds three million faces. This is a preflight estimate, not a hard memory limit. Applying a rebuild can clear face groups. Save first.
* **Limit hole filling** uses the diagonal of each opening's axis-aligned bounding box in mm. A limit of zero skips hole filling. Make solid now also shows a preview.
* **Edit → Boolean** can retain the second object, hidden, for reuse. Repair invalid inputs attempts repairs on temporary copies when the solid conversion fails. This separate option may cap holes of any size. Inspect the result before applying.
* Draw, Pinch, Crease and Flatten can restrict CPU work and GPU transfers to nearby vertices on larger meshes when subdivision and front-facing filtering are off. Geometry jobs that build a replacement mesh avoid an extra copy of the input.

## Changes in 0.7.1

Undo keeps Sculpt active while an object remains. Sculpt shows the number of vertices actually moved by the last sample. If the brush misses all vertices, it reports the nearest distance and offers a larger radius or subdivision where available. Try the stroke again after choosing a setting. An entirely empty stroke leaves the project, undo and redo unchanged. For large coarse surfaces enable adaptive subdivision and try Draw with a radius around 5% of the object width.

## Changes in 0.7.0

* **Sculpt → GPU brush (experimental)** opts into compute on hardware adapters. All six brushes support mirrored strokes, hardness and front-facing filtering. Picking, subdivision, normal and neighbour calculations remain on the CPU. Unsupported workloads and failed readbacks use CPU deformation. Software adapters default to CPU.
* Compare sample times with subdivision off and the same mesh and brush settings. Undo each stroke. Ignore the first GPU sample while the shader compiles. The reading covers the most recent brush calculation including transfers, excluding picking and viewport redraw. Synchronous transfers can make GPU mode slower.
* **Edit → Reduce → Limit geometric error** enables a meshoptimizer error target in millimetres. The simplifier may retain additional triangles. This is an estimate, not a certified tolerance.
* Brush selection uses the spatial index to skip distant faces. A dark line marks the outside edges of orange selections.
* **View → Save preferences** saves display toggles, panel docking, shadows and gloss, build volume, move snapping, brush size, strength, hardness, detail, subdivision, front-facing filtering and GPU preference. Settings load on startup from `$XDG_CONFIG_HOME/meshbench/preferences.json` or `~/.config/meshbench/preferences.json`.

## Changes in 0.6.0

* **Print → Bed** offers three generic printer sizes and editable width, depth and height in millimetres. Use View → Save preferences to retain bed dimensions. Preview best orientation checks six directions for support demand and bed contact. It centres the active object. Arrange on bed packs visible parts by footprint, tries quarter turns and centres the result. It can miss valid layouts. A failed layout leaves the scene unchanged.
* **Print → Supports** previews vertical posts or paired branches for bed-accessible overhangs. Arrange first. Apply creates a separate object. The experimental branches use centreline checks against the active mesh. They can overlap other geometry and have no detachable interface. Check the combined export in your slicer.
* **Print → Layers** displays horizontal contours for the active object, starting at its base. Choose layer height, then scrub or step through layers. This viewer does not generate toolpaths or G-code.
* **Print → Material** estimates mass and filament length from signed mesh volume, nominal density and diameter. Use a closed, consistently wound object. The estimate assumes solid fill and excludes separate supports, waste and purge material. Actual consumption depends on slicer settings.
* **Analysis → Thickness** colours samples red through yellow to teal relative to the chosen wall limit. Grey indicates a missing sample.

## Changes in 0.5.2

* Select faces, enter a group name and click **Save selection**. Click a group to recall its faces. Use × to remove the group without deleting geometry. Save the project as MB3 to keep groups. Older projects open with empty groups. Mesh exports contain geometry only.
* Groups survive transforms, extrusion and appending shells. Deleted faces are removed from groups, and empty groups are dropped. Operations that rebuild triangle indices can clear groups. Undo restores the earlier scene. Adaptive sculpt subdivision pauses on grouped objects to preserve the face mapping.
* **Select → Preview bridge** joins two simple open rims on the active object. Clear the selection to use existing holes. Alternatively, select the two patches to remove. Each resulting rim needs the same edge count, up to 4096. Check the preview for twisting or intersections before applying.
* Try two 20 mm cubes. Move the second 30 mm along Z and apply. Use Edit → Boolean → Append shells to make one object. In Select → Flat face, click the two surfaces facing the gap, orbiting as needed. Preview bridge should produce a closed 20 × 20 × 50 mm block.
* **Edit → Repair → Preview repair** removes zero-area triangles, reconciles winding across shared edges and attempts to close simple holes. Compare boundary and non-manifold edge counts before applying. Zero open edges alone cannot rule out self-intersections.

## Changes in 0.5.1

* Sculpt → Pinch pulls the surface towards the stroke. Crease combines a pinch with a groove. Shift reverses the effect. Hardness widens the full-strength part of the brush. The inner circle marks that area.
* Choose X, Y or Z to mirror the brush across a plane through the object's bounding-box centre at stroke start. The orange ring shows the reflected brush. On an asymmetric object the mirrored brush may miss the surface. Overlapping strokes blend to avoid doubling strength.
* Front-facing only filters movement by vertex normals relative to the hit normal. It helps protect thin walls but does not test visibility. Nearby triangles can still be subdivided.
* Adaptive subdivision adds detail under both brushes. Coarse, Fine and Extra fine target edge lengths of 32%, 18% and 9% of brush radius. Each sample normally runs up to four passes, with up to ten additional passes if the brush centre still lacks a nearby vertex. It skips a pass that would exceed 1.5 million triangles on a closed manifold. The tool does not collapse edges. Dense meshes can slow down. Turn subdivision off to preserve the triangle count.

## Changes in 0.5.0

* **Select → Flat face** picks connected triangles with nearly matching normals. **Shell** follows shared edges. Click to add regions and Shift-click to remove them.
* **Extrude outwards** moves the selected patch along its area-weighted normal and fills its outline with side walls. Try a 20 mm Meshmix cube. Click the top in Flat face mode and preview a 5 mm extrusion. The height should become 25 mm. Cancel keeps the selection. Apply commits one undoable edit.
* Use a closed solid and select faces that point in a common direction. The topology check cannot rule out self-intersections. Inspect the preview before applying. Region selection builds an adjacency map on click, which can pause on very large meshes.
* **Edit → Transform → Move** offers incremental snapping for arrow drags. Enter the step in mm. Numeric fields still allow exact offsets. Centre on bed moves the bottom to Z = 0 and centres X and Y. With two or more objects, choose a reference and match the minimum, centre or maximum of its bounding box on each axis. Apply transform to commit.

## Changes in 0.4

Drag the orientation cube to orbit or click a face to snap the camera. Right-click the viewport for tools. Float or dock the tool panel. Shaders includes gloss and projected ground shadows. The status bar shows the rendering adapter.

Try these on a new Meshmix cube. Use Apply result to commit a preview or Cancel preview to keep the originals. Ctrl+Z undoes a committed change.

* **Transform** — Press T. Drag an arrow tip to move, a ring to rotate or a square to scale along an axis. Enter commits the change.
* **Plane cut** — Slide the plane and choose which side to keep. Preview cut computes the cap on a closed solid.
* **Hollow** — Choose a wall thickness and preview. Move the inspection plane to see the cavity. Apply keeps the entire shell.
* **Boolean** — Add a second cube and move it halfway into the first. Apply the transform. Select the first cube in Object Browser and pick the second as the cutter. Preview subtract should leave half the first cube.
* **Reduce** — Try a sphere or the sample vase. Keep 50% and preview the actual triangle count. The target is approximate.

## Changes in 0.3

* Work offline with no telemetry. An edited scene is checkpointed in the background at roughly 30-second intervals under `$XDG_STATE_HOME/meshbench` or `~/.local/state/meshbench`. On startup, Recover opens the latest interrupted session. Later leaves it on disk. Save a recovered scene with Ctrl+S. Closing with Discard removes the current recovery file. Uncommitted transform previews and the last interval of changes may be lost.
* Help shows the selected GPU, graphics backend and driver. A Rust panic writes a local last-panic.txt in the state folder. Review it for private paths before sharing.
* Sculpting reuses the picking tree when topology stays fixed. Undo retains only changed positions for such strokes. Structural changes use shared scene snapshots. This reduces retained history memory but large edits can still require temporary copies.
* Thickness analysis reports progress and can stop between samples. Native geometry operations may keep running after cancellation, but their results are discarded.
* Press S for selection, Ctrl+A for all faces, Ctrl+I to invert, T for transform and Enter to apply the preview.

## Run on x86-64 Pop!_OS / Ubuntu

Pick one package. In your download directory, install the Debian package with

    sudo apt install ./meshbench-rs_1.7.0_amd64.deb
    meshbench-rs

Alternatively, use the standalone AppImage

    chmod +x MeshBench-1.7.0-x86_64.AppImage
    ./MeshBench-1.7.0-x86_64.AppImage

If FUSE is unavailable, add --appimage-extract-and-run before any file argument. Both builds use your desktop graphics drivers. A working Vulkan driver is recommended. Use a terminal for startup diagnostics. Remove the Debian version with sudo apt remove meshbench-rs.

## Workflows

* Start with the sample vase. File → New scene clears the scene. Your first import or added shape replaces an untouched sample. Further imports append to the scene. A file path on the command line starts with that file instead of the sample. Paths typed in the file chooser may be absolute.
* Right drag orbits, middle drag pans, wheel zooms. F fits all visible meshes. O toggles orthographic projection, G the bed, W wireframe, B the browser. Toggle visibility with the checkbox beside each object. Select a row to edit that object.
* Ctrl+S saves an MB3 project containing mesh geometry, face groups, object names and visibility. This JSON format is specific to this release. Loading a project replaces the scene. Ctrl+E exports the active mesh. File → Export visible combines visible objects without applying a union. Change the filename extension to select STL, OBJ, PLY, OFF or GLB. Geometry only. Units are treated as raw millimetres, including GLB coordinates, with no metre conversion or axis conversion. GLB supports embedded triangle data. OFF and PLY polygon imports use fan triangulation. Save frequently. Undo history is session-only.
* Select and Sculpt use the left mouse. Shift reverses the stroke. The spherical brush can affect both sides of a thin surface. Select → Extract copy duplicates the selected faces. Delete removes selected faces or the active object if nothing is selected. Esc exits the tool. Ctrl+Z and Ctrl+Shift+Z undo and redo up to 20 scene edits.
* Add shapes using Meshmix. Edit previews movement, rotation and uniform or per-axis scaling. Drag the coloured arrow tips or click numeric values to type. Apply transform commits. Reset discards the preview. Apply changes before switching tool, selecting another part, exporting or saving. Running another geometry operation commits the transform. Plane cut can keep one or both sides of an angled plane. For Subtract, the active object is the target. Booleans consume both inputs unless Keep second object hidden is enabled. They need closed, consistently oriented surfaces.
* Subdivide adds vertices. Reduce uses a target percentage to retain. Repair welds exact duplicates, drops duplicate faces, closes simple boundary loops with triangle fans and corrects a globally reversed winding. Inspect after repair. Non-planar or complex holes and self-intersections can give poor results. Make solid and Hollow approximate the interior by sampling a signed distance field. Raise resolution for small details. Drain hole bores upwards from the centre of the bottom bounding face.
* Analysis reports edge counts and signed volume. Thickness samples one inward ray per triangle and may miss thin spots. Inspect exported geometry in a slicer before printing.

## Implementation and limits

Rendering uses a WGSL shader. Sculpt deformation and local edge splitting run on the CPU. BVH ray picking and Rayon thickness analysis use indexed triangles. History shares unchanged objects but retains copies of modified meshes. Large meshes and many undo steps can consume significant memory. Long surface and solid operations run on worker threads. Cancel discards pending results, with cooperative early exit during distance sampling. Native kernel calls can continue until complete. No adaptive edge collapse, tree supports, full thickness guarantees, texture editing, printer integration, or G-code generation.

## Build from source

Use Rust 1.88 or compatible newer stable, a C++17 compiler, CMake, Git and a Linux build environment. The lockfile pins Rust dependencies. Internet access is required for the first build, including the Manifold source download.

    cargo build --release --locked
    cargo test --release --locked
    cargo test --release --locked -- --include-ignored
    target/release/meshbench-rs --render preview.png Edit

The third command also runs an offscreen UI test requiring a graphics adapter and a million-triangle stress test. Set MESHBENCH_STL_FIXTURES to a folder of STL files to exercise the optional import corpus. The last renders offscreen. If cloning Manifold is unavailable, build the upstream v4.0.0 release with CMake using MANIFOLD_CBIND=ON, MANIFOLD_TEST=OFF, MANIFOLD_PAR=OFF and BUILD_SHARED_LIBS=OFF. Place libmanifold.a and libmanifoldc.a in one directory, export MANIFOLD3D_LIB_DIR pointing there and MANIFOLD3D_LIB_KIND=static before invoking Cargo.

Run ./package.sh for Debian packaging. Set APPIMAGETOOL and RUNTIME to absolute paths for appimagetool and a type-2 x86-64 AppImage runtime to also build an AppImage. Build on the oldest target distribution or use a compatible sysroot. The provided release links against older Linux runtime libraries. A fresh build on a different distribution may require newer system libraries.

## Contributing and licence

MeshBench source is available under [Apache-2.0](LICENSE). See [NOTICES.txt](NOTICES.txt) for third-party notices, [CONTRIBUTING.md](CONTRIBUTING.md) for development and release steps and [ROADMAP.md](ROADMAP.md) for planned features. The Linux workflow runs tests and packaging on pushes and pull requests. A version tag triggers a draft release after the build passes.
