//! Catur: aturan lengkap + alpha-beta, quiescence, iterative deepening.
//! Petak 0 = a8, 63 = h1. Bidak 1..6 = P N B R Q K; positif putih, negatif hitam.

use std::collections::HashMap;

pub const MATE: i32 = 30_000;
const KNIGHT: [(i32, i32); 8] = [(1,2),(2,1),(-1,2),(-2,1),(1,-2),(2,-1),(-1,-2),(-2,-1)];
const LINE: [(i32, i32); 4] = [(1,0),(-1,0),(0,1),(0,-1)];
const DIAG: [(i32, i32); 4] = [(1,1),(1,-1),(-1,1),(-1,-1)];

#[derive(Clone, Copy, PartialEq)]
pub struct Pos { pub b: [i8; 64], pub side: i8, castle: u8, ep: u8, pub half: u8 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Move { pub from: u8, pub to: u8, pub promo: i8 }

fn off(s: usize, (dx, dy): (i32, i32)) -> Option<usize> {
    let (x, y) = (s as i32 % 8 + dx, s as i32 / 8 + dy);
    ((0..8).contains(&x) && (0..8).contains(&y)).then(|| (y * 8 + x) as usize)
}

impl Pos {
    pub fn start() -> Pos {
        let mut b = [0i8; 64];
        for (x, p) in [4, 2, 3, 5, 6, 3, 2, 4].into_iter().enumerate() {
            b[x] = -p; b[8 + x] = -1; b[48 + x] = 1; b[56 + x] = p;
        }
        Pos { b, side: 1, castle: 15, ep: 64, half: 0 }
    }

    /// Apakah petak `s` diserang warna `by`.
    fn attacked(&self, s: usize, by: i8) -> bool {
        let is = |t: Option<usize>, p: i8| t.is_some_and(|t| self.b[t] == p * by);
        // pion penyerang berada "di belakang" petak, dilihat dari arah majunya
        if is(off(s, (-1, by as i32)), 1) || is(off(s, (1, by as i32)), 1) { return true; }
        if KNIGHT.iter().any(|&d| is(off(s, d), 2)) { return true; }
        if LINE.iter().chain(&DIAG).any(|&d| is(off(s, d), 6)) { return true; }
        for (dirs, p) in [(LINE, 4), (DIAG, 3)] {
            for d in dirs {
                let mut t = off(s, d);
                while let Some(i) = t {
                    let q = self.b[i] * by;
                    if self.b[i] != 0 { if q == p || q == 5 { return true; } break; }
                    t = off(i, d);
                }
            }
        }
        false
    }

    pub fn in_check(&self, side: i8) -> bool {
        self.b.iter().position(|&p| p == 6 * side).is_some_and(|k| self.attacked(k, -side))
    }

    fn pseudo(&self) -> Vec<Move> {
        let mut out = Vec::with_capacity(48);
        let me = self.side;
        for s in 0..64 {
            let p = self.b[s] * me;
            if p <= 0 { continue; }
            let mut add = |t: usize| {
                if p == 1 && (t < 8 || t >= 56) {
                    for promo in [5, 2, 4, 3] { out.push(Move { from: s as u8, to: t as u8, promo }); }
                } else {
                    out.push(Move { from: s as u8, to: t as u8, promo: 0 });
                }
            };
            let free = |t: usize| self.b[t] * me <= 0;
            match p {
                1 => {
                    let dy = -(me as i32);
                    if let Some(t) = off(s, (0, dy)).filter(|&t| self.b[t] == 0) {
                        add(t);
                        let home = if me == 1 { 6 } else { 1 };
                        if s / 8 == home { if let Some(u) = off(t, (0, dy)).filter(|&u| self.b[u] == 0) { add(u); } }
                    }
                    for dx in [-1, 1] {
                        if let Some(t) = off(s, (dx, dy)) {
                            if self.b[t] * me < 0 || t == self.ep as usize { add(t); }
                        }
                    }
                }
                2 => KNIGHT.iter().filter_map(|&d| off(s, d)).filter(|&t| free(t)).for_each(add),
                6 => {
                    LINE.iter().chain(&DIAG).filter_map(|&d| off(s, d)).filter(|&t| free(t)).for_each(&mut add);
                    let (home, bit) = if me == 1 { (60, 1) } else { (4, 4) };
                    if s == home && !self.attacked(s, -me) {
                        let empty = |v: &[usize]| v.iter().all(|&i| self.b[i] == 0);
                        if self.castle & bit != 0 && empty(&[s + 1, s + 2]) && !self.attacked(s + 1, -me) { add(s + 2); }
                        if self.castle & (bit * 2) != 0 && empty(&[s - 1, s - 2, s - 3]) && !self.attacked(s - 1, -me) { add(s - 2); }
                    }
                }
                _ => {
                    let dirs = LINE.iter().filter(|_| p != 3).chain(DIAG.iter().filter(|_| p != 4));
                    for &d in dirs {
                        let mut t = off(s, d);
                        while let Some(i) = t.filter(|&i| free(i)) {
                            add(i);
                            if self.b[i] != 0 { break; }
                            t = off(i, d);
                        }
                    }
                }
            }
        }
        out
    }

    pub fn play(&self, m: Move) -> Pos {
        let mut n = *self;
        let (f, t) = (m.from as usize, m.to as usize);
        let p = self.b[f] * self.side;
        n.half = if p == 1 || self.b[t] != 0 { 0 } else { self.half.saturating_add(1) };
        n.b[t] = if m.promo != 0 { m.promo * self.side } else { self.b[f] };
        n.b[f] = 0;
        n.ep = 64;
        if p == 1 {
            if t == self.ep as usize { n.b[(f / 8) * 8 + t % 8] = 0; }
            if f.abs_diff(t) == 16 { n.ep = ((f + t) / 2) as u8; }
        }
        if p == 6 && f.abs_diff(t) == 2 {
            let (rf, rt) = if t > f { (f + 3, f + 1) } else { (f - 4, f - 1) };
            n.b[rt] = n.b[rf];
            n.b[rf] = 0;
        }
        // hak rokade hilang kalau raja/benteng bergerak atau benteng dimakan
        for (sq, bits) in [(60, 3), (63, 1), (56, 2), (4, 12), (7, 4), (0, 8)] {
            if f == sq || t == sq { n.castle &= !bits; }
        }
        n.side = -self.side;
        n
    }

    pub fn legal(&self) -> Vec<Move> {
        self.pseudo().into_iter().filter(|&m| !self.play(m).in_check(self.side)).collect()
    }

    fn eval(&self) -> i32 {
        const VAL: [i32; 7] = [0, 100, 320, 330, 500, 900, 0];
        let heavy: i32 = self.b.iter().map(|p| if p.abs() > 1 { VAL[p.unsigned_abs() as usize] } else { 0 }).sum();
        let endgame = heavy < 2600;
        let mut score = 0;
        let mut files = [[0i32; 10]; 2];
        let mut bishops = [0; 2];
        for (s, &p) in self.b.iter().enumerate() {
            let c = (p < 0) as usize;
            if p.abs() == 1 { files[c][s % 8 + 1] += 1; }
            if p.abs() == 3 { bishops[c] += 1; }
        }
        for (s, &p) in self.b.iter().enumerate() {
            if p == 0 { continue; }
            let (x, y) = (s as i32 % 8, s as i32 / 8);
            let center = 7 - (2 * x - 7).abs() / 2 - (2 * y - 7).abs() / 2;
            let advance = if p > 0 { 6 - y } else { y - 1 };
            let bonus = match p.abs() {
                1 => advance * if endgame { 12 } else { 4 } + if (2..6).contains(&x) { advance * 3 } else { 0 },
                2 => center * 10 - 30,
                3 => center * 6 - 18,
                4 => if advance == 5 { 20 } else { 0 },
                5 => center * 2,
                _ => if endgame { center * 10 } else { -center * 10 - advance * 10 },
            };
            let c = (p < 0) as usize;
            let f = s % 8 + 1;
            let fwd = -(p.signum() as i32);
            let extra = match p.abs() {
                1 => {
                    let mut v = 0;
                    if files[c][f] > 1 { v -= 12; }
                    if files[c][f - 1] + files[c][f + 1] == 0 { v -= 15; }
                    // pion bebas: tidak ada pion lawan di depan pada 3 lajur
                    let passed = (0..64).all(|t| self.b[t] != -p || (t as i32 % 8 - x).abs() > 1 || (t as i32 / 8 - y) * fwd <= 0);
                    if passed { v += advance * advance * if endgame { 6 } else { 3 }; }
                    v
                }
                4 => if files[c][f] > 0 { 0 } else if files[1 - c][f] > 0 { 12 } else { 25 },
                6 if !endgame => [-1, 0, 1].iter().filter(|&&dx| off(s, (dx, fwd)).is_some_and(|t| self.b[t] == p.signum())).count() as i32 * 14,
                _ => 0,
            };
            // mobilitas
            let reach = |dirs: &[(i32, i32)]| dirs.iter().map(|&d| {
                let (mut n, mut t) = (0, off(s, d));
                while let Some(i) = t {
                    if self.b[i] * p.signum() > 0 { break; }
                    n += 1;
                    if self.b[i] != 0 { break; }
                    t = off(i, d);
                }
                n
            }).sum::<i32>();
            let mobility = match p.abs() { 3 => reach(&DIAG) * 4, 4 => reach(&LINE) * 2, 5 => reach(&DIAG) + reach(&LINE), _ => 0 };
            score += (extra + mobility) * p.signum() as i32;
            score += (VAL[p.unsigned_abs() as usize] + bonus) * p.signum() as i32;
        }
        score += 35 * ((bishops[0] > 1) as i32 - (bishops[1] > 1) as i32);
        score * self.side as i32 + 10
    }

    fn hash(&self) -> u64 {
        self.b.iter().map(|&p| p as u8).chain([self.side as u8, self.castle, self.ep])
            .fold(0xcbf29ce484222325, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3))
    }
}

#[derive(Clone, Copy)]
struct Entry { depth: i32, score: i32, flag: i8, best: Move }

struct Search { nodes: u64, limit: u64, stop: bool, seen: Vec<Pos>, tt: HashMap<u64, Entry>, killers: [[Option<Move>; 2]; 64], history: Vec<i32> }

fn order(p: &Pos, v: &mut [Move], first: Option<Move>, killers: [Option<Move>; 2], history: &[i32]) {
    v.sort_by_cached_key(|&m| {
        let victim = p.b[m.to as usize].unsigned_abs() as i32;
        -(if Some(m) == first { 10_000_000 }
          else if victim > 0 { 1_000_000 + victim * 10 - p.b[m.from as usize].unsigned_abs() as i32 }
          else if m.promo == 5 { 900_000 }
          else if killers.contains(&Some(m)) { 800_000 }
          else { history.get(m.from as usize * 64 + m.to as usize).copied().unwrap_or(0).min(700_000) })
    });
}

impl Search {
    fn negamax(&mut self, p: &Pos, mut depth: i32, mut a: i32, mut b: i32, ply: i32, null_ok: bool) -> i32 {
        self.nodes += 1;
        if self.nodes > self.limit { self.stop = true; return 0; }
        if p.half >= 100 || self.seen.iter().any(|q| q.b == p.b && q.side == p.side) { return 0; }
        let check = p.in_check(p.side);
        if check && ply < 30 { depth += 1; }
        let quiet = depth <= 0;
        let key = p.hash();
        let entry = self.tt.get(&key).copied();
        // skor mat disimpan relatif terhadap posisi, bukan akar
        let shift = |s: i32, d: i32| if s > MATE - 200 { s + d } else if s < 200 - MATE { s - d } else { s };
        if let Some(e) = entry.filter(|e| !quiet && e.depth >= depth) {
            let s = shift(e.score, -ply);
            match e.flag { 0 => return s, 1 => a = a.max(s), _ => b = b.min(s) }
            if a >= b { return s; }
        }
        let a0 = a;
        let mut best = -MATE + ply;
        if quiet {
            best = p.eval();
            if best >= b || ply > 40 { return best; }
            a = a.max(best);
        } else if null_ok && !check && depth >= 3 && p.b.iter().any(|&x| x * p.side > 1 && x * p.side < 6) && p.eval() >= b {
            let mut n = *p;
            n.side = -n.side;
            n.ep = 64;
            let s = -self.negamax(&n, depth - 3, -b, -b + 1, ply + 1, false);
            if self.stop { return 0; }
            if s >= b { return b; }
        }
        let mut moves = p.pseudo();
        if quiet { moves.retain(|m| p.b[m.to as usize] != 0 || m.promo == 5); }
        let k = self.killers[ply.min(63) as usize];
        order(p, &mut moves, entry.map(|e| e.best), k, &self.history);
        let (mut count, mut best_move) = (0, None);
        for m in moves {
            let n = p.play(m);
            if n.in_check(p.side) { continue; }
            let calm = p.b[m.to as usize] == 0 && m.promo == 0;
            self.seen.push(*p);
            let mut s;
            if count == 0 || quiet {
                s = -self.negamax(&n, depth - 1, -b, -a, ply + 1, true);
            } else {
                // LMR + jendela nol, ulangi penuh kalau ternyata bagus
                let r = if depth >= 3 && count >= 4 && calm && !check { 1 + (count >= 12) as i32 } else { 0 };
                s = -self.negamax(&n, depth - 1 - r, -a - 1, -a, ply + 1, true);
                if s > a && (r > 0 || s < b) { s = -self.negamax(&n, depth - 1, -b, -a, ply + 1, true); }
            }
            self.seen.pop();
            if self.stop { return 0; }
            count += 1;
            if s > best { best = s; best_move = Some(m); }
            a = a.max(s);
            if a >= b {
                if calm {
                    let slot = &mut self.killers[ply.min(63) as usize];
                    if slot[0] != Some(m) { *slot = [Some(m), slot[0]]; }
                    self.history[m.from as usize * 64 + m.to as usize] += depth.max(1) * depth.max(1);
                }
                break;
            }
        }
        if count == 0 && !quiet { return if check { -MATE + ply } else { 0 }; }
        if let Some(m) = best_move.filter(|_| !quiet) {
            let flag = if best <= a0 { -1 } else if best >= b { 1 } else { 0 };
            self.tt.insert(key, Entry { depth, score: shift(best, ply), flag, best: m });
        }
        best
    }
}

const BOOK: [&str; 10] = [
    "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6",
    "e2e4 e7e5 g1f3 b8c6 f1c4 f8c5 c2c3 g8f6",
    "e2e4 c7c5 g1f3 d7d6 d2d4 c5d4 f3d4 g8f6",
    "e2e4 e7e6 d2d4 d7d5 b1c3 g8f6 c1g5 f8e7",
    "e2e4 c7c6 d2d4 d7d5 b1c3 d5e4 c3e4 c8f5",
    "d2d4 d7d5 c2c4 e7e6 b1c3 g8f6 c1g5 f8e7",
    "d2d4 d7d5 c2c4 c7c6 g1f3 g8f6 b1c3 d5c4",
    "d2d4 g8f6 c2c4 g7g6 b1c3 f8g7 e2e4 d7d6",
    "d2d4 g8f6 c2c4 e7e6 b1c3 f8b4 d1c2 e8g8",
    "c2c4 e7e5 b1c3 g8f6 g1f3 b8c6 g2g3 d7d5",
];

fn book_move(p: &Pos, history: &[Pos], seed: u32) -> Option<Move> {
    let sq = |t: &[u8]| (b'8' - t[1]) * 8 + t[0] - b'a';
    let mut found = Vec::new();
    for line in BOOK {
        let mut q = Pos::start();
        for (i, t) in line.split(' ').enumerate() {
            let m = Move { from: sq(&t.as_bytes()[..2]), to: sq(&t.as_bytes()[2..]), promo: 0 };
            if i == history.len() { if q == *p && p.legal().contains(&m) { found.push(m); } break; }
            if q != history[i] { break; }
            q = q.play(m);
        }
    }
    found.get(seed as usize % found.len().max(1)).copied()
}

/// `seed` 0 = tanpa buku pembukaan.
pub fn best_move(p: &Pos, history: &[Pos], limit: u64, seed: u32) -> Option<Move> {
    if seed != 0 { if let Some(m) = book_move(p, history, seed) { return Some(m); } }
    let mut moves = p.legal();
    let mut s = Search { nodes: 0, limit, stop: false, seen: history.to_vec(), tt: HashMap::new(), killers: [[None; 2]; 64], history: vec![0; 4096] };
    order(p, &mut moves, None, [None; 2], &s.history);
    let mut best = *moves.first()?;
    s.seen.push(*p);
    for depth in 1..=40 {
        let (mut top, mut pick) = (-MATE * 2, best);
        for &m in &moves {
            let score = -s.negamax(&p.play(m), depth - 1, -MATE * 2, -top, 1, true);
            // langkah yang sudah selesai dihitung tetap dipakai
            if s.stop { return Some(pick); }
            if score > top { top = score; pick = m; }
        }
        best = pick;
        if let Some(i) = moves.iter().position(|&m| m == best) { moves[..=i].rotate_right(1); }
        if top.abs() > MATE - 100 { break; }
    }
    Some(best)
}

pub fn perft(p: &Pos, depth: u32) -> u64 {
    if depth == 0 { return 1; }
    p.legal().into_iter().map(|m| perft(&p.play(m), depth - 1)).sum()
}
