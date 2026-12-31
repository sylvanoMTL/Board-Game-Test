// The page: shows the state sent by the hub and sends the player's choices.
const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`);
const store = (area, k, v) => { try { if (v === undefined) return area.getItem(k); area.setItem(k, v); } catch { return null; } };
const load = k => store(window.localStorage ?? {}, k), save = (k, v) => store(localStorage, k, v);
const rand = () => crypto.getRandomValues(new Uint32Array(1))[0];

const LOCAL = !!window.WASM; // solo version: the hub runs in this page
lang = Math.max(0, LANGS.indexOf(load('lang') || (navigator.language || 'en').slice(0, 2)));
let name = load('name') || '', look = +(load('look') || rand());
let token = store(sessionStorage, 'token');
if (!token) store(sessionStorage, 'token', token = rand().toString(36) + rand().toString(36) + rand().toString(36));
let room = store(sessionStorage, 'room') || ''; // the room to come back to
// The last seat taken on this device: closing the page by mistake must not lose it.
const lost = () => { try { const s = JSON.parse(load('seat')); return !LOCAL && Date.now() - s.at < 3 * 3600e3 ? s : null; } catch { return null; } };
let S = null;          // last state received
let open = null;       // what the sheet shows: {d}, {p}, {say}
let endsAt = 0, quickAt = 0, lasts = 1, lans = [], lan = 0, muted = load('muted') === '1', wantSolo = false;

// ---- Transport: WebSocket, or the hub inside this page ----
let send = () => {};
async function connect() {
  if (LOCAL) {
    const bytes = Uint8Array.from(atob(window.WASM), c => c.charCodeAt(0));
    const x = (await WebAssembly.instantiate(bytes)).instance.exports;
    x.start(rand());
    const poll = () => {
      const n = x.poll(Date.now());
      if (n) receive(new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.data(), n)));
    };
    send = m => {
      const b = new TextEncoder().encode(JSON.stringify(m)), at = x.alloc(b.length);
      new Uint8Array(x.memory.buffer, at, b.length).set(b);
      x.receive(Date.now());
      poll();
    };
    setInterval(poll, 250);
    return;
  }
  const ws = new WebSocket(location.origin.replace(/^http/, 'ws') + '/ws');
  ws.onopen = () => { toast(''); send = m => ws.send(JSON.stringify(m)); if (wanted === '' || wanted || room) join(wanted ?? room); };
  ws.onmessage = e => receive(e.data);
  ws.onclose = () => { send = () => {}; if (open !== 'stop') { toast(T('offline'), true); setTimeout(connect, 1500); } };
}
// Asked for before the connection is ready: kept until the server answers.
let wanted = null;
function join(code) { wanted = code; send({ m: 'join', code, token, name: name || T('player'), look }); }

let logTo = 'save';
function keepLog(log) {
  if (logTo === 'report') return sendReport(log);
  const text = JSON.stringify(log);
  if (logTo === 'copy') return navigator.clipboard.writeText(text).then(() => toast(T('log_copied')), () => toast(T('log_no')));
  keepFile('magouilles', log.version, text);
}
function keepFile(what, version, text) {
  const name = `${what}-${version.replace(/[^\w+]+/g, '-')}-${new Date().toISOString().slice(0, 16).replace(/\W/g, '')}.json`;
  const done = () => toast(T('log_saved', { f: name }));
  // Inside Claude, the page has to ask; elsewhere, a link is enough.
  if (window.claude?.use) return claude.use('downloads').then(d => d.save({ filename: name, data: text })).then(done, () => toast(T('log_no')));
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([text], { type: 'application/json' }));
  a.download = name;
  a.click();
  done();
}
// Something looks wrong: one file with what the player says, what is on the screen, and the log when it hides nothing.
let trouble = null;
function bugSheet() {
  // Before this window covers it.
  const seen = [...document.querySelectorAll('#top, #news, #sheet, #main .home')].filter(e => e.offsetParent).map(e => e.innerText);
  trouble = { version: S?.version, week: S?.table?.game.round, city: S?.table?.city, file: played[0]?.[1], width: innerWidth, screen: seen, table: S?.table, settings: S?.set };
  $('help').innerHTML = `<h2>${T('bug')}</h2><p>${T('bug_x')}</p><textarea id="said" rows="4" maxlength="2000" aria-label="${T('bug')}" placeholder="${T('bug_what')}"></textarea><p class="soft">${T('bug_file')}</p><div class="row">${btn('bugsend', T('bug_save'), 'go')}${btn('okhelp', T('close'))}</div>`;
  if (!$('help').open) $('help').showModal();
}
function sendReport(log) {
  // Without the names.
  let text = JSON.stringify({ ...trouble, log });
  (trouble.table?.game.players ?? []).forEach((p, i) => p.name.length > 1 && (text = text.replaceAll(JSON.stringify(p.name).slice(1, -1), `P${i + 1}`)));
  $('help').close();
  keepFile('probleme', trouble.version ?? 'accueil', text);
}
function receive(text) {
  const m = JSON.parse(text);
  wanted = null;
  if (m.log) return keepLog(m.log);
  if (m.error) {
    if (m.error === 'elsewhere') open = 'stop';
    if (m.error === 'unknown') { S = null; keepRoom(''); draw(); }
    return toast(T('err_' + m.error), m.error === 'elsewhere');
  }
  const was = S?.table;
  S = m;
  keepRoom(m.code);
  if (wantSolo) {
    wantSolo = false;
    return send({ m: 'settings', s: { ...m.set, secs: 0 } }); // then the setup screen
  }
  const t = m.table;
  if (t) {
    if (t.left !== null) {
      const end = Date.now() + t.left;
      if (Math.abs(end - endsAt) > 700) { endsAt = end; lasts = t.left; }
    } else endsAt = 0;
    quickAt = t.quick && !t.ready[t.game.me] ? Date.now() + t.quick : 0;
    if (!was || was.phase !== t.phase || was.game.round !== t.game.round) {
      open = null;
      if (was) beep(t.phase === 'plan' ? 520 : 390);
    }
    if (t.phase === 'draft' && t.game.draft[0] === t.game.me && was?.game.draft[0] !== t.game.me) beep(780, .12);
    for (const s of t.says) if (s.id > (was && was.id === t.id ? lastSay : 0)) { lastSay = s.id; if (was) hear(s); }
    if (!was && !load('helped')) { save('helped', '1'); showHelp(); }
  }
  draw();
}
let lastSay = 0;
function keepRoom(code) {
  room = code;
  store(sessionStorage, 'room', code);
  if (code) save('seat', JSON.stringify({ code, token, name, at: Date.now() }));
  else if (lost()?.token === token) save('seat', '');
  if (!LOCAL) history.replaceState(null, '', code ? '#' + code : location.pathname);
}

// ---- Small helpers ----
let toastTimer;
function toast(text, stay) {
  $('toast').textContent = text;
  clearTimeout(toastTimer);
  if (text && !stay) toastTimer = setTimeout(() => toast(''), 3500);
}
let audio;
function beep(f, long = .12) {
  if (muted) return;
  try {
    audio ??= new AudioContext();
    const o = audio.createOscillator(), g = audio.createGain();
    o.frequency.value = f; o.type = 'triangle';
    g.gain.setValueAtTime(.12, audio.currentTime); g.gain.exponentialRampToValueAtTime(.001, audio.currentTime + long);
    o.connect(g).connect(audio.destination); o.start(); o.stop(audio.currentTime + long);
  } catch {}
}
// Only touch the page where something changed: keeps focus, scroll and animations.
const shown = {};
function put(id, html) {
  const e = $(id);
  // English: « Found: 80% », not « Found : 80 % ».
  if (!lang) html = html.replace(/ :(?=[ <])/g, ':').replace(/(\d) %/g, '$1%');
  if (e && (shown[id] !== html || !e.innerHTML)) { shown[id] = html; e.innerHTML = html; return true; }
}
const btn = (act, html, cls = '', off = false) => `<button data-do="${act}" class="${cls}" ${off ? 'disabled' : ''}>${html}</button>`;
const G = () => S.table.game;
const place = i => (lang ? PLACES_FR : PLACES)[G().districts[i].sector][i % G().cols];
const pname = i => i === 255 ? T('meridian') : G().players[i].name;
const who = i => `<span class="who" style="--c:${G().players[i]?.press ? PRESS_COLOR : color(i)}">${esc(pname(i))}</span>`;

// ---- Screens ----
function draw() {
  document.documentElement.lang = LANGS[lang]; document.title = T('title');
  const t = S?.table;
  document.body.classList.toggle('playing', !!t);
  drawTop();
  if (!S) drawHome(); else if (!t) drawLobby(); else drawGame();
}

// The box is always in sight: what I hide, and what I hold against the others.
const boxButton = (g, me) => g.mode === 'coop' && !closet(me) ? '' : `<button class="mystory f-shield" data-do="box">${icon('secrets')}<span><b>${T('box')}</b><br><small>${T('box_line', { n: closet(me), k: g.players.reduce((n, p, i) => i === g.me ? n : n + p.held.length + p.fresh, 0) })}</small></span></button>`;
// One closet: the old stories and the new secrets.
const closet = me => me.bones.length + me.secrets;
function drawTop() {
  const t = S?.table, g = t?.game, me = g?.players[g.me];
  let mid = '';
  if (g) {
    const need = me.boss !== null ? `<span class="stat">${icon('money')}${g.cash}<small>${T('money')}</small></span>` : me.press
      ? `<span class="stat">${icon('cred')}${me.cred}<small>${T('cred')}</small></span><span class="stat">${icon('money')}${g.cash}<small>${T('money')}</small></span><button class="stat city" data-do="box" aria-label="${T('closet')} ${closet(me)}">${icon('secrets')}${closet(me)}<small>${T('secrets')}</small></button>`
      : `<span class="stat">${icon('votes')}${me.votes}<small>${T(me.votes === 1 ? 'vote' : 'votes')}</small></span><span class="stat">${icon('money')}${g.cash}<small>${T('money')}</small></span><button class="stat city" data-do="page:win" aria-label="${T('crew_n', { n: me.crew })}">${icon('crew')}${me.crew}<small>${T('crew_word')}</small></button><button class="stat city" data-do="box" aria-label="${T('closet')} ${closet(me)}">${icon('secrets')}${closet(me)}<small>${T('secrets')}</small></button>`;
    mid = `<span class="stat">${esc(t.city)}<small class="keep">${T('round', { n: `${g.round}/${g.rounds}` })}</small></span>${need}
      <button class="stat city" data-do="page:city" aria-label="${T('city')} ${g.city}/10">${icon('city')}<small>${T('city_short')}</small><span class="hearts ${cityMood(g)}">${'<i class="on"></i>'.repeat(Math.max(0, g.city))}${'<i></i>'.repeat(10 - Math.max(0, g.city))}</span><b class="health ${cityMood(g)}">${10 * Math.max(0, g.city)}%</b></button>`;
  }
  put('top', `<span class="logo">${t ? `<span class="full">${T('title')}</span><span class="brief">${T('title_short')}</span>` : T('title')}</span>${mid}<span class="grow"></span>
    ${t ? btn('say', icon('say'), '" aria-label="' + T('say_title')) + btn('mute', icon(muted ? 'mute' : 'sound'), '" aria-label="' + T('sound')) : ''}
    ${btn('help', icon('help'), '" aria-label="' + T('how'))}${btn('lang', LANGS[1 - lang].toUpperCase())}${S ? btn('leave', `<span class="wide">${T('leave')}</span><span class="thin">✕</span>`, '" aria-label="' + T('leave')) : ''}`);
}

function drawHome() {
  const invited = room || location.hash.slice(1), last = lost(), back = last && (!invited || invited === last.code) ? last : null;
  put('main', `<div class="home"><div><h1>${T('title')}</h1><p class="tag">${T('tagline')}</p><p class="tag"><small>${T('release')}</small></p>${heroCity()}</div>
    <div class="card panel"><div class="me">${btn('look', portrait(look, look % 8), '" aria-label="' + T('change_look'))}
      <label>${T('your_name')}<input id="name" maxlength="14" autocomplete="nickname" value="${esc(name)}"></label></div>
    ${back ? btn('back', `${T('back')}<small>${T('back_sub', { c: esc(back.code), p: esc(back.name || T('player')) })}</small>`, 'go big') : ''}
    ${invited && !LOCAL ? btn('join', `${T(back ? 'join_new' : 'join')} ${esc(invited)}`, back ? '' : 'go') + `<input id="code" type="hidden" value="${esc(invited)}">` : ''}
    ${LOCAL ? '' : btn('create', `${T('create')}<small>${T('create_sub')}</small>`, invited || back ? 'big' : 'go big')}
    ${btn('solo', `${T('play_now')}<small>${T('play_now_sub')}</small>`, LOCAL ? 'go big' : 'big')}
    ${invited || LOCAL ? '' : `<div class="row"><input id="code" maxlength="4" placeholder="${T('code')}" aria-label="${T('code')}">${btn('join', T('join'))}</div>`}
    ${played.length ? btn('games', `${icon('probe')} ${T('games')} (${played.length})`) : ''}${btn('help', T('how'))}${LOCAL ? `<p class="soft">${T('solo_only')}</p>` : ''}</div></div>`);
}
function heroCity() {
  const list = Array.from({ length: 12 }, (_, i) => ({ sector: i / 3 | 0, level: [3, 1, 2, 1, 2, 0, 2, 3, 1, 1, 2, 3][i], owner: [0, null, 3, 1, null, 2, 4, 0, null, 1, 5, null][i] }));
  return `<svg class="hero" viewBox="-560 -130 1000 620" aria-hidden="true">${list.map((d, i) => districtArt(d, i, 3, false)).join('')}</svg>`;
}

function drawLobby() {
  const s = S.set, host = S.host === S.you, on = S.members.filter(m => m.on).length, total = on + s.bots;
  const pickOne = (k, list) => `<select id="set-${k}" data-set="${k}" ${host ? '' : 'disabled'}>${list.map(([v, l]) => `<option value="${v}" ${s[k] === v ? 'selected' : ''}>${l}</option>`).join('')}</select>`;
  const link = (lans[lan] || location.origin) + '/#' + S.code;
  const wifi = /\/\/(localhost|127\.|10\.|192\.168\.|172\.)/.test(link);
  put('main', `<div class="lobby"><div class="card panel">
    ${LOCAL ? '' : `<h2>${T('invite_title')}</h2><img class="qr" alt="QR" src="/qr?text=${encodeURIComponent(link)}"><p class="codebig">${S.code}</p>
    <p class="soft">${T(wifi ? 'invite_wifi' : 'invite_link')}</p><div class="row"><input id="link" readonly value="${esc(link)}">${btn('copy', T('copy'))}</div>${lans.length > 1 ? `<p class="soft">${T('invite_other')}</p><div class="choice">${lans.map((u, i) => btn('lan:' + i, u.split('/')[2].split(':')[0], i === lan ? 'on' : '')).join('')}</div>` : ''}`}
    <h3>${T('players_n', { n: total })}</h3><div class="people">${S.members.map((m, i) => `<div class="${m.on ? '' : 'off'}">${portrait(m.look, i)}${esc(m.name)}${m.stars ? ` <span title="${T('stars')}">${'★'.repeat(m.stars)}</span>` : ''}${i === S.host ? `<span class="soft">${T('host')}</span>` : ''}</div>`).join('')}</div></div>
    <div class="card panel"><h2>${T('mode')}</h2><div class="choice">${['rivals', 'teams', 'coop'].map(m => btn('mode:' + m, T(m), s.mode === m ? 'on' : '', !host)).join('')}</div>
    <div class="two"><label>${T('bots')}${pickOne('bots', Array.from({ length: 32 }, (_, i) => [i, i]))}</label>
    <label>${T('secs')}${pickOne('secs', [[30, '30 s'], [45, '45 s'], [60, '60 s'], [90, '90 s'], [0, T('no_limit')]])}</label>
    <label>${T('length')}${pickOne('rounds', [8, 12, 16, 20, 24].map(n => [n, T('n_rounds', { n })]))}</label>
    <label>${T('size')}${pickOne('size', [[0, T('auto')], ...[33, 43, 44, 45, 55, 66].map(n => [n, T('size_n', { a: n / 10 | 0, b: n % 10, n: (n / 10 | 0) * (n % 10) })])])}</label>
    <label>${T('actions')}${pickOne('actions', [[0, T('auto')], ...[3, 4, 5, 6, 7, 8].map(n => [n, n])])}</label>
    <label>${T('level')}${pickOne('level', [0, 1, 2].map(n => [n, T('level' + n)]))}</label>
    ${s.mode === 'coop' ? '' : `<label>Meridian${pickOne('corp', [[1, T('corp_on')], [0, T('corp_off')]])}</label>`}
    ${s.mode === 'rivals' ? `<label>${T('threshold')}${pickOne('qualify', [[10, T('threshold10')], [25, T('threshold25')]])}</label>` : ''}
    <label>${T('tables')}${pickOne('tables', [[0, T('auto')], ...[1, 2, 3, 4, 5, 6, 7, 8].map(n => [n, n])])}</label></div>
    <p class="soft version">${T('title')} ${T('release')} (${S.version.split(' ')[1] ?? S.version})</p><p class="soft">${s.secs ? T('about_min', { n: Math.ceil(s.rounds * (s.secs + 12) / 60) }) + '. ' : ''}${T('tables_note')}</p>
    ${host ? btn('start', T('start'), 'go', total < 2) : `<p>${T('wait_host', { p: esc(S.members[S.host]?.name ?? '') })}</p>`}</div></div>`);
}

// Weeks still to play before the next vote, this one included.
function toVote(g) {
  const first = g.first_vote && g.round <= g.first_vote, n = (first ? g.first_vote : g.rounds) - g.round + 1;
  const v = T(first ? 'vote1' : g.first_vote ? 'vote2' : 'vote0');
  return { first, n, text: n > 1 ? T('weeks_to', { v }) : T('last_week', { v }) };
}
function countdown(g) {
  const { first, n, text } = toVote(g);
  return `<p class="vote ${n === 1 ? 'crisis' : ''}"><b class="count">${n}</b><span>${text}${first ? `<small>${T('qualify', { k: g.qualify })}</small>` : ''}</span></p>`;
}

function drawGame() {
  if (!$('stage')) {
    for (const k in shown) if (k !== 'top') delete shown[k];
    $('main').innerHTML = `<div id="clock"><i></i><b role="timer"></b></div><div class="game"><div id="stage"><div id="ground"><svg id="map"></svg></div><div id="news" class="card"></div><div id="talk"></div><div id="shade" data-do="close" hidden></div><div id="sheet" class="card"></div></div><div id="side"></div><div id="bar"><div id="acts"></div><div id="plan"></div><div id="goal"></div></div></div>`;
  }
  const t = S.table, g = t.game, me = g.players[g.me], day = g.round / g.rounds;
  const sky = ['#4fb0b3', '#2f98a6', '#c97a5c', '#1d4457'][Math.min(3, Math.floor(day * 3.99 - .01))];
  document.body.style.setProperty('--sea', sky);
  drawMap(g, day > .75);
  const news = (e, title) => `<p class="soft">${title}</p><h2 class="${g.need && e === g.event ? 'crisis' : ''}">${T(e)}</h2>`;
  const s = me.story, said = g.orders.find(o => ANSWERS.includes(o.a));
  const seg = (w, c, i) => w > 0 ? `<i style="width:${100 * w / Math.max(g.electors, 1)}%;background:${c}"></i>` : '';
  const voters = `<button class="voters" data-do="voters" aria-label="${T('voters')}"><span class="line">${g.players.map((p, i) => p.press ? '' : seg(p.votes, color(i))).join('')}${seg(g.corp.votes, CORP_COLOR)}</span><small>${T('undecided')} : <b>${Math.round(100 * g.undecided / g.electors)} %</b></small></button>`;
  const belief = me.press || g.mode === 'coop' ? '' : ['faith', 'honesty'].map(k => `<button class="voters faith" data-do="${k === 'faith' ? 'board' : 'page:shield'}"><small>${T(k)}</small><span class="line"><i class="${mood(me[k])}" style="width:${me[k]}%"></i></span><small><b>${me[k]} %</b></small></button>`).join('');
  put('news', voters + belief + (me.case ? `<button class="mystory" data-do="case">${icon('fan')}<span>${T('case_title')} <b>${T('plea_' + (g.orders.find(o => PLEAS.includes(o.a))?.a ?? 'ignore'))}</b></span></button>` : '') + shamButton(g, me) + (!me.case && me.heat[1] && me.heat[0] + me.heat[1] * 2 >= 100 ? `<button class="mystory f-shield" data-do="page:shield">${icon('secrets')}<span>${T('heat')} : <b>${me.heat[0]} / 100</b></span></button>` : '') + (me.revenge.length ? `<button class="mystory" data-do="page:people">${icon('dig')}<span>${T('vendetta_x', { p: me.revenge.map(who).join(', '), n: me.revenge.length })}</span></button>` : '') + (s ? `<button class="mystory" data-do="story">${icon('fan')}<span>${T(lied(me) ? 'lie_planned' : 'story_planned')} : <b>${T(said?.a ?? 'ignore')}</b></span></button>` : '') + boxButton(g, me) + news(g.event, T('now')) + `<p>${T(g.event + '_x', { d: g.struck === null ? '' : place(g.struck) })} ${g.need ? `<b>${T('need', { n: g.need, k: Math.ceil(g.need / 2) })}</b>` : ''}</p>` + (g.next ? `<p class="then soft">${T('next')} : <b>${T(g.next)}</b></p>` : '')
    + me.deputies.map(p => ideaBox(g, p)).join('') + countdown(g)
    + (g.mode === 'coop' ? '' : `<button class="baro b${tension(g)}" data-do="page:info"><i></i><i></i><i></i><span><b>${T('tension' + tension(g))}</b> ${g.plots.some(d => d.t === g.me) ? T('plot_me') : T('plotting', { n: g.plotting })}</span></button>` + duelLine(g))
    + `<p class="soft talkline"><span>${T('talk')}</span><button data-do="themes">${T('all_themes')}</button></p>${debate(g, me.bet, me.press ? '' : 'bet', me.press ? g.debate.map((_, i) => i).filter(i => g.debate[i] >= 4).slice(0, 4) : me.themes)}`);

  const order = g.players.map((p, i) => i).sort((a, b) => g.players[a].press - g.players[b].press || g.players[b].votes - g.players[a].votes);
  $('side').classList.toggle('crowd', g.players.length > 8);
  put('side', order.map(i => {
    const p = g.players[i], info = [i === g.me ? T('you') + (pages().includes('shield') ? ` · ${T('page_shield')}` : '') : t.human[i] ? '' : T('bot'), p.boss !== null ? T('deputy', { p: esc(pname(p.boss)) }) : p.struck ? T('struck') : p.jail ? T('jail') : p.cell ? T('cell') : p.press ? T('press') : '', p.hot && g.players.length < 9 ? T('hot') : '', p.deputies.length ? `${icon('pact')} ${p.deputies.map(d => esc(pname(d))).join(', ')}` : '', p.team != null ? T('team_n', { n: p.team + 1 }) : ''].filter(Boolean).join(' · ');
    return `<button class="pl ${t.ready[i] && t.phase === 'plan' ? 'done' : ''}" data-do="p:${i}">${portrait(p.look, i, p.press)}<span class="txt"><b>${p.hot ? icon('fan') : ''}${seat(p) ? icon(seat(p)) : ''}${p.cell ? icon('block') : ''}${esc(p.name)}</b><span>${info}</span></span>${p.press ? '' : `<span class="v">${p.exact ? '' : '<small>≈</small>'}${p.votes}${p.crew == null ? '' : `<em title="${T('crew_n', { n: p.crew })}">${icon('crew')}${p.crew}</em>`}</span>`}</button>`;
  }).join('') + (g.corp.on ? `<button class="pl corp" data-do="corp"><span class="m">M</span><span class="txt"><b>Meridian</b><span>${T('corp_led', { n: g.corp.led })}</span></span><span class="v">${g.corp.votes}</span></button>` : '')
    + (S.tables.length > 1 ? `<div class="card cities"><b title="${T('cities_x')}">${T('other_cities')}</b>${S.tables.map((x, i) => i === t.id ? '' : `<div><span>${esc(x.city)}</span><span>${x.top ? esc(x.top[1]) + ' ' + x.top[0] : ''}</span></div>`).join('')}</div>` : ''));

  const plan = t.phase === 'plan';
  put('acts', pages().map(k => `<button data-do="page:${k}" class="f-${k} ${open?.page === k || k === 'shield' && open?.box ? 'on' : ''}" ${plan ? '' : 'disabled'}>${tile(PAGES[k].pic, k)}<span>${T('page_' + k)}</span>${calls(g, k) ? '<s></s>' : ''}${k === 'cash' && !me.press && waste(g) >= WASTE ? `<s class="waste" title="${T('leak', { n: usd(waste(g)) })}">${usd(-waste(g))}</s>` : ''}</button>`).join(''));
  const moves = g.orders.map((o, i) => [o, i]).filter(([o]) => !FREE.includes(o.a));
  // Each attacker of last week gives one more action.
  const all = g.max + me.revenge.length;
  const slots = Array.from({ length: all }, (_, i) => {
    const [o, k] = moves[i] ?? [];
    return o ? `<button class="slot full ${target(o) ? 'aim' : ''} f-${FAMILY[o.a]} ${DARK.includes(o.a) ? 'sin' : ''}" data-do="drop:${k}" title="${label(o.a, o.t)} ${target(o)}" aria-label="${T('remove')} ${label(o.a, o.t)}" ${plan ? '' : 'disabled'}><span>${icon(alias(o.a, o.t))}<b>${label(o.a, o.t)}</b></span><small>${target(o)}</small></button>` : `<div class="slot ${i >= g.max ? 'eye' : ''}">${i >= g.max ? `${icon('dig')}${T('vendetta')}` : i + 1}</div>`;
  }).join('');
  const ready = t.ready[g.me], left = all - moves.length;
  $('plan').classList.toggle('many', all > 6);
  put('plan', slots + btn('ready', ready ? T(t.ready.every((r, i) => r || !t.human[i]) ? 'all_ready' : 'waiting') : left ? T('plan_left', { n: left }) : T('ready'), ready ? 'go on' : left ? 'go early' : 'go', !plan));
  $('bar').hidden = t.phase === 'over';
  $('news').hidden = t.phase === 'report' || t.phase === 'over' || innerWidth > 760 && !!facing();
  $('sheet').classList.toggle('aside', t.phase === 'report');
  const [k, now, goal] = me.agenda;
  put('goal', me.boss !== null ? `${icon('pact')} ${T('deputy_x', { p: `<b>${esc(pname(me.boss))}</b>` })}` : me.jail ? T(me.struck ? 'struck_x' : 'jail_x') : me.press ? T(g.first_vote && g.round > g.first_vote ? 'final_press' : 'comeback_x', { n: g.earn }) + myFavours(g) : `${T('ambition')} : <b>${T('goal' + k, { n: goal })}</b> (${now}/${goal}, +${g.bonus} ${T('votes')})<span class="bonus"><br>${T('bonuses')} : ${T('bonuses_x')}</span>`);
  drawSheet(t, g);
}
// Themes, the most popular first, rated from 0 to 5; an expert adds what comes next.
const holders = (g, i) => g.players.map((p, k) => k).filter(k => !g.players[k].press && g.players[k].themes.includes(i));
const tint = k => `color-mix(in srgb, ${color(k)} 30%, #f6f2e6)`;
// A few of them, then how many more. All their names while choosing.
const dots = (g, i) => { const l = holders(g, i), n = l.length > 4 && S.table.phase !== 'draft' ? 3 : l.length; return l.slice(0, n).map(k => `<em style="background:${color(k)}" title="${esc(pname(k))}"></em><u>${esc(pname(k))}</u>`).join('') + (l.length > n ? ` +${l.length - n}` : ''); };
const hues = (g, i) => { const l = holders(g, i); return l.length ? `background:linear-gradient(90deg, ${l.map((k, n) => `${tint(k)} ${100 * n / l.length}% ${100 * (n + 1) / l.length}%`).join(', ')})` : ''; };
const debate = (g, bet, act, list = g.debate.map((_, i) => i), ok = () => true) => `<div class="themes">${[...list].sort((a, b) => g.debate[b] - g.debate[a]).map(i => {
  const l = g.debate[i], more = g.boom === i ? T('will_boom') : g.trend[i] > 0 ? '▲' : g.trend[i] < 0 ? '▼' : '', no = act && g.players[g.me].doubts.find(d => d[0] === i);
  return `<button ${act && ok(i) ? `data-do="${act}:${i}"` : `disabled data-off="${act}"`} class="${l >= 4 ? 'top' : ''} ${bet === i ? 'mine' : ''} ${no ? 'doubt' : ''}" style="${hues(g, i)}"><span>${bet !== i ? '' : /swap|pick/.test(act) ? '✓ ' : '★ '}${g.shone.includes(i) ? '✦ ' : ''}${T('theme' + i)}</span><small>${S.table.phase === 'draft' ? T('sure', { n: g.guess[i][1] }) : no ? `${T('doubted')} ${T('doubt_until', { n: no[1] })}` : `${l ? '+' : ''}${l} ${T(l === 1 ? 'vote' : 'votes')}`}${more ? ` · ${more}` : ''}${dots(g, i)}</small><b>${l}/5</b><i style="width:${20 * l}%"></i></button>`;
}).join('')}</div>`;
// Why a scandal goes far or not.
// `good`: is more better for me?
const echoWhy = ([, why], good) => `<small class="echo">${why.map(([k, n]) => `${T('echo_' + k)} <b class="${n > 0 === !!good ? 'up' : 'down'}">${n > 0 ? '+' : n ? '−' : ''}${Math.abs(n)}</b>`).join(', ')}</small>`;
// What I know about somebody, then what to do with it, the best first.
const found = (g, f) => (f.dirt.length ? `<p>${f.week ? T('found_dirt', { n: f.week }) : T('found_before')}</p>${dirtList(f.dirt)}` : f.week ? `<p>${T(g.players[f.p].bench && !g.players[f.p].shaky ? 'found_case' : 'found_none', { n: f.week })}</p>` : '')
  + f.bones.map(b => `<p>${T('bone_found')} : <b>${T('bone' + b)}</b>. <span class="soft">${f.quiet.includes(b) ? T('found_quiet') : `${T(g.players[f.p].held.includes(b) ? 'held' : 'held_out')}. ${T('found_bone', { x: clash(b).map(x => T('theme' + x)).join(', ') })}`}</span></p>`).join('')
  + (g.players[f.p].held.length || g.players[f.p].fresh ? `<p class="cityline ${g.players[f.p].echo[0] < 75 ? '' : 'nice'}"><b>${T('echo', { n: g.players[f.p].echo[0] })}</b> ${echoWhy(g.players[f.p].echo)}<br><b>${T('voice', { n: g.players[g.me].voice[0] })}</b> ${echoWhy(g.players[g.me].voice, true)}</p>` : '');
const adviceLine = ([a, why]) => `<li>${a ? `<b>${icon(why === 'judge' ? why : a)} ${T(why === 'judge' ? why : ['push', 'jail'].includes(why) ? 'push' : /^bet/.test(why) ? why : a)}</b> : ` : ''}${T('adv_' + why)}</li>`;
// How far their case is.
const steps = n => `<div class="court">${[1, 2, 3, 4].map(k => `<span class="${k < n ? 'past' : k === n ? 'on' : ''}">${T('court' + k)}</span>`).join('')}</div>`;
// What the judge will hear: each bribe found after the first makes it heavier.
const charges = (list, n) => `<p><b>${T(list.length === 1 ? 'charge_one' : 'charge_many', { k: list.length })}</b>${n ? ` <span class="hot">${T('charge_more', { n })}</span>` : ''}</p>${dirtList(list)}`;
const court = p => p.court || p.bench ? `<p><b>${T('case_now')}</b></p>${steps((p.court || p.bench)[0])}${p.shaky ? `<p>${T('shaky_x', { n: p.odds[p.bench[0] - 2] })}</p>` : `${p.bench ? charges(p.bench[2], p.bench[3]) : ''}<p class="soft">${T('case_one')}</p>`}${p.court?.[1] ? `<p class="why">${T('found_jail')}</p>` : ''}` : p.file?.dirt.length && !p.proof ? `<p class="soft">${T('found_over')}</p>` : '';
// The same in the report of the week, right after a look into somebody's affairs.
const discoveries = g => {
  const list = g.players.map((p, i) => i).filter(i => i !== g.me && g.log.some(l => l.t === i && /^(probe|check|raid)_|^dig/.test(l.k) && (l.p === g.me || g.players[g.me].deputies.includes(l.p))) && g.players[i].file);
  return list.map(i => `<div class="file"><h3>${icon('probe')} ${T('found_title', { p: who(i) })}</h3>${found(g, g.players[i].file)}${g.outcome || !g.players[i].advice.length ? '' : `<b>${T('advice')}</b><ul>${g.players[i].advice.slice(0, 2).map(adviceLine).join("")}</ul>`}</div>`).join('');
};
// Out of the race: who owes me something, and who promised me a seat.
const myFavours = g => {
  const list = g.players[g.me].favours.filter(f => f[1] && !g.players[f[0]].press), by = g.players.map((p, i) => i).filter(i => !g.players[i].press && g.players[i].seat === g.me);
  return (list.length ? `<br><b>${T('favours')}</b> ${list.map(([t, n]) => `${who(t)} ${n}`).join(', ')}` : '') + (by.length ? `<br><b>${T('seat_you')}</b> ${by.map(who).join(', ')}` : '');
};
// The same for a candidate: who helps them, and the promised seat.
function backers(g, i) {
  const p = g.players[i], me = g.players[g.me], list = g.players.map((q, k) => [k, q.favours.find(f => f[0] === i)?.[1] ?? 0]).filter(x => x[1]).sort((a, b) => b[1] - a[1]);
  if (p.press) return p.can_seat ? `<button class="act ${me.seat === i ? 'mine' : ''}" data-do="seat:${i}">${icon('pact')}<span>${T(me.seat === i ? 'seat_off' : 'seat')}<small>${T('seat_x')}</small></span></button>` : '';
  return (list.length ? `<p class="cityline"><b>${T('helpers')}</b> ${list.map(([k, n]) => `${who(k)} ${n}`).join(', ')}</p>` : '') + (p.seat === null ? '' : `<p class="cityline">${T('seat_to', { p: who(p.seat) })}</p>`);
}
// How tense it is: what is being prepared, and what was done last week.
const tension = g => { const n = g.plotting + g.deeds.filter(d => d.week === g.round - 1).length; return n < 2 ? 0 : n < 5 ? 1 : 2; };
const plotLine = (g, d) => `<p class="${d.t === g.me ? 'hot' : ''}">${T(d.p === null ? 'deed_by_nobody' : 'deed', { p: d.p === null ? '' : who(d.p), t: who(d.t), a: T(d.a) })} <span class="soft">(${T('round', { n: d.week })})</span></p>`;
// One place to keep after the same rival week after week, and to answer those who attack me.
let prey = null;
// Once the case is with the judge, the proof goes there instead of the police.
// Without a proof but with a rumour, it is a bet.
const bet = (a, p) => a === 'raid' && p && !p.proof && (p.lead || p.shaky) && p.bench?.[0] !== 3 ? p.shaky ? 'bet_judge' : 'bet' : '';
const alias = (a, t) => bet(a, G().players[t]) ? bet(a, G().players[t]) : a === 'raid' && G().players[t]?.bench ? ['push', 'judge'][G().players[t].bench[0] - 2] : a === 'pact' && G().players[G().me].press ? 'pact_out' : a;
// Whom to bribe depends on where the case is.
const label = (a, t) => a === 'lean' && G().players[t]?.bench ? T('lean_to', { x: T('lean' + G().players[t].bench[0]) }) : T(alias(a, t));
const trail = p => p.trail?.length ? `<p><b>${T('trail')}</b></p><ul class="trail">${p.trail.map(([w, k, by, s]) => `<li><b>${T('trail_week', { n: w })}</b> : ${T('trail_' + (k === 'raid' && s === 3 ? 'push' : k), { p: by === null ? '' : who(by) })} → ${T('court' + s)}</li>`).join('')}</ul>` : '';
const KIND = { fan: 'fan', smear: 'smear', reveal: 'reveal', probe: 'probe', check: 'probe', raid: 'raid' };
const mySide = g => [g.me, g.players[g.me].boss, ...g.players[g.me].deputies].filter(p => p !== null);
const foes = g => g.players.map((p, i) => i).filter(i => g.players[i].advice.length);
const myHits = (g, i) => g.deeds.filter(d => mySide(g).includes(d.p) && d.t === i);
const myWounds = g => g.deeds.filter(d => mySide(g).includes(d.t));
// The rival I chose, or the last one I attacked, or whoever attacked me, or the first in the polls.
function quarry(g) {
  // Not those who are out of the race and work for nobody.
  const all = foes(g).filter(i => !g.players[i].press || g.players[i].boss !== null), last = g.deeds.find(d => mySide(g).includes(d.p) && all.includes(d.t)), by = myWounds(g).find(d => all.includes(d.p));
  return all.includes(prey) ? prey : last ? last.t : by ? by.p : all.sort((a, b) => g.players[b].votes - g.players[a].votes)[0] ?? null;
}
// Whoever attacked me most last week, if I have not chosen somebody.
const attacker = () => { const g = G(), l = g.players[g.me].revenge.filter(p => foes(g).includes(p)), n = p => myWounds(g).filter(d => d.p === p).length; return l.length && !l.includes(prey) ? l.sort((a, b) => n(b) - n(a))[0] : null; };
const nextBlow = (g, i) => g.players[i].advice.find(([a]) => a && can(a, i))?.[0];
function duelLine(g) {
  const i = quarry(g);
  if (i === null || g.round <= g.quiet || g.players[g.me].jail || g.players[g.me].revenge.length) return '';
  const a = nextBlow(g, i);
  if (!a) return '';
  const back = !myHits(g, i).length && myWounds(g).some(d => d.p === i);
  return `<button class="mystory duel" data-do="page:people">${icon(alias(a, i))}<span>${T(back ? 'duel_back' : myHits(g, i).length ? 'duel_on' : 'duel_new', { p: who(i) })} <b>${T(alias(a, i))}</b></span></button>`;
}
// The same blow several times is one line.
const blows = list => [...new Set(list.map(d => d.a))].map(a => { const w = list.filter(d => d.a === a).map(d => d.week).sort((x, y) => x - y); return `${T(a)}${w.length > 1 ? ` ×${w.length}` : ''} <small>(${T('duel_weeks')} ${[...new Set(w)].join(', ')})</small>`; }).join(', ');
// ---- Every action has one home ----
// Six families, each with its colour and icon, the same everywhere. Light cards: done in the open. Dark cards: behind the scenes.
const PAGES = {
  cash: { pic: 'money', open: ['fund', 'donor'], dark: ['deal', 'kickback'] },
  win: { pic: 'win', open: ['meeting', 'posters', 'rally', 'divert', 'comeback'], dark: ['propaganda', 'foreign', 'rig_me'] },
  people: { pic: 'people', open: ['dig', 'reveal', 'probe', 'raid', 'fan', 'check', 'endorse', 'donate', 'accuse', 'ally'], dark: ['smear', 'rig', 'frame', 'lean'] },
  city: { pic: 'city', open: ['serve', 'relief'], dark: ['exploit', 'twist', 'export'] },
  shield: { pic: 'clean', open: ['clean', 'plead'], dark: ['cover'] },
  info: { pic: 'agent', open: ['poll', 'expert'], dark: ['agent'] },
};
const FAMILY = Object.fromEntries(Object.entries(PAGES).flatMap(([k, p]) => [...p.open, ...p.dark].map(a => [a, k])));
Object.assign(FAMILY, { recruit: 'land', campaign: 'land', build: 'land', favor: 'land', block: 'land', spotlight: 'land', call_off: 'win', hush: 'shield', sorry: 'shield', deny: 'shield', sue: 'shield', bribe: 'shield', confess: 'shield', pact: 'people', invite: 'people', promise: 'people', trust: 'people', break: 'people' });
const DARK = [...Object.values(PAGES).flatMap(p => p.dark), 'hush', 'bribe'];
// Skeletons left by an action.
const hides = (a, t = 0) => { const l = G().sins[a]; return l ? l[t] ?? l[0] : 0; };
const inPress = () => G().players[G().me].press;
// What I may ever do in my position: a candidate, a deputy, the press, or in jail.
function mayDo(a) {
  const g = G(), me = g.players[g.me];
  if (me.jail) return a === 'accuse' && !me.struck;
  if (me.boss !== null) return ['fund', 'serve', 'probe', 'dig', 'reveal', 'raid', 'fan', 'smear', 'frame', 'lean'].includes(a);
  if (me.press) return ['twist', 'cover', 'endorse', 'donate', 'check'].includes(a) || a === 'comeback' && !(g.first_vote && g.round > g.first_vote);
  if (a === 'plead') return me.cell;
  if (me.cell && ['meeting', 'rally', 'ally'].includes(a)) return false;
  if (['comeback', 'accuse', 'check', 'endorse', 'donate'].includes(a)) return false;
  if (a === 'export') return g.linked;
  if (a === 'ally') return g.mode === 'rivals';
  return g.mode !== 'coop' || FAMILY[a] !== 'people' && !['agent', 'rig_me', 'exploit'].includes(a);
}
const pages = () => G().players[G().me].jail ? ['people'] : Object.keys(PAGES).filter(k => ['people', 'info'].includes(k) || [...PAGES[k].open, ...PAGES[k].dark].some(mayDo));
// Something waits there: a small mark on the button.
const calls = (g, k) => { const me = g.players[g.me]; return k === 'people' ? me.revenge.length > 0 : k === 'shield' ? !!(me.story || me.case || me.sham || me.cried === false) : k === 'city' ? g.need > 0 : false; };
// Money that a rich campaign wastes this week, if nothing more is spent.
const waste = g => Math.max(0, Math.floor((g.cash + g.budget.filter(b => b[0] !== 'habits').reduce((s, b) => s + b[1], 0) - g.reserve) * g.idle / 100));
const WASTE = 10; // worth a warning
const tile = (pic, f) => `<i class="tile f-${f}">${icon(pic)}</i>`;
const whyText = (a, t) => { const g = G(), w = whyNot(a, t); return T(w, { s: a === 'kickback' ? T('sector' + t) : '', n: w === 'donor_wait' ? a === 'donor' ? g.districts[t].rest : g.donors[t] : w === 'need_team' ? g.team : g.quiet + 1 }); };
// Actions with a choice open below their card.
const MANY = {
  donor: () => { const g = G(); return g.districts.map((d, i) => i).filter(i => g.districts[i].owner === g.me).sort((a, b) => can('donor', b) - can('donor', a) || g.gifts[b] - g.gifts[a]); },
  kickback: () => Array.from({ length: G().districts.length / G().cols }, (_, i) => i),
  deal: () => [0, 1, 2], posters: () => [0, 1, 2], relief: () => [0, 1, 2], meeting: () => [0, 1, 2], twist: () => G().strings.map((_, i) => i), ally: () => [],
};
// Votes of an opening by the company of a friend: all its floors at once.
const opening = d => d.sector === 4 ? 1 : [1, 2, 3].filter(l => l > d.level && l <= d.level + G().favor[1]).reduce((n, l) => n + l + 2, 0);
let explain = localStorage.getItem('explain') === '1';
// The one kind of card: icon, name, what it brings, what it costs, and the secrets it leaves.
function card(a, t = 0, wide = false) {
  const g = G(), me = g.players[g.me], real = a === 'rig_me' ? 'rig' : a, many = MANY[a], name = alias(a, t);
  const mine = g.orders.filter(o => o.a === real && (many || o.t === t) && (a !== 'rig' || o.t === t)), n = mine.length, list = many?.() ?? [];
  const ok = t !== null && (many ? a === 'ally' || list.some(x => can(a, a === 'meeting' ? x * g.debate.length + (g.topics[0]?.t ?? 0) : x)) : can(real, t));
  const why = ok || n ? '' : a === 'meeting' && me.meeting ? T('meeting_on', { x: hall(me.meeting[0]), n: me.meeting[1] }) : t === null ? T('need_bet') : many && !list.length ? T('no_donor') : whyText(real, a === 'meeting' ? g.topics[0]?.t ?? 0 : many ? list[0] : t);
  const v = { n: { recruit: g.recruits, campaign: g.gain[t], foreign: g.abroad, propaganda: g.reach.propaganda, dig: g.players[t]?.unknown, reveal: g.players[t]?.echo?.[0], raid: g.players[t]?.odds?.[+(bet(a, g.players[t]) === 'bet_judge')], build: (g.districts[t]?.level ?? 0) + 3, favor: g.districts[t] && Math.min(g.favor[1], 3 - g.districts[t].level), clean: g.pay_back[0] }[a], v: a === 'favor' ? opening(g.districts[t]) : 0, k: a === 'clean' ? g.pay_back[1] : g.floor, w: g.pay_back[2], x: t === null ? '' : T('theme' + t) };
  const long = a === 'ally' ? '' : T(a === 'serve' && !g.need ? 'serve_y' : name + '_x', v), short = a === 'ally' ? T('g_ally', { x: g.players[t].common.length }) : T(a === 'serve' && !g.need ? 'g_serve_y' : a === 'lean' && g.players[t]?.share != null ? g.players[t].share ? 'g_lean_yes' : 'g_lean_no' : a === 'fan' && ok && !g.players[t].advice.some(x => x[1] === 'fan') ? 'g_fan_no' : 'g_' + name, v);
  const costs = many && list.length ? list.map(x => cost(a, a === 'meeting' ? x * g.debate.length : x)) : [], from = Math.min(...costs), pay = many ? from : t === null ? 0 : SITES.includes(a) && g.districts[t].level > 2 || ['dig', 'probe'].includes(a) && owed(t) ? 0 : cost(real, t), hs = many && a !== 'ally' ? list.map(x => hides(real, x)) : [hides(real, t ?? 0)], h = Math.min(...hs);
  const open_ = open.sub === a, act = many ? `sub:${a}` : ok ? `act:${real}:${t}` : n ? `drop:${g.orders.indexOf(mine[0])}` : '';
  return `<div class="card3 c-${a} f-${FAMILY[a]} ${n ? 'on' : ''} ${ok || n ? '' : 'no'} ${open_ ? 'open' : ''} ${wide ? 'wide' : ''}"><button data-do="${act || 'none'}" title="${long.replace(/<[^>]*>/g, '')}" ${act ? '' : 'disabled'} ${many ? `aria-expanded="${open_}"` : ''}>
    ${tile(a === 'ally' ? 'pact' : alias(real, t), FAMILY[a])}<span><b>${a === 'lean' ? label(a, t) : T(name)}</b>${why ? `<small class="why">${why}</small>` : ''}${explain || !why ? `<small>${explain ? long || short : short}</small>` : ''}${a === 'clean' ? cleaned() : ''}</span>
    <em>${!n && ok && FAMILY[a] === 'people' && nextBlow(g, t) === a ? `<u class="best">★ ${T('advised')}</u>` : ''}${n ? `<u class="yes">✓${n > 1 ? ` ×${n}` : ''}</u>` : ''}${pay > 0 && pay < 1e6 ? `<u class="gold">${from !== Math.max(...costs) && costs.length ? T('from') + ' ' : ''}${usd(pay)}</u>` : pay === 0 && ok && ['dig', 'probe', ...SITES].includes(a) ? `<u class="free">${T('duel_free')}</u>` : ''}${h && isFinite(h) ? `<u class="sin">${h < Math.max(...hs) ? T('from') + ' ' : ''}+${h}${icon('secrets')}</u>` : ''}${many ? `<u class="arrow">${open_ ? '▴' : '▾'}</u>` : ''}</em></button>${n && ok && !many ? `<button class="less" data-do="drop:${g.orders.indexOf(mine[0])}" aria-label="${T('remove')} ${T(a)}">−</button>` : ''}</div>${open_ ? `<div class="sub">${subPanel(a, t, list)}</div>` : ''}`;
}
// The attacker and their team can be looked into for free.
const lead = p => G().players[p].boss ?? p, owed = t => G().players[G().me].revenge.some(p => lead(p) === lead(t));
const cards = (list, t = 0) => `<div class="cards">${list.map((a, i) => card(a, a === 'rig_me' ? G().me : a === 'divert' ? G().players[G().me].bet : t, list.length % 2 && i === list.length - 1)).join('')}</div>`;
// The choices of one action.
function subPanel(a, t, list) {
  const g = G(), me = g.players[g.me];
  if (a === 'meeting') return me.meeting ? `<p class="cityline nice">${T('meeting_on', { x: hall(me.meeting[0]), n: me.meeting[1] })} <b class="f${me.meeting[2]}">${T('crowd' + me.meeting[2])}</b></p>` + action('call_off', 0) : meetingBox();
  if (a === 'ally') { const p = g.players[t]; return `<p class="soft">${T(p.common.length ? 'common' : 'no_common')} ${p.common.length ? `<b>${p.common.map(i => T('theme' + i)).join(', ')}</b>.` : T('no_common_x')} ${T('ask_x', { n: g.desk.agree, k: g.desk.refuse })}</p>` + ['trust', 'promise', 'invite', 'pact'].map(x => action(x, t)).join(''); }
  return choices(a, list);
}
// The two halves of a page.
function halves(k, t = 0, only = () => true) {
  const p = PAGES[k], light = p.open.filter(a => mayDo(a) && only(a)), dark = p.dark.filter(a => mayDo(a) && only(a)), heat = G().players[G().me].heat;
  return (light.length ? `<section class="light"><h3>${icon('sun')} ${T('openly')}</h3>${cards(light, t)}</section>` : '')
    + (dark.length ? `<section class="dark"><h3>${icon('secrets')} ${T('hidden')}<small>${inPress() ? '' : `${T('heat')} ${heat[0]} / 100`}</small></h3>${cards(dark, t)}</section>` : '');
}
const gauge = (name, n, cls, note = '') => `<div class="gauge"><span>${name}</span><i><i class="${cls}" style="width:${Math.max(0, Math.min(100, n))}%"></i></i><b>${n} %</b>${note ? `<small>${note}</small>` : ''}</div>`;
// Actions left this week, as dots.
const left = g => { const all = g.max + g.players[g.me].revenge.length, used = g.orders.filter(o => !FREE.includes(o.a)).length; return `<span class="dots" aria-label="${T('actions_left', { n: all - used })}">${Array.from({ length: all }, (_, i) => `<i class="${i < used ? 'used' : ''}"></i>`).join('')}</span>`; };
function pageSheet(g, k) {
  const me = g.players[g.me], cand = !me.press;
  const top = `<div class="pagetop"><nav class="tabs">${pages().map(x => `<button data-do="page:${x}" class="f-${x} ${x === k ? 'on' : ''}" aria-label="${T('page_' + x)}">${icon(PAGES[x].pic)}${calls(g, x) ? '<s></s>' : ''}</button>`).join('')}</nav>
    <div class="head page f-${k}">${tile(PAGES[k].pic, k)}<div><h2>${T('page_' + k)}</h2><p class="soft">${T('page_' + k + '_x')}</p></div>${left(g)}${btn('explain', '?', `x ${explain ? 'on' : ''}" aria-pressed="${explain}" title="${T('explain')}" aria-label="${T('explain')}`)}${btn('close', '✕', 'x" aria-label="' + T('close'))}</div></div>`
    + (S.table.phase === 'plan' && planFull() ? `<p class="why">${T('plan_full')}</p>` : '');
  return top + `<div class="body f-${k}">${PAGE[k](g, me, cand)}</div>`;
}
const PAGE = {
  cash: (g, me, cand) => (cand && waste(g) >= WASTE ? `<p class="cityline hot"><b>${T('leak_x', { n: usd(waste(g)), r: g.reserve })}</b></p>` : '') + (cand ? `<p class="fact">${T('budget')} <b>${usd(g.budget.reduce((s, b) => s + b[1], 0), 1)}</b><br><small>${g.budget.filter(b => b[1]).map(([w, n]) => `${T('w_' + w)} ${usd(n, 1)}`).join(', ')}</small></p>${explain || g.cash > g.reserve && waste(g) < WASTE ? `<p class="soft">${T('habits_x', { n: g.reserve, k: g.idle })}</p>` : ''}` : '') + halves('cash'),
  win(g, me, cand) {
    const why = {};
    g.crew_why.forEach(([k, n]) => { why[k] = (why[k] ?? 0) + n; });
    return (cand ? `<p class="fact">${T('crew_now', { n: me.crew, k: g.reach.crew, p: Math.floor(me.crew / g.per_pay) })}</p>${me.crew ? `<details><summary>${T('crew_where').replace(/ ?:$/, '')}</summary><p>${g.districts.map((d, i) => [d.inf[g.me], i]).filter(x => x[0]).sort((a, b) => b[0] - a[0]).map(([n, i]) => `${place(i)} <b>${n}</b>`).join(', ')}</p>${Object.keys(why).length ? `<p>${T('crew_last')} : ${Object.entries(why).map(([k, n]) => `${T('crew_' + k)} ${n < 0 ? '−' : '+'}${Math.abs(n)}`).join(', ')}</p>` : ''}</details>` : ''}${explain ? `<p class="soft">${T('win_help', { n: Math.round(100 * g.undecided / g.electors) })}</p>` : ''}` : '') + halves('win');
  },
  // Everybody else, one card each: those who just attacked me come first, and one card is open.
  people(g, me) {
    const i = open.p ?? quarry(g), wounds = myWounds(g), hidden = wounds.filter(d => d.p === null);
    const hot = p => (g.players[p].jail ? -9000 : g.players[p].press ? -5000 : 0) + me.revenge.includes(p) * 1000 + !!seat(g.players[p]) * 500 + wounds.filter(d => d.p === p).length * 10;
    return (me.revenge.length ? `<p class="cityline nice">${T('riposte', { p: me.revenge.map(who).join(', '), n: me.revenge.length })}</p>` : '')
      + g.players.map((p, k) => k).filter(k => k !== g.me).sort((a, b) => hot(b) - hot(a) || g.players[b].votes - g.players[a].votes).map(p => personCard(g, p, p === i)).join('')
      + (hidden.length ? `<p class="fact"><b>${T('nobody_known')}</b> : ${blows(hidden)}. ${g.agent || !mayDo('agent') ? '' : `<button class="link" data-do="page:info">${T('agent')} ›</button>`}</p>` : '');
  },
  city: (g, me) => gauge(T('city'), 10 * g.city, { low: 'low', half: 'half' }[cityMood(g)] || 'good', T('mood_' + (cityMood(g) || 'good'))) + (g.need ? `<p class="cityline hot"><b>${T(g.event)}.</b> ${T('need', { n: g.need, k: Math.ceil(g.need / 2) })}</p>` : '')
    + halves('city') + `<details ${explain ? 'open' : ''}><summary>${T('how_health')}</summary><p>${T('city_help')}</p><dl>${T('city_tips').map(([a, b]) => `<div><dt><b>${a}</b></dt><dd>${b}</dd></div>`).join('')}</dl></details>`,
  shield: (g, me, cand) => shamButton(g, me) + (me.story ? btn('story', `${icon('fan')} ${T(lied(me) ? 'lie_planned' : 'story_planned')} : <b>${T(g.orders.find(o => ANSWERS.includes(o.a))?.a ?? 'ignore')}</b>`, 'mystory') : '') + (me.case ? btn('case', `${icon('fan')} <b>${T('case_title')}</b>`, 'mystory') : '')
    + (cand && g.mode !== 'coop' ? gauge(T('faith'), me.faith, mood(me.faith), pull(me)) + gauge(T('honesty'), me.honesty, mood(me.honesty), T('honesty_x')) : '') + (me.secrets && !me.case ? danger(g) : '') + (cand ? stakes(me) : '')
    + btn('box', `<i class="tile f-shield">${icon('secrets')}</i><span><b>${T('box')}</b><br><small>${T('box_open')}</small></span>`, 'mystory f-shield') + `<div class="fact closet"><b>${icon('secrets')} ${T('closet')} : ${closet(me)}</b><p class="soft">${T('closet_x')}</p><b>${T('my_secrets')} : ${me.secrets}</b> ${me.secrets ? '' : `${T('no_secret')}<br>`}${myDirt(g, me.dirt)}${me.secrets ? `<p class="soft">${T('my_secrets_x')}</p>` : ''}${me.bones.length && cand ? `<b>${T('my_bones')} : ${me.bones.length}</b><ul>${me.bones.map(b => `<li>${T('bone' + b)} <span class="soft">(${clash(b).map(x => T('theme' + x)).join(', ')})</span> <span class="down">−${g.bone[bulk(b)][1]}</span> ${icon('votes')}</li>`).join('')}</ul>` : ''}</div>` + halves('shield')
    + (me.record ? `<p class="cityline hot">${T('record', { n: me.record })}</p>` : '') + me.scars.map(([p, w]) => `<p class="cityline hot">${T(p === null ? 'scar_nobody' : 'scar', { p: p === null ? '' : who(p), n: w })}</p>`).join(''),
  info: (g, me) => `<div class="links">${[['voters', 'votes'], ['board', 'win'], ['themes', 'divert']].map(([k, pic]) => btn(k, `${icon(pic)} ${T(k === 'themes' ? 'talk' : k)}`)).join('')}</div>` + halves('info')
    + (g.expert ? `<p class="cityline nice">${T('expert_on', { n: g.expert })} ${T(g.boom === null ? 'boom_none' : 'boom_next', { x: g.boom === null ? '' : `<b>${T('theme' + g.boom)}</b>` })}</p>` : '')
    + (g.mode === 'coop' ? '' : `<h3>${T('plots_title')}</h3>` + (g.agent ? `<p class="soft">${T('agent_on', { n: g.agent })}</p><div class="lines plotlist">${g.plots.map(d => plotLine(g, d)).join('') || `<p>${T('no_plot')}</p>`}</div>` : `<p>${T('plotting', { n: g.plotting })}</p>`) + (explain ? `<p class="soft">${T('plots_x')}</p>` : '')
      + `<details><summary>${T('deeds_title')} : ${g.deeds.length}</summary><div class="lines plotlist">${g.deeds.map(d => plotLine(g, d)).join('') || `<p>${T('no_deed')}</p>`}</div></details>`),
};
// Who is with the police or the judge: one tap leads to the bribe.
const seat = p => p.bench && !p.jail && !p.struck ? (p.bench[0] === 3 ? 'judge' : 'raid') : '';
const badge = i => { const k = seat(G().players[i]); return k ? `<button class="bench ${k}" data-do="bench:${i}">${icon(k)}<span><b>${T('court' + (k === 'judge' ? 3 : 2))}</b>${can('lean', i) ? `<small>${T('bribe_go')} ›</small>` : G().orders.some(o => o.a === 'lean' && o.t === i) ? `<small>${T('bribe_done')} ✓</small>` : ''}</span></button>` : ''; };
// One person: what I know, then what I can do.
function personCard(g, i, on) {
  const p = g.players[i], me = g.players[g.me], by = myWounds(g).filter(d => d.p === i), mine = myHits(g, i), kinds = new Set(g.orders.filter(o => o.t === i && KIND[o.a]).map(o => KIND[o.a])).size, best = p.advice.find(x => x[1] !== 'combo' && (!x[0] || can(x[0], i) || g.orders.some(o => o.a === x[0] && o.t === i)));
  const foe = !p.jail && g.mode !== 'coop' && !(g.mode === 'teams' && p.team === me.team) && i !== me.boss && p.boss !== (me.boss ?? g.me);
  const state = p.boss !== null ? T('deputy', { p: esc(pname(p.boss)) }) : p.struck ? T('struck') : p.jail ? T('jail') : p.press ? T('press') : `${p.exact ? '' : '≈'}${p.votes} ${T(p.votes === 1 ? 'vote' : 'votes')}${p.cell ? `, ${T('cell').toLowerCase()}` : ''}`;
  const only = a => p.jail ? false : a === 'ally' ? !p.press : ['endorse', 'donate'].includes(a) ? !p.press : a === 'accuse' ? true : p.press ? ['probe', 'raid', 'lean'].includes(a) && foe && (!me.press || me.boss !== null) : foe;
  return `<div class="foe ${on ? 'on' : ''}"><button class="rival" data-do="prey:${i}" aria-expanded="${on}">${portrait(p.look, i, p.press)}<span><b>${esc(p.name)}</b><small>${state}</small></span>${by.length ? `<em>${T('duel_hit', { n: by.length })}</em>` : ''}</button>${badge(i)}`
    + (!on ? '' : (foe && p.boss !== null ? `<p class="cityline">${icon('raid')} ${T('deputy_fall', { p: `<b>${esc(pname(p.boss))}</b>`, n: g.stain })}</p>` : '') + (p.press ? '' : `<p class="facts"><span>${T('faith')} <b>${p.faith} %</b></span><span class="${p.honesty < 65 ? 'hot' : ''}">${T('honesty')} <b>${p.honesty} %</b></span>${p.crew ? `<span>${icon('crew')} <b>${p.crew}</b></span>` : ''}${p.smell === null || p.jail || p.bench ? '' : `<span class="${p.smell > 1 ? 'hot' : ''}">${T('smell' + p.smell)}</span>`}</p>`)
      + (p.fickle ? `<p class="cityline hot">${T('fickle_x', { n: p.fickle })}</p>` : '')
      + (p.doubts.length ? `<p class="cityline hot">${T('doubts_of')} ${p.doubts.map(d => `<b>${T('theme' + d[0])}</b> (${T(d[2])}, ${T('doubt_until', { n: d[1] })})`).join(', ')}</p>` : '')
      + (p.themes.length ? chips(p.themes) : '') + (p.boss === g.me ? teamCard(i) : '') + (p.ally === null || p.press ? '' : truceLine(g, i)) + (can('break', i) || g.orders.some(o => o.a === 'break' && o.t === i) ? action('break', i) : '') + backers(g, i)
      + (p.file ? `<div class="file"><b>${icon('probe')} ${T('file')}</b>${found(g, p.file)}${court(p)}${trail(p)}</div>` : p.trail?.length ? `<div class="file">${court(p)}${trail(p)}</div>` : '')
      + (best && foe ? `<p class="tip"><b>${T('duel_best')} :</b> ${best[0] ? `<b>${label(best[0], i)}.</b> ` : ''}${T('adv_' + best[1])}</p>` : '')
      + (me.waiting && !p.press && me.press && me.boss === null ? action('pact', i) : '') + halves('people', i, only)
      + (kinds ? `<p class="cityline hot"><b>${T('duel_kinds', { n: kinds, k: 2 ** Math.min(3, kinds - 1) })}</b> ${kinds < 4 ? T('duel_more', { k: 2 ** Math.min(3, kinds) }) : ''}</p>` : '')
      + (by.length + mine.length ? `<details><summary>${T('duel_history')}</summary>${by.length ? `<p><b>${T('duel_in')}</b> : ${blows(by)}</p>` : ''}${mine.length ? `<p><b>${T('duel_out')}</b> : ${blows(mine)}</p>` : ''}</details>` : '')) + '</div>';
}
// A deputy suggests an attack: the candidate decides.
const ideaBox = (g, p) => { const x = g.players[p].idea; return x && !S.table.human[p] ? `<div class="idea">${portrait(g.players[p].look, p)}<div><b>${esc(pname(p))}</b> : ${T(DISTRICT.includes(x.a) ? 'idea_' + x.a : 'idea', { a: label(x.a, x.t), t: DISTRICT.includes(x.a) ? place(x.t) : who(x.t) })}<span>${btn(`idea:${p}:1`, T('yes'), x.yes === true ? 'go' : '')}${btn(`idea:${p}:0`, T('no'), x.yes === false ? 'on' : '')}</span></div></div>` : ''; };
const SITES = ['build', 'favor'], DISTRICT = ['recruit', 'campaign', ...SITES, 'block', 'spotlight'], PERSON = ['probe', 'pact', 'invite', 'promise', 'trust', 'check', 'endorse', 'smear', 'frame', 'raid', 'fan', 'rig', 'dig', 'reveal', 'accuse', 'donate', 'lean', 'break'];
// Answers to a scandal; only silence takes an action.
const PLEAS = ['bribe', 'confess'];
const ANSWERS = ['hush', 'sorry', 'deny', 'sue'], FREE = [...ANSWERS.slice(1), ...PLEAS, 'call_off', 'break'], ATTACKS = ['probe', 'smear', 'frame', 'raid', 'fan', 'check', 'rig', 'dig', 'reveal', 'lean'];
// A meeting is a hall and a theme in one number.
const hall = c => `${T('hall' + Math.floor(c / G().debate.length))}, ${T('theme' + c % G().debate.length)}`;
const target = o => DISTRICT.includes(o.a) ? place(o.t) : PERSON.includes(o.a) ? esc(pname(o.t)) : o.a === 'twist' ? T(G().strings[o.t]) : o.a === 'divert' ? T('theme' + o.t) : o.a === 'meeting' ? hall(o.t) : ['posters', 'relief'].includes(o.a) ? T('budget' + o.t) : o.a === 'deal' ? usd(G().deals[o.t], 1) : o.a === 'donor' ? place(o.t) : o.a === 'kickback' ? T('firm' + o.t) : '';
const ONCE = ['relief', 'posters', 'propaganda', 'foreign', 'meeting', 'kickback', 'rally', 'poll', 'divert', 'rig', 'raid', 'exploit', 'endorse', 'donate', 'comeback', 'clean'];
const can = (a, t) => G().can.some(c => c[0] === a && c[1] === t);
const cost = (a, t) => [G().price[a] ?? 0].flat()[!Array.isArray(G().price[a]) ? 0 : a === 'meeting' ? Math.floor(t / G().debate.length) : t];
const price = (a, t) => cost(a, t) ? `<span class="price">${usd(cost(a, t))}</span>` : '';
// Led by the one we cooperate with.
const friendly = d => { const g = G(), my = g.players[g.me].boss ?? g.me; return g.districts[d].owner !== null && g.districts[d].owner === g.players[my].ally; };
const first = (a, t) => {
  const g = G(), p = PERSON.includes(a) && g.players[t];
  return p && ['probe', 'raid', 'fan', 'check', 'reveal'].includes(a) && g.players[g.players[g.me].boss ?? g.me].ally === t ? 'partner' : p && g.orders.some(o => o.a === a && o.t === t) ? 'already' : p && p.taken.some(x => x[0] === a) ? 'taken_' + p.taken.find(x => x[0] === a)[1] : a === 'dig' && !p.unknown ? 'no_bone' : a === 'reveal' && !p.held.length && !p.fresh ? 'need_find' : a === 'fan' && !p.hot ? 'need_hot' : a === 'raid' && p.shaky && !p.proof && p.bench[0] === 3 ? 'at_judge' : a === 'raid' && !bet(a, p) && (!p.proof || p.bench?.[0] === 3 && !p.charge) ? p.bench ? 'need_proof' + p.bench[0] : 'need_proof' : a === 'lean' && G().players[G().me].case ? 'own_case' : a === 'lean' && !p.bench ? 'need_case' : a === 'lean' && p.bench[1] >= p.bench[0] - 1 ? 'bought'
    : SITES.includes(a) && g.districts[t].level > 2 ? 'built_max' : SITES.includes(a) && g.orders.some(o => SITES.includes(o.a) && o.t === t) ? 'one_site' : ['recruit', 'campaign'].includes(a) && friendly(t) ? 'ally_land' : a === 'campaign' && team(t) < g.team ? 'need_team' : '';
};
const planFull = () => G().orders.filter(o => !FREE.includes(o.a)).length >= G().max + G().players[G().me].revenge.length;
// What must come first is said before anything else.
const whyNot = (a, t) => first(a, t) || (a === 'twist' && !G().orders.some(o => o.a === a) && !planFull() && cost(a, t) <= G().cash ? !G().next ? 'no_next' : G().next === G().strings[t] ? 'next_already' : 'quiet_two' : a === 'twist' && G().orders.some(o => o.a === a) ? 'once' : a === 'relief' && !G().need && G().city > 9 ? 'relief_full' : a === 'relief' && t && !G().need && G().relief[t - 1] >= 100 - 10 * G().city ? 'relief_enough' : a === 'meeting' && G().players[G().me].meeting ? 'booked' : a === 'meeting' && G().round + G().halls[Math.floor(t / G().debate.length)][0] > G().rounds ? 'too_late' : a === 'expert' && G().expert > 1 || a === 'agent' && G().agent > 1 ? 'hired' : a === 'kickback' && !G().districts.some(d => d.sector === t && d.owner === G().me) ? 'need_sector' : a === 'donor' && G().districts[t].rest > G().round || a === 'kickback' && G().donors[t] > G().round ? 'donor_wait' : a === 'cover' && !G().players[G().me].secrets ? 'no_secret' : a === 'cover' && G().players[G().me].case ? 'too_late_case' : a === 'cover' && !G().players[G().me].heat[0] ? 'no_heat' : a === 'cover' && G().orders.some(o => o.a === a) ? 'once' : a === 'clean' && G().players[G().me].case ? 'too_late_case' : planFull() ? 'plan_full' : a === 'comeback' && G().players[G().me].cred < 5 ? 'need_cred' : a === 'comeback' && G().first_vote && G().round > G().first_vote ? 'too_late_run' : a === 'clean' && G().orders.filter(o => o.a === a).length > 2 ? 'clean_max' : a === 'clean' && G().orders.some(o => o.a === a) && cost(a, t) <= G().cash ? 'clean_none' : G().round <= G().quiet && ATTACKS.includes(a) && t !== G().me ? 'quiet' : ['pact', 'invite', 'promise', 'trust'].includes(a) ? 'cannot_join' : ['smear', 'frame'].includes(a) && G().players[t].trusted ? 'trusted' : ONCE.includes(a) && G().orders.some(o => o.a === a) ? 'once' : DISTRICT.includes(a) && !SITES.includes(a) && G().orders.some(o => o.a === a && o.t === t) ? 'once' : cost(a, t) > G().cash ? 'too_poor' : SITES.includes(a) ? 'must_lead' : a === 'raid' ? 'need_works' : a === 'exploit' && !G().need ? 'need_crisis' : 'cannot');

// Activists of my team in a district.
const team = d => G().districts[d].inf[G().players[G().me].boss ?? G().me];
// An amount always has its unit: 3$ in French, $3 in English.
const usd = (n, sign) => (n < 0 ? '−' : sign && n ? '+' : '') + (lang ? `${Math.abs(n)}$` : `$${Math.abs(n)}`);
const plus = n => (n < 0 ? '−' : '+') + Math.abs(n);
// Everybody who shares the first place in a district; the current leader comes first.
const leaders = d => {
  const all = d.share, top = Math.max(...all);
  return top >= G().leader * 10 ? all.map((v, i) => [v, i === d.inf.length ? 255 : i]).filter(x => x[0] === top).map(x => x[1]).sort((a, b) => (b === d.owner) - (a === d.owner)) : [];
};
function drawMap(g, night) {
  const cols = g.cols, rows = g.districts.length / cols, phone = innerWidth <= 760;
  // A big city: larger names on a computer, a map to slide on a phone.
  const wide = phone && cols + rows > 8, zoom = phone ? 1 : Math.max(1, Math.min(1.3, (cols + rows) / 8.5)), side = phone ? 40 : cols > 6 ? 330 : rows > 5 ? 170 : rows > 3 ? 105 : 70;
  $('map').style.width = wide ? `${20 * (cols + rows)}%` : '';
  if (wide && !$('ground').dataset.seen) { $('ground').dataset.seen = 1; requestAnimationFrame(() => { $('ground').scrollLeft = ($('ground').scrollWidth - innerWidth) / 2; }); }
  $('map').setAttribute('preserveAspectRatio', phone ? 'xMidYMax' : 'xMidYMid');
  $('map').setAttribute('viewBox', `${-rows * TW - side} -120 ${(cols + rows) * TW + side * 1.4} ${(cols + rows) * TH + 160}`);
  let labels = '', marks = '', zones = '';
  const tiles = g.districts.map((d, i) => {
    const x = i % cols, y = d.sector, [a, b] = iso(x + .74, y + .74), n = place(i);
    const mine = g.orders.filter(o => DISTRICT.includes(o.a) && o.t === i), first = leaders(d), tie = first.length > 1;
    const small = innerWidth <= 760, font = (small ? 30 : 17) * zoom, w = Math.min(250, n.length * (small ? 15.5 : 9.4) * zoom + 22), h = (small ? 40 : 26) * zoom;
    if (x === 0) { const z = iso(-.06, y + .62); zones += `<text class="zone" x="${z[0] - 14}" y="${z[1] - 6}" style="font-size:${21 * zoom}px">${T('sector' + y)}</text>`; }
    // A tie shows the colours of everybody concerned.
    if (tie) labels += `<linearGradient id="tie${i}">${first.map((p, k) => `<stop offset="${k / first.length}" stop-color="${color(p)}"/><stop offset="${(k + 1) / first.length}" stop-color="${color(p)}"/>`).join('')}</linearGradient>`;
    labels += `<g pointer-events="none"><rect x="${a - w / 2}" y="${b - h / 2}" width="${w}" height="${h}" rx="${h / 2}" fill="${tie || d.owner === null ? '#fffdf8' : color(d.owner)}" stroke="${tie ? `url(#tie${i})` : '#fffdf8'}" stroke-width="${tie ? small ? 7 : 5 : 2}"/>
      <text x="${a}" y="${b + font * .34}" ${n.length * font * .5 > w - 14 ? `textLength="${w - 16}" lengthAdjust="spacingAndGlyphs"` : ''} style="font-size:${font}px;fill:${tie || d.owner === null || ink(d.owner)}">${n}</text>`;
    // My activists there: people and their number, just above the name.
    const people = team(i);
    if (people) { const k = small ? 1.45 : zoom, W = (30 + 10 * `${people}`.length) * k, H = 21 * k, y0 = b - h / 2 - H + 3; labels += `<g class="crewmark"><rect x="${a - W / 2}" y="${y0}" width="${W}" height="${H}" rx="${H / 2}" fill="#fffdf8" stroke="${color(g.players[g.me].boss ?? g.me)}" stroke-width="2.5"/><g transform="translate(${a - W / 2 + 6 * k} ${y0 + 3 * k}) scale(${.62 * k})" fill="none" stroke="#22262e" stroke-width="2.6">${ICONS.crew}</g><text x="${a + 9 * k}" y="${y0 + 15.5 * k}" style="font-size:${15 * k}px;fill:#22262e">${people}</text></g>`; }
    // Meridian is coming: a badge on the label, so that it never covers another district.
    if (g.corp.targets.includes(i)) { const r = small ? 19 : 12, p = a - w / 2 - r + 3; labels += `<g class="corpmark"><rect x="${p - r}" y="${b - r}" width="${2 * r}" height="${2 * r}" rx="5" fill="${CORP_COLOR}" stroke="#fff" stroke-width="2.5"/><text x="${p}" y="${b + r * .5}" style="fill:#fff;font-size:${r * 1.4}px">M</text></g>`; }
    if (g.ally_orders?.some(o => DISTRICT.includes(o.a) && o.t === i)) labels += `<circle cx="${a + w / 2}" cy="${b - h / 2}" r="${small ? 13 : 9}" fill="${color(g.players[g.me].boss ?? g.me)}" stroke="#fff" stroke-width="3"/>`;
    mine.forEach((o, k) => { marks += `<g class="mark" pointer-events="none" transform="translate(${a - mine.length * 17 + k * 34 + 3} ${b + h / 2 - (zoom > 1 ? 6 : 2)})"><circle cx="14" cy="14" r="15" fill="#fbe3d6" stroke="#d63d32" stroke-width="2.5"/><g transform="translate(4 4) scale(.84)" fill="none" stroke="#22262e" stroke-width="2.4">${ICONS[o.a]}</g></g>`; });
    labels += '</g>';
    return `<g class="d" data-do="d:${i}" tabindex="0" role="button" aria-label="${n}">${districtArt(d, i, cols, night, tie ? first.map(color) : [])}</g>`;
  }).join('');
  put('map', zones + tiles + labels + marks);
}

// ---- Sheet ----
function action(a, t) {
  const g = G(), ok = can(a, t), me = a === 'rig' && t === g.me ? '_me' : '';
  const text = a === 'serve' && !g.need ? 'serve_y' : a === 'break' && (g.players[t].boss === g.me || g.players[g.me].boss === t) ? 'break_team_x' : alias(a, t) + me + '_x';
  const n = { recruit: g.recruits, campaign: g.gain[t], foreign: g.abroad, propaganda: g.reach.propaganda, dig: g.players[t]?.unknown, reveal: g.players[t]?.echo?.[0], raid: g.players[t]?.odds?.[+(bet(a, g.players[t]) === 'bet_judge')], build: (g.districts[t]?.level ?? 0) + 3, clean: g.pay_back[0], promise: g.desk.due, trust: g.desk.due, break: g.players[t]?.part }[a];
  const why = ok ? '' : whyNot(a, t);
  return `<button class="act" data-do="act:${a}:${t}" ${ok ? '' : 'disabled'}>${icon(a)}<span>${T(alias(a, t) + me)}<small>${T(text, { n, k: ['promise', 'trust'].includes(a) ? g.desk.support : a === 'break' ? g.desk.word : a === 'clean' ? g.pay_back[1] : g.floor, r: a === 'pact' ? g.rates[t][0] : '' })}</small>${ok || why === 'plan_full' ? '' : `<small class="why">${T(why, { n: why === 'need_team' ? g.team : g.quiet + 1 })}</small>`}</span>${price(a, t)}</button>`;
}
// The donors of a district: the bigger the buildings, the bigger the donors.
const donor = (t, l = G().districts[t].level) => (lang ? DONORS_FR : DONORS)[G().districts[t].sector][t % G().cols % 6][Math.min(l, 2)];
const spoils = t => G().districts[t].level >= G().big && G().players[G().me].themes.includes(G().gift[G().districts[t].sector]);
const nextDonor = t => { const l = G().districts[t].level; return l < 3 ? `<br><span class="soft">${T('next_donor', { x: l < 2 ? donor(t, l + 1) : donor(t), n: G().next_gifts[l + 1] })}</span>` : ''; };
// One action with several choices: explained once, then one small button per choice.
// What a gift repairs: never more than what is broken.
const relief = (g, t) => { const n = Math.min(g.relief[t], 100 - 10 * g.city); return `${n > 0 ? `${T('relief_gain', { n })}, ${T('relief_faith', { n: g.praise[t] })}, +${g.thanks * n / 10} ${icon('votes')}` : T('relief_full')}<br>${g.need ? ` ${T('relief_help', { k: g.rescue * (t + 1) })}<br>` : ''}${usd(-cost('relief', t))}`; };
const planned = (a, t) => G().orders.some(o => o.a === a && o.t === t);
// One choice: tap to plan it, tap again to remove it.
const option = (a, t, ok, html) => { const k = G().orders.findIndex(o => o.a === a && o.t === t); return `<button data-do="${k < 0 ? `act:${a}:${t}` : `drop:${k}`}" class="${k < 0 ? '' : 'on'}" ${ok || k >= 0 ? '' : 'disabled'}>${html}</button>`; };
function choices(a, list) {
  const g = G(), all = list.map(t => {
    const ok = can(a, t), why = ok ? '' : whyNot(a, t);
    const name = a === 'deal' ? T('deal' + t) : a === 'donor' ? donor(t) : target({ a, t });
    const gain = a === 'twist' ? T(g.strings[t] + '_x') : a === 'relief' ? relief(g, t) : a === 'posters' ? `+${g.reach.posters[t]} ${icon('votes')} ${usd(-cost(a, t))}` : a === 'kickback' || a === 'deal' ? `${usd(a === 'deal' ? g.deals[t] : g.firms[t], 1)} +${hides(a, t)} ${icon('secrets')}` : `${place(t)}: ${usd(g.gifts[t], 1)}${spoils(t) ? `<br><em class="f0">${T('gift_doubt', { x: T('theme' + g.gift[g.districts[t].sector]), n: g.doubt })}</em>` : ''}${nextDonor(t)}`;
    return `${option(a, t, ok, `<b>${name}</b><small>${ok || why === 'plan_full' || planned(a, t) ? gain : whyText(a, t)}</small>`)}`;
  });
  return `<div class="choices"><p class="soft">${T(a + '_x')}</p><div class="in${['donor', 'twist', 'kickback'].includes(a) ? 2 : 3}">${all.join('')}</div></div>`;
}
// A meeting: first the theme, then the hall.
function meetingBox() {
  const g = G(), mine = g.topics, best = [...mine].sort((a, b) => a.risk - b.risk || g.debate[b.t] - g.debate[a.t])[0];
  const now = mine.find(x => x.t === open.topic) ?? mine.find(x => g.orders.some(o => o.a === 'meeting' && o.t % g.debate.length === x.t)) ?? best;
  if (!now) return '';
  const w = now.why ? `<b>${T(now.why)}</b>` : '';
  return `<div class="choices"><p class="soft">${T('meeting_x')}</p>
    <div class="in3 topics">${mine.map(x => `<button data-do="topic:${x.t}" class="${x === now ? 'on' : ''}"><b>${x.risk ? '⚠ ' : ''}${T('theme' + x.t)}</b><small>${g.debate[x.t]}/5</small></button>`).join('')}</div>
    ${now.risk ? `<p class="cityline hot">${T(now.risk === 2 ? 'joke' : 'risky', { w, k: g.caught })}</p>` : ''}
    <div class="in3">${g.halls.map(([weeks, votes], h) => { const t = h * g.debate.length + now.t, ok = can('meeting', t), why = ok ? '' : whyNot('meeting', t), f = now.halls[h];
      return option('meeting', t, ok, `<b>${T('hall' + h)}</b><small>${ok || why === 'plan_full' || planned('meeting', t) ? `+${votes} ${icon('votes')} ${usd(-cost('meeting', t))}<br>${T('in_weeks', { n: weeks })}<br><em class="f${f}">${T('crowd' + f)}</em>` : T(why)}</small>`); }).join('')}</div></div>`;
}
const teamCard = i => {
  const g = G(), p = g.players[i];
  return ideaBox(g, i) + `<p class="cityline nice"><b>${T('my_deputy')}</b> : ${T('my_deputy_x')}</p><p>${T('treasury')} : <b>${usd(p.money)}</b></p>`;
};
// What each deputy brought this week, in plain sight.
function teamReport(g) {
  const lead = g.players[g.me].boss ?? g.me, who_ = [...new Set(g.aid.map(a => a.p))], plus = (n, k) => n ? ` <b class="${n > 0 ? 'up' : 'down'}">${n > 0 ? '+' : '−'}${Math.abs(n)}</b> ${icon(k)}` : '';
  const on = a => a.what === 'campaign' ? ` ${place(a.t)}` : ['fan', 'probe', 'smear', 'frame', 'raid', 'dig', 'reveal', 'lean', 'judge'].includes(a.what) ? ` (${esc(pname(a.t))})` : '';
  return who_.length ? `<div class="team"><h2>${lead === g.me ? T('team_title') : T('team_boss', { p: esc(pname(lead)) })}</h2>${who_.map(p => {
    const list = g.aid.filter(a => a.p === p), all = k => list.reduce((s, a) => s + a[k], 0);
    return `<div>${portrait(g.players[p].look, p)}<span><b>${esc(pname(p))}</b>${plus(all('votes'), 'votes')}${all('money') ? ` <b class="${all('money') > 0 ? 'up' : 'down'}">${usd(all('money'), 1)}</b>` : ''}<small>${list.map(a => T('aid_' + a.what) + on(a)).join(', ')}</small></span></div>`;
  }).join('')}</div>` : '';
}
// The programme, then the skeletons, are chosen at the very beginning.
let picked = [];
const picking = () => S.table.phase === 'plan' && G().round === 1 && !G().players[G().me].press && !G().players[G().me].bones.length && !G().players[G().me].carry && open?.say === undefined;
// A story about you: the window stays until you have chosen.
let quietly = '';      // the story you chose to ignore
const storyId = () => `${S.table.id}:${G().round}`;
const storied = () => G().players[G().me].story && !G().orders.some(o => ANSWERS.includes(o.a)) && quietly !== storyId();
// The same for a criminal case.
let mute = '';
const accused = () => G().players[G().me].case && !G().orders.some(o => PLEAS.includes(o.a)) && mute !== storyId();
// And for a case made of lies: open my accounts, file a complaint, or nothing.
let calm = '';
const framed = () => G().players[G().me].sham?.fresh && !G().orders.some(o => ['clean', 'sue'].includes(o.a)) && calm !== storyId();
const shamButton = (g, me) => (me.sham ? btn('sham', `${icon('fan')} <b>${T('sham_title')}</b>`, 'mystory') : '') + (me.cell ? btn('page:shield', `${icon('block')} <span>${T(me.cried ? 'cell_wait' : 'cell_x')}</span>`, 'mystory') : '');
function shamSheet(g) {
  const me = g.players[g.me], s = me.sham, on = a => g.orders.some(o => o.a === a), chance = me.odds[s.step - 2];
  const choice = (k, title, note, off, price = '') => `<button class="act ${on(k) ? 'mine' : ''}" data-do="truth:${k}" ${off && !on(k) ? 'disabled' : ''}>${icon(k)}<span>${title}<small>${note}</small>${off && !on(k) ? `<small class="why">${T(off)}</small>` : ''}</span><span class="price">${price}</span></button>`;
  return `<div class="head">${icon('fan')}<div><h2>${T('sham_title')}</h2><p class="soft">${T('sham_x')}</p></div></div>${steps(s.step)}${trail(me)}`
    + (s.fresh ? gauge(T('sham_odds'), chance, mood(chance), T(s.step === 3 ? 'sham_judge' : 'sham_police')) : `<p class="cityline">${T('sham_wait', { n: s.left })}</p>`)
    + choice('clean', T('sham_clean'), T('sham_clean_x'), can('clean', 0) ? '' : planFull() ? 'plan_full' : 'cannot')
    + (s.sued ? `<p class="cityline nice">${T('sham_sued')}</p>` : choice('sue', T('sue'), T('sham_sue_x'), can('sue', 0) ? '' : g.cash < 3 ? 'too_poor' : 'cannot', usd(-3)))
    + btn('truth:ok', T('sham_ok'), 'go');
}
// Then what waits on the desk, one thing at a time: a promise to keep, a theme to choose, proposals, a visitor.
function desk() {
  const g = G(), d = g.desk, me = g.me;
  return [
    d.truce && d.truce.other === me && d.truce.due === g.round && d.truce.keep === null && 'keep',
    ...d.choose.map(() => 'choose'), ...d.letters.map(() => 'letter'), d.visit && d.visit.yes === null && 'visit',
  ].filter(x => x);
}
// Everything to settle before the week; the board opens when it is empty.
const morning = () => S.table.phase !== 'plan' || open?.say || picking() ? [] : [storied() && 'story', accused() && 'case', framed() && 'sham', ...desk()].filter(x => x);
const facing = () => morning().length > 0;
const before = () => { const n = morning().length; return n ? `<p class="before"><b>${T('before')}</b><span>${T(n > 1 ? 'before_n' : 'before_1', { n })}</span></p>` : ''; };
let bridge = null; // the common theme being chosen
const chips = (list, sel, act) => `<div class="chips">${list.map(t => `<button class="${sel === t ? 'on' : ''}" ${act ? `data-do="${act}:${t}"` : 'disabled'} style="${hues(G(), t)}">${T('theme' + t)} <b>${G().debate[t]}/5</b></button>`).join('')}</div>`;
function deskSheet(g, what) {
  const d = g.desk, face = p => portrait(g.players[p].look, p), votes = n => `<span class="price">${n}${icon('votes')}</span>`;
  const top = (pic, title, text) => `<div class="head">${pic}<div><h2>${title}</h2><p>${text}</p></div></div>`;
  if (what === 'keep') {
    const p = who(d.truce.lead), mine = g.players[g.me].votes;
    return top(face(d.truce.lead), T('keep_title', { p }), T('keep_x', { p, n: g.players[d.truce.lead].votes, m: mine }))
      + `<button class="act" data-do="keep:1">${icon('pact')}<span>${T('keep_yes')}<small>${T('keep_yes_x', { p })}</small></span></button>
      <button class="act" data-do="keep:0">${icon('smear')}<span>${T('keep_no')}<small>${T('keep_no_x', { n: d.broken })}</small></span><span class="price">−${Math.max(3, Math.floor(mine * d.broken / 100))}${icon('votes')}</span></button>`;
  }
  if (what === 'choose') {
    const c = d.choose[0], sel = c.bridges.includes(bridge) ? bridge : null;
    return top(face(c.p), T('choose_title', { p: who(c.p) }), T('choose_x', { p: who(c.p) })) + chips(c.bridges, sel, 'bridge') + btn(`choose:${c.p}`, T('choose_ok'), 'go', sel === null);
  }
  if (what === 'letter') {
    const l = d.letters[0], p = who(l.p), far = l.bridges.length > 0, sel = l.bridges.includes(bridge) ? bridge : null, x = g.players[l.p];
    return top(face(l.p), T('letter_' + l.kind + (x.press ? '_out' : ''), { p }), l.void ? '' : T(`letter_${l.kind}${x.press ? '_out' : ''}_x`, { p, r: l.rate, n: l.votes, m: l.money, w: d.due, k: d.support }))
      + (x.press ? '' : `<p class="soft">${x.exact ? '' : '≈'}${x.votes} ${T(x.votes === 1 ? 'vote' : 'votes')}, ${T('against_you', { n: g.players[g.me].votes })}</p>`)
      + (l.void ? '' : l.common.length ? `<div><b>${T('common')}</b>${chips(l.common)}</div>` : far ? `<div><p class="cityline"><b>${T('no_common')}</b> ${T(l.lead ? 'you_choose' : 'they_choose', { p })} ${T('one_action')}</p>${l.lead ? chips(l.bridges, sel, 'bridge') : ''}</div>` : '')
      + (l.void ? `<p class="cityline hot"><b>${T('void_' + l.void, { p })}</b> ${T(`void_${l.void}_x`, { p })}</p>` : '')
      + (l.void ? `<div class="in1">${l.void === 'withdrawn' ? btn(`answer:${l.p}:0`, `${T('expose')}<small>${T('expose_x', { p, n: d.exposed, k: d.refuse })}</small>`, 'go') : l.void === 'changed' ? btn(`answer:${l.p}:0`, T('void_ok'), 'go') : btn(`answer:${l.p}:0`, `${T('refuse')}<small>${T('refuse_x', { p, n: d.refuse })}</small>`)}</div>`
      : `<div class="in2">${btn(`answer:${l.p}:1`, `${T('accept')}<small>${T(x.press ? 'accept_out' : 'accept_x', { n: d.agree })}</small>`, 'go', far && l.lead && sel === null)}${btn(`answer:${l.p}:0`, `${T('refuse')}<small>${x.press ? T('refuse_out') : T('refuse_x', { p, n: d.refuse })}</small>`)}</div>`);
  }
  const v = d.visit, k = v.kind, th = t => `<b>${T('theme' + t)}</b>`, short = v.money < 0 && g.cash + v.money < 0, clash = v.against !== null && g.players[g.me].themes.includes(v.against);
  return top(icon({ gift: 'donor', shady: 'deal', petition: 'recruit' }[k]), k === 'petition' ? T('visit_people', { d: place(v.d) }) : `${k === 'shady' ? donor(v.d, 2) : donor(v.d)} (${place(v.d)})`, T('visit_' + k))
    + `<ul>${v.money > 0 ? `<li>${usd(v.money, 1)}</li>` : `<li>${usd(v.money, 1)}, +${v.votes} ${icon('votes')}</li>`}
      ${k === 'shady' ? `<li class="hot">${icon('secrets')} ${T('visit_risk', { n: d.visit_sin })}</li>` : ''}
      <li>${T('visit_up', { x: th(v.theme) })}</li>${k === 'shady' ? `<li>${T('visit_down', { x: th(v.against) })}</li>` : ''}</ul>`
    + (k === 'gift' && clash ? `<p class="cityline hot">${T('gift_doubt', { x: T('theme' + v.against), n: g.doubt })}</p>` : '')
    + `<div class="in2">${btn('visit:1', T(short ? 'too_poor' : 'accept'), 'go', short)}${btn('visit:0', T('refuse'))}</div>`;
}
// Suspicion: always visible, so that a case is never a surprise.
const danger = g => {
  const [n, more] = g.players[g.me].heat, w = Math.ceil((100 - n) / more);
  return more ? `<div class="heat"><b>${T('heat')} : ${n} / 100</b><i><i style="width:${n}%"></i><i style="width:${Math.min(more, 100 - n)}%"></i></i><span>${T(w > 1 ? 'heat_x' : 'heat_now', { n: more, w })}</span></div>` : '';
};
// What it would cost to be caught now: more with each conviction.
// What credibility does to the campaigns: a bonus or a loss.
const pull = me => T(me.pull > 100 ? 'faith_up_now' : me.pull < 100 ? 'faith_down_now' : 'faith_same', { n: Math.abs(me.pull - 100) });
const stakes = me => me.secrets ? `<p class="cityline hot"><b>${T('stakes', { n: me.stakes[0], k: me.stakes[1] })}${me.stakes[2] ? ` ${T('stakes_jail')}` : ''}</b> ${T('stakes_x')}</p>` : '';
function caseSheet(g) {
  const me = g.players[g.me], c = me.case, said = g.orders.find(o => PLEAS.includes(o.a))?.a, cash = g.cash + (said === 'bribe' ? c.toll : 0);
  const choice = (k, note, price, off) => `<button class="act ${said === k ? 'mine' : ''}" data-do="plea:${k}" ${off ? 'disabled' : ''}>${icon(k)}<span>${T('plea_' + k)}<small>${note}</small>${off ? `<small class="why">${T('too_poor')}</small>` : ''}</span><span class="price">${price}</span></button>`;
  const who_ = [1, 2, 3].filter(k => k <= c.step).map(k => T('court' + k)).join(' + ');
  return `<div class="head">${icon('fan')}<div><h2>${T('case_title')}</h2><p class="soft">${T('case_' + (c.why === 'rumour' ? 'tip' : c.why), { p: c.by === null ? '' : who(c.by) })}</p></div></div>
    <div class="court">${[1, 2, 3, 4].map(k => `<span class="${k < c.step ? 'past' : k === c.step ? 'on' : ''}">${T('court' + k)}</span>`).join('')}</div>${charges(c.charges, c.extra)}${me.secrets > c.charges.length ? `<p class="soft">${T('charge_rest', { k: me.secrets - c.charges.length })}</p>` : ''}${trail(me)}${c.bought ? `<p class="cityline hot">${T('case_bought', { n: 100 * c.bought })}</p>` : ''}`
    + choice('bribe', T('bribe_x', { w: `<b>${who_}</b>`, n: c.left, k: c.talk }), usd(-c.toll), c.toll > cash)
    + choice('confess', T('confess_x', { n: me.stakes[1] }) + (c.last ? ` <b class="why">${T('to_jail')}</b>` : ''), `${c.sorry ? '−' : ''}${c.sorry}${icon('votes')}`)
    + choice('ignore', T(c.step === 3 ? 'ignore_trial' : 'ignore_case', { w: `<b>${T('court' + (c.step + 1))}</b>`, n: c.harm }) + (c.step === 3 && c.ruin ? ` <b class="why">${T('to_jail')}</b>` : ''), `${(c.step === 3 ? c.harm : c.next) ? '−' : ''}${c.step === 3 ? c.harm : c.next}${icon('votes')}`);
}
const truceLine = (g, p) => { const t = g.desk.truce, mine = g.players[p].ally === g.me; return `<p class="cityline nice">${icon('pact')} ${mine ? T(t.lead === g.me ? 'truce_to_me' : 'truce_by_me', { p: who(p), w: t.due }) : T('truce_other', { p: who(g.players[p].ally) })}</p>`; };
// The two themes on which nobody believes somebody with this skeleton.
const bulk = b => Math.floor(b / 160), clash = b => BONES[b][0].split(' ').map(Number);
// What it was about: the week chooses the words.
// What coming clean removes: already chosen, and next.
const cleaned = () => { const g = G(), n = g.orders.filter(o => o.a === 'clean').length, name = ([, d]) => `${sinName(d)} (${T('round', { n: d[1] })})`, on = g.amends.slice(0, n), next = g.amends[n]; return (on.length ? `<small>${T('clean_goes')} ${on.map(name).join(', ')}</small>` : '') + (next && can('clean', 0) ? `<small>${T('clean_next')} ${name(next)}</small>` : ''); };
const tale = (k, n) => SCHEMES[k]?.[n % SCHEMES[k].length][lang] ?? '';
const sinName = ([k, , n]) => tale(k, n) || T('dirt_' + k), sinKind = ([k, w]) => `${['planted', 'innocent'].includes(k) ? '' : T('dirt_' + k) + ', '}${w ? T('round', { n: w }) : T('before_final')}`;
const grouped = list => list.filter((d, i) => list.findIndex(x => x + '' === d + '') === i).map(d => [d, list.filter(x => x + '' === d + '').length]);
// Mine, one by one, with the weeks left to give the money back.
const myDirt = (g, list) => list.length ? `<ul>${grouped(list).map(([d, k]) => { const n = d[1] ? d[1] + g.pay_back[2] - g.round + 1 : 0, free = d[0] === 'planted'; return `<li>${sinName(d)}${k > 1 ? ` × ${k}` : ''} <span class="soft">(${sinKind(d)})</span> <span class="${n > 0 || free ? 'up' : 'down'}">${free ? '' : T(n > 1 ? 'dirt_left' : n === 1 ? 'dirt_last' : 'dirt_late', { n })}</span></li>`; }).join('')}</ul>` : '';
const dirtList = list => list.length ? `<ul>${grouped(list).map(([d, k]) => `<li>${sinName(d)}${k > 1 ? ` × ${k}` : ''} <span class="soft">(${sinKind(d)})</span></li>`).join('')}</ul>` : '';
// All the skeletons in one place: mine, and those I keep about the others.
function boxSheet(g) {
  const me = g.players[g.me], bone = (b, note, cls) => `<li>${T('bone' + b)} <span class="${cls}">(${note})</span></li>`;
  const mine = me.press ? [] : me.bones, known = i => me.known[i], by = i => known(i) === null ? T('box_safe') : known(i).length ? T('box_known_by', { p: known(i).map(who).join(', ') }) : T('box_known');
  const foe = i => { const p = g.players[i], f = p.file; return `<div class="file"><button class="rival" data-do="p:${i}">${portrait(p.look, i)}<span><b>${esc(p.name)}</b><small>${p.unknown ? T('box_unknown', { n: p.unknown }) : T('box_nothing')}</small></span></button>${f ? found(g, f) : ''}${p.held.length || p.fresh ? cards(['reveal', 'dig'], i) : cards(['dig'], i)}</div>`; };
  const all = g.players.map((_, i) => i).filter(i => i !== g.me && !g.players[i].press && g.players[i].boss === null && (me.boss ?? g.me) !== i && g.mode !== 'coop').sort((a, b) => g.players[b].held.length + g.players[b].fresh - g.players[a].held.length - g.players[a].fresh);
  const tried = g.players.map((_, i) => i).filter(i => i !== g.me && seat(g.players[i]) && g.players[i].boss !== (me.boss ?? g.me) && i !== me.boss).sort((a, b) => g.players[b].bench[0] - g.players[a].bench[0]);
  return (pages().includes('shield') ? btn('page:shield', `‹ ${T('page_shield')}`, 'back f-shield') : '') + head(`<i class="tile f-shield">${icon('secrets')}</i>`, T('box'), T('box_x'))
    + `<div class="box"><section class="file"><h3>${T('box_mine')} : ${mine.length + me.secrets}</h3>${mine.length + me.secrets ? '' : `<p>${T('box_empty')}</p>`}${mine.length ? `<b>${T('my_bones')}</b><ul>${mine.map((b, i) => bone(b, by(i), known(i) === null ? 'soft' : 'why')).join('')}</ul>` : ''}${mine.some((_, i) => known(i) !== null) ? `<p class="cityline hot">${T('box_guard', { n: me.echo[0] })} ${echoWhy(me.echo)}</p>` : ''}${me.secrets ? `<b>${T('my_secrets')}</b>${dirtList(me.dirt)}${me.press ? '' : stakes(me)}` : ''}</section>`
    + (tried.length ? `<h3>${T('box_court')}</h3>${tried.map(i => `<div class="file"><div class="foe"><button class="rival" data-do="p:${i}">${portrait(g.players[i].look, i, g.players[i].press)}<span><b>${esc(g.players[i].name)}</b></span></button>${badge(i)}</div>${steps(g.players[i].bench[0])}${mayDo('lean') ? cards(['lean'], i) : ''}</div>`).join('')}` : '')
    + (all.length && mayDo('dig') ? `<h3>${T('box_others')}</h3>${all.map(foe).join('')}` : '') + '</div>';
}
// What the police could find at home after a complaint.
const hidden = me => { const n = me.bones.length, k = me.secrets; return [n && T(n > 1 ? 'hide_bones' : 'hide_bone', { n }), k && T(k > 1 ? 'hide_dirts' : 'hide_dirt', { n: k })].filter(Boolean).join(` ${T('and')} `); };
const lied = me => me.story?.fake;
function storySheet(g) {
  const me = g.players[g.me], s = me.story, said = g.orders.find(o => ANSWERS.includes(o.a))?.a;
  const cash = g.cash + (said === 'hush' ? s.price : said === 'sue' ? 3 : 0);
  const full = k => k === 'hush' && said !== k && planFull();
  const choice = (k, loss, note, cost = 0, lies = 0, net = '') => `<button class="act ${said === k ? 'mine' : ''}" data-do="reply:${k}" ${cost > cash || full(k) ? 'disabled' : ''}>${icon(k)}<span>${T(k)}<small>${note}</small>${cost > cash || full(k) ? `<small class="why">${T(cost > cash ? 'too_poor' : 'plan_full')}</small>` : ''}</span><span class="price">${net ? (cost ? `${usd(-cost)}<br>` : '') + net : cost ? usd(-cost) : loss ? `−${loss}${icon('votes')}` : lies ? `+${lies}${icon('secrets')}` : T('no_loss')}</span></button>`;
  const ruin = s.ruin ? ` <b class="why">${T('ruin')}</b>` : '';
  return `<div class="head">${icon('fan')}<div><h2>${T(s.fake ? 'story_lie' : 'story_title')}</h2></div></div><p><b>${T('story_' + s.why, { p: s.by === null ? '' : who(s.by) })}</b></p>`
    + s.bones.map(b => `<p>${T('bone_found')} : <b>${T('bone' + b)}</b></p>`).join('') + (s.storm > 1 && !s.fake ? `<p class="cityline hot"><b>${T('gale', { n: s.storm })}</b> ${T('gale_x', { a: s.base, b: s.votes })}</p>` : '') + (s.dirt.length ? `<div><b>${T('story_known')}</b>${dirtList(s.dirt)}</div>` : '') + `<p class="${s.fake ? 'cityline nice' : 'soft'}">${T(s.fake ? 'story_false' : 'story_ask')}</p>`
    + (s.fake ? choice('sue', 0, `${T('sue_x')} <b class="${s.risk ? 'why' : ''}">${T(s.risk ? 'sue_risk' : 'sue_safe', { n: s.risk, k: hidden(me) })}</b>`, 3, 0, T('sue_net')) + choice('deny', 0, T('deny_yes', { n: s.sting }), 0, 0, T('deny_net', { n: 6 * s.sting })) :
      choice('hush', 0, T('hush_x', { n: hides('hush') }), s.price) + choice('sorry', s.sorry, T('sorry_x'))
    + choice('deny', 0, T('deny_not', { n: s.lies }), 0, s.lies) + choice('ignore', s.loud, `${T('ignore_x', { n: s.echo[0] })} ${echoWhy(s.echo)}` + ruin) + `<p class="cityline"><b>${T('later')}</b> ${T('later_x', { n: s.shame, h: s.calm, k: s.doubt })}${s.bones.length ? ` ${T('later_bone', { x: [...new Set(s.bones.flatMap(b => clash(b)))].map(x => T('theme' + x)).join(', ') })}` : ''}</p>`);
}
const head = (pic, title, sub) => `<div class="head">${pic}<div><h2>${title}</h2><p class="soft">${sub}</p></div>${btn('close', '✕', 'x" aria-label="' + T('close'))}</div>`
  + (S.table.phase === 'plan' && !open?.say && planFull() ? `<p class="why">${T('plan_full')}</p>` : '');

let shownPage = '', reveal = false;
function drawSheet(t, g) {
  let html = '';
  if (t.phase !== 'plan') quietly = mute = '';
  const press = g.players[g.me].press;
  if (t.phase === 'over' && !open?.say) html = endSheet(t, g);
  else if (t.phase === 'report' && !open?.say) html = reportSheet(t, g);
  else if (open?.d !== undefined) {
    const d = g.districts[open.d], [votes, money] = g.pays[open.d], my = g.players[g.me].boss ?? g.me;
    const last = d.inf.length, tie = leaders(d).length > 1, pc = v => Math.round(v / 10);
    const list = d.share.map((v, i) => ({ v, i: i === last ? 255 : i, people: d.inf[i] ?? d.corp, move: pc(v) - pc(d.was[i]) })).filter(x => pc(x.v) || x.people).sort((a, b) => b.v - a.v || (b.i === d.owner) - (a.i === d.owner));
    const free = 1000 - d.share.reduce((s, v) => s + v, 0), near = pc(d.near[my]);
    html = head(tile('campaign', 'land'), place(open.d), `${T('sector' + d.sector)}. ${T(`sector${d.sector}_x`)}`)
      + `<div class="bars">${list.map(x => `<div><span>${esc(pname(x.i))}</span><i><i style="width:${x.v / 10}%;background:${color(x.i)}"></i></i><b>${pc(x.v)} %</b><em class="${x.move > 0 ? 'up' : 'down'}">${x.move ? (x.move > 0 ? '+' : '−') + Math.abs(x.move) : ''}</em><small>${icon('crew')} ${x.people}</small></div>`).join('')}<div><span>${T('undecided')}</span><i><i style="width:${free / 10}%;background:#b9b2a2"></i></i><b>${pc(free)} %</b><em></em><small></small></div></div>`
      + (near ? `<p class="soft">${T('near', { n: (near > 0 ? '+' : '−') + Math.abs(near) })}</p>` : '')
      + `<p>${T('pays')} ${votes ? `<span class="price">${votes}${icon('votes')}</span>` : ''} ${money ? `<span class="price">${usd(money)}</span>` : ''}</p>`
      + (g.rent[open.d] ? `<p>${T('rent')} <span class="price">${usd(g.rent[open.d], 1)}</span> (${d.level}/3)${d.with !== null && d.with !== d.owner && g.players[d.with].ally === d.owner && d.owner !== null ? ` ${T('rent_shared', { p: who(d.owner), t: who(d.with) })}` : ''}</p>` : '')
      + (friendly(open.d) ? `<p class="cityline nice">${T('ally_here', { p: who(d.owner) })}</p>` : '')
      + (g.players[g.me].press ? '' : `<p><b>${T('donors_here')}</b> ${donor(open.d)} <span class="price">${usd(g.gifts[open.d], 1)}</span>${nextDonor(open.d)}</p>`)
      + (open.d % g.cols < 6 ? `<p class="power"><b>${T('special')}</b> ${T(`power${d.sector}${open.d % g.cols}`)}</p>` : '')
      + (tie ? `<p class="cityline hot">${d.owner === null ? T('tie_none') : T('tie', { p: who(d.owner) })}</p>` : '')
      + (d.owner === 255 && !tie ? `<p class="cityline nice">${T('corp_free', { n: g.freed })}</p>` : '')
      + (g.corp.targets.includes(open.d) ? `<p class="why">${T('corp_coming')}</p>` : '')
      + (g.players[g.me].jail ? '' : cards(g.players[g.me].boss !== null ? ['recruit', 'campaign', 'block'] : press ? ['spotlight'] : ['recruit', 'campaign', 'build', 'favor', 'block'], open.d)) + (g.floors && d.owner === g.me && d.level < 3 ? `<p class="soft">${T('floors', { n: g.floors })}</p>` : '') + (g.bored && !press ? `<p class="cityline hot">${T('bored', { n: g.bored })}</p>` : '');
  } else if (morning()[0] === 'story' || !facing() && open?.story && g.players[g.me].story) {
    html = before() + storySheet(g);
  } else if (morning()[0] === 'case' || !facing() && open?.case && g.players[g.me].case) {
    html = before() + caseSheet(g);
  } else if (morning()[0] === 'sham' || !facing() && open?.sham && g.players[g.me].sham) {
    html = before() + shamSheet(g);
  } else if (facing()) {
    html = before() + deskSheet(g, morning()[0]);
  } else if (open?.voters) {
    const rows = g.players.map((p, i) => [p.votes, i, p]).filter(x => !x[2].press).concat(g.corp.on ? [[g.corp.votes, 255]] : []).sort((a, b) => b[0] - a[0]);
    const cast = Math.max(1, rows.reduce((s, r) => s + Math.max(0, r[0]), 0)), run = rows.filter(r => r[1] !== 255);
    const today = run.map(([v, i], k) => `${who(i)} <b class="${k < 2 || 100 * v >= g.qualify * cast ? 'up' : 'down'}">${Math.floor(100 * Math.max(0, v) / cast)}%</b>`).join(', ');
    html = head(icon('votes'), T('voters'), T('voters_x')) + (g.first_vote && g.round <= g.first_vote ? `<p class="cityline">${T('majority', { k: g.qualify })}<br>${T('today')} ${today}</p>` : '') + `<div class="bars share">${rows.map(([v, i]) => `<div><span>${esc(pname(i))}</span><i style="width:${100 * v / g.electors}%;background:${color(i)}"></i><b>${Math.round(100 * v / g.electors)}%</b></div>`).join('')}<div><span>${T('undecided')}</span><i style="width:${100 * g.undecided / g.electors}%;background:#b9b3a6"></i><b>${Math.round(100 * g.undecided / g.electors)}%</b></div></div>`;
  } else if (open?.swap) {
    // Two taps: the one to give up, then the new one.
    const { old, x } = open, mine = g.players[g.me].themes, name = i => `<b>${T('theme' + i)}</b>`, all = g.debate.map((_, i) => i).filter(i => !mine.includes(i)), taken = all.filter(i => holders(g, i).length >= g.share);
    html = head(icon('divert'), T('swap'), T('swap_x', { k: g.swap }))
      + `<div><h3>1. ${T('swap_old')}</h3>${debate(g, old, 'swapold', mine, i => !g.tied.includes(i))}${g.tied.length ? `<p class="soft">${T('swap_tied', { x: g.tied.map(name).join(', ') })}</p>` : ''}</div>`
      + (old === undefined ? '' : `<div><h3>2. ${T('swap_new')}</h3>${debate(g, x, 'swapnew', all.filter(i => !taken.includes(i)))}${taken.length ? `<p class="soft">${T('swap_taken', { k: g.share })} ${taken.map(i => T('theme' + i)).join(', ')}</p>` : ''}</div>`)
      + (x === undefined ? '' : btn('swap', T('swap_ok', { a: name(old), b: name(x), k: g.swap }), 'go'));
  } else if (open?.themes) {
    const bet = g.players[g.me].bet, mine = g.players[g.me].themes;
    html = head(icon('divert'), T('talk'), T('talk_x', { k: g.jackpot })) + (g.expert ? `<p class="cityline nice">${T('expert_on', { n: g.expert })} ${T(g.boom === null ? 'boom_none' : 'boom_next', { x: g.boom === null ? '' : `<b>${T('theme' + g.boom)}</b>` })}</p>` : '') + (press ? debate(g, null, '') : debate(g, bet, 'bet', mine)
      + (press ? '' : btn('swaps', `${T('swap')} (${usd(-g.swap)})`, 'big', g.swapped || g.cash < g.swap) + (g.swapped || g.cash < g.swap ? `<p class="why">${T(g.swapped ? 'swap_done' : 'too_poor')}</p>` : ''))
      + `<div><h3>${T('other_themes')}</h3>${debate(g, null, '', g.debate.map((_, i) => i).filter(i => !mine.includes(i)))}</div>` + `<div class="links">${btn('sub:divert', `${icon('divert')} ${T('divert')}`)}${btn('sub:expert', `${icon('expert')} ${T('expert')}`)}</div>`);
  } else if (open?.board) {
    html = boardSheet(g);
  } else if (t.phase === 'draft' && !open?.say) {
    const turn = g.draft[0], my = turn === g.me, mine = g.players[g.me].themes, free = i => my && !mine.includes(i) && holders(g, i).length < g.share;
    picked = picked.filter(free);
    html = `<div class="head"><div><h2>${T('draft_title')}</h2><p class="soft">${T('draft_x', { k: g.share })}</p></div></div>${arrivals(g)}
      <div class="turns">${g.draft.slice(0, 24).map((p, k) => `<span class="${k ? '' : 'on'}">${portrait(g.players[p].look, p)}</span>`).join('')}${g.draft.length > 24 ? `<b>+${g.draft.length - 24}</b>` : ''}</div>
      <p class="cityline ${my ? 'nice' : ''}"><b>${my ? T('draft_you', { n: mine.length + 1 }) : T('draft_wait', { p: who(turn) })}</b></p>${debate(g, picked.at(-1) ?? null, 'pick', undefined, free)}${my ? btn('pickok', T('pick_ok'), 'go', !picked.length) : ''}`;
  } else if (picking()) {
    html = `<div class="head"><div><h2>${T('bones_title')}</h2><p class="soft">${T('bones_x')}</p></div></div>${[0, 1, 2].map(z => `<div><p class="bonesize"><b>${T('bone_size' + z)}</b> <span class="up">${usd(g.bone[z][0], 1)}</span> <span class="down">−${g.bone[z][1]}</span> ${icon('votes')}</p><div class="bones">${[0, 1, 2, 3, 4].map(k => z * 5 + k).map(i => [i, g.players[g.me].offer[i]]).map(([i, b]) => `<button data-do="pick:${i}" class="${picked.includes(i) ? 'mine' : ''}">${picked.includes(i) ? '★ ' : ''}${T('bone' + b)}<small>${clash(b).map(x => g.players[g.me].themes.includes(x) ? `<em>${T('theme' + x)}</em>` : T('theme' + x)).join(', ')}</small></button>`).join('')}</div></div>`).join('')}${btn('bonesok', T('bones_ok'), 'go', picked.length !== 3)}`;
  } else if (open?.corp) {
    html = head('<span class="m">M</span>', T('meridian'), T('corp_what'))
      + `<dl>${T(g.mode === 'coop' ? 'corp_coop' : 'corp_role').map(([a, b]) => `<div><dt><b>${a}</b></dt><dd>${b.replace('{n}', g.freed)}</dd></div>`).join('')}</dl>`
      + `<p>${T('corp_led', { n: g.corp.led })} / ${g.districts.length}. ${T('corp_next')} <b>${g.corp.targets.map(place).join(', ')}</b></p>`;
  } else if (open?.box) {
    html = boxSheet(g);
  } else if (open?.page) {
    html = pageSheet(g, open.page);
  } else if (open?.say) {
    const needs = k => T('say' + k, { t: '\u0000' }).includes('\u0000');
    html = head(icon('say'), T('say_title'), '');
    if (open.k === undefined) html += `<div class="says">${[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map(k => btn((needs(k) ? 'sayk:' : 'says:') + k, T('say' + k, { t: '…' }))).join('')}</div>`;
    else html += `<p>${T('say_who')}</p><div class="says">${g.players.map((p, i) => i === g.me ? '' : btn(`says:${open.k}:${i}`, who(i))).join('')}</div>`;
  }
  const closable = html && open && (t.phase !== 'draft' || open.say) && !picking() && !facing();
  if (closable) html += btn('close', T('close'), open.page ? 'foot' : '');
  $('shade').classList.toggle('all', t.phase === 'report' || facing());
  $('sheet').classList.toggle('center', facing());
  $('shade').hidden = !closable && !picking() && !facing() && !['draft', 'report'].includes(t.phase);
  // The same page stays where it was scrolled; a new one starts at the top, or at the person just opened.
  const at = open?.page ?? (open ? Object.entries(open)[0] + '' : ''), keep = at && at === shownPage ? $('sheet').scrollTop : 0;
  if (put('sheet', html)) { $('sheet').querySelector('details.all')?.addEventListener('toggle', e => detailed = e.target.open); $('sheet').scrollTop = keep; if (reveal) $('sheet').querySelector('.foe.on')?.scrollIntoView({ block: 'start' }); }
  shownPage = at; reveal = false;
}

// The family behind each line of the weekly table.
const WHY = Object.fromEntries(Object.entries({
  cash: ['spent', 'bones', 'donors', 'refund', 'funds', 'habits', 'rent', 'wages', 'allowance', 'quick', 'visit'], win: ['swap', 'posters', 'crew', 'rally', 'themes', 'poll', 'meeting', 'churn'],
  people: ['spoils', 'dig', 'team', 'join', 'smear', 'lean', 'fan', 'probe', 'raid', 'talks', 'truce', 'quit', 'press'], city: ['help'], shield: ['sham', 'clean', 'scandal', 'case', 'scar'], land: ['block', 'freed', 'build', 'districts', 'places', 'lines'],
}).flatMap(([k, l]) => l.map(w => [w, k])));
const HOT = ['city_low', 'city_half', 'storm', 'exposed', 'accident', 'scandal', 'crisis_no', 'resign', 'from_trouble', 'corp_grip', 'smear', 'raid_ok', 'judge', 'charge', 'fan', 'exploit', 'hesitate', 'deny_no', 'eve', 'meeting_no', 'meeting_joke', 'caught', 'skeleton', 'dug', 'reveal', 'lean', 'case', 'trial', 'talk', 'broke', 'jail', 'stain', 'accuse_ok', 'accuse_no', 'confess', 'quit', 'raid_lead', 'push_lead', 'wrong', 'fined', 'summon', 'search'], NICE = ['search_no', 'truth', 'release', 'plead', 'dropped', 'relief', 'star', 'spoils', 'truce', 'cleared', 'boomed', 'meeting_ok', 'freed', 'crisis_ok', 'join', 'sue', 'deny_ok', 'comeback', 'sector', 'mixed', 'block', 'lead', 'from_relief', 'serve'];
const QUIET = ['bet', 'bet_no', 'theme_up', 'theme_down', 'booked', 'call_off', 'recruit', 'campaign', 'corp', 'corp_build', 'block_no', 'build_no'];
const HALL = ['booked', 'call_off', 'meeting_ok', 'meeting_half', 'meeting_no', 'meeting_joke'];
// Colour of what people believe.
const mood = n => n < 35 ? 'low' : n < 65 ? 'half' : 'good';
// Two ways to look at the race: how many vote for somebody, and how many believe them. The line shows the last weeks.
function boardSheet(g) {
  const all = g.players.map((p, i) => i).filter(i => !g.players[i].press), me = g.players[g.me];
  const top = 1.15 * Math.max(30, ...all.flatMap(i => [g.players[i].votes, ...g.players[i].path.map(x => x[0])]));
  const x = v => 4 + 92 * Math.max(0, v) / top, y = f => 94 - 88 * f / 100;
  const line = i => [...g.players[i].path.map(([v, f]) => [x(v), y(f)]), [x(g.players[i].votes), y(g.players[i].faith)]].map(p => p.map(n => n.toFixed(1)).join()).join(' ');
  return head(icon('win'), T('board'), T('board_x'))
    + `<div class="board"><span class="tl">${T('board_tl')}</span><span class="tr">${T('board_tr')}</span><span class="bl">${T('board_bl')}</span><span class="br">${T('board_br')}</span>
      <svg viewBox="0 0 100 100" preserveAspectRatio="none"><path d="M50 0V100M0 50H100"/>${all.map(i => `<polyline points="${line(i)}" style="stroke:${color(i)}"/>`).join('')}</svg>
      ${all.map(i => `<button data-do="p:${i}" class="${i === g.me ? 'self' : ''}" style="left:${x(g.players[i].votes)}%;top:${y(g.players[i].faith)}%;--c:${color(i)}">${portrait(g.players[i].look, i)}<b>${esc(pname(i))}</b></button>`).join('')}
      <em class="ax">${T('board_votes')} →</em><em class="ay">${T('faith')} →</em></div>`
    + (me.press ? '' : `<p class="cityline ${me.pull < 90 ? 'hot' : 'nice'}"><b>${T('faith')} ${me.faith} %.</b> ${pull(me)}</p>`)
    + `<p>${T('faith_down')}</p><p>${T('faith_up')}</p>`;
}
// Colour of the city health: fine, under half, or in danger.
const cityMood = g => g.city <= 2 ? 'low' : g.city < 5 ? 'half' : '';
// What everybody wants to know first, the most important first.
const FACTS = ['jail', 'wrong', 'release', 'search_no', 'search', 'truth', 'summon', 'fined', 'storm', 'trial', 'charge', 'resign', 'confess', 'skeleton', 'eve', 'scandal', 'accuse_ok', 'join', 'exposed', 'broke', 'truce', 'comeback', 'city_low', 'crisis_no', 'crisis_ok'];
const STRIKES = ['raid_ok', 'raid_no', 'probe_ok', 'probe_no', 'fan', 'reveal', 'judge', 'raid_lead', 'push_lead'];
const FACE = { search: 'raid', search_no: 'secrets', wrong: 'block', release: 'clean', truth: 'clean', summon: 'judge', fined: 'judge', raid_lead: 'raid', push_lead: 'judge', jail: 'block', trial: 'judge', charge: 'judge', confess: 'judge', skeleton: 'secrets', dug: 'secrets', join: 'people', truce: 'pact', crisis_ok: 'city', crisis_no: 'city', city_low: 'city', raid_ok: 'raid', probe_ok: 'probe', smear: 'smear', reveal: 'reveal', probe_no: 'probe', raid_no: 'raid' };
let detailed = false;
// The race: the part of the votes of each one, as if the vote were today, and what moved since last week.
function race(g) {
  const all = g.players.map((p, i) => ({ i, v: Math.max(0, p.votes), was: Math.max(0, i === g.me ? p.votes - g.ledger.reduce((s, l) => s + l[1], 0) : (p.path[p.path.length - 2] ?? [p.votes])[0]) })).filter(x => !g.players[x.i].press).sort((a, b) => b.v - a.v);
  const sum = k => Math.max(1, all.reduce((s, x) => s + x[k], 0)), now = sum('v'), old = sum('was'), pass = g.first_vote && g.round <= g.first_vote ? g.qualify : 0, top = Math.max(pass, 100 * all[0]?.v / now);
  return all.length < 2 ? '' : `<div class="race"><h3>${icon('votes')} ${T('race')}</h3>${pass ? `<p class="soft">${T('race_x', { k: pass })}</p>` : ''}<div>${all.map(({ i, v, was }) => { const n = 100 * v / now, move = Math.round(n) - Math.round(100 * was / old); return `<div class="${i === g.me ? 'self' : ''}">${portrait(g.players[i].look, i)}<span>${esc(pname(i))}</span><i><i style="width:${100 * n / top}%;background:${color(i)}"></i>${pass ? `<u style="left:${100 * pass / top}%"></u>` : ''}</i><b>${Math.round(n)}${lang ? '\u00A0' : ''}%</b><em class="${move > 0 ? 'up' : 'down'}">${move ? `${move > 0 ? '+' : '−'}${Math.abs(move)}` : ''}</em></div>`; }).join('')}</div></div>`;
}
function reportSheet(t, g) {
  const onPlace = ['recruit', 'accident', 'campaign', 'corp', 'corp_build', 'block_ok', 'block_no', 'build', 'build_no', 'spotlight', 'freed', 'donor'];
  // Why did my votes, my money and the city change? Always said first.
  const pay = n => n ? `<b class="${n > 0 ? 'up' : 'down'}">${usd(n, 1)}</b>` : '';
  const sign = n => n ? `<b class="${n > 0 ? 'up' : 'down'}">${n > 0 ? '+' : '−'}${Math.abs(n)}</b>` : '';
  const sum = k => g.ledger.reduce((s, l) => s + l[k], 0);
  const week = g.ledger.length ? `<table class="week"><tr><th>${T('your_week')}</th><th>${icon('votes')}</th><th>${icon('money')}</th></tr>${g.ledger.map(l => `<tr><td><i class="dot f-${WHY[l[0]] ?? 'none'}"></i>${T('w_' + l[0])}</td><td>${sign(l[1])}</td><td>${pay(l[2])}</td></tr>`).join('')}<tr class="sum"><td>${T('row_total')}</td><td>${sign(sum(1)) || '0'}</td><td>${pay(sum(2)) || usd(0)}</td></tr></table>` : '';
  const city = g.city_why.length ? `<p class="cityline ${g.city < g.city_was ? 'hot' : 'nice'}">${icon('city')} <b>${T('city_change', { a: 10 * g.city_was, b: 10 * g.city })}</b> (${g.city_why.map(([k, n]) => `${T('c_' + k)} ${n > 0 ? '+' : '−'}${10 * Math.abs(n)} %`).join(', ')})</p>` : '';
  // What people think of me moved.
  const path = g.players[g.me].press ? [] : g.players[g.me].path.slice(-2), belief = path.length > 1 && path[0][1] !== path[1][1] ? `<p class="cityline ${path[1][1] < path[0][1] ? 'hot' : 'nice'}">${T('faith')} : <b>${path[0][1]} % → ${path[1][1]} %</b></p>` : '';
  const vote = g.log.filter(l => l.k === 'first_in' || l.k === 'first_out');
  const result = vote.length ? `<div class="result"><h2>${T('vote_title')}</h2><p class="soft">${T('vote_x')}</p>${vote.map(l => `<div class="${l.k}">${portrait(g.players[l.p].look, l.p)}<b>${esc(pname(l.p))}</b><i style="width:${Math.max(3, 34 * l.n / Math.max(1, vote[0].n))}%;background:${color(l.p)}"></i><span>${l.n} <b class="pct">${l.t}%</b></span><em>${T(l.k === 'first_in' ? 'qualified' : 'out')}</em></div>`).join('')}</div>` : '';
  // What touches me comes first.
  const mine = l => l.p !== g.me && l.t === g.me && !onPlace.includes(l.k) && !['divert', 'bet', 'bet_no', 'boomed', 'star', 'theme_up', 'theme_down', 'caught', 'sector', 'case', 'truth', ...HALL].includes(l.k);
  const me = g.players[g.me], planted = me.dirt?.filter(d => d[0] === 'planted' && d[1] === g.round - (t.phase === 'report' && !g.outcome ? 1 : 0)).length;
  const sins = (me.dirt ?? []).filter(d => d[0] !== 'planted' && d[1] === (g.outcome ? g.round : g.round - 1));
  const fact = (pic, html, cls = '') => `<p class="${cls}">${icon(pic)}<span>${html}</span></p>`;
  const alarms = [me.case && fact('judge', `<b>${T('case_title')}${lang ? '\u00A0' : ''}:</b> ${T('story_soon')}`, 'hot'), me.sham && fact('judge', `<b>${T('sham_title')}${lang ? '\u00A0' : ''}:</b> ${T('story_soon')}`, 'hot'), me.story && fact('fan', `<b>${T(lied(me) ? 'story_lie' : 'story_title')}</b> ${T('story_' + me.story.why, { p: me.story.by === null ? '' : who(me.story.by) })} ${T('story_soon')}`, 'hot'), planted && fact('secrets', T('planted_now'), 'hot')].filter(Boolean);
  // All the bets share one line, and the themes in the spotlight another.
  const hot = g.log.filter(l => l.k === 'bet'), stars = g.log.filter(l => l.k === 'star'), voices = t => hot.filter(h => h.t === t).length;
  // So do all the campaigns of one person, and the moves of Meridian.
  const same = l => ['recruit', 'campaign', 'spotlight', 'build_no', 'corp', 'theme_up', 'theme_down'].includes(l.k) ? g.log.filter(m => m.k === l.k && m.p === l.p) : [l];
  // The same line twice: once is enough, with how many times.
  const twins = l => g.log.filter(m => m.k === l.k && m.p === l.p && m.t === l.t && m.n === l.n);
  const lines = g.log.filter(l => !vote.includes(l) && !hot.slice(1).includes(l) && !stars.slice(1).includes(l) && same(l)[0] === l && twins(l)[0] === l).sort((a, b) => mine(b) - mine(a) || QUIET.includes(a.k) - QUIET.includes(b.k));
  const words = l => {
    const v = { n: l.n };
    if (l.p !== null) v.p = who(l.p);
    if (l.k === 'donor') v.d = `<b>${donor(l.t)}</b> (${place(l.t)})`; else if (onPlace.includes(l.k)) v.d = `<b>${[...new Set(same(l).map(m => place(m.t)))].join(', ')}</b>`; else if (l.k === 'bet') v.x = hot.map(h => `${who(h.p)} ${T('theme' + h.t)} <b>+${h.n}</b> ${T(h.n === 1 ? 'vote' : 'votes')}${voices(h.t) > 1 ? ` (${T('shared', { n: voices(h.t) })})` : ''}`).join(', '); else if (l.k === 'star') v.x = stars.map(s => `<b>${T('theme' + s.t)}</b>`).join(', '); else if (['divert', 'boomed', 'bet_no'].includes(l.k)) v.x = T('theme' + l.t); else if (HALL.includes(l.k)) v.x = hall(l.t); else if (l.k === 'caught') (v.x = T('theme' + l.t), v.w = T('bone' + l.n)); else if (['theme_up', 'theme_down'].includes(l.k)) v.x = same(l).map(m => `${T('theme' + m.t)} <b>${m.n}/5</b>`).join(', '); else if (['case', 'talk'].includes(l.k)) v.x = `<b>${T('court' + (l.k === 'case' ? l.t : l.n))}</b>`; else if (l.k === 'lean') v.x = `<b>${T('lean' + l.t)}</b>`; else if (l.k === 'skeleton') v.x = T('bone' + l.n); else if (l.k === 'sector') v.s = T('sector' + l.t); else if (l.t !== null && l.k !== 'truth') v.t = who(l.t);
    const name = l.tale ? tale(...l.tale) : '';
    return T('r_' + l.k + (l.k === 'truth' ? l.t : l.k === 'fan_no' ? l.n || 1 : l.k === 'twist' && l.p === null || ['late', 'pact_no'].includes(l.k) && !l.n ? '0' : ''), v) + (name ? ` (${name})` : '') + (twins(l).length > 1 && !['late', 'talk_void'].includes(l.k) && same(l).length === 1 ? ` <b>×${twins(l).length}</b>` : '');
  };
  const tone = l => HOT.includes(l.k) ? 'hot' : NICE.includes(l.k) ? 'nice' : '';
  // The facts of the week: my troubles, jail and trials, scandals, who attacks whom, alliances. The rest waits below.
  const near = l => mine(l) || l.p === g.me && STRIKES.includes(l.k);
  const facts = lines.filter(l => mine(l) && tone(l) && !(l.k === 'reveal' && me.story) || l.p === g.me && STRIKES.includes(l.k) || FACTS.includes(l.k) && !(l.k === 'scandal' && lines.some(m => m.k === 'skeleton' && m.p === l.p))).sort((a, b) => near(b) - near(a) || FACTS.indexOf(a.k) - FACTS.indexOf(b.k)).slice(0, 7 - alarms.length);
  const court = g.players.map((p, i) => [p.bench, i]).filter(([b, i]) => b && i !== g.me).map(([b, i]) => `${who(i)} (${T('court' + b[0]).toLowerCase()})`).join(', ');
  const blows = [...new Set(lines.filter(l => STRIKES.includes(l.k) && l.p !== null && l.t !== null && l.p !== l.t && !facts.includes(l)).map(l => `${who(l.p)} → ${who(l.t)}`))];
  const news = facts.map(l => fact(FACE[l.k] ?? 'fan', words(l), tone(l))).join('') + (court ? fact('judge', `<b>${T('fact_court')}</b> ${court}`) : '') + (blows.length ? fact('smear', `<b>${T('fact_blows')}</b> ${blows.slice(0, 6).join(', ')}${blows.length > 6 ? ' …' : ''}`) : '');
  const rest = lines.filter(l => !facts.includes(l));
  return `<h2 class="band">${T('week_title', { n: g.outcome ? g.round : g.round - 1 })}${g.outcome ? '' : `<small>${toVote(g).n > 1 ? toVote(g).n + ' ' : ''}${toVote(g).text}</small>`}</h2><div class="headlines"><h3>${icon('campaign')} ${T('facts')}</h3>${alarms.join('') + news || `<p>${T('facts_none')}</p>`}</div>
    <div>${result || race(g)}${belief}${city}${discoveries(g)}</div><div>${week}${sins.length ? `<div class="file"><b>${icon('secrets')} ${T('week_sins')}</b>${dirtList(sins)}</div>` : ''}${teamReport(g)}<details class="all" ${detailed ? 'open' : ''}><summary>${T('report')} (${rest.length})</summary><div class="lines">${rest.map(l => `<p class="${tone(l)}">${words(l)}</p>`).join('')}</div></details></div>${btn('next', t.ready[g.me] ? '✓' : T('go_on'), 'go', t.ready[g.me])}`;
}
// From the cities to the final: what each rank brings.
const gifts = l => l.map((n, k) => n ? `<b class="up">${k === 1 ? usd(n, 1) : '+' + n}${k > 2 ? ' %' : ''}</b> ${k > 2 ? T('faith') : k === 1 ? '' : icon(['votes', '', 'recruit'][k])}` : '').join(' ') || '–';
const arrivals = g => g.players.some(p => p.carry) ? `<details class="prizes"><summary>${icon('win')} ${T('final_from')}</summary>${g.players.map((p, i) => [p, i]).filter(([p]) => p.carry).sort((a, b) => a[0].carry.rank - b[0].carry.rank).map(([p, i]) => `<p>${who(i)} <span class="soft">${T('final_rank', { n: p.carry.rank + 1, c: esc(p.carry.city) })}</span><span>${gifts(p.carry.prize)}</span></p>`).join('')}<p class="soft">${T('final_past')}</p></details>` : '';
const prizes = (g, o) => S.tables.length < 2 ? '' : `<div class="prizes"><h3>${icon('win')} ${T('final_in')}</h3>${g.ranking.slice(0, S.prize.length).map((p, k) => `<p>${who(p)}${o.firsts.includes(p) || p === g.second ? ` <span class="soft">${T(p === g.second ? 'final_deputy' : 'final_mayor')}</span>` : ''}<span>${gifts(S.prize[k])}</span></p>`).join('')}<p class="soft">${S.prize.length > 1 ? `${T('final_order')} ` : ''}${T('final_past')}</p></div>`;
function endSheet(t, g) {
  const o = g.outcome, w = o.winners, first = w[0], host = S.host === S.you;
  const names = (o.kind === 'player' ? o.firsts : w.filter(i => !g.players[i].press)).map(i => esc(pname(i))).join(', ');
  const title = o.kind === 'collapse' && !w.length ? T('end_collapse0') : T('end_' + o.kind, { p: names, n: (g.players[first]?.team ?? 0) + 1 });
  const cols = ['votes', 'agenda', 'savings', 'secrets', 'total'];
  return `<div class="winner">${first !== undefined && o.kind !== 'coop' ? portrait(g.players[first].look, first) : ''}<h2>${title}</h2></div>${o.early === null ? '' : `<p class="cityline nice">${T('elected', { n: o.early })}</p>`}
    <table class="score"><tr><th></th>${cols.map(c => `<th>${T('row_' + c)}</th>`).join('')}</tr>
    ${o.rows.map(r => `<tr class="${w.includes(r.p) ? 'win' : ''}"><td>${who(r.p)}</td>${cols.map(c => `<td>${r[c]}</td>`).join('')}</tr>`).join('')}
    ${g.corp.on ? `<tr><td>Meridian</td><td colspan="4"></td><td>${g.corp.votes}</td></tr>` : ''}</table>
    ${o.deputies.length ? `<div><h3>${T('new_team', { p: who(o.mayor) })}</h3>${o.deputies.map(d => `<p>${who(d.p)} : ${T('deputy_win')} <span class="soft">(${T('deputy_' + d.why)})</span></p>`).join('')}${o.broken === null ? '' : `<p class="cityline hot">${T('seat_broken', { p: who(o.mayor), t: who(o.broken) })}</p>`}</div>` : ''}
    ${o.mayor === g.me && g.eligible.length ? `<div><h3>${T('choose_deputy')}</h3><p class="soft">${o.deputies.some(d => d.why !== 'chosen') ? `${T('choose_in', { p: o.deputies.filter(d => d.why !== 'chosen').map(d => who(d.p)).join(', ') })} ` : ''}${T('choose_deputy_x')}${S.prize.length > 1 && S.tables.length > 1 && !o.deputies.some(d => d.why !== 'chosen') ? ` <b>${T('choose_final')}</b>` : ''}</p><div class="chips">${g.eligible.map(i => btn(`seat:${i}`, `${who(i)} ${g.players[i].favours.find(f => f[0] === g.me)?.[1] ?? 0}`, o.deputies.some(d => d.p === i) ? 'on' : '')).join('')}</div></div>` : ''}
    ${prizes(g, o)}
    ${!S.all_over ? `<p>${T('wait_tables')}</p>` : host ? (S.can_final ? btn('final', T('final'), 'go') : '') + btn('lobby', T('again'), S.can_final ? '' : 'go') : `<p>${T('wait_host', { p: esc(S.members[S.host]?.name ?? '') })}</p>`}${logBox()}`;
}
// Everything that happened, to understand a game or to improve it.
// The games kept on this computer: the file name says the number, the city and the build.
let played = [], folder = '';
const loadGames = () => LOCAL || !/^(localhost|127\.)/.test(location.hostname) ? 0 : fetch('/games').then(r => r.json()).then(([f, l]) => { [folder, played] = [f, l]; if (!S) draw(); }).catch(() => {});
const gameName = n => { const [k, city, build] = n.slice(0, -5).split('_'); return `<b>${T('game_n', { n: +k })}</b> ${esc(city)} <span class="soft">${T('build_ref')} ${esc(build)}</span>`; };
function gamesSheet() {
  $('help').innerHTML = `<h2>${T('games')}</h2><p class="soft">${T('games_x')}<br><b>${esc(folder)}</b></p><div class="games">${played.map(([at, n], i) => `<p>${gameName(n)}<small>${new Date(at).toLocaleString(LANGS[lang], { dateStyle: 'medium', timeStyle: 'short' })}</small>${btn(`game:${i}`, T('read_game'))}<a class="button" href="/games/${encodeURIComponent(n)}" download="${esc(n)}">${T('download')}</a></p>`).join('')}</div>${btn('okhelp', 'OK', 'go')}`;
  if (!$('help').open) $('help').showModal();
}
// One game, week by week, as each person played it.
function gameSheet(n, log) {
  // Before, a file had one city only.
  const games = (log.games ?? [log]).filter(g => g.seats.includes('person')), g = games[0];
  const top = w => Math.max(...w.players.map(p => p.votes));
  const did = l => [...new Set(l.map(o => o[0]))].map(a => { const k = l.filter(o => o[0] === a).length; return T(PLEAS.includes(a) ? 'plea_' + a : a) + (k > 1 ? ` ×${k}` : ''); }).join(', ');
  const people = g => g.seats.map((s, i) => i).filter(i => g.seats[i] === 'person');
  $('help').innerHTML = `<h2>${gameName(n)}</h2><p class="soft">${T('title')} ${esc(log.version)}. ${T('players_n', { n: g?.seats.length ?? 0 })}, ${T('weeks_n', { n: log.settings.rounds })}.</p>${games.map(g => (games.length > 1 ? `<h3>${esc(g.city)}</h3>` : '') + people(g).map((i, k, l) => `${l.length > 1 ? `<h3>${T('person_n', { n: k + 1 })}</h3>` : ''}<p>${g.end ? T(g.end.firsts.includes(i) ? 'game_won' : g.end.winners.includes(i) ? 'game_with' : 'game_lost') : T('game_open')}</p>
    <table class="score weeks"><tr>${['col_week', 'row_votes', 'col_best', 'col_money', 'row_secrets', 'col_acts'].map(c => `<th>${T(c)}</th>`).join('')}</tr>${g.weeks.map(w => { const p = w.players[i]; return `<tr><td>${w.week}</td><td>${p.votes}</td><td>${top(w)}</td><td>${usd(p.money)}</td><td>${p.secrets + (p.bones?.length ?? 0)}</td><td>${did(p.orders)}</td></tr>`; }).join('')}</table>`).join('')).join('')}<div class="row">${btn('games', T('to_games'))}${btn('okhelp', 'OK', 'go')}</div>`;
}
const logBox = () => `<div class="logbox"><p class="soft">${T('log_x')} ${T('title')} ${S.version}</p><div class="row">${btn('log:save', T('log_save'))}${btn('log:copy', T('log_copy'))}</div></div>`;

function hear(s) {
  const p = document.createElement('p'), v = { t: s.t === null ? '' : esc(pname(s.t)) };
  if (!TEXT['say' + s.k]) return;
  p.innerHTML = `${who(s.p)} ${T('say' + s.k, v)}`;
  $('talk')?.append(p);
  beep(700, .07);
  setTimeout(() => p.remove(), 7000);
}
function showHelp() {
  $('help').innerHTML = `<h2>${T('how')}</h2><dl>${T('help').map(([a, b]) => `<div><dt>${a}</dt><dd>${b}</dd></div>`).join('')}</dl>${btn('bug', T('bug'))}${S?.table?.can_log ? logBox() : ''}${btn('okhelp', 'OK', 'go')}`;
  if (!$('help').open) $('help').showModal();
}

// ---- What the player does ----
const orders = (list, ready = false) => send({ m: 'orders', list, ready });
const DO = {
  lang() { lang = 1 - lang; save('lang', LANGS[lang]); draw(); if ($('help').open) { $('help').close(); showHelp(); } },
  help: showHelp,
  bug: bugSheet,
  bugsend() { trouble.said = $('said').value; if (S?.table?.can_log) { logTo = 'report'; send({ m: 'log' }); } else sendReport(null); },
  games: gamesSheet,
  game(i) { const n = played[i][1]; fetch(`/games/${encodeURIComponent(n)}`).then(r => r.json()).then(g => gameSheet(n, g)).catch(() => toast(T('log_no'))); },
  okhelp() { $('help').close(); },
  mute() { muted = !muted; save('muted', muted ? '1' : '0'); drawTop(); },
  look() { look = rand(); save('look', look); draw(); },
  create() { join(''); },
  back() { const s = lost(); if (!s) return draw(); store(sessionStorage, 'token', token = s.token); join(s.code); },
  log(to) { logTo = to; send({ m: 'log' }); },
  solo() { wantSolo = true; join(''); },
  join() { const c = $('code').value.trim(); if (c) join(c); else $('code').focus(); },
  leave() { send({ m: 'leave' }); S = null; keepRoom(''); document.body.style.removeProperty('--sea'); delete shown.main; draw(); setTimeout(loadGames, 600); },
  lan(i) { lan = +i; draw(); },
  copy() {
    const e = $('link'); e.select();
    (navigator.clipboard?.writeText(e.value) ?? Promise.reject()).catch(() => document.execCommand('copy')).then(() => toast(T('copied')));
  },
  mode(m) { send({ m: 'settings', s: { ...S.set, mode: m } }); },
  start() { send({ m: 'start' }); },
  final() { send({ m: 'final' }); },
  lobby() { delete shown.main; document.body.style.removeProperty('--sea'); send({ m: 'lobby' }); },
  next() { send({ m: 'next' }); },
  d(i) { open = { d: +i }; draw(); },
  // Myself: my own situation. Somebody else: their card.
  p(i) { if (+i === G().me) return DO.page(pages().includes('shield') ? 'shield' : 'info'); prey = +i; reveal = true; open = { page: 'people', p: +i }; draw(); },
  bench(i) { DO.p(i); const c = $('sheet').querySelector('.foe.on .c-lean'); c?.scrollIntoView({ block: 'center' }); c?.classList.add('look'); },
  page(k) { reveal = k === 'people'; if (k === 'people') prey = attacker() ?? prey; open = { page: k }; draw(); },
  sub(a) { const k = FAMILY[a]; open = open?.page === k ? { ...open, sub: open.sub === a ? null : a } : { page: k, sub: MANY[a] ? a : null }; draw(); },
  explain() { explain = !explain; save('explain', explain ? '1' : '0'); shownPage = ''; draw(); },
  close() { open = null; draw(); },
  swaps() { open = { swap: true }; draw(); },
  swapold(i) { open = { swap: true, old: +i }; draw(); },
  swapnew(i) { open.x = +i; draw(); },
  swap() { beep(600, .06); send({ m: 'swap', old: open.old, t: open.x }); open = { themes: true }; draw(); },
  bet(i) { open = null; beep(600, .06); send({ m: 'themes', list: [+i] }); draw(); },
  prey(i) { open = { page: 'people', p: (open.p ?? quarry(G())) === +i && open.p !== -1 ? -1 : +i }; prey = +i; reveal = true; draw(); },
  idea(p, yes) { beep(600, .06); send({ m: 'idea', p: +p, yes: yes === '1' }); },
  pick(i) { picked = picked.includes(+i) ? picked.filter(k => k !== +i) : [...picked, +i].slice(-3); draw(); },
  pickok() { send({ m: 'themes', list: picked.slice(-1) }); picked = []; },
  bonesok() { send({ m: 'bones', list: picked.map(i => G().players[G().me].offer[i]) }); picked = []; },
  corp() { open = { corp: true }; draw(); },
  box() { open = { box: true }; draw(); },
  voters() { open = { voters: true }; draw(); },
  board() { open = { board: true }; draw(); },
  story() { open = { story: true }; draw(); },
  reply(k) {
    open = null; quietly = k === 'ignore' ? storyId() : ''; beep(600, .06);
    orders([...(k === 'ignore' ? [] : [{ a: k, t: 0 }]), ...G().orders.filter(o => !ANSWERS.includes(o.a))]);
    draw();
  },
  themes() { open = { themes: true }; draw(); },
  case() { open = { case: true }; draw(); },
  plea(k) {
    open = null; mute = k === 'ignore' ? storyId() : ''; beep(600, .06);
    orders([...(k === 'ignore' ? [] : [{ a: k, t: 0 }]), ...G().orders.filter(o => !PLEAS.includes(o.a))]);
    draw();
  },
  sham() { open = { sham: true }; draw(); },
  truth(k) {
    if (k === 'ok') { open = null; calm = storyId(); return draw(); }
    const on = G().orders.findIndex(o => o.a === k);
    beep(600, .06); open = { sham: true }; calm = storyId();
    orders(on < 0 ? [...G().orders, { a: k, t: 0 }] : G().orders.filter((_, i) => i !== on));
    draw();
  },
  topic(t) { open = { page: 'win', sub: 'meeting', topic: +t }; draw(); },
  answer(p, yes) { beep(600, .06); send({ m: 'answer', from: +p, yes: yes === '1', theme: bridge }); bridge = null; },
  bridge(t) { bridge = +t; draw(); },
  choose(p) { beep(600, .06); send({ m: 'choose', p: +p, theme: bridge }); bridge = null; },
  keep(yes) { beep(600, .06); send({ m: 'keep', yes: yes === '1' }); },
  seat(p) { beep(600, .06); send({ m: 'seat', p: +p }); },
  visit(yes) { beep(600, .06); send({ m: 'visit', yes: yes === '1' }); },
  say() { open = open?.say ? null : { say: true }; draw(); },
  sayk(k) { open = { say: true, k: +k }; draw(); },
  says(k, t) { open = null; send({ m: 'say', k: +k, t: t === undefined ? null : +t }); },
  act(a, t) {
    if (!can(a, +t)) return toast(whyText(a, +t));
    // A page stays open: several actions in a row.
    if (!open?.page && !open?.box) open = null;
    beep(600, .06);
    orders([...G().orders, { a, t: +t }]);
  },
  drop(i) { orders(G().orders.filter((_, k) => k !== +i)); },
  ready() { if (!facing()) orders(G().orders, !S.table.ready[G().me]); },
};
function click(e) {
  const b = e.target.closest('[data-do]');
  // A tap beside the sheet closes it.
  if (!b && open && open !== 'stop' && e.target.closest('#stage') && !e.target.closest('#sheet')) return DO.close();
  if (!b || b.disabled) return;
  const [f, ...args] = b.dataset.do.split(':');
  DO[f](...args);
}
document.addEventListener('click', click);
document.addEventListener('keydown', e => {
  if (e.key === 'Enter' && ['code', 'name'].includes(e.target.id)) document.querySelector('.home .go, .home [data-do=join]')?.click();
  if ((e.key === 'Enter' || e.key === ' ') && e.target.matches('g.d')) { e.preventDefault(); click(e); }
  if (e.key === 'Escape' && open && open !== 'stop') DO.close();
});
document.addEventListener('input', e => { if (e.target.id === 'name') { name = e.target.value; save('name', name); } });
document.addEventListener('change', e => { const k = e.target.dataset.set; if (k) send({ m: 'settings', s: { ...S.set, [k]: +e.target.value } }); });
addEventListener('resize', () => { if (S?.table) draw(); });

let lastTick = 0;
setInterval(() => {
  const c = $('clock');
  if (!c) return;
  const left = endsAt ? Math.max(0, endsAt - Date.now()) : 0, sec = Math.ceil(left / 1000);
  // The time left: green, then orange, then red.
  const part = left / lasts;
  c.className = !endsAt ? '' : 'on ' + (part < .2 || sec <= 10 ? 'red' : part < .5 ? 'orange' : 'green');
  c.firstChild.style.width = 100 * part + '%';
  c.lastChild.textContent = endsAt ? `${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, '0')}` + (quickAt > Date.now() ? ` · ${T('quick', { k: G().quick, n: Math.ceil((quickAt - Date.now()) / 1000) })}` : '') : '';
  const hurry = S?.table?.phase === 'plan' && left > 0 && sec <= 10;
  if (hurry && sec <= 5 && sec !== lastTick) { lastTick = sec; beep(880, .05); }
}, 200);

draw();
connect();
loadGames();
if (!LOCAL) fetch('/lan').then(r => r.json()).then(u => { if (/^(localhost|127\.)/.test(location.hostname)) { lans = u; if (S) draw(); } }).catch(() => {});
