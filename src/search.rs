//! Otak umum: negamax + alpha-beta + transposition table + iterative deepening.
use std::collections::HashMap;

pub const WIN: i32 = 10_000;

pub trait Game: Clone {
    fn moves(&self) -> Vec<u8>;
    fn play(&mut self, m: u8);
    /// true kalau pemain yang baru jalan sudah menang
    fn lost(&self) -> bool;
    fn count(&self) -> i32;
    fn key(&self) -> (u64, u64);
    fn eval(&self) -> i32;
    /// Skor akhir kalau permainan sudah selesai.
    fn terminal(&self) -> Option<i32> { self.lost().then(|| -(WIN - self.count())) }
}

#[derive(Clone, Copy)]
struct Entry { depth: u32, score: i32, flag: i8, best: u8 }

struct Search { tt: HashMap<(u64, u64), Entry>, nodes: u64, limit: u64, stop: bool }

impl Search {
    fn negamax<G: Game>(&mut self, g: &G, depth: u32, mut a: i32, mut b: i32) -> i32 {
        // makin cepat menang, makin tinggi nilainya
        if let Some(s) = g.terminal() { return s; }
        let mut moves = g.moves();
        if moves.is_empty() { return 0; }
        if depth == 0 { return g.eval(); }
        self.nodes += 1;
        if self.nodes > self.limit { self.stop = true; return 0; }

        let a0 = a;
        if let Some(e) = self.tt.get(&g.key()).copied() {
            if e.depth >= depth {
                match e.flag {
                    0 => return e.score,
                    1 => a = a.max(e.score),
                    _ => b = b.min(e.score),
                }
                if a >= b { return e.score; }
            }
            if let Some(i) = moves.iter().position(|&m| m == e.best) { moves[..=i].rotate_right(1); }
        }
        let (mut best, mut best_move) = (-WIN * 2, moves[0]);
        for m in moves {
            let mut child = g.clone();
            child.play(m);
            let s = -self.negamax(&child, depth - 1, -b, -a);
            if self.stop { return 0; }
            if s > best { best = s; best_move = m; }
            a = a.max(s);
            if a >= b { break; }
        }
        let flag = if best <= a0 { -1 } else if best >= b { 1 } else { 0 };
        self.tt.insert(g.key(), Entry { depth, score: best, flag, best: best_move });
        best
    }
}

/// Cari langkah terbaik dengan batas jumlah node.
pub fn best_move<G: Game>(g: &G, limit: u64) -> Option<u8> {
    let mut moves = g.moves();
    if g.lost() || moves.is_empty() { return None; }
    let mut s = Search { tt: HashMap::new(), nodes: 0, limit, stop: false };
    let mut best = moves[0];
    for depth in 1..=42 {
        let (mut top, mut pick) = (-WIN * 2, best);
        for &m in &moves {
            let mut child = g.clone();
            child.play(m);
            let score = -s.negamax(&child, depth - 1, -WIN * 2, -top);
            if s.stop { return Some(best); }
            if score > top { top = score; pick = m; }
        }
        best = pick;
        if let Some(i) = moves.iter().position(|&m| m == best) { moves[..=i].rotate_right(1); }
        if top.abs() > WIN - 100 { break; }
    }
    Some(best)
}
