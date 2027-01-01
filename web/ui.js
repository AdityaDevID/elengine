// Dashboard, sidebar, pencarian, statistik, dan saran langkah.
const GAMES = [
  ['ttt', 'Tic Tac Toe', '❌', 'Klasik 3×3. Bot tidak bisa kalah.'],
  ['c4', 'Connect Four', '🔴', 'Susun empat bidak sebaris.'],
  ['chess', 'Catur', '♟️', 'Tiga level kesulitan.'],
  ['rv', 'Reversi', '⚫', 'Jepit dan balik bidak lawan.'],
  ['rubik', 'Rubik', '🧊', 'Kubus 3D dan solver.'],
];
let stats = {}, counted = false;
try { stats = JSON.parse(localStorage.getItem('elengine-stats')) || {}; } catch {}

function show(view) {
  $('home').hidden = view !== 'home';
  $('play').hidden = view === 'home';
  document.body.classList.remove('menu');
  $('title').textContent = view === 'home' ? 'Dashboard' : GAMES.find(g => g[0] === game)[1];
  $('hint').hidden = view === 'home' || game === 'rubik';
  if (view === 'home') cards();
}
function openGame(id) {
  if (!ready) return;
  game = id; counted = false; reset(); show('play');
}
function cards() {
  const q = $('search').value.toLowerCase();
  $('cards').replaceChildren(...GAMES.filter(g => (g[1] + g[3]).toLowerCase().includes(q)).map(([id, name, icon, about]) => {
    const b = document.createElement('button');
    const s = stats[id] || [0, 0, 0];
    b.innerHTML = `<span>${icon}</span><b>${name}</b><small>${about}</small><small>${id === 'rubik' ? 'Solver' : `${s[0]} menang · ${s[1]} kalah · ${s[2]} seri`}</small>`;
    b.onclick = () => openGame(id);
    return b;
  }));
  const total = [0, 1, 2].map(i => Object.values(stats).reduce((n, s) => n + s[i], 0));
  $('total').textContent = `Total: ${total[0]} menang, ${total[1]} kalah, ${total[2]} seri`;
}
new MutationObserver(() => {
  const t = $('status').textContent.toLowerCase();
  const r = t.includes('kamu menang') ? 0 : t.includes('bot menang') ? 1 : t.includes('seri.') ? 2 : -1;
  if (r < 0) counted = false;
  else if (!counted) {
    counted = true;
    (stats[game] ||= [0, 0, 0])[r]++;
    try { localStorage.setItem('elengine-stats', JSON.stringify(stats)); } catch {}
  }
}).observe($('status'), { childList: true });

async function hint() {
  if (over) return;
  const id = run;
  let to, from;
  if (game === 'chess') {
    if (thinking) return;
    const m = await call('chess_hint', 300000);
    from = m >> 6; to = m & 63;
    if (side !== 1) { from = 63 - from; to = 63 - to; }
  } else if (game === 'rv') {
    if (rvBusy) return;
    to = await call('rv_best', rv[rvTurn], rv[1 - rvTurn], 150000);
  } else {
    if (botTurn) return;
    const [me, all] = bitboards();
    to = game === 'ttt' ? await call('ttt_best', Number(me), Number(all)) : target(await call('c4_best', me, all, 600000));
  }
  if (id !== run) return;
  for (const i of [from, to]) if (i !== undefined) $('board').children[i]?.classList.add('hint');
}
$('hint').onclick = hint;
$('dash').onclick = () => show('home');
$('menu').onclick = () => document.body.classList.toggle('menu');
$('search').oninput = () => show('home');
for (const [id] of GAMES) $(id).onclick = () => openGame(id);
show('home');
