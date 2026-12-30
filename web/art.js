// All pictures are drawn by code: nothing to download, sharp at any size.
const COLORS = ['#e2483d', '#2f7de1', '#f2b01e', '#1f9d6b', '#9a55d6', '#f07f2e', '#17a5b8', '#d8508f',
  // Up to 32 people on one map.
  '#8fbf26', '#8a4b2a', '#1d3f8f', '#ff9c8a', '#5d6b1e', '#b79cf0', '#7d1538', '#8fd3f0',
  '#ff5fc4', '#0f5c57', '#e8d44d', '#5b2a86', '#c96a3a', '#6fe0b0', '#8c94a8', '#b01212',
  '#3aa0ff', '#c8e06a', '#a06a8c', '#34610f', '#ffc48a', '#4b5fd6', '#c79a1e', '#d9a5c9'];
const CORP_COLOR = '#2b2d38';
const PRESS_COLOR = '#8a8577';
const color = i => i === 255 ? CORP_COLOR : COLORS[i % COLORS.length];
// Words on that color: dark on the light ones.
const ink = i => { const [r, g, b] = [1, 3, 5].map(k => parseInt(color(i).slice(k, k + 2), 16)); return r * .3 + g * .59 + b * .11 > 155 ? '#22262e' : '#fff'; };

function shade(hex, k) { // k < 0 darker, k > 0 lighter
  const c = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));
  return '#' + c.map(v => Math.round(k < 0 ? v * (1 + k) : v + (255 - v) * k).toString(16).padStart(2, '0')).join('');
}

// ---- Portraits: one number gives one face ----
function portrait(look, i, press) {
  const pick = (list, shift) => list[(look >>> shift) % list.length];
  const skin = pick(['#f6d3b8', '#e8b48f', '#c98d63', '#9c6240', '#6f432b', '#fbe2cd'], 0);
  const hair = pick(['#2a211e', '#5b3a22', '#a8632a', '#d9b25f', '#8d8f98', '#e8e6e1', '#7a2d23'], 3);
  const cut = (look >>> 7) % 7, glasses = (look >>> 11) % 3 === 0, beard = (look >>> 13) % 5 === 0;
  const c = press ? PRESS_COLOR : color(i), dark = shade(skin, -.16);
  const back = [
    '', `<path d="M23 44q-6 34 4 40h46q10-6 4-40z" fill="${hair}"/>`, `<circle cx="50" cy="37" r="29" fill="${hair}"/>`,
    '', `<circle cx="50" cy="14" r="10" fill="${hair}"/>`, `<path d="M20 48q0-34 30-34t30 34q6 40-6 38H26q-12 2-6-38z" fill="${shade(c, -.35)}"/>`, '',
  ][cut];
  const top = [
    `<path d="M29 42q-3-24 21-24t21 24q-6-12-15-13-14 1-27 13z" fill="${hair}"/>`,
    `<path d="M28 48q-2-31 22-31t22 31q-5-16-22-18-14 3-22 18z" fill="${hair}"/>`,
    `<path d="M30 40q4-16 20-16t20 16q-20-9-40 0z" fill="${hair}"/>`,
    `<path d="M28 44q-2-29 25-27 21 2 19 25-4-9-10-12-16 5-29 2-4 4-5 12z" fill="${hair}"/>`,
    `<path d="M29 44q-2-25 21-25t21 25q-6-13-21-14-14 1-21 14z" fill="${hair}"/>`,
    `<path d="M28 50q-3-32 22-32t22 32q-5-18-22-19-16 1-22 19z" fill="${shade(c, -.2)}"/>`,
    '',
  ][cut];
  return `<svg class="face" viewBox="0 0 100 100" aria-hidden="true"><rect width="100" height="100" rx="22" fill="${shade(c, .62)}"/>${back}
    <path d="M14 100q2-24 36-24t36 24z" fill="${c}"/><path d="M41 74l9 14 9-14-3-9H44z" fill="${dark}"/><path d="M36 77l14 14 14-14 5 3-13 20H44L31 80z" fill="#fff"/>
    <ellipse cx="50" cy="47" rx="21" ry="25" fill="${skin}"/><path d="M50 22q21 0 21 25t-21 25q12-8 12-26T50 22z" fill="${dark}" opacity=".45"/>${top}
    <circle cx="42" cy="48" r="2.6" fill="#2a211e"/><circle cx="58" cy="48" r="2.6" fill="#2a211e"/>
    ${beard ? `<path d="M31 53q2 22 19 22t19-22q-6 8-19 8t-19-8z" fill="${hair}"/>` : ''}
    <path d="M43 60q7 6 14 0" stroke="${beard ? '#fff' : '#8c3b34'}" stroke-width="2.6" fill="none" stroke-linecap="round"/>
    ${glasses ? '<g fill="none" stroke="#2a211e" stroke-width="2"><circle cx="41" cy="48" r="7"/><circle cx="59" cy="48" r="7"/><path d="M48 48h4"/></g>' : ''}</svg>`;
}

// ---- Icons ----
const ICONS = {
  relief: '<path d="M4 11h16v10H4zM3 7h18v4H3zM12 7v14M12 7C8 7 6.5 3 9 3s3 4 3 4 .5-4 3-4 1 4-3 4"/>',
  kickback: '<path d="M3 6h18v13H3zM3 7l9 7 9-7"/>',
  people: '<circle cx="12" cy="6" r="3.2"/><path d="M4 13h16l-2.4 8H6.4zM12 13v4"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2 2M16.7 16.7l2 2M18.7 5.3l-2 2M7.3 16.7l-2 2"/>',
  votes: '<path d="M4 11h16v9H4zM8 11l3-8 6 2-2 6"/><path d="M8 15h8"/>',
  money: '<circle cx="12" cy="12" r="8.5"/><path d="M15 9q-3-3-5 0t1 3 4 3-6 1M12 6v12"/>',
  secrets: '<path d="M2 12q10-13 20 0-10 13-20 0zM4 20L20 4"/>',
  cred: '<path d="M12 3l2.7 5.8 6.3.8-4.6 4.3 1.2 6.3L12 17l-5.6 3.200 1.200-6.300L3 9.600l6.300-.8z"/>',
  city: '<path d="M3 21V10h6v11M9 21V4h7v17M16 21v-9h5v9M2 21h20M12 8h1M12 12h1M12 16h1"/>',
  campaign: '<path d="M4 10v5h4l9 4V6l-9 4zM20 10v5"/>',
  favor: '<path d="M6 21V4h13M6 9l5-5M16 4v5M13 9h6v5h-6zM3 21h7"/>',
  build: '<path d="M4 21V9l8-5 8 5v12zM9 21v-6h6v6"/>',
  block: '<circle cx="12" cy="12" r="8.500"/><path d="M6 6l12 12"/>',
  probe: '<circle cx="10.500" cy="10.500" r="6.500"/><path d="M15.500 15.500L21 21"/>',
  break: '<path d="M9 7H7a5 5 0 000 10h2M15 7h2a5 5 0 010 10h-2M10 3l1 3M14 21l-1-3M5 21l2-2M19 3l-2 2"/>',
  pact: '<path d="M2 8l5-2 5 3 5-3 5 2v7l-3 1-6 4-7-4-4-1zM12 9l-3 4 3 1 3-2 4 4"/>',
  promise: '<path d="M2 8l5-2 5 3 5-3 5 2v7l-3 1-6 4-7-4-4-1zM12 9l-3 4 3 1 3-2 4 4"/>',
  trust: '<path d="M2 8l5-2 5 3 5-3 5 2v7l-3 1-6 4-7-4-4-1zM12 9l-3 4 3 1 3-2 4 4"/>',
  fund: '<circle cx="12" cy="12" r="8.500"/><path d="M12 8v8M8 12h8"/>',
  deal: '<path d="M3 8h18v12H3zM9 8V5h6v3M3 13h18"/>',
  clean: '<path d="M12 3l8 3v6q0 6-8 9-8-3-8-9V6zM8.500 12l2.5 2.5 4.500-5"/>',
  serve: '<path d="M12 11S7 8 7 5a2.600 2.600 0 015-1 2.600 2.600 0 015 1c0 3-5 6-5 6zM2 15l5-1 5 2h4l-1 2h-4M2 21l5-1 5 1 9-5-2-2-4 2"/>',
  poll: '<path d="M4 20V10h4v10M10 20V4h4v16M16 20v-7h4v7"/>',
  divert: '<path d="M4 18V9a5 5 0 0110 0v6a3 3 0 006 0V6M17 9l3-3 3 3"/>',
  smear: '<path d="M3 4h18v12H11l-5 4v-4H3zM8 8l8 5M16 8l-8 5"/>',
  lean: '<path d="M12 4v16M7 20h10M5 7h14M5 7l-3 6h6zM19 7l-3 6h6z"/>',
  frame: '<path d="M5 3h10l4 4v14H5zM9 11h6M9 15h6M15 3v4h4"/>',
  judge: '<path d="M13 4l6 6M10 7l6 6M11.500 5.500l5 5-3 3-5-5zM10.500 11.500L4 18M13 20h7"/>',
  raid: '<path d="M4 20v-3h16v3zM6 17v-5a6 6 0 0112 0v5M12 3v1M4 6l1 1M20 6l-1 1"/>',
  fan: '<path d="M12 21c-5 0-7-3-7-7 0-4 4-5 4-10 4 2 5 5 5 7 1-1 1.5-2 1.500-3 2 2 3.500 4 3.500 6 0 4-2 7-7 7z"/>',
  exploit: '<path d="M3 7l6 6 4-4 8 8M21 11v6h-6"/>',
  rally: '<path d="M4 21V4M4 5c5-3 8 3 16 0v9c-8 3-11-3-16 0"/>',
  more: '<path d="M5 12h.1M12 12h.1M19 12h.1"/>',
  export: '<path d="M3 12h15M13 6l6 6-6 6M3 5v14"/>',
  twist: '<path d="M4 5h13v15H4zM17 9h3v9q0 2-2 2M7 9h7M7 13h7M7 16h4"/>',
  say: '<path d="M3 4h18v12H11l-5 4v-4H3z"/>',
  help: '<circle cx="12" cy="12" r="9"/><path d="M9 9.500q0-3 3-3t3 2.5-3 3.500v1.500M12 17v.5"/>',
  sound: '<path d="M4 9v6h4l5 4V5L8 9zM16 9q2 3 0 6M19 7q3 5 0 10"/>',
};
Object.assign(ICONS, {
  recruit: '<circle cx="8" cy="8" r="3.500"/><path d="M2 20v-2q0-4 6-4t6 4v2M18 8v8M14.500 12h7"/>',
  posters: '<path d="M5 3h14v13H5zM12 16v5M8 7h8M8 11h5"/>',
  donor: '<path d="M4 21V5h9v16M13 10h7v11M2 21h20M7 9h3M7 13h3M7 17h3"/>',
  reveal: '<path d="M4 11h16v9H4zM4 11l3-4M20 11l-3-4M12 8V2M8 5l-2-2M16 5l2-2M9 15h6"/>',
  dig: '<path d="M7 7a2.5 2.5 0 10-3 3l10 10a2.5 2.5 0 103-3zM17 3v6M14 6h6"/>',
});
Object.assign(ICONS, {
  bribe: '<circle cx="12" cy="12" r="8"/><path d="M12 8v8M9.500 10h4a1.500 1.500 0 010 3h-3a1.500 1.500 0 000 3h4"/>',
  confess: '<path d="M4 5h16v11H9l-5 4zM8 9h8M8 12h5"/>',
  cover: '<path d="M3 11q9-9 18 0-9 9-18 0M5 5l3 3M19 5l-3 3M12 3v3"/>',
  accuse: '<path d="M5 14l6-6 4 4-6 6zM9 6l6 6M13 11l7 7M3 21h9"/>',
  call_off: '<path d="M6 6l12 12M18 6L6 18"/>',
  meeting: '<path d="M12 3a3 3 0 013 3v5a3 3 0 01-6 0V6a3 3 0 013-3zM6 11a6 6 0 0012 0M12 17v4M9 21h6"/>',
  expert: '<path d="M4 4v16h16M7 15l4-5 3 3 5-7"/>',
  agent: '<path d="M3 11h18M6 11l2-6h8l2 6"/><circle cx="8" cy="16" r="3"/><circle cx="16" cy="16" r="3"/><path d="M11 16h2"/>',
});
// People: the number of activists.
ICONS.crew = '<circle cx="8.500" cy="8" r="3.500"/><path d="M2 20v-2q0-4 6.500-4t6.500 4v2M15 4.800a3.500 3.500 0 010 6.400M18 14.500q4 1 4 4V20"/>';
Object.assign(ICONS, { cash: ICONS.money, win: ICONS.recruit, propaganda: ICONS.campaign, foreign: ICONS.export ?? ICONS.deal, hush: ICONS.secrets, sorry: ICONS.pact, deny: ICONS.clean, ignore: ICONS.more, invite: ICONS.pact, sue: ICONS.check ?? ICONS.probe, rig: ICONS.poll + '<path d="M3 3l18 18"/>', check: ICONS.probe, endorse: ICONS.votes, donate: ICONS.money, spotlight: ICONS.twist, comeback: ICONS.campaign, mute: ICONS.sound + '<path d="M3 3l18 18"/>' });
// The same drawing under another name.
[ICONS.push, ICONS.pact_out, ICONS.bet, ICONS.bet_judge, ICONS.plead] = [ICONS.judge, ICONS.pact, ICONS.raid, ICONS.judge, ICONS.campaign];
const icon = k => `<svg class="ico" viewBox="0 0 24 24" aria-hidden="true">${ICONS[k] || ''}</svg>`;

// ---- The city, in isometric view ----
const TW = 132, TH = 66; // half width and half height of a district
const SECTOR = [
  { ground: '#e9d7a8', walls: ['#7fa6c9', '#9dbdd8', '#5f88b0', '#c9d8e4'] },
  { ground: '#bcd79a', walls: ['#f3e3cf', '#e9b49a', '#f6efe4', '#dc8f73'] },
  { ground: '#e7bfb0', walls: ['#d9705f', '#f0dcc3', '#b85a68', '#efc27a'] },
  { ground: '#a9d3c7', walls: ['#f5f3ec', '#8fc0b4', '#dfe9e4', '#6ba597'] },
  { ground: '#8fc46a', walls: ['#c98b5a', '#e6d3a8', '#a8683f', '#d9b98a'] },
  { ground: '#d5cfe3', walls: ['#f4f0e6', '#e4dccb', '#fbf8f0', '#d8cfe0'] },
];
const iso = (x, y, z = 0) => [(x - y) * TW, (x + y) * TH - z];
const pts = list => list.map(p => p.map(v => v.toFixed(1)).join()).join(' ');

function box(x, y, w, d, h, wall, night, roof) {
  const a = iso(x, y + d), b = iso(x + w, y + d), c = iso(x + w, y), e = iso(x, y);
  const up = (p, k = h) => [p[0], p[1] - k];
  let s = `<polygon points="${pts([a, b, up(b), up(a)])}" fill="${wall}"/><polygon points="${pts([b, c, up(c), up(b)])}" fill="${shade(wall, -.24)}"/>`;
  // Windows
  const rows = Math.floor(h / 13);
  for (let r = 0; r < rows; r++) for (const [p, q, f] of [[a, b, 0], [b, c, 1]]) {
    const at = (k, z) => [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k - z];
    for (const k of [.18, .58]) {
      const z = 5 + r * 13, on = (r * 7 + k * 10 + f * 3 + Math.round(x * 31 + y * 17)) % 3 < 1.6;
      s += `<polygon points="${pts([at(k, z), at(k + .24, z), at(k + .24, z + 6), at(k, z + 6)])}" fill="${night && on ? '#ffd978' : shade(wall, f ? -.45 : -.32)}"/>`;
    }
  }
  if (roof) {
    const m = [(up(a)[0] + up(c)[0]) / 2, (up(a)[1] + up(c)[1]) / 2 - 15];
    s += `<polygon points="${pts([up(a), up(e), m])}" fill="${shade(roof, .1)}"/><polygon points="${pts([up(e), up(c), m])}" fill="${shade(roof, -.1)}"/><polygon points="${pts([up(a), up(b), m])}" fill="${roof}"/><polygon points="${pts([up(b), up(c), m])}" fill="${shade(roof, -.25)}"/>`;
  } else s += `<polygon points="${pts([up(a), up(b), up(c), up(e)])}" fill="${shade(wall, .35)}"/>`;
  return s;
}
function tree(x, y) {
  const [a, b] = iso(x, y);
  return `<ellipse cx="${a + 3}" cy="${b + 1}" rx="9" ry="4" fill="#0002"/><path d="M${a - 1.5} ${b}h3v-9h-3z" fill="#7a5a3e"/><circle cx="${a}" cy="${b - 15}" r="8.500" fill="#4d9159"/><circle cx="${a - 2.5}" cy="${b - 17.500}" r="5" fill="#6bae6d"/>`;
}

// One district: the more it is built, the taller it gets.
function districtArt(d, i, cols, night, tie = []) {
  const S = SECTOR[d.sector], x = i % cols, y = d.sector, m = .055;
  const seed = i * 13 + 5, r = k => ((seed * (k + 3) * 7919) % 97) / 97;
  const tile = [iso(x + m, y + m), iso(x + 1 - m, y + m), iso(x + 1 - m, y + 1 - m), iso(x + m, y + 1 - m)];
  const L = tile[3], B = tile[2], R = tile[1], owner = d.owner === null ? null : color(d.owner);
  let s = `<polygon points="${pts([L, B, [B[0], B[1] + 11], [L[0], L[1] + 11]])}" fill="${shade(owner || S.ground, owner ? -.12 : -.22)}"/><polygon points="${pts([B, R, [R[0], R[1] + 11], [B[0], B[1] + 11]])}" fill="${shade(owner || S.ground, -.34)}"/>
    <polygon class="tile" points="${pts(tile)}" fill="${night ? shade(S.ground, -.3) : S.ground}" ${owner ? `stroke="${owner}" stroke-width="5" stroke-linejoin="round"` : ''}/>`;
  // Shared first place: the border takes turns between the colours.
  tie.forEach((c, k) => { s += `<polygon points="${pts(tile)}" fill="none" stroke="${c}" stroke-width="7" stroke-dasharray="26 ${26 * (tie.length - 1)}" stroke-dashoffset="${-26 * k}" pointer-events="none"/>`; });
  // Four plots, drawn from back to front
  const plots = [[.15, .15], [.55, .15], [.15, .55], [.55, .55]];
  plots.forEach(([px, py], k) => {
    const X = x + px, Y = y + py;
    if (k === 3) { s += tree(X + .08, Y + .24) + tree(X + .26, Y + .08); if (d.level < 3) return; }
    if (k === 1 && d.level < 1 && r(1) > .4) { s += tree(X + .1, Y + .15) + tree(X + .22, Y + .24); return; }
    // Nature: trees until somebody builds.
    if (d.sector === 4 && k >= d.level) { s += [[.06, .1], [.24, .06], [.14, .26], [.32, .24]].map(([a, b]) => tree(X + a, Y + b)).join(''); return; }
    const wall = S.walls[(k + i) % 4], h = [16, 28, 46, 66][d.level];
    if (d.sector === 1) s += box(X, Y, .27, .25, h * .55 + r(k) * 8, wall, night, ['#b5523f', '#8d4a3d', '#c96f4a'][(k + i) % 3]);
    else if (d.sector === 4) s += box(X, Y, .24, .22, 14 + 7 * d.level, wall, night, '#8d4a3d');
    else if (d.sector === 5) s += k === 0 ? temple(X, Y, h * .5 + 16, wall) : box(X, Y, .27, .26, h * .55 + 8, wall, night, '#6d6590');
    else if (d.sector === 0) s += box(X, Y, .26, .26, h * (1 + r(k) * .7) + 6, wall, night);
    else if (d.sector === 2) s += k === 0 ? box(X, Y, .3, .3, h * .7 + 8, wall, night) + antenna(X + .15, Y + .15, h * .7 + 8) : box(X, Y, .3, .24, h * .5 + 10, wall, night);
    else s += k === 0 ? box(X, Y, .32, .3, h * .75 + 10, wall, night, '#3f7f8c') : box(X, Y, .26, .28, h * .5 + 8, wall, night);
  });
  return s;
}
// Columns and a flat roof.
function temple(x, y, h, wall) {
  let s = box(x, y, .34, .32, 5, wall);
  for (const [a, b] of [[.03, .27], [.13, .27], [.23, .27], [.3, .18], [.3, .06]]) { const [u, v] = iso(x + a, y + b, 5); s += `<path d="M${u} ${v}v${-h}" stroke="${shade(wall, -.12)}" stroke-width="6"/>`; }
  return s + `<g transform="translate(0 ${-h - 3})">${box(x - .01, y - .01, .36, .34, 7, wall, false, '#6d6590')}</g>`;
}
function antenna(x, y, h) {
  const [a, b] = iso(x, y, h);
  return `<path d="M${a - 6} ${b}L${a} ${b - 30}L${a + 6} ${b}M${a - 4} ${b - 10}h8" stroke="#8c3b34" stroke-width="2" fill="none"/><circle cx="${a}" cy="${b - 31}" r="3" fill="#e2483d"/>`;
}
