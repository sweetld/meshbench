# MeshBench 1.7 user manual

## Start and save

Keep the executable AppImage in a permanent folder. Run it with --install-desktop
to add a launcher for your account. Repeat after moving or replacing the file.
Use --remove-desktop to remove the launcher. Neither command requires sudo.
The Debian package installs its own launcher. Choose one installation method.

Start with the vase. Right-drag to orbit, middle-drag to pan and scroll to zoom.
F fits the scene. Click an object with no active tool to select it. Double-click
to focus. B opens the Object Browser. F2 renames the active object. Use the
checkboxes to hide individual parts or Isolate to hide everything else.

Ctrl+O imports a mesh. The first import replaces an untouched sample.
Opening an MB3 project replaces the scene. Save with Ctrl+S before switching.
An asterisk means the scene has edits. MB3 keeps names, visibility, geometry
and face groups. Undo history and unpinned points end with the session.
Ctrl+Z undoes an edit and Ctrl+Shift+Z redoes it. Press F1 for shortcuts
and the current graphics adapter.

## Measure and position

Add a cube in Meshmix. Press M and enable snapping. Click near two adjacent
corners on one face. The distance should match the edge length. The three
offsets show the second point minus the first. Use Back to replace an endpoint.
Press O for an orthographic scale bar. Esc leaves the tool.

Press T. Drag an axis tip or type a value. World centre positions the centre
of the bounding box. Apply with Enter before saving. Esc cancels the preview.

## Project bookmarks

Press M and type an optional name. Save view records the current viewing
angle, projection, centre and zoom. Pick two points and choose Save distance
to keep both endpoints and the camera together. Each name must be unique.
Click an entry to recall it. The × beside an entry removes it. Ctrl+Z and
Ctrl+Shift+Z undo and redo bookmark changes. Reopen Measure after undo.

Distances use fixed world coordinates. Moving or reshaping a part does not
move the endpoints. Checkpoints include bookmarks. Ctrl+S writes them into
the MB3 project. Mesh exports omit them. Keep a separate copy for versions
older than 1.2, which can only open projects without bookmarks.

## Inspect and repair edges

Choose Analysis or Edit > Repair. Toggle each coloured row to hide or show
its lines. Blue means only one triangle uses an edge. Red means more than
two share it. Purple means two faces traverse it in the same direction.
Lines show through the model. Counts include every affected edge even when
the display is limited to 4,000 lines per category.

For a practice run, duplicate a cube and delete a small patch with Select.
Look for a blue outline. Choose Edit > Repair > Preview repair. Compare the
edge counts and inspect the preview before applying. Limit hole filling to
preserve larger openings, or use zero to leave all openings intact. A branch
can remain open while separate simple holes are filled. A clean edge report
does not rule out self-intersections or internal surfaces.

## Build a printable part

1. Duplicate your model and hide the original. Use W to inspect its triangles.
2. In Edit, preview a plane cut through the copy. Choose which side to keep.
   Inspect the cap from below before applying. Undo if the cap has gaps.
3. To bore a hole, add a cylinder and move it through the part. Select the
   part again, choose Boolean subtraction and use the cylinder as the cutter.
   Keep the second object hidden if you want to reuse it.
4. If a closed mesh is required, inspect Analysis and preview Repair. Check
   that intentional openings remain. Make solid can erase thin latticework.
5. For Hollow, compare wall thickness with the size of the smallest features.
   Inspect a cut through another copy. Increase resolution if walls disappear.
6. Reduce at 50% targets half the triangles. Compare the count and silhouette
   with the original. Avoid reducing a detailed surface before sculpting.

## Precision layout

Use B to show only the parts involved. In Edit > Align, choose the object
to move and a separate visible reference. Choose X, Y or Z and a gap.
Snap before places the active maximum below the reference minimum. Snap
after places its minimum above the reference maximum. Touch sets the gap
to zero. Distances use axis-aligned bounding boxes, so curved surfaces may
still be apart. Uncheck Centre on other two axes to move on one axis only.
Min, Centre and Max align corresponding bounds. Match centres uses all axes.

Fixed gaps orders visible objects by projected centre and keeps the first
in place. Equal gaps needs three or more visible objects and leaves both
ends fixed. Centre group on bed translates the visible assembly as one,
placing its lowest point at Z zero. These operations can produce overlaps.

Print > Bed > Preview bed layout packs visible parts separately. Set the
edge margin and inter-part gap. Disable rotation for a fixed orientation.
The row layout may miss a possible fit. Try a smaller gap or manual placement.
Preview before generating supports. Apply commits the whole preview as one
undoable edit. Cancel leaves the objects unchanged.

## Angled plane cuts

Choose Edit > Plane cut on a closed, consistently oriented solid. Pick X, Y
or Z to reset the plane through the bounding box centre. Tilt leans the
normal away from the base axis. Spin changes the direction of that lean.
Start with a nonzero tilt to see the effect of spin. Use the sliders or drag
the orange handle vertically and the purple one horizontally. Drag blue
along its line to slide. Offset is measured in mm along the plane normal.

Live cutaway shows the selected side without a cap. Reverse side swaps it.
Preview cut computes the cap. Enable Keep both halves before previewing
to switch between Half A and Half B. Apply creates two objects in place.
Press B and hide one to see the cut. Face groups are cleared on cut pieces.
Undo restores the original object and groups. Inspect complex meshes first.

## Separate, join and split

Press S and select part of the active mesh. Separate faces moves those
triangles to a new object and leaves the cut edges open. Extract copy
keeps the original intact.

Press B for the Object Browser. Hide anything you want to exclude and
select one visible object. Join visible combines all visible objects
under its name. Vertices remain separate, even where surfaces overlap.
Use Boolean Union to fuse solids. Split shells makes one object per
edge-connected component, including open surfaces. The largest by triangle
count becomes active. Shells touching only at a vertex are independent.
The limit is 2,048 shells per operation. Groups follow their faces and
duplicate names receive a numeric suffix on join. Ctrl+Z undoes each step.

For extrusion, start with a closed cube. Choose Select > Flat face and
click the top. Choose Normal or Z, set 5 mm and 4 wall segments, then
preview. W shows the extra rings. The chosen axis points outwards and
must agree with all selected faces. Inspect for overlaps before applying.

## Select regions and manage groups

Press S and choose Rectangle or Lasso. Drag around triangle centres on
the active object. Release to add them or hold Shift before dragging to
subtract. Visible objects in front block selection. Select through includes
the back and occluded surfaces of the active object. A tiny loop on a large
triangle can miss its centre. Turn on wireframe with W to inspect the faces.

Grow adds one ring across shared edges. Shrink removes one ring beside
unselected faces. A fully selected shell with no unselected neighbours
stays selected. Enter a name and choose Save selection to create a group.
Click the group name to recall it. Add and Subtract combine it with the
current selection. To rename a group, type an unused name in the same
field and click Rename under that group. Ctrl+S stores groups in MB3.

## Select and sculpt

Try the vase with a 12 mm brush and strength 0.5. Grab follows the pointer
across the screen. Move pulls a patch out when you drag up and pushes it
in when you drag down. Both keep the original patch throughout the stroke.
Scrape lowers local peaks. Polish softens peaks and dimples along vertex
normals. These four brushes run on the CPU. Shift reverses the displacement.

Adaptive subdivision targets the selected detail at the stroke and its mirror.
Refinement stops after 14 passes or at the triangle budget. Face groups
disable subdivision. A small brush on a large face may need a larger radius.


S enters Select. Left-drag paints faces. Shift reverses the stroke.
Extract copy makes a separate surface. Delete with no faces selected can
remove the whole object. Use Ctrl+Z immediately if that happens.

For Sculpt, try Draw on the vase. If a stroke appears to do nothing, press W.
A brush over one large triangle may contain no vertices. Increase the radius,
enable adaptive subdivision or refine the mesh first. Start with an edge
length around one third of the radius. Use front-facing filtering on thin
walls. The experimental GPU brush is optional.

## Export and check

Ctrl+E exports the active mesh. File > Export visible combines visible parts
without merging intersections. Use STL, OBJ, PLY, OFF or GLB as the extension.
Coordinates are interpreted in millimetres, even for GLB. Verify scale,
walls, openings and supports in a slicer. Thickness analysis samples the mesh
and can miss thin regions. MeshBench does not generate G-code.

## Recover and diagnose

Edited scenes are checkpointed roughly every 30 seconds. After interruption,
choose Recover and save to a new MB3 file. Later preserves the checkpoint.
Unapplied previews and recent edits may be missing. The default recovery
folder is ~/.local/state/meshbench unless XDG_STATE_HOME is set.

Run the AppImage with --self-test to check checkpoint reload, STL round trip
and a Measure render. Three PASS lines indicate success. llvmpipe means
software rendering. F1 shows the device used by the interactive editor.
Use --appimage-extract-and-run before other options if FUSE is unavailable.
