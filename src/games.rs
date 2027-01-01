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

/// Nilai jendela 4 kotak yang belum diblok lawan.
fn potential(p: u64, o: u64) -> i32 {
    let mut total = 0;
    for (dc, dr) in [(1i32, 0i32), (0, 1), (1, 1), (1, -1)] {
        for c in 0..7 {
            for r in 0..6 {
                let (ec, er) = (c + 3 * dc, r + 3 * dr);
                if ec > 6 || !(0..6).contains(&er) { continue; }
                let mut w = 0u64;
                for i in 0..4 { w |= 1 << ((c + i * dc) * 7 + r + i * dr); }
                if w & o == 0 { total += [0, 1, 5, 25, 0][(w & p).count_ones() as usize]; }
            }
        }
    }
    total
}

impl Game for Connect4 {
    fn moves(&self) -> Vec<u8> {
        [3, 2, 4, 1, 5, 0, 6].into_iter().filter(|c| self.all & (1 << (c * 7 + 5)) == 0).collect()
    }
    fn play(&mut self, c: u8) {
        self.me ^= self.all;
        self.all |= self.all + (1 << (c * 7));
    }
    fn lost(&self) -> bool { four(self.me ^ self.all) }
    fn count(&self) -> i32 { self.all.count_ones() as i32 }
    fn key(&self) -> (u64, u64) { (self.me, self.all) }
    fn eval(&self) -> i32 {
        let opp = self.me ^ self.all;
        potential(self.me, opp) - potential(opp, self.me)
    }
}
