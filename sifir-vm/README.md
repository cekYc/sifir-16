# SIFIR-16 v3 — Sıfırdan İcat Edilen 64 Komutlu 16-Bit Sanal Bilgisayar (Rust)

Sıfır harici bağımlılıkla, saf `0` ve `1`'den başlayarak kurduğumuz gerçek Windows masaüstü sanal bilgisayarı:
- **64 tam donanım komutu (`0`..`63`)** + ilk 2 bitte **ARM-tarzı Koşullu Çalıştırma Öneki** (`00`=Normal, `01`=`?ESIT`, `10`=`?DEGIL`, `11`=`?KUCUK`)
- **Tasarım B 3-koltuklu Yazmaç Baytı** (`TOPLA3`, `CIKAR3`, `PIKSEL_OKU` sadece 2 bayt!)
- **4 genel 16-bit yazmaç (`R0..R3`) + `PC` + `SP` + `Z`/`C` bayrakları + 64 KB RAM**
- **128×64 60 FPS Çift Tamponlu GPU** (piksel, Bresenham çizgi, kutu, VSYNC), **Oyun Klavyesi**, **Retro Ses Çipi**, **DMA**, **RNG** ve **Sinüs Tablosu**
- **Kendi 2-geçişli Assembler'ımız (`SIFIR-ASM v3`)**
- **Kendi Yüksek Seviyeli Dilimiz (`.bir` v1.0)** — İlk derleyicisi **`.sifir` Assembly** ile yazılıp SIFIR-16 v3 CPU'da çalışır, ardından **`.bir` ile kendi kendini derleyerek** 3 aşamalı bit-birebir (`B1 == B2 == B3`) sabit noktaya ulaşır!

## Hemen `.bir` Dilini & Kendi Kendini Derlemeyi (Bootstrap) Dene!

```powershell
cd sifir-vm

# 3-Asamali Self-Hosting Bootstrap Kaniti (B1 == B2 == B3 bit-birebir!):
cargo run --release -- --bootstrap

# Ilk .bir grafigimiz ("BIR 1.0" + 60 FPS donen yildiz):
cargo run --release -- --run programs/11_merhaba_bir.bir

# .bir ile yazilmis 60 FPS Uzay Savasi oyunu (Ok/A-D + Bosluk):
cargo run --release -- --run programs/12_yildiz_oyunu.bir
```

## Vitrini Çalıştır (`SIFIR-OS v1.0`)

```powershell
cd sifir-vm
cargo run --release -- --run programs/10_sifir_os_vitrini.sifir
```

Tek bir `.sifir` Assembly dosyasında, sadece **4 register** ve **64 komutla** çalışan 4 canlı uygulama:
1. **`[1] 3D KUP`** — Gerçek zamanlı 3D perspektif dönen tel kafes küp (Ok tuşlarıyla hız/eğim değiştir!)
2. **`[2] YILAN`** — Tam oynanabilir arcade Yılan oyunu + canlı skor + retro ses efektleri
3. **`[3] TUGLA`** — 24 tuğlalı gerçek zamanlı Tuğla Kırma (Breakout) fizik oyunu
4. **`[4] YASAM`** — 32×14 hücreli Conway'in Yaşam Oyunu (DMA çift tamponlu yapay hayat; `SPACE` = yeni evren!)

*(Uygulamaların içinden **`M`** veya **`Backspace`** ile Ana Menüye dönebilirsin.)*

## Tüm Referans Kılavuzları
- `.bir` Yüksek Seviyeli Dil Sözlüğü & Bootstrap Mimarisi: **[BIR_SOZLUK.md](BIR_SOZLUK.md)**
- 64 Donanım Komutu, 64 KB RAM Haritası ve `.sifir` Assembly Sözlüğü: **[SOZLUK.md](SOZLUK.md)**
