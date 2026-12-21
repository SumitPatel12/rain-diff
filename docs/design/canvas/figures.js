/**
 * Worked examples in the six component guides. All geometry uses a 1000 × 660
 * viewBox. A drawing inherits the guide palette and includes its own SVG title.
 * The samples below are fixed illustrations, independent of the user's review.
 */
(() => {
  const ink = 'var(--ink)';
  const paper = 'var(--paper)';
  const accent = 'var(--accent)';
  const muted = 'var(--muted)';
  const line = 'var(--line)';
  const tint = (n, color = accent) => `color-mix(in srgb, ${color} ${n}%, ${paper})`;
  const mono = 'ui-monospace,Menlo,Consolas,monospace';
  const group = (x, y, content, scale = 1) =>
    `<g transform="translate(${x} ${y}) scale(${scale})">${content}</g>`;
  const path = (d, stroke = ink, width = 2, fill = 'none', dash = '') =>
    `<path d="${d}" fill="${fill}" stroke="${stroke}" stroke-width="${width}" stroke-dasharray="${dash || 'none'}"/>`;
  const circle = (x, y, r, fill = paper, stroke = ink, width = 2) =>
    `<circle cx="${x}" cy="${y}" r="${r}" fill="${fill}" stroke="${stroke}" stroke-width="${width}"/>`;
  const rect = (x, y, w, h, fill = paper, stroke = line, radius = 6, width = 2) =>
    `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${radius}" fill="${fill}" stroke="${stroke}" stroke-width="${width}"/>`;
  const label = (x, y, value, size = 26, color = ink, anchor = 'middle', weight = 540, family = 'inherit') =>
    `<text x="${x}" y="${y}" text-anchor="${anchor}" font-size="${size}" font-weight="${weight}" font-family="${family}" fill="${color}">${value}</text>`;
  const code = (x, y, value, color = ink, anchor = 'middle', size = 24) =>
    label(x, y, value, size, color, anchor, 520, mono);
  const heading = (x, y, value, anchor = 'middle') => label(x,y,value,29,ink,anchor,650);
  const repeat = (n, draw) => Array.from({length:n}, (_,i) => draw(i)).join('');
  const arrow = (x, y, angle = 0, color = accent) =>
    `<path fill="${color}" transform="translate(${x} ${y}) rotate(${angle})" d="M0 0l-17-9 4 9-4 9z"/>`;
  const horizontal = (x1, x2, y, color = accent) =>
    path(`M${x1} ${y}H${x2 - Math.sign(x2-x1)*8}`,color,3) + arrow(x2,y,x2>x1 ? 0 : 180,color);

  // Each assembly stands on the same projected footprint, with the rear edge
  // offset behind the object. The angle keeps the face of a display readable.
  function base() {
    return path('M-133 6L0 70 133 6V23L0 88-133 23Z',ink,2,tint(24))
      + path('M0 70L133 6V23L0 88Z',ink,2,tint(46))
      + path('M-133 6L0-58 133 6 0 70Z',ink,2,tint(7))
      + repeat(4,i => path(`M${-100+6*i} ${27+3*i}v6`,accent,3))
      + path('M-96 6L0 52 96 6 0-40Z',line,1.4,'none','4 5');
  }

  function monitor(command) {
    const face = command
      ? path('M-58-88l18 15-18 15M-28-58h32',accent,6)
        + path('M-58-37h58m9 0h43M-58-22h24m10 0h60',muted,4)
      : rect(-71,-91,37,79,tint(14),line,2)
        + repeat(4,i => path(`M-63 ${-80+i*18}h20`,muted,4))
        + repeat(6,i => path(`M-21 ${-85+i*13}h${[63,82,46,74,83,56][i]}`,i===1||i===4?accent:muted,5));
    return base()
      + path('M-40 12l49 12 32-10-50-12Z',ink,2,tint(32))
      + path('M-10-20V11L10 16V-20',ink,2,tint(12))
      + `<g transform="matrix(1 .21 0 1 0 -16)">`
      + path('M-83-118l10-8H95V-4L85 4Z',ink,2,tint(37))
      + rect(-85,-119,170,124,tint(8),ink,5)
      + rect(-76,-96,152,91,paper,ink,3)
      + repeat(3,i => circle(-67+i*12,-107,3,accent,'none'))
      + face + '</g>';
  }

  function processor() {
    return base() + repeat(4,side => `<g transform="scale(${side%2 ? -1 : 1} ${side<2 ? 1 : -1})">`
      + repeat(6,i => path(`M${i*10+4} ${40-5*i}l12 6`,muted,3)) + '</g>')
      + path('M-77-22v26L0 42 77 4v-26Z',ink,2,tint(41))
      + path('M0 42v-25',ink)
      + path('M-77-22L0-60 77-22 0 16Z',ink,2,tint(18))
      + path('M-49-22L0-46 49-22 0 2Z',accent,2,tint(68))
      + repeat(3,i => path(`M${-22+i*12} ${-21+i*2}l19-9`,paper,3))
      + repeat(4,i => path(`M${-31+i*20} -70v-27`,accent,2,'none','4 5'))
      + repeat(3,i => path(`M-60 ${-101-i*10}l60-28 60 28-60 28Z`,ink,2,tint(30-i*12)))
      + path('M-33-122l34-16m-20 22 34-16m-19 23 34-16',accent,3);
  }

  function repository() {
    return base()
      + path('M-92 6v-103l52-24 31 9 9 16 65 24v89L-12 46Z',ink,2,tint(54))
      + repeat(3,i => group(i*17,-i*9, path('M-67 3v-105L22-66V35Z',ink,2,paper)
        + repeat(4,j => path(`M-55 ${-85+j*14}l61 25`,j===1?accent:line,4))))
      + path('M-92 6l24-77 106 42 48-24-21 70-77 29Z',ink,2,tint(21))
      + path('M-12 46l50-75 48-24-21 70Z',ink,2,tint(38))
      + path('M-50-33l-9 31m9-18q20 8 29-1',accent,4)
      + [[-50,-33],[-59,-2],[-21,-21]].map(([x,y]) => circle(x,y,6,paper,accent,3)).join('');
  }

  function papers() {
    return base() + repeat(3,i => group(0,-37*i,
      path('M-100-17L-18-57 100-1 20 39Z',ink,2,tint(6))
      + path('M-100-17L20 39 100-1v8L20 47-100-9Z',ink,2,tint(33))
      + path('M-78-17l60-29',accent,6)
      + repeat(4,j => path(`M${-54+j*17} ${-9+j*8}l50-24`,j===1?accent:line,5))
      + path('M-105 13l30 15',accent,5)));
  }

  function database() {
    return base() + repeat(3,i => group(0,-36*i,
      path('M-75-18v30a75 24 0 0 0 150 0v-30Z',ink,2,tint(24))
      + path('M-75-18a75 24 0 1 0 150 0a75 24 0 1 0-150 0',ink,2,tint(7))
      + repeat(3,j => circle(-51+j*12,21+j*2,3,accent,'none'))))
      + path('M-37-90a37 11 0 1 0 74 0a37 11 0 1 0-74 0',accent,2,tint(32));
  }

  function load() {
    const rows = [
      ['03','src/payments.ts','Money path','Must review'],
      ['02','src/format.ts','Logic change','Review'],
      ['01','Cargo.lock','Lockfile','Lockfile']
    ];
    return heading(164,55,'Git checkout') + heading(500,55,'Loader thread') + heading(836,55,'Reading order')
      + group(164,231,repository()) + group(500,231,processor()) + group(836,231,papers())
      + horizontal(272,375,168) + horizontal(610,713,168)
      + code(164,378,'base → target',muted) + code(500,378,'parse + rank',muted) + code(836,378,'grouped files',muted)
      + path('M24 404H976',ink)
      + ['Input','Changed file','Reason','Group'].map((title,i) =>
        label([52,171,528,790][i],444,title,23,muted,'start',620)).join('')
      + rows.map(([index,file,reason,rank],i) => group(0,494+i*59,
        path('M24-34H976',line,1.5) + code(54,4,index,muted,'start')
        + code(171,4,file,ink,'start') + label(528,4,reason,24,ink,'start')
        + circle(765,-4,7,i===0 ? accent : paper,accent)
        + label(790,4,rank,24,accent,'start',620))).join('');
  }

  function files() {
    const entries = ['accounts.ts','cart.ts','labels.ts','totals.ts'];
    const rows = entries.map((file,i) => {
      const y = 170 + i*80;
      const checked = i < 2;
      return path(`M85 ${y}h50`,muted,2)
        + group(143,y,path('M0-20h20l11 11v29H0Z',ink,2,paper)
          + path('M20-20v11h11M7 0h17M7 8h12',muted))
        + code(200,y+8,file,i === 2 ? accent : ink,'start',26)
        + rect(469,y-17,34,34,checked ? accent : paper,checked ? accent : muted,7,2)
        + (checked ? path(`M476 ${y}l7 7 13-16`,paper,4) : '');
    }).join('');
    return heading(37,46,'Files in the current filter','start')
      + path('M85 123V410',muted)
      + path('M52 88v-8h26l11 10h38v33H52Z',accent,2,tint(25))
      + path('M52 94h80l-7 29H52Z',accent,2,tint(12))
      + code(154,112,'src/',ink,'start',28)
      + rect(136,296,392,68,tint(11),accent,9)
      + rows
      + group(598,98,repository(),.54)
      + rect(706,53,138,58,tint(15),ink,9)
      + path('M706 99v6q0 12 11 12h116q11 0 11-12v-6',ink,2,tint(26))
      + code(775,90,'Space')
      + path('M775 117v53H536v160h54',accent,3)
      + arrow(596,330)
      + circle(536,170,8,accent,accent)
      + circle(536,250,7,paper,accent)
      + path('M536 250h54',accent,2,'none','5 6')
      + label(597,205,'Mark accounts.ts viewed',25,ink,'start')
      + label(597,259,'Skip cart.ts',25,muted,'start')
      + heading(608,337,'Open labels.ts','start')
      + label(608,376,'First unread file ahead',24,muted,'start')
      + path('M34 462H966',ink)
      + heading(36,515,'After a reload','start')
      + label(36,561,'Rain checks the repository, path and diff hash together.',26,ink,'start')
      + code(37,619,'accounts.ts',muted,'start',25)
      + horizontal(224,293,612)
      + label(315,620,'Different diff hash',26,ink,'start')
      + horizontal(558,636,612)
      + rect(657,594,34,34,paper,accent,7)
      + label(708,620,'Unread again',27,accent,'start',620);
  }

  function diff() {
    const plus = 'light-dark(#096750,#79d7b6)';
    const minus = 'light-dark(#ad3925,#ffa394)';
    const old = ['amount = 10','limit = 20'];
    const next = ['amount = 11','verify()','limit = 22'];
    const row = (text, number, x, y, color) =>
      rect(x,y,401,56,tint(9,color),'none',3)
      + code(x+45,y+36,number,color,'middle',23)
      + code(x+101,y+36,text,ink,'start',26);
    const pair = (from, to) =>
      path(`M431 ${from-10}C486 ${from-10} 514 ${to-10} 569 ${to-10}
        v20C514 ${to+10} 486 ${from+10} 431 ${from+10}Z`,accent,2,tint(18))
      + circle(431,from,8,paper,accent,3) + circle(569,to,8,paper,accent,3);
    return heading(42,49,'Before','start') + heading(960,49,'After','end')
      + code(500,48,'Two edits + one insertion',muted,'middle',22)
      + old.map((s,i) => row(s,31+i,30,87+i*91,minus)).join('')
      + next.map((s,i) => row(s,31+i,569,87+i*91,plus)).join('')
      + pair(115,115) + pair(206,297)
      + path('M569 206h-33',muted,2,'none','5 6')
      + circle(569,206,6,paper,muted)
      + code(519,213,'+',plus,'middle',31)
      + path('M30 359H970',ink)
      + heading(34,410,'Split reader','start')
      + label(960,410,'Each pair shares one row',25,muted,'end')
      + row(old[0],31,30,444,minus) + row(old[1],32,30,568,minus)
      + next.map((s,i) => row(s,31+i,569,444+i*62,plus)).join('')
      + rect(30,506,401,56,tint(3,ink),'none',3)
      + repeat(31,i => path(`M${34+12*i} 558l31-48`,line,2))
      + path('M430 472H569M430 596H569',accent,3)
      + path('M430 534H569',muted,2,'none','6 7')
      + circle(500,472,8,accent,accent) + circle(500,596,8,accent,accent)
      + circle(500,534,8,paper,muted);
  }

  function session() {
    return heading(166,52,'Rain window') + heading(500,52,'Live session') + heading(834,52,'Local API')
      + group(166,231,monitor(false)) + group(500,231,database()) + group(834,231,monitor(true))
      + horizontal(269,394,142) + horizontal(394,269,180) + horizontal(735,605,142)
      + horizontal(605,735,180)
      + label(166,363,'Local copy',25,muted) + label(500,363,'One lock',25,accent)
      + label(834,363,'HTTP edits',25,muted)
      + path('M500 381v25H57v109',accent,3)
      + path('M57 482H215V585H528',accent,3)
      + circle(57,482,8,paper,accent,3)
      + arrow(533,585)
      + horizontal(57,262,515,muted)
      + label(85,451,'Snapshot order',25,ink,'start',640)
      + label(443,451,'First save runs late',24,muted)
      + path('M262 515H580',muted,3,'none','6 8')
      + code(352,504,'#1',muted)
      + code(352,575,'#2',accent)
      + path('M530 585H674V485H808',accent,3)
      + arrow(820,485)
      + group(600,515,path('M-11-11l22 22M-11 11l22-22',muted,4))
      + group(911,486,papers(),.57)
      + label(550,633,'Newer snapshot wins',26,accent)
      + label(898,587,'Session file',24);
  }

  function api() {
    const events = ['thread','ask','reply','ask','viewed'];
    const queue = events.map((kind,i) => {
      const hit = kind === 'ask';
      return group(354+i*133,228,
        path('M-55-43l14-15H56l-14 15Z',muted,2,hit ? tint(32) : paper)
        + path('M42-43l14-15V20L42 35Z',muted,2,hit ? tint(52) : tint(14,ink))
        + rect(-55,-43,97,78,hit ? accent : tint(6,ink),hit ? accent : muted,2)
        + code(-7,7,String(42+i),hit ? paper : muted,'middle',30)
        + label(-5,-82,kind,23,hit ? accent : muted,'middle',hit ? 650 : 440)
        + (hit ? path('M-7 35v95',accent,3) + circle(-7,130,7,paper,accent,3) : ''));
    }).join('');
    return code(44,55,'rain watch --kinds ask --since 41',ink,'start',28)
      + group(139,239,monitor(true),.81)
      + path('M224 230H955',line,3) + arrow(292,230,0,muted)
      + queue
      + path('M746 358H138V332',accent,3) + arrow(138,325,-90)
      + code(436,403,'seq 43 + 45',accent)
      + path('M32 439H968',ink)
      + heading(39,495,'Next poll','start')
      + label(39,540,'Resume after the last event that matched the filter.',26,ink,'start')
      + code(40,604,'--since 45',accent,'start',25) + horizontal(215,304,596)
      + label(328,604,'46 skipped',25,muted,'start')
      + horizontal(477,572,596)
      + label(591,604,'Timeout returns seq 46',25,ink,'start');
  }

  function agent() {
    const lanes = ['Review thread','Attached agent','Local command'];
    const machine = group(500,151,monitor(true),.55);
    return group(168,151,monitor(false),.55) + machine + group(828,151,processor(),.55)
      + lanes.map((text,i) => heading([168,500,828][i],248,text)).join('')
      + [168,500,828].map(x => path(`M${x} 272V621`,line,2,'none','5 7')).join('')
      + rect(154,294,28,319,tint(11),accent,7)
      + rect(486,294,28,247,tint(15),accent,7)
      + rect(814,402,28,179,tint(13,ink),muted,7)
      + horizontal(182,486,313)
      + label(334,298,'Question',25,ink)
      + horizontal(182,814,414,muted)
      + label(334,392,'No claim in time',24,muted)
      + label(665,392,'Run allowed command',24,muted)
      + horizontal(486,182,517)
      + label(334,495,'Agent answers',25,accent,'middle',620)
      + path('M182 564H783',muted,3,'none','7 7')
      + path('M781 553l22 22m0-22-22 22',accent,5)
      + label(665,542,'Stop command',24,muted)
      + circle(168,616,16,accent,accent)
      + path('M159 615l6 6 11-12',paper,3)
      + label(201,625,'One reply remains on the thread',26,ink,'start',600);
  }

  const figures = {load,files,diff,session,api,agent};
  window.rainCaptions = {
    load:'The loader puts the payment change ahead of ordinary edits and lockfiles.',
    files:'Space marks the current file viewed and jumps over files the reviewer already read.',
    diff:'The new verify() line gets its own row. Both edited lines stay beside their originals.',
    session:'If snapshot 2 reaches disk first, snapshot 1 cannot overwrite it.',
    api:'Two questions match the watch. The next poll sees only a viewed event and times out.',
    agent:'An agent answers while a local command is running. Rain stops the command and keeps one reply.'
  };

  /**
   * Return a self-contained drawing for the named guide. Multiple copies can
   * appear in the same document without sharing SVG IDs.
   * @param {'load'|'files'|'diff'|'session'|'api'|'agent'} key Guide identifier.
   * @returns {string} SVG markup, or an empty string when the guide is unknown.
   */
  window.rainFigure = function rainFigure(key) {
    if (!Object.hasOwn(figures,key)) return '';
    return `<svg viewBox="0 0 1000 660" xmlns="http://www.w3.org/2000/svg" role="img"
      stroke-linecap="round" stroke-linejoin="round">
      <title>${window.rainCaptions[key]}</title>${figures[key]()}</svg>`;
  };
})();
