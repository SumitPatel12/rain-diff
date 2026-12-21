/**
 * Play a fixture in the full-size review window. The same step keys drive the
 * tilted stack. No review is opened and no requests leave this page.
 */
(() => {
  const host = document.querySelector('.native');
  window.mountRain(host);
  const flows = window.rainWorkflows;
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  const bar = document.createElement('nav');
  bar.className = 'demo';
  bar.setAttribute('aria-label','Example playback');
  bar.innerHTML = `<div class="controls">
    <select aria-label="Example"><option>Try a review action</option></select>
    <button class="prev" aria-label="Previous step">←</button>
    <button class="play">Play</button>
    <button class="next" aria-label="Next step">→</button>
    <button class="restart">Reset</button>
    </div>
    <div class="readout" aria-live="polite"></div>
    <a href="stack.html">Trace through layers ↗</a>`;
  document.body.append(bar);
  const find = selector => bar.querySelector(selector);
  const menu = find('select');
  flows.forEach(item=>menu.add(new Option(item.title)));
  let flow = -1;
  let step = 0;
  let timer = null;

  function render() {
    window.saveRainStep(flow,step);
    window.replayRain(host,flow,step);
    const steps = flows[flow]?.steps;
    const end = steps && step === steps.length-1;
    menu.selectedIndex = flow+1;
    find('.prev').disabled = !steps || !step;
    find('.next').disabled = !steps || end;
    find('.restart').disabled = !steps;
    find('.play').textContent = timer ? 'Pause' : end ? 'Replay' : 'Play';
    const link = find('a');
    link.href = 'stack.html?theme='+document.documentElement.dataset.theme
      + (steps ? `#flow-${flow+1}-${step+1}` : '');
    find('.readout').innerHTML = steps
      ? `<strong>${step+1} / ${steps.length} &nbsp; ${steps[step].payload}</strong>
          <span>${steps[step].detail}</span>`
      : '<strong>Interactive example</strong><span>Try Viewed, or use Ask to replay the existing question. Shift+R simulates a reload. Other controls are illustrative.</span>';
    // Direct interaction is available on the initial scene. Replay replaces
    // descendants, so reacquire the current controls when resetting.
    if (!steps) {
      for (const [selector,id] of [['.rw-file-head .rw-action',2],['.rw-question .rw-tools .rw-action:nth-child(2)',1]]) {
        const action = host.querySelector(selector);
        action.classList.add('try-action');
        action.setAttribute('role','button');
        action.tabIndex = 0;
        action.title = 'Try the example · '+flows[id].title;
        action.onclick = () => select(id);
        action.onkeydown = event => {
          if (['Enter',' '].includes(event.key)) { event.preventDefault(); select(id); }
        };
      }
    }
  }

  function move(index,play=false) {
    clearTimeout(timer);
    timer = null;
    step = index;
    if (play && step+1 < flows[flow].steps.length) {
      timer = setTimeout(()=>move(step+1,true),3200);
    }
    render();
  }
  function select(id) {
    flow = id;
    move(0,flow >= 0 && !reduced.matches);
  }

  menu.onchange = () => select(menu.selectedIndex-1);
  find('.prev').onclick = () => move(step-1);
  find('.next').onclick = () => move(step+1);
  find('.restart').onclick = () => select(-1);
  find('.play').onclick = () => {
    if (flow < 0) flow = 0;
    move(step+1 === flows[flow].steps.length ? 0 : step,!timer);
  };
  function sync() {
    const position = window.readRainStep();
    flow = position?.flow ?? -1;
    move(position?.step ?? 0);
  }
  window.addEventListener('hashchange',sync);
  window.addEventListener('pagehide', () => move(step));
  window.addEventListener('pageshow', () => requestAnimationFrame(render));
  document.addEventListener('keydown', event => {
    if (event.key === 'Escape') select(-1);
    if (event.metaKey || event.ctrlKey || event.altKey || event.target.closest('select,input')) return;
    if (event.key.toLowerCase() === 'r' && event.shiftKey) select(3);
    if (event.key === 'ArrowLeft') find('.prev').click();
    if (event.key === 'ArrowRight') find('.next').click();
  });
  document.querySelector('.viewer .theme').addEventListener('click',render);
  new ResizeObserver(() => {
    document.querySelector('.viewport').style.bottom = bar.offsetHeight+'px';
  }).observe(bar);
  sync();
})();
