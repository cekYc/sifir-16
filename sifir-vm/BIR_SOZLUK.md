# `.bir` Dili Sözlüğü ve Kendi Kendini Derleme (Bootstrap) Rehberi

**`.bir`**, sıfırdan kurduğumuz **SIFIR-16 v3** bilgisayarımız için özel olarak tasarlanmış **ilk yüksek seviyeli programlama dilimizdir**.

Bu projede hiçbir "hile" yok:
1. **1. Aşama ([bir_derleyici_v1.sifir](programs/bir_derleyici_v1.sifir)):** `.bir` dilini makine koduna çeviren ilk derleyiciyi doğrudan **`.sifir` Assembly** ile yazdık. Bu derleyici Rust içinde değil, doğrudan bizim sanal **SIFIR-16 v3** işlemcimizin üstünde çalışır!
2. **2. Aşama ([bir_derleyici.bir](programs/bir_derleyici.bir)):** Ardından **aynı derleyiciyi `.bir` dilinin kendisiyle** baştan yazdık.
3. **3 Aşamalı Sabit Nokta Kanıtı (`--bootstrap`):**
   - **Nesil 0 (`B0`):** `bir_derleyici_v1.sifir` -> `8.231` bayt makine kodu
   - **Nesil 1 (`B1`):** `B0` işlemcide çalışıp `bir_derleyici.bir`'i derler -> `13.918` bayt
   - **Nesil 2 (`B2`):** `B1` işlemcide çalışıp **kendini** (`bir_derleyici.bir`) derler -> `13.918` bayt
   - **Nesil 3 (`B3`):** `B2` işlemcide çalışıp **kendini** (`bir_derleyici.bir`) derler -> `13.918` bayt
   - **Sonuç:** **`B1 == B2 == B3`** (tek 1 bit bile fark etmeden **bit-birebir aynı**!).

---

## 1. Hemen Dene!

```powershell
cd sifir-vm

# 1) 3-Asamali Kendi Kendini Derleme (Bootstrap) kanitini canli gor:
cargo run --release -- --bootstrap

# 2) Ilk .bir grafigini 60 FPS pencerede ac ("BIR 1.0" + donen yildiz):
cargo run --release -- --run programs/11_merhaba_bir.bir

# 3) .bir ile yazilmis 60 FPS Uzay Savasi oyununu oyna (Ok/A-D + Bosluk):
cargo run --release -- --run programs/12_yildiz_oyunu.bir

# 4) .bir dosyasinin urettigi ham 0/1 makine kodunu incele:
cargo run --release -- --asm programs/11_merhaba_bir.bir

# 5) Istersen 1. asama (.sifir) veya 2. asama (.bir) derleyici motorunu sec:
cargo run --release -- --motor v1 --kare 15 programs/11_merhaba_bir.bir
cargo run --release -- --motor v2 --kare 15 programs/11_merhaba_bir.bir
```

---

## 2. `.sifir` vs `.bir` — Neden Yeni Dil Yaptık?

Ekrana bir çizgi çizip değişkeni 1 artırmak için fark:

**`.sifir` (Assembly):**
```sifir
YUKLE R1, X_ADR
OKU16 R0, R1
ARTIR R0, 1
YAZ16 R0, R1
YUKLE R0, 10
YUKLE R1, 10
YUKLE R2, 50
YUKLE R3, 40
CIZGI_CIZ
```

**`.bir` (Yüksek Seviyeli Dilimiz):**
```bir
x = x + 1
cizgi(10, 10, 50, 40)
```

Üstelik `.bir` derleyicimiz **Peephole Optimizasyonu** yaptığı için `x + 1` gördüğünde yığın kullanmadan doğrudan donanımın 3 baytlık `ARTIR R0, 1` komutunu, `eger a == 5` gördüğünde doğrudan `KARSILASTIR_S R0, 5` + `ATLA_DEGIL` komutlarını, genel karşılaştırmalarda ise bizim 2-bit **Koşul Önekli** (`?ESIT`, `?DEGIL`, `?KUCUK`) komutlarımızı üretir!

---

## 3. `.bir` Dilinin Söz Dizimi (Tam Referans)

`.bir` dilinde her değer **16-bit tam sayıdır** (`0..65535` veya işaretli `-32768..32767`). Yorum satırları `#` ile başlar.

### A. Sabitler, Değişkenler ve Diziler (Dosya Düzeyinde)

| Yapı | Örnek | Açıklama |
|---|---|---|
| Derleme sabiti | `sabit GENISLIK = 128` | RAM harcamaz; derleme anında doğrudan sayıya dönüşür. |
| 16-bit değişken | `var skor` | RAM'de 2 bayt (çekmece `14080+`) yer ayırır, başlangıçta `0`'dır. |
| 8-bit bayt dizisi | `bayt tampon[64]` | 64 çekmece ayırır. `tampon[i]` 1 bayt okur/yazar. `tampon` tek başına başlangıç adresini verir. |
| 16-bit kelime dizisi | `kelime mx[6]` | 12 çekmece (`6 × 2` bayt) ayırır. `mx[i]` 16-bit okur/yazar. |

Sayı sabitleri:
- Ondalık: `42`, `1000`, `-20`
- Onaltılık (Hex): `0x9100`, `0xFF`
- ASCII karakter: `'A'` (`65`), `'0'` (`48`), `'\n'` (`10`), `'\''` (`39`)
- ASCII metin sabiti: `"MERHABA"` (sonunda `0` baytıyla makine kodunun içine gömülür ve başlangıç adresini döndürür!)

### B. Fonksiyonlar (`is`, `yerel`, `don`)

Her `.bir` programında başlangıç noktası olarak **`is ana()`** bulunmalıdır. Fonksiyonlar çağrılmadan önce ya da sonra tanımlanabilir (**ileri çağrı** ve **özyineleme / recursion** tam desteklenir!).

```bir
is faktoriyel(n) {
    yerel alt
    eger n <= 1 {
        don 1
    }
    alt = faktoriyel(n - 1)
    don n * alt
}

is ana() {
    var sonuc
    sonuc = faktoriyel(7)   # 5040!
}
```
- **Parametreler** ve **`yerel`** değişkenler donanım yığınında (stack frame, `R3` = çerçeve işaretçisi) tutulur; bu yüzden fonksiyonlar iç içe kendini çağırabilir.
- `yerel a, b, c` tanımlamaları fonksiyon bloğunun en başında yazılır.
- Parametresi ve yereli olmayan fonksiyonlarda çerçeve maliyeti **0 bayttır** (doğrudan `CAGIR` / `DON`).

### C. Akış Kontrolü (`eger`, `degilse`, `iken`, `kir`, `devam`)

```bir
eger can == 0 {
    bitti = 1
} degilse eger can == 1 {
    ses(300, 40)
} degilse {
    ses(600, 20)
}

i = 0
iken i < 10 {
    i = i + 1
    eger i == 3 { devam }   # sonraki tura atla
    eger i == 8 { kir }     # donguden cik
}
```

### D. İşlemciler (Öncelik Sırasına Göre, Yüksekten Düşüğe)

| Seviye | Operatörler | Açıklama |
|---|---|---|
| 1 (Tekli) | `-x`, `~x`, `!x` | Negatif, bit tersleme, mantıksal DEĞİL (`0->1`, diğer->`0`) |
| 2 (Çarpma/Kaydırma) | `*`, `/`, `%`, `<<`, `>>` | Çarpma, işaretli bölme, mod, sola/sağa bit kaydırma |
| 3 (Toplama) | `+`, `-` | Toplama, çıkarma (`0..255` sabitlerle `ARTIR`/`AZALT` olur) |
| 4 (Bit Mantığı) | `&`, `|`, `^` | Bit VE, Bit VEYA, Bit ÖZEL VEYA (XOR) |
| 5 (Karşılaştırma) | `==`, `!=`, `<`, `>`, `<=`, `>=` | İşaretsiz 16-bit karşılaştırma (`1` veya `0` döner) |
| 6 (Mantıksal VE) | `ve` | Kısa devreli mantıksal VE (sol `0` ise sağı çalıştırmaz) |
| 7 (Mantıksal VEYA) | `veya` | Kısa devreli mantıksal VEYA (sol sıfır değilse sağı çalıştırmaz) |

---

## 4. Donanıma Doğrudan Bağlı 22 Yerleşik Komut

Bu komutlar ekstra fonksiyon çağrısı bile yapmadan **tek hamlede SIFIR-16 v3 donanım komutlarına** çevrilir:

| Kategori | `.bir` Komutu | Karşılık Gelen SIFIR-16 v3 Donanım Komutu |
|---|---|---|
| **Ekran (GPU)** | `sil()` | `EKRAN_SIL` — Arka tamponu temizler |
| | `guncelle()` | `EKRAN_GUNCELLE` — Çift tamponu ekrana çevirir |
| | `kare()` | `KARE_BEKLE` — 60 FPS VSYNC bekler |
| | `piksel(x, y)` | `PIKSEL_YAK` — `(x, y)` pikselini yakar |
| | `sondur(x, y)` | `PIKSEL_SONDUR` — `(x, y)` pikselini söndürür |
| | `piksel_oku(x, y)` | `PIKSEL_OKU` — Piksel yanık mı? (`1`/`0`) |
| | `cizgi(x1, y1, x2, y2)` | `CIZGI_CIZ` — Donanım Bresenham çizgisi |
| | `kutu(x, y, g, yk)` | `KUTU_CIZ` — İçi boş dikdörtgen |
| | `dolu(x, y, g, yk)` | `KUTU_DOLDUR` — İçi dolu dikdörtgen |
| **Bellek (RAM)** | `oku8(adres)` | `OKU` — Çekmeceden 1 bayt okur |
| | `yaz8(adres, deger)` | `YAZ` — Çekmeceye 1 bayt yazar |
| | `oku16(adres)` | `OKU16` — 2 çekmeceden 16-bit sayı okur |
| | `yaz16(adres, deger)` | `YAZ16` — 2 çekmeceye 16-bit sayı yazar |
| | `kopyala(hedef, kaynak, n)` | `BLOK_KOPYALA` — Donanım DMA blok kopyalama |
| | `doldur(hedef, deger, n)` | `BLOK_DOLDUR` — Donanım DMA blok doldurma |
| **Giriş / Ses / Mat** | `tus(kod)` | `TUS_DURUMU` — Tuş basılı mı? (`kod` sabit olmalı; örn. `33`=Sol, `34`=Sağ, `27`=Boşluk) |
| | `ses(frekans, sure)` | `SES_CAL` — Retro bip sesi (Hz, ms) |
| | `rastgele()` | `RASTGELE` — 16-bit rastgele sayı |
| | `zaman()` | `ZAMAN_OKU` — Geçen milisaniye |
| | `sinus(aci)` | `SINUS` — `0..255` açısı için `-100..+100` sinüs (`aci + 64` = kosinüs!) |
| | `mutlak(x)` | `MUTLAK` — İşaretli mutlak değer |
| **Sistem** | `dur()` | `DUR` — İşlemciyi durdurur |

---

## 5. Derleme Sırasında 64 KB RAM Haritası

Derleyici SIFIR-16 v3 işlemcisinin içinde çalışırken 65.536 çekmecelik RAM'i sıfır çakışmayla şöyle paylaşır:

| Çekmece Aralığı (Ondalık) | Hex Adres | Boyut | Görevi |
|---|---|---|---|
| `0` .. `14079` | `0x0000` .. `0x36FF` | ~14 KB | Çalışan derleyicinin makine kodu (`B0` / `B1` / `B2`) |
| `14080` .. `18687` | `0x3700` .. `0x48FF` | 4,5 KB | Derleyicinin kendi değişkenleri ve sembol tabloları |
| `18688` .. `32767` | `0x4900` .. `0x7FFF` | ~14 KB | **Çıktı Tamponu** — Derleyicinin ürettiği yeni makine kodu |
| `32768` .. `33791` | `0x8000` .. `0x83FF` | 1 KB | VRAM (128×64 Ekran) |
| `36606` .. `36615` | `0x8EFE` .. `0x8F07` | 10 B | FP yedeği (`0x8EFE`) + **Posta Kutusu** (boyut, hata, satır, sembol) |
| `36864` | `0x9000` | 1 B | Klavye çekmecesi |
| `37120` .. `61439` | `0x9100` .. `0xEFFF` | ~24 KB | **Kaynak Tamponu** — Derlenecek `.bir` dosyasının ASCII metni |
| `61440` .. `65520` | `0xF000` .. `0xFFF0` | 4 KB | Donanım Yığını (`SP`) |

> Normal bir `.bir` programı çalıştırıldığında çıktı tamponuna gerek kalmadığı için programın `var`/`bayt`/`kelime` verileri `14080` .. `32767` arasında tam **18 KB** RAM kullanabilir!

---

## 6. Derleyici Hata Kodları

`.bir` dosyanızda bir sözdizimi hatası varsa derleyici anında satır numarasıyla raporlar:

| Kod | Anlamı |
|---|---|
| `#1` | Geçersiz veya beklenmeyen karakter |
| `#2` | Beklenmeyen token (sözdizimi hatası) |
| `#3` | Kapatılmamış metin (`"`) veya karakter (`'`) sabiti |
| `#4` | Sembol tablosu (maks 240) veya isim havuzu (2048 B) doldu |
| `#5` | Tanımsız değişken, sabit veya dizi |
| `#6` | Tanımsız fonksiyon çağrıldı |
| `#7` | `is ana()` fonksiyonu bulunamadı |
| `#8` | `kir` veya `devam` döngü (`iken`) dışında kullanıldı |
| `#9` | Üretilen makine kodu `14.080` bayt (`0x3700`) sınırını aştı |
| `#10` | İleri çağrı veya döngü yama tablosu doldu |
| `#11` | Atama yalnızca `var` veya dizi elemanına yapılabilir |
| `#12` | Sabit değer (sayı veya `sabit` adı) bekleniyordu |
| `#13` | Fonksiyon yerel değişken/parametre limiti (16) aşıldı |
| `#14` | Aynı isim daha önce tanımlanmış |
