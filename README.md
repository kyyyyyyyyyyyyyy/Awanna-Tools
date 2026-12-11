# Meta Ads Spending Reporter

Aplikasi desktop Rust + Tauri 2 untuk mengimpor CSV Meta Ads dan OrderOnline.

## Pengguna akhir: install tanpa Rust/Node.js

Pengguna Windows/Linux cukup menjalankan installer hasil build:

- Windows: `.msi` atau installer `.exe` dari folder `src-tauri/target/release/bundle/`.
- Linux Debian/Ubuntu: `.deb`.
- Linux umum: `.AppImage` — beri permission executable lalu jalankan.

Rust, Node.js, dan dependency development tidak diperlukan pada komputer pengguna. Semua runtime aplikasi dibundel oleh Tauri ke dalam installer.

## Build installer

Build installer harus dilakukan pada OS target atau melalui CI. Rust dan Node.js hanya diperlukan pada mesin pembuat installer.

```bash
npm ci
npm run build:app
```

Output berada di:

```text
src-tauri/target/release/bundle/
```

Untuk Windows gunakan Windows/Windows CI. Untuk Linux gunakan Linux/Ubuntu/CI Linux. Workflow GitHub Actions tersedia pada `.github/workflows/build-installers.yml` dan dapat dijalankan melalui tag `v*` atau `workflow_dispatch`.

## Development

```bash
npm ci
npm run tauri dev
```

Linux membutuhkan dependency sistem Tauri/WebKitGTK. Dependency ini hanya untuk development/build, bukan untuk pengguna Windows.
