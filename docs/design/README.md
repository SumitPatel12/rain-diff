# Rain design documents

Start with [Architecture layers](canvas/architecture.html). Open the file
directly in a browser. Select **Rain process** to see how Rain loads a diff,
merges a reply that arrived during the reload and saves the review. Select
a row to follow its data, or a type name to inspect its fields and calls.

The three layers group responsibilities. The review window and local HTTP
server share a session in the Rain process. The CLI runs separately and talks
to that server over localhost. An attached agent can use the CLI. Rain can
also run an approved command and read its output.

## Try a review

1. In the [Rain window](canvas/screen.html), select **Ask** on the question
   about `RefreshTotal`. The pending question appears in two places.
2. Select **Trace through layers** to follow the same step in the
   [full stack](canvas/stack.html). Orange outlines mark the sender and
   receiver. **Follow flow** zooms in on the pair. Open the step title
   below the playback controls or select a segment of the progress bar
   to jump to a message. Select a layer to inspect its components.
3. At the [event poll](canvas/follow.html#flow-2-3), select **Inspect Event**.
   Compare **No match** with **Expired cursor**. Browser Back returns to
   the same step.
4. Compare the [local command](canvas/stack.html#flow-5-4) with an
   [attached agent’s reply](canvas/stack.html#flow-2-6). Rain checks who
   still owns the question before it posts a command's output.

The other workflows trace an [incoming comment](canvas/stack.html#flow-1-1),
a [viewed mark](canvas/stack.html#flow-3-1) and a
[reload](canvas/stack.html#flow-4-1). In the initial window, try **Viewed**
or **Shift+R**. Escape resets playback. With reduced motion enabled, choose
a workflow and advance one step at a time or press Play.

In **Full stack**, the tilted window shows a close-up of the relevant rows.
For example, the question stays in place as its status changes from queued
to answering. The reply appears when the message reaches the window.
**Follow flow** shows the close-up when a step involves the window and
follows the other components during background work. Jumping to a step
shows its result immediately.

The HTML window recreates Rain's 1440 × 900 Conversation scene from
[story.patch](../../crates/rain-app/fixtures/story.patch). The interactions
use illustrative edits and replies. They never start Rain, invoke an agent
or change a review. Other controls in the replica are for illustration.
Native icons and font metrics can differ slightly.

## Compare outcomes

| View | What to try |
| --- | --- |
| [Exploded window](canvas/layers.html) | Lift a pane or adjust separation. Compare edited and reordered hunks, try a narrow split view, or find the thread counted in the badge but hidden by the Waiting filter. |
| [Comment reload](canvas/flow.html) | Switch from one matching neighbor to two. Follow the same reply through both outcomes and try **Attach here** or **Confirm**. |
| [System atlas](canvas/atlas.html) | Switch between the window, [process](canvas/atlas.html#process) and [agent](canvas/atlas.html#handoff) maps. Select a pin or symbol to open a guide. Dashed arrows indicate responses or notifications. |

The menu beside Rain switches between canvases. **Fit page** keeps the
whole drawing and its controls in view. Both stack cameras adapt to wide
screens by changing the tilt and spacing of the layers. Use **+** or **−**
to zoom, or select the percentage for actual size.

## APIs and data structures

Each example shows selected fields and calls with links to the Rust code.
Change the example above the diagram to see how the result depends on the
input. **Trace related step** opens the corresponding workflow.

| Guide | What the diagram explains |
| --- | --- |
| [FileDiff](canvas/atlas.html#model-load) | How a hunk finds the UTF-8 bytes of a removed or added line |
| [TreeState](canvas/atlas.html#model-files) | Which folder counts change when a filter hides files |
| [Block](canvas/atlas.html#model-diff) | Why pairing by text leaves a gap without changing line numbers |
| [Session](canvas/atlas.html#model-session) | Why a viewed mark can advance `version` twice without changing `comments_version` |
| [ImportBody](canvas/atlas.html#model-api) | How an unknown thread ID can produce HTTP 200 and CLI exit code 3 |
| [Event](canvas/atlas.html#model-events) | Which cursor to send after a filtered poll, and what a gap means |
| [Answer](canvas/atlas.html#model-agent) | What happens to a local answer when an agent claims the question |

## Original guides

The design menu also opens the original guides. **Explore** on each guide
leads back to its related diagram.

| Guide | What it covers |
| --- | --- |
| [Engineering brief](index.html) | What survives a change to the checkout |
| [Review session](archify.html) | How the desktop window and local API share a review |
| [Diff reader](diagram-design.html) | How Rain pairs lines and renders the viewport |

All views work offline and support light and dark themes. Keep the folder
structure intact so the viewer can find its styles, scripts and Rain icon.
Source links open GitHub when selected. They point to
the [Rain revision these documents describe](https://github.com/SumitPatel12/rain-diff/tree/acd038ac38f3358327b396fb7bc9bd4bb9cdca9e).

## Maintaining a canvas

Each HTML file loads classic scripts directly from disk. No build or server
is required. Load `canvas.css` first and `canvas.js` after a single
`<main class="canvas">`. The viewer scales a 2000 × 1414 drawing or a 1440 × 900 window as one unit.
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

The API sheets use `#model-<key>`. Each entry in
[`rainContracts`](canvas/contracts.js) supplies the type, four fields, three
calls, an invariant and a zero-based workflow and step. Pair it with the
same key in [`rainModels`](canvas/models.js). Its `draw(index)` returns SVG
markup for a 1000 × 520 viewport. Provide one button label and one caption
per case. The caption should explain the result independently of color.
The `events` sheet shares the [local API guide](canvas/atlas.html#api).

[maps.js](canvas/maps.js) defines the process and agent drawings.
`rainMaps.draw(key, base)` returns a 1440 × 900 SVG for `process` or `agent`.
The default base links to the atlas. Pass an empty string inside the atlas.
Node coordinates locate the center of each symbol in the unscaled drawing.

Both interaction views use [stack.js](canvas/stack.js). The entry page sets
`data-camera` to `full` or `follow`. With `data-min-height="1000"` the viewer
keeps the drawing 2000 units wide and adjusts its height from 1000 to 1414.
The same projection positions each sheet, its upright component labels and
the ends of the arrows. Selecting a sheet restores its original proportions.

To add a workflow, define its ordered steps
in [workflows.js](canvas/workflows.js). Use the window and map node keys
collected in `nodes` for the sender and receiver. Give each step a payload
label, an explanation and a source path relative to `crates/` with the line
range. Set `model` to override the receiving component's default API sheet.
The viewer derives workflow membership from the endpoints.

For each workflow, add a matching entry in `scenes` in [replay.js](canvas/replay.js).
Supply one state per step and a `draw(find, state)` function. Use `find(selector)`
to update the fresh copy of the window for that state. Return an array of
the rendered elements to magnify in reading order, or `[]` for no close-up.
Start with a direct child of a `data-region` pane. Its position anchors the
close-up and its width determines the available space for the other rows.

Call `replayRain(host, flowIndex, stepIndex)` after `mountRain`. Indices start at
zero. Pass `-1` for the workflow to restore the original scene. Give successive
steps the same state when a background change has no visible effect. The
renderer returns the same array of elements until the frame changes. It
preserves the outer regions and links so seeking keeps the diagram aligned.
The [window controls](canvas/demo.js) and both cameras share this renderer.

Links such as [`#flow-2-3`](canvas/stack.html#flow-2-3) use one-based numbers.
`readRainStep(hash)` returns zero-based `{flow, step}` or `null` for an unknown
step. `saveRainStep(flow, step, extra)` replaces the current history entry
so Back returns to the previous page. Optional camera and inspection settings
stay in browser history. Preserve existing step numbers when adding examples.

To compare the replica with Rain, use an existing debug binary from the
repository root. Run once for each theme and change the output path each time.

```sh
target/debug/Rain --fixture crates/rain-app/fixtures/story.patch \
  --scene conversation --size 1440x900 --theme light --snap /tmp/rain-light.png
```
