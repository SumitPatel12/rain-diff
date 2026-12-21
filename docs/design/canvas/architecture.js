/**
 * Three responsibilities, not three executables. Read each row from left to
 * right. The diagrams name the Rust objects and show examples of their output.
 * A row's section key opens the matching illustrated implementation guide.
 */
(() => {
  const source = 'https://github.com/SumitPatel12/rain-diff/blob/acd038ac38f3358327b396fb7bc9bd4bb9cdca9e/crates/';
  const diagrams = [
    {
      id:'window', title:'Review window', label:'UI thread',
      brief:'One diff feeds several views. Filtering changes which rows appear. The underlying file and line numbers stay put.',
      guides:{files:'TreeState',diff:'Block'},
      crates:'rain-app · rain-tree · rain-diffview · rain-syntax',
      foot:'rain-diagram renders overview graphs. The separate rain-lab playground compares layouts.',
      rows:[
        ['model-files','tree','File keys','TreeState','matches','filter','Visible files','is_shown','indices','queue','Reader subset','global → local'],
        ['model-diff','diff','Changed lines','FileDiff.lines','runs','loader','Pairing','Block','pairs','syntax','Visible rows','DiffView'],
        ['model-session','session','Window copy','App.mirror','threads','thread','Annotations','line + side','anchors','window','Inline cards','thread ID']
      ],
      example:'What changes when you mark a file viewed?', target:'stack.html#flow-3-1', action:'Trace the viewed mark',
      steps:[
        ['tree','Update the tree','A file key locates the entry. Only files matching the filter affect their parent folders’ counts.','rain-tree/src/model.rs#L338-L360'],
        ['diff','Fold both readers','Rain maps the global index into the filtered subset. It folds the file in both layouts.','rain-app/src/app/session.rs#L148-L172'],
        ['session','Remember the content','Rain stores the file hash and each hunk’s text hash. A later reload can identify changed hunks.','rain-app/src/app/session.rs#L149-L163']
      ]
    },
    {
      id:'process', title:'Rain process', label:'Worker + shared state',
      brief:'The loader prepares a new diff away from the UI thread. One lock keeps the window and server from editing the session at the same time.',
      guides:{load:'FileDiff',session:'Session'},
      crates:'rain-git · rain-triage · rain-overview · rain-core · rain-comments · rain-server',
      foot:'The worker prepares data. The UI installs it. Disk writes run after the session lock is released.',
      rows:[
        ['model-load','git','Git comparison','base + target','patch','loader','Parse hunks','FileDiff','files','filter','Review order','Triage'],
        ['flow.html','thread','Old threads','base snapshot','match','diff','New anchors','Publication','merge','session','Live session','Shared::lock'],
        ['session','session','Session edit','version','capture','notes','Snapshot','JSON + sequence','unlock','disk','Atomic save','latest wins']
      ],
      example:'A reply arrives while a reload is in flight', target:'flow.html', action:'Compare two reloads',
      steps:[
        ['loader','Save a baseline','The worker matches old anchors against the new patch. It keeps the original threads for comparison.','rain-app/src/load.rs#L17-L47'],
        ['api','Accept a live edit','A reply arrives through the local API. It changes the comment version while the worker is busy.','rain-server/src/routes/compat.rs#L107-L140'],
        ['thread','Merge only the moves','If the version changed, Rain checks each original anchor before applying a move. New replies survive.','rain-comments/src/ops.rs#L1067-L1110']
      ]
    },
    {
      id:'agent', title:'Agent access', label:'External clients + jobs',
      brief:'An attached agent can watch and claim a question. With approval, Rain can also send the prompt to a local command over stdin.',
      guides:{api:'ImportBody',events:'Event',agent:'Answer'},
      crates:'rain · rain-cli · rain-ask',
      foot:'The CLI runs separately. The HTTP routes and the final decision to post a reply live inside Rain.',
      rows:[
        ['model-api','cli','CLI client','comment add','JSON','api','Local API','comment-imports','apply','thread','New thread','line + excerpt'],
        ['model-events','watch','Watch events','kinds=ask','ask','agent','Attached agent','claim by ID','reply','session','Thread update','Answer'],
        ['model-agent','notes','Code excerpt','PromptCtx','stdin','command','Local child','ask.command','stdout','check','Check owner','finish']
      ],
      example:'Can a late answer overwrite a reply?', target:'atlas.html#model-agent', action:'Compare answer owners',
      steps:[
        ['queue','Reserve one slot','A queued question waits for a claim or for capacity to run the approved command.','rain-app/src/app/ask.rs#L449-L514'],
        ['agent','Accept a claim','An attached agent can take ownership while the command is running. Rain cancels the local job.','rain-app/src/app/ask.rs#L566-L591'],
        ['check','Check before posting','Rain checks the live thread and owner under lock. A stale result never becomes a second answer.','rain-app/src/app/ask.rs#L769-L808']
      ]
    }
  ];
  const page = document.querySelector('.architecture');
  const drawing = page.querySelector('.plates');
  const panel = page.querySelector('aside');
  const trace = page.querySelector('#trace');
  const close = page.querySelector('#close');

  function lane(row,index) {
    const [key,...items] = row;
    const nodes = [0,4,8].map((offset,i) => {
      const [icon,title,type,relation] = items.slice(offset,offset+4);
      const route = relation ? `<path class="bridge" d="M93 0H377m-16 -11 16 11 -16 11"/>
          <text class="edge" x="235" y="-19">${relation}</text>` : '';
      return `<g transform="translate(${232+i*486},0)">
          ${route}<g transform="translate(-81,-80) scale(1.62)">${window.rainSymbol(icon)}</g>
          <text y="111">${title}</text><text class="type" y="149">${type}</text>
        </g>`;
    }).join('');
    return `<a transform="translate(0,${159+index*254})" href="${key.endsWith('.html') ? key : 'atlas.html#'+key}"
      aria-label="${items[1]} to ${items[9]}. Open implementation guide">
      <rect x="15" y="-83" width="1410" height="249" rx="18"/>
      <text class="order" x="64" y="-35">0${index+1}</text>${nodes}
    </a>`;
  }

  drawing.innerHTML = diagrams.map((d,i) => `<div class="plate" data-layer="${i}">
    <svg viewBox="0 0 1440 900" aria-label="${d.title} data paths">
      <text class="packages" x="34" y="49">${d.crates}</text>
      <path class="rules" d="M30 70H1410M30 325H1410M30 579H1410M30 834H1410"/>
      ${d.rows.map(lane).join('')}
      <text class="footnote" x="34" y="874">${d.foot}</text>
    </svg></div>`).join('');
  panel.innerHTML = diagrams.map((d,i) => `<section data-layer="${i}">
    <button class="pick" aria-pressed="false">
      <span>0${i+1} &nbsp; / &nbsp; ${d.label}</span>
      <strong>${d.title}</strong><span class="expand" aria-hidden="true">↗</span>
    </button>
    <p>${d.brief}</p>
    <div class="guides">${Object.entries(d.guides).map(([key,type]) =>
      `<a href="atlas.html#model-${key}">${type} ↗</a>`).join('')}</div>
    </section>`).join('');
  const plates = [...drawing.children];
  const buttons = [...page.querySelectorAll('.pick')];
  let pinned = -1;
  let preview = -1;
  let exploring = false;
  let current = -1;

  /** Keep the explanation and the layer selection in sync during inspection. */
  function render() {
    const open = exploring || pinned >= 0 || preview >= 0;
    drawing.classList.toggle('open',open);
    drawing.classList.toggle('pinned',pinned >= 0);
    close.disabled = pinned < 0;
    plates.forEach((plate,i) => {
      plate.classList.toggle('active', pinned === i);
      plate.classList.toggle('over', pinned < 0 && preview === i);
      buttons[i].setAttribute('aria-pressed',pinned === i);
      buttons[i].classList.toggle('over',pinned < 0 && preview === i);
      for (const a of plate.querySelectorAll('a')) a.setAttribute('tabindex',pinned === i ? 0 : -1);
    });
    // Only selection changes the worked example. Pointer travel across other
    // surfaces must not replace the source links the reader is approaching.
    const selected = Math.max(0,pinned);
    if (current === selected) return;
    current = selected;
    const data = diagrams[current];
    trace.dataset.layer = current;
    trace.innerHTML = `<div class="case-head">
      <h2>${data.example}</h2><a href="${data.target}">${data.action} →</a>
      </div><ol>${data.steps.map(([icon,title,text,path]) =>
        `<li><svg viewBox="0 0 100 100" aria-hidden="true">${window.rainSymbol(icon)}</svg>
          <div><a class="source" href="${source+path}" title="${path}" target="_blank" rel="noopener">${title} ↗</a>
          <p>${text}</p></div></li>`).join('')}</ol>`;
  }
  function choose(index) {
    const id = pinned === index || index < 0 ? 'overview' : diagrams[index].id;
    if (location.hash === '#'+id) readLocation();
    else location.hash = id;
  }
  function readLocation() {
    pinned = diagrams.findIndex(d => d.id === location.hash.slice(1));
    preview = -1;
    exploring = false;
    render();
  }
  drawing.onpointermove = event => {
    if (event.pointerType === 'touch' || pinned >= 0) return;
    const layer = event.target.closest('.plate');
    if (layer && Number(layer.dataset.layer) !== preview) {
      exploring = true;
      preview = Number(layer.dataset.layer);
      render();
    }
  };
  drawing.onpointerleave = () => { exploring = false; preview = -1; render(); };
  plates.forEach((plate,i) => {
    // The pointer can land on a different surface while the stack opens.
    // Keep the stack open in a gap without highlighting the wrong surface.
    plate.onpointerenter = () => {
      if (exploring) { preview = i; render(); }
    };
    plate.onpointerleave = () => {
      if (exploring && preview === i) { preview = -1; render(); }
    };
    plate.onclick = event => {
      if (pinned === i && event.target.closest('a')) return;
      event.preventDefault();
      choose(i);
    };
    buttons[i].onclick = () => choose(i);
    buttons[i].onpointerenter = e => {
      if (e.pointerType !== 'touch') { preview = i; render(); }
    };
    buttons[i].onpointerleave = () => { preview = -1; render(); };
  });
  close.onclick = () => choose(-1);
  window.addEventListener('hashchange',readLocation);
  document.addEventListener('keydown', e => { if (e.key === 'Escape') choose(-1); });
  readLocation();
})();
