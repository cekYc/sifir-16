# SIFIR-16

Saf `0` ve `1`'den başlayarak sanal işlemci, ekran, klavye, ses çipi, kendi Assembly dili (`.sifir`) ve kendi kendini derleyen yüksek seviyeli programlama dili (`.bir`) geliştirdiğimiz sıfırdan bilgisayar mimarisi projesi.

## Depo Yapısı

```text
.
├── index.html, styles.css, server.js, js/   # Tarayıcı içi etkileşimli SIFIR simülasyonu
└── sifir-vm/                                # SIFIR-16 v3 yerel Rust sanal makinesi
    ├── src/                                 # CPU, bellek/VRAM, Win32 ekran, ses, SIFIR-ASM, .bir köprüsü
    ├── programs/                            # .bits, .sifir ve .bir programları + derleyiciler
    ├── SOZLUK.md                            # 64 komut, 64 KB RAM haritası ve .sifir referansı
    └── BIR_SOZLUK.md                        # .bir dili sözlüğü ve bootstrap mimarisi
```

## Hızlı Başlangıç

### 1. Tarayıcı Simülasyonu
```powershell
node server.js
```
Ardından tarayıcıda `http://127.0.0.1:3000` adresini aç.

### 2. SIFIR-16 v3 Sanal Bilgisayar (`sifir-vm`)
```powershell
cd sifir-vm

# Birim ve entegrasyon testlerini çalıştır (25 test, sıfır harici bağımlılık)
cargo test --release

# 3 aşamalı kendi kendini derleme (bootstrap) kanıtı: B1 == B2 == B3
cargo run --release -- --bootstrap

# .bir ile yazılmış 60 FPS uygulamalar
cargo run --release -- --run programs/11_merhaba_bir.bir
cargo run --release -- --run programs/12_yildiz_oyunu.bir

# .sifir Assembly ile yazılmış SIFIR-OS vitrini (3D Küp, Yılan, Tuğla, Yaşam Oyunu)
cargo run --release -- --run programs/10_sifir_os_vitrini.sifir
```

Detaylı dokümantasyon:
- [`sifir-vm/README.md`](sifir-vm/README.md)
- [`sifir-vm/SOZLUK.md`](sifir-vm/SOZLUK.md)
- [`sifir-vm/BIR_SOZLUK.md`](sifir-vm/BIR_SOZLUK.md)
