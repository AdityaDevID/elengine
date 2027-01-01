pub mod chess;
mod chess_api;
pub mod games;
pub mod rubik;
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

thread_local! {
    static SOLVER: std::cell::OnceCell<rubik::Solver> = const { std::cell::OnceCell::new() };
    static HISTORY: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SOLUTION: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn rubik_reset() { HISTORY.with_borrow_mut(Vec::clear); }

#[no_mangle]
pub extern "C" fn rubik_move(m: u32) { if m < 18 { HISTORY.with_borrow_mut(|h| h.push(m as u8)); } }

#[no_mangle]
pub extern "C" fn rubik_facelet(i: u32) -> u32 {
    let mut c = rubik::SOLVED;
    HISTORY.with_borrow(|h| h.iter().for_each(|&m| c.apply(m)));
    c.facelets()[i as usize % 54] as u32
}

/// Langkah solusi ke-`i`, atau -1 kalau sudah habis. Dihitung sekali saat `i` = 0.
#[no_mangle]
pub extern "C" fn rubik_solution(i: u32) -> i32 {
    if i == 0 {
        let s = HISTORY.with_borrow(|h| SOLVER.with(|c| c.get_or_init(rubik::Solver::new).solve(h)));
        SOLUTION.set(s);
    }
    SOLUTION.with_borrow(|s| s.get(i as usize).map_or(-1, |&m| m as i32))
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

    #[test]
    fn rubik_selesai() {
        let solver = rubik::Solver::new();
        let mut seed = 7u32;
        for _ in 0..10 {
            let scramble: Vec<u8> = (0..25).map(|_| { seed = seed.wrapping_mul(1103515245).wrapping_add(12345); ((seed >> 16) % 18) as u8 }).collect();
            let solution = solver.solve(&scramble);
            let mut c = rubik::SOLVED;
            scramble.iter().chain(&solution).for_each(|&m| c.apply(m));
            assert!(solution.len() <= 23 && c.facelets() == rubik::SOLVED.facelets());
        }
    }

    #[test]
    fn catur_perft() {
        let p = chess::Pos::start();
        assert_eq!(chess::perft(&p, 3), 8_902);
        assert_eq!(chess::perft(&p, 4), 197_281);
    }
}
