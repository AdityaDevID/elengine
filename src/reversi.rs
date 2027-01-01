use crate::search::{Game, WIN};

/// `me` = bidak yang akan jalan, `op` = lawan. Langkah 64 = lewat.
#[derive(Clone)]
pub struct Reversi { pub me: u64, pub op: u64 }

const NOT_A: u64 = 0xfefefefefefefefe;
const NOT_H: u64 = 0x7f7f7f7f7f7f7f7f;
const CORNERS: u64 = 0x8100000000000081;

pub fn flips(me: u64, op: u64, sq: u8) -> u64 {
    if sq > 63 || (me | op) >> sq & 1 != 0 { return 0; }
    let mut all = 0;
    for (d, mask) in [(1i32, NOT_A), (-1, NOT_H), (8, !0), (-8, !0), (9, NOT_A), (7, NOT_H), (-7, NOT_A), (-9, NOT_H)] {
        let step = |x: u64| (if d > 0 { x << d } else { x >> -d }) & mask;
        let (mut x, mut line) = (step(1 << sq), 0);
        while x & op != 0 { line |= x; x = step(x); }
        if x & me != 0 { all |= line; }
    }
    all
}

pub fn legal(me: u64, op: u64) -> u64 {
    (0..64).filter(|&s| flips(me, op, s) != 0).fold(0, |m, s| m | 1 << s)
}

impl Game for Reversi {
    fn moves(&self) -> Vec<u8> {
        let m = legal(self.me, self.op);
        if m == 0 { return if legal(self.op, self.me) != 0 { vec![64] } else { vec![] }; }
        let mut v: Vec<u8> = (0..64).filter(|&s| m >> s & 1 != 0).collect();
        v.sort_by_key(|&s| CORNERS >> s & 1 == 0);
        v
    }
    fn play(&mut self, s: u8) {
        let f = flips(self.me, self.op, s);
        let bit = if s < 64 { 1 << s } else { 0 };
        (self.me, self.op) = (self.op & !f, self.me | f | bit);
    }
    fn lost(&self) -> bool { false }
    fn terminal(&self) -> Option<i32> {
        if legal(self.me, self.op) != 0 || legal(self.op, self.me) != 0 { return None; }
        let d = self.me.count_ones() as i32 - self.op.count_ones() as i32;
        Some(d.signum() * (WIN - 100) + d)
    }
    fn count(&self) -> i32 { (self.me | self.op).count_ones() as i32 }
    fn key(&self) -> (u64, u64) { (self.me, self.op) }
    fn eval(&self) -> i32 {
        let diff = |a: u64, b: u64| a.count_ones() as i32 - b.count_ones() as i32;
        100 * diff(self.me & CORNERS, self.op & CORNERS) + 8 * diff(legal(self.me, self.op), legal(self.op, self.me))
            + if self.count() > 50 { 5 * diff(self.me, self.op) } else { 0 }
    }
}
