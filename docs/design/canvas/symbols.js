/**
 * Render an illustration in a 100 × 100 SVG coordinate space. Set color on
 * the containing SVG or group to identify its subsystem. All paths and
 * pigments are local, so several copies can share a drawing without IDs.
 *
 * @param {string} key Name of a Rain component or operation.
 * @returns {string} SVG group markup, or an empty string for an unknown key.
 */
window.rainSymbol = (() => {
  const ink = '#213747';
  const white = '#fffef8';
  const mist = '#ebf2f2';
  const steel = '#b4cbd3';
  const shade = '#7192a5';
  const tint = 'currentColor';
  const amber = '#ffc461';
  const mint = '#67dfbb';
  const coral = '#fa8069';

  const path = (d, fill = 'none') => `<path d="${d}" fill="${fill}"/>`;
  const line = (d, stroke = ink, width = 2) =>
    `<path d="${d}" fill="none" stroke="${stroke}" stroke-width="${width}"/>`;
  const oval = (x, y, rx, ry, fill) =>
    `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="${fill}"/>`;
  const dot = (x, y, r, fill) => oval(x, y, r, r, fill);
  const group = (transform, children) => `<g transform="${transform}">${children}</g>`;
  const translate = (x, y, children) => group(`translate(${x} ${y})`, children);
  const face = (x, y, children) => group(`matrix(1 .35 0 1 ${x} ${y})`, children);

  // Front faces follow a 0.35 slope. The top recedes one half unit per unit.
  function slab(x, y, w, h, depth, top, front, side, markings = '') {
    const rise = w * .35;
    const dy = depth / 2;
    return translate(x, y,
      path(`M0 0l${depth} ${-dy} ${w} ${rise} ${-depth} ${dy}Z`, top) +
      path(`M${w} ${rise}l${depth} ${-dy}v${h}l${-depth} ${dy}Z`, side) +
      face(0, 0, path(`M0 0h${w}v${h}H0Z`, front) + markings)
    );
  }

  function folder(x, y, color) {
    return translate(x, y,
      path('M0 0l7-4 13 4 3 5 16 5v20l-7 4L0 23Z', steel) +
      path('M0 0l13 4 4 6 15 5v19L0 23Z', color) +
      path('M0 8l32 11 7-4-7 19L0 23Z', color) +
      line('M6 14l18 6', white, 2.5)
    );
  }

  function cylinder(y, front) {
    return translate(0, y,
      path('M15 0c0 19 70 19 70 0v16c0 19-70 19-70 0Z', front) +
      path('M69 12l10-4v16l-10 4Z', shade) +
      line('M24 12v11', white, 3) +
      oval(50, 0, 35, 14, mist) +
      dot(57, 22, 2.4, mint)
    );
  }

  function server(y, top) {
    return slab(7, y, 56, 15, 30, top, mist, shade,
      path('M5 5h25v5H5Z', ink) + dot(39, 7.5, 3, amber) + dot(48, 7.5, 3, mint)
    ) + translate(0, y, line('M69 19l18-9', steel, 2.5));
  }

  const terminal = slab(11, 12, 68, 54, 11, mist, ink, shade,
    path('M0 0h68v10H0Z', tint) +
    dot(6, 5, 1.6, white) + dot(13, 5, 1.6, white) +
    line('M11 21l12 9-12 9', mint, 5) + line('M30 41h17', white, 4) +
    line('M4 50h60', shade, 2)
  );

  const symbols = {
    git:
      slab(11, 24, 51, 53, 28, mist, tint, shade,
        line('M15 10v31M15 33c0-14 21-4 21-19', white, 4) +
        dot(15, 11, 5, coral) + dot(36, 11, 5, amber) + dot(15, 41, 5, white)
      ) +
      line('M20 24l20-10M32 28l20-10M44 32l20-10M56 36l20-10', steel, 2.6) +
      line('M69 49l14-7M69 57l14-7M69 65l14-7', ink, 2.7),

    loader:
      slab(6, 57, 51, 18, 37, steel, mist, shade,
        path('M4 4h33v8H4Z', ink) + dot(44, 8, 2.5, mint)
      ) +
      path('M19 56l25-12 34 12-25 12Z', ink) +
      path('M39 11l10-5 18 6v24l12 4-11 6-22-7Z', white) +
      path('M68 46l11-6-22 21-10 5Z', shade) +
      face(39, 11, path('M0 0h18v24h12L8 52l-21-28H0Z', tint) +
        line('M4 6v22H-4', white, 2.8)),

    tree:
      line('M23 27v43l28 10M23 52l32-15', tint, 6) +
      line('M23 27v43l28 10M23 52l32-15', ink, 2) +
      dot(23, 52, 4.5, white) +
      folder(6, 8, amber) + folder(53, 20, tint) + folder(45, 59, mint),

    filter:
      path('M14 30l27 35v25l18-8V65l27-35Z', tint) +
      path('M14 30l27 35v25l8-4V64L27 35Z', steel) +
      line('M42 64q10 5 17 0') +
      oval(50, 30, 36, 16, white) + oval(50, 30, 28, 10, ink) +
      dot(36, 29, 4.5, coral) + dot(52, 35, 5, amber) + dot(62, 21, 5.5, mint) +
      dot(41, 10, 5, tint),

    diff:
      slab(35, 10, 51, 48, 6, white, '#e6f7ef', steel,
        path('M0 0h51v21H0Z', mint) +
        line('M28 10h12M34 4v12', ink, 3.5) + line('M27 29h15M27 37h10', shade, 3)
      ) +
      slab(8, 29, 51, 48, 6, white, '#fff0e8', steel,
        path('M0 0h51v21H0Z', coral) +
        line('M8 10h13', ink, 3.5) + line('M8 30h33M8 38h22', tint, 3)
      ),

    syntax:
      slab(12, 12, 63, 59, 13, mist, ink, shade,
        line('M8 9h14M42 48h13', tint, 5) +
        line('M19 20l-10 9 10 9M44 20l10 9-10 9', mint, 5) +
        line('M36 15l-9 28', amber, 4)
      ) +
      line('M79 43l5-2M79 50l5-2M79 57l5-2', ink, 2),

    session:
      cylinder(62, steel) + cylinder(42, tint) + cylinder(22, steel) +
      oval(50, 22, 23, 8, tint) + oval(50, 22, 9, 3.5, white),

    disk:
      slab(5, 51, 51, 19, 39, steel, tint, shade,
        path('M6 6h25v6H6Z', ink) + dot(42, 9, 3, mint)
      ) +
      oval(50, 47, 30, 16, ink) + oval(50, 42, 30, 16, white) +
      oval(50, 42, 22, 11, steel) + oval(50, 42, 8, 5, ink) +
      path('M68 20l10-4 9 7-2 13-26 12-2-5 13-12Z', amber) +
      dot(77, 25, 4, white) + line('M64 73l20-10', ink, 3),

    thread:
      face(34, 10, path('M0 0h57v35H44v12L30 35H0Z', tint) +
        line('M9 10h38M9 22h23', white, 4)) +
      face(9, 28, path('M0 0h60v39H26L12 49V39H0Z', white) +
        dot(15, 20, 3.5, shade) + dot(30, 20, 3.5, mint) + dot(45, 20, 3.5, coral)),

    api:
      server(58, steel) + server(40, steel) + server(22, tint) +
      path('M28 22l11-6 31 11-11 6Z', mist) +
      line('M35 22l23 8', shade, 2),

    cli:
      slab(22, 76, 39, 5, 19, steel, mist, shade) +
      slab(42, 62, 14, 15, 8, white, steel, shade) +
      terminal,

    agent:
      slab(21, 59, 40, 21, 20, mist, tint, shade,
        path('M9 8h22v6H9Z', ink) + line('M12 11h7', mint, 2)
      ) +
      slab(8, 53, 11, 21, 9, white, steel, shade) +
      slab(68, 61, 12, 21, 10, white, steel, shade) +
      slab(13, 23, 54, 34, 20, white, mist, steel,
        path('M6 6h42v20H6Z', ink) + line('M19 13v6M35 13v6', mint, 5)
      ) +
      line('M73 46l9-4M73 53l9-4') +
      line('M48 25V10', ink, 3) + dot(48, 9, 5, amber),

    command:
      slab(7, 40, 54, 26, 32, mist, steel, shade,
        line('M7 12h26', ink, 4) + dot(44, 12, 3.5, mint)
      ) +
      path('M10 37l29-16 52 18-30 17Z', tint) +
      path('M37 14l34-6-17 20 13 1-26 26 6-21-14-1Z', amber) +
      line('M43 18l16-4', white, 2),

    queue:
      [0, 1, 2].map(i => slab(42-i*17, 9+i*17, 47, 34, 6, white, [steel, amber, tint][i], shade,
        line('M3 31l20-18 20 18', ink) + path('M0 0l23 20 24-20Z', mist)
      )).join(''),

    watch:
      group('matrix(1 .24 0 1 43 48)', oval(14, -1, 34, 34, shade) +
        path('M-12-31l17-4a34 34 0 0 1 20 65L8 34Z', steel) +
        dot(0, 0, 34, tint) + dot(0, 0, 27, white) +
        line('M0-22v3M0 22v-3M-22 0h3M22 0h-3', shade, 3) +
        line('M0-14V0l13 8', ink, 4) + dot(0, 0, 3.5, coral)),

    window:
      slab(6, 14, 78, 55, 9, white, mist, shade,
        path('M0 0h78v10H0Z', tint) +
        dot(6, 5, 1.6, coral) + dot(13, 5, 1.6, amber) + dot(20, 5, 1.6, mint) +
        path('M0 10h21v45H0ZM56 10h22v45H56Z', steel) +
        line('M5 18h11M5 26h8M5 34h10M61 24h12M61 32h9', ink) +
        path('M26 18h25v9H26Z', coral) + path('M26 31h25v9H26Z', mint) +
        line('M26 47h17', shade, 3)
      ),

    check:
      slab(17, 15, 56, 60, 7, white, tint, shade,
        path('M6 6h44v48H6Z', white) +
        path('M16-5h23V9H16Z', steel) +
        line('M15 31l10 9 17-23', ink, 9) + line('M15 31l10 9 17-23', mint, 5)
      ),

    notes:
      slab(12, 28, 56, 47, 12, white, steel, shade) +
      face(19, 11, path('M0 0h61v43L47 57H0Z', '#fff1b6') +
        path('M47 57V43h14Z', amber) +
        line('M9 20h38M9 29h35M9 38h23', tint, 3) +
        line('M29 12l8-12', ink, 3) + dot(37, 0, 6.5, coral))
  };

  return key => {
    if (!Object.hasOwn(symbols, key)) return '';
    return `<g stroke="${ink}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">${symbols[key]}</g>`;
  };
})();
