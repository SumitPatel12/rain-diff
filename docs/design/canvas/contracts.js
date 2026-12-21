/**
 * Implementation notes keyed like rainSections. Each sheet covers four fields
 * of one Rust type and the calls that explain an observable review behavior.
 * Source ranges start at crates/ in acd038a. The zero-based flow and step
 * select the corresponding moment in rainWorkflows.
 */
window.rainContracts = (() => {
  const diff = 'rain-core/src/diff.rs';
  const tree = 'rain-tree/src/model.rs';
  const model = 'rain-diffview/src/model.rs';
  const pairing = 'rain-diffview/src/pairing.rs';
  const session = 'rain-core/src/session.rs';
  const mirror = 'rain-app/src/app/session.rs';
  const comments = 'rain-core/src/comments.rs';
  const ops = 'rain-comments/src/ops.rs';
  const imports = 'rain-comments/src/import.rs';
  const routes = 'rain-server/src/routes/compat.rs';
  const ask = 'rain-app/src/app/ask.rs';
  const field = (name, meaning, source) => ({name, meaning, source});
  const call = (name, note, source) => ({name, note, source});

  return {
    load: {
      title: 'From hunk to bytes',
      question: 'How does a hunk find a line without storing a string for every edit?',
      type: 'FileDiff',
      typeSource: diff + '#L39-L89',
      fields: [
        field('hunks', 'Each Hunk stores the first line index and the index just past its last line.',
          diff + '#L51-L61'),
        field('lines', 'Each LineRec stores two line numbers. Zero means the line is absent on that side.',
          diff + '#L39-L49'),
        field('text', 'Hunk headings and line bodies share one UTF-8 string per file.',
          diff + '#L74-L82'),
        field('max_columns', 'The widest line sets the width. A tab advances to the next four-column stop.',
          diff + '#L108-L129')
      ],
      calls: [
        call('FileDiffBuilder::push_hunk', 'Append the heading and start an empty range at the current end of the line list.',
          diff + '#L159-L179'),
        call('FileDiffBuilder::push_line', 'Append the text, record its byte offsets and extend the current hunk by one entry.',
          diff + '#L181-L204'),
        call('FileDiff::line_text', 'Pass a line index to borrow the bytes from start up to, but excluding, end.',
          diff + '#L85-L89')
      ],
      invariant: 'A hunk addresses records. A record addresses bytes. Mixing those offsets can slice through a multibyte character.',
      flow: 3, step: 1
    },
    files: {
      title: 'Two counts for one tree',
      question: 'Why can a folder show all its files as viewed while the review is still incomplete?',
      type: 'TreeState',
      typeSource: tree + '#L89-L122',
      fields: [
        field('files', 'A FileEntry holds the tag, comment count and viewed flag for one input file.',
          tree + '#L32-L52'),
        field('by_key', 'A path including its repository key maps to the same index across filter changes.',
          tree + '#L166-L183'),
        field('matches', 'One flag per file combines text, viewed, comment, repository and tag filters.',
          tree + '#L229-L253'),
        field('folders', 'Only files that pass the filter contribute to their parent folders’ counts.',
          tree + '#L256-L277')
      ],
      calls: [
        call('TreeState::apply', 'Rebuild the matching set. Clearing the filter restores the folders’ previous open states.',
          tree + '#L214-L227'),
        call('TreeState::set_viewed', 'Return false for a missing key or unchanged mark. Otherwise update the affected counts.',
          tree + '#L338-L358'),
        call('TreeState::progress', 'Sum viewed counts across all tags and report the full file count, even under a filter.',
          tree + '#L279-L288')
      ],
      invariant: 'With the unviewed filter active, marking a file updates progress immediately. The row stays until the next filter update.',
      flow: 2, step: 1
    },
    diff: {
      title: 'Pairing across an insertion',
      question: 'Can an inserted line shift the display without moving a saved comment?',
      type: 'Block',
      typeSource: model + '#L96-L107',
      fields: [
        field('d0', 'The block starts at this zero-based index in FileDiff.lines.',
          model + '#L128-L139'),
        field('a0', 'The additions start here. If a0 equals d0, no lines were removed.',
          model + '#L136-L143'),
        field('e', 'The first index past the added lines ends this block. Either run may be empty.',
          model + '#L96-L104'),
        field('by_text', 'True when matching by text produces a different alignment from pairing in order.',
          pairing + '#L194-L217')
      ],
      calls: [
        call('model::blocks', 'Scan each hunk once. Context lines separate adjacent runs of changes.',
          model + '#L126-L154'),
        call('Scratch::pair', 'Choose similar pairs in reading order. Skip the search above 16,384 candidate pairs.',
          pairing + '#L158-L193'),
        call('Pairing::partner', 'Look up the opposite index. An unpaired insertion has no partner on the old side.',
          pairing + '#L64-L77')
      ],
      invariant: 'Pairing changes only the layout. Each side keeps its line numbers, so a saved comment still refers to the same source line.',
      flow: 3, step: 3
    },
    session: {
      title: 'Two counters for one review',
      question: 'Can a reviewer mark a file viewed while an agent edits a thread?',
      type: 'Session',
      typeSource: session + '#L181-L201',
      fields: [
        field('threads', 'Each thread ties one anchor to an opening message and its ordered replies.',
          comments + '#L546-L558'),
        field('viewed', 'A file still counts as viewed only if repository, path and current diff hash match.',
          mirror + '#L128-L139'),
        field('version', 'The window compares this counter with its last read before copying session changes.',
          mirror + '#L11-L24'),
        field('comments_version', 'POST /api/comments checks baseVersion against this counter to detect stale edits.',
          imports + '#L493-L504')
      ],
      calls: [
        call('ops::set_viewed', 'Update the file hash and advance version. Repeating the same hash returns false.',
          ops + '#L377-L395'),
        call('set_hunks', 'Saving a different list of hunk marks advances version again, even for the same click.',
          mirror + '#L227-L236'),
        call('Session::bump_comments', 'A comment change advances both counters, so the window and comment clients can detect it.',
          session + '#L321-L324')
      ],
      invariant: 'A viewed mark alone cannot make a comment edit stale. On a stale base, Rain merges threads and reports conflicts by ID.',
      flow: 2, step: 0
    },
    api: {
      title: 'What a successful import means',
      question: 'Why can the server return HTTP 200 while the CLI exits with code 3?',
      type: 'ImportBody',
      typeSource: comments + '#L653-L693',
      fields: [
        field('file_path', 'Use filePath for a new thread or a reply addressed by position.',
          imports + '#L72-L89'),
        field('anchor', 'Send position with side old or new and a one-based line or inclusive range.',
          imports + '#L39-L54'),
        field('thread_id', 'For a reply, threadId takes precedence. Rain ignores a supplied position and span.',
          imports + '#L72-L89'),
        field('body', 'Whitespace alone fails validation. Rain trims both ends before applying the import.',
          imports + '#L90-L112')
      ],
      calls: [
        call('POST /api/comment-imports', 'Send an object or array. Expect 200 with importId or 400 for invalid import data.',
          routes + '#L107-L140'),
        call('import::apply_inner', 'An unknown thread ID adds a warning and skips that reply. Later entries can still apply.',
          imports + '#L243-L273'),
        call('warnings_exit', 'The add and reply commands print each warning to stderr and return 3 if any occurred.',
          'rain-cli/src/client.rs#L349-L360')
      ],
      invariant: 'In a 200 response, count includes skipped entries. Check changed and warnings to learn whether the batch edited the session.',
      flow: 0, step: 1
    },
    events: {
      title: 'Reading the event queue',
      question: 'Which number should the next watch send when a poll returns no events?',
      type: 'Event',
      typeSource: session + '#L380-L399',
      fields: [
        field('seq', 'The ring assigns each event a sequence number. This is separate from Session.version.',
          session + '#L578-L593'),
        field('kind', 'The kinds query selects events. An empty kinds value requests all types.',
          'rain-server/src/routes/events.rs#L77-L111'),
        field('author', 'For agent polls, the default excludes events by claude to avoid echoing replies.',
          'rain-server/src/routes/events.rs#L104-L123'),
        field('data', 'For imports, an ask carries question and threadId. A reply carries messageId.',
          routes + '#L72-L93')
      ],
      calls: [
        call('GET /api/events?kinds=ask', 'Include for=agent to refresh presence. Omitting kinds selects the legacy snapshot API.',
          'rain-server/src/routes/events.rs#L13-L24'),
        call('Shared::poll_events', 'Read matching records after since, the unfiltered head and any gap under one lock.',
          session + '#L618-L636'),
        call('rain watch', 'Reuse the returned seq for since. The command exits 0 on a match or 2 on an empty poll.',
          'rain-cli/src/client.rs#L948-L980')
      ],
      invariant: 'The ring holds 500 events. If gap is true, older changes have fallen out of the ring. A longer wait cannot recover them.',
      flow: 1, step: 2
    },
    agent: {
      title: 'Who owns the answer?',
      question: 'What if an attached agent claims a question after a local command has started?',
      type: 'Answer',
      typeSource: comments + '#L497-L544',
      fields: [
        field('status', 'Only Queued and Answering are pending. A claim can still arrive in either state.',
          comments + '#L497-L525'),
        field('by', 'An attached agent holds the claim only while status is Answering and by is attached.',
          ops + '#L190-L195'),
        field('message_id', 'The ID links the answer to a specific reply, even if more messages arrive later.',
          ops + '#L171-L188'),
        field('error', 'While queued, this can hold a wait reason or queue position, even before a failure.',
          ask + '#L609-L650')
      ],
      calls: [
        call('POST /api/comments/:id/claim', 'Send {} to claim or {"release":true} to return work. Check claimed and changed in the reply.',
          routes + '#L274-L303'),
        call('agent_overtook', 'Cancel the command. Keep waiting for the attached agent if it has only claimed the thread.',
          ask + '#L566-L590'),
        call('finish', 'Recheck the live thread under lock before appending stdout as a reply.',
          ask + '#L769-L808')
      ],
      invariant: 'A local result can post only while the thread is open or addressed and the launcher still owns the pending answer.',
      flow: 4, step: 3
    }
  };
})();
