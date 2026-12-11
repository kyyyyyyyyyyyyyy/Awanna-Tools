# Meta Ads Spending Reporter

Desktop app Rust + Tauri 2 untuk mengimpor CSV Meta Ads per akun WL dan membuat laporan spending per produk.

## Development

Install Node.js, Rust, dan dependensi sistem Tauri 2. Jalankan `npm install`, lalu `npm run tauri dev`. Build installer dengan `npm run tauri build` (Linux maupun Windows). Data konfigurasi UI tersimpan lokal; parser dan report engine berada di Rust dan unit-test dapat ditambahkan di `src-tauri/src/lib.rs`.
