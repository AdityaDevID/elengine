use crate::search::Game;

const LINES: [u16; 8] = [0o007, 0o070, 0o700, 0o111, 0o222, 0o444, 0o421, 0o124];

/// `me` = bidak pemain yang akan jalan, `all` = semua bidak.
#[derive(Clone, Default)]
pub struct TicTacToe { pub me: u16, pub all: u16 }

impl Game for TicTacToe {
    fn moves(&self) -> Vec<u8> {
        [4, 0, 2, 6, 8, 1, 3, 5, 7].into_iter().filter(|m| self.all & (1 << m) == 0).collect()
    }
    fn play(&mut self, m: u8) { self.me ^= self.all; self.all |= 1 << m; }
    fn lost(&self) -> bool { let p = self.me ^ self.all; LINES.iter().any(|&l| p & l == l) }
    fn count(&self) -> i32 { self.all.count_ones() as i32 }
    fn key(&self) -> (u64, u64) { (self.me as u64, self.all as u64) }
    fn eval(&self) -> i32 { 0 }
}

/// Bitboard 7x6, tiap kolom 7 bit (bit teratas jadi pembatas).
#[derive(Clone, Default)]
pub struct Connect4 { pub me: u64, pub all: u64 }

fn four(p: u64) -> bool {
    [1, 7, 6, 8].iter().any(|&d| { let x = p & (p >> d); x & (x >> (2 * d)) != 0 })
}

const BOTTOM: u64 = 0x0040810204081;
const BOARD: u64 = BOTTOM * 63;

/// Kotak kosong yang akan melengkapi empat sebaris untuk `p`.
fn threats(p: u64, all: u64) -> u64 {
    let mut r = (p << 1) & (p << 2) & (p << 3);
    for d in [7, 6, 8] {
        let x = (p << d) & (p << (2 * d));
        r |= x & (p << (3 * d));
        r |= x & (p >> d);
        let y = (p >> d) & (p >> (2 * d));
        r |= y & (p << d);
        r |= y & (p >> (3 * d));
    }
    r & (BOARD ^ all)
}

impl Game for Connect4 {
    /// Menang langsung, wajib blok, jangan kasih pijakan, lalu urutkan dari ancaman terbanyak.
    fn moves(&self) -> Vec<u8> {
        let open = (self.all + BOTTOM) & BOARD;
        let opp = threats(self.me ^ self.all, self.all);
        let mut pick = open & threats(self.me, self.all);
        if pick == 0 {
            pick = if open & opp != 0 { open & opp } else { open };
            let safe = pick & !(opp >> 1);
            if safe != 0 { pick = safe; }
        }
        let mut m: Vec<u8> = [3, 2, 4, 1, 5, 0, 6].into_iter().filter(|c| pick & (63 << (c * 7)) != 0).collect();
        m.sort_by_key(|&c| {
            let bit = pick & (63 << (c * 7));
            std::cmp::Reverse(threats(self.me | bit, self.all | bit).count_ones())
        });
        m
    }
    fn play(&mut self, c: u8) {
        self.me ^= self.all;
        self.all |= self.all + (1 << (c * 7));
    }
    fn lost(&self) -> bool { four(self.me ^ self.all) }
    fn count(&self) -> i32 { self.all.count_ones() as i32 }
    fn key(&self) -> (u64, u64) { (self.me, self.all) }
    /// Ancaman di baris ganjil menguntungkan pemain pertama, baris genap pemain kedua.
    fn eval(&self) -> i32 {
        let first = self.count() % 2 == 0;
        let score = |p: u64, is_first: bool| {
            let t = threats(p, self.all);
            let good = if is_first { BOTTOM * 0b010101 } else { BOTTOM * 0b101010 };
            let center = (p & (63 << 21)).count_ones() * 3 + (p & (63 << 14 | 63 << 28)).count_ones();
            (t.count_ones() * 12 + (t & good).count_ones() * 25 + center) as i32
        };
        score(self.me, first) - score(self.me ^ self.all, !first)
    }
}
