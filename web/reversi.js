// Reversi. Bitboard disimpan di sini, aturan dan otak di Rust.
let rv = [0n, 0n], rvTurn = 0, rvYou = 0, rvBusy = false, rvMark = -1;
const u64 = x => BigInt.asUintN(64, x);
const ones = x => x.toString(2).split('1').length - 1;

async function paintReversi(msg) {
  const id = run;
  const legal = u64(await call('rv_legal', rv[rvTurn], rv[1 - rvTurn]));
  if (id !== run || game !== 'rv') return;
  const board = $('board');
  board.className = 'rv';
  board.style.gridTemplateColumns = 'repeat(8,1fr)';
  board.replaceChildren(...Array.from({ length: 64 }, (_, i) => {
    const b = document.createElement('button');
    const v = rv[0] >> BigInt(i) & 1n ? 'p1' : rv[1] >> BigInt(i) & 1n ? 'p2' : '';
    b.className = v || (rvTurn === rvYou && legal >> BigInt(i) & 1n ? 'can' : '');
    if (i === rvMark) b.className += ' hint';
    b.ariaLabel = 'petak ' + (i + 1);
    b.onclick = () => { if (!rvBusy && !over && rvTurn === rvYou && legal >> BigInt(i) & 1n) playReversi(i); };
    return b;
  }));
  $('status').textContent = `${msg} (kamu ${ones(rv[rvYou])}, bot ${ones(rv[1 - rvYou])})`;
}
async function playReversi(s) {
  const id = run;
  rvBusy = true; rvMark = -1;
  const f = u64(await call('rv_flips', rv[rvTurn], rv[1 - rvTurn], s));
  rv[rvTurn] |= f | 1n << BigInt(s);
  rv[1 - rvTurn] &= ~f;
  rvTurn = 1 - rvTurn;
  if (!u64(await call('rv_legal', rv[rvTurn], rv[1 - rvTurn]))) {
    rvTurn = 1 - rvTurn;
    if (!u64(await call('rv_legal', rv[rvTurn], rv[1 - rvTurn]))) {
      over = true;
      const d = ones(rv[rvYou]) - ones(rv[1 - rvYou]);
      return paintReversi(d > 0 ? 'Kamu menang!' : d < 0 ? 'Bot menang.' : 'Seri.');
    }
  }
  if (id !== run) return;
  if (rvTurn === rvYou) { rvBusy = false; return paintReversi('Giliran kamu.'); }
  await paintReversi('Bot berpikir…');
  const m = await call('rv_best', rv[rvTurn], rv[1 - rvTurn], 150000);
  if (id === run) await playReversi(m);
}
async function startReversi(botFirst) {
  rv = [1n << 28n | 1n << 35n, 1n << 27n | 1n << 36n];
  rvTurn = 0; rvYou = botFirst ? 1 : 0; rvBusy = botFirst; rvMark = -1; over = false;
  await paintReversi(botFirst ? 'Bot berpikir…' : 'Giliran kamu.');
  if (botFirst) playReversi(await call('rv_best', rv[0], rv[1], 150000));
}
