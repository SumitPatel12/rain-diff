/**
 * Component maps use the same 1440 × 900 space as the Rain window. The center
 * of each symbol is also its anchor for the workflow animation. Routes show
 * possible transitions. Dashed routes carry responses or notifications.
 */
window.rainMaps = (() => {
  const node = (x,y,icon,label,detail,section) => ({x,y,icon,label,detail,section});
  const path = (d,x,y,text,response=false) => ({d,x,y,text,response});
  const process = {
    title:'Rain process',
    subtitle:'Git changes, shared state and the local API',
    nodes:{
      watch:   node(160,162,'watch','Git watch','Refs change','load'),
      banner:  node(520,162,'window','Diff reader','Offer reload','diff'),
      loader:  node(900,162,'loader','Diff loader','Parse patch','load'),
      triage:  node(1270,162,'filter','Triage','Rank files','load'),
      disk:    node(160,420,'disk','Autosave','Replace file','session'),
      session: node(520,420,'session','Session','Review edits','session'),
      anchors: node(900,420,'thread','Anchors','Match old text','session'),
      index:   node(1270,420,'tree','File index','Remap hunks','files'),
      cli:     node(160,681,'cli','Rain CLI','Separate client','api'),
      api:     node(520,681,'api','Local API','Loopback HTTP','api'),
      queue:   node(900,681,'queue','Ask queue','Check claims','agent'),
      slots:   node(1270,681,'command','Local runner','Approved command','agent')
    },
    paths:[
      path('M229 162H449',340,142,'notice',true),
      path('M589 162H829',710,142,'user reloads'),
      path('M969 162H1199',1085,142,'files'),
      path('M1333 200L1385 252V338L1333 390',1320,335,'sort'),
      path('M1201 420H971',1085,400,'new diff'),
      path('M831 420H591',710,400,'merge'),
      path('M451 420H231',340,400,'snapshot'),
      path('M466 386L403 323V259L456 206',336,318,'version',true),
      path('M229 664H449',340,644,'import'),
      path('M451 699H231',340,739,'events',true),
      path('M462 645L406 589V527L459 474',338,574,'edit'),
      path('M581 477L637 533V590L582 645',570,586,'notify',true),
      path('M584 446L835 650',849,582,'question'),
      path('M969 664H1199',1085,644,'free slot'),
      path('M1201 699H971',1085,739,'answer',true)
    ],
    footer:'The loader works on a copy. Rain merges edits made during the reload.'
  };
  const agent = {
    title:'Agent handoff',
    subtitle:'One question, two ways to answer',
    nodes:{
      ask:      node(159,407,'thread','Question','Thread + line','agent'),
      offer:    node(506,407,'queue','Handoff','Check ownership','agent'),
      events:   node(506,162,'cli','Event watch','CLI reads cursor','api'),
      agent:    node(966,162,'agent','Attached agent','Claim thread','agent'),
      prompt:   node(506,681,'notes','Build prompt','Code + discussion','agent'),
      command:  node(966,681,'command','Local command','Run in free slot','agent'),
      gate:     node(966,407,'check','Check reply','Still pending?','agent'),
      reply:    node(1280,407,'session','Session','Publish reply','session')
    },
    paths:[
      path('M228 407H435',331,387,'enqueue'),
      path('M450 364L362 276V199L437 162',230,246,'prefer agent'),
      path('M575 162H895',736,142,'question + ID'),
      path('M1026 196L1127 248V336L1030 382',1245,309,'reply via CLI'),
      path('M448 450L362 536V617L438 681',228,588,'no claim'),
      path('M575 681H895',738,661,'if approved'),
      path('M1024 636L1099 561V490L1031 434',1178,567,'output',true),
      path('M1036 407H1209',1122,387,'valid'),
      path('M897 407H675',786,387,'discard late',true)
    ],
    stop:'<path d="M647 395l24 24m0-24l-24 24" stroke="currentColor" stroke-width="6"/>',
    footer:'A waiting question can stay queued. A late command result cannot overwrite an agent’s answer.'
  };

  function component(id,n,base) {
    return `<a data-node="${id}" href="${base}#${n.section}" transform="translate(${n.x} ${n.y})"
      aria-label="${n.label}, ${n.detail}. Open section">
      <title>${n.label} · ${n.detail} ↗</title>
      <rect x="-133" y="-70" width="266" height="203" fill="transparent"/>
      <circle class="halo" r="71"/>
      <g transform="translate(-65 -65) scale(1.3)">${window.rainSymbol(n.icon)}</g>
      <text y="94" class="map-label">${n.label}</text>
      <text y="126" class="map-note">${n.detail}</text>
    </a>`;
  }

  /** Return an interactive SVG. Pass an empty base for in-page atlas links. */
  function draw(key,base='atlas.html') {
    const data = key === 'process' ? process : agent;
    const marker = 'arrow-'+key;
    return `<svg class="system-map ${key}" viewBox="0 0 1440 900" aria-label="${data.title} component map">
      <defs>
        <marker id="${marker}" markerWidth="16" markerHeight="16" markerUnits="userSpaceOnUse"
          refX="13" refY="8" orient="auto"><path d="M0 0L16 8L0 16L4 8Z" fill="var(--map-color)"/></marker>
      </defs>
      <g class="routes">
        <text class="map-title" x="40" y="54">${data.title}</text>
        <text class="map-caption" x="1400" y="52">${data.subtitle}</text>
        <path d="M40 76H1400M40 833H1400" stroke="var(--line)" stroke-width="2"/>
        ${data.paths.map(p => `<path class="track ${p.response ? 'response' : ''}"
          marker-end="url(#${marker})" d="${p.d}"/><text x="${p.x}" y="${p.y}">${p.text}</text>`).join('')}
        ${data.stop || ''}
        <text class="map-key" x="40" y="874">${data.footer}</text>
      </g>
      ${Object.entries(data.nodes).map(([id,n]) => component(id,n,base)).join('')}
    </svg>`;
  }
  return {process,agent,draw};
})();
