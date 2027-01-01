use crate::chess::{best_move, Move, Pos};
use std::cell::RefCell;

thread_local! { static GAME: RefCell<Vec<Pos>> = RefCell::new(vec![Pos::start()]); }

fn now() -> Pos { GAME.with_borrow(|g| *g.last().unwrap()) }

#[no_mangle]
pub extern "C" fn chess_reset() { GAME.set(vec![Pos::start()]); }

#[no_mangle]
pub extern "C" fn chess_piece(s: u32) -> i32 { now().b[s as usize % 64] as i32 }

/// Jalankan langkah pemain (`promo`: 2 kuda, 3 gajah, 4 benteng, 5 menteri). 1 = sah.
#[no_mangle]
pub extern "C" fn chess_play(from: u32, to: u32, promo: u32) -> u32 {
    let p = now();
    match p.legal().into_iter().find(|m| m.from as u32 == from && m.to as u32 == to && (m.promo == 0 || m.promo as u32 == promo)) {
        Some(m) => { GAME.with_borrow_mut(|g| g.push(p.play(m))); 1 }
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn chess_bot(limit: u32, seed: u32) {
    let next = GAME.with_borrow(|g| {
        let (p, past) = g.split_last().unwrap();
        best_move(p, past, limit as u64, seed).map(|m: Move| p.play(m))
    });
    if let Some(n) = next { GAME.with_borrow_mut(|g| g.push(n)); }
}

/// 0 lanjut, 1 skakmat, 2 stalemate, 3 seri (50 langkah / pengulangan / materi), 4 skak.
#[no_mangle]
pub extern "C" fn chess_status() -> u32 {
    let p = now();
    let check = p.in_check(p.side);
    if p.legal().is_empty() { return if check { 1 } else { 2 }; }
    let repeats = GAME.with_borrow(|g| g.iter().filter(|q| q.b == p.b && q.side == p.side).count());
    let rest: Vec<i8> = p.b.iter().map(|x| x.abs()).filter(|&x| x != 0 && x != 6).collect();
    let bare = rest.is_empty() || rest == [2] || rest == [3];
    if p.half >= 100 || repeats >= 3 || bare { return 3; }
    if check { 4 } else { 0 }
}

/// Saran langkah: dari * 64 + ke, atau -1.
#[no_mangle]
pub extern "C" fn chess_hint(limit: u32) -> i32 {
    GAME.with_borrow(|g| {
        let (p, past) = g.split_last().unwrap();
        best_move(p, past, limit as u64, 0).map_or(-1, |m| m.from as i32 * 64 + m.to as i32)
    })
}
