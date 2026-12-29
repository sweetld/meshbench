# MeshBench 1.0.0 for Linux x86-64

First stable release of the offline Rust mesh editor. Editing behaviour is
unchanged from RC3. This release adds an offline manual and an optional
per-user AppImage launcher. No project conversion is required from RC3.

## Install

Place the file in ~/Applications. From that directory run

    chmod +x MeshBench-1.0.0-x86_64.AppImage
    ./MeshBench-1.0.0-x86_64.AppImage --install-desktop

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
