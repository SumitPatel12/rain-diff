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
    ['Window', 'Rain UI', 'One thread, two views', 'The reader anchors a thread to a line. Conversation groups the same thread by who needs to act. A single reply can change both views without changing the file badge.', 'rain-app/src/view/conversation.rs#L731-L779'],
    ['Process', 'Rain process', 'Coordinate the review', 'The window and local API share one session. Git work runs on a loader thread. The CLI is a separate client of the API, grouped here to show the path into Rain.', 'rain-app/src/app/session.rs#L11-L39'],
    ['Agent', 'Agent', 'Two ways to answer', 'An attached agent watches for questions and replies by thread ID. If nobody claims a question, an approved command can answer instead. Without either, it waits.', 'rain-app/src/app/ask.rs#L449-L514']
  ];
  const {process,agent} = window.rainMaps;
  // Window coordinates are the centers of the three panes in the native scene.
  const nodes = {
    files: {layer:0, label:'Files', x:150, y:457, section:'files'},
    reader: {layer:0, label:'Diff reader', x:672, y:457, section:'diff'},
    conversation: {layer:0, label:'Conversation', x:1242, y:457, section:'agent'}
  };
  for (const [layer,map] of [[1,process],[2,agent]]) {
    for (const [id,node] of Object.entries(map.nodes)) nodes[id] = {...node,layer};
  }
  const duties = {
    files:'Folder counts respect the filter. Total progress ignores it.',
    reader:'Pairing moves rows without changing saved anchors.',
    conversation:'Orphans can count as waiting yet fail the Waiting filter.',
    watch:'Signals a change without replacing the open patch.',
    loader:'Matches anchors on a copy during reload.',
    session:'Tracks edits and comments with distinct counters.',
    cli:'A warning can turn HTTP 200 into exit 3.',
    api:'Event cursors advance past filtered events.',
    queue:'Only one pending answer per thread.',
    agent:'Can claim a question after a local job starts.',
    command:'Rain checks ownership before posting stdout.'
  };
  page.innerHTML = `
    <header class="masthead">
      <div class="row"><h1>Rain in motion</h1><a href="atlas.html" class="atlas-link">System atlas ↗</a><a href="architecture.html" class="atlas-link">Architecture ↗</a></div>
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
        <div class="rest-hint">Hover to open the stack &nbsp; ↑</div>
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
    <footer class="foot"><a class="scene-link" href="screen.html">Try the review window ↗</a>
      <a class="type-link" href="atlas.html#model-session">Inspect session data ↗</a>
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
  let flow = -1;
  let index = 0;
  let inspecting = null;
  let preview = false;
  let previewLayer = null;
  let running = false;
  let phase = 0;
  let previous = 0;
  let frame;
  let awaitingWindow = false;
  const duration = 4400;
  // Matrices project the three native drawings into the same stage. At rest
  // only the lower edges show. The window updates at the same scale as the maps.
  const closed = i => [.664,.19,-.28,.55,276,183+i*24];
  const transforms = tiers.map((_,i) => closed(i));
  const stage = find('.stage');
  // Keep the stack open across the gaps. Only actual pointer movement can
  // begin a preview, so a page loaded under a stationary cursor stays closed.
  stage.onpointermove = event => {
    if (event.pointerType === 'touch' || inspecting !== null) return;
    const layer = event.target.closest('.tier');
    if (!preview && !layer) return;
    const next = layer ? Number(layer.dataset.tier) : null;
    if (preview && next === previewLayer) return;
    preview = true;
    previewLayer = next;
    schedule();
  };
  stage.onpointerleave = () => {
    preview = false;
    previewLayer = null;
    schedule();
  };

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
    tab.onpointerenter = e => {
      if (e.pointerType !== 'touch') { previewLayer = i; schedule(); }
    };
    tab.onpointerleave = () => { previewLayer = null; schedule(); };
    // When the top surface moves away, the pointer can land on a different
    // layer even before the user moves it again.
    plane.onpointerenter = () => {
      if (preview) { previewLayer = i; schedule(); }
    };
    plane.onpointerleave = () => {
      if (preview && previewLayer === i) { previewLayer = null; schedule(); }
    };
    const deck = plane.querySelector('.deck');
    if (i === 0) {
      window.mountRain(deck);
      for (const pane of deck.querySelectorAll('[data-region]')) {
        const region = pane.dataset.region;
        const section = nodes[region]?.section ?? (region === 'toolbar' ? 'load' : 'session');
        const link = document.createElement('a');
        link.className = 'pane-link';
        link.href = 'atlas.html#' + section;
        link.title = 'Open the guide for ' + (nodes[region]?.label ?? region);
        link.setAttribute('aria-label', link.title);
        pane.append(link);
      }
    } else deck.innerHTML = window.rainMaps.draw(i === 1 ? 'process' : 'agent');
    plane.onclick = event => {
      if (inspecting === i && event.target.closest('a')) return;
      event.preventDefault();
      inspect(i);
    };
  });
  for (const [id,node] of Object.entries(nodes)) {
    const attribute = node.layer ? 'data-node' : 'data-region';
    parts[id] = planes[node.layer].querySelector(`[${attribute}="${id}"]`);
  }

  const active = () => inspecting === null && phase < 1 ? steps[index] : null;
  const pair = step => [nodes[step.from].layer,nodes[step.to].layer];
  function point(id) {
    const {layer,x,y} = nodes[id];
    const [a,b,c,d,e,f] = transforms[layer];
    return [x*a + y*c + e, x*b + y*d + f];
  }

  /** Keep both endpoints connected as the space between planes changes. */
  function connect(step) {
    const [x,y] = point(step.from);
    const [a,b] = point(step.to);
    const side = nodes[step.from].layer === nodes[step.to].layer;
    const sign = Math.sign(b-y);
    // A vertical pair on the same map needs a sideways arc. An upward
    // loop would pass through the upper endpoint and hide its label.
    const vertical = side && Math.abs(x-a) < 130;
    const start = vertical ? y : y + (side ? -30 : sign*32);
    const end = vertical ? b : b - (side ? 30 : sign*32);
    const bend = side ? Math.min(start,end)-80 : (start+end)/2;
    const right = Math.max(x,a)+166;
    const path = vertical
      ? `M${x+60} ${y} C${right} ${y} ${right} ${b} ${a+60} ${b}`
      : `M${x} ${start} C${x} ${bend} ${a} ${bend} ${a} ${end}`;
    route.setAttribute('d',path);
    find('.under').setAttribute('d',path);
    find('.pin').setAttribute('cx',vertical ? x+60 : x);
    find('.pin').setAttribute('cy',start);
    const angle = vertical ? 180 : side || sign > 0 ? 90 : -90;
    find('.tip').setAttribute('transform',`translate(${vertical ? a+60 : a} ${end}) rotate(${angle})`);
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
      const lift = nodes[step.from].layer === nodes[step.to].layer ? 50 : 0;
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

  function savePosition() {
    window.saveRainStep(flow,index,{
      camera:page.dataset.camera, inspecting, done:phase===1, speed:find('#speed').value
    });
  }

  function setCamera(mode) {
    page.dataset.camera = mode;
    savePosition();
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
        else {
          index++;
          phase = 0;
          awaitingWindow = nodes[steps[index].to].layer === 0 && !reduced.matches;
        }
        render();
      }
    }
    // A timed response becomes visible when the packet reaches the window.
    // Seeking to a step instead shows its result immediately.
    if (awaitingWindow && phase >= .77) {
      awaitingWindow = false;
      window.replayRain(planes[0],flow,index);
    }
    previous = now;
    const step = active();
    const expanded = Boolean(step || preview || previewLayer !== null);
    stage.classList.toggle('open', expanded || inspecting !== null);
    stage.classList.toggle('inspecting', inspecting !== null);
    stage.classList.toggle('tracing', Boolean(step));
    const boundary = step && pair(step).sort();
    let moving = false;
    planes.forEach((plane,i) => {
      let target = closed(i);
      if (inspecting !== null) {
        // Lay the chosen drawing flat and leave the others at its edges.
        target = i === inspecting ? [.84,0,0,.84,25,213] :
          [.64,.04,-.16,.15,237,i < inspecting ? 65+i*43 : 875+(i-1)*43];
      } else if (expanded) {
        let y = [23,400,772][i];
        if (boundary && boundary[0] !== boundary[1]) {
          y += boundary[0] === 0 ? [-8,52,6][i] : [-8,-52,6][i];
        }
        // Give the hovered drawing more depth without moving its neighbors
        // out of the stage. Playback takes precedence over this preview.
        const deepen = !step && previewLayer === i;
        if (deepen) y -= [8,34,68][i];
        target = [.664,.098,-.28,deepen ? .344 : .274,276,y];
      }
      const matrix = transforms[i];
      target.forEach((value,k) => {
        const delta = value - matrix[k];
        if (!reduced.matches && Math.abs(delta) > (k < 4 ? .0001 : .1)) {
          matrix[k] += delta*.17;
          moving = true;
        } else matrix[k] = value;
      });
      plane.querySelector('.deck').style.transform = `matrix(${matrix.join(',')})`;
      plane.querySelector('.tier-name').style.transform = `translateY(${matrix[5]+5}px)`;
      plane.classList.toggle('over', !step && previewLayer === i);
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
    savePosition();
    window.replayRain(planes[0],flow,awaitingWindow ? index-1 : index);
    const scene = find('.scene-link');
    scene.href = 'screen.html'+(steps.length ? `#flow-${flow+1}-${index+1}` : '');
    scene.textContent = steps.length ? 'See this step in the window ↗' : 'Try the review window ↗';
    const payload = step ?? steps[index];
    // A map can already point directly at an implementation sheet.
    const target = nodes[payload?.to]?.section;
    const section = inspecting !== null ? ['files','session','agent'][inspecting]
      : payload?.model ?? target?.replace(/^model-/, '') ?? 'session';
    const link = find('.type-link');
    link.href = 'atlas.html#model-'+section;
    link.textContent = 'Inspect '+window.rainContracts[section].type+' ↗';
    find('.step-list').classList.toggle('choices', !steps.length && inspecting === null);
    const members = new Set(steps.flatMap(s => [s.from,s.to]));
    const layers = new Set([...members].map(id => nodes[id].layer));
    planes.forEach((plane,i) => {
      const selected = inspecting === i;
      tabs[i].setAttribute('aria-pressed',selected);
      plane.classList.toggle('chosen', selected);
      for (const link of plane.querySelectorAll('a')) link.setAttribute('tabindex', selected ? 0 : -1);
      plane.classList.toggle('faded', inspecting !== null ? !selected : Boolean(step && !layers.has(i)));
    });
    for (const [id, el] of Object.entries(parts)) {
      el.classList.toggle('inactive', Boolean(step && layers.has(nodes[id].layer) && !members.has(id)));
      el.classList.toggle('endpoint', Boolean(step && (id === step.from || id === step.to)));
    }
    for (const region of planes[0].querySelectorAll('[data-region=toolbar],[data-region=status]')) {
      region.classList.toggle('inactive',Boolean(step));
    }
    wire.style.visibility = step ? 'visible' : 'hidden';
    const summary = find('.summary');
    const list = find('.step-list');
    const rail = find('.rail');
    rail.replaceChildren();
    list.replaceChildren();
    if (step) {
      const tag = id => `<span data-tier="${nodes[id].layer}"><em>${id==='cli' ? 'CLI client' : labels[nodes[id].layer]}</em>${nodes[id].label}</span>`;
      summary.innerHTML = `<div class="row"><small>Step ${index+1} / ${steps.length}</small>
        <a href="${source+step.source}" target="_blank" rel="noopener">Source ↗</a></div>
        <div class="pair">${tag(step.from)} <b>→</b> ${tag(step.to)}</div>
        <h2>${step.payload}</h2><p>${step.detail}</p>`;
    } else if (inspecting !== null) {
      const [name,,heading,detail,path] = tiers[inspecting];
      summary.innerHTML = `<div class="row"><small>${name}</small><a href="${source+path}" target="_blank" rel="noopener">Source ↗</a></div>
        <h2>${heading}</h2><p>${detail}</p>`;
    } else if (steps.length) {
      summary.innerHTML = `<small>Workflow complete</small><h2>${steps[index].payload}</h2>
        <p>${steps[index].detail}</p>`;
    } else {
      summary.innerHTML = '<small>Review playback</small><h2>Where does a change go?</h2><p>A viewed mark stays inside Rain. A question can leave through the CLI or reach a local command. Pick a path to see the data and the resulting edits.</p>';
    }
    // In layer inspection, keep the timeline as the way back into the workflow.
    if (inspecting !== null) {
      const rows = Object.keys(duties).filter(id => nodes[id].layer === inspecting);
      const components = document.createElement('dl');
      components.className = 'inventory';
      components.innerHTML = rows.map(id => `<dt><a href="atlas.html#${nodes[id].section}">${nodes[id].label} ↗</a></dt><dd>${duties[id]}</dd>`).join('');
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
      const journey = item.steps?.flatMap(({from,to},j) => j ? [to] : [from,to])
        .map(id => labels[nodes[id].layer]).filter((label,j,all) => label !== all[j-1]);
      row.innerHTML = `<b>0${i+1}</b><span>${item.payload ?? item.title}
        ${journey ? `<small>${journey.join(' → ')}</small>` : ''}</span>`;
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
    awaitingWindow = false;
    running = false;
    inspecting = inspecting === i ? null : i;
    preview = false;
    previewLayer = null;
    render();
  }
  function seek(i) {
    if (!steps[i]) return;
    awaitingWindow = false;
    running = false;
    inspecting = null;
    index = i;
    phase = 0;
    render();
  }
  function choose(i, autoplay = !reduced.matches) {
    awaitingWindow = false;
    steps = flows[i]?.steps ?? [];
    flow = steps.length ? i : -1;
    menu.selectedIndex = flow+1;
    inspecting = previewLayer = null;
    preview = false;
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
    if (phase===1) return choose(flow,true);
    inspecting = previewLayer = null;
    preview = false;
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
  const initialCamera = page.dataset.camera;
  function openStep() {
    const link = window.readRainStep();
    const saved = history.state?.hash === location.hash ? history.state : {};
    setCamera(saved.camera ?? initialCamera);
    find('#speed').value = saved.speed ?? '1';
    choose(link?.flow ?? -1,false);
    if (link) {
      index = link.step;
      if (saved.done) phase = 1;
    }
    inspecting = saved.inspecting ?? null;
    render();
  }
  find('#speed').onchange = savePosition;
  window.addEventListener('pagehide',() => {
    running = false;
    controls();
    savePosition();
  });
  window.addEventListener('pageshow', () => requestAnimationFrame(() => {
    menu.selectedIndex = flow+1;
    find('#speed').value = history.state?.speed ?? '1';
  }));
  window.addEventListener('hashchange',openStep);
  openStep();
})();
