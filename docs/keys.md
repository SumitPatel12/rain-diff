# Keys

Rain has three shortcut profiles: **Vim** (the default), **VS Code** and **JetBrains**. A profile
only decides the command keys. The universal keys below work the same in every profile, and no
profile or override can take them.

Pick a profile, and change any command's keys, in **Keyboard shortcuts**: the `⋯` menu, the
command palette (`Keyboard shortcuts`, or `Keyboard shortcuts: VS Code` to switch at once), F1 in
Vim, `Ctrl+,` in Vim and VS Code, `Ctrl+Alt+S` in JetBrains. Every hint in the window (tooltips,
the status line, the palette, the menus) shows the keys of the profile and overrides in force.

See [Design Mode](design-mode.md) for the native inspector and its measurement controls. It is
in development builds only (`--features design-mode`).

## Universal keys

| Keys | What they do |
|---|---|
| Cmd+Option+I on macOS, Ctrl+Alt+I elsewhere | Toggle Design Mode (development builds only) |
| Up / Down | Move the diff cursor by line, keeping its column |
| Left / Right | Move by character; at a line's end they go on to the next or previous line |
| Ctrl+Left / Ctrl+Right (Windows and Linux) | Move to the previous / next word start |
| Option+Left / Option+Right (macOS) | Move to the previous word start / next word end. Physical Control+Left / Right is also a word-start shortcut in the diff when macOS passes it to Rain |
| Home / End (Windows and Linux) | First non-blank character / end of the line. Press Home again to reach column 0 |
| Cmd+Left / Cmd+Right (macOS) | Start / end of the line |
| Ctrl+Home / Ctrl+End (Windows and Linux), Cmd+Up / Cmd+Down or Home / End (macOS) | Start / end of the file |
| PageUp / PageDown | Most of a page; the cursor moves with it and keeps its place on screen |
| Shift + movement key | Extend the selection through the text between the old and new caret positions |
| Cmd+C (macOS), Ctrl+C (Windows and Linux) | Copy the selection or the cursor's line |
| Cmd+A (macOS), Ctrl+A (Windows and Linux) | Select the current file's lines |
| Escape | Clear the selection, then close the top layer (palette, overlay, composer, find, filter) |
| Enter | Open the focused file or item (lists, tree, palette, picker) |
| Mouse | Click puts the cursor; drag selects text; click and Shift+click on line numbers select lines |

The focused control receives keys first. Plain Up and Down move through picker and palette results.
The diff takes editor movement when Changes is active and focus is outside a text field.
A Shift selection can be copied, commented on or used in a question. Escape clears it.
See the [macOS text shortcuts](https://support.apple.com/en-us/102650) and
[Windows text editing shortcuts](https://support.microsoft.com/en-us/accessibility/windows/keyboard-shortcuts-in-windows).

In a code comment or question, Escape keeps a draft. Clear the editor and press Escape to
remove the draft, or use **Cancel** to discard it. Click **Resume** or the draft's pencil mark
in the gutter to return to its saved selection. **Discard** beside **Resume** removes that
saved draft in one step, leaving any open editor and its selection intact. You can Tab to
either button or the gutter mark and press Enter. The Comment shortcut acts on the current
selection or cursor line.

In the Vim profile the Ctrl+P picker has two modes. It opens in insert mode: typing goes into the
query and the arrows move. Escape switches to normal mode, keeping the query: `j` / `k` and the
arrows move, `gg` / `G` go to the top and bottom, Enter goes, `i` or `/` type again, and Escape
closes. In the other profiles Escape closes the picker straight away.

## Following source links

Switch between Overview and Changes with `o` in Vim or Ctrl+Tab in VS Code and JetBrains.
In Overview, choose **Brief** for the outcome and core logic or **Detailed** to read the full
review. Underlined filenames lead to code. Unresolved references stay plain.

| Where the link appears | Preview | Open in Changes |
|---|---|---|
| Within a paragraph in Overview or Tour | Click | Ctrl+click or Cmd+click |
| Below a section or Tour step | Hover, or Tab to the link and press Space | Click or press Enter |
| File list in Map, **Not covered** or the end of a Tour | No preview | Click or press Enter on the focused file |

Escape closes the preview. Previewing code leaves the file's viewed status unchanged.

## Taking a Tour

Choose **Start tour** in Overview or press `T` in Vim. Press Enter or Space on the start card.
Use **Next hunk** and **Previous hunk** to move between steps without marking them understood.
On a step, Space reveals any hidden findings first. Otherwise it marks the step understood and
advances. Rain marks the file viewed when no later step needs it. Escape pauses the tour during a
step and Enter resumes it.

## Command keys by profile

Bare letters are bound only in Vim; in VS Code and JetBrains every command key has a modifier or
is a function key, so nothing reads as typing. A blank cell means no default key: the command is
in the palette and on its button, and you can give it one.

| Command (`id`) | Vim | VS Code | JetBrains |
|---|---|---|---|
| Next line (`cursor-down`) | `j` | Down | Down |
| Previous line (`cursor-up`) | `k` | Up | Up |
| Next hunk (`next-hunk`) | `n` | Alt+F5 | F7 |
| Previous hunk (`prev-hunk`) | `p` | Alt+Shift+F5 | Shift+F7 |
| Next file (`next-file`) | `]` | Ctrl+PageDown | Alt+Right |
| Previous file (`prev-file`) | `[` | Ctrl+PageUp | Alt+Left |
| Next list section (`next-section`) | `J` | Ctrl+Shift+PageDown | Ctrl+Shift+PageDown |
| Previous list section (`prev-section`) | `K` | Ctrl+Shift+PageUp | Ctrl+Shift+PageUp |
| Back (`back`) | Alt+Left | Alt+Left | Ctrl+Alt+Left |
| Forward (`forward`) | Alt+Right | Alt+Right | Ctrl+Alt+Right |
| Next waiting on you (`next-waiting`) | `i` | F8 | F2 |
| Mark viewed and go to next (`viewed-and-next`) | Space | Ctrl+Enter | Ctrl+Enter |
| Toggle viewed (`toggle-viewed`) | Shift+Space | Ctrl+Shift+Enter | Ctrl+Shift+Enter |
| Accept this group (`accept-group`) | `A` | | |
| Undo the last delete or accept (`undo`) | `u` | Ctrl+Z | Ctrl+Z |
| Split / unified (`toggle-split`) | `s` | | |
| Stream / file at a time (`toggle-reader-mode`) | `S` | | |
| Show / hide the list (`toggle-list`) | Ctrl+B | Ctrl+B | Alt+1 |
| Zoom / restore (`zoom`) | Shift+Escape | Shift+Escape | Ctrl+Shift+F12 |
| Toggle whole file (`toggle-whole-file`) | `z` | | |
| Expand all context (`expand-all-context`) | `E` | | |
| Collapse all context (`collapse-all-context`) | `Z` | | |
| Collapse all files (`collapse-all-files`) | Ctrl+Shift+- | Ctrl+Shift+[ | Ctrl+Shift+- |
| Collapse viewed files (`collapse-viewed-files`) | | | |
| Expand all files (`expand-all-files`) | Ctrl+Shift+= | Ctrl+Shift+] | Ctrl+Shift+= |
| Filter files (`filter-files`) | Ctrl+L | Ctrl+Shift+E | Ctrl+L |
| Clear file filter (`clear-filter`) | Ctrl+Shift+L | | |
| Go to file (`go-to-file`) | Ctrl+P | Ctrl+P | Ctrl+Shift+N |
| Command palette (`palette`) | Ctrl+K | Ctrl+Shift+P, F1 | Ctrl+Shift+A |
| Find (`find`) | `/` | Ctrl+F | Ctrl+F |
| Comment (`comment`) | `c` | Ctrl+/ | Ctrl+/ |
| Ask a question (`ask`) | `?` | Ctrl+I | Ctrl+I |
| Reply (`reply`) | `r` | | |
| Agree (`agree`) | `a` | | |
| Dismiss (`dismiss`) | `x` | | |
| Defer (`defer`) | `d` | | |
| Conversation (`conversation`) | `C` | Ctrl+Shift+C | Ctrl+Shift+C |
| Map (`map`) | `m` | | |
| Next / previous map view (`next-map-view`, `prev-map-view`) | `}` / `{` | | |
| Overview / Changes (`toggle-overview`) | `o` | Ctrl+Tab | Ctrl+Tab |
| Tour (`tour`) | `T` | | |
| Verify by hand: fold / unfold (`toggle-verify`) | `H` | | |
| Finish review (`finish-review`) | `F` | | Ctrl+K |
| Keyboard shortcuts (`keyboard-shortcuts`) | F1, Ctrl+, | Ctrl+, | Ctrl+Alt+S |
| Open in editor (`open-in-editor`) | Ctrl+O | Ctrl+O | F4 |
| Copy location (`copy-location`) | `Y` | Alt+Shift+C | Ctrl+Alt+Shift+C |
| Reload diff (`reload`) | `R` | F5 | Ctrl+Alt+Y |
| Toggle density (`toggle-density`) | Ctrl+Shift+D | | |
| Close / clear (`escape`) | Escape | Escape | Escape |
| Layout: auto, Go to Overview, Go to Changes, Copy all comments, Toggle theme | palette | palette | palette |

The table uses Windows and Linux modifier names. On macOS, hints use Cmd and Option.
All three macOS profiles use `Cmd+[` and `Cmd+]` for [Back and Forward](navigation.md).
The JetBrains profile uses Cmd+PageUp and Cmd+PageDown for Previous and Next File on macOS.

Where the IDE has the action, the key is the IDE's: VS Code's Go to File (Ctrl+P), Show All
Commands (Ctrl+Shift+P, F1), Find (Ctrl+F), Toggle Line Comment (Ctrl+/), inline chat (Ctrl+I),
Go to Next / Previous Difference (Alt+F5 / Alt+Shift+F5), Next / Previous Editor
(Ctrl+PageDown / Ctrl+PageUp), Go Back / Forward (Alt+Left / Alt+Right), Next Problem (F8),
Toggle Sidebar (Ctrl+B), Copy Path (Alt+Shift+C), Settings (Ctrl+,); IntelliJ's diff viewer
Next / Previous Difference (F7 / Shift+F7), Compare Next / Previous File (Alt+Right / Alt+Left),
Jump to Source (F4), Navigate Back / Forward (Ctrl+Alt+Left / Right), Find Action
(Ctrl+Shift+A), Go to File (Ctrl+Shift+N), Next Highlighted Error (F2), Project window (Alt+1),
Hide All Tool Windows (Ctrl+Shift+F12), Commit (Ctrl+K), Copy Reference (Ctrl+Alt+Shift+C),
Reload from Disk (Ctrl+Alt+Y), Settings (Ctrl+Alt+S), Collapse All / Expand All
(Ctrl+Shift+Minus / Ctrl+Shift+Equal).

Rain's VS Code profile uses Ctrl+Shift+[ and Ctrl+Shift+] to collapse and expand all files.
You can bind VS Code's two-key sequences in [Overrides](#two-keys-in-turn). Vim uses the
JetBrains pair so `z` opens the whole file without waiting for a second key.

## Vim, and its equivalent in every profile

Vim's motions and visual mode drive the diff only in the Vim profile. Each has a universal
equivalent:

| Vim | Every profile |
|---|---|
| `h` / `l` | Left / Right |
| `j` / `k` | Down / Up |
| `w` / `b` (`e`, `W`, `B`) | Option+Right / Option+Left on macOS, Ctrl+Right / Ctrl+Left elsewhere |
| `0` / `^` / `$` | Home (twice for column 0) / Home / End |
| `gg` / `G` | Ctrl+Home / Ctrl+End |
| `Ctrl+D` / `Ctrl+U` | PageDown / PageUp (a whole page rather than half) |
| `v` | Shift + any cursor key, or a drag over the code |
| `V` | a press and drag on the line numbers (Shift+click extends); Ctrl+A for the whole file |
| `y` in visual, `yy` | Ctrl+C (the selection, else the line) |
| `c` / `?` in visual | the selection toolbar's Comment / Ask, or the profile's Comment / Ask keys |
| Escape in visual | Escape |
| `f{c}` `t{c}` `;` `,`, counts (`3w`, `5G`) | none needed: editors have no such keys |

## Writing on code

Comment and Ask open the same inline editor from the keyboard, selection toolbar, right-click
menu or gutter. It sits below the last selected line or the current line. In split view, the
editor and thread stay on the side you chose.

Press Cmd+1 for Comment or Cmd+2 for Question on macOS. Use Ctrl+1 and Ctrl+2 on Windows and
Linux. Expand the editor with the diagonal-arrow button to preview Markdown. Enter adds a line.
Cmd+Enter on macOS or Ctrl+Enter on Windows and Linux sends the message. Escape keeps an unsent
draft. To resume, select the same code and open the editor again.

## Editing text

The same platform editing keys work in composers, the Finish Review summary, search boxes,
the file filter, and verification fields. Use Option+Left / Right on macOS or Ctrl+Left / Right
on Windows and Linux to move by word. Hold Shift to select. Option+Backspace / Delete or
Ctrl+Backspace / Delete deletes a word in the corresponding direction. Cmd on macOS or Ctrl on
Windows and Linux combines with A to select all, C to copy, and Z to undo. In a multiline field,
use Cmd+Left / Right for line edges and Cmd+Up / Down for field edges on macOS. On Windows and
Linux, use Home / End and Ctrl+Home / End. Plain Enter inserts a line in the Finish Review
summary. Cmd+Enter or Ctrl+Enter records the review after you pick a verdict.

In Find, Cmd+Shift+F on macOS or Alt+F on Windows and Linux toggles fuzzy matching. In the
picker and palette, plain Up and Down move through results. Modified arrows remain editing keys.

## Overrides

The shortcuts screen saves overrides in [settings.json](../README.md#settings).
Rain writes Ctrl and Alt in that file on every platform so the same shortcuts work across
machines. It also accepts Cmd and Option when you edit the file by hand.

```json
"keymap": {
  "profile": "vscode",
  "overrides": {
    "comment": ["Ctrl+M"],
    "ask": [],
    "go-to-file": ["Ctrl+P", "Ctrl+E"]
  }
}
```

- `profile` is `vim`, `vscode` or `jetbrains`; anything else reads as `vim`.
- An override replaces all of the command's keys; `[]` leaves it without one. A key an override
  gives a command is taken from the command the profile gave it to.
- Portable settings use `Ctrl+Shift+L`, `Alt+F5`, `J` (Shift+j), `?`, `Space`, `PageDown`,
  `F7`, and `Ctrl+Shift+-`. `Cmd` and `Option` also parse as `Ctrl` and `Alt`. With Ctrl or Alt, Shift and a
  punctuation key is the character Shift types on a US layout (`Ctrl+Shift+-` is `Ctrl+_`).
- An entry Rain can't use is ignored and named in the status line: an unknown command, a key it
  can't read, a key two overrides both claim, or a universal key given to another command.

### Two keys in turn

A key can be two keys pressed one after the other, written with a space between them:
`"reload": ["g r"]`, `"toggle-density": ["Ctrl+Q Ctrl+D"]`. They work as in Vim:

- A key that starts no two-key shortcut acts at once, as it always did.
- A first key that does nothing by itself waits for the second, for as long as it takes.
- A first key that also does something by itself (`c` when `c a` is bound, or one of Vim's own
  motions such as `g` or `w`) waits `timeoutMs` (1000 when not set, Vim's `timeoutlen`) and then
  acts alone. The status line names such a key when the settings load.
- A second key that completes nothing lets the first act alone at once, and is then read as a
  key of its own. So with `g d` bound, `gg` still goes to the first line.
- Escape drops a waiting first key. So does moving into a text field.
- A universal key can't be either key of the two.

```json
"keymap": { "timeoutMs": 400, "overrides": { "reload": ["R", "g r"] } }
```

The shortcuts screen shows and removes two-key shortcuts, and records single keys.

In the shortcuts screen, press the keyboard button on a command's row and then the keys. A key
another command has asks first: **Replace** moves it, **Cancel** leaves both alone. The × on a
key removes it, the reset button puts the command back to the profile's keys, **Reset all** does
that for every command. **Save** writes the settings; **Cancel** or Escape throws the changes
away.
