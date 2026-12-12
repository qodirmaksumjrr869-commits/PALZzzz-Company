# PALZzzyy Company

Game Space Horror first-person pseudo-3D (raycasting) murni **Rust + Macroquad**, target **APK Android**.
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
