// The four layers group packages by responsibility. Their vertical positions
// are independent of dependency direction and of the order a review runs in.
(() => {
  const source = 'https://github.com/SumitPatel12/rain-diff/blob/acd038ac38f3358327b396fb7bc9bd4bb9cdca9e/crates/';
  const traces = [
    {
      title: 'How a patch reaches the screen',
      steps: [
        ['Install the diff', 'The window takes the ranked files from the loader and builds a row layout for the reader.', 'rain-app/src/app/mod.rs#L437-L466'],
        ['Build the tree', 'The window combines files and tags from the diff with viewed marks and comment counts from the session.', 'rain-app/src/app/mod.rs#L472-L491'],
        ['Draw nearby rows', 'Rain draws the visible code and a small buffer around it. The full patch stays in memory as you scroll.', 'rain-diffview/src/lib.rs#L1-L4']
      ]
    },
    {
      title: 'How a new revision keeps the review intact',
      steps: [
        ['Read the change', 'A background worker resolves Git revisions and reads a fresh patch for each repository.', 'rain-app/src/load.rs#L217-L246'],
        ['Rank the files', 'Rain detects moves and formatting changes, then uses the triage order to sort files and their hashes together.', 'rain-app/src/load.rs#L390-L432'],
        ['Move the threads', 'Rain matches threads against the new diff on a copy of the session. The window merges the results with live edits.', 'rain-app/src/load.rs#L29-L58']
      ]
    },
    {
      title: 'How a comment survives a restart',
      steps: [
        ['Edit one session', 'The window and API take turns holding the same lock. A wake signal tells the window when another thread makes a change.', 'rain-core/src/session.rs#L468-L484'],
        ['Capture a snapshot', 'The saver serializes the session to JSON under the lock, then releases the lock before writing to disk.', 'rain-comments/src/store.rs#L379-L397'],
        ['Keep the latest write', 'Each snapshot carries a sequence number. An older snapshot cannot replace a newer one that already reached disk.', 'rain-comments/src/store.rs#L213-L239']
      ]
    },
    {
      title: 'How a question gets an answer',
      steps: [
        ['Offer the question', 'An idle attached agent gets time to claim a question. Rain records the answer status on the thread.', 'rain-app/src/app/ask.rs#L1-L7'],
        ['Check the fallback', 'If nobody claims it, an approved local command can run instead. Without an answerer, the question waits.', 'rain-app/src/app/ask.rs#L449-L514'],
        ['Keep one reply', 'If the agent answers while the local command is running, Rain stops that command and keeps the agent’s answer.', 'rain-app/src/app/ask.rs#L568-L591']
      ]
    }
  ];
  const drawing = document.querySelector('.plates');
  // SVG paints the top layer last. Match the controls' top-to-bottom order.
  const plates = [...drawing.querySelectorAll('g[data-layer]')].reverse();
  const buttons = [...document.querySelectorAll('.layers button')];
  const trace = document.querySelector('#trace');
  let selected = 0;

  let pinned = false;
  // Each leader joins a moving corner to a fixed label.
  drawing.querySelector('.leaders').innerHTML = buttons.map((_, i) =>
    `<g data-layer="${i}" transform="translate(0 ${192 + i * 192})">
      <path d="M1035 0H1102"/><circle cx="1035" cy="0" r="8"/>
    </g>`).join('');
  const leaders = [...drawing.querySelectorAll('.leaders g')];

  /** Stack the plates with a narrow visible edge until preview or selection. */
  function separate(preview = null) {
    const active = preview ?? selected;
    for (const [i, button] of buttons.entries()) {
      const lift = pinned || preview !== null
        ? Math.sign(i - active) * 14
        : (1.5 - i) * 162;
      plates[i].style.setProperty('--lift', lift + 'px');
      leaders[i].querySelector('path').setAttribute('d', `M1035 ${lift} 1102 0`);
      leaders[i].querySelector('circle').setAttribute('cy', lift);
      for (const node of [button, plates[i], leaders[i]]) {
        node.classList.toggle('preview', i === preview);
        node.classList.toggle('chosen', pinned && i === selected);
      }
    }
  }

  /** Pin one layer and expose the same ordered source links to all readers. */
  function select(index, hold = true) {
    pinned = hold && !(pinned && selected === index);
    selected = index;
    buttons.forEach((button, i) => button.setAttribute('aria-pressed', pinned && i === index));
    const { title, steps } = traces[index];
    trace.dataset.layer = index;
    const key = ['diff','load','session','agent'][index];
    trace.innerHTML = `<a class="sheet-link" href="atlas.html#${key}">Open illustrated guide</a>
      <h2><span>0${index + 1}</span>${title}</h2>
      <ol>${steps.map(([label, text, path]) => `
        <li><a href="${source + path}" target="_blank" rel="noopener" title="${path}">${label}</a>
        <p>${text}</p></li>`).join('')}</ol>`;
    separate();
  }

  for (const [i, plate] of plates.entries()) {
    const hit = document.createElementNS(drawing.namespaceURI, 'path');
    hit.setAttribute('class', 'hit');
    hit.setAttribute('stroke', 'none');
    hit.setAttribute('d', 'M45 121 400 0 1035 152V173L680 295 45 142Z');
    plate.querySelector('.slab').append(hit);
    for (const target of [buttons[i], hit]) {
      target.addEventListener('pointerenter', e => {
        if (e.pointerType !== 'touch') separate(i);
      });
      if (target === buttons[i]) target.addEventListener('pointerleave', () => separate());
      target.addEventListener('click', () => select(i));
    }
    buttons[i].addEventListener('focus', () => separate(i));
    buttons[i].addEventListener('blur', () => separate());
  }
  // Keep the preview open across the air between moving plates.
  drawing.addEventListener('pointerleave', () => separate());
  document.addEventListener('keydown', e => {
    if (e.key === 'Escape') select(selected,false);
  });
  select(selected,false);
})();
