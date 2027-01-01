const $ = id => document.getElementById(id);
let ready, game = 'ttt', cells, turn, over, run = 0;
const W = () => game === 'ttt' ? 3 : 7, H = () => game === 'ttt' ? 3 : 6;
const K = () => game === 'ttt' ? 3 : 4;

// cells: baris 0 = paling atas. Pemain 1 selalu jalan dulu.
function winner(p) {
  return cells.some((v, i) => v === p && [[1,0],[0,1],[1,1],[1,-1]].some(([dx, dy]) => {
    for (let n = 1; n < K(); n++) {
      const x = i % W() + dx * n, y = Math.floor(i / W()) + dy * n;
      if (x < 0 || x >= W() || y < 0 || y >= H() || cells[y * W() + x] !== p) return false;
    }
    return true;
  }));
}
function bitboards() {
  let me = 0n, all = 0n;
  cells.forEach((v, i) => {
    if (!v) return;
    const x = i % W(), y = Math.floor(i / W());
    const bit = 1n << BigInt(game === 'ttt' ? i : x * 7 + (5 - y));
    all |= bit;
    if (v === turn) me |= bit;
  });
  return [me, all];
}
function target(i) {
  if (game === 'ttt') return cells[i] ? -1 : i;
  for (let y = 5; y >= 0; y--) if (!cells[y * 7 + i % 7]) return y * 7 + i % 7;
  return -1;
}
function draw(msg) {
  $('board').className = '';
  $('status').textContent = msg;
  $('board').style.gridTemplateColumns = `repeat(${W()},1fr)`;
  $('board').replaceChildren(...cells.map((v, i) => {
    const b = document.createElement('button');
    b.className = v ? 'p' + v : '';
    b.textContent = game === 'ttt' && v ? (v === 1 ? 'X' : 'O') : '';
    b.ariaLabel = `baris ${Math.floor(i / W()) + 1} kolom ${i % W() + 1}: ${v ? 'terisi pemain ' + v : 'kosong'}`;
    b.onclick = () => human(i);
    return b;
  }));
}
let botTurn = false;
function move(i) {
  cells[i] = turn;
  if (winner(turn)) { over = true; return draw(botTurn ? 'Bot menang.' : 'Kamu menang!'); }
  if (cells.every(Boolean)) { over = true; return draw('Seri.'); }
  turn = 3 - turn;
  botTurn = !botTurn;
  draw(botTurn ? 'Bot berpikir…' : 'Giliran kamu.');
  if (botTurn) bot();
}
// Otak jalan di Web Worker supaya layar tidak macet.
const worker = new Worker('worker.js');
const waiting = [];
worker.onmessage = e => {
  if (e.data === 'ready') { ready = true; reset(); return; }
  waiting.shift()(e.data);
};
worker.onerror = () => $('status').textContent = 'Gagal memuat otak. Pastikan elengine.wasm ada.';
const call = (fn, ...args) => new Promise(done => { waiting.push(done); worker.postMessage([fn, args]); });

async function bot() {
  const id = run;
  const [me, all] = bitboards();
  const m = game === 'ttt' ? await call('ttt_best', Number(me), Number(all)) : await call('c4_best', me, all, 4000000);
  if (id === run) move(game === 'ttt' ? m : target(m));
}

const NAMES = [...'URFDLB'].flatMap(f => [f, f + '2', f + "'"]);
let busy = false;

async function turnCube(moves, msg) {
  if (busy) return;
  busy = true;
  const id = run;
  for (const m of moves) {
    if (id !== run) break;
    await call('rubik_move', m);
    $('status').textContent = msg;
    await animateTurn(m);
  }
  busy = false;
}
async function solve() {
  if (busy || editing) return;
  busy = true;
  const id = run, sol = [];
  $('status').textContent = 'Mencari solusi…';
  for (let i = 0; ; i++) {
    const m = await call('rubik_solution', i);
    if (m < 0) break;
    sol.push(m);
  }
  busy = false;
  if (id !== run) return;
  steps = sol;
  $('status').textContent = sol.length ? `Terpendek dari ${await call('rubik_found')} solusi: ${sol.length} langkah: ${sol.map(m => NAMES[m]).join(' ')}. Tekan Langkah.` : 'Sudah selesai.';
}
// Satu langkah per tekan, supaya bisa diikuti di kubus asli.
async function step() {
  if (busy || !steps.length) return;
  const m = steps.shift();
  await turnCube([m], `${NAMES[m]} (sisa ${steps.length})`);
}
const scramble = () => (steps = [], !editing) && turnCube(Array.from({ length: 20 }, () => Math.random() * 18 | 0), 'Diacak.');
function add(text, onclick) {
  const b = document.createElement('button');
  b.textContent = text; b.onclick = onclick;
  $('cube').append(b);
}
add('Acak', scramble);
add('Selesaikan', solve);
add('Langkah ▶', step);
add('Isi warna', editCube);
[...'URFDLB'].forEach((f, n) => {
  const turn = m => () => { if (!editing) { steps = []; turnCube([m], ''); } };
  add(f, turn(n * 3)); add(f + "'", turn(n * 3 + 2));
});

function human(i) {
  if (!ready || over || botTurn) return;
  const t = target(i);
  if (t >= 0) move(t);
}
function reset(botFirst = false) {
  if (!ready) return;
  run++;
  for (const id of ['ttt', 'c4', 'rubik', 'chess', 'rv']) $(id).ariaPressed = id === game;
  steps = []; showEditor(false);
  $('opts').hidden = game !== 'chess';
  $('cube').hidden = game !== 'rubik';
  $('first').hidden = game === 'rubik';
  $('board').hidden = game === 'rubik';
  $('scene').hidden = game !== 'rubik';
  if (game === 'rv') { startReversi(botFirst); return; }
  if (game === 'chess') { startChess(botFirst); return; }
  if (game === 'rubik') { call('rubik_reset'); paintCube(); $('status').textContent = 'Acak, lalu Selesaikan. Geser kubus untuk memutar pandangan.'; return; }
  cells = Array(W() * H()).fill(0);
  turn = 1; over = false; botTurn = botFirst;
  draw(botFirst ? 'Bot berpikir…' : 'Giliran kamu.');
  if (botFirst) bot();
}
$('ttt').onclick = () => { game = 'ttt'; reset(); };
$('c4').onclick = () => { game = 'c4'; reset(); };
$('new').onclick = () => reset();
$('first').onclick = () => reset(true);
$('rubik').onclick = () => { game = 'rubik'; reset(); };
$('chess').onclick = () => { game = 'chess'; reset(); };
