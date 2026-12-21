// A step describes the direction of data, including responses to a waiting
// client. Source ranges refer to the Rain revision documented by this guide.
window.rainWorkflows = (() => {
  const client = 'rain-cli/src/client.rs';
  const app = 'rain-app/src/app/';
  const imports = 'rain-server/src/routes/compat.rs#L107-L140';
  const ask = app + 'ask.rs';
  const reload = app + 'reload.rs';
  const session = app + 'session.rs';
  // Override the receiving component's default guide when the payload
  // explains the step better. A watch and an import both reach the API.
  const step = (from, to, payload, detail, source, model) => ({from, to, payload, detail, source, model});
  const question = step('reader', 'session', 'Question and line',
    'The inline card and Conversation read one thread. Its Answer records who owns the question while the reply is pending.', ask + '#L382-L405', 'agent');
  const answer = step('session', 'conversation', 'Updated conversation',
    'The session version changes. One reply updates the inline card and moves the question from Yours to Your turn.', session + '#L11-L39', 'session');
  return [
    {title:'Agent adds a comment', steps:[
      step('agent','cli','rain comment add',
        'The agent flags a missing NaN check on the new side of line 12. The CLI sends a path and position, without opening a second window.',client + '#L520-L557'),
      step('cli','api','POST /api/comment-imports',
        'The local server accepts an object or a batch. HTTP 200 can still carry warnings, which cause the CLI to exit with code 3.',client + '#L349-L360'),
      step('api','session','New review thread',
        'The server captures a code excerpt if the diff is available. It emits events only when the import changes the session.',imports),
      step('session','reader','Updated thread list',
        'The UI compares versions and refreshes its local copy. A thread change also rebuilds tree badges and inline annotations.',session + '#L11-L39', 'session')
    ]},
    {title:'Ask an attached agent', steps:[
      question,
      step('session','api','Question event',
        'An open watch reads the ask event from a separate in-memory queue. Its sequence number is independent of the session version.', 'rain-server/src/routes/events.rs#L80-L144', 'events'),
      step('api','cli','GET /api/events?kinds=ask',
        'The watch includes for=agent to refresh its heartbeat. The CLI receives a question and a cursor for its next poll.',client + '#L951-L980', 'events'),
      step('cli','agent','Question and thread ID',
        'The watch delivers the ID. To take ownership, the agent sends a separate POST /api/comments/:id/claim through the CLI.','rain-server/src/routes/compat.rs#L274-L303'),
      step('agent','cli','rain comment reply',
        'The agent supplies the answer and the original thread ID so Rain can associate the two.',client + '#L309-L339'),
      step('cli','api','Reply import',
        'Rain uses the same import route for replies and new threads. An unknown thread ID produces a warning and leaves the review unchanged.',client + '#L323-L352'),
      step('api','session','Answer on the thread',
        'The reply changes both version counters. A client editing a different thread can still merge its changes by thread ID.',imports),
      answer
    ]},
    {title:'Mark a file viewed', steps:[
      step('reader','session','File and hunk hashes',
        'Viewed folds the file in the full and filtered readers. Rain saves the file hash and hunk marks directly in the shared session.',session + '#L141-L172'),
      step('session','files','Viewed mark',
        'The checkbox advances to the next open file in the stream. Space instead looks for the next unread file in review order.',app + 'nav.rs#L198-L219')
    ]},
    {title:'Reload after a commit', steps:[
      step('watch','reader','New commit notice',
        'The Git watcher detects a change. Rain shows a banner and keeps the existing diff open.',reload + '#L286-L311', 'load'),
      step('reader','loader','Reviewer requests reload',
        'The reviewer chooses Reload or presses Shift+R. The loader reads a fresh diff while the reader stays available.',reload + '#L142-L155'),
      step('loader','session','Updated anchors',
        'Four threads in this example have saved excerpts. One inserted line shifts all four. Rain merges the anchors with any live edits.', 'rain-app/src/load.rs#L29-L58'),
      step('session','reader','Review restored',
        'The window updates the review and tries to restore the previous file, line and reading position.',reload + '#L178-L219')
    ]},
    {title:'Use a local answer command', steps:[
      question,
      step('session','queue','Unclaimed question',
        'In this example no attached agent takes the question. Rain has an approved local command and a free slot.',ask + '#L449-L514'),
      step('queue','command','Prompt and code context',
        'Rain builds the prompt from the thread and loaded code, then starts the configured command.',ask + '#L657-L708'),
      step('command','queue','Command output',
        'The command returns an answer. If an attached agent has already answered, Rain discards the late result.',ask + '#L566-L591'),
      step('queue','session','Completed answer',
        'Rain records the successful result on the question and updates its answer status.',ask + '#L769-L826', 'agent'),
      answer
    ]}
  ];
})();

/** Deep links use one-based workflow and step numbers. Ignore unknown steps. */
window.readRainStep = (hash = location.hash) => {
  const match = /^#flow-(\d+)-(\d+)$/.exec(hash);
  if (!match) return null;
  const flow = Number(match[1])-1;
  const step = Number(match[2])-1;
  return window.rainWorkflows[flow]?.steps[step] ? {flow,step} : null;
};

/**
 * Remember the last step without adding a browser history entry per packet.
 * Keep transient choices (e.g. pinned layer) on the current page entry only.
 * File viewers which restrict URL updates can still follow the explicit links.
 */
window.saveRainStep = (flow,step,extra = {}) => {
  const hash = flow < 0 ? '' : '#flow-'+(flow+1)+'-'+(step+1);
  const url = new URL(location.href);
  url.hash = hash;
  try { history.replaceState({...extra,hash},'',url); } catch { /* Restricted file viewer. */ }
};
