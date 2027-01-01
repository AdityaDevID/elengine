<div align="center">

# Elengine

**Bot strategi multi-game, ditulis dengan Rust, berjalan langsung di browser.**

[![Deploy](https://github.com/AdityaDevID/elengine/actions/workflows/pages.yml/badge.svg)](https://github.com/AdityaDevID/elengine/actions/workflows/pages.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-WebAssembly-orange?logo=rust)

[Mainkan sekarang](https://adityadevid.github.io/elengine/)

</div>

## Tentang

Elengine adalah satu "otak" untuk banyak game strategi. Setiap game cukup
mengimplementasikan trait `Game`, lalu mesin pencari yang sama memilih langkahnya.
Semua perhitungan berjalan di perangkat pemain, tanpa server dan tanpa API key.

## Fitur

- Negamax dengan alpha-beta pruning
- Iterative deepening dengan batas jumlah node
- Transposition table
- Bitboard untuk Tic Tac Toe dan Connect Four
- Solver Rubik dua fase, maksimal 23 langkah
- Catur dengan aturan lengkap
- Kubus Rubik 3D
- Tanpa dependensi eksternal

## Roadmap

- [x] Tic Tac Toe
- [x] Connect Four
- [x] Rubik (solver dua fase Kociemba)
- [x] Catur
- [ ] Gaple
- [x] Reversi
- [ ] Dam, gomoku, remi

## Menjalankan secara lokal

Butuh [Rust](https://rustup.rs) dan Python 3.

```bash
rustup target add wasm32-unknown-unknown
cargo test --release
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/elengine.wasm web/
python3 -m http.server -d web 8000
```

Buka `http://localhost:8000`.

## Deploy ke GitHub Pages

1. Push ke branch `main`.
2. Buka **Settings → Pages → Source: GitHub Actions**.
3. Jalankan workflow **Deploy Pages** dari tab Actions.

## Struktur

```
src/search.rs   mesin pencari dan trait Game
src/games.rs    aturan dan evaluasi tiap game
src/lib.rs      API WebAssembly dan tes
web/            antarmuka browser
```

## Kontribusi

Lihat [CONTRIBUTING.md](CONTRIBUTING.md). Riwayat perubahan ada di [CHANGELOG.md](CHANGELOG.md).

## Lisensi

[MIT](LICENSE) © 2027 Raden (AdityaDevID)
