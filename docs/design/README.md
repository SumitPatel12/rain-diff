# Rain design documents

## Explore the Rain window

Open [the window guide](canvas/atlas.html) locally in a browser. The menu
beside Rain switches views. **Fit page** keeps the entire drawing visible.
Use **+** or **−** to zoom, or select the percentage to see it at actual size.

| View | What to try |
| --- | --- |
| [Rain window](canvas/screen.html) | Inspect the HTML reconstruction of the 1440 × 900 Conversation scene. |
| [Window guide](canvas/atlas.html) | Hover or focus a note to magnify the corresponding control. Select the note to pin it. Escape releases it. |
| [Comment reload](canvas/flow.html) | Play the five steps or choose a step to see why a thread lost its original line and how to reattach it. |
| [Architecture layers](canvas/architecture.html) | Choose a layer to trace its work across the Rust packages. |
| [Exploded window](canvas/layers.html) | Drag the separation slider, select a pane and isolate it for a closer look. Escape restores the tilted view. |

The four guides use a landscape A2 canvas. Their controls run in the browser.
The Rain window is a static example from [story.patch](../../crates/rain-app/fixtures/story.patch).
Its buttons do not change a real review. Native icons and font metrics can
differ slightly from the HTML rendering.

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

To compare the replica with Rain, use an existing debug binary from the
repository root. Run once for each theme and change the output path each time.

```sh
target/debug/Rain --fixture crates/rain-app/fixtures/story.patch \
  --scene conversation --size 1440x900 --theme light --snap /tmp/rain-light.png
```
