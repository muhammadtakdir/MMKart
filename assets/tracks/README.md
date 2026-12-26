# Custom Tracks (`assets/tracks/`) - Panduan OpenStreetMap

Kamu tidak perlu menggambar ulang lintasan secara manual. MMKart bisa langsung membaca rute jalan nyata dari peta **OpenStreetMap** dalam format **`.gpx`** atau **`.geojson`** langsung dari dalam game!

## Cara Memilih Jalan di OpenStreetMap (Tanpa Coding)

1. Buka situs perencana rute OpenStreetMap di browser:
   - **`https://brouter.de/brouter-web/`** (paling mudah untuk klik rute jalan memutar), **atau**
   - **`https://geojson.io/`** (pilih peta, klik ikon garis *Polyline*, klik titik-titik mengikuti jalan memutar hingga hampir kembali ke titik awal).
2. Di peta, cari jalan/bundaran/kompleks yang ingin dijadikan sirkuit, lalu **klik titik-titik rute memutar (loop)** minimal 5–15 titik di sepanjang jalan raya yang ingin dipakai.
3. Klik **Export → GPX** (di BRouter) atau **Save → GeoJSON** (di GeoJSON.io).
4. Buka **MMKart** → masuk **Select Racer & Track** → klik **`+ Import OSM / GPX`** → pilih file `.gpx` atau `.geojson` yang baru diunduh.
5. Sirkuit langsung muncul lengkap dengan:
   - **Track Preview minimap** di pojok kanan bawah
   - Jalan aspal 3D + trotoar/curb + boost pad + gedung-gedung kota prosedural di pinggir jalan
   - Otomatis dikirim ke semua pemain LAN saat Host memulai balapan!

*(Kamu bisa langsung mencoba fitur ini sekarang dengan mengimpor file contoh `assets/tracks/sample_city_loop.gpx`).*
