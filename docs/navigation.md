# Review navigation

Use the arrows to the left of the reader tabs or the Back and Forward buttons on your mouse.
Hover over either arrow to see its current shortcut.

| Profile | Back | Forward |
|---|---|---|
| macOS, all profiles | `Cmd+[` | `Cmd+]` |
| Windows and Linux, Vim or VS Code | `Alt+Left` | `Alt+Right` |
| Windows and Linux, JetBrains | `Ctrl+Alt+Left` | `Ctrl+Alt+Right` |

Rain follows the [ReSharper model for navigation commands](https://www.jetbrains.com/help/resharper/Navigation_and_Search__Navigating_to_Recent_Locations.html).
You can change the defaults in [Keyboard shortcuts](keys.md#overrides).

Follow a source link from Overview to a changed line, then jump to a find result in the same
file. Back once takes you to the linked line. Back again returns to your place in Overview.
Forward retraces those steps.

Picking a file, jumping to a hunk, opening a discussion and switching reader tabs also add
stops. In Changes, Rain restores the reading position, side and caret column when available.
In Map, it restores the selected view, zoom and canvas position.

Scrolling, moving the caret and hovering over a citation leave history alone. Jumping somewhere
new after going back clears the forward path. Rain skips files that disappear on reload and
clears a filter if it hides a file you return to.
