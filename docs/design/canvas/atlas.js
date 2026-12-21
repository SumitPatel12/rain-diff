/**
 * The overview, guides and data sheets share one canvas. Section keys double as URL
 * fragments so each sheet can be bookmarked and browser history works offline.
 */
(() => {
  const page = document.querySelector('.atlas');
  const sections = window.rainSections;
  const source = 'https://github.com/SumitPatel12/rain-diff/blob/acd038ac38f3358327b396fb7bc9bd4bb9cdca9e/crates/';
  // Paths run from an edge of the illustrated section to the matching control.
  const leaders = {
    load:    [842,460,'M880 339V365L842 402V460'],
    files:   [531,515,'M426 423H447V515H531'],
    diff:    [766,638,'M426 819H525L706 638H766'],
    session: [960,807,'M1046 1103V977L960 891V807'],
    api:     [1385,460,'M1574 387H1535L1462 460H1385'],
    agent:   [1382,789,'M1574 948H1538L1382 792V789']
  };
  const number = key => '0' + (Object.keys(sections).indexOf(key)+1);
  const zoomIcon = '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10" cy="10" r="7"/><path d="m15 15 6 6M6 10h8M10 6v8"/></svg>';
  const symbol = name => `<svg viewBox="0 0 100 100" class="symbol" aria-hidden="true">${window.rainSymbol(name)}</svg>`;
  const citation = path => `<a class="citation" href="${source+path}" target="_blank" rel="noopener"
    title="${path}">${path.split('/').pop().replace('#L', ' · ').split('-L')[0]} ↗</a>`;
  const architecture = key => {
    if (key === 'files' || key === 'diff') return 'window';
    return key === 'load' || key === 'session' ? 'process' : 'agent';
  };
  function trace(key) {
    const {flow,step} = window.rainContracts[key];
    return `<a class="trace" href="stack.html#flow-${flow+1}-${step+1}">Trace related step ↗</a>`;
  }

  function area(key) {
    const {title, items} = sections[key];
    const wide = key === 'load' || key === 'session';
    return `<section class="area ${wide ? 'wide' : ''}" data-area="${key}">
      <a class="sheet-link" href="#${key}" aria-label="Open ${title}">
        <h2><b>${number(key)}</b> ${title} <span>↗</span></h2>
        <div class="items">${items.map(item => `<div class="item">${symbol(item.icon)}
          <div><strong>${item.name}</strong><p>${item.note}</p></div></div>`).join('')}</div>
      </a>
      <button class="enlarge" aria-label="Zoom into ${title}" title="Zoom into ${title}">${zoomIcon}</button>
    </section>`;
  }

  function leader(key) {
    const [x,y,d] = leaders[key];
    return `<a href="#${key}" data-area="${key}" aria-label="Open ${sections[key].title}">
      <path d="${d}" class="under"/><path d="${d}"/>
      <circle cx="${x}" cy="${y}" r="20"/><text x="${x}" y="${y+7}">${number(key)}</text>
    </a>`;
  }

  function overview(view) {
    const maps = {overview:'Window',process:'Process',handoff:'Agent'};
    if (!Object.hasOwn(maps,view)) view = 'overview';
    const windowView = view === 'overview';
    const keys = Object.keys(sections);
    page.innerHTML = `<header class="atlas-bar">
        <h1>Rain <span>/</span> System atlas</h1>
        <nav aria-label="Center drawing">
          ${Object.entries(maps).map(([key,label]) =>
            `<a href="#${key}" ${key===view ? 'aria-current="page"' : ''}>${label}</a>`).join('')}
        </nav><button class="closer">${zoomIcon} Zoom in</button><a class="trace" href="architecture.html">Architecture ↗</a>
      </header>
      <div class="overview">
        <div class="scene"></div>
        <svg class="leaders" viewBox="0 0 2000 1414">${windowView ? keys.map(leader).join('') : ''}</svg>
        ${keys.map(area).join('')}
      </div>
      <footer><span>Choose a section or a numbered pin to open its guide.</span>
        <span>Use the magnifier for a closer look &nbsp; · &nbsp; Esc to fit</span></footer>`;
    const scene = page.querySelector('.scene');
    if (windowView) window.mountRain(scene);
    else {
      scene.innerHTML = window.rainMaps.draw(view === 'process' ? 'process' : 'agent','');
      page.querySelector('footer span').textContent = 'Select a component on the map to open its guide.';
    }
    page.querySelector('.closer').onclick = () => window.focusDrawing(scene);
    for (const key of keys) {
      const pair = page.querySelectorAll('[data-area="'+key+'"]');
      const highlight = on => pair.forEach(node => node.classList.toggle('lit',on));
      for (const node of pair) {
        node.onpointerenter = () => highlight(true);
        node.addEventListener('focusin', node.onpointerenter);
        node.onpointerleave = () => highlight(false);
        node.addEventListener('focusout', node.onpointerleave);
      }
    }
    for (const control of page.querySelectorAll('.enlarge')) {
      control.onclick = () => window.focusDrawing(control.parentElement);
    }
  }

  function sheet(key) {
    const {title, summary, stages, cases, related} = sections[key];
    page.innerHTML = `<article class="sheet" data-area="${key}">
      <header class="atlas-bar"><a href="#overview">← System atlas</a>
        <span>Rain &nbsp; / &nbsp; Section ${number(key)} of 06</span>
        <a class="model-link" href="#model-${key}">API &amp; data · ${window.rainContracts[key].type} →</a>
        ${key==='api' ? '<a href="#model-events">Events →</a>' : ''}${trace(key)}</header>
      <div class="intro"><h1>${title}</h1><p>${summary}</p></div>
      <div class="body">
        <figure>${window.rainFigure(key)}<figcaption>${window.rainCaptions[key]}</figcaption></figure>
        <section class="stages">
          <h2>How it works</h2>
          ${stages.map((s,i) => `<div class="step">
            ${symbol(s.icon)}<div><h3><b>0${i+1}</b> ${s.name}</h3>
            <p>${s.note}</p>${citation(s.source)}</div></div>`).join('')}
        </section>
      </div>
      <section class="branches">
        ${cases.map(c => `<div><h3>${c.when}</h3><p>${c.then}</p>${citation(c.source)}</div>`).join('')}
      </section>
      <footer><span>Rain &nbsp; / &nbsp; Code references at acd038a</span>
      <a href="#${related}">Related &nbsp; / &nbsp; ${sections[related].title} →</a></footer></article>`;
  }

  /** A type sheet pairs the field definitions with a changeable worked example. */
  function model(key) {
    const {title,question,type,typeSource,fields,calls,invariant} = window.rainContracts[key];
    const sample = window.rainModels[key];
    const topic = key==='events' ? 'api' : key;
    page.innerHTML = `<article class="sheet implementation" data-area="${topic}">
      <header class="atlas-bar"><a href="#${topic}">← ${sections[topic].title}</a>
        <a href="#overview">System atlas</a>
        <a href="architecture.html#${architecture(key)}">Architecture ↗</a>${trace(key)}</header>
      <div class="intro"><h1>${title}</h1><p>${question}</p></div>
      <div class="body">
        <section class="sample">
          <div class="modes" role="group" aria-label="Compare examples"></div>
          <figure><svg viewBox="0 0 1000 520" role="img"></svg>
            <figcaption aria-live="polite"></figcaption></figure>
        </section>
        <section class="stages fields">
          <h2>${type} ${citation(typeSource)}</h2>
          ${fields.map(f => `<div class="step"><div><h3><code>${f.name}</code></h3>
            <p>${f.meaning}</p>${citation(f.source)}</div></div>`).join('')}
        </section>
      </div>
      <section class="branches">
        ${calls.map(c => `<div><h3><code>${c.name}</code></h3><p>${c.note}</p>${citation(c.source)}</div>`).join('')}
      </section>
      <footer><strong>What to watch for</strong><span>${invariant}</span></footer>
      </article>`;
    const group = page.querySelector('.modes');
    const drawing = page.querySelector('.sample svg');
    function show(index) {
      [...group.children].forEach((button,j) => button.setAttribute('aria-pressed',j===index));
      drawing.innerHTML = sample.draw(index);
      drawing.setAttribute('aria-label',sample.labels[index]+'. '+sample.captions[index]);
      page.querySelector('figcaption').textContent = sample.captions[index];
    }
    sample.labels.forEach((label,index) => {
      const button = document.createElement('button');
      button.textContent = label;
      button.onclick = () => {
        show(index);
        // Back from a workflow should restore the case that prompted the visit.
        history.replaceState({topic:key,example:index},'');
      };
      group.append(button);
    });
    const saved = history.state;
    show(saved?.topic === key && sample.labels[saved.example] ? saved.example : sample.initial);
  }

  function draw() {
    const key = location.hash.slice(1);
    const topic = key.slice(6);
    if (key.startsWith('model-') && Object.hasOwn(window.rainContracts,topic)) model(topic);
    else if (Object.hasOwn(sections,key)) sheet(key);
    else overview(key);
    document.title = 'Rain · ' + (page.querySelector('.sheet h1')?.textContent || 'System atlas');
    window.focusDrawing();
    const title = page.querySelector('h1');
    title.tabIndex = -1;
    title.focus({preventScroll:true});
  }
  window.addEventListener('hashchange', draw);
  window.addEventListener('keydown', event => {
    if (event.key !== 'Escape') return;
    const detail = page.querySelector('.implementation');
    if (detail) location.hash = detail.dataset.area;
    else if (page.querySelector('.sheet')) location.hash = 'overview';
    else window.focusDrawing();
  });
  draw();
})();
