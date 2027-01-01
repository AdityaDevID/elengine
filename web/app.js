const $ = id => document.getElementById(id);
let wasm, game = 'ttt', cells, turn, over, run = 0;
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
  for (const id of ['ttt', 'c4']) $(id).ariaPressed = id === game;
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
function bot() {
  const id = run;
  setTimeout(() => {
    if (id !== run) return;
    const [me, all] = bitboards();
    const m = game === 'ttt' ? wasm.ttt_best(Number(me), Number(all)) : wasm.c4_best(me, all, 600000);
    move(game === 'ttt' ? m : target(m));
  }, 50);
}
function human(i) {
  if (!wasm || over || botTurn) return;
  const t = target(i);
  if (t >= 0) move(t);
}
function reset(botFirst = false) {
  run++;
  cells = Array(W() * H()).fill(0);
  turn = 1; over = false; botTurn = botFirst;
  draw(botFirst ? 'Bot berpikir…' : 'Giliran kamu.');
  if (botFirst) bot();
}
$('ttt').onclick = () => { game = 'ttt'; reset(); };
$('c4').onclick = () => { game = 'c4'; reset(); };
$('new').onclick = () => reset();
$('first').onclick = () => wasm && reset(true);

fetch('elengine.wasm')
  .then(r => { if (!r.ok) throw Error(r.status); return r.arrayBuffer(); })
  .then(b => WebAssembly.instantiate(b))
  .then(m => { wasm = m.instance.exports; reset(); })
  .catch(e => $('status').textContent = 'Gagal memuat elengine.wasm: ' + e.message);
