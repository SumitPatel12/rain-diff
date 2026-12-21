/**
 * Small, deterministic examples of Rain's storage and wire formats.
 * Each mode changes one input or advances one edit. All data is illustrative.
 * The atlas supplies a 1000 × 520 SVG viewport and an accessible caption.
 */
window.rainModels = (() => {
  const ink = 'var(--ink)';
  const muted = 'var(--muted)';
  const line = 'var(--line)';
  const accent = 'var(--accent)';
  const tint = 'color-mix(in srgb,var(--accent) 11%,var(--paper))';
  const warm = 'light-dark(#ab4315,#ffaf77)';
  const code = (x,y,label,color=ink,size=24,align='start') =>
    `<text x="${x}" y="${y}" font-size="${size}" fill="${color}" text-anchor="${align}">${label}</text>`;
  const title = (x,y,label,color=ink) =>
    `<text class="diagram-title" x="${x}" y="${y}" fill="${color}">${label}</text>`;
  const box = (x,y,w,h,fill=tint,border='none') =>
    `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="8" fill="${fill}" stroke="${border}" stroke-width="2"/>`;
  const path = (d,color=line,width=2) =>
    `<path d="${d}" fill="none" stroke="${color}" stroke-width="${width}" stroke-linejoin="round" stroke-linecap="round"/>`;
  const dot = (x,y,r=8,color=accent) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${color}"/>`;
  const symbol = (key,x,y,s=1) =>
    `<g transform="translate(${x} ${y}) scale(${s})">${window.rainSymbol(key)}</g>`;

  // Empty section heading, two text bodies separated by one newline.
  function load(i) {
    const rows = [['Removed',7,0,'0..3'],['Added',0,7,'4..9']];
    const bytes = ['o','l','d','↵','c','a','f','é'];
    const start = i ? 4 : 0;
    return symbol('diff',30,52,1.25) + title(32,217,'hunks[0]') + code(32,258,'lines: 0..2',accent)
      + path('M201 194H246V131H273M246 194V222H273',accent,3)
      + title(296,54,'lines') + code(630,54,'old',muted) + code(724,54,'new',muted) + code(820,54,'bytes',muted)
      + rows.map(([kind,oldNum,newNum,range],j) => {
        const y = 130+j*91;
        return box(281,y-44,684,79,i===j?tint:'none',i===j?accent:line)
          + code(307,y+5,'['+j+'] '+kind,i===j?accent:ink)
          + code(644,y+5,oldNum) + code(738,y+5,newNum) + code(820,y+5,range);
      }).join('')
      + path(`M962 ${130+i*91}H981V330H${139+start*89}v23`,accent,3)
      + title(32,320,'text') + code(190,317,'UTF-8 byte offsets',muted)
      + bytes.map((b,j) => {
        const x=96+j*89, focus = i ? j>=4 : j<3;
        return box(x,360,j===7?173:84,72,focus?tint:'none',focus?accent:line)
          + code(x+42+(j===7?44:0),407,b,focus?accent:muted,32,'middle')
          + code(x,465,j,muted,20);
      }).join('') + code(891,465,'9',muted,20,'end');
  }

  function files(i) {
    const rows = ['api.rs','api_test.rs','config.rs','lib.rs'];
    const visible = [true,true,!i,!i];
    const n = visible.filter(Boolean).length;
    return symbol('tree',28,6,.9) + title(132,63,'src/') + code(455,60,'viewed',muted)
      + code(649,60,'matches',muted) + code(849,60,'index',muted)
      + path('M76 99V316M76 114h44M76 182h44M76 250h44M76 318h44',line,3)
      + rows.map((name,j)=>{
        const y=123+j*68;
        return box(130,y-38,827,56,visible[j]?tint:'none',visible[j]?'none':line)
          + code(149,y,name,visible[j]?ink:muted) + code(468,y,j<2?'true':'false',j<2?accent:muted)
          + code(675,y,visible[j]?'true':'false',visible[j]?accent:muted)
          + code(863,y,'['+j+']',muted);
      }).join('') + path('M32 375H968')
      + title(35,429,'Folder') + code(35,477,'2 / '+n,accent,32)
      + title(535,429,'Whole review') + code(535,477,'2 / 4',ink,32)
      + [0,1].map(j => box(174+492*j,451,275,26,'var(--line)') +
          box(174+492*j,451,j?137.5:550/n,26,accent)).join('');
  }

  function diff(i) {
    const left = ['subtotal','tax','total'];
    const right = ['subtotal','discount','tax','total'];
    return title(42,58,'Removed') + code(268,58,'0..3',muted)
      + title(616,58,'Added') + code(825,58,'3..7',muted)
      + left.map((label,j) => {
        const y=124+j*92, k=!i && j>0 ? j+1 : j;
        const end=124+k*92;
        const color=right[k]===label?accent:warm;
        return box(39,y-36,300,65) + code(60,y+6,'['+j+'] '+label)
          + path(`M350 ${y}C482 ${y} 517 ${end} 649 ${end}`,color,4)
          + dot(350,y,7,color)+dot(649,end,7,color);
      }).join('')
      + right.map((label,j) => {
        const y=124+j*92, paired=i ? j!==3 : j!==1;
        return box(660,y-36,300,65,paired?tint:'none',paired?'none':warm)
          + code(681,y+6,'['+(j+3)+'] '+label,paired?ink:warm);
      }).join('')
      + path('M38 457H960') + code(42,498,'d0 = 0    a0 = 3    e = 7',muted)
      + code(956,498,'by_text = '+String(!i),accent,24,'end');
  }

  function session(i) {
    const states = [['Initial read',8,3],['File hash',9,3],['Hunk marks',10,3],['New reply',11,4]];
    return title(44,58,'One shared session') + code(952,56,'baseVersion = 3',muted,24,'end')
      + [0,1].map(j => {
        const y=180+j*126;
        return code(42,y+7,j?'comments_version':'version',j?muted:accent,24)
          + path(`M330 ${y}H930`,line,3)
          + path(`M330 ${y}H${330+i*200}`,j?muted:accent,5)
          + states.map(([name,v,c],k)=>{
            const x=330+k*200;
            const color=k>i?line:j?muted:accent;
            return (!j?code(x,111,name,k>i?muted:ink,20,'middle'):'')
              + dot(x,y,37,color)+code(x,y+10,k>i?'·':j?c:v,'var(--paper)',30,'middle');
          }).join('');
      }).join('')
      + path('M44 387H958') + symbol('thread',45,400,.95)
      + title(170,439,i===3?'The comment base is stale':'The comment base still matches',i===3?warm:accent)
      + code(170,479,i===3?'3 ≠ 4   →   merge by thread ID':'3 = 3   →   no version conflict',muted);
  }

  function api(i) {
    const bodies = [
      ['"type": "thread",','"filePath": "src/a.rs",','"position": {','  "side": "new",','  "line": 7','},','"body": "Guard zero"'],
      ['"type": "reply",','"threadId": "t1",','"author": "agent",','"body": "Done"'],
      ['"type": "reply",','"threadId": "t1",','"author": "agent",','"body": "   "']
    ];
    const replies = [
      ['"success": true,','"count": 1,','"changed": true,','"warnings": [],','"importId": "…"'],
      ['"success": true,','"count": 1,','"changed": false,','"warnings": [','  "No thread with id t1." ','],','"importId": "…"'],
      ['"error":','"Invalid comment import data"']
    ];
    const json = (x,lines) => code(x,160,'{',muted)
      + lines.map((s,k)=>code(x+20,195+35*k,s,s.includes('changed')||s.includes('threadId')||s.includes('position')?accent:ink,22)).join('')
      + code(x,195+35*lines.length,'}',muted);
    return symbol('cli',24,12,.8) + title(119,64,'POST /api/comment-imports')
      + path('M37 111H963M494 136V474')
      + symbol('api',548,12,.8) + title(646,64,i===2?'400 Bad Request':'200 OK',i?warm:accent)
      + json(40,bodies[i])+json(531,replies[i]);
  }

  // The tail is the same for each scenario. Before event 504 there are
  // 499 other slots in the ring. Here 5 is the oldest retained sequence.
  function events(i) {
    const since=[500,503,2][i];
    const result=i===1?504:503;
    return title(36,60,'GET /api/events') + code(948,60,'?kinds=ask&amp;since='+since+'&amp;timeout=0',accent,23,'end')
      + path('M35 94H965') + code(38,148,'Event ring',muted) + code(963,148,'head = 504',muted,24,'end')
      + ['…','reply','ask','ask','viewed'].map((kind,j) => {
        const x=35+j*189;
        const matched=kind==='ask' && since<500+j;
        return box(x,183,171,129,matched?tint:'none',matched?accent:line)
          + code(x+85,229,j?500+j:'5…500',muted,21,'middle')
          + code(x+85,278,kind,matched?accent:ink,26,'middle');
      }).join('') + path('M35 360H965') + symbol('cli',31,382,1.05)
      + code(162,422,'seq = '+result,accent) + code(417,422,'changed = '+(i!==1))
      + code(746,422,'gap = '+(i===2),i===2?warm:ink)
      + code(162,473,i===1?'events = []':'events = [#502, #503]',muted);
  }

  function agent(i) {
    const paths = [
      ['Queued','Answering','Answered'],
      ['Queued','Answering','Answering','Answered'],
      ['Queued','Answering','Timeout']
    ][i];
    const owner = i===1?'attached':'launcher';
    return symbol('command',37,20,.88) + title(145,75,'Local command')
      + symbol('agent',36,280,.9) + title(145,337,'Attached agent')
      + path('M63 168H924',line,4)
      + path(i===1?'M63 168H399L587 326H924':'M63 168H924',accent,5)
      + (i===1?path('M399 168H698m-10-12 23 24m0-24-23 24',warm,4)+code(739,175,'cancelled',warm):'')
      + paths.map((label,j)=>{
        const x=[63,399,587,924][j===2 && i!==1?3:j];
        const y=i===1&&j>1?326:168;
        return dot(x,y,13)+code(x,j===1 ? y-28 : y+48,label,ink,23,x<100?'start':x>900?'end':'middle');
      }).join('')
      + (i===1?code(653,288,'claim',accent):code(948,337,'No claim',muted,23,'end'))
      + path('M39 413H961') + code(39,472,'by = '+owner,accent)
      + code(954,472,i===2?'message_id = None':'message_id = Some("m2")',ink,24,'end');
  }

  const example = (draw,labels,captions,initial=0) => ({draw,labels,captions,initial});
  return {
    load: example(load,['Removed line','Added line'],[
      'Line 0 borrows bytes 0..3. The newline at byte 3 belongs to neither line.',
      'The é occupies bytes 7 and 8. The added line uses five bytes but only four columns.'
    ],1),
    files: example(files,['All files','Filter “api”'],[
      'All four files contribute to the folder count. The two API files are already viewed.',
      'Two rows match. Both are viewed, so the folder is complete even though two other files remain.'
    ],1),
    diff: example(diff,['Pair by text','Compare by position'],[
      'Index 4 has no partner. The tax and total edits stay aligned across the insertion.',
      'In positional order, tax lines up with discount and the last addition has no partner.'
    ]),
    session: example(session,['Before','Save hash','Save hunks','Add reply'],[
      'A comment client reads version 3 of the threads. The whole session is already at version 8.',
      'The first viewed mark changes the file record. The thread list has not changed.',
      'Saving new hunk marks advances the session a second time during the same click.',
      'A reply advances both counters. A comment client still holding base 3 must account for the new reply.'
    ],2),
    api: example(api,['New thread','Unknown ID','Blank reply'],[
      'A new thread changes the session. Response IDs are abbreviated in these examples.',
      'The server counted one input and applied zero edits. A CLI reply with this warning exits with code 3.',
      'A blank body fails validation before any entry is applied.'
    ],1),
    events: example(events,['Matching events','No match','Expired cursor'],[
      'The last matching event is 503. The later viewed event remains beyond this response’s cursor.',
      'Only event 504 follows the cursor. It fails the filter, so an empty poll advances to the head.',
      'Events 3 and 4 have been evicted. Even with two recent matches the response reports a gap.'
    ]),
    agent: example(agent,['Command answers','Agent claims','Timeout'],[
      'With no claim, a successful command can attach its output as message m2.',
      'A claim changes the owner. The command stops and only the attached agent’s reply reaches the thread.',
      'When the command times out, no reply is posted. The error field records how long Rain waited.'
    ],1)
  };
})();
