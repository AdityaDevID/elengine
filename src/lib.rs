pub mod chess;
mod chess_api;
pub mod games;
pub mod reversi;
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
    static CUBE: std::cell::Cell<rubik::Cube> = const { std::cell::Cell::new(rubik::SOLVED) };
    static PAINT: std::cell::Cell<[u8; 54]> = const { std::cell::Cell::new([0; 54]) };
    static FOUND: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static SOLUTION: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn rubik_reset() { CUBE.set(rubik::SOLVED); }

#[no_mangle]
pub extern "C" fn rubik_move(m: u32) {
    if m < 18 { let mut c = CUBE.get(); c.apply(m as u8); CUBE.set(c); }
}

#[no_mangle]
pub extern "C" fn rubik_facelet(i: u32) -> u32 { CUBE.get().facelets()[i as usize % 54] as u32 }

#[no_mangle]
pub extern "C" fn rubik_paint(i: u32, color: u32) {
    let mut p = PAINT.get();
    p[i as usize % 54] = color as u8;
    PAINT.set(p);
}

/// Pakai warna hasil `rubik_paint`. 0 = sukses, selain itu kode kesalahan.
#[no_mangle]
pub extern "C" fn rubik_load() -> u32 {
    match rubik::Cube::from_facelets(&PAINT.get()) {
        Ok(c) => { CUBE.set(c); 0 }
        Err(e) => e,
    }
}

/// Langkah solusi ke-`i`, atau -1 kalau sudah habis. Dihitung sekali saat `i` = 0.
#[no_mangle]
pub extern "C" fn rubik_solution(i: u32) -> i32 {
    if i == 0 {
        let (s, n) = SOLVER.with(|c| c.get_or_init(rubik::Solver::new).solve(CUBE.get()));
        FOUND.set(n);
        SOLUTION.set(s);
    }
    SOLUTION.with_borrow(|s| s.get(i as usize).map_or(-1, |&m| m as i32))
}

#[no_mangle]
pub extern "C" fn rubik_found() -> u32 { FOUND.get() }

#[no_mangle]
pub extern "C" fn rv_legal(me: u64, op: u64) -> u64 { reversi::legal(me, op) }

#[no_mangle]
pub extern "C" fn rv_flips(me: u64, op: u64, s: u32) -> u64 { reversi::flips(me, op, s as u8) }

#[no_mangle]
pub extern "C" fn rv_best(me: u64, op: u64, limit: u32) -> i32 {
    best_move(&reversi::Reversi { me, op }, limit as u64).map_or(-1, i32::from)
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
            let mut c = rubik::SOLVED;
            scramble.iter().for_each(|&m| c.apply(m));
            let solution = solver.solve(c).0;
            solution.iter().for_each(|&m| c.apply(m));
            assert!(solution.len() <= 23 && c.facelets() == rubik::SOLVED.facelets());
        }
    }

    #[test]
    fn catur_perft() {
        let p = chess::Pos::start();
        assert_eq!(chess::perft(&p, 3), 8_902);
        assert_eq!(chess::perft(&p, 4), 197_281);
    }

    #[test]
    fn rubik_tolak_warna_mustahil() {
        let mut f = rubik::SOLVED.facelets();
        f.swap(7, 19); // satu rusuk terbalik
        assert_eq!(rubik::Cube::from_facelets(&f).err(), Some(6));
    }
}
