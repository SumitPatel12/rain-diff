/**
 * Trace one rewritten thread. Each rectangle uses 1440 × 900 window points.
 * The scene stays still so the saved excerpt and the result can be compared.
 */
(() => {
  const steps = [
    {
      title: 'Save the excerpt', hint: 'Rain keeps the quoted lines and their neighbors with the thread.',
      area: [344, 236, 562, 58], event: 'Original comment',
      detail: 'The snapshot records what the author saw. A later edit can change both the text and its line number.',
      file: 'rain-comments/src/ops.rs#L512-L547'
    },
    {
      title: 'Reload the file', hint: 'A worker reads the new diff while the old review stays visible.',
      area: [12, 144, 276, 30], event: 'Updated file list',
      detail: 'Rain pairs the new files with their review order, then checks where each saved comment belongs.',
      file: 'rain-app/src/load.rs#L406-L462'
    },
    {
      title: 'Look for a match', hint: 'Rain checks the old location, a Git line map and matching text.',
      area: [301, 328, 727, 26], event: 'No matching excerpt',
      detail: 'Matching text can move a thread. Here the text has changed and fewer than half of the saved neighbors match.',
      file: 'rain-comments/src/ops.rs#L780-L858'
    },
    {
      title: 'Keep the discussion', hint: 'The orphaned thread still has its original code and messages.',
      area: [1058, 574, 369, 215], event: 'Orphaned · content rewritten',
      detail: 'The original commit and excerpt stay with the conversation. Rain avoids guessing which new line to use.',
      file: 'rain-comments/src/ops.rs#L862-L883'
    },
    {
      title: 'Attach it again', hint: 'The reviewer can choose a new line and use Attach here.',
      area: [340, 290, 96, 31], event: 'Reviewer action',
      detail: 'Select the intended location in the reader. Reattaching the existing thread keeps the replies together.',
      file: 'rain-app/src/app/conversation.rs#L334-L366'
    }
  ];
  const get = id => document.getElementById(id);
  const play = get('play');
  const reduce = matchMedia('(prefers-reduced-motion: reduce)');
  window.mountRain(document.querySelector('.window'));
  let current = 0;
  let timer;
  let movement;

  const buttons = steps.map(({ title, hint }, index) => {
    const button = document.createElement('button');
    button.className = 'step';
    button.innerHTML = `<i>${index + 1}</i><b>${title}</b><span>${hint}</span>`;
    button.onclick = () => { show(index); pause(); };
    get('sequence').append(button);
    return button;
  });

  // Convert the selected native rectangle into a callout on the poster.
  function show(index) {
    current = index;
    const step = steps[index];
    buttons.forEach((button, i) => {
      if (i === index) button.setAttribute('aria-current', 'step');
      else button.removeAttribute('aria-current');
    });
    get('counter').textContent = `Step 0${index + 1} / 05`;
    get('event').textContent = step.event;
    get('explanation').textContent = step.detail;
    get('source').textContent = step.file.split('/').pop().split('#')[0] + ' ↗';
    get('source').href = 'https://github.com/SumitPatel12/rain-diff/blob/acd038ac38f3358327b396fb7bc9bd4bb9cdca9e/crates/' + step.file;
    const [x, y, width, height] = step.area.map(n => n * .91);
    for (const box of [get('opening'), get('focus')]) {
      const rect = { x: 60 + x, y: 230 + y, width, height };
      for (const [name, value] of Object.entries(rect)) box.setAttribute(name, value);
    }
    const path = `M${60 + x + width} ${230 + y + height / 2} H1414 V${368.5 + 151 * index} H1460`;
    get('line').setAttribute('d', path);
    get('halo').setAttribute('d', path);
    const packet = get('packet');
    packet.style.offsetPath = 'path("' + path + '")';
    movement?.cancel();
    if (!reduce.matches) {
      movement = packet.animate([{offsetDistance:'0%'}, {offsetDistance:'100%'}], {duration:1050});
    }
  }

  function pause() {
    clearInterval(timer);
    timer = null;
    play.textContent = current === steps.length - 1 ? '↻ Replay' : '▶ Play steps';
  }
  play.onclick = () => {
    if (timer) return pause();
    show(current === steps.length - 1 ? 0 : current);
    play.textContent = 'Ⅱ Pause';
    timer = setInterval(() => {
      show(current + 1);
      if (current === steps.length - 1) pause();
    }, 4400);
  };
  show(0);
})();
