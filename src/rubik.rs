//! Solver Rubik dua fase (Kociemba). Urutan sisi: U R F D L B; langkah = sisi*3 + (putaran-1).
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct Cube { cp: [u8; 8], co: [u8; 8], ep: [u8; 12], eo: [u8; 12] }

pub const SOLVED: Cube = Cube { cp: [0,1,2,3,4,5,6,7], co: [0; 8], ep: [0,1,2,3,4,5,6,7,8,9,10,11], eo: [0; 12] };

const BASE: [Cube; 6] = [
    Cube { cp: [3,0,1,2,4,5,6,7], co: [0;8], ep: [3,0,1,2,4,5,6,7,8,9,10,11], eo: [0;12] },
    Cube { cp: [4,1,2,0,7,5,6,3], co: [2,0,0,1,1,0,0,2], ep: [8,1,2,3,11,5,6,7,4,9,10,0], eo: [0;12] },
    Cube { cp: [1,5,2,3,0,4,6,7], co: [1,2,0,0,2,1,0,0], ep: [0,9,2,3,4,8,6,7,1,5,10,11], eo: [0,1,0,0,0,1,0,0,1,1,0,0] },
    Cube { cp: [0,1,2,3,5,6,7,4], co: [0;8], ep: [0,1,2,3,5,6,7,4,8,9,10,11], eo: [0;12] },
    Cube { cp: [0,2,6,3,4,1,5,7], co: [0,1,2,0,0,2,1,0], ep: [0,1,10,3,4,5,9,7,8,2,6,11], eo: [0;12] },
    Cube { cp: [0,1,3,7,4,5,2,6], co: [0,0,1,2,0,0,2,1], ep: [0,1,2,11,4,5,6,10,8,9,3,7], eo: [0,0,0,1,0,0,0,1,0,0,1,1] },
];
const C: [[usize; 3]; 8] = [[8,9,20],[6,18,38],[0,36,47],[2,45,11],[29,26,15],[27,44,24],[33,53,42],[35,17,51]];
const E: [[usize; 2]; 12] = [[5,10],[7,19],[3,37],[1,46],[32,16],[28,25],[30,43],[34,52],[23,12],[21,41],[50,39],[48,14]];
const ALL: [u8; 18] = [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17];
const P2: [u8; 10] = [0,1,2,4,7,9,10,11,13,16];

impl Cube {
    fn inverse(&self) -> Cube {
        let mut r = SOLVED;
        for i in 0..8 { let j = self.cp[i] as usize; r.cp[j] = i as u8; r.co[j] = (3 - self.co[i]) % 3; }
        for i in 0..12 { let j = self.ep[i] as usize; r.ep[j] = i as u8; r.eo[j] = self.eo[i]; }
        r
    }

    pub fn apply(&mut self, m: u8) {
        let t = BASE[m as usize / 3];
        for _ in 0..=m % 3 {
            let a = *self;
            for i in 0..8 { let j = t.cp[i] as usize; self.cp[i] = a.cp[j]; self.co[i] = (a.co[j] + t.co[i]) % 3; }
            for i in 0..12 { let j = t.ep[i] as usize; self.ep[i] = a.ep[j]; self.eo[i] = (a.eo[j] + t.eo[i]) % 2; }
        }
    }

    /// Warna (indeks sisi) untuk 54 stiker.
    pub fn facelets(&self) -> [u8; 54] {
        let mut f = [0u8; 54];
        for (i, v) in f.iter_mut().enumerate() { *v = (i / 9) as u8; }
        for i in 0..8 { for n in 0..3 { f[C[i][(n + self.co[i] as usize) % 3]] = (C[self.cp[i] as usize][n] / 9) as u8; } }
        for i in 0..12 { for n in 0..2 { f[E[i][(n + self.eo[i] as usize) % 2]] = (E[self.ep[i] as usize][n] / 9) as u8; } }
        f
    }

    /// Kebalikan `facelets`: bangun kubus dari warna stiker, tolak kalau mustahil.
    pub fn from_facelets(f: &[u8; 54]) -> Result<Cube, u32> {
        if (0..6).any(|c| f.iter().filter(|&&x| x == c).count() != 9) { return Err(1); }
        if (0..6).any(|i| f[i * 9 + 4] != i as u8) { return Err(2); }
        let mut cube = SOLVED;
        let mut used = [false; 20];
        for i in 0..8 {
            let found = (0..8).flat_map(|j| (0..3).map(move |o| (j, o)))
                .find(|&(j, o)| (0..3).all(|n| f[C[i][(n + o) % 3]] == (C[j][n] / 9) as u8));
            let (j, o) = found.ok_or(3u32)?;
            if std::mem::replace(&mut used[j], true) { return Err(3); }
            cube.cp[i] = j as u8; cube.co[i] = o as u8;
        }
        for i in 0..12 {
            let found = (0..12).flat_map(|j| (0..2).map(move |o| (j, o)))
                .find(|&(j, o)| (0..2).all(|n| f[E[i][(n + o) % 2]] == (E[j][n] / 9) as u8));
            let (j, o) = found.ok_or(4u32)?;
            if std::mem::replace(&mut used[8 + j], true) { return Err(4); }
            cube.ep[i] = j as u8; cube.eo[i] = o as u8;
        }
        let odd = |p: &[u8]| (0..p.len()).flat_map(|i| (i + 1..p.len()).map(move |j| (i, j))).filter(|&(i, j)| p[i] > p[j]).count() % 2;
        if cube.co.iter().map(|&x| x as u32).sum::<u32>() % 3 != 0 { return Err(5); }
        if cube.eo.iter().map(|&x| x as u32).sum::<u32>() % 2 != 0 { return Err(6); }
        if odd(&cube.cp) != odd(&cube.ep) { return Err(7); }
        Ok(cube)
    }
}

fn pack(v: impl Iterator<Item = u8>) -> u64 { v.fold(0, |k, x| k * 16 + x as u64) }

/// Satu koordinat: tabel transisi, dibangun dengan BFS dari keadaan selesai (id 0).
fn coord(moves: &[u8], key: impl Fn(&Cube) -> u64) -> (Vec<Vec<u16>>, HashMap<u64, u16>) {
    let mut ids = HashMap::from([(key(&SOLVED), 0u16)]);
    let (mut reps, mut next) = (vec![SOLVED], Vec::new());
    let mut i = 0;
    while i < reps.len() {
        let row = moves.iter().map(|&m| {
            let mut c = reps[i];
            c.apply(m);
            let n = ids.len() as u16;
            *ids.entry(key(&c)).or_insert_with(|| { reps.push(c); n })
        }).collect();
        next.push(row);
        i += 1;
    }
    (next, ids)
}

type Table = Vec<Vec<u16>>;

/// Jarak minimum ke selesai untuk pasangan dua koordinat.
fn prune(a: &Table, b: &Table) -> Vec<u8> {
    let mut d = vec![255u8; a.len() * b.len()];
    d[0] = 0;
    let mut queue = vec![(0usize, 0usize)];
    let mut i = 0;
    while i < queue.len() {
        let (x, y) = queue[i];
        for m in 0..a[x].len() {
            let (p, q) = (a[x][m] as usize, b[y][m] as usize);
            if d[p * b.len() + q] == 255 {
                d[p * b.len() + q] = d[x * b.len() + y] + 1;
                queue.push((p, q));
            }
        }
        i += 1;
    }
    d
}

struct Phase { t: [Table; 3], d: [Vec<u8>; 2], moves: &'static [u8] }

impl Phase {
    /// Koordinat ketiga (indeks 2) dipakai bersama oleh kedua tabel pruning.
    fn new(t: [Table; 3], moves: &'static [u8]) -> Self {
        let d = [prune(&t[0], &t[2]), prune(&t[1], &t[2])];
        Phase { t, d, moves }
    }
    fn search(&self, s: [usize; 3], depth: u8, path: &mut Vec<u8>, done: &mut dyn FnMut(&mut Vec<u8>) -> bool) -> bool {
        let n = self.t[2].len();
        let h = self.d[0][s[0] * n + s[2]].max(self.d[1][s[1] * n + s[2]]);
        if h > depth { return false; }
        if depth == 0 { return done(path); }
        for (i, &m) in self.moves.iter().enumerate() {
            if let Some(&l) = path.last() {
                let (f, lf) = (m / 3, l / 3);
                if f == lf || f + 3 == lf { continue; }
            }
            path.push(m);
            let s2 = [0, 1, 2].map(|k| self.t[k][s[k]][i] as usize);
            if self.search(s2, depth - 1, path, done) { return true; }
            path.pop();
        }
        false
    }
}

/// Gabungkan putaran berurutan di sisi yang sama, mis. R R2 jadi R'.
fn simplify(moves: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    for &m in moves {
        match out.last() {
            Some(&l) if l / 3 == m / 3 => {
                out.pop();
                let turns = (l % 3 + m % 3 + 2) % 4;
                if turns != 0 { out.push(m / 3 * 3 + turns - 1); }
            }
            _ => out.push(m),
        }
    }
    out
}

pub struct Solver { one: Phase, two: Phase, ids: [HashMap<u64, u16>; 6] }

fn keys(c: &Cube) -> [u64; 6] {
    [
        pack(c.co.into_iter()),
        pack(c.eo.into_iter()),
        pack(c.ep.iter().map(|&e| (e >= 8) as u8)),
        pack(c.cp.into_iter()),
        pack(c.ep[..8].iter().copied()),
        pack(c.ep[8..].iter().copied()),
    ]
}

impl Solver {
    pub fn new() -> Self {
        let [a, b, c] = [0, 1, 2].map(|k| coord(&ALL, move |x| keys(x)[k]));
        let [d, e, f] = [3, 4, 5].map(|k| coord(&P2, move |x| keys(x)[k]));
        Solver {
            one: Phase::new([a.0, b.0, c.0], &ALL),
            two: Phase::new([d.0, e.0, f.0], &P2),
            ids: [a.1, b.1, c.1, d.1, e.1, f.1],
        }
    }

    fn locate(&self, c: &Cube, from: usize) -> [usize; 3] {
        let k = keys(c);
        [0, 1, 2].map(|i| self.ids[from + i][&k[from + i]] as usize)
    }

    /// Bandingkan banyak solusi (dari kubus dan kebalikannya), ambil yang terpendek.
    /// Mengembalikan (solusi, jumlah solusi yang ditemukan).
    pub fn solve(&self, cube: Cube) -> (Vec<u8>, u32) {
        let mut best: Vec<u8> = Vec::new();
        let (mut limit, mut found) = (24usize, 0u32);
        if cube.facelets() == SOLVED.facelets() { return (best, 0); }
        for inverted in [false, true] {
            let c0 = if inverted { cube.inverse() } else { cube };
            let start = self.locate(&c0, 0);
            let mut tries = 0u32;
            for total in 0..=12u8 {
                let stop = self.one.search(start, total, &mut Vec::new(), &mut |first| {
                    tries += 1;
                    if first.len() >= limit || tries > 2500 { return true; }
                    let mut c = c0;
                    first.iter().for_each(|&m| c.apply(m));
                    let s = self.locate(&c, 3);
                    let mut rest = Vec::new();
                    for d in 0..=11.min(limit - 1 - first.len()) as u8 {
                        if self.two.search(s, d, &mut rest, &mut |_| true) {
                            let all: Vec<u8> = first.iter().chain(rest.iter()).copied().collect();
                            let mut sol = simplify(&all);
                            if inverted { sol = sol.iter().rev().map(|&m| m / 3 * 3 + 2 - m % 3).collect(); }
                            found += 1;
                            if sol.len() < limit { limit = sol.len(); best = sol; }
                            break;
                        }
                    }
                    false
                });
                if stop { break; }
            }
        }
        (best, found)
    }

}
