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

const COLORS = ['#f8f9fa', '#e03131', '#2f9e44', '#ffd43b', '#f76707', '#1971c2'];
const NAMES = [...'URFDLB'].flatMap(f => [f, f + '2', f + "'"]);
let busy = false;

async function drawCube(msg) {
  const colors = await Promise.all(Array.from({ length: 54 }, (_, i) => call('rubik_facelet', i)));
  if (game !== 'rubik') return;
  $('status').textContent = msg;
  $('board').style.gridTemplateColumns = 'repeat(12,1fr)';
  // posisi tiap sisi pada jaring kubus: [kolom, baris]
  const at = [[3,0],[6,3],[3,3],[3,6],[0,3],[9,3]];
  $('board').replaceChildren(...colors.map((c, i) => {
    const b = document.createElement('button');
    const [x, y] = at[Math.floor(i / 9)];
    b.className = 's';
    b.style.background = COLORS[c];
    b.style.gridColumn = x + i % 3 + 1;
    b.style.gridRow = y + Math.floor(i % 9 / 3) + 1;
    b.ariaLabel = 'stiker ' + 'URFDLB'[c];
    return b;
  }));
}
async function turnCube(moves, msg) {
  if (busy) return;
  busy = true;
  const id = run;
  for (const m of moves) {
    if (id !== run) break;
    await call('rubik_move', m);
    await drawCube(msg);
    await new Promise(r => setTimeout(r, 120));
  }
  busy = false;
}
async function solve() {
  if (busy) return;
  busy = true;
  const id = run, sol = [];
  $('status').textContent = 'Mencari solusi…';
  for (let i = 0; ; i++) {
    const m = await call('rubik_solution', i);
    if (m < 0) break;
    sol.push(m);
  }
  busy = false;
  if (id === run) turnCube(sol, `${sol.length} langkah: ${sol.map(m => NAMES[m]).join(' ')}`);
}
const scramble = () => turnCube(Array.from({ length: 20 }, () => Math.random() * 18 | 0), 'Diacak.');
function add(text, onclick) {
  const b = document.createElement('button');
  b.textContent = text; b.onclick = onclick;
  $('cube').append(b);
}
add('Acak', scramble);
add('Selesaikan', solve);
[...'URFDLB'].forEach((f, n) => { add(f, () => turnCube([n * 3], '')); add(f + "'", () => turnCube([n * 3 + 2], '')); });

function human(i) {
  if (!ready || over || botTurn) return;
  const t = target(i);
  if (t >= 0) move(t);
}
function reset(botFirst = false) {
  if (!ready) return;
  run++;
  for (const id of ['ttt', 'c4', 'rubik']) $(id).ariaPressed = id === game;
  $('cube').hidden = game !== 'rubik';
  $('first').hidden = game === 'rubik';
  if (game === 'rubik') { call('rubik_reset'); drawCube('Acak, lalu tekan Selesaikan.'); return; }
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
