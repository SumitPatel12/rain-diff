/**
 * Exploded projection of the three native panes. The HTML and SVG guides
 * share an affine transform, so the hit areas stay anchored during a lift.
 */
(() => {
  const parts = [
    {
      region:'files', name:'Files', color:'var(--sea)', crate:'rain-app / changed_since_viewed',
      title:'Same path, new work?', model:'files', type:'TreeState', diagram:hunks,
      path:'rain-app/src/app/reload.rs#L223-L247',
      workflow:'stack.html#flow-3-1', action:'Trace a viewed mark',
      cases:[
        ['Edited hunk', 'The diff changed, so the file needs review. The letters represent hunk hashes. Comparing them reveals that only C is new.'],
        ['Reordered hunks', 'Swapping A and B changes the file hash. The file needs review again, but both hunk hashes still match the saved set.']
      ]
    },
    {
      region:'reader', name:'Diff reader', color:'var(--tint)', crate:'rain-diffview / DiffState::draw',
      title:'Split, but only one column?', model:'diff', type:'Block', diagram:layout,
      path:'rain-diffview/src/state.rs#L879-L909',
      workflow:'flow.html', action:'Follow a comment across a rewrite',
      cases:[
        ['Added file', 'The voucher form has no old side. Even with room for two columns, Rain gives the new file the full width.'],
        ['Modified', 'With room for two sides, Rain pairs similar edits. An inserted line leaves a gap on the left so later rows stay aligned.'],
        ['Narrow', 'When fewer than 60 code columns fit per side, Rain falls back to unified rows. The Split preference survives resizing.']
      ]
    },
    {
      region:'conversation', name:'Conversation', color:'var(--amber)', crate:'rain-app / ConvFilter::keeps',
      title:'Why three waiting?', model:'agent', type:'Answer', diagram:waiting,
      path:'rain-app/src/app/conversation.rs#L80-L119',
      workflow:'stack.html#flow-2-1', action:'Trace a question and its reply',
      cases:[
        ['All threads', 'The agent spoke last on the issue and orphaned note. F2 needs confirmation. Your own question and the settled nit do not count.'],
        ['Waiting filter', 'The filter keeps only Your turn and Addressed. The orphaned note still counts toward the badge, but the filter hides its Orphaned section.']
      ]
    }
  ];

  // Each drawing fits a 500 × 250 space. The example text under it also
  // communicates the outcome for readers who cannot see the illustration.
  const label = (x,y,text,style='',align='start') =>
    `<text x="${x}" y="${y}" class="${style}" text-anchor="${align}">${text}</text>`;

  /** A, B and C stand for three distinct hunk hashes in a two-hunk example. */
  function hunks(reordered) {
    const hunk = (x,y,id) => `<g transform="translate(${x} ${y})">
      <rect class="signal" width="153" height="62" rx="9"/>
      ${label(18,40,id,'mark')}
      <path stroke="currentColor" class="bar" d="M53 19h77M53 32h${{A:52,B:31,C:68}[id]}M53 45h39"/>
    </g>`;
    return label(23,30,'Viewed','caption-line') + label(324,30,'Reloaded','caption-line') +
      hunk(21,49,'A') + hunk(21,129,'B') +
      hunk(325,49,reordered ? 'B' : 'A') + hunk(325,129,reordered ? 'A' : 'C') +
      (reordered
        ? '<path class="trace" d="M174 80C252 80 248 160 325 160M174 160C252 160 248 80 325 80"/>'
        : '<path class="trace" d="M174 80H325M174 160H213M280 160H325"/>' + label(247,168,'≠','mark','middle')) +
      label(249,234,reordered ? '0 new hunks' : '1 new hunk','mark','middle');
  }

  /** Compare three files or widths without changing the Split preference. */
  function layout(scenario) {
    const split = scenario === 1;
    const lines = (x,width,rows) => rows.map((sign,i) => {
      if (!sign) return '';
      const y = 54+i*43;
      return `<rect x="${x}" y="${y}" width="${width}" height="38" rx="5"
        fill="var(--paper)" stroke="var(--line)" class="${sign==='·' ? '' : 'signal'}"/>
        ${label(x+14,y+27,sign,'mark')}
        <path class="bar" stroke="var(--muted)" d="M${x+50} ${y+19}h${(width-65)*[.84,.49,.69,.9][i]}"/>`;
    }).join('');
    if (split) return label(16,30,'Old','caption-line') + label(268,30,'New','caption-line') +
      lines(16,218,['·','−','','·']) + lines(266,218,['·','+','+','·']);
    return label(16,30,scenario ? 'Unified rows' : 'Only the new side','caption-line') +
      lines(16,468,scenario ? ['·','−','+','·'] : ['+','+','+','+']);
  }

  /** Compare the global waiting predicate with the conversation filter. */
  function waiting(filtered) {
    const names = ['Your turn','Addressed','Yours','Orphaned','Settled'];
    return label(14,29,'Section','caption-line') + label(285,29,'Badge','caption-line','middle') +
      label(434,29,'Listed','caption-line','middle') + names.map((name,i) => {
        const y = 62+i*40;
        const counted = [0,1,3].includes(i);
        const listed = !filtered || i < 2;
        const dot = (x,on) => `<circle cx="${x}" cy="${y}" r="12"
          stroke="${on?'currentColor':'var(--line)'}" stroke-width="2" fill="${on?'currentColor':'var(--paper)'}"/>
          ${on?`<path d="M${x-6} ${y}l4 4 8-9" stroke="var(--paper)" fill="none" stroke-width="3"/>`:''}`;
        return label(14,y+8,name,i===3 ? 'mark' : '') + dot(285,counted) + dot(434,listed);
      }).join('');
  }

  const find = selector => document.querySelector(selector);
  const panels = find('.panels');
  const floor = find('.floor');
  const range = find('.tools input');
  const angle = find('#angle');
  const isolate = find('#isolate');
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  window.mountRain(panels);

  let selected = 1;
  let preview = null;
  let pinned = false;
  let scenario = 0;
  let flat = false;
  let alone = false;
  const buttons = [];
  const panes = [];
  const guides = [];
  const targets = [];
  const heights = parts.map(() => 0);
  let animation;

  // Use layout dimensions before any transforms. The .rain-window is the
  // origin for both the projection and the straight-on detail view.
  function bounds(pane) {
    const x = pane.offsetLeft;
    const y = pane.offsetTop;
    return [[x, y], [x + pane.offsetWidth, y],
      [x + pane.offsetWidth, y + pane.offsetHeight], [x, y + pane.offsetHeight]];
  }

  function draw(animate = true) {
    cancelAnimationFrame(animation);
    const tilt = new DOMMatrix([.69, .24, -.45, .5, 450, 263]);
    const front = new DOMMatrix().translate(25, 105);
    const pane = panes[selected];
    const scale = 1.23;
    const detail = new DOMMatrix().translate(745, 555).scale(scale)
      .translate(-pane.offsetLeft - pane.offsetWidth / 2, -pane.offsetTop - pane.offsetHeight / 2);
    const matrix = alone ? detail : flat ? front : tilt;
    panels.style.transform = floor.style.transform = matrix.toString();
    floor.hidden = alone;
    panels.classList.toggle('separated', !flat && !alone &&
      (pinned || preview !== null || range.valueAsNumber > 0));
    for (const bar of panels.querySelectorAll('.rw-bar')) bar.style.visibility = alone ? 'hidden' : '';
    range.disabled = flat || alone;
    angle.textContent = alone || flat ? 'Tilt view' : 'Front view';
    isolate.textContent = alone ? 'Show all panes' : 'Isolate pane';
    isolate.setAttribute('aria-pressed', alone);

    // Lift in page coordinates, then map the displacement back to the pane.
    const inverse = matrix.inverse();
    const wanted = panes.map((node, i) => {
      node.style.visibility = alone && i !== selected ? 'hidden' : '';
      node.classList.toggle('muted', preview !== null && preview !== i && !alone);
      const raised = preview === i || (pinned && selected === i);
      node.classList.toggle('active', raised || alone);
      return flat || alone ? 0 : (148 + 62 * i) * range.valueAsNumber / 100 + (raised ? 136 - range.valueAsNumber * .9 : 0);
    });
    function frame() {
      let moving = false;
      panes.forEach((node, i) => {
        const delta = wanted[i] - heights[i];
        if (animate && !reduced.matches && Math.abs(delta) > .4) {
          heights[i] += delta * .26;
          moving = true;
        } else heights[i] = wanted[i];
        const lift = heights[i];
        node.style.transform = `translate(${-inverse.c * lift}px,${-inverse.d * lift}px)`;
        const corners = bounds(node).map(([x,y]) => matrix.transformPoint({x,y}));
        guides[i].setAttribute('d', lift ? corners.map(p => `M${p.x} ${p.y}v${-lift}`).join(' ') : '');
        // Keep a stable target while the pointer is over a raised pane.
        const baseline = flat || alone ? 0 : (148 + 62 * i) * range.valueAsNumber / 100;
        targets[i].setAttribute('points', corners.map(p => p.x + ',' + (p.y - baseline)).join(' '));
        targets[i].style.display = alone ? 'none' : '';
      });
      if (moving) animation = requestAnimationFrame(frame);
    }
    frame();
  }

  // The native scene contains one thread per section. The rounds list is
  // independent of thread filtering and stays visible in both cases.
  const conversation = panels.querySelector('.rw-conversation');
  for (const heading of [...conversation.querySelectorAll('.rw-section')].slice(2,5)) {
    heading.classList.add('filtered');
    if (heading.nextElementSibling.matches('.rw-summary')) heading.nextElementSibling.classList.add('filtered');
  }

  function compare(index) {
    scenario = index;
    const part = parts[selected];
    Array.from(find('#scenarios').children).forEach((button,i) => button.setAttribute('aria-pressed', index === i));
    find('#example').innerHTML = part.diagram(index);
    find('#message').textContent = part.cases[index][1];
    conversation.classList.toggle('waiting-only', part.region === 'conversation' && index === 1);
  }

  /** Pin a pane or release it on a second click. The last description stays visible. */
  function select(index, hold = true) {
    pinned = hold && !(pinned && selected === index);
    selected = index;
    const part = parts[selected];
    buttons.forEach((button, i) => {
      button.setAttribute('aria-pressed', pinned && i === selected);
      button.classList.toggle('current',i === selected);
    });
    find('.description').style.setProperty('--part', part.color);
    find('#package').textContent = part.crate;
    find('#subject').textContent = part.title;
    find('#scenarios').replaceChildren(...part.cases.map(([title],i) => {
      const choice = document.createElement('button');
      choice.textContent = title;
      choice.onclick = () => compare(i);
      return choice;
    }));
    compare(0);
    find('#guide').href = 'atlas.html#model-' + part.model;
    find('#guide').textContent = part.type + ' and API ↗';
    find('#workflow').href = part.workflow;
    find('#workflow').textContent = part.action + ' →';
    find('#code').textContent = part.path.split('/').pop().split('#')[0] + ' ↗';
    find('#code').href = 'https://github.com/SumitPatel12/rain-diff/blob/acd038ac38f3358327b396fb7bc9bd4bb9cdca9e/crates/' + part.path;
    const pane = panes[index];
    find('#dimension').textContent = `${part.name}   /   ${pane.offsetWidth} × ${pane.offsetHeight} pt`;
    draw();
  }

  parts.forEach((part, index) => {
    const pane = panels.querySelector(`[data-region="${part.region}"]`);
    const slot = document.createElement('div');
    slot.style.cssText = `left:${pane.offsetLeft}px;top:${pane.offsetTop}px;width:${pane.offsetWidth}px;height:${pane.offsetHeight}px`;
    floor.append(slot);
    const guide = document.createElementNS('http://www.w3.org/2000/svg','path');
    const target = document.createElementNS(guide.namespaceURI,'polygon');
    find('.guides').append(guide);
    find('.targets').append(target);
    const button = document.createElement('button');
    button.dataset.id = '0' + (index + 1);
    button.textContent = part.name;
    find('.parts').append(button);
    for (const item of [slot, guide, pane, button]) item.style.setProperty('--part', part.color);
    for (const item of [target, button]) {
      item.onclick = () => select(index);
      item.onpointerenter = e => { if (e.pointerType !== 'touch') { preview = index; draw(); } };
      item.onpointerleave = () => { preview = null; draw(); };
    }
    button.onfocus = () => { preview = index; draw(); };
    button.onblur = () => { preview = null; draw(); };
    buttons.push(button);
    panes.push(pane);
    targets.push(target);
    guides.push(guide);
  });
  range.oninput = () => draw(false);
  angle.onclick = () => { flat = !alone && !flat; alone = false; draw(false); };
  isolate.onclick = () => { alone = !alone; draw(false); };
  document.addEventListener('keydown', e => {
    if (e.key === 'Escape') {
      alone = flat = false;
      preview = null;
      range.value = 0;
      select(selected,false);
    }
  });
  // Reopen the same pane and example after a trip to its data sheet.
  window.addEventListener('pagehide', () => {
    history.replaceState({selected,scenario,flat,alone,pinned,separation:range.value},'');
  });
  function restore() {
    const saved = history.state;
    if (saved && parts[saved.selected]) {
      flat = saved.flat;
      alone = saved.alone;
      range.value = saved.separation;
      pinned = false;
      select(saved.selected,saved.pinned);
      compare(saved.scenario);
    } else select(selected,false);
    draw(false);
  }
  window.addEventListener('pageshow', () => requestAnimationFrame(() => draw(false)));
  restore();
})();
