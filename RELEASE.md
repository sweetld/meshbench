# MeshBench 1.1.0 for Linux x86-64

MeshBench 1.1 adds colour-coded edge inspection and repair previews. Simple holes can now close even when other boundaries branch. See MANUAL.md for a practice workflow.

## Install

Place the file in ~/Applications. From that directory run

    chmod +x MeshBench-1.1.0-x86_64.AppImage
    ./MeshBench-1.1.0-x86_64.AppImage --install-desktop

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
