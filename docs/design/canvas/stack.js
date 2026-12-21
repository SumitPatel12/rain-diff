/**
 * One timeline drives both views. All points use unscaled stage coordinates.
 * The native window is illustrative. No command or API request is executed.
 */
(() => {
  const page = document.querySelector('.interaction');
  const flows = window.rainWorkflows;
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  const source = 'https://github.com/SumitPatel12/rain-diff/blob/acd038ac38f3358327b396fb7bc9bd4bb9cdca9e/crates/';
  const tiers = [
    ['Window', 'Rain UI', 'Read and respond', 'The Files pane shows review progress. The reader places threads beside the diff. Conversation groups those same threads by who needs to act next.', 'rain-app/src/view/conversation.rs#L731-L779'],
    ['Process', 'Rain process', 'Coordinate the review', 'The window and local API share one session. Git work runs on a loader thread. The CLI is a separate client of the API, grouped here to show the path into Rain.', 'rain-app/src/app/session.rs#L11-L39'],
    ['Agent', 'Agent', 'Two ways to answer', 'An attached agent watches for questions and replies by thread ID. If nobody claims a question, an approved command can answer instead. Without either, it waits.', 'rain-app/src/app/ask.rs#L449-L514']
  ];
  const icons = {
    cli:'M4 5l7 7-7 7M12 19h9',
    api:'M3 3h18v7H3zM3 14h18v7H3zM6 6.5h3M6 17.5h3',
    session:'M4 5a8 3 0 1 0 16 0 8 3 0 1 0-16 0v14a8 3 0 0 0 16 0V5M4 12a8 3 0 0 0 16 0',
    watch:'M12 2a10 10 0 1 1 0 20 10 10 0 1 1 0-20M12 6v6l5 3',
    loader:'M3 7h8l2 2h8v12H3zM3 4h7',
    queue:'M3 4h18M3 10h13M3 16h7M16 14l5 4-5 4z',
    agent:'M12 3v4M4 7h16v13H4zM8 11v4M16 11v4M1 11v5M23 11v5',
    command:'M2 4h20v16H2zM6 8l4 4-4 4M12 16h5'
  };
  // Node positions align with the projected centers of the cards and panels.
  const nodes = {
    files:[0, 'Files', 246, 143],
    reader:[0, 'Diff reader', 603, 212],
    conversation:[0, 'Conversation', 974, 277],
    watch:[1, 'Git watch', 348, 101],
    loader:[1, 'Diff loader', 659, 157],
    session:[1, 'Session', 970, 213],
    cli:[1, 'Rain CLI', 231, 198],
    api:[1, 'Local API', 542, 254],
    queue:[1, 'Ask queue', 853, 310],
    agent:[2, 'Attached agent', 410, 145],
    command:[2, 'Local command', 850, 224]
  };
  const duties = {
    files:'Shows review groups and viewed marks.',
    reader:'Pairs changed lines with inline discussion.',
    conversation:'Groups threads by who needs to act.',
    watch:'Detects changes to Git references.',
    loader:'Reads the patch and ranks files.',
    session:'Holds threads and review progress.',
    cli:'Sends commands over localhost.',
    api:'Handles requests and event watches.',
    queue:'Tracks claims and command slots.',
    agent:'Watches for work and replies through the CLI.',
    command:'Runs locally with the approved prompt.'
  };
  page.innerHTML = `
    <header class="masthead">
      <div class="row"><h1>Rain in motion</h1><p>Follow a review across<br>three layers of Rain.</p></div>
      <div class="row camera" role="group" aria-label="Camera mode">
        <small>Camera</small>
        <button id="full">Full stack</button>
        <button id="follow">Follow flow</button>
      </div>
    </header>
    <div class="stage">
      <div class="world">
        <svg class="wire" aria-hidden="true">
          <path class="under"/><path class="route"/>
          <circle class="pin" r="10"/><polygon class="tip" points="0,0 -25,-12 -25,12"/>
          <circle class="dot" r="12"/>
        </svg>
        <svg class="hit-map" aria-hidden="true"></svg>
      </div>
    </div>
    <aside class="console">
      <label><small>Workflow</small>
        <select id="workflow"><option value="">Explore the layers</option></select>
      </label>
      <div class="row transport">
        <button id="prev" aria-label="Previous step">←</button>
        <button id="play"></button>
        <button id="next" aria-label="Next step">→</button>
        <select id="speed" aria-label="Playback speed">
          <option value=".5">0.5×</option><option value="1" selected>1×</option>
          <option value="1.5">1.5×</option><option value="2">2×</option>
        </select>
      </div>
      <div class="rail"></div>
      <div class="info"><div class="summary" aria-live="polite"></div><div class="step-list"></div></div>
      <div class="row"><small>Inspect a layer</small><button class="reset">Reset view ↺</button></div>
      <div class="row tabs"></div>
    </aside>
    <footer class="foot"><span>Hover to separate layers. Select one to inspect it.</span>
      <span>← → &nbsp; Step &nbsp; · &nbsp; Space &nbsp; Play / pause &nbsp; · &nbsp; Esc &nbsp; Overview</span></footer>`;
  const find = selector => page.querySelector(selector);
  const wire = find('.wire');
  const route = find('.route');
  const menu = find('#workflow');
  const play = find('#play');
  const parts = {};
  const planes = [];
  const tabs = [];
  const labels = ['UI', 'Process', 'Agent'];
  let steps = [];
  let index = 0;
  let inspecting = null;
  let hover = null;
  let running = false;
  let phase = 0;
  let previous = 0;
  let frame;
  const duration = 4400;
  const heights = [23, 433, 794];
  const positions = [...heights];
  const stretch = [1,1,1];

  function button(parent, label, action) {
    const item = document.createElement('button');
    item.textContent = label;
    item.onclick = action;
    parent.append(item);
    return item;
  }

  tiers.forEach((tier, i) => {
    const plane = document.createElement('div');
    plane.className = 'tier';
    plane.dataset.tier = i;
    plane.innerHTML = `<div class="deck"></div><span class="tier-name"><b>0${i+1}</b>${tier[1]}</span>`;
    wire.before(plane);
    planes.push(plane);
    const tab = button(find('.tabs'), labels[i], () => inspect(i));
    tab.dataset.tier = i;
    tabs.push(tab);
    // Hit regions remain stationary while the plates separate.
    const hit = document.createElementNS(wire.namespaceURI, 'polygon');
    const h = i === 0 ? 253 : 195;
    hit.setAttribute('points', `272,0 1237,173 985,${173+h} 20,${h}`);
    hit.setAttribute('transform', 'translate(0 ' + heights[i] + ')');
    find('.hit-map').append(hit);
    const label = plane.querySelector('.tier-name');
    label.onclick = hit.onclick = () => inspect(i);
    for (const target of [tab, hit, label]) {
      target.onpointerenter = e => {
        if (e.pointerType !== "touch") { hover = i; schedule(); }
      };
      target.onpointerleave = () => { hover = null; schedule(); };
    }
  });

  const screen = find('.deck');
  screen.classList.add('screen');
  window.mountRain(screen);
  for (const [id,[layer, label, x, y]] of Object.entries(nodes)) {
    let part = screen.querySelector('[data-region="' + id + '"]');
    if (!part) {
      part = document.createElement('div');
      part.className = 'chip';
      part.style.left = x + 'px';
      part.style.top = y + 'px';
      part.innerHTML = `<svg viewBox="0 0 24 24"><path d="${icons[id]}"/></svg>${label}`;
      planes[layer].append(part);
    }
    parts[id] = part;
  }

  const active = () => inspecting === null ? steps[index] : null;
  const pair = step => [step.from, step.to].map(id => nodes[id][0]);
  function point(id) {
    const [layer,,x,y] = nodes[id];
    return [x, y * stretch[layer] + positions[layer]];
  }

  /** Keep both endpoints connected as the space between planes changes. */
  function connect(step) {
    const [x,y] = point(step.from);
    const [a,b] = point(step.to);
    const side = pair(step)[0] === pair(step)[1];
    const sign = Math.sign(b-y);
    const start = y + (side ? -48 : sign*49);
    const end = b - (side ? 48 : sign*49);
    const bend = side ? Math.min(start,end)-80 : (start+end)/2;
    const path = `M${x} ${start} C${x} ${bend} ${a} ${bend} ${a} ${end}`;
    route.setAttribute('d',path);
    find('.under').setAttribute('d',path);
    find('.pin').setAttribute('cx',x);
    find('.pin').setAttribute('cy',start);
    find('.tip').setAttribute('transform',`translate(${a} ${end}) rotate(${side || sign>0 ? 90 : -90})`);
    const fraction = reduced.matches ? 1 : Math.max(0,Math.min(1,(phase-.15)/.62));
    const p = route.getPointAtLength(fraction*route.getTotalLength());
    find('.dot').setAttribute('transform',`translate(${p.x} ${p.y})`);
    find('.dot').style.opacity = fraction === 1 ? 0 : 1;
  }

  // The camera moves only the stage. The step list and playback controls
  // retain their screen positions. Keep source and destination in frame.
  const camera = { zoom:1, x:0, y:0 };
  function moveCamera(step) {
    const width = 1260;
    const height = 1182;
    const target = { zoom:1, x:0, y:0 };
    if (step && page.dataset.camera === 'follow') {
      const [x,y] = point(step.from);
      const [a,b] = point(step.to);
      target.zoom = Math.min(2.2, width/(Math.abs(a-x)+440), height/(Math.abs(b-y)+310));
      // Same-layer paths arc above their endpoints.
      const lift = nodes[step.from][0] === nodes[step.to][0] ? 50 : 0;
      target.x = width/2 - target.zoom*(x+a)/2;
      target.y = height/2 - target.zoom*((y+b)/2-lift);
      // Avoid pushing an edge component out of view when centering near a corner.
      target.x = Math.min(0,Math.max(width*(1-target.zoom),target.x));
      target.y = Math.min(0,Math.max(height*(1-target.zoom),target.y));
    }
    let moving = false;
    for (const key of Object.keys(target)) {
      const delta = target[key]-camera[key];
      if (!reduced.matches && Math.abs(delta) > .0005) {
        camera[key] += delta*.16;
        moving = true;
      } else camera[key] = target[key];
    }
    find('.world').style.transform = `translate(${camera.x}px,${camera.y}px) scale(${camera.zoom})`;
    return moving;
  }

  function setCamera(mode) {
    page.dataset.camera = mode;
    const selector = document.querySelector('.viewer select');
    selector.value = mode === 'full' ? 'stack.html' : 'follow.html';
    for (const button of find('.camera').querySelectorAll('button')) {
      button.setAttribute('aria-pressed',button.id === mode);
    }
    schedule();
  }
  // Changing between the two viewer entries preserves the running clock.
  document.querySelector('.viewer select').addEventListener('change', event => {
    const file = event.target.value;
    if (file === 'stack.html' || file === 'follow.html') {
      event.stopImmediatePropagation();
      setCamera(file === 'stack.html' ? 'full' : 'follow');
    }
  }, {capture:true});
  find('#full').onclick = () => setCamera('full');
  find('#follow').onclick = () => setCamera('follow');

  function schedule() {
    if (!frame) frame = requestAnimationFrame(tick);
  }

  function tick(now) {
    frame = null;
    if (running) {
      phase += Math.min(100, now - previous) * Number(find('#speed').value) / duration;
      if (phase >= 1) {
        if (index === steps.length - 1) { running = false; phase = 1; }
        else { index++; phase = 0; }
        render();
      }
    }
    previous = now;
    const step = active();
    const boundary = step && pair(step).sort();
    let moving = false;
    planes.forEach((plane,i) => {
      let target = heights[i];
      if (boundary && boundary[0] !== boundary[1]) {
        // Open the active gap and close the inactive gap.
        target += boundary[0] === 0 ? [-20,55,12][i] : [-13,-51,12][i];
      }
      const focus = hover ?? inspecting;
      if (focus !== null) {
        target = heights[i] + [[-17,49,12],[-21,-25,15],[-13,-48,-45]][focus][i];
      }
      const gap = target - positions[i];
      if (!reduced.matches && Math.abs(gap) > .2) {
        positions[i] += gap*.19;
        moving = true;
      } else positions[i] = target;
      const height = focus === i ? 1.14 : 1;
      if (!reduced.matches && Math.abs(height - stretch[i]) > .001) {
        stretch[i] += (height - stretch[i])*.19;
        moving = true;
      } else stretch[i] = height;
      plane.style.transform = `translateY(${positions[i]}px) scaleY(${stretch[i]})`;
      plane.classList.toggle('over', hover === i);
    });
    if (step) {
      connect(step);
      find('.rail').children[index].style.setProperty('--progress',phase*100+'%');
    }
    const panning = moveCamera(step);
    if (running || moving || panning) schedule();
  }

  function controls() {
    play.textContent = running ? 'Ⅱ  Pause' : index === steps.length-1 && phase === 1 ? '↻  Replay' : '▶  Play';
    find('#prev').disabled = !steps.length || !index;
    find('#next').disabled = !steps.length || index >= steps.length-1;
  }

  function render() {
    const step = active();
    const members = new Set(steps.flatMap(s => [s.from,s.to]));
    const layers = new Set([...members].map(id => nodes[id][0]));
    planes.forEach((plane,i) => {
      const selected = inspecting === i;
      tabs[i].setAttribute('aria-pressed',selected);
      plane.classList.toggle('chosen', selected);
      plane.classList.toggle('faded', inspecting !== null ? !selected : Boolean(step && !layers.has(i)));
    });
    for (const [id, el] of Object.entries(parts)) {
      el.classList.toggle('inactive', Boolean(step && layers.has(nodes[id][0]) && !members.has(id)));
      el.classList.toggle('endpoint', Boolean(step && (id === step.from || id === step.to)));
    }
    wire.style.visibility = step ? 'visible' : 'hidden';
    const summary = find('.summary');
    const list = find('.step-list');
    const rail = find('.rail');
    rail.replaceChildren();
    list.replaceChildren();
    if (step) {
      const tag = id => `<span data-tier="${nodes[id][0]}"><em>${labels[nodes[id][0]]}</em>${nodes[id][1]}</span>`;
      summary.innerHTML = `<div class="row"><small>Step ${index+1} / ${steps.length}</small>
        <a href="${source+step.source}" target="_blank" rel="noopener">Source ↗</a></div>
        <div class="pair">${tag(step.from)} <b>→</b> ${tag(step.to)}</div>
        <h2>${step.payload}</h2><p>${step.detail}</p>`;
    } else if (inspecting !== null) {
      const [name,,heading,detail,path] = tiers[inspecting];
      summary.innerHTML = `<div class="row"><small>${name}</small><a href="${source+path}" target="_blank" rel="noopener">Source ↗</a></div>
        <h2>${heading}</h2><p>${detail}</p>`;
    } else {
      summary.innerHTML = '<small>Interaction map</small><h2>Choose a workflow</h2><p>Watch a message travel between the window, Rain’s local services and an agent. Select any step to hold the view.</p>';
    }
    // In layer inspection, keep the timeline as the way back into the workflow.
    if (inspecting !== null) {
      const rows = Object.keys(nodes).filter(id => nodes[id][0] === inspecting);
      const components = document.createElement('dl');
      components.className = 'inventory';
      components.innerHTML = rows.map(id => `<dt>${nodes[id][1]}</dt><dd>${duties[id]}</dd>`).join('');
      list.append(components);
    }
    if (inspecting !== null && !steps.length) {
      controls();
      schedule();
      return;
    }
    (steps.length ? steps : flows).forEach((item,i) => {
      const jump = () => steps.length ? seek(i) : choose(i);
      const row = button(list,'',jump);
      row.hidden = inspecting !== null;
      row.innerHTML = `<b>0${i+1}</b>${item.payload ?? item.title}`;
      if (steps.length) {
        const segment = button(rail,'',jump);
        segment.title = item.payload;
        segment.setAttribute('aria-label','Step '+(i+1)+': '+item.payload);
        segment.style.setProperty('--progress', (i<index ? 100 : i===index ? phase*100 : 0)+'%');
        if (index===i) for (const el of [segment,row]) el.setAttribute('aria-current','step');
      }
    });
    controls();
    schedule();
  }

  function inspect(i) {
    running = false;
    inspecting = inspecting === i ? null : i;
    render();
  }
  function seek(i) {
    if (!steps[i]) return;
    running = false;
    inspecting = null;
    index = i;
    phase = 0;
    render();
  }
  function choose(i, autoplay = !reduced.matches) {
    steps = flows[i]?.steps ?? [];
    menu.value = steps.length ? String(i) : '';
    hover = inspecting = null;
    index = phase = 0;
    running = steps.length > 0 && autoplay;
    previous = performance.now();
    render();
  }
  flows.forEach((flow,i) => menu.add(new Option(flow.title,i)));
  menu.onchange = () => choose(menu.selectedIndex-1);
  find('.reset').onclick = () => choose(-1);
  find('#prev').onclick = () => seek(index-1);
  find('#next').onclick = () => seek(index+1);
  play.onclick = () => {
    if (!steps.length) return choose(0,true);
    if (phase===1) return choose(menu.selectedIndex-1,true);
    hover = inspecting = null;
    running = !running;
    previous = performance.now();
    render();
  };
  document.addEventListener('keydown', e => {
    if (e.key==='Escape') choose(-1);
    if (e.target.closest('select,input,a') || e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.key==='ArrowLeft') seek(index-1);
    if (e.key==='ArrowRight') seek(index+1);
    if (e.key===' ' && !e.target.closest('button')) { e.preventDefault(); play.click(); }
  });
  setCamera(page.dataset.camera);
  choose(page.dataset.camera === 'follow' ? 0 : -1, false);
})();
