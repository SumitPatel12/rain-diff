# Rain design documents

## Explore the Rain window

Open [the system atlas](canvas/atlas.html) locally in a browser. The menu
beside Rain switches views. **Fit page** keeps the entire drawing visible.
Use **+** or **−** to zoom, or select the percentage to see it at actual size.

| View | What to try |
| --- | --- |
| [Full stack](canvas/stack.html) | Select a workflow to see the entire tilted window, Rain services and agent while messages travel between them. |
| [Follow the flow](canvas/follow.html) | Press Play to follow the active sender and receiver. Switch cameras without losing your place. |
| [Rain window](canvas/screen.html) | Inspect the HTML reconstruction of the 1440 × 900 Conversation scene. |
| [System atlas](canvas/atlas.html) | Use the magnifier to zoom in. Open a numbered section for an illustrated example, decisions and source references. Escape returns to the overview. |
| [Comment reload](canvas/flow.html) | Play the five steps or choose a step to see why a thread lost its original line and how to reattach it. |
| [Architecture layers](canvas/architecture.html) | Hover to separate the Rust packages by responsibility. Select a layer to pin the drawing and see its sources. |
| [Exploded window](canvas/layers.html) | Hover to lift a pane, select to hold it or drag the separation slider. Escape closes the view and resets the slider. |

The illustrated guides use a landscape A2 canvas. Their controls run in the browser.
The Rain window is a static example from [story.patch](../../crates/rain-app/fixtures/story.patch).
Its buttons do not change a real review. Native icons and font metrics can
differ slightly from the HTML rendering.

## Exploring a subsystem

Switch the center of the atlas between the window, the
[process map](canvas/atlas.html#process) and the [agent map](canvas/atlas.html#handoff).
Select a symbol to open its guide. The arrows show possible paths. Dashed arrows
show responses and notifications. Browser Back returns to the previous drawing.

## Following a workflow

Both cameras start with a closed stack. Hover over the window to spread the
layers. Move away to close them. Pick a layer or use **UI**, **Process** or
**Agent** to hold it open and face it toward you. Select a pane or symbol for
its atlas sheet. Escape clears the selection and resets the workflow.

Try **Ask an attached agent** for a round trip. Orange outlines identify the
sender and receiver. The arrow shows which way data travels, including replies
to earlier requests. Components outside the workflow fade. Select a layer to
pause and inspect its responsibilities, then choose a step or press Play.
With reduced motion enabled, workflows start paused.

The layers group responsibilities. The window and local server share a session
in the Rain process. The CLI runs separately and calls the server over localhost.
The diagrams trace examples from the source code without connecting to Rain.
The Git example waits for a reviewer to request a reload. The local command
example assumes that the reviewer has configured an approved command.

## Original guides

| Guide | What it covers |
| --- | --- |
| [Engineering brief](index.html) | What survives a change to the checkout |
| [Review session](archify.html) | How the desktop window and local API share a review |
| [Diff reader](diagram-design.html) | How Rain pairs lines and renders the viewport |

All views work offline and support light and dark themes. Keep the folder
structure intact so the viewer can find its styles, scripts and Rain icon.
Source links point to
the [Rain revision these documents describe](https://github.com/SumitPatel12/rain-diff/tree/acd038ac38f3358327b396fb7bc9bd4bb9cdca9e).

## Maintaining a canvas

Each HTML file loads classic scripts directly from disk. No build or server
is required. Load `canvas.css` first and `canvas.js` after a single
`<main class="canvas">`. The viewer scales a 2000 × 1414 drawing as one unit.
Add the page basename and menu label to `views` in [canvas.js](canvas/canvas.js).

For a window illustration, load [screen.css](canvas/screen.css) and
[screen.js](canvas/screen.js), then call `window.mountRain(host)` with a
dedicated element. The function replaces its contents with a static window.
Scale the host from its top left. The five `data-region` values are `toolbar`,
`files`, `reader`, `conversation` and `status`. Measure them in the unscaled
window before converting a point or rectangle to canvas coordinates.

The atlas uses the keys in [sections.js](canvas/sections.js) as URL fragments.
For example, [review state](canvas/atlas.html#session) opens the session sheet.
Each entry describes three overview items, four steps, three cases and a
related section. Keep citations relative to `crates/` at the linked revision.
`rainSymbol(name)` returns an SVG group in a 100 × 100 coordinate system.
`rainFigure(key)` returns the complete example SVG for a sheet.
Use `focusDrawing(element)` to fit an element in the viewport or
`focusDrawing()` to restore automatic page fitting.

[maps.js](canvas/maps.js) defines the process and agent drawings.
`rainMaps.draw(key, base)` returns a 1440 × 900 SVG for `process` or `agent`.
The default base links to the atlas. Pass an empty string inside the atlas.
Node coordinates locate the center of each symbol in the unscaled drawing.

Both interaction views use [stack.js](canvas/stack.js). The entry page sets
`data-camera` to `full` or `follow`. To add a workflow, define its ordered steps
in [workflows.js](canvas/workflows.js). Use the window and map node keys
collected in `nodes` for the sender and receiver. Give each step a short payload label, an explanation and
a source path relative to `crates/` with the relevant line range. The viewer
derives membership from the endpoints and opens the gap between active layers.

To compare the replica with Rain, use an existing debug binary from the
repository root. Run once for each theme and change the output path each time.

```sh
target/debug/Rain --fixture crates/rain-app/fixtures/story.patch \
  --scene conversation --size 1440x900 --theme light --snap /tmp/rain-light.png
```
