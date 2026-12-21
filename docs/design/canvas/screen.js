// HTML reconstruction of Rain's conversation scene with fixtures/story.patch.
// The sample data comes from seed_threads and App::seed_conversation.
// All markup is local and static. No user input is interpreted as HTML.
(() => {
  const paths = {
    sidebar: 'M6 3v10M4 3h8a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z',
    search: 'M10.5 10.5 14 14M11.5 7a4.5 4.5 0 1 1-9 0 4.5 4.5 0 1 1 9 0',
    filter: 'M2.5 3h11l-4.2 5v4.5l-2.6-1.3V8z',
    tour: 'M5 12.5h4.5a2.5 2.5 0 0 0 0-5h-3a2.5 2.5 0 0 1 0-5H11M5 12.5a1.5 1.5 0 1 1-3 0a1.5 1.5 0 1 1 3 0M14 3.5a1.5 1.5 0 1 1-3 0a1.5 1.5 0 1 1 3 0',
    chat: 'M2.5 3.5h11v7h-6l-3 2.5v-2.5h-2z',
    tree: 'M3 2.5v9h3M3 6h3M7 4.5h6v3H7zM7 10h6v3H7z',
    down: 'm4.5 6 3.5 3.5L11.5 6',
    right: 'm6 4.5 3.5 3.5L6 11.5',
    close: 'm4 4 8 8m-8 0 8-8',
    check: 'm3.5 8.5 3 3 6-7',
    copy: 'M6 6h7v7H6zM5 10H2V3h8v2',
    fold: 'M3 3v10m10-5H6m3-3L6 8l3 3'
  };
  const icon = name => `<svg class="rw-icon" width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
    <path d="${paths[name]}" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
  </svg>`;
  const tag = (label, color = 'muted') => `<span class="rw-tag rw-${color}">${label}</span>`;
  const actions = (...names) => names.map(name => `<span class="rw-action">${name}</span>`).join('');
  const author = (you = false) => `<span class="rw-avatar ${you ? 'rw-you' : ''}">${you ? 'Y' : 'C'}</span>`;
  const path = 'app/src/app/vouchers/voucher-form.component.ts';
  const excerpt = 'var total = calc.Sum(payments);<br>return total;';
  const orphaned = 'N2 note: the total is summed here, before vouchers exist.';
  const question = "Why isn't RefreshTotal inside the same unit of work?";
  const reply = 'Also cap it at the account total?';

  const toolbar = `
    <div data-region="toolbar" class="rw-bar rw-toolbar">
      <span class="rw-row rw-brand"><svg class="rw-icon" width="22" height="22" aria-hidden="true">
        <path d="M8 5.5 6 10.5M12.5 5.5l-3 7.5M16 8.5l-2 5M10 14.5 9 17" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>
      </svg>Rain</span>
      ${icon('sidebar')}<span class="rw-bold">scene</span>
      <span class="rw-right rw-meter"></span><span class="rw-danger">Must 0/6</span>
      <span>0 / 8 viewed</span><span class="rw-more">···</span><span class="rw-primary">Finish review…</span>
    </div>`;

  function file(name, count, removed = 0, folder = '', selected = false) {
    const language = name.endsWith('.cs') ? 'cs' : name.includes('service.ts') ? 'service' : 'ts';
    return `<div class="rw-row rw-file ${selected ? 'rw-current' : ''}">
      <span class="rw-${language}">${language === 'cs' ? 'C♯' : ''}</span>
      <span>${name}</span><span class="rw-muted rw-clip">${folder}</span>
      <span class="rw-mono rw-right rw-good">+${count}</span><span class="rw-mono rw-danger">−${removed}</span>
      ${selected ? tag(icon('chat') + '5', 'accent') : ''}
    </div>`;
  }

  const files = `
    <div data-region="files" class="rw-panel rw-files">
      <div class="rw-row rw-filter"><span class="rw-row">${icon('search')}Filter files<span class="rw-right">${icon('close')}</span></span>${icon('filter')}</div>
      <div class="rw-row rw-group">${icon('down')}<span class="rw-bold">Real changes</span>8<span class="rw-right">${icon('check')}</span>${icon('tree')}</div>
      <div class="rw-row rw-bucket">${icon('down')}<span class="rw-danger">Must review</span>0 of 6 viewed</div>
      ${file('voucher-…nent.ts', 15, 0, '', true)}
      ${file('voucher.service.ts', 11, 0, '…chers')}
      ${file('VouchersController.cs', 8)}
      ${file('Voucher.cs', 12, 0, '…er · src/Data')}
      ${file('2026010100…Voucher.cs', 12)}
      ${file('VoucherService.cs', 5, 0, '…rvices')}
      <div class="rw-row rw-bucket">${icon('down')}Review &nbsp;0 of 2 viewed</div>
      ${file('account-pag…mponent.ts', 3, 1)}
      ${file('AccountService.cs', 30, 24)}
      <div class="rw-tray">
        <div class="rw-row">${icon('right')}Generated <span class="rw-muted">2</span><span class="rw-right rw-action">Accept 2</span></div>
        <div class="rw-row">${icon('right')}<span class="rw-warning">Waiting on you</span>3</div>
      </div>
    </div>`;

  const time = `<span class="rw-right rw-row rw-time">13:13 &nbsp; ${icon('fold')}</span>`;
  const decisions = '<span class="rw-right">Agree &nbsp;&nbsp;&nbsp; Dismiss &nbsp;&nbsp;&nbsp; Defer &nbsp;</span>';
  const reader = `
    <div data-region="reader" class="rw-panel rw-reader">
      <div class="rw-row rw-tabs">
        <div class="rw-row rw-switch"><span>Overview</span><span class="rw-on">Changes &nbsp;10</span></div>
        <span class="rw-right">${icon('search')}</span>${icon('tour')}Tour
        <span class="rw-row rw-selected">${icon('chat')}Conversation ${tag('3','warning')}</span>
      </div>
      <div class="rw-row rw-compare">Compare:
        <div class="rw-row rw-switch"><span class="rw-on">Base</span><span>Round 1 (latest)</span></div>
      </div>
      <div class="rw-row rw-file-head">
        ${icon('down')}<span>app/src/app/vouchers/<span class="rw-bold">voucher-form.component.ts</span></span>
        ${icon('copy')}${tag('M','danger')}
        <span class="rw-mono"><span class="rw-good">+15</span> <span class="rw-danger">−0</span> <span class="rw-good">Added</span></span>
        <span class="rw-row rw-right rw-action"><span class="rw-box"></span>Viewed</span><span class="rw-more">···</span>
      </div>
      <div class="rw-orphan">
        1 orphaned &nbsp;&nbsp; Hide
        <div class="rw-card">
          <div class="rw-row"><span class="rw-ring"></span><span class="rw-bold">claude</span>comment
            <span class="rw-clip">${orphaned}</span>${tag('orphaned · content rewritten','warning')}</div>
          <div>last seen at a1b2c3d · ${path}</div>
          <div class="rw-snapshot">│ var total = calc.Sum(payments);<br>│ return total;</div>
          <div class="rw-row">${actions('Attach here','Close…')}</div>
        </div>
      </div>
      <div class="rw-code"><span class="rw-number">1</span><span class="rw-good">+ </span><span class="rw-key">import</span> { <span class="rw-type">Component</span>, inject, input, output } <span class="rw-key">from</span> <span class="rw-str">'@angular/core'</span>;</div>
      <div class="rw-card rw-thread">
        <div class="rw-row">${author()}<span class="rw-bold">claude</span><span class="rw-danger">F1 issue</span>${tag('blocking','danger')} L1 ${tag('waiting on you','warning')}${time}</div>
        <div class="rw-body">The amount is not validated before it is stored. Reject zero and negative<br>vouchers.</div>
        <div class="rw-answer">
          <div class="rw-row">${author(true)}<span class="rw-bold">you</span> 13:13 &nbsp; · Edit</div>
          <div class="rw-body">Good catch, adding a guard.</div>
        </div>
        <div class="rw-answer">
          <div class="rw-row">${author()}<span class="rw-bold">claude</span> 13:13</div>
          <div class="rw-body">${reply}</div>
        </div>
        <div class="rw-row rw-tools">${actions('Reply','Ask','Resolve')}${decisions}</div>
      </div>
      <div class="rw-card rw-thread rw-question">
        <div class="rw-row">${author(true)}<span class="rw-bold">you</span><span class="rw-accent">question</span>L1${time}</div>
        <div class="rw-body">${question}</div>
        <div class="rw-row rw-pending"><span class="rw-ring"></span>Claude is answering… 0 s<span class="rw-right">Cancel the answer</span></div>
        <div class="rw-row rw-tools">${actions('Reply','Ask','Resolve','Delete')}</div>
      </div>
      <div class="rw-card rw-thread rw-closed">
        <div class="rw-row">${author()}<span class="rw-bold">claude</span>F4 nit &nbsp;L1${tag('dismissed · style')}${time}</div>
        <div class="rw-body">trailing space.</div>
        <div class="rw-row rw-tools">${actions('Reply','Ask','Reopen')}${decisions}</div>
      </div>
    </div>`;

  function thread(title, kind, state, message, tools, mine = false) {
    return `
      <div class="rw-row rw-section">${icon('down')}<span class="${title === 'Orphaned' ? 'rw-danger' : 'rw-bold'}">${title}</span>1</div>
      <div class="rw-summary">
        <div class="rw-row">${author(mine)}<span class="rw-bold">${mine ? 'You' : 'Claude'}</span>
          ${tag(kind, kind === 'issue' ? 'danger' : kind === 'question' ? 'accent' : 'muted')}${state}
          <span class="rw-mono rw-accent rw-clip rw-right">voucher-form.component.ts:1</span>
        </div>
        <div class="rw-clip">${message}</div>
        ${tools}
      </div>`;
  }

  const more = `<div class="rw-row rw-muted">Show more ${icon('down')}</div>`;
  const conversation = `
    <div data-region="conversation" class="rw-panel rw-conversation">
      <div class="rw-row rw-heading"><span class="rw-bold">Conversation</span>${tag('3 waiting','warning')}<span class="rw-right">${icon('close')}</span></div>
      <div class="rw-row rw-presence"><span class="rw-dot rw-accent"></span>Claude working on voucher-form.component.ts:1 · 0 s ago</div>
      <div class="rw-row rw-filters"><span>All</span><span>Waiting</span><span>Agent</span><span>Mine</span><span>State ${icon('down')}</span></div>
      ${thread('Your turn','issue','',reply,more)}
      ${thread('Addressed? (confirm)','question',tag('addressed in d4e5f6a','good'),
        "F2 question: Should this run inside the account's unit of work?",
        more + '<div class="rw-muted">' + actions('Confirm') + ' &nbsp; Reopen</div>')}
      ${thread('Yours','question',tag('Claude is answering…'),question,'',true)}
      ${thread('Orphaned','comment',tag('orphaned · content rewritten','danger'),orphaned,
        `<div class="rw-muted">last seen at a1b2c3d:</div><div class="rw-excerpt">${excerpt}</div>
         <div class="rw-muted">${actions('Attach here')} &nbsp; Close…</div>`)}
      <div class="rw-row rw-section">${icon('right')}<span class="rw-bold">Settled</span>1</div>
      <div class="rw-row rw-section">${icon('down')}<span class="rw-bold">Rounds</span>1</div>
      <div class="rw-summary">Round 1</div>
    </div>`;

  const status = `
    <div data-region="status" class="rw-bar rw-status">
      <span>Conversation</span><span><span class="rw-keycap">i</span> next waiting</span><span><span class="rw-keycap">a</span> confirm</span>
      <span><span class="rw-star">✳</span> &nbsp;claude: F4 nit: trailing space.</span>
      <span class="rw-right rw-warning">3 waiting</span>
      <span class="rw-row"><span class="rw-dot rw-accent"></span>working · voucher-form.component.ts:1</span>
      <span>Split ${icon('down')}</span>
    </div>`;

  /**
   * Replace the host contents with a static, selectable 1440 × 900 window.
   * The host controls scale and positioning. Inspect the five [data-region]
   * elements to highlight a panel or align a callout. The replica has no
   * native actions, network connection or shared mutable state.
   * @param {Element} host Dedicated container for the window.
   */
  window.mountRain = function mountRain(host) {
    host.innerHTML = `<div class="rain-window">${toolbar}${files}${reader}${conversation}${status}</div>`;
  };
})();
