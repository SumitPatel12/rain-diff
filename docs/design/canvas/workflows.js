// A step describes the direction of data, including responses to a waiting
// client. Source ranges refer to the Rain revision documented by this guide.
window.rainWorkflows = (() => {
  const client = 'rain-cli/src/client.rs';
  const app = 'rain-app/src/app/';
  const imports = 'rain-server/src/routes/compat.rs#L107-L140';
  const ask = app + 'ask.rs';
  const reload = app + 'reload.rs';
  const session = app + 'session.rs';
  const step = (from, to, payload, detail, source) => ({from, to, payload, detail, source});
  const question = step('reader', 'session', 'Question and line',
    'The reviewer asks about a line. Rain keeps the question on a thread and tracks its answer status.', ask + '#L382-L405');
  const answer = step('session', 'conversation', 'Updated conversation',
    'The window sees a new session version and copies the changes. The answer appears on the original thread.', session + '#L11-L39');
  return [
    {title:'Agent adds a comment', steps:[
      step('agent','cli','rain comment add',
        'The attached agent gives the CLI a file, a line and a comment for the running review.',client + '#L520-L557'),
      step('cli','api','POST /api/comment-imports',
        'The CLI converts the comment into an import and sends it to the local server. The CLI is a separate client.',client + '#L544-L567'),
      step('api','session','New review thread',
        'The server applies the import to the shared session, adds an excerpt when available and records the change.',imports),
      step('session','reader','Updated thread list',
        'The window checks the session version and refreshes the reader. The comment now sits beside the code.',session + '#L11-L39')
    ]},
    {title:'Ask an attached agent', steps:[
      question,
      step('session','api','Question event',
        'An agent already has a watch request open. The API reads the next matching event from the session.', 'rain-server/src/routes/events.rs#L1-L38'),
      step('api','cli','GET /api/events returns',
        'The waiting CLI receives a matching ask event and a sequence number for the next poll.',client + '#L951-L980'),
      step('cli','agent','Question and thread ID',
        'The watch command prints the event. The attached agent can claim the question and prepare its reply.',client + '#L966-L1007'),
      step('agent','cli','rain comment reply',
        'The agent supplies the answer and the original thread ID so Rain can associate the two.',client + '#L309-L339'),
      step('cli','api','Reply import',
        'The CLI posts the reply to the local comment import route.',client + '#L323-L352'),
      step('api','session','Answer on the thread',
        'Rain applies the reply and publishes the change for the window and other listeners.',imports),
      answer
    ]},
    {title:'Mark a file viewed', steps:[
      step('reader','session','File and hunk hashes',
        'Checking Viewed saves the file identity and hunk marks in the session. This action needs no agent or HTTP request.',session + '#L141-L172'),
      step('session','files','Viewed mark',
        'The file list reflects the viewed state. Rain can compare a later revision with what the reviewer saw.',session + '#L124-L172')
    ]},
    {title:'Reload after a commit', steps:[
      step('watch','reader','New commit notice',
        'The Git watcher detects a change. Rain shows a banner and keeps the existing diff open.',reload + '#L286-L311'),
      step('reader','loader','Reviewer requests reload',
        'The reviewer chooses Reload or presses Shift+R. The loader reads a fresh diff while the reader stays available.',reload + '#L142-L155'),
      step('loader','session','Updated anchors',
        'Rain matches threads on a copy. At installation it merges the anchor changes with edits made while loading.', 'rain-app/src/load.rs#L29-L58'),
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
        'Rain records the successful result on the question and updates its answer status.',ask + '#L769-L826'),
      answer
    ]}
  ];
})();
