/**
 * Illustrative states of Rain's Conversation scene, in rainWorkflows order.
 * A request can cross several boundaries before Rain has anything new to
 * paint. Reuse the current frame during those steps, including while paused.
 */
(() => {
  const rendered = new WeakMap();
  const scenes = [
    {draw:comment, states:['guard', 'guard', 'guard', 'imported']},
    {draw:question, states:['queued', 'queued', 'queued', 'claimed', 'claimed', 'claimed', 'claimed', 'attached']},
    {draw:viewed, states:['checked', 'viewed']},
    {draw:reload, states:['notice', 'loading', 'loading', 'installed']},
    {draw:question, states:['unclaimed', 'unclaimed', 'running', 'running', 'running', 'launcher']}
  ];

  function highlight(...elements) {
    for (const element of elements) element.classList.add('rw-change');
  }

  function presence(find, state) {
    const active = state === 'working';
    const time = state === 'offline' ? '' : ' · 0 s ago';
    const suffix = active ? ' on voucher-form.component.ts:1' : '';
    const description = find('.rw-presence');
    description.lastChild.data = 'Claude ' + state + suffix + time;
    const status = find('.rw-status .rw-row');
    status.lastChild.data = active ? 'working · voucher-form.component.ts:1' : state;
    for (const label of [description,status]) {
      label.querySelector('.rw-dot').classList.toggle('rw-accent',active);
    }
  }

  // waiting_on_user counts the orphan and confirmation as well as Your turn.
  // A new thread and an answer both add one waiting item, but only the new
  // thread changes the file badge. See rain-comments/src/ops.rs.
  function yourTurn(find, row) {
    const heading = find('.rw-section');
    heading.lastChild.data = '2';
    heading.nextElementSibling.after(row);
    find('.rw-selected .rw-tag').textContent = '4';
    find('.rw-tray .rw-row:last-child').lastChild.data = '4';
    find('.rw-status .rw-warning').textContent = '4 waiting';
    find('.rw-heading .rw-tag').textContent = '4 waiting';
    highlight(row,find('.rw-heading .rw-tag'));
  }

  // Added lines from story.patch. Reuse the window's native line numbers and
  // color only the keywords, leaving source text as text nodes.
  function addedLines(find, first, lines) {
    const code = find('.rw-code');
    return lines.map((line,i) => {
      const row = code.cloneNode(false);
      row.append(code.firstElementChild.cloneNode(), code.children[1].cloneNode(true));
      row.firstElementChild.textContent = i+first;
      row.classList.add('rw-source');
      for (const [index,text] of line.split(/\b(import|from|export|class|private|readonly|this|return|if|public|async|await)\b/).entries()) {
        if (index%2 === 0) row.append(text);
        else {
          const keyword = document.createElement('span');
          keyword.className = 'rw-key';
          keyword.textContent = text;
          row.append(keyword);
        }
      }
      return row;
    });
  }

  // In the continuous reader the next files follow the current hunk. These
  // excerpts also show the two separate writes discussed in the question.
  function service(find) {
    const header = find('.rw-file-head').cloneNode(true);
    header.querySelector('.rw-bold').textContent = 'voucher.service.ts';
    header.querySelector('.rw-good').textContent = '+11';
    const rows = addedLines(find,1,[
      "import { HttpClient } from '@angular/common/http';",
      "import { Injectable, inject } from '@angular/core';", '',
      "@Injectable({ providedIn: 'root' })",
      'export class VoucherService {',
      '  private readonly http = inject(HttpClient);', '',
      '  record(accountId: number, amount: number) {',
      '    return this.http.post(`/api/accounts/${accountId}/voucher`, { amount });',
      '  }', '}'
    ]);
    return [header,...rows];
  }

  function controller(find) {
    const header = find('.rw-file-head').cloneNode(true);
    const name = header.querySelector('.rw-bold');
    name.previousSibling.data = 'server/src/Api/';
    name.textContent = 'VouchersController.cs';
    header.querySelector('.rw-mono').innerHTML = '<span class="rw-good">+8</span> <span class="rw-danger">−0</span>';
    const rows = addedLines(find,20,[
      '    [HttpPost("{id}/voucher")]',
      '    public async Task<IActionResult> RecordVoucher(int id, VoucherDto dto)',
      '    {',
      '        if (dto.Amount <= 0) return BadRequest();',
      '        await _vouchers.RecordVoucher(id, dto.Amount);',
      '        await _accounts.RefreshTotal(id);',
      '        return Ok();',
      '    }'
    ]);
    return [header,...rows];
  }

  // Start with lines 9–15 of the fixture in view. The CLI import targets the
  // guard itself. The API's receipt alone doesn't put a comment in the reader.
  function comment(find, state) {
    const rows = addedLines(find,9,[
      '  amount = 0;', '', '  submit(): void {', '    if (this.amount <= 0) return;',
      '    this.vouchers.record(this.accountId(), this.amount).subscribe(() => this.saved.emit());',
      '  }', '}'
    ]);
    const card = find('.rw-closed');
    const tools = find('.rw-thread .rw-tools');
    find('.rw-reader').replaceChildren(find('.rw-tabs'),find('.rw-compare'),find('.rw-file-head'),find('.rw-orphan'),...rows,...service(find));
    if (state !== 'imported') return [];

    const body = 'NaN passes this check. Reject non-finite amounts too.';
    card.classList.replace('rw-closed','rw-import');
    const header = card.firstElementChild;
    header.replaceChildren(header.querySelector('.rw-avatar'),header.querySelector('.rw-bold'),
      'comment L12',tools.parentNode.querySelector('.rw-warning'),header.querySelector('.rw-time'));
    card.querySelector('.rw-body').textContent = body;
    card.lastElementChild.replaceWith(tools);
    rows[3].after(card);
    const summary = find('.rw-summary').cloneNode(true);
    summary.querySelector('.rw-tag').className = 'rw-tag rw-muted';
    summary.querySelector('.rw-tag').textContent = 'comment';
    summary.querySelector('.rw-mono').textContent = 'voucher-form.component.ts:12';
    summary.querySelector(':scope > .rw-clip').textContent = 'NaN passes this check.';
    yourTurn(find,summary);
    const badge = find('.rw-current .rw-tag');
    badge.lastChild.data = '6';
    find('.rw-star').parentNode.lastChild.data = '  claude: NaN passes this check.';
    highlight(card,rows[3],badge);
    return [rows[3],card];
  }

  // Use the seeded question in both paths. The agent and the launcher can
  // answer the same prompt. Only the owner of the successful reply differs.
  function question(find, state) {
    const card = find('.rw-question');
    const summary = find('.rw-summary:has(.rw-you)');
    const chip = summary.querySelector('.rw-tag.rw-muted');
    const status = find('.rw-star').parentNode;
    const waiting = state === 'queued' || state === 'unclaimed';
    const answered = state === 'attached' || state === 'launcher';
    if (!answered) {
      const pending = find('.rw-pending');
      if (waiting) {
        presence(find,state === 'unclaimed' ? 'offline' : 'idle');
        pending.firstElementChild.nextSibling.data = 'Sent · waiting for an answer';
        chip.textContent = 'queued';
        status.textContent = 'Question sent: waiting for an answer';
      } else {
        pending.firstElementChild.nextSibling.data = 'Claude is answering…';
        status.textContent = 'Claude is answering voucher-form.component.ts:1…';
      }
      highlight(pending,summary);
      return [card];
    }

    // story.patch has the voucher service save before RefreshTotal runs.
    const reply = 'RecordVoucher saves before RefreshTotal runs.';
    presence(find,state === 'attached' ? 'idle' : 'offline');
    const message = find('.rw-answer + .rw-answer').cloneNode(true);
    message.querySelector('.rw-body').textContent = reply;
    find('.rw-pending').replaceWith(message);
    card.classList.add('rw-replied');
    const owner = document.createElement('span');
    owner.className = 'rw-tag rw-good';
    owner.textContent = 'answered by claude (' + state + ')';
    card.querySelector('.rw-time').before(find('.rw-thread .rw-warning').cloneNode(true),owner);
    chip.className = 'rw-tag rw-danger';
    chip.textContent = 'answered';
    summary.querySelector(':scope > .rw-clip').textContent = reply;
    summary.append(find('.rw-summary > .rw-row.rw-muted').cloneNode(true));
    summary.previousElementSibling.remove(); // No unanswered questions remain under Yours.
    yourTurn(find,summary);
    status.textContent = 'Answered voucher-form.component.ts:1';
    highlight(message,owner);
    return [card];
  }

  // In continuous mode mark_viewed folds the file and reveals the next
  // open file. Space instead searches for the next unread file and wraps.
  function viewed(find, state) {
    const check = find('.rw-group .rw-right svg').cloneNode(true);
    if (state === 'checked') {
      const toggle = find('.rw-file-head .rw-action');
      toggle.classList.add('rw-checked');
      toggle.firstElementChild.replaceWith(check);
      highlight(toggle);
      return [find('.rw-file-head')];
    }
    const meter = find('.rw-meter');
    meter.classList.add('rw-progress');
    meter.nextElementSibling.textContent = 'Must 1/6';
    meter.nextElementSibling.nextElementSibling.textContent = '1 / 8 viewed';
    find('.rw-bucket').lastChild.data = '1 of 6 viewed';
    const file = find('.rw-current');
    file.classList.replace('rw-current','rw-viewed');
    file.append(check);
    file.nextElementSibling.classList.add('rw-current');
    const next = service(find);
    find('.rw-reader').replaceChildren(find('.rw-tabs'),find('.rw-compare'),...next,...controller(find));
    highlight(file,meter.nextElementSibling.nextElementSibling,next[0]);
    return [find('.rw-bucket'),file,file.nextElementSibling];
  }

  function reload(find, state) {
    const banner = document.createElement('div');
    banner.className = 'rw-row rw-reload';
    find('.rw-compare').before(banner);
    const status = find('.rw-star').parentNode;
    if (state !== 'installed') {
      banner.innerHTML = '1 new commit on scene (f62a0c1)<span class="rw-action rw-right">Reload</span>';
      if (state === 'loading') {
        status.textContent = 'Reloading';
        highlight(banner.lastElementChild,status);
        return [banner,status];
      }
      highlight(banner);
      return [banner];
    }

    // A one-line insertion moves the four anchored threads, including the
    // range. The orphan keeps its previous location and captured excerpt.
    banner.classList.add('rw-installed');
    banner.innerHTML = 'Reloaded · 4 moved<span class="rw-action rw-right">Show</span><span class="rw-action">Dismiss</span>';
    status.textContent = 'Reloaded · 4 moved';
    find('.rw-current .rw-good').textContent = '+16';
    find('.rw-file-head .rw-good').textContent = '+16';
    const code = find('.rw-code');
    const inserted = code.cloneNode(false);
    inserted.append(code.firstElementChild.cloneNode(true),code.children[1].cloneNode(true),'// Voucher entry form');
    code.before(inserted);
    code.firstElementChild.textContent = '2';
    for (const card of find('.rw-reader').querySelectorAll('.rw-thread')) {
      for (const node of card.firstElementChild.childNodes) {
        if (node.nodeType === Node.TEXT_NODE) node.data = node.data.replace('L1','L2');
      }
      card.querySelector('.rw-time').insertAdjacentHTML('beforebegin','<span class="rw-tag rw-muted">moved (exact)</span>');
    }
    const places = find('.rw-conversation').querySelectorAll('.rw-summary .rw-mono');
    for (const place of [...places].slice(0,3)) place.textContent = 'voucher-form.component.ts:2';
    places[0].insertAdjacentHTML('beforebegin','<span class="rw-tag rw-danger">moved</span>');
    for (const label of [find('.rw-presence'),find('.rw-status .rw-row')]) {
      label.lastChild.data = label.lastChild.data.replace('.ts:1','.ts:2');
    }
    highlight(banner,code,places[0]);
    return [banner,inserted,code];
  }

  /**
   * Show the window at a zero-based workflow and step. Pass -1 as the flow
   * to restore the original Conversation scene. Seeking never depends on the
   * previous step. All panel elements and their navigation links stay intact.
   *
   * @param {Element} host Container populated by mountRain.
   * @param {number} flowIndex Index in rainWorkflows.
   * @param {number} stepIndex Index in the workflow's steps.
   * @returns {Element[]} Rows for a close-up of the current window state.
   * The first row locates the change. The array stays stable until Rain
   * has a different frame to show. An empty array means no close-up.
   */
  window.replayRain = function replayRain(host, flowIndex, stepIndex) {
    const screen = host.querySelector('.rain-window');
    const example = scenes[flowIndex];
    const state = example?.states[stepIndex];
    const last = rendered.get(screen);
    if (last && last.example === example && last.state === state) return last.detail;
    const scene = document.createElement('div');
    window.mountRain(scene);
    const detail = state ? example.draw(selector => scene.querySelector(selector),state) : [];
    for (const region of screen.querySelectorAll('[data-region]')) {
      const src = scene.querySelector('[data-region="' + region.dataset.region + '"]');
      const links = region.querySelectorAll(':scope > .pane-link');
      region.replaceChildren(...src.childNodes,...links);
    }
    rendered.set(screen,{example,state,detail});
    return detail;
  };
})();
