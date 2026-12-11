# PROJECT_SPEC.md
# Meta Ads Spending Reporter — Desktop Application

## 1. Instruksi utama untuk AI Coding Agent

Bangun aplikasi desktop bernama **Meta Ads Spending Reporter** menggunakan **Rust + Tauri 2**. Aplikasi ditujukan terutama untuk Linux, tetapi harus dapat dibangun dan berjalan dengan baik di Windows.

Aplikasi membantu pengguna merekap pengeluaran (spending) Meta Ads dari beberapa akun WL (white-label/ad account yang dikelola pengguna) berdasarkan produk yang diiklankan. Pengguna mengimpor satu file CSV untuk setiap akun WL. Aplikasi membaca nama campaign dan nilai spending, mencocokkan campaign dengan daftar produk yang dikonfigurasi, menjumlahkan spending, lalu menampilkan laporan yang mudah disalin ke spreadsheet.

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

### Di luar ruang lingkup versi awal
- Login pengguna, sinkronisasi cloud, backend server, atau integrasi langsung ke Meta Marketing API.
- Mengubah atau mengelola campaign Meta Ads.
- Mengedit nilai spending secara manual.
- Mengirim laporan otomatis ke spreadsheet.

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

## 18. Instruksi akhir untuk AI Coding Agent

Mulai dengan membaca dan memahami seluruh `PROJECT_SPEC.md`. Setelah itu:
1. Periksa kondisi folder/repository proyek sebelum membuat perubahan.
2. Berikan ringkasan arsitektur dan rencana implementasi singkat.
3. Mulai dari Tahap 1.
4. Implementasikan secara bertahap dan jangan melompat ke tahap berikutnya sebelum tahap saat ini berjalan dan lolos test.
5. Jika menemukan keputusan yang belum didefinisikan dan dapat mengubah hasil spending, berhenti dan tanyakan kepada pengguna.
6. Jangan mengurangi fitur atau mengubah aturan bisnis yang telah disepakati.
7. Pastikan hasil akhir benar-benar merupakan aplikasi desktop Tauri yang dapat dibangun untuk Linux dan Windows, bukan sekadar web app yang dibuka di browser.
