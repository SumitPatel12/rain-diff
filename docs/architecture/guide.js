const roles = {
  rain: 'Binary entry point',
  'rain-cli': 'Argument handling, GitHub import, background launch, session reuse and HTTP client',
  'rain-app': 'Window lifecycle, loader, input routing, feature state and views',
  'rain-server': 'Loopback routes, session lock, request and shutdown coordination',
  'rain-core': 'Shared models, commands, paths, content hashing, fuzzy queries and movement detection',
  'rain-git': 'Git processes, path grouping, patch parser, blobs, line maps and watches',
  'rain-triage': 'Classification, risk, facts, stable order and reasons',
  'rain-overview': 'Brief checks, overview validation, coverage, tags, chapters and queue',
  'rain-comments': 'Mutations, imports, exports, reanchoring, persistence and thread widgets',
  'rain-ask': 'Prompt context, redaction and local answering process',
  'rain-tree': 'Changes tree, file metadata, filtering and icons',
  'rain-diffview': 'File and row indexing, virtual list, selection, split pairing and word changes',
  'rain-syntax': 'Highlighting engines, palette and lexical carry',
  'rain-diagram': 'Native graph layouts, hit targets and rendering',
  'rain-lab': 'Animated diagram schemas, examples, styles and timeline',
  xtask: 'Development commands for fixtures and icons'
};
const el = id => document.getElementById(id);
const packages = Object.keys(roles);
const short = name => name.replace(/^rain-/, '');
const scope = el('scope'), query = el('query');
const node = (tag, text) => {
  const item = document.createElement(tag);
  item.textContent = text;
  return item;
};
function link(path, label) {
  const a = node('a',label);
  a.href = '../../' + path;
  return a;
}
for (const name of packages) {
  const row = el('crates').insertRow();
  row.insertCell().append(link(catalog[name].root + '/Cargo.toml', short(name)));
  row.insertCell().textContent = roles[name];
  row.insertCell().textContent = catalog[name].deps.filter(d => catalog[d]).map(short).join(', ') || '—';
  scope.add(new Option(name, name));
}
function refresh() {
  const needle = query.value.toLowerCase().trim();
  const list = document.createDocumentFragment();
  el('files').replaceChildren();
  let total = 0;
  for (const name of scope.value ? [scope.value] : packages) {
    const {root, deps, modules} = catalog[name];
    if (scope.value) {
      const info = node('details','');
      info.append(node('summary', 'Dependencies and ' + Object.keys(modules).length + ' source files'));
      const box = node('div','');
      const users = packages.filter(p => catalog[p].deps.includes(name));
      box.append(node('p','Direct dependencies · ' + (deps.join(', ') || 'none')),
                 node('p','Used by · ' + (users.join(', ') || 'none')));
      for (const file in modules) box.append(link(root+'/src/'+file,file), '  ');
      info.append(box);
      el('files').append(info);
    }
    for (const [file, models] of Object.entries(modules)) {
      for (const [type, line, src] of models) {
        if (!(name+' '+file+' '+src).toLowerCase().includes(needle)) continue;
        const card = node('details','');
        const heading = node('summary',type);
        heading.append(node('small',name+'/'+file+' · '+line));
        const origin = node('div','');
        origin.append(link(root+'/src/'+file,'Open source file'));
        card.append(heading,node('pre',src),origin);
        list.append(card);
        total++;
      }
    }
  }
  el('count').textContent = total+' declarations';
  el('results').replaceChildren(list);
  el('results').scrollTop = 0;
}
scope.onchange = query.oninput = refresh;
refresh();
const sections = [...document.querySelectorAll('main section')];
function highlight() {
  const current = sections.filter(s => s.getBoundingClientRect().top <= 100).pop() || sections[0];
  document.querySelectorAll('nav a').forEach(a => a.classList.toggle('active',a.hash === '#'+current.id));
}
window.addEventListener('scroll',highlight,{passive:true});
highlight();
