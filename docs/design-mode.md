# Design Mode

Design Mode is a development tool and is left out of ordinary builds. Build Rain with
`--features design-mode` to get it, for example `cargo run -p rain --features design-mode -- HEAD`.

Press **Cmd+Option+I** on macOS or **Ctrl+Alt+I** elsewhere in the main, Peek or Intent window.
In the main window you can also choose **Toggle Design Mode** in the command palette.
Each window starts with Design Mode off and keeps its own selection and marks.

Try hovering over a filename in Changes. Follow the blue lines to see what else shares its edges.
Click to pin it, then hold Option or Alt and point at the next filename. Look for a zero left
offset and compare the vertical gap with the grid. Tap Up to measure the row around the text.

| Control | Action |
|---|---|
| Cmd+Option+I / Ctrl+Alt+I | Enter or leave immediately |
| I / H / V / R | Choose Inspect, Horizontal Guide, Vertical Guide or Rectangle |
| Hover | Inspect the element under the pointer |
| Click | Pin or replace the selection |
| Option / Alt + hover | Compare with the pin |
| Up / Down | Go to the parent, including wrappers, or return to the previous child |
| Left / Right | Previous or next visible sibling in tree order |
| G / C | Toggle full-window edge guides / centre guides independently |
| P / M | Toggle the parent outline / distance measurements independently |
| D | Expand or collapse metadata, and shade padding green and margins orange |
| B | Cycle through 4 pt, 8 pt and no grid |
| S | Toggle drawing and drag snapping to the displayed grid |
| Cmd+C / Ctrl+C | Copy the path, geometry and measurements. Expanded mode includes style fields even when the panel is clipped |
| Wheel or trackpad | Scroll beneath the inspector without pausing |
| Space | Pause for ordinary clicks, then resume |
| Esc | Cancel a drag, return to Inspect, clear the pin or leave Design Mode |

While paused, clicks **perform their usual actions**. If an editor takes Space, use the
activation shortcut to leave. Closing Design Mode clears its marks and resets its display options.

## Measuring positions in the window

Press **H** or **V**, then point at the desired coordinate. Click to place a guide, or drag it
to adjust its position before release. The labels show X or Y coordinates and the distances
between adjacent parallel guides. Drag a placed guide to move it.

Press **R** and drag diagonally to draw a rectangle. The label gives its top-left origin and
live width and height. Drag inside to move it, or drag an edge or corner to resize it.
Hold Shift while starting a mark to draw on top of an existing one.

Click a guide or rectangle with its tool to select it. Arrow keys nudge it by one point,
or ten points with Shift.
Press **Delete** or **Backspace** to remove the selection. Add **Shift** to remove all marks.
Press **B** to show the grid and **S** to snap new marks and pointer edits to it.
The marks stay at the same window coordinates while the content scrolls. Press **I** to
inspect elements again with the marks still visible.

## Reading the measurements

All positions and sizes use logical points from the window's top left. The grid starts there too.
Blue marks the selection. Purple marks its parent, or the comparison target while comparing.
The fill shows the clipped area. The guides and measurements use the full presented rectangle.
**Edges** lists observed left, top, right and bottom distances to the parent. A negative value
means overflow. These distances include the effects of layout, scrolling and transforms.
They do not establish the component's declared padding or margins.

In comparison mode each axis is independent. Orange marks separation. Red marks overlap on
that axis, including containment. Touching edges have a gap of zero. The two delta rows
subtract the pin's coordinates from the other element's corresponding edges and centre.
Green indicates equality. A positive offset means right or down. Numbers normally display up to
three decimal places. Smaller nonzero offsets keep their sign and precision. When labels would collide, read the measurements in the panel.

## Runtime and verification

The desktop observer reuses motion buffers, excludes the inspector subtree and reads
current details for hit candidates, the pin and up to four ancestors with
`Runtime::motion_element_info`. It reuses unchanged snapshots between commits when
the pointer and geometry are steady and animations are inactive. Keyboard navigation
can request a complete tree to find siblings. Secure elements and their descendants
are excluded from selection and copy. A post-frame correction can arrive one frame
after a layout change. Disabled windows and manual tools skip geometry collection.

Rune's modal input boundary blocks background clicks, custom wheel handlers and new
background hover effects. Built-in scroll views receive wheel and trackpad movement.
A pin follows its row until it leaves the visible area. System surfaces and
individual primitives inside a canvas have no element nodes. Picking follows Rain's reverse
tree order, with Rune containment checks for keyed elements. Anonymous elements use visible
rectangles. Pins track path, role, label and text because virtual rows can reuse tree indices.
Rotations, custom paint ordering and recycled nodes with indistinguishable
metadata can limit precision.

Press **D** for resolved typography, padding, margins, borders and flex properties.
LTRB means left, top, right, bottom. The font family describes the first visible shaped
run or the available fallback. Mixed text may use additional fonts. Border widths are
pixel-snapped and only affect layout when the component opts into border layout.
**Contrast** is the WCAG 2 ratio of the text colour over the fills behind it, truncated to two
places, with the level it reaches. Large text is 24 pt, or 18.67 pt at weight 700, which are
WCAG's 18 and 14 CSS points. It appears when the painted ancestors resolve to an opaque colour,
and leaves out element opacity, images, gradients and system materials. **Off pixel** lists the
edges of a filled or bordered box that fall between device pixels, in device pixels, since those
are the edges that draw soft. Text and unpainted wrappers are not checked.
Virtual list padding excludes space reserved for unmounted rows. When the window is
too short to show every field, use Cmd+C or Ctrl+C to copy the expanded report.

See the [performance follow-up](review/design-mode/after.md) for measurements and limitations.

Run `cargo test -p rain-app --lib --features design-mode` for the automated checks. On a machine
with GPU access, `cargo test -p rain-app --lib --features design-mode design_gallery -- --ignored` writes the fixture captures to
`target/design`. The fixture harness calls the same presentation observer explicitly because
Rune's desktop frame notifications do not fire in headless runs.
