/**
 * Exploded projection of the three native panes. The HTML and SVG guides
 * share an affine transform, so the hit areas stay anchored during a lift.
 */
(() => {
  const parts = [
    {
      region: 'files', name: 'Files', color: 'var(--sea)', crate: 'rain-tree',
      title: 'Choose the next file',
      text: 'Six files need close review. Two more belong to Review. The generated files sit in a separate group below the list.',
      path: 'view/board.rs'
    },
    {
      region: 'reader', name: 'Diff reader', color: 'var(--tint)', crate: 'rain-diffview',
      title: 'Read code in context',
      text: 'The reader places replies beside the line they discuss. The orphaned comment above line 1 still shows the code its author saw.',
      path: 'view/diff.rs'
    },
    {
      region: 'conversation', name: 'Conversation', color: 'var(--amber)', crate: 'rain-app',
      title: 'Decide who acts next',
      text: 'The same threads appear here by state. Your turn needs a reply. Addressed asks you to confirm a fix. Orphaned keeps the original excerpt.',
      path: 'view/conversation.rs#L731-L779'
    }
  ];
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

  /** Pin a pane or release it on a second click. The last description stays visible. */
  function select(index, hold = true) {
    pinned = hold && !(pinned && selected === index);
    selected = index;
    const part = parts[selected];
    buttons.forEach((button, i) => button.setAttribute('aria-pressed', pinned && i === selected));
    find('.description').style.setProperty('--part', part.color);
    find('#package').textContent = part.crate;
    find('#subject').textContent = part.title;
    find('#message').textContent = part.text;
    find('#guide').href = 'atlas.html#' + ['files','diff','agent'][index];
    find('#guide').textContent = 'Guide ↗';
    find('#code').textContent = part.path.split('/')[1].split('#')[0] + ' ↗';
    find('#code').href = 'https://github.com/SumitPatel12/rain-diff/blob/acd038ac38f3358327b396fb7bc9bd4bb9cdca9e/crates/rain-app/src/' + part.path;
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
  select(selected,false);
})();
