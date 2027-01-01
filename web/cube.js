// Kubus 3D dari 54 stiker. Urutan sisi: U R F D L B (koordinat CSS: y ke bawah).
const COLORS = ['#f8f9fa', '#e03131', '#2f9e44', '#ffd43b', '#f76707', '#1971c2'];
const NORMAL = [[0,-1,0],[1,0,0],[0,0,1],[0,1,0],[-1,0,0],[0,0,-1]];
const RIGHT = [[1,0,0],[0,0,-1],[1,0,0],[1,0,0],[0,0,1],[-1,0,0]];
const DOWN = [[0,0,1],[0,1,0],[0,1,0],[0,0,-1],[0,1,0],[0,1,0]];
let stickers = [];

function buildCube() {
  stickers = Array.from({ length: 54 }, (_, i) => {
    const f = Math.floor(i / 9), x = i % 3 - 1, y = Math.floor(i % 9 / 3) - 1;
    const pos = [0, 1, 2].map(k => RIGHT[f][k] * x + DOWN[f][k] * y + NORMAL[f][k] * 1.5);
    const el = document.createElement('i');
    const base = `matrix3d(${RIGHT[f]},0,${DOWN[f]},0,${NORMAL[f]},0,${pos.map(v => v * 56)},1)`;
    el.style.transform = base;
    document.getElementById('cube3d').append(el);
    return { el, pos, base };
  });
  let view = [-28, -35], last = null;
  const scene = document.getElementById('scene');
  scene.onpointerdown = e => { last = [e.clientX, e.clientY]; scene.setPointerCapture(e.pointerId); };
  scene.onpointerup = scene.onpointercancel = () => last = null;
  scene.onpointermove = e => {
    if (!last) return;
    view = [view[0] - (e.clientY - last[1]) / 2, view[1] + (e.clientX - last[0]) / 2];
    last = [e.clientX, e.clientY];
    document.getElementById('cube3d').style.transform = `rotateX(${view[0]}deg) rotateY(${view[1]}deg)`;
  };
}

async function paintCube() {
  if (!stickers.length) buildCube();
  const colors = await Promise.all(stickers.map((_, i) => call('rubik_facelet', i)));
  colors.forEach((c, i) => stickers[i].el.style.background = COLORS[c]);
}

// Putar satu lapis, lalu warnai ulang sesuai keadaan dari Rust.
async function animateTurn(m) {
  const n = NORMAL[Math.floor(m / 3)], deg = [90, 180, -90][m % 3];
  const moving = stickers.filter(s => s.pos[0] * n[0] + s.pos[1] * n[1] + s.pos[2] * n[2] > 0.5);
  const anims = moving.map(s => s.el.animate(
    [{ transform: `rotate3d(${n},0deg) ${s.base}` }, { transform: `rotate3d(${n},${deg}deg) ${s.base}` }],
    { duration: 220, fill: 'forwards' }));
  await Promise.all(anims.map(a => a.finished));
  await paintCube();
  anims.forEach(a => a.cancel());
}
