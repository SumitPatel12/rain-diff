/**
 * The overview shows three landmarks per subsystem. Opening a sheet follows
 * one path through those landmarks and shows three cases that change the path.
 * Each citation is relative to crates/ at acd038a, including its line range.
 */
window.rainSections = (() => {
  const point = (icon, name, note, source) => ({ icon, name, note, source });
  const branch = (when, then, source) => ({ when, then, source });

  return {
    load: {
      title: 'Patch loading',
      summary: 'A worker turns Git changes into a review queue and keeps each hunk tied to its file as ranks change.',
      items: [
        point('git', 'Git comparison', 'The target and base define the patch.',
          'rain-app/src/load.rs#L217-L230'),
        point('loader', 'Load worker', 'Progress and results wake the UI separately.',
          'rain-app/src/load.rs#L517-L541'),
        point('queue', 'Review order', 'Tests sit beside the code they cover.',
          'rain-triage/src/lib.rs#L270-L287'),
      ],
      stages: [
        point('git', 'Resolve the target', 'Rain finds the repository root and resolves the requested comparison.',
          'rain-app/src/load.rs#L217-L230'),
        point('diff', 'Read the patch', 'A parallel Git count with whitespace ignored helps identify formatting-only files.',
          'rain-app/src/load.rs#L231-L247'),
        point('filter', 'Rank the files', 'Triage weighs moved code, rename similarity, formatting and prior ratings.',
          'rain-app/src/load.rs#L390-L410'),
        point('tree', 'Rebuild the index', 'Rain sorts files by rank and updates the file index for each moved block and hunk hash.',
          'rain-app/src/load.rs#L418-L430'),
      ],
      cases: [
        branch('A saved patch', 'The loader parses the patch file directly and checks for generated code.',
          'rain-app/src/load.rs#L190-L205'),
        branch('An edit during loading', 'Rain records the starting state before reading so it can detect the edit later.',
          'rain-app/src/load.rs#L217-L230'),
        branch('Two matching repo IDs', 'Loading stops. Rename a folder or open the repositories separately.',
          'rain-app/src/load.rs#L315-L323'),
      ],
      related: 'files',
    },

    files: {
      title: 'File navigation',
      summary: 'One filter narrows both the tree and the diff. Space follows the visible review order.',
      items: [
        point('tree', 'Repository tree', 'Single-folder chains share one row.',
          'rain-tree/src/model.rs#L125-L153'),
        point('filter', 'File filter', 'Matching files and their parents stay visible.',
          'rain-tree/src/model.rs#L214-L245'),
        point('check', 'Viewed marks', 'A mark tracks the path and the exact diff.',
          'rain-app/src/app/session.rs#L123-L139'),
      ],
      stages: [
        point('tree', 'Build the tree', 'Rain groups paths by repository and sorts folders before files.',
          'rain-tree/src/model.rs#L125-L153'),
        point('filter', 'Narrow the diff', 'The tree supplies matching file indices. The reader carries over folded files.',
          'rain-app/src/app/filter.rs#L50-L92'),
        point('check', 'Mark as viewed', 'Space marks and folds the file. Rain saves its diff hash and each hunk’s text hash.',
          'rain-app/src/app/session.rs#L141-L172'),
        point('queue', 'Find the next file', 'Rain skips accepted groups and wraps to the first unread file after the end of the list.',
          'rain-app/src/app/nav.rs#L160-L189'),
      ],
      cases: [
        branch('Current file filtered out', 'The reader jumps to the first match. Otherwise it keeps your place.',
          'rain-app/src/app/filter.rs#L17-L34'),
        branch('Only unread files shown', 'A newly viewed file stays in place until the filter updates.',
          'rain-tree/src/model.rs#L338-L358'),
        branch('The patch changes', 'A different diff hash makes the file unread again, even if its path is unchanged.',
          'rain-app/src/app/session.rs#L123-L139'),
      ],
      related: 'diff',
    },

    diff: {
      title: 'Diff rendering',
      summary: 'Rain aligns edits for the screen while preserving the original line numbers that anchor discussions.',
      items: [
        point('diff', 'Line pairing', 'Similar additions and deletions line up.',
          'rain-diffview/src/pairing.rs#L1-L7'),
        point('window', 'Split layout', 'Each side needs at least 60 code columns.',
          'rain-app/src/app/layout.rs#L16-L18'),
        point('syntax', 'Syntax chunks', 'Each side gets color in 128-line chunks.',
          'rain-diffview/src/lex.rs#L1-L35'),
      ],
      stages: [
        point('window', 'Measure the reader', 'Auto mode chooses a split view only when both sides fit. Otherwise it uses one column.',
          'rain-app/src/app/layout.rs#L199-L216'),
        point('diff', 'Align the edits', 'Similar lines pair without crossing, so an insertion need not offset the entire block.',
          'rain-diffview/src/pairing.rs#L1-L7'),
        point('loader', 'Mount nearby rows', 'The virtual list adds a quarter of a viewport as a buffer for scrolling.',
          'rain-diffview/src/view.rs#L428-L446'),
        point('syntax', 'Paint the changes', 'The reader draws syntax colors, word changes and annotations for nearby rows.',
          'rain-diffview/src/lib.rs#L1-L4'),
      ],
      cases: [
        branch('Added or deleted file', 'The single side uses the full reader width, even in split mode.',
          'rain-diffview/src/lib.rs#L1-L4'),
        branch('Over 16,384 possible pairs', 'Rain keeps lines in order to bound the cost of similarity comparisons.',
          'rain-diffview/src/pairing.rs#L14-L23'),
        branch('A line exceeds 10,000 bytes', 'The display cuts at a UTF-8 boundary. Copy still returns the complete line.',
          'rain-diffview/src/state.rs#L241-L253'),
      ],
      related: 'session',
    },

    session: {
      title: 'Review state',
      summary: 'The UI and HTTP server edit one session. Saved code excerpts help threads follow edits on reload.',
      items: [
        point('session', 'Shared session', 'A lock serializes writes from the UI and API.',
          'rain-core/src/session.rs#L468-L484'),
        point('disk', 'Autosave', 'Disk writes happen after the lock is released.',
          'rain-comments/src/store.rs#L378-L394'),
        point('thread', 'Thread anchors', 'Saved text helps recover a moved line range.',
          'rain-comments/src/ops.rs#L797-L840'),
      ],
      stages: [
        point('session', 'Apply an edit', 'The UI updates the session under lock, wakes listeners and schedules a save.',
          'rain-app/src/app/session.rs#L112-L121'),
        point('window', 'Refresh the UI', 'The UI checks version numbers before copying changes into its local view.',
          'rain-app/src/app/session.rs#L11-L39'),
        point('disk', 'Save a snapshot', 'The writer backs up the previous session and replaces the file atomically.',
          'rain-comments/src/store.rs#L220-L236'),
        point('thread', 'Relocate on reload', 'Rain checks the original lines, tries a Git line map, then searches for matching text.',
          'rain-comments/src/ops.rs#L797-L840'),
      ],
      cases: [
        branch('Two equally good matches', 'The thread becomes an orphan with an ambiguous location.',
          'rain-comments/src/ops.rs#L831-L841'),
        branch('A reply arrives mid-load', 'Rain merges the new anchors into the live threads so the reply survives.',
          'rain-comments/src/ops.rs#L1069-L1095'),
        branch('An older save runs late', 'The writer skips the stale snapshot to protect newer changes.',
          'rain-comments/src/store.rs#L220-L236'),
      ],
      related: 'api',
    },

    api: {
      title: 'Local API',
      summary: 'An agent can post a comment through the CLI. Rain updates the open review and alerts event listeners.',
      items: [
        point('cli', 'Agent CLI', 'rain comment add sends a JSON import.',
          'rain-cli/src/client.rs#L544-L567'),
        point('api', 'Local HTTP', 'Rain listens on a loopback address.',
          'rain-server/src/lib.rs#L350-L381'),
        point('watch', 'Event cursor', 'Listeners request changes since a sequence number.',
          'rain-server/src/routes/events.rs#L88-L118'),
      ],
      stages: [
        point('cli', 'Send a comment', 'The CLI posts JSON to /api/comment-imports with an optional repository selector.',
          'rain-cli/src/client.rs#L544-L567'),
        point('thread', 'Attach the excerpt', 'The server parses the import and adds source context when it can read the diff.',
          'rain-server/src/routes/compat.rs#L107-L126'),
        point('watch', 'Publish changes', 'A changed import emits events. The response lists the import ID, count and warnings.',
          'rain-server/src/routes/compat.rs#L127-L140'),
        point('window', 'Wake the UI', 'After releasing the session lock, the server signals changes and writes any snapshot.',
          'rain-server/src/mutation.rs#L90-L116'),
      ],
      cases: [
        branch('The same request retries', 'A matching idempotency key and fingerprint replay the stored reply.',
          'rain-server/src/mutation.rs#L50-L66'),
        branch('32 requests in flight', 'The next request gets HTTP 503. Long polls count toward the limit.',
          'rain-server/src/lib.rs#L27-L32'),
        branch('No event before timeout', 'The long poll returns changed=false. The listener can poll again.',
          'rain-server/src/routes/events.rs#L119-L151'),
      ],
      related: 'agent',
    },

    agent: {
      title: 'Agent handoff',
      summary: 'A question can go to an attached agent or a local command. Rain checks who owns the answer.',
      items: [
        point('notes', 'Thread question', 'Press ? on a thread to ask about it.',
          'rain-app/src/app/ask.rs#L172-L192'),
        point('agent', 'Agent claim', 'An agent can claim or release a question.',
          'rain-server/src/routes/compat.rs#L276-L302'),
        point('command', 'Command fallback', 'Waiting questions share a limited set of slots.',
          'rain-app/src/app/ask.rs#L597-L609'),
      ],
      stages: [
        point('thread', 'Queue the question', 'Rain checks the thread state and keeps one pending entry per thread.',
          'rain-app/src/app/ask.rs#L382-L395'),
        point('agent', 'Offer the handoff', 'With attached agents preferred, Rain checks availability and honors an existing claim.',
          'rain-app/src/app/ask.rs#L396-L434'),
        point('command', 'Run the fallback', 'If the handoff expires, an allowed command can run when a slot opens.',
          'rain-app/src/app/ask.rs#L597-L656'),
        point('check', 'Post the answer', 'Rain posts the reply only if the command still owns the question on an active thread.',
          'rain-app/src/app/ask.rs#L784-L807'),
      ],
      cases: [
        branch('The agent is busy', 'The handoff timer waits for earlier questions, up to an overall time limit.',
          'rain-app/src/app/ask.rs#L521-L546'),
        branch('A late agent claim', 'Rain stops the running command and discards its late output.',
          'rain-app/src/app/ask.rs#L566-L573'),
        branch('Fallback needs permission', 'Rain asks before sending the excerpt through the configured command.',
          'rain-app/src/app/ask.rs#L609-L625'),
      ],
      related: 'session',
    },
  };
})();
