/**
 * Replay a synthetic edit in the voucher form. Both revisions are additions
 * against the review base, so the old line is absent from the new patch's
 * removals. The path stays fixed, Git cannot map the rewritten line and the
 * saved text has no exact match. This isolates the final context check.
 */
(() => {
  const get = id => document.getElementById(id);
  const play = get('play');
  const reduce = matchMedia('(prefers-reduced-motion: reduce)');
  const host = document.querySelector('.window');
  window.mountRain(host);
  const pane = selector => host.querySelector(selector);
  const cases = [...document.querySelectorAll('.cases button')];
  const unchanged = [
    "import { Component, inject, input, output } from '@angular/core';",
    "import { VoucherService } from './voucher.service';",
    '',
    "@Component({ selector: 'app-voucher-form' })",
    'export class VoucherFormComponent {',
    '  private readonly vouchers = inject(VoucherService);',
    '  readonly accountId = input.required&lt;number&gt;();',
    '  readonly saved = output&lt;void&gt;();',
    '  amount = 0;'
  ];
  const original = ['// Submit a voucher', 'submit(): void {', 'this.save(this.amount);', 'this.saved.emit();', '}'];
  const revised = ['', 'apply(): void {', 'if (this.amount <= 0) return;', 'this.vouchers.record(this.accountId(), this.amount).subscribe();', '}'];
  const note = 'Reject non-positive amounts before sending.';
  const response = 'Added an amount check before the request.';
  const file = 'voucher-form.component.ts';
  const source = 'https://github.com/SumitPatel12/rain-diff/blob/acd038ac38f3358327b396fb7bc9bd4bb9cdca9e/crates/';
  let current = 0;
  let timer;
  let movement;

  const steps = [
    {
      title:'Save the excerpt', hint:'The reviewer comments on the new side of line 12.',
      event:'CodeSnapshot', target:'.rw-thread',
      detail:'Rain records the text, path, side and line range. The two nearest visible lines above and below form the context for later comparisons.',
      file:'rain-comments/src/ops.rs#L510-L532'
    },
    {
      title:'Reload on a copy', hint:'An agent replies while the worker checks the new patch.',
      event:'merge_anchors', target:'.rw-answer',
      detail:'The reply changes the live session. When the worker finishes, Rain merges its placement only if the live anchor still matches the one it copied. The reply survives.',
      file:'rain-comments/src/ops.rs#L1069-L1093'
    },
    {
      title:'Compare the revisions', hint:'The old text is gone. Git cannot map the rewritten line.',
      event:'ladder', target:'.original-line',
      detail:'Line 12 still exists. There is no exact match elsewhere and no evidence of a deletion. Rain now compares the four neighbors in the table below.',
      file:'rain-comments/src/ops.rs#L814-L858'
    }
  ];
  const orphaned = [
    {
      title:'Keep the original code', hint:'One match falls below half. The thread is orphaned.',
      event:'OrphanReason::ContentRewritten', target:'.rw-orphan',
      detail:'Rain saves the reason, last known commit and snapshot in an Orphan record. The thread keeps the agent’s new reply while the reviewer chooses a line.',
      file:'rain-comments/src/ops.rs#L853-L873'
    },
    {
      title:'Attach to line 13', hint:'The reviewer picks the request line and uses Attach here.',
      event:'attach_orphan_here', target:'.rw-thread',
      detail:'Rain uses the cursor’s file, side and line to replace the anchor and capture a fresh excerpt. The same thread keeps its original location and both messages.',
      file:'rain-app/src/app/conversation.rs#L334-L371'
    }
  ];
  const outdated = [
    {
      title:'Flag the changed code', hint:'Half the neighbors match. Rain marks the thread outdated.',
      event:'addressed_suggested', target:'.rw-orphan',
      detail:'This open thread has a reply and the agent spoke last. With the anchor outdated, Rain asks the reviewer to confirm whether the reply addressed the issue.',
      file:'rain-comments/src/ops.rs#L347-L354'
    },
    {
      title:'Confirm the fix', hint:'The reviewer checks the guard and selects Confirm.',
      event:'confirm_addressed', target:'.settled',
      detail:'Confirmation sets the state to Addressed and records the reviewer’s agreement. Rain moves the discussion to Settled and stops counting it as waiting.',
      file:'rain-comments/src/ops.rs#L338-L345'
    }
  ];
  const buttons = [...steps,...orphaned].map((_,index) => {
    const button = document.createElement('button');
    button.className = 'step';
    button.onclick = () => seek(index);
    get('sequence').append(button);
    return button;
  });

  /** Count matches at the same offsets, excluding the changed line itself. */
  function compare(keepSignature) {
    revised[1] = keepSignature ? original[1] : 'apply(): void {';
    let matches = 0;
    get('comparison').innerHTML = original.map((text,i) => {
      const same = original[i] === revised[i];
      if (i !== 2 && same) matches++;
      const value = i === 3 ? 'this.vouchers.record(…)' : revised[i] || '(blank)';
      return `<tr class="${i===2 ? 'anchor' : same ? 'match' : ''}">
        <td>${10+i}</td><td>${text}</td><td>${i===2 ? '→' : same ? '=' : '≠'}</td><td>${value}</td>
      </tr>`;
    }).join('');
    const enough = matches*2 >= original.length-1;
    steps.splice(3,2,...(enough ? outdated : orphaned));
    cases.forEach((button,i) => button.setAttribute('aria-pressed',Boolean(i) === keepSignature));
    buttons.forEach((button,i) => {
      button.innerHTML = `<i>${i+1}</i><b>${steps[i].title}</b><span>${steps[i].hint}</span>`;
    });
  }

  /** Rebuild just this example's thread, the affected code and its summary. */
  function renderWindow() {
    const loaded = current >= 3;
    const stale = loaded && steps[3] === outdated[0];
    const detached = loaded && !stale && current === 3;
    const confirmed = stale && current === 4;
    const moved = current === 4 && !stale;
    const line = moved ? 13 : 12;
    const waiting = current > 0 && !confirmed;
    const state = detached ? 'orphaned · content rewritten' : stale ? 'outdated' : '';
    const actions = detached ? ['Attach here','Close…'] : ['Reply','Ask','Resolve'];
    const card = `<div class="rw-card rw-thread">
      <div class="rw-row"><span class="rw-avatar rw-you">Y</span><b>you</b> comment &nbsp; L${line}
        ${stale ? '<span class="rw-tag rw-good">addressed?</span>' : ''}
        ${state ? `<span class="rw-tag rw-warning">${state}</span>` : ''}</div>
      ${detached ? `<div class="rw-body">last seen at a1b2c3d · ${file}</div>
        <div class="rw-snapshot">${original[2]}</div>` : ''}
      <div class="rw-body">${note}</div>
      ${current ? `<div class="rw-answer"><div class="rw-row"><span class="rw-avatar">C</span>
        <b>claude</b></div><div class="rw-body">${response}</div></div>` : ''}
      <div class="rw-row rw-tools">${actions.map(a => `<span class="rw-action">${a}</span>`).join('')}</div>
    </div>`;
    const strip = detached || stale && !confirmed;
    const body = (loaded ? revised : original).map((row,i) => row ? (i===2 || i===3 ? '    ' : '  ') + row : '');
    const rows = [...unchanged,...body,'}'];
    const code = rows.map((text,i) =>
      `<div class="rw-code ${i===11 ? 'original-line' : ''}"><span class="rw-number">${1+i}</span><span class="rw-good">+ </span>${text}</div>` +
      (1+i === line && !strip && !confirmed ? card : '')).join('');
    pane('.rw-reader .sample')?.remove();
    pane('.rw-file-head').insertAdjacentHTML('afterend',`<div class="sample">
      ${strip ? `<div class="rw-orphan">${stale ? '1 addressed? · 1 outdated' : '1 orphaned'} &nbsp; Hide ${card}</div>` : ''}
      ${code}</div>`);

    const section = confirmed ? 'Settled' : detached ? 'Orphaned' : stale ? 'Addressed? (confirm)' : waiting ? 'Your turn' : 'Yours';
    pane('.rw-conversation .sample')?.remove();
    pane('.rw-filters').insertAdjacentHTML('afterend',`<div class="sample">
      ${section === 'Your turn' ? '' : '<div class="rw-row rw-section">⌄ <b>Your turn</b> 0</div>'}
      <div class="rw-row rw-section ${confirmed ? 'settled' : ''}">${confirmed ? '›' : '⌄'} <b>${section}</b> 1</div>
      ${confirmed ? '' : `<div class="rw-summary">
        <div class="rw-row"><b>${current ? 'Claude' : 'You'}</b> comment
          <span class="rw-tag">${stale ? 'code changed' : state || 'open'}</span>
          <span class="rw-mono rw-clip rw-right rw-accent">${file}:${line}</span></div>
        <div>${current ? response : note}</div>
        ${detached ? `<div>last seen at a1b2c3d</div><div class="rw-excerpt">${original[2]}</div>
          <div><span class="rw-action">Attach here</span> &nbsp; Close…</div>` : ''}
        ${stale ? '<div><span class="rw-action">Confirm</span></div>' : ''}</div>`}
    </div>`);
    const count = waiting ? '1 waiting' : '';
    pane('.rw-heading .rw-tag').textContent = count;
    pane('.rw-selected .rw-tag').textContent = waiting ? '1' : '';
    pane('.rw-status').innerHTML = `<span>${current===1 || current===2 ? 'Reloading' : moved ? 'Attached to '+file+':13' : confirmed ? 'Confirmed addressed' : 'Conversation'}</span>
      <span class="rw-right rw-warning">${count}</span><span>Split</span>`;
  }

  // Leave the shared window and the other canvases unchanged.
  for (const selector of ['.rw-file-head','.rw-filters']) {
    const node = pane(selector);
    while (node.nextElementSibling) node.nextElementSibling.remove();
  }
  pane('.rw-presence').remove();
  pane('.rw-tray .rw-row:last-child').remove();
  pane('.rw-current .rw-tag').lastChild.textContent = '1';

  /** Align the spotlight with the live HTML at any viewer zoom level. */
  function bounds(node) {
    const parent = document.querySelector('.flow').getBoundingClientRect();
    const scale = parent.width / 2000;
    const box = node.getBoundingClientRect();
    return {x:(box.left-parent.left)/scale, y:(box.top-parent.top)/scale,
      width:box.width/scale, height:box.height/scale};
  }

  // Align a working control with each visible copy of the review action.
  function offerAction(id,selector) {
    const action = current === 3 && selector && pane(selector);
    const button = get(id);
    button.hidden = !action;
    if (!action) return;
    const {x,y,width,height} = bounds(action);
    Object.assign(button.style,{
      left:(x-4)+'px', top:(y-3)+'px', width:(width+8)+'px', height:(height+6)+'px'
    });
    button.textContent = action.textContent;
  }

  function show(index) {
    current = index;
    const step = steps[index];
    renderWindow();
    buttons.forEach((button, i) => {
      if (i === index) button.setAttribute('aria-current', 'step');
      else button.removeAttribute('aria-current');
    });
    get('counter').textContent = `Step 0${index+1} / 05`;
    get('event').textContent = step.event;
    get('explanation').textContent = step.detail;
    get('source').textContent = step.file.split('/').pop().replace('#L',' · ').split('-L')[0] + ' ↗';
    get('source').href = source + step.file;

    offerAction('review','.rw-summary .rw-action');
    offerAction('inline',steps[3] === orphaned[0] && '.rw-orphan .rw-tools .rw-action');
    const rect = bounds(pane(step.target));
    const summary = index === 3 ? bounds(pane('.rw-summary')) : rect;
    for (const [name,value] of Object.entries(rect)) {
      get('opening').setAttribute(name,value);
      get('focus').setAttribute(name,value);
      get('summary').setAttribute(name,summary[name]);
    }
    const path = `M${summary.x+summary.width} ${summary.y+summary.height/2} H1414 V${368.5+151*index} H1460`;
    get('line').setAttribute('d',path);
    get('halo').setAttribute('d',path);
    const packet = get('packet');
    movement?.cancel();
    packet.style.offsetPath = 'path("' + path + '")';
    if (!reduce.matches) movement = packet.animate([{offsetDistance:'0%'},{offsetDistance:'100%'}],{duration:1050});
  }

  function pause() {
    clearInterval(timer);
    timer = null;
    play.textContent = current === steps.length-1 ? '↻ Replay' : '▶ Play steps';
  }
  function seek(index) {
    if (!steps[index]) return;
    show(index);
    pause();
  }
  play.onclick = () => {
    if (timer) return pause();
    show(current === steps.length-1 ? 0 : current);
    play.textContent = 'Ⅱ Pause';
    timer = setInterval(() => {
      show(current+1);
      if (current === steps.length-1) pause();
    },4400);
  };
  get('inline').onclick = get('review').onclick = () => seek(4);
  cases.forEach((button,i) => button.onclick = () => {
    compare(Boolean(i));
    seek(3);
  });
  document.addEventListener('keydown', event => {
    if (event.altKey || event.metaKey || event.ctrlKey || event.target.closest('select,input')) return;
    if (event.key === 'ArrowLeft') seek(current-1);
    if (event.key === 'ArrowRight') seek(current+1);
    if (event.key === 'Escape') seek(0);
    if (event.key === ' ' && !event.target.closest('button,a')) {
      event.preventDefault();
      play.click();
    }
  });
  window.addEventListener('pagehide', () => {
    pause();
    history.replaceState({current,keep:steps[3]===outdated[0]},'');
  });
  compare(history.state?.keep ?? false);
  seek(history.state?.current ?? 0);
})();
