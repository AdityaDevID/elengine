//! Catur: aturan lengkap + alpha-beta, quiescence, iterative deepening.
//! Petak 0 = a8, 63 = h1. Bidak 1..6 = P N B R Q K; positif putih, negatif hitam.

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
            score += (VAL[p.unsigned_abs() as usize] + bonus) * p.signum() as i32;
        }
        score * self.side as i32
    }
}

struct Search { nodes: u64, limit: u64, stop: bool, seen: Vec<Pos> }

fn order(p: &Pos, v: &mut [Move]) {
    v.sort_by_key(|m| {
        let victim = p.b[m.to as usize].unsigned_abs() as i32;
        -(if victim > 0 { victim * 10 - p.b[m.from as usize].unsigned_abs() as i32 + 10 } else { 0 } + m.promo as i32 * 10)
    });
}

impl Search {
    fn negamax(&mut self, p: &Pos, depth: i32, mut a: i32, b: i32, ply: i32) -> i32 {
        self.nodes += 1;
        if self.nodes > self.limit { self.stop = true; return 0; }
        if p.half >= 100 || self.seen.iter().any(|q| q.b == p.b && q.side == p.side) { return 0; }
        let check = p.in_check(p.side);
        let quiet = depth <= 0 && !check;
        let mut best = -MATE + ply;
        if quiet {
            best = p.eval();
            if best >= b || ply > 30 { return best; }
            a = a.max(best);
        }
        let mut moves = p.pseudo();
        if quiet { moves.retain(|m| p.b[m.to as usize] != 0 || m.promo == 5); }
        order(p, &mut moves);
        let mut any = false;
        for m in moves {
            let n = p.play(m);
            if n.in_check(p.side) { continue; }
            any = true;
            self.seen.push(*p);
            let s = -self.negamax(&n, if check && ply < 20 { depth } else { depth - 1 }, -b, -a, ply + 1);
            self.seen.pop();
            if self.stop { return 0; }
            best = best.max(s);
            a = a.max(s);
            if a >= b { break; }
        }
        if !any && !quiet { return if check { -MATE + ply } else { 0 }; }
        best
    }
}

/// `history` = posisi-posisi sebelumnya, supaya bot sadar soal pengulangan.
pub fn best_move(p: &Pos, history: &[Pos], limit: u64) -> Option<Move> {
    let mut moves = p.legal();
    order(p, &mut moves);
    let mut best = *moves.first()?;
    let mut s = Search { nodes: 0, limit, stop: false, seen: history.to_vec() };
    s.seen.push(*p);
    for depth in 1..=30 {
        let (mut top, mut pick) = (-MATE * 2, best);
        for &m in &moves {
            let score = -s.negamax(&p.play(m), depth - 1, -MATE * 2, -top, 1);
            if s.stop { return Some(best); }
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
