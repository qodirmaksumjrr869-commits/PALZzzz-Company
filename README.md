# PALZzzyy Company

Game Space Horror first-person 3D low-poly bertekstur pixel art murni **Rust + Macroquad**, target **APK Android**.
Pixel art, suara, dan peta semuanya prosedural (tanpa aset berhak cipta).

## Fitur
- Single Player, Multiplayer LAN (UDP, host/join, server list, reconnect), Online (direct IP/port atau VPN)
- 6 lokasi: Mars, Venus, Mercury, Titan (bulan Saturnus), Neptune, Uranus - peta, atmosfer, alien, loot berbeda
- 20 spesies alien, 6 kelas perilaku, AI finite state machine
- Pesawat walkable: Cockpit, Storage, Food Processing, Laboratory, Marketplace, Mission Terminal, Equipment, Upgrade, Rest
- Galactic Marketplace (harga dinamis, stok terbatas), kontrak VIP alien (penalti 50% uang, sekali), misi, upgrade
- Save/load 3 slot (JSON ber-versi), pengaturan, kontrol sentuh + keyboard

## Build lewat GitHub (dari HP)
1. Buat repo, upload isi proyek (atau upload zip + `unzip.yml` + `build.yml` ke `.github/workflows/`).
2. Tab **Actions** -> **Build PALZzzyy Company** -> Run workflow.
3. Unduh artifact `PALZzzyy-Company-apk` (debug-signed, siap dipasang).

## Desktop
`cargo run --release` (Linux butuh `libasound2-dev`). Kontrol: WASD/panah, E aksi, Spasi serang, Shift lari, F senter, I tas, Tab scanner, G equipment, Esc jeda.

## Multiplayer
Host membuka UDP port 47777. Klien: Server List (LAN) atau Join Game (IP:Port). Host otoritatif untuk uang, inventaris, transaksi, kontrak, alien.
Tidak ada server relay online bawaan; untuk internet, forward port UDP 47777 atau pakai VPN (Tailscale/ZeroTier).

## Pembaruan v0.2
- Renderer 3D software sendiri (`src/engine/raster.rs`, `mesh.rs`, `models.rs`, `renderer.rs`): resolusi rendah,
  tekstur pixel 16x16 prosedural, kabut, cahaya senter, outline pada makhluk, dithering. Raycaster lama dihapus.
- Alien, NPC, loot, dan stasiun kapal berupa model 3D.
- Enam planet menjadi lapangan terbuka 56x52 (gedung, silo, batu, pohon mati, pesawat pendarat). Jumlah loot dan alien tidak berubah.
- Interior pesawat menjadi aula terbuka 24x11.
- Toko (kios 3D dengan penjaga) dan dapur/lab (kompor 3D, slot antrean, kartu resep bergambar).
- HUD oranye bergaya horor industri: siluet tubuh, lingkar stamina, O2, 4 slot barang, tombol sentuh berikon.
- Pengaturan "Render Scale" menentukan tinggi resolusi render (turunkan jika HP terasa lambat).

## Pembaruan v0.3
- Selalu landscape (manifest `sensorLandscape` + layar penjaga bila sempat portrait).
- Kamera: sensitivitas horizontal & vertikal, pandangan atas/bawah, opsi balik vertikal (Pengaturan).
- Perbaikan sentuhan yang "kadang tidak terbaca": ketukan singkat yang mulai dan berakhir dalam satu frame kini tetap terdeteksi.
- Jendela pesawat menampilkan pemandangan luar (bintang, planet yang diorbit, matahari, garis kecepatan saat terbang).
- Animasi monster: langkah mengikuti jarak tempuh, condong saat berlari, menerkam, kilat + terdorong saat terkena pukul, roboh saat mati.
- Animasi memukul/menembak di layar, titik bidik `+` (merah saat kena alien), tanda X saat serangan kena, bidik otomatis (bisa dimatikan).
- Hotbar 10 slot (ketuk untuk memilih/mengisi, tombol UBAH untuk mengganti) + 4 slot khusus senjata (D = dekat, J = jauh).
- Marketplace: tab Senjata (Plasma Blade, Shock Baton, Power Hammer, Pulse Pistol, Plasma Rifle, Scatter Cannon) dan Bio-Scan Goggles (layar kehijauan + bar darah alien: SEHAT / TERLUKA / SEKARAT).
- Keyboard: 1-0 pilih hotbar, Q ganti senjata.

## Pembaruan v0.4 (tahap 2)
- Titan: rawa limbah hitam (`~` di peta). Damage kecil di tepi, makin ke tengah makin terhisap (lambat, lalu tenggelam).
- Tali Penyelamat (tarik teman pelan-pelan) dan Grappling Hook 3 cakar (tarik diri sendiri) di Marketplace. Pilih slot hotbar lalu ketuk lagi untuk memakai. Tali digambar beranimasi.
- 6 spesies alien baru; tiap planet kini 4-5 jenis.
- Senter jadi lampu kepala (tangan kanan bebas).
- Radar: sapuan berputar ala sonar, barang (kuning), alien (merah), teman + nickname (biru), suara ping tiap putaran.
- Pengaturan: pilih/ketik nickname.

## Pembaruan v0.5 (tahap 3)
- Tombol LONCAT dan JONGKOK (keyboard: J dan C). Jongkok memperlambat dan melarang lari.
- Penjaga toko: bola mata yang mengikuti pemain, marah bila disorot senter terus / senter dinyala-matikan berulang (menggebrak meja), mengejar bila dipukul (damage ringan), kecapekan lalu kembali, dan mengundurkan diri bila dipukul berulang kali lalu diganti alien lain (5 jenis).
- Tuas kokpit bergerak (didorong saat terbang/mendarat, ditarik saat selesai).
- Pesawat pendarat dibuat ulang ala stasiun luar angkasa: modul samping + panel surya, jendela menyala, mesin 3 nozzle, antena radar berputar, pintu geser, tangga turun-naik, dan tombol pintu yang bisa ditekan (animasi tombol menjorok). Pintu terbuka otomatis saat mendarat.

## Pembaruan v0.6
- Tangga pesawat bisa diinjak: jalan naik sampai pintu untuk masuk ke pesawat yang sedang mendarat.
- Turun lewat pintu di dalam pesawat (dinding kiri). Pintu dibuka/ditutup dari tombol luar, pintu dalam, atau Cockpit.
- Tiap pemain punya lokasi sendiri: sebagian berjaga di pesawat, sebagian menjelajah.
- Cockpit punya tab Radar (peta planet, posisi kru, alien, barang) saat mendarat.
- Lepas landas dan pindah planet hanya bisa bila semua kru sudah di dalam.
- Protokol multiplayer versi 2: semua pemain harus memakai APK yang sama.

## Pembaruan v0.7
- Peta 140x128 dengan empat menara bertangga (lantai atas berisi loot).
- Cockpit > Navigasi: Kamera luar, dan Setir (mode roda dengan suspensi dan jejak ban).
- Protokol multiplayer versi 3.
