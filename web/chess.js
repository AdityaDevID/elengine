// Papan catur. Aturan dan otak ada di Rust; di sini cuma tampilan.
const GLYPH = ['', '♟', '♞', '♝', '♜', '♛', '♚'];
let picked = -1, side = 1, thinking = false;

async function paintChess(status) {
  const id = run;
  const pieces = await Promise.all(Array.from({ length: 64 }, (_, i) => call('chess_piece', i)));
  if (id !== run) return;
  const board = $('board');
  board.className = 'chess';
  board.style.gridTemplateColumns = 'repeat(8,1fr)';
  board.replaceChildren(...pieces.map((_, n) => {
    const s = side === 1 ? n : 63 - n, p = pieces[s];
    const b = document.createElement('button');
    b.className = [(s % 8 + Math.floor(s / 8)) % 2 ? 'dark' : '', p > 0 ? 'w' : 'b', s === picked ? 'sel' : ''].join(' ');
    b.textContent = p ? GLYPH[Math.abs(p)] + '\uFE0E' : '';
    b.ariaLabel = 'abcdefgh'[s % 8] + (8 - Math.floor(s / 8));
    b.onclick = () => tapChess(s, p);
    return b;
  }));
  $('status').textContent = status;
}
const OVER = ['', 'Skakmat', 'Stalemate, seri.', 'Seri.'];
async function tapChess(s, p) {
  if (thinking || over) return;
  if (p * side > 0) { picked = s; return paintChess('Pilih petak tujuan.'); }
  if (picked < 0) return;
  const from = picked;
  picked = -1;
  if (!await call('chess_play', from, s, Number($('promo').value))) return paintChess('Langkah itu tidak sah.');
  const st = await call('chess_status');
  if (st >= 1 && st <= 3) { over = true; return paintChess(st === 1 ? 'Skakmat, kamu menang!' : OVER[st]); }
  await botChess();
}
async function botChess() {
  const id = run;
  thinking = true;
  await paintChess('Bot berpikir…');
  await call('chess_bot', Number($('level').value), 1 + Math.random() * 1e9 | 0);
  const st = await call('chess_status');
  if (id !== run) return;
  thinking = false;
  over = st >= 1 && st <= 3;
  await paintChess(st === 1 ? 'Skakmat, bot menang.' : st === 4 ? 'Skak! Giliran kamu.' : OVER[st] || 'Giliran kamu.');
}
async function startChess(botFirst) {
  picked = -1; thinking = false; over = false;
  side = botFirst ? -1 : 1;
  await call('chess_reset');
  if (botFirst) await botChess(); else await paintChess('Giliran kamu (putih).');
}
