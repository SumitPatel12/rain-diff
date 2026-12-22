/**
 * Fit one fixed-size .canvas to the browser. Load after the drawing's markup.
 * Views keep their native coordinates, even during manual zoom or resizing.
 */
(() => {
  const page = document.querySelector('.canvas');
  const root = document.documentElement;
  const views = [
    ['screen', 'Rain window'],
    ['atlas', 'System atlas'],
    ['flow', 'Comment reload'],
    ['architecture', 'Architecture layers'],
    ['layers', 'Exploded window'],
    ['stack', 'Full stack'],
    ['follow', 'Follow the flow'],
  ];
  const bar = document.createElement('nav');
  bar.className = 'viewer';
  bar.setAttribute('aria-label', 'Design viewer');
  bar.innerHTML = `
    <img alt="" src="../../../assets/icon/rain-small.svg">
    <strong>Rain</strong>
    <select autocomplete="off" aria-label="Design"></select>
    <button class="minus" aria-label="Zoom out">−</button>
    <button class="zoom" title="Show at actual size"></button>
    <button class="plus" aria-label="Zoom in">+</button>
    <button class="fit">Fit page</button>
    <button class="theme"></button>`;
  const viewport = document.createElement('div');
  viewport.className = 'viewport';
  const frame = document.createElement('div');
  frame.className = 'frame';
  page.before(bar, viewport);
  viewport.append(frame);
  frame.append(page);
  const control = name => bar.querySelector('.' + name);
  const selector = bar.querySelector('select');
  const url = new URL(location.href);
  // File URLs can have separate storage. Carry the explicit choice across views.
  const validTheme = value => ['light', 'dark'].includes(value);
  const system = matchMedia('(prefers-color-scheme: dark)');
  let choice = url.searchParams.get('theme');
  try {
    if (!validTheme(choice)) choice = localStorage.getItem('rain.design.theme');
  } catch { /* Local file storage can be disabled. */ }
  function applyTheme() {
    const dark = validTheme(choice) ? choice === 'dark' : system.matches;
    root.dataset.theme = dark ? 'dark' : 'light';
    control('theme').textContent = dark ? 'Light' : 'Dark';
    control('theme').title = 'Switch to ' + control('theme').textContent.toLowerCase() + ' theme';
  }
  control('theme').onclick = () => {
    choice = root.dataset.theme === 'dark' ? 'light' : 'dark';
    try { localStorage.setItem('rain.design.theme', choice); } catch {}
    if (url.searchParams.has('theme')) {
      url.hash = location.hash;
      url.searchParams.set('theme', choice);
      try { history.replaceState(history.state, '', url); } catch {}
    }
    applyTheme();
  };
  system.addEventListener('change', applyTheme);
  applyTheme();
  // Keep the theme on cross-document links, including the section fragment.
  page.addEventListener('click', event => {
    const link = event.target.closest('a[href*=".html"]');
    if (!link) return;
    const target = new URL(link.getAttribute('href'), location.href);
    target.searchParams.set('theme', root.dataset.theme);
    link.setAttribute('href', target.href);
  }, true);

  for (const [name, title] of views) {
    const path = name + '.html';
    selector.add(new Option(title, path, false, url.pathname.endsWith('/' + path)));
  }
  const guides = document.createElement('optgroup');
  guides.label = 'Original guides';
  guides.append(
    new Option('Engineering brief','../index.html'),
    new Option('Review session','../archify.html'),
    new Option('Diff reader','../diagram-design.html')
  );
  selector.append(guides);
  selector.onchange = () => {
    const target = new URL(selector.value, location.href);
    const canReplay = path => /\/(stack|follow|screen)\.html$/.test(path);
    if (canReplay(url.pathname) && canReplay(target.pathname)) target.hash = location.hash;
    if (validTheme(choice)) target.searchParams.set('theme', choice);
    location.assign(target);
  };

  // Some browsers restore form values after pageshow on history traversal.
  window.addEventListener('pageshow', () => requestAnimationFrame(() => {
    selector.value = page.dataset.camera
      ? (page.dataset.camera === 'full' ? 'stack.html' : 'follow.html')
      : url.pathname.split('/').pop();
  }));

  let scale = 1;
  let fitted = true;
  const width = page.offsetWidth;
  const fullHeight = page.offsetHeight;
  const minHeight = Number(page.dataset.minHeight) || fullHeight;
  function resize() {
    // The stack can change its projection on wide screens. Fixed drawings
    // keep their original aspect ratio and retain their exact coordinates.
    const ratio = (viewport.clientHeight-16) / Math.max(1,viewport.clientWidth-16);
    const height = Math.max(minHeight,Math.min(fullHeight,Math.floor(width*ratio)));
    if (minHeight < fullHeight) page.style.height = height + 'px';
    const room = Math.min((viewport.clientWidth - 16) / width, (viewport.clientHeight - 16) / height);
    if (fitted) scale = Math.max(0.01, room);
    frame.style.width = Math.ceil(width * scale) + 'px';
    frame.style.height = Math.ceil(height * scale) + 'px';
    page.style.transform = 'scale(' + scale + ')';
    control('zoom').textContent = Math.round(scale * 100) + '%';
    control('fit').setAttribute('aria-pressed', fitted);
    control('minus').disabled = scale <= 0.05;
    control('plus').disabled = scale >= 3;
  }
  /** Zoom to a numeric scale, or pass null to resume automatic fitting. */
  function zoom(value) {
    // Preserve the drawing point at the viewport center.
    const bounds = page.getBoundingClientRect();
    const x = (viewport.clientWidth / 2 - bounds.left) / scale;
    const y = (viewport.clientHeight / 2 + viewport.offsetTop - bounds.top) / scale;
    fitted = value == null;
    if (!fitted) scale = Math.max(.05, Math.min(3, value));
    resize();
    viewport.scrollTo(x * scale - viewport.clientWidth / 2, y * scale - viewport.clientHeight / 2);
  }
  control('plus').onclick = () => zoom(scale * 1.3);
  control('minus').onclick = () => zoom(scale / 1.3);
  control('zoom').onclick = () => zoom(1);
  control('fit').onclick = () => zoom(null);
  /** Fit a region of the original drawing. Omit the element to restore the page. */
  window.focusDrawing = element => {
    if (!element) return zoom(null);
    const box = element.getBoundingClientRect();
    const origin = page.getBoundingClientRect();
    const x = (box.left - origin.left + box.width / 2) / scale;
    const y = (box.top - origin.top + box.height / 2) / scale;
    zoom(scale * Math.min((viewport.clientWidth-56)/box.width, (viewport.clientHeight-56)/box.height));
    viewport.scrollTo(x * scale - viewport.clientWidth / 2, y * scale - viewport.clientHeight / 2);
  };
  new ResizeObserver(resize).observe(viewport);
  resize();
})();
