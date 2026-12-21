/**
 * A window guide built around the 1440 × 900 conversation scene.
 * Each origin is in native screen pixels. The route continues in the
 * 2000 × 1414 print space, ending beside the note it identifies.
 * An optional focus point centers the magnifier separately when a
 * pointer starts at the edge of a wide thread.
 */
(() => {
  const notes = [
    {
      title: 'File filter', side: 'left', offset: 224,
      origin: [16, 65], route: 'H328 V236 H310',
      text: 'The filter narrows the list and diff together. Files you folded stay folded.',
      source: 'app/filter.rs#L50-L92',
    },
    {
      title: 'Review order', side: 'left', offset: 502,
      origin: [10, 159], route: 'H326 V514 H310',
      text: '<kbd>Space</kbd> marks this file viewed and skips to the next unread file in the filtered list.',
      source: 'app/nav.rs#L160-L189',
    },
    {
      title: 'Status line', side: 'left', offset: 790,
      origin: [8, 885], route: 'H326 V802 H310',
      text: 'Hints follow the panel. Here, <kbd>i</kbd> jumps to the next thread waiting on you.',
      source: 'view/status.rs#L73-L110',
    },
    {
      title: 'Dismissed threads', focus: [479, 810], side: 'below', offset: 352,
      origin: [303, 791], route: 'V1058 H556 V1098',
      text: 'Dismiss an issue with a reason, such as style. Rain keeps the discussion so you can reopen it.',
      source: 'app/comments.rs#L697-L722',
    },
    {
      title: 'Inline questions', focus: [513, 685], side: 'below', offset: 1078,
      origin: [893, 695], route: 'V1058 H1426 V1098',
      text: 'Press <kbd>?</kbd> on a selection to ask about the code. The question and its answer stay in one thread.',
      source: 'app/ask.rs#L161-L186',
    },
    {
      title: 'Diff layout', side: 'right', offset: 790,
      origin: [1431, 885], route: 'H1674 V802 H1690',
      text: 'Rain shows a unified diff if either side would have fewer than 60 columns.',
      source: 'app/layout.rs#L199-L217',
    },
    {
      title: 'Conversation', side: 'right', offset: 502,
      origin: [1424, 209], route: 'H1674 V514 H1690',
      text: 'Threads waiting for you come first, then fixes that need your confirmation.',
      source: 'app/conversation.rs#L80-L99',
    },
    {
      title: 'Finish review', side: 'right', offset: 224,
      origin: [1426, 22], route: 'H1674 V236 H1690',
      text: 'Rain flags unread “Must review” files, open questions and unsent drafts.',
      source: 'app/review.rs#L137-L205',
    },
  ];

  const page = document.querySelector('.atlas');
  const specimen = page.querySelector('.specimen');
  const sample = specimen.querySelector('.sample');
  const detail = page.querySelector('.detail');
  const crop = detail.querySelector('.crop');
  const pointers = page.querySelector('.pointers');
  const sourceBase = 'https://github.com/SumitPatel12/rain-diff/blob/acd038ac38f3358327b396fb7bc9bd4bb9cdca9e/crates/rain-app/src/';
  window.mountRain(sample);
  window.mountRain(crop);
  const scale = specimen.clientWidth / sample.clientWidth;
  sample.style.transform = `scale(${scale})`;

  /** Center a crop around a point, with an optional inset at both edges. */
  function cropOffset(point, size, limit, inset = 0) {
    return Math.min(limit - size - inset, Math.max(inset, point - size / 2));
  }

  /** Enlarge the original scene, keeping the crop inside the window at all four edges. */
  function magnify([x, y]) {
    detail.hidden = false;
    const zoom = 2.2;
    const width = detail.clientWidth / zoom;
    const height = detail.clientHeight / zoom;
    const left = cropOffset(x, width, sample.clientWidth);
    const top = cropOffset(y, height, sample.clientHeight);
    detail.style.left = cropOffset(x * scale, detail.clientWidth, specimen.clientWidth, 20) + 'px';
    detail.style.top = cropOffset(y * scale, detail.clientHeight, specimen.clientHeight, 20) + 'px';
    crop.style.transform = 'scale(' + zoom + ') translate(' + -left + 'px,' + -top + 'px)';
  }

  let pinned = null;
  const entries = notes.map((note, index) => {
    const [x, y] = note.origin;
    const startX = specimen.offsetLeft + x * scale;
    const startY = specimen.offsetTop + y * scale;
    const line = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    line.innerHTML = `<path class="leader" d="M${startX} ${startY} ${note.route}"/>
      <circle class="origin" cx="${startX}" cy="${startY}" r="7"/>`;
    pointers.append(line);

    const panel = document.createElement('div');
    panel.className = 'atlas-note ' + note.side;
    panel.style[note.side === 'below' ? 'left' : 'top'] = note.offset + 'px';
    panel.innerHTML = `
      <button type="button" aria-pressed="false">
        <span class="number">0${index + 1}</span>
        <strong>${note.title}</strong>
        <span class="explanation">${note.text}</span>
      </button>
      <a href="${sourceBase + note.source}" target="_blank" rel="noopener">${note.source.split('#')[0].split('/')[1]} ↗</a>`;
    page.querySelector('.notes').append(panel);
    const button = panel.querySelector('button');
    button.onpointerenter = event => {
      if (event.pointerType === 'mouse' && pinned === null) show(index);
    };
    button.onpointerleave = () => show(pinned);
    button.onfocus = () => { if (pinned === null && button.matches(':focus-visible')) show(index); };
    button.onblur = () => show(pinned);
    button.onclick = () => {
      pinned = pinned === index ? null : index;
      show(pinned);
    };
    return { line, button };
  });

  /** A preview follows hover or keyboard focus until the reader pins a detail. */
  function show(index) {
    entries.forEach(({ line, button }, i) => {
      line.classList.toggle('active', i === index);
      button.setAttribute('aria-pressed', String(pinned === i));
    });
    page.classList.toggle('inspecting', index !== null);
    if (index === null) detail.hidden = true;
    else magnify(notes[index].focus ?? notes[index].origin);
  }

  function release() {
    pinned = null;
    show(null);
  }
  specimen.onclick = release;
  document.addEventListener('keydown', event => { if (event.key === 'Escape') release(); });
})();
