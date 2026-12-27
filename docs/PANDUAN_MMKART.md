# Buku Panduan Lengkap MMKart

Panduan resmi penggunaan, kustomisasi, pembuatan lintasan jalan nyata, dan pengelolaan iklan/sponsor pada game balap kart lintas platform **MMKart** (Rust + Bevy `0.16`).

---

## Daftar Isi

1. [Bab 1: Pengenalan MMKart & Cara Menjalankan](#bab-1-pengenalan-mmkart--cara-menjalankan)
2. [Bab 2: Navigasi Menu, Pengaturan Dasar & Audio](#bab-2-navigasi-menu-pengaturan-dasar--audio)
3. [Bab 3: Kontrol, Gamepad & Mode Mobile / Layar Sentuh](#bab-3-kontrol-gamepad--mode-mobile--layar-sentuh)
4. [Bab 4: Kustomisasi Pemain & Karakter](#bab-4-kustomisasi-pemain--karakter)
5. [Bab 5: Kustomisasi Lintasan (Track), Cuaca & Rintangan](#bab-5-kustomisasi-lintasan-track-cuaca--rintangan)
6. [Bab 6: Kustomisasi Gedung (Fasad Rumah/Toko & Dinding Samping)](#bab-6-kustomisasi-gedung-fasad-rumahtoko--dinding-samping)
7. [Bab 7: Kustomisasi Iklan & Banner Sponsor (Monetisasi & Event)](#bab-7-kustomisasi-iklan--banner-sponsor-monetisasi--event)
8. [Bab 8: Panduan Bermain Multiplayer LAN](#bab-8-panduan-bermain-multiplayer-lan)
9. [Bab 9: Struktur File, Konfigurasi & Pemecahan Masalah](#bab-9-struktur-file-konfigurasi--pemecahan-masalah)
10. [Bab 10: Lisensi & Penggunaan Komersial](#bab-10-lisensi--penggunaan-komersial)

---

## Bab 1: Pengenalan MMKart & Cara Menjalankan

**MMKart** adalah game balap kart arkade 3D lintas platform yang terinspirasi dari *SuperTuxKart* dan dibangun ulang dari nol menggunakan bahasa **Rust** dan engine **Bevy**. Satu basis kode dapat dijalankan di **Windows**, **Linux (Ubuntu)**, **macOS**, dan **Android**.

### Spesifikasi Hardware yang Disarankan

| Komponen | Minimum | Disarankan |
| :--- | :--- | :--- |
| **GPU / Grafis** | Mendukung **DirectX 12** (Windows), **Vulkan** (Linux/Android), atau **Metal** (macOS), mis. Intel UHD 620 / setara | GPU diskrit atau iGPU modern |
| **CPU** | Quad-core 64-bit (Intel Core i5 Gen-8 / setara) | 4+ core modern |
| **RAM** | 4 GB | 8 GB atau lebih |
| **Penyimpanan** | ±500 MB (build rilis + aset) | 2 GB (jika menampung banyak foto 360° & model karakter) |

### Menjalankan di Desktop

#### Windows
Pastikan Rust dan MSVC build tools (`link.exe` dari Visual Studio C++ Build Tools) terpasang, lalu jalankan dari folder proyek:
```powershell
cargo run --release
```
> Secara bawaan di Windows, MMKart memakai backend grafis **DirectX 12 (`DX12`)** untuk mencegah layar hitam atau *hang* pada laptop dual-GPU.
> - Untuk memaksa penggunaan GPU hemat daya / terintegrasi (misalnya Intel UHD):
>   ```powershell
>   $env:WGPU_POWER_PREF="low"; cargo run --release
>   ```
> - Untuk mengganti backend secara manual ke Vulkan:
>   ```powershell
>   $env:WGPU_BACKEND="vulkan"; cargo run --release
>   ```

#### Linux / Ubuntu
Pasang pustaka sistem yang dibutuhkan Bevy terlebih dahulu:
```bash
sudo apt-get install -y g++ pkg-config libx11-dev libasound2-dev libudev-dev libxkbcommon-x11-dev libwayland-dev
cargo run --release
```

#### macOS
```bash
cargo run --release
```

### Membangun & Mengunduh APK Android

MMKart sudah dilengkapi proyek Gradle Android (`GameActivity`) di folder [`android/`](../android/README.md) serta alur kerja otomatis **GitHub Actions**:

1. **Melalui GitHub Actions (Otomatis / Tanpa Setup SDK di Laptop):**
   - Buka repositori GitHub → tab **Actions** → pilih workflow **`Build Android APK`** (didefinisikan di [`.github/workflows/android-apk.yml`](../.github/workflows/android-apk.yml)).
   - Workflow otomatis berjalan setiap `push` ke branch `main`, atau dapat dijalankan manual lewat tombol **Run workflow**.
   - Setelah selesai, buka ringkasan run → bagian **Artifacts** → unduh **`MMKart-Android-APK`** (berisi `app-debug.apk` untuk perangkat Android `arm64-v8a` / API 26+).
2. **Build Lokal di Windows:**
   - Jalankan skrip [`android/build_android.ps1`](../android/build_android.ps1) setelah menyiapkan Android SDK, NDK, dan `cargo-ndk`.

### Publikasi ke Publik: Versi Portable & Versi Installer (GitHub Releases)

Anda bebas membagikan MMKart baik dalam format **Portable** (tinggal ekstrak dan jalankan tanpa instalasi) maupun **Installer** (membuat pintasan Start Menu/Desktop & entri *Uninstall*). GitHub Actions sudah menyiapkan keduanya otomatis melalui workflow [**`Build Release Packages (Portable & Installer)`**](../.github/workflows/release-builds.yml):

| Platform | Paket Portable | Paket Installer |
| :--- | :--- | :--- |
| **Windows (x64)** | `MMKart-windows-x86_64-portable.zip` (ekstrak lalu klik `mmkart.exe`) | `MMKart-windows-x86_64-setup.exe` (Inno Setup per-user via [`mmkart.iss`](../packaging/windows/mmkart.iss)) |
| **Linux (Ubuntu x64)** | `MMKart-linux-x86_64-portable.tar.gz` | `MMKart-linux-x86_64.deb` (`sudo apt install ./MMKart-linux-x86_64.deb`, profil/aset otomatis di `~/.local/share/mmkart`) |
| **macOS (Apple Silicon)** | `MMKart-macos-arm64-portable.tar.gz` (`Play-MMKart.command`) | — |
| **Android (`arm64-v8a`)** | — | `MMKart-android-arm64.apk` |

**Cara Memicu Build & Rilis Publik di GitHub:**
- **Rilis Otomatis ke Halaman *Releases*:** Buat tag versi `v*` lalu *push* ke GitHub:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```
  Seluruh paket Portable, Installer, dan APK otomatis dibangun dan diterbitkan di halaman **Releases** GitHub.
- **Uji Coba Manual Tanpa Membuat Tag:** Buka tab **Actions** → **`Build Release Packages (Portable & Installer)`** → **Run workflow** → unduh dari bagian **Artifacts**.

---

## Bab 2: Navigasi Menu, Pengaturan Dasar & Audio

Saat aplikasi dibuka, tampil logo **`MM Kart`** berwarna-warni di tengah atas bersama pratinjau 3D kart pembalap Anda yang berputar di podium.

### Daftar Tombol di Menu Utama

| Tombol | Fungsi |
| :--- | :--- |
| **Balapan Cepat** (*Quick Race*) | Langsung memulai balapan dengan pembalap, lintasan, jumlah putaran, dan kesulitan yang terakhir dipilih. |
| **Pilih Pembalap & Lintasan** (*Select Racer & Track*) | Mengubah nama pembalap, memilih karakter, melihat pratinjau minimap lintasan, mengimpor peta OSM/GPX, serta mengatur jumlah putaran dan tingkat kesulitan AI. |
| **Kustomisasi Manusia & Foto Wajah** (*Customize Human & Face*) | Membuka editor karakter **Kartun Manusia Kustom** lengkap dengan unggah foto wajah. |
| **Multiplayer LAN** (*LAN Multiplayer*) | Membuat (*Host*) atau bergabung (*Join*) ke room balapan jaringan lokal. |
| **Kontrol & Gamepad** (*Controls & Gamepad*) | Mengatur preset gamepad, deadzone, sensitivitas stik, dan *rebind* seluruh tombol. |
| **Banner Sponsor (Host)** (*Sponsor Banners (Host)*) | Mengunggah, pratinjau, menghapus, dan mengatur durasi rotasi iklan sponsor lintasan secara grafis. |
| **Kamera** | Memilih tampilan default **Kamera Luar** (*Chase View*) atau **Kamera Kokpit** (*Cockpit View* / sudut pandang orang pertama di dalam kart). |
| **Sentuh** & **Setir Kiri / Setir Kanan** | Mengaktifkan/mematikan tombol layar sentuh di layar serta memilih posisi setir mobile di sisi kiri atau kanan layar. |
| **Bahasa** (*Language*) | Mengganti bahasa antarmuka secara langsung antara **Indonesia** dan **English**. |
| **Suara** (*Sound*) | Menghidupkan atau mematikan musik latar prosedural dan efek suara mesin/item. |
| **Keluar** (*Quit*) | Menutup aplikasi. |

### Pengaturan Nama Pemain, Putaran & Level Kesulitan

Masuk ke **Pilih Pembalap & Lintasan**:
- **Nama Pemain**: Klik tombol edit di samping nama untuk mengetikkan nama pembalap Anda (disimpan otomatis).
- **Putaran (Laps)**: Pilih `2`, `3`, atau `5` putaran.
- **Tingkat Kesulitan AI**:
  - **Pemula** (*Beginner*): AI melaju santai dan jarang melakukan manuver agresif.
  - **Menengah** (*Intermediate*): Kecepatan dan perlawanan seimbang.
  - **Expert**: AI sangat cepat dan kompetitif.

Semua pengaturan di atas otomatis tersimpan ke file `mmkart_profile.json` di folder utama game sehingga tidak hilang saat aplikasi ditutup.

### Kamera & Audio

- **Kamera Kokpit (Orang Pertama)**: Tekan **`V`** atau **`C`** (atau **`Y` / `Triangle`** di gamepad, atau tombol **`Kamera`** di layar sentuh) kapan saja saat balapan untuk berpindah antara **Kamera Luar** dan **Kamera Kokpit**. Di mode kokpit, kepala pengemudi lokal otomatis disembunyikan agar pandangan depan jernih melihat setir yang berputar, tangan pengemudi, lampu indikator dasbor, dan hidung kart.
- **Kaca Spion / Lihat Belakang**: Tahan **`B`** atau **`Tab`** (atau **`L3`** di gamepad) untuk menengok ke belakang.
- **Audio & Musik**: MMKart menghasilkan musik balap synth prosedural, suara mesin yang nadanya naik-turun mengikuti kecepatan serta turbo kart, efek suara benturan, pengumpulan item, serta hitungan mundur secara otomatis tanpa file audio eksternal tambahan.

---

## Bab 3: Kontrol, Gamepad & Mode Mobile / Layar Sentuh

### Tabel Kontrol Lengkap

| Aksi | Keyboard (Default) | Gamepad (`Standar RT/LT`) | Gamepad (`Klasik A/B`) | Mode Sentuh / Mobile |
| :--- | :--- | :--- | :--- | :--- |
| **Gas / Maju** | `W` atau `Panah Atas` | `RT` / `R2` | `A` / `Cross` | Tombol **`GAS`** |
| **Rem / Mundur** | `S` atau `Panah Bawah` | `LT` / `L2` | `B` / `Circle` | Tombol **`REM`** |
| **Belok Kiri / Kanan** | `A` / `D` atau `Panah Kiri` / `Kanan` | `Left Stick` / `D-Pad` | `Left Stick` / `D-Pad` | **Setir Bundar** (geser kiri/kanan) |
| **Drift / Mini-Turbo** | `Shift` atau `Space` | `RB` / `R1` | `RB` / `R1` | Tombol **`DRIFT`** |
| **Pakai Item** | `E` atau `F` | `X` / `Square` | `X` / `Square` | Tombol **`ITEM`** |
| **Ganti Kamera Kokpit / Luar** | `V` atau `C` | `Y` / `Triangle` | `Y` / `Triangle` | Tombol **`Kamera`** |
| **Lihat Belakang** | `B` atau `Tab` | `L3` | `L3` | — |
| **Kembali ke Menu** | `Esc` | — | — | Tombol **`Menu`** |

### Mengatur & Rebind Kontrol / Gamepad

1. Buka **Kontrol & Gamepad** dari Menu Utama atau dari layar **Pilih Pembalap & Lintasan**.
2. Pilih **Preset Gamepad**:
   - **`Standar (RT/LT)`**: gas dan rem menggunakan pelatuk analog `RT`/`LT`.
   - **`Klasik (A/B)`**: gas dengan tombol `A`, rem dengan `B` (cocok untuk gamepad tanpa trigger analog).
   - **`Kustom`**: aktif otomatis saat Anda mengubah pemetaan tombol.
3. Atur **Deadzone Stik**, **Sensitivitas Setir**, atau **Balik Sumbu (Invert)** sesuai kenyamanan.
4. Klik tombol di samping aksi mana pun untuk melakukan *rebind* dengan menekan tombol keyboard atau tombol gamepad baru.
5. Klik **`Kembali`** di layar atau tekan **`Esc`** untuk menyimpan ke `mmkart_profile.json` dan kembali.

### Mode Layar Sentuh & Mobile (Setir Interaktif + Lampu Rem)

Saat opsi **`Sentuh`** aktif (otomatis aktif di **Android**, atau bisa dinyalakan manual untuk laptop layar sentuh Windows):
- **Setir Bundar Interaktif**: Di layar balapan muncul gambar setir balap bundar yang ikut berputar mengikuti arah belokan jari Anda (*multi-touch* didukung sehingga setir dan pedal gas/rem bisa ditekan bersamaan).
- **Posisi Kiri atau Kanan**: Anda dapat menukar letak setir dan pedal dari Menu Utama melalui tombol **`Setir Kiri`** / **`Setir Kanan`**:
  - **Setir Kiri** (default): Setir di pojok kiri bawah; pedal **`GAS`** & **`REM`** + **`DRIFT`** + **`ITEM`** di pojok kanan bawah.
  - **Setir Kanan**: Pedal **`GAS`** & **`REM`** di kiri bawah; setir bundar di kanan bawah.
- **Lampu Rem & Lampu Mundur**: Seluruh kart (baik pemain maupun AI) dilengkapi lampu belakang yang menyala **merah terang** saat mengerem dan **putih terang** saat berjalan mundur.

---

## Bab 4: Kustomisasi Pemain & Karakter

MMKart mendukung tiga jenis karakter pembalap: karakter bawaan, manusia kartun kustom berfoto wajah, dan impor model 3D dari SuperTuxKart.

### 1. Karakter Bawaan (Apache-2.0)

Empat karakter 3D prosedural siap pakai tanpa perlu mengunduh aset tambahan:
- **Tux** — Pembalap penguin klasik dengan atribut seimbang.
- **Wilber** — Insinyur rubah lincah dengan belokan tajam.
- **Gnu** — Pembalap bertenaga dengan kecepatan puncak tinggi.
- **Konqi** — Naga hijau ramah dengan dorongan *drift* kuat.

### 2. Editor Kartun Manusia Kustom (`Custom Human`) & Foto Wajah

Untuk membuat karakter manusia kartun Anda sendiri:
1. Dari Menu Utama klik **`Kustomisasi Manusia & Foto Wajah`** (atau dari layar **Pilih Pembalap & Lintasan** pilih `Custom Human` lalu klik **`Unggah Foto Wajah`** / **`Kustomisasi`**).
2. Atur tampilan 3D secara langsung pada pratinjau:
   - **Gaya Rambut & Warna Rambut**
   - **Warna Kulit**
   - **Warna Baju Balap**
   - **Aksesoris** (kacamata balap, helm/topi, dll.)
   - **Warna Kart**
3. **Memasang Foto Wajah Asli:**
   - Klik tombol **Unggah Foto Wajah** untuk memilih file **`.png`**, **`.jpg`**, atau **`.webp`**, atau langsung **seret & lepas (*drag-and-drop*)** file gambar ke jendela game.
   - Atur **Zoom**, **Offset Vertikal** (geser naik/turun agar mata & mulut pas), dan aktifkan/matikan **Filter Kartun** agar foto menyatu halus dengan model kepala 3D melalui pemetaan oval bertpinggir lembut (*alpha feathering*).
   - Foto tersimpan lokal agar siap digunakan ulang di sesi berikutnya.
   - Saat bermain **Multiplayer LAN**, foto wajah Anda otomatis dikirim bertahap (*chunked UDP*) ke seluruh pemain lain di room sehingga teman Anda dapat melihat wajah Anda di dalam balapan!

*(Tips: File foto wajah contoh juga didokumentasikan di [`assets/faces/README.md`](../assets/faces/README.md).)*

### 3. Mengimpor Karakter Open-Source SuperTuxKart (`.glb`)

Jika ingin memakai model 3D resmi dari proyek open-source **SuperTuxKart** (`stk-assets` / `stk-media`):

1. Cek daftar karakter yang direkomendasikan:
   ```bash
   python tools/import_stk_assets.py --list-recommended
   ```
2. Impor dari repositori `stk-assets` (berisi `.spm` & tekstur):
   ```bash
   python tools/import_stk_assets.py --stk-karts /path/ke/stk-assets/karts
   ```
   Atau dari sumber Blender `stk-media` (memerlukan Blender terpasang):
   ```bash
   python tools/import_stk_assets.py --blender-karts /path/ke/stk-media/karts
   ```
3. Skrip ini mengekspor file ke:
   ```text
   assets/characters/<nama_karakter>/model.glb
   ```
   dan otomatis memperbarui catatan atribusi CC-BY-SA di [`THIRD_PARTY_LICENSES.md`](../THIRD_PARTY_LICENSES.md).

---

## Bab 5: Kustomisasi Lintasan (Track), Cuaca & Rintangan

### Lintasan Bawaan, Loading Bertahap & Hitungan Mundur

- Terdapat 2 lintasan bawaan: **`Meadow Circuit`** dan **`Canyon Loop`**, serta lintasan kustom apa pun yang tersimpan di `assets/tracks/`.
- Di layar **Pilih Pembalap & Lintasan**, setiap lintasan menampilkan **pratinjau minimap 2D** beserta statistik panjang rute.
- Saat memulai balapan, MMKart menampilkan layar **Loading** bertahap agar seluruh geometri jalan, tekstur bangunan, dan efek cuaca siap sebelum balapan dimulai.
- Setelah siap, muncul hitungan mundur **`3` → `2` → `1` → `MULAI!`** (*`START!`*), lalu balapan dimulai tepat ketika **`MULAI!`** muncul.

### Cuaca Acak, Item & Rintangan Jalan

Setiap balapan menghasilkan cuaca acak yang memengaruhi visual, pencahayaan, dan kendali kart:

| Cuaca | Suasana Visual | Efek Tambahan di Lintasan |
| :--- | :--- | :--- |
| **Cerah** (*Clear*) | Langit biru cerah + awan putih tipis melayang | Visibilitas penuh, cengkeraman ban normal |
| **Hujan** (*Rain*) | Langit gelap + awan badai tebal + rintik hujan | **18 lampu jalan** menyala menerangi tepi jalan + **9 genangan air** di aspal yang membuat kart tergelincir sesaat jika terlindas |
| **Salju** (*Snow*) | Langit mendung dingin + butiran salju turun | Nuansa musim dingin berdebu salju |

Elemen lain di sepanjang lintasan:
- **Tepi Jalan Alami**: Rumput liar, semak belukar, dan pohon kecil menggantikan patok kayu di pinggir lintasan.
- **Penambah Kecepatan (`>>>`)**: Panah **`>>>`** berwarna cerah yang beranimasi di aspal; melintasinya memberi dorongan kecepatan instan.
- **Kotak Hadiah**: Kotak warna **merah, biru, dan kuning** yang diikat **pita pink**. Tabrak kotak untuk mendapatkan salah satu item: **`TURBO`**, **`PERISAI`** (*Shield*), **`KUE`** (*Cake* proyektil), atau **`PISANG`** (menjatuhkan perangkap **kulit pisang berwarna kuning** yang membuat pembalap lain tergelincir).
- **Ayam Menyeberang Jalan**: Di beberapa titik lintasan, ayam menyeberang secara berkala. Bulu ayam dibuat acak per ekor: sebagian berwarna polos **hitam** atau **putih**, dan lainnya **kombinasi 2 atau 3 warna** dari merah, kuning, hitam, dan putih. Hindari agar kart tidak melambat!

---

### Cara 1: Membuat Lintasan dari Peta OpenStreetMap (`GPX` / `GeoJSON`)

Anda dapat mengubah peta rute jalan nyata menjadi lintasan balap 3D:

1. **Siapkan Rute Jalan Nyata:**
   - Buka [brouter.de](https://brouter.de/) atau [geojson.io](https://geojson.io/), buat rute memutar (*loop* tertutup agar titik awal dan akhir berdekatan), lalu ekspor sebagai **`.gpx`** atau **`.geojson`**.
   - Contoh siap pakai tersedia di [`assets/tracks/sample_city_loop.gpx`](../assets/tracks/sample_city_loop.gpx).
2. **Impor Langsung dari Dalam Game (Cara Termudah):**
   - Masuk ke **Pilih Pembalap & Lintasan** → klik tombol **`+ Impor OSM / GPX`** → pilih file `.gpx` atau `.geojson` Anda (atau seret & lepas file tersebut).
   - Game otomatis mengonversi koordinat GPS menjadi lintasan 3D bertema kota beserta gedung kiri-kanan, menyimpannya ke `assets/tracks/`, dan langsung menampilkan minimapnya.
3. **Impor via Terminal (Opsional):**
   ```bash
   python tools/import_osm_track.py rute_anda.gpx --name "Sirkuit Kota"
   ```
   File JSON hasil konversi akan disimpan ke `assets/tracks/`.

---

### Cara 2: Membuat Lintasan Jalan Nyata dari Foto Kamera 360°

Jika Anda memotret sepanjang jalan nyata memakai kamera 360° (*Insta360, Ricoh Theta, GoPro MAX, atau ekspor Street View equirectangular*), Anda tidak perlu membuat model 3D satu per satu di Blender. Gunakan skrip [`tools/extract_360_facades.py`](../tools/extract_360_facades.py).

#### Persiapan Paket Python
```bash
pip install pillow numpy
```
*(Paket `numpy` bersifat opsional namun sangat mempercepat pemotongan foto 360° resolusi tinggi 4K/6K.)*

#### Mode A — Menempelkan Foto 360° ke Track OSM/GPX yang Sudah Ada
Cocok jika rute jalan berasal dari `.gpx`/`.geojson` dan foto 360° belum memiliki data GPS EXIF lengkap:
1. Kumpulkan foto-foto 360° secara berurutan di sepanjang jalan ke dalam satu folder, misalnya `foto_jalan/`.
2. Jalankan:
   ```bash
   python tools/extract_360_facades.py foto_jalan/ --track assets/tracks/nama_track.json
   ```
3. Skrip memotong tiap foto 360° menjadi tampilan tegak lurus **sisi kiri (`*_left.jpg`)** dan **sisi kanan (`*_right.jpg`)** ke folder `assets/buildings/<nama_track>/`, lalu memasangkannya secara berurutan ke properti `facade_image` tiap gedung di JSON track.

#### Mode B — Membuat Track Baru Langsung dari Folder Foto 360° Ber-GPS
Cocok jika setiap foto 360° Anda sudah menyimpan koordinat **GPS EXIF** (standar kamera 360° dengan GPS aktif):
1. Pastikan kamera mencatat tag GPS pada EXIF setiap foto, dan potret rute yang membentuk jalur memutar (*loop*) dengan jarak tiap berhenti/jepret sekitar 10–20 meter.
2. Jalankan:
   ```bash
   python tools/extract_360_facades.py foto_jalan/ --create-track "Jalan Ahmad Yani"
   ```
3. Yang dilakukan skrip secara otomatis:
   - Membaca urutan waktu (`DateTimeOriginal`) dan koordinat GPS (`lat`, `lon`, `altitude`) dari seluruh foto.
   - Menghitung arah hadap jalan (*heading/yaw*) dari titik foto sekarang ke titik foto berikutnya sehingga sisi kiri (`yaw - 90°`) dan sisi kanan (`yaw + 90°`) akurat.
   - Memotong tampilan rumah/toko kiri dan kanan ke `assets/buildings/jalan_ahmad_yani/`.
   - Membuat file track baru `assets/tracks/jalan_ahmad_yani.json` lengkap dengan titik jalan (`points`), `facade_dir`, dan posisi gedung kiri-kanan (`buildings`) sesuai koordinat aslinya.
4. Jalankan ulang game **MMKart**, dan lintasan **"Jalan Ahmad Yani"** langsung muncul di daftar track!

#### Opsi Parameter Tambahan `extract_360_facades.py`

| Opsi | Nilai Default | Fungsi |
| :--- | :--- | :--- |
| `--track <file.json>` | `None` | Menempelkan hasil potongan ke JSON track yang sudah ada (Mode A). |
| `--create-track "<Nama>"` | `None` | Membuat file track JSON baru dari GPS EXIF foto 360° (Mode B). |
| `--out <folder>` | `assets/buildings[/<slug>]` | Menentukan folder output gambar fasad secara manual. |
| `--yaw-offset <derajat>` | `0.0` | Menggeser sudut hadap depan jika pemasangan kamera miring/memutar. |
| `--pitch <derajat>` | `5.0` | Sudut kemiringan ke atas agar atap lantai 1–2 rumah/toko tertangkap utuh. |
| `--fov <derajat>` | `85.0` | Lebar sudut pandang (*Field of View*) kamera virtual saat memotong gambar. |
| `--size <piksel>` | `512` | Ukuran piksel persegi gambar output (`512x512`). |

*(Contoh struktur JSON track di `assets/tracks/<slug>.json`:)*
```json
{
  "id": 1,
  "name": "Jalan Ahmad Yani",
  "subtitle": "Real-street 360 circuit (12 photo stops)",
  "theme": "CityAsphalt",
  "attribution": "Custom 360 Street Photos",
  "facade_dir": "assets/buildings/jalan_ahmad_yani",
  "points": [
    { "pos": [0.0, 0.0, 0.0], "bank_rad": 0.0, "road_width": 16.0 }
  ],
  "buildings": [
    {
      "pos": [18.5, 4.0, -12.0],
      "size": [9.0, 9.0, 11.0],
      "yaw": 0.42,
      "side": -1.0,
      "facade_image": "assets/buildings/jalan_ahmad_yani/001_IMG_001_left.jpg",
      "side_image": null
    }
  ]
}
```

---

## Bab 6: Kustomisasi Gedung (Fasad Rumah/Toko & Dinding Samping)

Semua gedung di tepi lintasan kota mendukung pemasangan **foto tampilan rumah/toko** pada bagian depan (yang menghadap ke jalan) serta **foto atau iklan khusus** pada kedua dinding sampingnya (`±Z`). Gambar yang Anda taruh otomatis diubah ukurannya ke `512x512` piksel oleh engine. Format yang didukung: **`.png`**, **`.jpg`**, **`.jpeg`**, dan **`.webp`**.

### Struktur Folder Gedung

```text
assets/
└── buildings/
    ├── toko_roti_left.jpg        # Fasad depan global untuk sisi kiri jalan
    ├── ruko_biru_right.jpg       # Fasad depan global untuk sisi kanan jalan
    ├── rumah_umum.png            # Fasad depan global (bisa dipakai kiri/kanan)
    ├── side_promo_kopi.jpg       # Foto/iklan khusus dinding samping gedung
    ├── ad_toko_elektronik.png    # Foto/iklan khusus dinding samping gedung
    └── jalan_ahmad_yani/         # Folder khusus 1 track (ditunjuk via `facade_dir` di JSON)
        ├── 001_IMG_01_left.jpg
        └── 001_IMG_01_right.jpg
```

### Aturan Penamaan File Gambar Gedung

| Pola Nama File | Penempatan di Gedung 3D |
| :--- | :--- |
| **`*_left.<ext>`** | Ditempel pada **wajah depan** gedung di **sisi kiri** jalan. |
| **`*_right.<ext>`** | Ditempel pada **wajah depan** gedung di **sisi kanan** jalan. |
| **`side_*.<ext>`** atau **`ad_*.<ext>`** | Ditempel pada **dinding samping** gedung (menghadap arah datang/pergi pembalap). |
| **Nama file biasa lainnya** | Ditempel pada **wajah depan** gedung sisi mana pun jika gambar khusus kiri/kanan tidak tersedia. |

### Urutan Prioritas Pemilihan Tekstur

Engine MMKart memilih tekstur dengan urutan prioritas sebagai berikut:
1. **Wajah Depan Gedung (Menghadap Jalan):**
   1. Path spesifik `facade_image` pada entri gedung di JSON track (bila ada).
   2. Tekstur dari folder khusus track (`facade_dir`), dipilih sesuai sisi (`_left` / `_right` → umum).
   3. Tekstur global dari `assets/buildings/` (maksimal 64 file pertama yang diurutkan alfabetis).
   4. Jika folder kosong, MMKart memakai 3 fasad rumah/ruko prosedural bawaan.
2. **Dinding Samping Gedung (`±Z`):**
   1. Path spesifik `side_image` pada entri gedung di JSON track (bila ada).
   2. File berawalan `side_` atau `ad_` di `facade_dir` track tersebut, lalu di `assets/buildings/`.
   3. Jika tidak ada file `side_` / `ad_`, dinding samping otomatis menampilkan **Banner Sponsor** aktif sehingga ruang iklan di kota terlihat hidup dan merata.

### Kapan Pakai Foto 2D / 360° vs Blender?

- **Cukup Foto 2D / Foto 360°**: Jika target Anda membuat nuansa jalan nyata dengan deretan rumah, ruko, toko, dan papan iklan di pinggir lintasan secara cepat. Anda tinggal menaruh foto di `assets/buildings/` atau menjalankan `tools/extract_360_facades.py`.
- **Perlu Blender (`.glb`)**: Hanya jika Anda ingin bentuk bangunan unik yang bukan kotak bertingkat (misalnya tugu bundar, masjid berkubah detail, gapura melengkung rumit, atau jembatan khusus).

---

## Bab 7: Kustomisasi Iklan & Banner Sponsor (Monetisasi & Event)

MMKart dirancang agar penyelenggara acara (*event*), kafe/warnet, komunitas, atau kampanye sponsor dapat menampilkan **banner perusahaan / iklan** di papan reklame pinggir lintasan maupun di dinding samping gedung.

### 1. Mengelola Banner Secara Grafis di Dalam Game (Disarankan, Tanpa Python)

1. Dari Menu Utama klik **`Banner Sponsor (Host)`** *(atau dari layar **Multiplayer LAN** klik **`Atur Banner`**)*.
2. **Menambah Banner Baru:**
   - Klik tombol unggah untuk memilih satu atau banyak file gambar (**`.png`**, **`.jpg`**, **`.webp`**) sekaligus, **atau seret & lepas (*drag-and-drop*)** file langsung ke layar game.
3. **Mengatur Rotasi & Daftar Banner:**
   - Gunakan tombol **`-` / `+`** pada interval rotasi untuk menentukan berapa detik sekali papan reklame berganti gambar secara otomatis.
   - Lihat pratinjau daftar banner aktif, hapus banner tertentu bila tidak diperlukan, atau klik reset untuk kembali ke bawaan.
4. **Sinkronisasi Otomatis ke Seluruh Pemain LAN:**
   - Saat Host menjalankan room **Multiplayer LAN**, seluruh banner aktif milik Host otomatis dikirimkan melalui jaringan UDP ke semua pemain lain (*Client*) tanpa perlu menyalin file secara manual ke tiap komputer/HP!

### 2. Server HTTP Banner Terpusat (Opsional untuk Multi-Room / Skala Besar)

Jika Anda menjalankan banyak room LAN atau ingin menyajikan pembaruan iklan terpusat dari satu komputer server:

1. Taruh file gambar iklan Anda ke dalam folder `assets/banners/`.
2. Jalankan server HTTP bawaan MMKart:
   ```bash
   python tools/banner_server.py --dir assets/banners --port 8080
   ```
   Server akan mencetak alamat IP lokal Anda dan menyajikan daftar JSON di `http://<IP_SERVER>:8080/banners.json`.
3. Arahkan game MMKart ke server tersebut lewat salah satu cara berikut:
   - **Cara A — Environment Variable:**
     ```powershell
     $env:MMKART_BANNER_URL="http://192.168.1.10:8080/banners.json"; cargo run --release
     ```
   - **Cara B — File Konfigurasi Lokal `assets/banners/config.json`** (salin dari [`assets/banners/config.example.json`](../assets/banners/config.example.json)):
     ```json
     {
       "enabled": true,
       "server_url": "http://192.168.1.10:8080/banners.json",
       "rotate_seconds": 15.0
     }
     ```

### Rekomendasi Ukuran & Rasio Gambar Iklan

| Lokasi Iklan | Resolusi Disarankan | Rasio | Catatan |
| :--- | :--- | :--- | :--- |
| **Papan Reklame Pinggir Lintasan** | `512 × 128` piksel (atau `1024 × 256`) | `4 : 1` (lebar) | Gunakan teks besar & kontras tinggi agar mudah terbaca saat kart melaju kencang. |
| **Dinding Samping Gedung (`side_` / `ad_`)** | `512 × 512` piksel | `1 : 1` (persegi) | Otomatis di-resize ke `512×512` saat dimuat oleh engine. |

---

## Bab 8: Panduan Bermain Multiplayer LAN

MMKart memungkinkan beberapa laptop, PC, atau perangkat Android dalam satu jaringan Wi-Fi / LAN bermain balapan bersama.

### Langkah Bermain Bersama

1. **Host (Pembuat Room):**
   - Pilih karakter, lintasan (termasuk lintasan OSM/360°), cuaca/banner di Menu Utama.
   - Masuk ke **`Multiplayer LAN`** → atur banner jika perlu (**`Atur Banner`**) → klik tombol **Buat Room / Host**.
   - Tunggu pemain lain masuk di daftar lobi, lalu klik **Mulai Balapan**.
2. **Client (Pemain Lain):**
   - Pastikan berada di jaringan Wi-Fi / LAN yang sama dengan Host.
   - Masuk ke **`Multiplayer LAN`**.
   - Room milik Host akan muncul otomatis pada daftar (menggunakan *UDP broadcast discovery* di **port `37421`**). Klik untuk bergabung.
   - Jika jaringan Wi-Fi memblokir *broadcast* (misalnya beberapa router kampus/kantor), ketikkan **IP Address Host** secara manual di kolom **Direct IP** (menggunakan **port `37420`**).

### Data yang Disinkronisasi Otomatis oleh Host

Saat balapan LAN berjalan, Host dan Klien bertukar data secara otomatis tanpa pengaturan tambahan:
- Posisi, kecepatan, status item, dan peringkat setiap kart secara *real-time*.
- Pilihan lintasan kustom, konfigurasi karakter `Custom Human`, dan **potongan foto wajah** pembalap.
- **Banner Sponsor** aktif yang dipasang Host.

---

## Bab 9: Struktur File, Konfigurasi & Pemecahan Masalah

### Struktur Direktori Penting

```text
MMKart/
├── mmkart_profile.json           # Profil tersimpan (nama, karakter, track, kontrol, bahasa)
├── assets/
│   ├── banners/                  # Gambar banner sponsor & config.json opsional
│   ├── buildings/                # Foto fasad rumah/toko (*_left, *_right, side_*, ad_*)
│   ├── characters/               # Model .glb karakter SuperTuxKart hasil impor
│   ├── faces/                    # Contoh / dokumentasi foto wajah
│   └── tracks/                   # File track kustom (.json) & contoh .gpx
├── tools/
│   ├── extract_360_facades.py    # Ekstraktor foto 360° & pembuat track jalan nyata
│   ├── import_osm_track.py       # Konverter CLI .gpx / .geojson ke track JSON
│   ├── import_stk_assets.py      # Importer karakter open-source SuperTuxKart
│   └── banner_server.py          # Server HTTP opsional untuk banner sponsor jaringan
├── android/                      # Proyek Android Gradle (GameActivity + build_android.ps1)
├── docs/
│   └── PANDUAN_MMKART.md         # Buku panduan ini
├── LICENSE                       # Lisensi Apache-2.0
└── THIRD_PARTY_LICENSES.md       # Atribusi CC-BY-SA jika mengimpor aset SuperTuxKart
```

### Pemecahan Masalah Umum (*Troubleshooting*)

| Masalah | Penyebab Umum | Solusi |
| :--- | :--- | :--- |
| **Aplikasi langsung tertutup, layar berkedip (*flicker*), atau muncul error `DXGI` / Vulkan saat dibuka di Windows** | Driver dual-GPU (Intel + NVIDIA/AMD) bingung memilih adapter Vulkan atau MSAA gagal inisialisasi | Gunakan versi terbaru yang sudah memakai **DX12 + `Msaa::Off`** secara default. Jika masih bermasalah di iGPU lawas, jalankan dengan `$env:WGPU_POWER_PREF="low"; cargo run --release`. |
| **Room LAN Host tidak muncul di daftar pemain lain** | Windows Firewall atau isolasi AP pada Wi-Fi publik memblokir UDP broadcast | Izinkan `mmkart.exe` pada **Windows Defender Firewall** untuk jaringan **Private** (port **UDP `37420`** dan **`37421`**), atau sambungkan langsung via **Direct IP Host**. |
| **`extract_360_facades.py --create-track` gagal karena tidak ada koordinat** | Foto 360° sudah dihapus tag GPS EXIF-nya oleh aplikasi pengedit / WhatsApp | Gunakan foto asli langsung dari kamera 360° (GPS aktif), **atau** buat rute `.gpx` di `brouter.de` lalu pakai **Mode A** (`--track assets/tracks/<nama>.json`). |
| **Foto fasad gedung atau iklan banner tidak tampil** | Format file bukan PNG/JPG/WebP, salah folder, atau nama file keliru | Pastikan ekstensi `.png`/`.jpg`/`.webp` berada di `assets/buildings/` (atau folder `facade_dir` pada JSON track) / diunggah lewat menu **Banner Sponsor (Host)**, lalu mulai ulang balapan. |
| **Suara / musik tidak terdengar** | Opsi `Suara` dalam keadaan mati atau perangkat audio default Windows belum siap | Pastikan tombol **`Suara: Hidup`** di Menu Utama aktif dan perangkat output audio sistem terpasang. |
| **Error saat menjalankan `cargo run` di Windows (`link.exe not found`)** | Toolchain MSVC C++ belum tersedia di `PATH` | Buka **Developer Command Prompt for VS** / instal *Desktop development with C++* dari Visual Studio Build Tools. |

---

## Bab 10: Lisensi & Penggunaan Komersial

1. **Kode Sumber & Aset Asli MMKart — Lisensi [Apache-2.0](../LICENSE)**
   - Seluruh kode Rust (`src/`), karakter prosedural bawaan (`Tux`, `Wilber`, `Gnu`, `Konqi`, `Custom Human`), lintasan bawaan, sistem foto 360°, serta fitur jaringan iklan/banner sponsor berada di bawah lisensi **Apache-2.0**.
   - Anda **diperbolehkan** memodifikasi, mendistribusikan, serta menggunakan MMKart untuk **tujuan komersial dan monetisasi**, termasuk memasang iklan/banner perusahaan di dalam game maupun mengadakan acara/kompetisi berbayar.
2. **Aset Tambahan SuperTuxKart (Opsional) — Lisensi CC-BY-SA 3.0 / 4.0**
   - Apabila Anda secara eksplisit mengimpor model 3D resmi SuperTuxKart melalui `tools/import_stk_assets.py`, file `.glb` tersebut tetap mengikuti lisensi **CC-BY-SA**. Penggunaan komersial tetap diperbolehkan selama Anda menyertakan atribusi pembuat asli pada [`THIRD_PARTY_LICENSES.md`](../THIRD_PARTY_LICENSES.md) dan membagikan turunan aset `.glb` tersebut di bawah lisensi serupa (*ShareAlike*).
