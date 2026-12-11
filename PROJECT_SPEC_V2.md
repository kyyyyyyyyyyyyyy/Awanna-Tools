# PROJECT_SPEC_V2.md
# Meta Ads Spending Reporter — V2 Extension Specification

## 1. Instruksi utama untuk AI Coding Agent

**PENTING: Ini adalah spesifikasi pengembangan V2 dari aplikasi V1 yang SUDAH ADA dan SUDAH DIGUNAKAN. Bukan instruksi untuk membuat ulang aplikasi dari nol.**

Aplikasi bernama **Meta Ads Spending Reporter** menggunakan **Rust + Tauri 2**, React + TypeScript + Vite, dan SQLite. Aplikasi ditujukan terutama untuk Linux serta wajib tetap dapat dibangun dan berjalan di Windows.

Pada V2, perluas aplikasi yang sudah ada dengan integrasi import CSV OrderOnline dan laporan Lead/Paid serta Regional Report. Semua fitur V1 harus tetap berfungsi. Pertahankan arsitektur, UI conventions, konfigurasi, database, dan alur yang sudah ada sejauh memungkinkan.

Aplikasi V1 telah memiliki konfigurasi akun WL, konfigurasi produk dan Matching Keywords, import CSV Meta Ads per WL, Spending Report, Unmatched Campaigns, Invalid / Empty Campaign Name, Clear File, clipboard, serta penyimpanan lokal SQLite. V2 harus menambahkan fitur tanpa merusak perilaku tersebut.

Aplikasi merekap spending Meta Ads dari file CSV per akun WL dan merekap order dari satu file CSV OrderOnline. Data OrderOnline dipetakan ke produk dan akun WL yang sudah dikonfigurasi pada aplikasi melalui kolom `product`, bukan `product_code`.


**Jangan mengarang aturan bisnis yang tidak tertulis di dokumen ini.** Jika ada keputusan teknis yang belum ditentukan dan berdampak pada hasil perhitungan, dokumentasikan asumsi dan minta konfirmasi sebelum mengubah perilaku bisnis.

Prioritaskan:
- Ketepatan hasil perhitungan dan transparansi data yang tidak cocok.
- Tidak kehilangan data secara diam-diam.
- UX sederhana, cepat, dan jelas.
- Penyimpanan lokal; tidak memerlukan akun/server/cloud.
- Kompatibilitas Linux dan Windows.
- Kode Rust modular, mudah diuji, dan mudah dipelihara.

## 2. Tujuan dan ruang lingkup

### Tujuan utama
1. Menyimpan daftar akun WL yang sedang berjalan.
2. Menyimpan daftar produk yang sedang diiklankan.
3. Mengimpor CSV Meta Ads untuk setiap akun WL.
4. Mengelompokkan dan menjumlahkan spending berdasarkan produk.
5. Menampilkan spending setiap produk per akun WL.
6. Menyalin **hanya nilai spending** untuk suatu produk ke clipboard, dengan urutan akun WL yang konsisten.
7. Menampilkan campaign yang tidak cocok dengan produk mana pun.
8. Memungkinkan pengguna mengubah daftar WL/produk dan menghapus file/data impor yang salah.

### Di luar ruang lingkup V2
- Login pengguna, sinkronisasi cloud, backend server, atau integrasi langsung ke Meta Marketing API.
- Mengubah atau mengelola campaign Meta Ads.
- Mengedit nilai spending, Lead, atau Paid secara manual.
- Mengirim laporan otomatis ke spreadsheet.
- Menggunakan `product_code` untuk identifikasi produk/WL.
- Membuat konfigurasi produk atau akun WL terpisah khusus OrderOnline.
- Mengganti stack atau membangun ulang aplikasi dari nol.

## 3. Teknologi dan platform

### Stack yang disarankan
- **Desktop shell:** Tauri 2.
- **Backend / business logic:** Rust.
- **Frontend:** React + TypeScript + Vite.
- **Database lokal:** SQLite.
- **UI styling:** gunakan sistem komponen yang konsisten dan responsif untuk ukuran jendela desktop.
- **CSV parsing:** gunakan crate CSV Rust yang matang dan mendukung quoted fields.
- **Clipboard:** gunakan API/plugin clipboard Tauri yang kompatibel dengan Tauri 2.
- **Testing:** unit test Rust untuk parsing, matching, agregasi, dan validasi.

Gunakan versi dependency yang kompatibel satu sama lain dan kunci versi dependency di project. Jangan mengandalkan command atau API Tauri versi lama.

### Target platform
- Linux sebagai platform prioritas.
- Windows sebagai platform yang wajib didukung.
- Jangan menggunakan path absolut yang hanya berlaku pada satu OS.
- Simpan database dan data aplikasi pada application data directory yang disediakan OS melalui API Tauri/path.
- Perhatikan perbedaan dependency build dan langkah packaging Linux/Windows.
- Dokumentasikan cara development, build, dan packaging untuk kedua OS.

## 4. Alur penggunaan aplikasi

### Tahap A — Setup awal
Saat aplikasi pertama kali dibuka, tampilkan halaman setup/onboarding.

Pengguna dapat memasukkan:
- Daftar akun WL.
- Daftar produk yang sedang diiklankan.

Pengguna harus dapat menambah beberapa item, mengedit nama, dan menghapus item. Nama WL dan nama produk wajib diisi dan tidak boleh hanya berisi spasi.

Setelah setup selesai, pengguna masuk ke Dashboard.

Jika aplikasi dibuka kembali, konfigurasi yang sudah disimpan harus tetap tersedia. Jangan memaksa pengguna mengulang setup setiap kali aplikasi dibuka.

### Tahap B — Dashboard dan import CSV
Dashboard menampilkan:
- Daftar akun WL yang sudah dikonfigurasi.
- Status file untuk setiap akun: belum diunggah / sudah diunggah / gagal dibaca.
- Kontrol untuk memilih dan mengimpor satu file CSV untuk setiap akun WL.
- Tombol **Clear File** pada setiap akun WL yang file-nya sudah diunggah.
- Tombol untuk memulai/memperbarui proses laporan setelah file yang diperlukan tersedia.

Setiap file yang diunggah harus terhubung dengan akun WL yang dipilih. Jangan menebak akun WL dari isi file.

**Aturan proses:** laporan dihitung setelah file untuk seluruh akun WL aktif yang terdaftar sudah berhasil diimpor. Jika masih ada akun WL aktif yang belum memiliki file, tampilkan daftar akun yang belum memiliki file dan jangan menampilkan laporan seolah-olah sudah lengkap. Jika desain memungkinkan, pengguna boleh melihat status import, tetapi hasil akhir harus diberi status belum lengkap sampai seluruh file tersedia.

### Tahap C — Processing
Setelah seluruh file WL berhasil diimpor:
1. Parse setiap file CSV.
2. Temukan kolom campaign dan kolom spending.
3. Baca setiap record/baris data.
4. Cocokkan `Campaign name` terhadap daftar produk.
5. Ambil nilai spending dari kolom spending yang terdeteksi.
6. Jumlahkan spending per produk untuk setiap akun WL.
7. Pisahkan campaign yang tidak cocok ke bagian **Unmatched Campaigns**.
8. Tampilkan hasil laporan dan ringkasan validasi.

Proses harus dapat dijalankan ulang setelah file diganti, daftar WL diubah, atau daftar produk diubah.

### Tahap D — Pengaturan data
Sediakan halaman pengaturan/manajemen untuk:
- Melihat daftar akun WL.
- Menambah akun WL.
- Mengedit nama akun WL.
- Menghapus akun WL.
- Melihat daftar produk.
- Menambah produk.
- Mengedit nama produk.
- Menghapus produk.
- Mengelola Matching Keywords untuk setiap produk (tambah, edit, hapus).
- Menampilkan daftar keyword per produk dengan jelas agar typo/alias dapat diperiksa.

Jika item dihapus atau diubah setelah ada file yang diimpor, minta konfirmasi dan jelaskan dampaknya. Hasil laporan harus dihitung ulang berdasarkan konfigurasi terbaru. Jangan menghapus data impor yang tidak terkait tanpa alasan.

## 5. Aturan matching Campaign name

### Kolom sumber
Nama kolom campaign utama adalah:

`Campaign name`

Pencocokan dilakukan dengan memeriksa apakah **nama produk atau salah satu Matching Keywords milik produk** terdapat di dalam teks `Campaign name` (substring / contains matching), bukan harus sama persis.

Setiap produk memiliki:
- **Product Name:** nama utama yang ditampilkan pada laporan.
- **Matching Keywords:** daftar kata/frasa alternatif yang secara eksplisit ditambahkan pengguna untuk mengenali campaign produk tersebut. Nama utama produk otomatis menjadi salah satu keyword dan tidak perlu dimasukkan ulang.

Contoh konfigurasi:

| Product Name | Matching Keywords tambahan |
|---|---|
| Perbaikan Baterai | `Perbaikanh batreai`, `Perbaikan batreai`, `Servis baterai` |
| Pembersih Wajan | `Pembersih kerak wajan` |
| Sikat Wajan | `Sikat pembersih wajan` |

Contoh campaign:
- `Perbaikan baterai - ABO`
- `Perbaikanh batreai - CBO`
- `Pembersih wajan - Testing`
- `Sikat wajan - Testing`

Campaign kedua tetap cocok dengan produk **Perbaikan Baterai** karena frasa typo `Perbaikanh batreai` telah ditambahkan sebagai Matching Keyword. Campaign Pembersih Wajan dan Sikat Wajan masuk ke produk masing-masing karena masing-masing memiliki keyword yang berbeda.

**Aturan yang dipilih pengguna: A — satu campaign boleh cocok dengan lebih dari satu produk.**

Jika teks campaign cocok dengan keyword dari dua produk berbeda, spending campaign tersebut dimasukkan ke kedua produk. Contoh: jika campaign mengandung keyword yang terdaftar untuk Pembersih Wajan dan Sikat Wajan, campaign masuk ke kedua produk. Jangan memilih satu produk saja berdasarkan keyword terpanjang atau prioritas tertentu.

Ini adalah perilaku yang disengaja. Karena itu, total lintas produk dapat menghitung campaign yang sama lebih dari sekali. Jangan mengubahnya diam-diam menjadi longest-match atau single-match.

### Ketentuan matching
- Matching tidak peka huruf besar/kecil (case-insensitive).
- Pangkas whitespace di awal/akhir nama produk, setiap Matching Keyword, dan campaign sebelum matching.
- Nama produk dan setiap Matching Keyword kosong tidak boleh disimpan.
- Matching Keyword harus dikelola pengguna; pengguna dapat menambah, mengedit, dan menghapus keyword untuk setiap produk.
- Nama utama produk otomatis berfungsi sebagai keyword.
- Jika satu campaign mengandung keyword dari beberapa produk, tambahkan spending campaign tersebut ke setiap produk yang cocok.
- Satu campaign tidak boleh dihitung lebih dari satu kali untuk produk yang sama, meskipun lebih dari satu keyword milik produk tersebut cocok atau keyword yang sama muncul berulang kali di campaign.
- Keyword harus dicocokkan sebagai frasa/substring sesuai teks yang dimasukkan; jangan mengarang alias, singkatan, kode produk, atau sinonim secara otomatis.
- **Jangan melakukan fuzzy matching atau koreksi typo otomatis.** Typo hanya akan dikenali jika pengguna menambahkannya secara eksplisit sebagai Matching Keyword. Ini mencegah campaign yang mirip secara tidak sengaja masuk ke produk yang salah.
- Hindari keyword terlalu umum seperti `wajan` jika ada beberapa produk terkait wajan. Gunakan frasa spesifik seperti `pembersih wajan` dan `sikat wajan`.
- Tampilkan keyword yang cocok pada detail hasil/debug report agar pengguna dapat memahami alasan sebuah campaign masuk ke suatu produk.

### Campaign tanpa nama
Jika `Campaign name` kosong atau hanya berisi whitespace:
- Jangan masukkan ke produk mana pun.
- Masukkan ke kategori diagnostik khusus, misalnya **Invalid / Empty Campaign Name**, bukan ke Unmatched Campaigns biasa.
- Tampilkan jumlah baris dan total spending dari record tersebut agar pengguna mengetahui ada spending yang belum dapat diklasifikasikan.

## 6. Aturan spending dan agregasi

### Kolom spending
Pada file contoh yang diberikan, kolom spending adalah:

`Amount spent (IDR)`

Nama kolom yang pernah disebut dalam deskripsi awal adalah `Amount Spend`, tetapi implementasi harus mendukung nama kolom aktual dari file contoh tersebut.

### Deteksi kolom
- Prioritaskan nama kolom `Campaign name` untuk campaign.
- Untuk spending, prioritaskan `Amount spent (IDR)`.
- Sediakan alias yang masuk akal untuk variasi export Meta Ads, termasuk `Amount Spend`, jika kolom utama tidak ditemukan.
- Pencocokan nama header harus mengabaikan perbedaan kapitalisasi dan whitespace di tepi.
- Jika kolom wajib tidak ditemukan atau ada lebih dari satu kandidat yang ambigu, jangan lanjutkan diam-diam. Tampilkan error yang menjelaskan kolom yang dibutuhkan dan kandidat yang ditemukan.
- Jangan memilih kolom spending lain secara spekulatif.

### Perhitungan
Untuk setiap akun WL dan setiap produk:
- Jumlahkan seluruh nilai spending dari baris campaign yang cocok dengan produk tersebut.
- Baris dengan spending 0 tetap valid, tetapi tidak mengubah total.
- Nilai total harus disimpan/dihitung dengan presisi yang aman untuk nilai mata uang; hindari floating-point rounding error.
- Mata uang laporan adalah IDR untuk format file contoh.
- Tampilkan nilai spending dengan format rupiah yang mudah dibaca di UI.
- Nilai clipboard harus berupa angka mentah tanpa `Rp`, tanpa pemisah ribuan, dan tanpa teks tambahan. Contoh: `300000`.

### Data tidak valid
- Spending kosong: tandai sebagai data invalid atau perlakukan sebagai nol hanya jika format sumber memang secara eksplisit merepresentasikan nol; jangan mengubah nilai kosong menjadi nol tanpa peringatan.
- Spending non-numerik: tandai sebagai invalid dan tampilkan jumlah baris bermasalah.
- Nilai negatif: jangan dibuang otomatis; tandai dan tampilkan dalam validasi agar pengguna dapat memeriksa.
- Jangan membiarkan satu baris invalid membuat seluruh aplikasi crash.
- Pastikan total yang ditampilkan dapat ditelusuri ke baris sumber.

## 7. CSV import: delimiter, encoding, dan format

Pengguna menginginkan import yang fleksibel dan tidak mengasumsikan satu delimiter atau satu pengaturan regional laptop.

### Delimiter
Deteksi delimiter secara otomatis berdasarkan isi file. Minimal dukung:
- Comma: `,`
- Semicolon: `;`
- Tab: `\t`
- Pipe: `|`

Jangan mengasumsikan delimiter berdasarkan regional setting OS saja. Struktur file yang diimpor menjadi acuan utama.

Jika deteksi delimiter tidak meyakinkan:
- Tampilkan preview beberapa baris.
- Sediakan pilihan delimiter manual.
- Jangan memproses file dengan delimiter tebakan tanpa memberi tahu pengguna.

### Quoted fields
Parser harus mendukung CSV quoting dengan benar:
- Field yang mengandung delimiter di dalam tanda kutip.
- Escaped quote.
- Baris dengan koma di dalam nama campaign, seperti contoh file `dataMetaAds.csv`.

Jangan memecah baris menggunakan operasi `split(',')` sederhana.

### Encoding
- UTF-8 sebagai prioritas.
- Dukung UTF-8 BOM.
- Jika encoding tidak dapat dibaca, tampilkan error yang jelas dan jangan menghasilkan laporan parsial seolah-olah valid.
- Jika memungkinkan, sediakan fallback encoding yang umum untuk file export Windows, tetapi jangan menebak encoding secara diam-diam.

### Angka dan format lokal
- Parsing angka harus mendukung format angka yang wajar pada export Meta Ads.
- Jangan mengandalkan locale laptop sebagai satu-satunya penentu format angka.
- Gunakan header mata uang seperti `(IDR)` sebagai petunjuk, tetapi validasi isi nilai.
- Jika format angka ambigu (contoh pemisah titik/koma dapat bermakna desimal atau ribuan), minta pengguna memilih format atau tampilkan preview dan hasil interpretasi sebelum processing.
- Jangan mengubah nilai mata uang tanpa instruksi.

### Preview dan validasi import
Sebelum import final, tampilkan:
- Nama file.
- Delimiter terdeteksi.
- Encoding yang digunakan.
- Kolom campaign yang terdeteksi.
- Kolom spending yang terdeteksi.
- Jumlah baris data yang terbaca.
- Contoh beberapa baris hasil parsing.
- Peringatan jika ada campaign kosong atau spending invalid.

Sediakan tindakan untuk membatalkan import jika deteksi/preview tidak benar.

## 8. Tampilan laporan

### Struktur laporan
Tampilkan satu bagian/tabel untuk setiap produk.

Contoh:

#### Produk: K8 Kacamata Polarized

| Akun WL | Spending |
|---|---:|
| WL 01 | Rp300.000 |
| WL 02 | Rp450.000 |
| WL 03 | Rp125.000 |
| **Total** | **Rp875.000** |

Ketentuan:
- Setiap produk memiliki tabel sendiri.
- Baris akun WL mengikuti urutan akun yang tersimpan di halaman pengaturan/setup.
- Akun WL yang tidak memiliki campaign cocok tetap ditampilkan dengan spending `0`, bukan dihilangkan.
- Total adalah penjumlahan spending semua akun WL untuk produk tersebut.
- Total lintas produk dapat mengandung double counting sesuai aturan matching multi-produk yang dipilih pengguna.

### Tombol Copy
Setiap tabel produk memiliki tombol **Copy Spending**.

Ketika diklik, salin **hanya kolom Spending**, tanpa:
- Nama akun WL.
- Judul kolom.
- Nama produk.
- Total.
- Simbol mata uang.
- Pemisah ribuan.
- Teks penjelasan.

Contoh isi clipboard untuk tiga akun WL:

```text
300000
450000
125000
```

Ketentuan:
- Satu nilai per baris.
- Urutan harus sama persis dengan urutan akun WL yang ditampilkan di tabel.
- Sertakan nilai `0` untuk akun yang tidak memiliki campaign cocok agar posisi paste tetap konsisten.
- Jangan sertakan baris Total.
- Setelah berhasil, tampilkan feedback singkat seperti “Spending berhasil disalin”.
- Jika clipboard gagal, tampilkan pesan error yang dapat dimengerti.

Format ini ditujukan agar pengguna dapat langsung paste ke satu kolom spreadsheet.

### Unmatched Campaigns
Sediakan bagian khusus **Unmatched Campaigns** untuk baris yang:
- Memiliki `Campaign name` yang tidak mengandung nama produk mana pun.
- Memiliki nilai campaign yang valid, tetapi tidak cocok dengan produk terdaftar.

Tampilkan minimal:
- Akun WL.
- Campaign name.
- Spending.
- Jumlah baris/record (jika ada pengelompokan).
- Total spending unmatched per akun WL dan keseluruhan.

Jangan gabungkan campaign kosong ke Unmatched Campaigns biasa; tampilkan pada kategori Invalid / Empty Campaign Name.

## 9. Clear File dan pengelolaan import

Setiap akun WL yang sudah memiliki file impor harus memiliki tombol **Clear File**.

Perilaku:
1. Ketika diklik, tampilkan dialog konfirmasi yang menyebut akun WL terkait.
2. Setelah dikonfirmasi, hapus data import dan hasil kalkulasi yang berasal dari file akun WL tersebut.
3. Ubah status akun menjadi belum diunggah.
4. Jangan menghapus konfigurasi/nama akun WL.
5. Jangan menghapus daftar produk.
6. Jangan menghapus file/data dari akun WL lain.
7. Tandai laporan sebagai belum lengkap dan jangan tampilkan laporan lama seolah-olah masih valid.
8. Pengguna dapat mengunggah file pengganti untuk akun tersebut dan menjalankan proses ulang.

Jika aplikasi menyimpan salinan file sumber, Clear File juga harus menghapus salinan tersebut. Jangan menghapus file asli pengguna dari lokasi asalnya.

Sediakan pula cara yang jelas untuk mengganti file dengan file baru. Mengganti file harus meminta konfirmasi atau memberikan peringatan bahwa hasil import lama akan diganti.

## 10. Penyimpanan lokal dan persistensi

Gunakan SQLite untuk menyimpan konfigurasi dan status import secara lokal.

Data yang perlu dipertahankan:
- Daftar akun WL beserta urutannya.
- Daftar produk beserta urutannya.
- Metadata import per akun WL.
- Data hasil parsing atau data yang diperlukan untuk membangun ulang laporan.
- Preferensi aplikasi yang relevan.

Saat aplikasi ditutup dan dibuka kembali:
- Daftar WL dan produk harus tetap tersedia.
- Status file yang sudah diimpor harus tetap konsisten.
- Laporan dapat dibangun ulang dari data import tersimpan.
- Jika data import tidak tersedia atau rusak, tampilkan status yang benar dan minta pengguna mengimpor ulang.

Semua data disimpan di perangkat pengguna. Tidak ada pengiriman CSV atau data spending ke server eksternal.

## 11. UX dan halaman aplikasi

Minimal sediakan halaman/area berikut:

### A. First-run Setup
- Input nama akun WL.
- Tambah/hapus item WL.
- Input nama produk.
- Tambah/hapus item produk.
- Validasi input.
- Tombol simpan dan lanjutkan.

### B. Dashboard / Import
- Daftar WL dan status import.
- Tombol upload CSV per WL.
- Preview dan validasi CSV.
- Tombol Clear File per WL.
- Indikator jumlah file berhasil, belum diunggah, dan gagal.
- Tombol proses/generate report.

### C. Spending Report
- Ringkasan status laporan.
- Tabel terpisah per produk.
- Total per produk.
- Tombol Copy Spending per produk.
- Bagian Unmatched Campaigns.
- Bagian Invalid / Empty Campaign Name.
- Ringkasan baris invalid dan peringatan.

### D. Settings / Manage Data
- CRUD akun WL.
- CRUD produk.
- Pengaturan urutan WL dan produk.
- Konfirmasi saat menghapus atau mengubah item yang berdampak pada laporan.

### Prinsip UI
- Desktop-first, tetapi tetap nyaman pada ukuran jendela yang lebih kecil.
- Navigasi jelas dan tidak terlalu ramai.
- Status import mudah dikenali.
- Gunakan dialog konfirmasi untuk tindakan destruktif.
- Berikan pesan error yang spesifik dan dapat ditindaklanjuti.
- Jangan menampilkan angka laporan yang sudah stale setelah data/configuration berubah.

## 12. Arsitektur kode dan modularitas

Pisahkan tanggung jawab frontend, command Tauri, domain logic, parsing, persistence, dan report generation.

Contoh struktur yang disarankan (boleh disesuaikan jika ada alasan teknis yang jelas):

```text
meta-ads-spending-reporter/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands/
│   │   │   ├── mod.rs
│   │   │   ├── wl_commands.rs
│   │   │   ├── product_commands.rs
│   │   │   ├── import_commands.rs
│   │   │   └── report_commands.rs
│   │   ├── domain/
│   │   │   ├── mod.rs
│   │   │   ├── wl.rs
│   │   │   ├── product.rs
│   │   │   ├── campaign.rs
│   │   │   └── spending.rs
│   │   ├── services/
│   │   │   ├── mod.rs
│   │   │   ├── matching_service.rs
│   │   │   ├── report_service.rs
│   │   │   └── import_service.rs
│   │   ├── parsers/
│   │   │   ├── mod.rs
│   │   │   ├── csv_parser.rs
│   │   │   ├── delimiter_detector.rs
│   │   │   ├── encoding_detector.rs
│   │   │   └── number_parser.rs
│   │   ├── repositories/
│   │   │   ├── mod.rs
│   │   │   ├── wl_repository.rs
│   │   │   ├── product_repository.rs
│   │   │   ├── import_repository.rs
│   │   │   └── report_repository.rs
│   │   ├── models/
│   │   │   ├── mod.rs
│   │   │   ├── import_models.rs
│   │   │   └── report_models.rs
│   │   ├── database/
│   │   │   ├── mod.rs
│   │   │   ├── connection.rs
│   │   │   └── migrations/
│   │   └── errors/
│   │       ├── mod.rs
│   │       └── app_error.rs
│   ├── capabilities/
│   ├── icons/
│   └── tauri.conf.json
├── src/
│   ├── app/
│   ├── components/
│   ├── features/
│   │   ├── setup/
│   │   ├── dashboard/
│   │   ├── import/
│   │   ├── reports/
│   │   └── settings/
│   ├── hooks/
│   ├── lib/
│   ├── types/
│   └── main.tsx
├── public/
├── package.json
├── README.md
└── PROJECT_SPEC.md
```

Hindari menaruh seluruh logika dalam `main.rs`, satu command besar, atau satu komponen frontend besar.

### Prinsip backend
- Command Tauri hanya menangani komunikasi request/response dan validasi batas input.
- Business logic berada di service/domain layer.
- Repository bertanggung jawab terhadap akses SQLite.
- Parser CSV tidak boleh bergantung pada UI.
- Matching dan agregasi harus dapat diuji tanpa menjalankan aplikasi desktop.
- Gunakan tipe data yang jelas untuk ID, uang, status import, dan error.
- Hindari `unwrap()`/`expect()` pada jalur input pengguna yang dapat menyebabkan aplikasi crash.

## 13. Model data konseptual

Rancang skema SQLite yang setidaknya dapat merepresentasikan:

### `wl_accounts`
- `id`
- `name`
- `sort_order`
- `is_active`
- `created_at`
- `updated_at`

### `products`
- `id`
- `name`
- `sort_order`
- `is_active`
- `created_at`
- `updated_at`

### `product_matching_keywords`
- `id`
- `product_id`
- `keyword`
- `created_at`
- `updated_at`

Catatan: nama utama produk otomatis menjadi keyword saat matching. Tabel ini menyimpan keyword tambahan yang dikelola pengguna. Terapkan validasi agar keyword kosong tidak disimpan. Pertimbangkan unique constraint yang sesuai setelah normalisasi agar keyword duplikat untuk produk yang sama tidak menambah hasil secara ganda.

### `imports`
- `id`
- `wl_account_id`
- `source_file_name`
- `delimiter`
- `encoding`
- `status`
- `imported_at`
- `row_count`
- `warning_count`

### `campaign_rows`
- `id`
- `import_id`
- `campaign_name`
- `spending_minor_or_integer`
- `row_number`
- `parse_status`
- `parse_error`

Skema final boleh berkembang, tetapi harus memiliki foreign key, migration, dan kebijakan penghapusan yang aman. Pastikan tipe penyimpanan spending cocok dengan IDR dan tidak menimbulkan floating-point error.

## 14. Error handling dan transparansi

Aplikasi harus memberikan informasi yang jelas untuk:
- File bukan CSV atau tidak dapat dibaca.
- Delimiter tidak dapat dideteksi.
- Encoding tidak didukung.
- Header wajib tidak ditemukan.
- Header ambigu.
- Baris campaign kosong.
- Spending kosong atau non-numerik.
- File untuk WL belum diunggah.
- Import gagal.
- Clipboard gagal.
- Database gagal dibaca/ditulis.

Tampilkan ringkasan import, misalnya:
- Total baris data.
- Baris berhasil diproses.
- Baris cocok dengan satu atau lebih produk.
- Baris unmatched.
- Baris campaign kosong.
- Baris spending invalid.

Jangan menyembunyikan invalid rows dan jangan menganggap laporan lengkap jika ada kegagalan import yang membuat data tidak dapat dihitung.

## 15. Testing dan acceptance criteria

Buat unit test untuk setidaknya skenario berikut:

### CSV parsing
- CSV comma-delimited.
- CSV semicolon-delimited.
- CSV tab-delimited.
- CSV pipe-delimited.
- Campaign name berisi koma di dalam quoted field.
- UTF-8 BOM.
- Header dengan variasi kapitalisasi/whitespace.
- File dengan header wajib hilang.
- Delimiter ambigu.
- Format angka yang ambigu.

### Matching dan agregasi
- Nama produk ditemukan sebagai substring.
- Matching Keyword tambahan dapat mencocokkan variasi penulisan/typo yang dimasukkan pengguna secara eksplisit.
- Contoh `Perbaikanh batreai` cocok dengan produk `Perbaikan Baterai` jika frasa tersebut didaftarkan sebagai Matching Keyword.
- Tanpa Matching Keyword tersebut, typo tidak otomatis dianggap cocok.
- Matching tidak peka kapitalisasi.
- Satu campaign cocok dengan keyword dari dua produk; spending masuk ke keduanya sesuai aturan A.
- Produk `Pembersih Wajan` dan `Sikat Wajan` hanya cocok dengan nama/keyword masing-masing; keyword generik `wajan` tidak boleh ditambahkan otomatis.
- Jika beberapa keyword dari produk yang sama cocok pada satu campaign, spending tetap dihitung satu kali untuk produk tersebut.
- Beberapa campaign untuk satu produk dijumlahkan.
- Satu campaign tidak menggandakan nilai untuk produk yang sama.
- Campaign tidak cocok masuk Unmatched Campaigns.
- Campaign kosong masuk Invalid / Empty Campaign Name.
- WL tanpa campaign cocok tetap menghasilkan nilai 0.
- Urutan akun pada output konsisten dengan `sort_order`.

### Copy
- Clipboard berisi hanya angka spending.
- Satu nilai per baris.
- Tidak ada nama WL, header, total, simbol Rp, atau pemisah ribuan.
- Nilai 0 tetap disertakan.
- Urutan nilai sama dengan urutan tabel WL.

### Clear File
- Clear File menghapus data import untuk WL terpilih.
- Clear File tidak menghapus konfigurasi WL.
- Clear File tidak menghapus produk.
- Clear File tidak memengaruhi import WL lain.
- Report berubah menjadi belum lengkap setelah file dihapus.
- File asli di lokasi pengguna tidak ikut terhapus.

### Acceptance criteria
Aplikasi dianggap memenuhi spesifikasi jika:
1. Pengguna dapat setup beberapa akun WL dan produk.
2. Konfigurasi tetap tersimpan setelah aplikasi ditutup dan dibuka kembali.
3. Pengguna dapat mengimpor CSV terpisah untuk setiap WL.
4. Aplikasi mendeteksi delimiter yang didukung atau meminta pilihan manual.
5. Aplikasi membaca `Campaign name` dan `Amount spent (IDR)` dari contoh CSV.
6. Aplikasi menjumlahkan spending per produk per WL.
7. Pengguna dapat mengelola Matching Keywords tambahan untuk setiap produk.
8. Typo/alias hanya cocok jika didaftarkan secara eksplisit sebagai Matching Keyword.
9. Satu campaign dapat masuk ke beberapa produk jika cocok dengan nama utama atau Matching Keywords dari beberapa produk.
10. Campaign yang tidak cocok tampil pada Unmatched Campaigns.
11. Campaign kosong dan spending invalid dilaporkan secara terpisah.
12. Tabel setiap produk menampilkan seluruh WL dalam urutan yang konsisten, termasuk spending 0.
13. Tombol Copy menyalin hanya nilai spending, satu nilai per baris, tanpa total.
14. Tombol Clear File hanya membersihkan import akun WL terpilih dan membuat laporan berstatus belum lengkap.
15. Pengguna dapat menambah, mengedit, dan menghapus akun WL serta produk.
16. Aplikasi dapat dijalankan dan dibuild di Linux serta Windows.

## 16. Rencana implementasi bertahap

Jangan membangun semua fitur sekaligus tanpa validasi. Kerjakan bertahap dan pastikan setiap tahap dapat dijalankan.

### Tahap 1 — Project foundation
- Inisialisasi Tauri 2 + Rust + React + TypeScript + Vite.
- Siapkan struktur modular.
- Siapkan SQLite dan migration.
- Pastikan aplikasi dapat berjalan di Linux.

### Tahap 2 — Setup dan persistence
- CRUD akun WL.
- CRUD produk.
- Persistensi SQLite.
- First-run onboarding dan halaman settings.

### Tahap 3 — CSV import
- File picker per akun WL.
- Delimiter/encoding detection.
- Header detection.
- Preview dan validasi.
- Simpan data import lokal.

### Tahap 4 — Matching dan report engine
- Implementasi substring matching multi-produk.
- Implementasi agregasi spending.
- Unmatched Campaigns.
- Invalid / Empty Campaign Name.
- Unit test untuk semua aturan perhitungan.

### Tahap 5 — Report UI dan clipboard
- Tabel per produk.
- Total per produk.
- Copy Spending.
- Urutan WL konsisten.
- Feedback clipboard.

### Tahap 6 — Clear File dan edge cases
- Clear File per WL.
- Replace file.
- Invalidation/recalculation report.
- Penanganan data invalid dan error.

### Tahap 7 — Cross-platform packaging
- Uji Linux.
- Uji Windows.
- Dokumentasikan dependency build.
- Siapkan artifact/package sesuai platform.
- Periksa path, permission, clipboard, dan file picker pada kedua OS.

Di setiap tahap:
- Jelaskan file yang dibuat/diubah.
- Jalankan formatter dan test yang relevan.
- Perbaiki error sebelum lanjut.
- Jangan melewati acceptance criteria.
- Jangan menghapus atau menimpa file proyek yang sudah ada tanpa memeriksa isinya terlebih dahulu.

## 17. File contoh

Gunakan file contoh pengguna bernama `dataMetaAds.csv` sebagai salah satu fixture pengujian import.

Informasi yang terverifikasi dari file contoh:
- Header campaign: `Campaign name`
- Header spending: `Amount spent (IDR)`
- File menggunakan delimiter comma.
- File memiliki 20 kolom.
- Terdapat setidaknya satu baris dengan `Campaign name` kosong dan spending terisi; baris semacam ini harus masuk ke Invalid / Empty Campaign Name dan tidak boleh diam-diam diatribusikan ke produk.

Jangan menganggap semua export Meta Ads akan memiliki delimiter, header, atau format angka yang sama. Implementasikan deteksi dan validasi sebagaimana dijelaskan pada spesifikasi.

## 18. Instruksi akhir V1

Ketentuan V1 pada bagian sebelumnya tetap berlaku, dengan penambahan dan penyesuaian V2 pada bagian 19–30 di bawah ini. Jika ada konflik, aturan V2 yang secara eksplisit memperluas bagian V1 menjadi acuan untuk fitur terkait; fitur V1 lain tetap dipertahankan.

---

## 19. Prinsip pengembangan V2 — extend, jangan rebuild

AI Coding Agent wajib mengikuti aturan berikut sebelum menulis kode:
1. Periksa repository dan kondisi aplikasi yang sudah ada terlebih dahulu.
2. Baca struktur folder, `Cargo.toml`, `package.json`, konfigurasi Tauri, migrations SQLite, command Tauri, service, repository, model, dan UI yang sudah ada.
3. Jalankan aplikasi dan test yang tersedia jika lingkungan memungkinkan; catat kondisi awal.
4. Identifikasi skema database dan pola arsitektur aktual. Jangan mengasumsikan struktur proyek persis sama dengan contoh pada dokumen V1.
5. Buat rencana perubahan yang menambahkan modul OrderOnline dan report baru dengan perubahan minimal pada modul V1.
6. Jangan menghapus, mengganti, atau mereset database, konfigurasi, data import Meta Ads, akun WL, produk, Matching Keywords, atau preferensi yang sudah ada.
7. Jangan menginisialisasi project Tauri/React baru di atas project lama.
8. Jangan mengubah business rules V1, termasuk multi-product campaign matching, format Copy Spending, dan perilaku Clear File.
9. Gunakan SQLite migrations yang additive dan aman. Migration harus mempertahankan seluruh data V1.
10. Jika struktur aktual berbeda dari spesifikasi contoh, adaptasikan implementasi terhadap proyek aktual dan dokumentasikan perubahan. Jangan melakukan refactor besar yang tidak diperlukan untuk fitur V2.

**Prioritas mutlak:** setelah upgrade ke V2, pengguna harus tetap melihat konfigurasi WL, produk, Matching Keywords, import Meta Ads, dan hasil yang sudah ada. Tidak boleh ada kehilangan data V1 akibat upgrade.

## 20. Fitur baru V2: OrderOnline CSV Import

### Tujuan
Tambahkan kemampuan mengimpor satu file CSV export OrderOnline yang dapat berisi order dari beberapa produk dan beberapa akun WL sekaligus. Berbeda dari Meta Ads yang diimpor per WL, file OrderOnline merupakan satu import global karena identitas WL ditentukan dari isi kolom `product`.

### UI dan alur
Tambahkan area/halaman **OrderOnline Import** atau bagian yang jelas pada Dashboard:
- Upload satu file CSV OrderOnline.
- Tampilkan nama file, waktu import, jumlah baris, dan status import.
- Tampilkan preview beberapa baris beserta kolom penting yang terdeteksi.
- Tampilkan hasil validasi kolom wajib.
- Sediakan tombol Import/Process setelah preview valid.
- Sediakan tombol **Replace File** untuk mengganti file OrderOnline yang sedang aktif, dengan konfirmasi bahwa hasil import dan laporan OrderOnline sebelumnya akan diganti.
- Sediakan tombol **Clear File** khusus OrderOnline. Tindakan ini hanya menghapus import OrderOnline dan hasil laporan Lead/Paid/Regional yang bersumber darinya; tidak boleh menghapus file Meta Ads, konfigurasi WL, produk, Matching Keywords, atau Spending Report V1.
- Import OrderOnline harus tetap tersimpan setelah aplikasi ditutup dan dibuka kembali.

### Kolom sumber OrderOnline
Kolom yang digunakan:
- `product`: sumber utama untuk identifikasi produk dan WL.
- `payment_status`: sumber status pembayaran.
- `province`: sumber wilayah untuk Regional Report.

**Kolom `product_code` harus diabaikan sepenuhnya.** Jangan membaca, memvalidasi, mencocokkan, menyimpan sebagai kunci bisnis, atau menggunakan kolom tersebut untuk menentukan produk/WL. Keberadaan maupun perubahan nilainya tidak boleh memengaruhi hasil laporan.

Kolom lain dalam file OrderOnline juga tidak berpengaruh pada perhitungan V2 kecuali diperlukan secara teknis untuk identifikasi record atau diagnosis import. Jangan menggunakan `quantity`, `product_price`, `status`, `order_type`, `variation`, atau kolom lain untuk mengubah jumlah Lead/Paid.

### Parsing CSV
Gunakan kemampuan CSV parser yang sudah ada bila memungkinkan. Parser harus mendukung delimiter, quoted fields, UTF-8/BOM, dan validasi sebagaimana prinsip import V1. Jangan mengasumsikan export OrderOnline selalu memiliki delimiter tertentu.

Deteksi header wajib secara case-insensitive dan trim whitespace di tepi. Header wajib yang harus tersedia adalah `product`, `payment_status`, dan `province`. Jika salah satu tidak ditemukan atau ambigu, hentikan proses import dan tampilkan error yang jelas; jangan menghasilkan laporan parsial.

## 21. Aturan identifikasi produk dan akun WL dari kolom `product`

### Prinsip utama
Satu-satunya sumber untuk mengidentifikasi produk dan akun WL dari OrderOnline adalah teks pada kolom `product`. Pencocokan menggunakan konfigurasi yang sudah tersedia pada V1:
- Produk: daftar **Products** dan **Matching Keywords** yang sudah dikonfigurasi.
- WL: daftar akun WL yang sudah dikonfigurasi pada **WL Settings**.

Jangan menambahkan Product Code, WL Code, atau field konfigurasi baru khusus OrderOnline. Jangan memakai `product_code`.

### Urutan identifikasi wajib
Untuk setiap baris OrderOnline:
1. Baca teks kolom `product` dan trim whitespace di awal/akhir.
2. Cocokkan nama produk/Matching Keywords menggunakan aturan matching produk yang sudah ada di V1 (case-insensitive, substring/contains, tanpa fuzzy matching otomatis). Nama utama produk otomatis menjadi keyword.
3. Setelah identitas produk ditemukan, identifikasi WL dari teks `product` yang sama dengan mencocokkan identitas/nama WL yang sudah terdaftar pada Settings.
4. Order hanya dinyatakan valid jika produk dan WL sama-sama berhasil dicocokkan.
5. Setelah produk dan WL valid, barulah order boleh masuk ke Spending Report Lead/Paid dan Regional Report.

### WL identifier
Pada data contoh OrderOnline, angka seperti `24120`, `24121`, dan `11550` merupakan identitas akun WL yang telah/akan dimasukkan sebagai nama akun pada WL Settings. Contoh:
- `K.4 Perbaikan Baterai Portable - 24120` → produk Perbaikan Baterai Portable, WL `24120`.
- `K.4 Perbaikan Baterai Portable - 24121` → produk Perbaikan Baterai Portable, WL `24121`.
- `AZ Perbaikan Baterai Portable 11550 (SF)` → produk Perbaikan Baterai Portable, WL `11550`.

Gunakan nilai/nama WL yang tersimpan di Settings sebagai acuan, bukan daftar angka hard-coded. Pencocokan identifier WL harus menghindari partial match yang keliru: misalnya WL `24120` tidak boleh dianggap cocok dengan token `241201`. Gunakan batas token yang jelas (misalnya batas non-alfanumerik) dan normalisasi case/whitespace yang aman.

Tidak semua angka yang muncul pada teks `product` otomatis merupakan WL. Hanya identifier yang cocok dengan nama salah satu akun WL terdaftar yang boleh dipakai. Teks tambahan selain nama produk dan WL tidak berpengaruh pada agregasi.

Jika satu nilai `product` cocok dengan lebih dari satu produk yang dikonfigurasi, jangan memilih secara diam-diam. Ikuti aturan V1 bahwa matching dapat menghasilkan lebih dari satu produk hanya jika konfigurasi keyword memang mengakibatkan beberapa produk cocok; namun untuk OrderOnline, karena setiap order perlu dipetakan ke produk yang dimaksud, tampilkan kondisi multi-match secara eksplisit sebagai ambiguous/unmatched dan jangan menggandakan Lead/Paid ke beberapa produk tanpa keputusan bisnis khusus. Catat kondisi ini pada Unmatched Orders agar pengguna dapat memperbaiki Matching Keywords.

### Order tanpa WL atau produk
Contoh `AZ Perbaikan Baterai Portable (SF)` tidak mengandung identifier WL yang terdaftar. Walaupun nama produknya cocok, order ini **tidak valid untuk laporan**.

Jika produk tidak ditemukan, atau WL tidak ditemukan/tidak terdaftar:
- Masukkan baris ke **Unmatched Orders**.
- Jangan hitung Lead atau Paid untuk order tersebut pada Spending Report.
- Jangan hitung Lead atau Paid untuk order tersebut pada Regional Report.
- Jangan menebak produk atau WL berdasarkan kode/kolom lain.

Jika produk dan WL keduanya tidak ditemukan, tampilkan alasan keduanya pada detail Unmatched Orders. Jika hanya salah satunya gagal, tampilkan alasan spesifiknya.

## 22. Aturan perhitungan Lead dan Paid

Gunakan kolom `payment_status` saja untuk menentukan Lead dan Paid. Satu baris order valid dihitung sebagai satu Lead, terlepas dari nilai `quantity` atau kolom lain.

Aturan:
- `payment_status = paid` (case-insensitive setelah trim): Lead +1 dan Paid +1.
- `payment_status = unpaid` (case-insensitive setelah trim): Lead +1 dan Paid +0.
- Jangan menghitung nilai `quantity` sebagai multiplier. Satu record order = satu Lead.
- Jangan menggunakan `status`, `payment_method`, atau kolom lain sebagai pengganti `payment_status`.

Status selain `paid` atau `unpaid`, termasuk kosong, harus ditandai sebagai **Invalid Order** atau alasan invalid yang terlihat pada diagnostic import dan tidak boleh dihitung ke Lead/Paid maupun Regional Report. Jangan menganggap status yang tidak dikenal sebagai unpaid.

### Spending Report V2
Perluas tabel per produk yang sudah ada. Pertahankan kolom V1 dan tambahkan dua kolom baru tepat setelah Spending:

| Akun WL | Spending | Lead | Paid |
|---|---:|---:|---:|
| WL 01 | Rp300.000 | 12 | 8 |
| WL 02 | Rp450.000 | 7 | 5 |
| Total | Rp750.000 | 19 | 13 |

Angka di atas hanya contoh tampilan, bukan data acuan.

Ketentuan:
- Baris akun WL tetap mengikuti urutan WL yang tersimpan pada Settings.
- Tampilkan seluruh WL aktif, termasuk nilai `0` untuk Spending, Lead, dan Paid jika tidak ada data cocok.
- Lead/Paid pada tabel produk dihitung hanya dari OrderOnline rows yang produk dan WL-nya valid serta `payment_status` valid.
- Spending tetap dihitung dari import Meta Ads V1 dan tidak boleh terpengaruh oleh OrderOnline.
- Total Lead/Paid per produk adalah penjumlahan baris WL untuk produk tersebut.
- Total Spending tetap mengikuti aturan V1, termasuk kemungkinan double counting lintas produk sesuai konfigurasi multi-match campaign V1.
- Jangan mencampur atau menggabungkan angka Spending dengan Lead/Paid menjadi satu metrik.

### Copy untuk Spending Report
Pertahankan tombol Copy Spending V1 tanpa perubahan. Tambahkan tombol copy terpisah untuk Lead dan Paid pada setiap tabel produk:
- **Copy Lead** menyalin hanya angka Lead, satu angka per baris, mengikuti urutan WL pada tabel.
- **Copy Paid** menyalin hanya angka Paid, satu angka per baris, mengikuti urutan WL pada tabel.
- Sertakan angka `0`.
- Jangan menyertakan header, nama akun, total, simbol mata uang, pemisah ribuan, atau teks lain.
- Jangan mengubah tombol Copy Spending agar ikut menyalin Lead/Paid.

## 23. Regional Report — laporan global berdasarkan provinsi

Tambahkan halaman **Regional Report** yang berdiri sendiri dan bersifat global.

Ketentuan:
- Regional Report **bukan** laporan per produk dan **bukan** laporan per WL.
- Agregasikan semua OrderOnline order yang valid setelah validasi produk dan WL berhasil.
- Gunakan `province` untuk menentukan provinsi dan `payment_status` untuk menghitung Lead/Paid.
- Order dengan produk tidak cocok atau WL tidak cocok/tidak terdaftar tidak boleh dihitung pada Regional Report, meskipun provinsinya valid.
- Order dengan payment_status invalid/kosong tidak boleh dihitung pada Regional Report.
- Satu order valid menambah Lead satu kali pada satu provinsi. Jika paid, tambahkan Paid satu kali.
- Regional Report tidak mengubah Spending Report V1.

### Daftar provinsi dan urutan tetap
Tampilkan seluruh 34 provinsi berikut, dengan ejaan dan urutan persis seperti daftar ini. Provinsi yang tidak memiliki order tetap ditampilkan dengan Lead 0 dan Paid 0.

1. BALI
2. BANGKA BELITUNG
3. BANTEN
4. BENGKULU
5. DI YOGYAKARTA
6. DKI JAKARTA
7. GORONTALO
8. JAMBI
9. JAWA BARAT
10. JAWA TENGAH
11. JAWA TIMUR
12. KALIMANTAN BARAT
13. KALIMANTAN SELATAN
14. KALIMANTAN TENGAH
15. KALIMANTAN TIMUR
16. KALIMANTAN UTARA
17. KEPULAUAN RIAU
18. LAMPUNG
19. MALUKU
20. MALUKU UTARA
21. NANGGROE ACEH DARUSALAM (NAD)
22. NUSA TENGGARA BARAT (NTB)
23. NUSA TENGGARA TIMUR (NTT)
24. PAPUA
25. PAPUA BARAT
26. RIAU
27. SULAWESI BARAT
28. SULAWESI SELATAN
29. SULAWESI TENGAH
30. SULAWESI TENGGARA
31. SULAWESI UTARA
32. SUMATRA BARAT
33. SUMATRA SELATAN
34. SUMATRA UTARA

### Normalisasi provinsi
- Normalisasi huruf besar/kecil dan whitespace agar variasi kapitalisasi tidak membuat provinsi gagal dikenali.
- Petakan variasi penulisan yang jelas dan telah teridentifikasi dari file contoh ke nama kanonis pada daftar di atas. Contoh: `Sumatera Barat` → `SUMATRA BARAT`; `Sumatera Selatan` → `SUMATRA SELATAN`; `Sumatera Utara` → `SUMATRA UTARA`.
- `Nanggroe Aceh Darussalam (NAD)` dipetakan ke `NANGGROE ACEH DARUSALAM (NAD)`.
- `Nusa Tenggara Barat (NTB)` dipetakan ke `NUSA TENGGARA BARAT (NTB)`.
- Terapkan trim whitespace dan normalisasi case tanpa mengubah makna nama.
- Jangan melakukan fuzzy matching provinsi atau menebak typo yang tidak jelas.
- Jika province kosong atau tidak dikenali setelah normalisasi, tampilkan order sebagai Invalid/Unmatched Province pada diagnostic OrderOnline. Order tersebut tidak dihitung pada Regional Report. Jangan memasukkannya ke provinsi lain.
- Bila ditemukan variasi baru yang tidak dapat dipetakan dengan yakin, tampilkan nilai sumber dan minta pengguna mengonfirmasi pemetaan; jangan membuat mapping otomatis yang spekulatif.

### Tabel Regional Report dan clipboard
Tampilkan tabel dengan kolom:
- Provinsi
- Lead
- Paid

Tampilkan seluruh 34 provinsi sesuai urutan kanonis di atas. Sediakan tombol copy terpisah:
- **Copy Lead**: hanya 34 angka Lead, satu per baris, urutan sesuai daftar provinsi.
- **Copy Paid**: hanya 34 angka Paid, satu per baris, urutan sesuai daftar provinsi.

Copy tidak boleh menyertakan nama provinsi, header, total, tanda baca, atau teks lain. Provinsi dengan nilai nol tetap disertakan. Tujuannya agar angka dapat langsung ditempel ke kolom spreadsheet yang sudah memiliki daftar provinsi.

## 24. Unmatched Orders dan Invalid Orders

Tambahkan bagian diagnostik **Unmatched Orders** untuk order yang tidak dapat dipetakan ke produk dan/atau WL.

Minimal tampilkan:
- Nomor baris sumber atau identifier order jika tersedia.
- Nilai asli kolom `product`.
- Status `payment_status`.
- Nilai `province`.
- Alasan unmatched, misalnya Product Not Matched, WL Not Matched, atau Product/WL Ambiguous.

Tambahkan kategori **Invalid Orders** untuk data yang kolom wajibnya kosong/tidak valid, misalnya:
- `product` kosong.
- `payment_status` bukan `paid`/`unpaid` atau kosong.
- `province` kosong/tidak dikenal.

Satu baris dapat memiliki lebih dari satu alasan diagnostik. Hindari menggandakan hitungan diagnostik total jika satu baris memiliki beberapa alasan; tampilkan jumlah record unik dan rincian alasan secara terpisah.

Aturan agregasi:
- Unmatched/Invalid Orders tidak masuk ke Spending Report Lead/Paid.
- Unmatched/Invalid Orders tidak masuk ke Regional Report.
- Order yang tidak valid tidak boleh diam-diam diabaikan tanpa terlihat oleh pengguna.
- Sediakan ringkasan jumlah total order, valid orders, unmatched orders, invalid orders, dan jumlah Lead/Paid yang berhasil dihitung.

## 25. Persistensi dan skema database V2

Gunakan SQLite database yang sudah ada. Jangan membuat database baru yang membuat data V1 terpisah atau menghilang.

Tambahkan tabel/struktur baru seperlunya, dengan nama dan desain mengikuti pola repository aktual. Secara konseptual, data perlu mencakup:

### `orderonline_imports`
- `id`
- `source_file_name`
- `delimiter`
- `encoding`
- `status`
- `imported_at`
- `row_count`
- `valid_row_count`
- `unmatched_row_count`
- `invalid_row_count`
- `warning_count`

### `orderonline_rows`
- `id`
- `import_id`
- `source_row_number`
- `source_order_id` (opsional, jika kolom `order_id` tersedia; hanya untuk traceability, bukan aturan matching)
- `source_product_text`
- `matched_product_id` (nullable jika tidak cocok)
- `matched_wl_account_id` (nullable jika tidak cocok)
- `payment_status_normalized`
- `province_source`
- `province_canonical` (nullable jika tidak dikenali)
- `row_status`
- `diagnostic_reasons`

Kolom dan tabel final boleh disesuaikan dengan model aktual. Jangan menyimpan `product_code` sebagai kunci identifikasi. Jika kolom mentah disimpan untuk audit/debug, `product_code` tetap tidak boleh dibaca untuk menentukan hasil laporan.

Pastikan foreign key, index, migration, dan kebijakan replace/clear aman. Data OrderOnline harus dapat diproses ulang dari baris yang disimpan saat konfigurasi produk/WL berubah.

### Recalculation
- Jika nama WL atau produk/Matching Keywords berubah, tandai hasil OrderOnline sebagai perlu dihitung ulang atau hitung ulang dari data OrderOnline tersimpan.
- Jika akun WL atau produk dihapus/nonaktif, baris yang sebelumnya cocok tetapi sekarang tidak dapat dipetakan harus menjadi unmatched dan tidak boleh tetap dihitung dalam laporan.
- Jika OrderOnline file di-clear, hanya data dan hasil turunan OrderOnline yang dihapus.
- Jika file diganti, lakukan transaksi aman: jangan hapus import lama sampai file baru lolos parsing dan validasi awal. Setelah import baru berhasil, ganti data lama dan bangun ulang laporan.
- Jangan pernah menghapus file asli pengguna dari lokasi asalnya.

## 26. Penambahan UI V2

Navigasi aplikasi setidaknya memiliki:
- Dashboard / Meta Ads Import (fitur V1).
- OrderOnline Import (fitur V2).
- Spending Report (V1 + kolom Lead/Paid V2).
- Regional Report (V2).
- Settings (konfigurasi WL/produk/Matching Keywords V1 yang dipakai bersama).

Pada Spending Report, tampilkan status ketersediaan data OrderOnline secara terpisah dari status import Meta Ads. Jika file OrderOnline belum pernah diimpor atau sedang gagal, Spending Report V1 tetap dapat ditampilkan sesuai aturan kelengkapan V1, tetapi kolom Lead/Paid harus memiliki status yang jelas (misalnya belum tersedia), bukan menampilkan angka seolah-olah data OrderOnline sudah diproses. Jangan menyamakan data belum diimpor dengan nilai 0.

Regional Report harus menampilkan status belum tersedia jika belum ada import OrderOnline yang berhasil. Setelah file berhasil diimpor, tampilkan seluruh provinsi, termasuk nol.

Jangan menampilkan angka laporan yang stale setelah import, konfigurasi, replace, atau clear berubah.

## 27. Testing V2 dan acceptance criteria

Tambahkan unit/integration tests tanpa mengurangi test V1.

### OrderOnline parsing
- CSV valid dengan kolom `product`, `payment_status`, dan `province`.
- Header wajib hilang atau ambigu.
- UTF-8 BOM dan quoted fields.
- Delimiter yang didukung.
- `product_code` diubah/dihapus tetapi hasil identifikasi produk/WL tetap sama.
- Kolom `quantity` bernilai lebih dari satu tetapi satu row tetap dihitung satu Lead.

### Product/WL matching
- `K.4 Perbaikan Baterai Portable - 24120` cocok dengan produk yang dikonfigurasi dan WL `24120`.
- `K.4 Perbaikan Baterai Portable - 24121` cocok dengan WL `24121`.
- `AZ Perbaikan Baterai Portable 11550 (SF)` cocok dengan WL `11550`.
- WL `24120` tidak boleh match token `241201`.
- Produk cocok tetapi WL tidak ada/tidak terdaftar → Unmatched Orders, tidak masuk Spending Report Lead/Paid dan Regional Report.
- WL cocok tetapi produk tidak cocok → Unmatched Orders, tidak masuk kedua laporan.
- Produk dan WL keduanya tidak cocok → Unmatched Orders dengan kedua alasan.
- Teks produk yang tidak memiliki identifier WL terdaftar, misalnya `AZ Perbaikan Baterai Portable (SF)`, tidak boleh ditebak WL-nya.
- Matching produk mengikuti konfigurasi Products/Matching Keywords V1 dan tidak menggunakan fuzzy matching.
- Multi-match produk yang ambigu pada satu order tidak menggandakan Lead/Paid; tandai sebagai ambiguous/unmatched.

### Lead/Paid
- `paid` menghasilkan Lead 1, Paid 1.
- `unpaid` menghasilkan Lead 1, Paid 0.
- Status lain/kosong invalid dan tidak dihitung.
- Setiap row dihitung satu Lead; quantity tidak menjadi multiplier.
- Agregasi per produk dan per WL benar.
- Semua WL aktif tetap tampil dengan nol jika tidak ada order valid.

### Regional Report
- Agregasi global, tidak dipecah per produk atau WL.
- Hanya order yang lolos validasi produk, WL, payment_status, dan province dihitung.
- Semua 34 provinsi tampil dalam urutan persis yang ditetapkan.
- Provinsi tanpa order tampil Lead 0 dan Paid 0.
- Normalisasi `Sumatera Utara` menjadi `SUMATRA UTARA`, dan variasi eksplisit lainnya berjalan benar.
- Provinsi kosong/tidak dikenal tidak dimasukkan ke provinsi lain dan tidak dihitung.
- Copy Lead/Paid menghasilkan tepat 34 baris angka saja, termasuk nol.

### Clear/Replace dan migrasi
- Clear OrderOnline tidak menghapus import Meta Ads atau konfigurasi V1.
- Replace OrderOnline tidak merusak import lama jika file baru gagal validasi.
- Upgrade database V1 ke V2 mempertahankan seluruh akun WL, produk, keywords, import Meta Ads, dan laporan yang dapat dibangun ulang.
- Mengubah konfigurasi WL/produk menyebabkan OrderOnline direkalkulasi dan unmatched diperbarui.
- Spending Report V1 dan tombol Copy Spending tetap berperilaku sama.

### Acceptance criteria V2
1. Aplikasi yang sudah ada ditingkatkan, bukan dibuat ulang.
2. Seluruh data dan fitur V1 tetap utuh setelah upgrade.
3. Pengguna dapat mengimpor satu CSV OrderOnline global.
4. Produk dan WL diidentifikasi hanya dari kolom `product` dengan konfigurasi V1.
5. `product_code` sama sekali tidak memengaruhi hasil.
6. Order hanya valid jika produk dan WL berhasil dicocokkan.
7. Order yang produk atau WL-nya tidak cocok masuk Unmatched Orders dan tidak dihitung pada Spending Report maupun Regional Report.
8. `paid` = 1 Lead + 1 Paid; `unpaid` = 1 Lead + 0 Paid.
9. Kolom Lead dan Paid tampil setelah Spending pada setiap tabel produk di Spending Report.
10. Copy Lead dan Copy Paid per produk menyalin angka saja dalam urutan WL yang tampil.
11. Regional Report merupakan laporan global dengan 34 provinsi sesuai urutan kanonis.
12. Copy Lead dan Copy Paid Regional Report masing-masing menyalin 34 angka saja sesuai urutan provinsi.
13. Clear/Replace OrderOnline tidak memengaruhi data Meta Ads atau konfigurasi V1.
14. Semua data V2 tersimpan lokal di SQLite dan dapat dibangun ulang.
15. Aplikasi tetap dapat dijalankan dan dibuild di Linux dan Windows.

## 28. Rencana implementasi V2 (bertahap)

Jangan mengulang tahap inisialisasi V1. Kerjakan perubahan pada project yang sudah ada.

### Tahap 0 — Audit dan baseline aplikasi existing
- Periksa repository, struktur, database, migrations, UI, commands, services, dan test.
- Jalankan build/test yang tersedia dan catat baseline.
- Pastikan data V1 yang ada aman sebelum migration.

### Tahap 1 — Database migration dan model OrderOnline
- Rancang migration additive.
- Tambahkan model/repository untuk OrderOnline import dan rows.
- Uji migration pada salinan database V1 dan pastikan semua data lama tetap ada.

### Tahap 2 — OrderOnline CSV import
- Tambahkan upload, preview, parsing, header validation, replace, dan clear.
- Jangan mengubah import Meta Ads V1.

### Tahap 3 — Matching OrderOnline
- Gunakan Products/Matching Keywords dan WL Settings yang sudah ada.
- Implementasikan urutan matching produk lalu WL.
- Implementasikan Unmatched Orders dan Invalid Orders.
- Tambahkan unit test berdasarkan contoh nama produk/WL.

### Tahap 4 — Lead/Paid report
- Tambahkan agregasi Lead/Paid per produk per WL.
- Tambahkan kolom setelah Spending.
- Tambahkan Copy Lead dan Copy Paid.
- Pastikan Copy Spending V1 tidak berubah.

### Tahap 5 — Regional Report
- Implementasikan daftar kanonis 34 provinsi dan normalisasi yang disetujui.
- Agregasi Lead/Paid global.
- Tambahkan copy kolom angka-only.

### Tahap 6 — Integrasi UI, persistensi, dan edge cases
- Integrasikan status import dan report readiness.
- Uji clear/replace, perubahan konfigurasi, stale report, unmatched, dan invalid rows.

### Tahap 7 — Regression dan cross-platform
- Jalankan seluruh test V1 dan V2.
- Pastikan Spending Report, Meta Ads import, settings, clipboard, dan Clear File V1 tetap bekerja.
- Build dan uji Linux serta Windows.
- Dokumentasikan perubahan, migration, dan langkah upgrade.

Di setiap tahap, jelaskan file yang diubah, jalankan formatter dan test yang relevan, dan jangan lanjut jika tahap saat ini belum lolos.

## 29. File contoh OrderOnline

Gunakan file contoh pengguna:
`orderonline_orders_11-12-2026_ZbcRosAnyE5OLGToGX.csv`

Fakta yang telah diperiksa dari file contoh:
- 77 baris data.
- 57 kolom.
- Kolom yang relevan: `product`, `payment_status`, `province`.
- Kolom `product_code` ada pada file, tetapi wajib diabaikan sepenuhnya.
- `payment_status` pada contoh berisi 70 baris `paid` dan 7 baris `unpaid`.
- `product` memiliki 12 nilai unik pada contoh.
- `province` memiliki 23 nilai unik pada contoh dan tidak ada nilai province kosong pada file tersebut.
- Variasi provinsi yang terlihat antara lain `Sumatera Barat`, `Sumatera Selatan`, `Sumatera Utara`, `Nanggroe Aceh Darussalam (NAD)`, dan `Nusa Tenggara Barat (NTB)`.
- Contoh nilai `product` mencakup `K.4 Perbaikan Baterai Portable - 24120`, `K.4 Perbaikan Baterai Portable - 24121`, `AZ Perbaikan Baterai Portable 11550 (SF)`, `AZ Perbaikan Baterai Portable (SF)`, `K.18 Chest Bag - 24422`, dan `K.18 Chest Bag - 24120`.

Gunakan file tersebut sebagai fixture uji parser, normalisasi, dan matching. Hasil hitungan akhir tetap harus bergantung pada Products dan WL Settings yang dikonfigurasi pengguna pada aplikasi, bukan hard-coded berdasarkan daftar produk/WL dari fixture.

## 30. Instruksi akhir untuk AI Coding Agent V2

1. Baca seluruh `PROJECT_SPEC_V2.md` dan pahami bahwa ini adalah upgrade aplikasi existing.
2. Audit repository dan database sebelum mengubah apa pun.
3. Laporkan kondisi awal, arsitektur aktual, potensi risiko migrasi, dan rencana perubahan singkat.
4. Mulai dari Tahap 0, bukan inisialisasi project baru.
5. Buat backup database sebelum migration jika mekanisme backup dapat dilakukan dengan aman; jangan pernah menghapus database lama.
6. Terapkan migration additive dan uji dengan database salinan.
7. Implementasikan tahap demi tahap dan jalankan regression tests V1 serta tests V2.
8. Jangan mengubah aturan bisnis yang sudah disepakati.
9. Jangan menggunakan `product_code`.
10. Jika menemukan keputusan bisnis baru yang belum ditentukan dan dapat mengubah hasil perhitungan, berhenti dan tanyakan kepada pengguna sebelum menerapkan asumsi.
11. Jangan menampilkan laporan yang tampak valid jika import belum lengkap, gagal, atau masih stale.
12. Pastikan hasil akhir tetap aplikasi desktop Tauri yang berjalan di Linux dan Windows.
