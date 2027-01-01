pub mod games;
pub mod search;

use games::{Connect4, TicTacToe};
use search::best_move;

// API polos untuk JavaScript. Posisi dikirim sebagai dua bitboard, tanpa state global.
// Hasil -1 = tidak ada langkah.
#[no_mangle]
pub extern "C" fn ttt_best(me: u32, all: u32) -> i32 {
    let g = TicTacToe { me: me as u16, all: all as u16 };
    best_move(&g, 2_000_000).map_or(-1, i32::from)
}

#[no_mangle]
pub extern "C" fn c4_best(me: u64, all: u64, limit: u32) -> i32 {
    best_move(&Connect4 { me, all }, limit as u64).map_or(-1, i32::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use search::Game;

    fn c4(moves: &[u8]) -> Connect4 {
        let mut g = Connect4::default();
        moves.iter().for_each(|&m| g.play(m));
        g
    }

    #[test]
    fn ttt_main_sempurna_hasilnya_seri() {
        let mut g = TicTacToe::default();
        while let Some(m) = best_move(&g, 2_000_000) { g.play(m); }
        assert!(!g.lost() && g.count() == 9);
    }

    #[test]
    fn c4_ambil_kemenangan() {
        let g = c4(&[0, 6, 0, 6, 0, 5]);
        assert_eq!(best_move(&g, 100_000), Some(0));
    }

    #[test]
    fn c4_blok_lawan() {
        let g = c4(&[0, 6, 0, 6, 0]);
        assert_eq!(best_move(&g, 100_000), Some(0));
    }
}
