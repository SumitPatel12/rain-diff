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
  // Connect at the lower edge of a pane, clear of the current review change.
  const nodes = {
    files: {layer:0, label:'Files', x:150, y:865, section:'files'},
    reader: {layer:0, label:'Diff reader', x:672, y:865, section:'diff'},
    conversation: {layer:0, label:'Conversation', x:1242, y:865, section:'agent'}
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
      <h1>Rain in motion</h1>
      <select id="workflow" aria-label="Workflow"><option value="">Choose a workflow</option></select>
      <div class="row transport">
        <button id="prev" aria-label="Previous step">←</button>
        <button id="play"></button>
        <button id="next" aria-label="Next step">→</button>
        <select id="speed" aria-label="Playback speed">
          <option value=".5">0.5×</option><option value="1" selected>1×</option>
          <option value="1.5">1.5×</option><option value="2">2×</option>
        </select>
        <button class="reset" aria-label="Reset view" title="Reset view (Esc)">↺</button>
      </div>
      <div class="row tabs" role="group" aria-label="Inspect a layer"></div>
      <div class="row camera" role="group" aria-label="Camera mode">
        <button id="full">Full stack</button>
        <button id="follow">Follow flow</button>
      </div>
    </header>
    <section class="info" aria-label="Workflow details" hidden>
      <div class="summary">
        <div>
          <div class="pair"></div>
          <h2 hidden></h2>
          <select class="step-list" aria-label="Jump to step"></select>
        </div>
        <p aria-live="polite"></p>
        <a target="_blank" rel="noopener">Source ↗</a>
      </div>
      <div class="rail" role="group" aria-label="Jump to step"></div>
    </section>
    <div class="stage">
      <div class="world">
        <svg class="wire" aria-hidden="true">
          <path class="under"/><path class="route"/>
          <circle class="pin" r="10"/><polygon class="tip" points="0,0 -25,-12 -25,12"/>
          <circle class="dot" r="12"/>
        </svg>
      </div>
    </div>
    <footer class="foot">
      <div class="row"><a href="atlas.html">System atlas ↗</a><a href="architecture.html">Architecture ↗</a></div>
      <span class="hint"></span>
      <div class="row"><a class="scene-link" href="screen.html">Try the review window ↗</a>
        <a class="type-link" href="atlas.html#model-session">Inspect session data ↗</a></div>
    </footer>`;
  const find = selector => page.querySelector(selector);
  const wire = find('.wire');
  const route = find('.route');
  const menu = find('#workflow');
  const stepMenu = find('.step-list');
  const rail = find('.rail');
  const play = find('#play');
  const parts = {};
  const badges = {};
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
  // Leave the result on screen long enough to read before the stack closes.
  const reachesWindow = step => step && nodes[step.to].layer === 0;
  const arrival = step => reachesWindow(step) ? .55 : .77;
  const stage = find('.stage');
  let width = stage.clientWidth;
  let height = stage.clientHeight;
  // Project the same 1440 × 900 scene into the available space. Center each
  // sheet with one horizontal shear, then vary its depth with the stage height.
  function project(top, depth, slope, span, shear) {
    return [(span-shear)/1440, slope/1440, -shear/900, (depth-slope)/900,
      (width-span)/2 + shear, top];
  }
  function closed(i) {
    const depth = height-122;
    const span = Math.min(width-85,depth*2.35);
    return project(30+i*24,depth,depth*.29,span,span*.19);
  }
  /** Give the window half the spread and tilt the two maps below it.
   * Reserve enough depth for their three rows of upright symbols. */
  function spread(i, step) {
    const room = height-36;
    const boundary = step && pair(step).sort();
    const crossing = boundary && boundary[0] !== boundary[1];
    const lift = previewLayer === 0 && !step ? .06 : 0;
    const windowDepth = Math.min(room*(.5+lift), room-342);
    if (i === 0) {
      const span = Math.min(width-120, windowDepth*4.1);
      return project(14,windowDepth,windowDepth*.105,span,span*.083);
    }
    const row = (room-windowDepth)/2;
    const gap = crossing ? (boundary[0] === 0 ? 1 : -1)*row*.10 : 0;
    const top = 22+windowDepth + (i === 1 ? gap : row);
    const extra = !step && previewLayer === i ? row*.14 : 0;
    return project(top-extra*(i-1),row*.98+extra,row*.21,width-92,332);
  }

  const transforms = tiers.map((_,i) => closed(i));
  new ResizeObserver(() => {
    width = stage.clientWidth;
    height = stage.clientHeight;
    schedule();
  }).observe(stage);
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
    const part = planes[node.layer].querySelector(`[${attribute}="${id}"]`);
    parts[id] = part;
    // In the spread view the sheet is almost horizontal. Keep the symbols
    // upright at their projected coordinates and use the full map when pinned.
    const badge = document.createElement('span');
    badge.className = 'badge';
    badge.setAttribute('aria-hidden','true');
    if (node.layer) {
      badge.innerHTML = `<svg viewBox="0 0 100 100">${window.rainSymbol(node.icon)}</svg><b>${node.label}</b>`;
      badge.classList.toggle('left',node.x>1200);
    } else {
      badge.classList.add('pane');
      badge.textContent = node.label;
    }
    planes[node.layer].append(badge);
    badges[id] = badge;
    if (duties[id]) {
      const describe = on => {
        if (inspecting === node.layer) find('.hint').textContent = on
          ? duties[id] : 'Select a component to open its guide';
      };
      part.onpointerenter = () => describe(true);
      part.onpointerleave = () => describe(false);
      part.addEventListener('focusin',() => describe(true));
      part.addEventListener('focusout',() => describe(false));
    }
  }

  const active = () => inspecting === null && phase < 1 ? steps[index] : null;
  const pair = step => [nodes[step.from].layer,nodes[step.to].layer];
  function point(id) {
    const {layer,x,y} = nodes[id];
    return projectPoint(layer,x,y);
  }
  function projectPoint(layer,x,y) {
    const [a,b,c,d,e,f] = transforms[layer];
    return [x*a + y*c + e, x*b + y*d + f];
  }

  // Lift just the changed rows into the plane of the screen. The original
  // window stays in place, including the secondary changes in other panes.
  const detail = document.createElement('div');
  detail.className = 'rain-window close-up';
  detail.inert = true;
  planes[0].append(detail);
  let shown;
  let focus;
  function showWindow() {
    const rows = window.replayRain(planes[0],flow,awaitingWindow ? index-1 : index);
    if (rows === shown) return;
    shown = rows;
    const [anchor] = rows;
    detail.replaceChildren();
    focus = null;
    if (!anchor) return;
    const pane = anchor.closest('[data-region]');
    const copy = document.createElement('div');
    copy.className = 'rw-panel';
    copy.style.width = anchor.offsetWidth+'px';
    copy.replaceChildren(...rows.map(row => row.cloneNode(true)));
    detail.append(copy);
    focus = {
      x:pane.offsetLeft + anchor.offsetLeft + anchor.offsetWidth/2,
      y:pane.offsetTop + anchor.offsetTop + anchor.offsetHeight/2,
      width:detail.offsetWidth, height:detail.offsetHeight
    };
  }

  /** Keep the close-up inside the window, leaving the wire and pane name clear. */
  function positionDetail() {
    const [x,y] = projectPoint(0,focus.x,focus.y);
    const top = projectPoint(0,focus.x,0)[1]+34;
    const bottom = projectPoint(0,focus.x,900)[1]-66;
    const scale = Math.min(1.6,(bottom-top)/focus.height);
    const w = focus.width*scale;
    const h = focus.height*scale;
    const left = Math.max(40,Math.min(width-w-40,x-w/2));
    const start = Math.max(top,Math.min(bottom-h,y-h/2));
    detail.style.transform = `translate(${left}px,${start}px) scale(${scale})`;
    return {left,top:start,right:left+w,bottom:start+h};
  }

  /** Keep both endpoints connected as the space between planes changes. */
  function connect(step) {
    const [x,y] = point(step.from);
    const [a,b] = point(step.to);
    const side = nodes[step.from].layer === nodes[step.to].layer;
    // Bend around the labels. A pair in the same column connects on
    // the left. A pair on the bottom row can use the space below the map.
    const vertical = side && nodes[step.from].x === nodes[step.to].x;
    const below = side && Math.min(nodes[step.from].y,nodes[step.to].y) > 600;
    const sign = side ? (below ? 1 : -1) : Math.sign(b-y);
    const start = vertical ? y : y + sign*36;
    const end = vertical ? b : b + (side ? sign : -sign)*34;
    const acrossWindow = nodes[step.from].layer === 0 || reachesWindow(step);
    const bend = side ? (below ? Math.max(start,end)+40 : Math.min(start,end)-height*.15)
      : acrossWindow ? Math.min(start,end)+Math.abs(start-end)*.16 : (start+end)/2;
    const left = Math.min(x,a)-170;
    const path = vertical
      ? `M${x-36} ${y} C${left} ${y} ${left} ${b} ${a-34} ${b}`
      : `M${x} ${start} C${x} ${bend} ${a} ${bend} ${a} ${end}`;
    route.setAttribute('d',path);
    find('.under').setAttribute('d',path);
    find('.pin').setAttribute('cx',vertical ? x-36 : x);
    find('.pin').setAttribute('cy',start);
    const angle = vertical ? 0 : (side ? -sign : sign)*90;
    find('.tip').setAttribute('transform',`translate(${vertical ? a-34 : a} ${end}) rotate(${angle})`);
    const fraction = reduced.matches ? 1 : Math.max(0,Math.min(1,(phase-.15)/(arrival(step)-.15)));
    const p = route.getPointAtLength(fraction*route.getTotalLength());
    find('.dot').setAttribute('transform',`translate(${p.x} ${p.y})`);
    find('.dot').style.opacity = fraction === 1 ? 0 : 1;
  }

  // The camera moves only the stage. The step list and playback controls
  // retain their screen positions. Keep source and destination in frame.
  const camera = { zoom:1, x:0, y:0 };
  function moveCamera(step,bounds) {
    const target = { zoom:1, x:0, y:0 };
    if (step && page.dataset.camera === 'follow') {
      const [x,y] = point(step.from);
      const [a,b] = point(step.to);
      target.zoom = Math.min(2.2, width/(Math.abs(a-x)+440), height/(Math.abs(b-y)+310));
      // Include the arc on the outward side of a same-layer route.
      const lift = nodes[step.from].layer === nodes[step.to].layer
        ? Math.min(nodes[step.from].y,nodes[step.to].y)>600 ? -40 : 50
        : 0;
      target.x = width/2 - target.zoom*(x+a)/2;
      target.y = height/2 - target.zoom*((y+b)/2-lift);
      if (bounds) {
        const left = Math.min(bounds.left-20,x-205,a-205);
        const right = Math.max(bounds.right+20,x+235,a+235);
        const bottom = Math.max(y,b)+85;
        const top = bounds.top-35;
        target.zoom = Math.min(1.65,width/(right-left),height/(bottom-top));
        target.x = width/2 - target.zoom*(left+right)/2;
        target.y = height/2 - target.zoom*(top+bottom)/2;
      }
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
      const interval = reachesWindow(steps[index]) ? duration+1600 : duration;
      phase += Math.min(100, now - previous) * Number(find('#speed').value) / interval;
      if (phase >= 1) {
        if (index === steps.length - 1) { running = false; phase = 1; }
        else {
          index++;
          phase = 0;
          awaitingWindow = reachesWindow(steps[index]) && !reduced.matches;
        }
        render();
      }
    }
    // A timed response becomes visible when the packet reaches the window.
    // Seeking to a step instead shows its result immediately.
    if (awaitingWindow && phase >= arrival(steps[index])) {
      awaitingWindow = false;
      showWindow();
    }
    previous = now;
    const step = active();
    const expanded = Boolean(step || preview || previewLayer !== null);
    stage.classList.toggle('open', expanded || inspecting !== null);
    stage.classList.toggle('inspecting', inspecting !== null);
    stage.classList.toggle('tracing', Boolean(step));
    let moving = false;
    planes.forEach((plane,i) => {
      let target = closed(i);
      if (inspecting !== null) {
        const scale = Math.min((height-36)/900,(width-60)/1440);
        target = i === inspecting
          ? [scale,0,0,scale,(width-1440*scale)/2,(height-900*scale)/2]
          : project(i*height*.29,height*.41,height*.08,width-90,300);
      } else if (expanded) {
        target = spread(i,step);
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
    if (expanded && inspecting === null) {
      for (const [id,badge] of Object.entries(badges)) {
        const [x,y] = point(id);
        badge.style.transform = `translate(${x}px,${y}px) translate(-50%,-50%)`;
      }
    }
    if (step) {
      connect(step);
      rail.children[index].style.setProperty('--progress',phase*100+'%');
    }
    // Follow mode can crop the whole window during a process-to-agent
    // exchange. Only magnify a pane while the camera includes the window.
    const inView = step && (page.dataset.camera === 'full' || pair(step).includes(0));
    detail.hidden = !focus || !inView;
    const bounds = !detail.hidden && positionDetail();
    const panning = moveCamera(step,bounds);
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
    showWindow();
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
    const members = new Set(steps.flatMap(s => [s.from,s.to]));
    const layers = new Set([...members].map(id => nodes[id].layer));
    planes.forEach((plane,i) => {
      const selected = inspecting === i;
      tabs[i].setAttribute('aria-pressed',selected);
      plane.classList.toggle('chosen', selected);
      for (const link of plane.querySelectorAll('a')) link.setAttribute('tabindex', selected ? 0 : -1);
      plane.classList.toggle('faded', inspecting !== null ? !selected : Boolean(step && !layers.has(i)));
    });
    for (const [id, part] of Object.entries(parts)) {
      for (const el of [part,badges[id]]) {
        el.classList.toggle('inactive', Boolean(step && layers.has(nodes[id].layer) && !members.has(id)));
        el.classList.toggle('endpoint', Boolean(step && (id === step.from || id === step.to)));
      }
    }
    for (const region of planes[0].querySelectorAll('[data-region=toolbar],[data-region=status]')) {
      region.classList.toggle('inactive',Boolean(step));
    }
    wire.style.visibility = step ? 'visible' : 'hidden';
    renderDetails(payload);
    controls();
    schedule();
  }

  // Keep step controls mounted while the playhead advances. Replacing a
  // focused menu or segment would close the menu or lose keyboard focus.
  function buildTimeline() {
    rail.replaceChildren();
    stepMenu.replaceChildren();
    steps.forEach((item,i) => {
      stepMenu.add(new Option(item.payload,i));
      const segment = button(rail,'',() => seek(i));
      segment.title = `Step ${i+1} · ${item.payload}`;
      segment.setAttribute('aria-label',segment.title);
    });
  }

  /** Keep the transport in place. Only open the caption when there is a selection. */
  function renderDetails(payload) {
    const info = find('.info');
    const selected = inspecting !== null;
    info.hidden = !payload && !selected;
    find('.hint').textContent = selected ? 'Select a component to open its guide'
      : payload ? '← →  Step   ·   Space  Play / pause   ·   Esc  Overview'
      : 'Hover to separate the layers or select one to inspect it';
    if (info.hidden) return;

    const pair = find('.pair');
    const heading = find('.summary h2');
    const note = find('.summary p');
    const citation = find('.summary a');
    heading.hidden = !selected;
    stepMenu.hidden = selected;
    if (selected) {
      const [name,,title,detail,path] = tiers[inspecting];
      pair.innerHTML = `<small data-tier="${inspecting}">${name}</small>`;
      heading.textContent = title;
      note.textContent = detail;
      citation.href = source+path;
    } else {
      const tag = id => `<span data-tier="${nodes[id].layer}">${id==='cli' ? 'CLI client' : nodes[id].label}</span>`;
      const status = phase === 1 ? 'Complete' : `Step ${index+1} / ${steps.length}`;
      pair.innerHTML = `<small>${status}</small>${tag(payload.from)} <b>→</b> ${tag(payload.to)}`;
      note.textContent = payload.detail;
      citation.href = source+payload.source;
      stepMenu.selectedIndex = index;
    }
    [...rail.children].forEach((segment,i) => {
      segment.style.setProperty('--progress', (i<index ? 100 : i===index ? phase*100 : 0)+'%');
      if (index===i) segment.setAttribute('aria-current','step');
      else segment.removeAttribute('aria-current');
    });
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
    steps = flows[i]?.steps ?? [];
    flow = steps.length ? i : -1;
    menu.selectedIndex = flow+1;
    buildTimeline();
    inspecting = previewLayer = null;
    preview = false;
    index = phase = 0;
    running = steps.length > 0 && autoplay;
    awaitingWindow = running && !reduced.matches && reachesWindow(steps[0]);
    previous = performance.now();
    render();
  }
  flows.forEach((flow,i) => menu.add(new Option(flow.title,i)));
  menu.onchange = () => choose(menu.selectedIndex-1);
  stepMenu.onchange = () => seek(stepMenu.selectedIndex);
  stepMenu.onfocus = stepMenu.onpointerdown = () => {
    running = false;
    controls();
  };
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
    stepMenu.selectedIndex = index;
    find('#speed').value = history.state?.speed ?? '1';
  }));
  window.addEventListener('hashchange',openStep);
  openStep();
})();
