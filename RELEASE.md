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
