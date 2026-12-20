# SIFIR-16 v3 Başucu Sözlüğü — 64 Komutlu Tam Donanım El Kitabı

Bu el kitabı, sıfırdan icat ettiğimiz **SIFIR-16 v3** bilgisayarının eksiksiz referansıdır.

---

## 1. Makine Kimlik Kartı (`SIFIR-16 v3`)

| Özellik | Değer | Açıklama |
|---|---|---|
| **Mimari** | **16-bit** | 4 genel cep (`R0..R3`), `PC`, `SP` — her biri 16 bit (2 bayt) |
| **Bayraklar (Flags)** | **`Z`** (Sıfır/Eşit), **`C`** (Küçük/Borç/Taşma) | Karşılaştırma ve matematik komutları günceller |
| **Komut Sayısı** | **Tam 64 komut (`0` .. `63`)** | 2-bit koşul önekiyle **64 × 4 = 256 davranış!** |
| **Bellek (RAM)** | **65.536 çekmece (64 KB)** | Çekmece `0` .. `65.535` (her çekmece 1 bayt) |
| **Ekran (GPU)** | **128 × 64 piksel, 60 FPS Çift Tamponlu** | Piksel, Bresenham çizgi, kutu, VSYNC (`KARE_BEKLE`) |
| **Çevre Birimleri** | Klavye (olay + anlık basılı), Ses, RNG, Saat, DMA, Sinüs | Tamamen donanım destekli |

---

## 2. İki Büyük Mimari Tasarımımız (Bayt Anatomisi)

### 1. Bayt: `[KK][CCCCCC]` — 64 Komut + ARM-Tarzı 2-Bit Koşul Öneki!
Komut sayısını **64'le sınırladığımız** için (`00_0000` .. `11_1111`), ilk baytın boşta kalan **en soldaki 2 bitine** muhteşem bir görev verdik — **Koşullu Çalıştırma (ARM Predication)!**

```text
[KK]  [CCCCCC]
 │     └── Son 6 bit (0..63): 64 komuttan hangisi?
 └──────── İlk 2 bit (Şart Öneki): Bu komut NE ZAMAN çalışsın?
             00 = Her zaman (normal)
             01 = ?ESIT  -> Sadece Z == 1 ise çalış! (yoksa atla)
             10 = ?DEGIL -> Sadece Z == 0 ise çalış! (yoksa atla)
             11 = ?KUCUK -> Sadece C == 1 ise çalış! (yoksa atla)
```

**Ne kazandırır?** Tek satırda dallanmasız `if` yazabilirsin — **tüm 64 komutla çalışır!**
```asm
KARSILASTIR R0, R1
?ESIT   ARTIR R2, 1       ; Sadece R0 == R1 ise R2'yi +1 artır
?DEGIL  AZALT R2, 1       ; Sadece R0 != R1 ise R2'yi -1 azalt
?KUCUK  DON               ; Sadece R0 < R1 ise fonksiyondan dön!
```

### 2. Bayt (Tasarım B): `[R1:2][R2:2][R3:2][00]` — 3 Cebe Kadar Tek Bayt!
Ceplerin 2-bit kodları (`00=R0`, `01=R1`, `10=R2`, `11=R3`) tek 1 bayta 3 koltuk halinde paketlenir:
- `YAZ R2, R0` → `[00_000010]` `[10_00_00_00]` (**2 bayt!**)
- `TOPLA3 R3, R1, R2` → `[00_101110]` `[11_01_10_00]` (**3 cep tek 2 baytta!**)

---

## 3. 64 KB Bellek Haritası

| Onluk Adres | 16-bit İkili | Hex | Boyut | Bölge |
|---|---|---|---|---|
| `0` – `32.767` | `00000000_00000000` – `01111111_11111111` | `0x0000` – `0x7FFF` | 32 KB | **Program + Veri RAM** (kodlar, font, oyun dizileri, değişkenler) |
| **`32.768` – `33.791`** | `10000000_00000000` – `10000011_11111111` | `0x8000` – `0x83FF` | **1 KB** | **Ekran Belleği (VRAM)** — `128 × 64` piksel (`1 bit = 1 piksel`) |
| `33.792` – `36.863` | `10000100_00000000` – `10001111_11111111` | `0x8400` – `0x8FFF` | 3 KB | *Boş genişleme alanı* |
| **`36.864`** | `10010000_00000000` | `0x9000` | **1 B** | **Klavye Çekmecesi** (son basılan tuşun SIFIR-KOD'u) |
| `36.865` – `61.439` | `10010000_00000001` – `11101111_11111111` | `0x9001` – `0xEFFF` | ~24 KB | *Boş genişleme alanı* |
| **`61.440` – `65.520`** | `11110000_00000000` – `11111111_11110000` | `0xF000` – `0xFFF0` | **~4 KB** | **Yığın (Stack)** — `65.520`'den aşağı büyür (`CAGIR`/`DON`/`YIGINA_AT`) |

---

## 4. Tam 64 Komutluk İşlemci Sözlüğü (8 Grup × 8 Komut)

> **Altın Kural (`OKU` / `YAZ`):** Sağdaki cep her zaman **ADRES**, soldaki cep her zaman **VERİ**!
> `OKU R1, R2` → `R1 ← RAM[R2]` · `YAZ R1, R2` → `R1 → RAM[R2]`

### Grup 0 (`0` – `7`): Temel Sistem, Yükleme ve Bellek
| # | 6-bit | Komut | Bayt | Assembly Örneği | Ne Yapar? |
|---|---|---|---|---|---|
| `0` | `000000` | **`DUR`** | 1 | `DUR` | İşlemciyi durdurur (HALT) |
| `1` | `000001` | **`YUKLE`** | 4 | `YUKLE R0, 32768` | `R0`'a 16-bit sayı (negatif olabilir) veya etiket yükler |
| `2` | `000010` | **`YAZ`** | 2 | `YAZ R2, R0` | `R2`'nin alt 8 bitini `RAM[R0]` çekmecesine yazar |
| `3` | `000011` | **`TOPLA`** | 2 | `TOPLA R0, R1` | `R0 = R0 + R1` (`Z`, `C` günceller) |
| `4` | `000100` | **`OKU`** | 2 | `OKU R2, R1` | `RAM[R1]` çekmecesindeki 8 biti `R2`'ye okur (`Z`) |
| `5` | `000101` | **`ARTIR`** | 3 | `ARTIR R0, 16` | `R0 = R0 + 16` (8-bit sabit `0..255`, `Z`, `C`) |
| `6` | `000110` | **`AZALT`** | 3 | `AZALT R3, 1` | `R3 = R3 - 1` (8-bit sabit `0..255`, `Z`, `C`) |
| `7` | `000111` | **`ATLA_SD`** | 4 | `ATLA_SD R3, DONGU` | `R3 != 0` ise `DONGU`'ya zıplar |

### Grup 1 (`8` – `15`): Akış Kontrolü ve Fonksiyonlar
| # | 6-bit | Komut | Bayt | Assembly Örneği | Ne Yapar? |
|---|---|---|---|---|---|
| `8` | `001000` | **`CAGIR`** | 3 | `CAGIR HARF_CIZ` | Geri dönüş adresini yığına atıp fonksiyona gider |
| `9` | `001001` | **`DON`** | 1 | `DON` | Yığından geri dönüş adresini alıp kaldığı yere döner |
| `10` | `001010` | **`ATLA_S`** | 4 | `ATLA_S R2, BEKLE` | `R2 == 0` ise `BEKLE`'ye zıplar |
| `11` | `001011` | **`ESITSE_ATLA`** | 5 | `ESITSE_ATLA R2, 8, TUS_H` | `R2 == 8` ise `TUS_H`'ye zıplar (`R2` değişmez) |
| `12` | `001100` | **`ATLA`** | 3 | `ATLA MENU_DONGU` | Koşulsuz olarak etikete zıplar |
| `13` | `001101` | **`BOS`** | 1 | `BOS` | Hiçbir şey yapmaz (NOP — zamanlama/hizalama) |
| `14` | `001110` | **`ATLA_REG`** | 2 | `ATLA_REG R3` | `PC = R3` (dolaylı zıplama / atlama tablosu!) |
| `15` | `001111` | **`CAGIR_REG`** | 2 | `CAGIR_REG R3` | `R3`'teki adresteki fonksiyonu çağırır (fonksiyon işaretçisi!) |

### Grup 2 (`16` – `23`): Yazmaç, 16-Bit Bellek ve Yığın
| # | 6-bit | Komut | Bayt | Assembly Örneği | Ne Yapar? |
|---|---|---|---|---|---|
| `16` | `010000` | **`KOPYALA`** | 2 | `KOPYALA R1, R0` | `R1 = R0` (`Z`) |
| `17` | `010001` | **`TAKAS`** | 2 | `TAKAS R0, R1` | `R0` ile `R1`'i tek hamlede yer değiştirir |
| `18` | `010010` | **`OKU16`** | 2 | `OKU16 R0, R1` | `RAM[R1..R1+1]` 16-bit Big-Endian sayıyı `R0`'a okur |
| `19` | `010011` | **`YAZ16`** | 2 | `YAZ16 R0, R1` | `R0`'daki 16-bit sayıyı `RAM[R1..R1+1]`'e yazar |
| `20` | `010100` | **`YIGINA_AT`** | 2 | `YIGINA_AT R2` | `R2`'yi (16-bit) yığına geçici saklar (`PUSH`) |
| `21` | `010101` | **`YIGINDAN_AL`** | 2 | `YIGINDAN_AL R2` | Yığından son 16-bit değeri `R2`'ye geri alır (`POP`) |
| `22` | `010110` | **`SP_OKU`** | 2 | `SP_OKU R0` | Yığın göstergesini (`SP`) `R0`'a okur |
| `23` | `010111` | **`SP_YAZ`** | 2 | `SP_YAZ R0` | Yığın göstergesini (`SP`) `R0` yapar |

### Grup 3 (`24` – `31`): Tam Aritmetik (ALU) ve Karşılaştırma
| # | 6-bit | Komut | Bayt | Assembly Örneği | Ne Yapar? |
|---|---|---|---|---|---|
| `24` | `011000` | **`CIKAR`** | 2 | `CIKAR R0, R1` | `R0 = R0 - R1` (`Z`, `C = R0 < R1`) |
| `25` | `011001` | **`CARP`** | 2 | `CARP R0, R1` | `R0 = R0 * R1` (işaretli 16-bit çarpma) |
| `26` | `011010` | **`BOL`** | 2 | `BOL R0, R1` | `R0 = R0 / R1` (işaretli 16-bit bölme; 0'a bölme güvenli `0`) |
| `27` | `011011` | **`MOD`** | 2 | `MOD R0, R1` | `R0 = R0 % R1` (işaretsiz kalan — rastgele/sarma için) |
| `28` | `011100` | **`KARSILASTIR`** | 2 | `KARSILASTIR R0, R1` | `R0` ile `R1`'i kıyaslar (`Z`: eşit, `C`: `R0 < R1`, cepler bozulmaz!) |
| `29` | `011101` | **`KARSILASTIR_S`** | 3 | `KARSILASTIR_S R0, 30` | `R0` ile 8-bit sabiti kıyaslar (`Z`, `C`) |
| `30` | `011110` | **`NEGATIF`** | 2 | `NEGATIF R0` | `R0 = -R0` (işaret tersi, ör. hız yönü çevirmek!) |
| `31` | `011111` | **`MUTLAK`** | 2 | `MUTLAK R0` | `R0 = |R0|` (işaretli mutlak değer) |

### Grup 4 (`32` – `39`): Bit Düzeyi Mantık ve Kaydırma
| # | 6-bit | Komut | Bayt | Assembly Örneği | Ne Yapar? |
|---|---|---|---|---|---|
| `32` | `100000` | **`VE`** | 2 | `VE R0, R1` | `R0 = R0 & R1` (Bitwise AND — maskeleme) |
| `33` | `100001` | **`VEYA`** | 2 | `VEYA R0, R1` | `R0 = R0 | R1` (Bitwise OR) |
| `34` | `100010` | **`OZEL_VEYA`** | 2 | `OZEL_VEYA R0, R1` | `R0 = R0 ^ R1` (Bitwise XOR) |
| `35` | `100011` | **`DEGIL`** | 2 | `DEGIL R0` | `R0 = !R0` (tüm 16 biti tersine çevirir) |
| `36` | `100100` | **`SOLA_KAYDIR`** | 3 | `SOLA_KAYDIR R0, 2` | `R0 = R0 << 2` (hızlı $2^n$ ile çarpma!) |
| `37` | `100101` | **`SAGA_KAYDIR`** | 3 | `SAGA_KAYDIR R0, 3` | `R0 = R0 >> 3` (hızlı $2^n$'e bölme!) |
| `38` | `100110` | **`BIT_AC`** | 2 | `BIT_AC R0, R1` | `R0`'ın `R1`. bitini `1` yapar |
| `39` | `100111` | **`BIT_TEST`** | 2 | `BIT_TEST R2, R3` | `R2`'nin `R3`. biti `0` ise `Z=1`, `1` ise `Z=0` yapar |

### Grup 5 (`40` – `47`): Bayraklı Dallanma, Ofsetli Bellek ve 3-Cepli ALU
| # | 6-bit | Komut | Bayt | Assembly Örneği | Ne Yapar? |
|---|---|---|---|---|---|
| `40` | `101000` | **`ATLA_ESIT`** | 3 | `ATLA_ESIT ESIT_YER` | `Z == 1` ise zıplar |
| `41` | `101001` | **`ATLA_DEGIL`** | 3 | `ATLA_DEGIL FARKLI` | `Z == 0` ise zıplar |
| `42` | `101010` | **`ATLA_KUCUK`** | 3 | `ATLA_KUCUK KUCUK` | `C == 1` (`<`) ise zıplar |
| `43` | `101011` | **`ATLA_BUYUK`** | 3 | `ATLA_BUYUK BUYUK` | `C == 0 && Z == 0` (`>`) ise zıplar |
| `44` | `101100` | **`OKU_OFSET`** | 3 | `OKU_OFSET R2, R1, 4` | `R2 = RAM[R1 + 4]` (dizi/struct alanı okuma) |
| `45` | `101101` | **`YAZ_OFSET`** | 3 | `YAZ_OFSET R0, R1, 4` | `RAM[R1 + 4] = R0` (dizi/struct alanı yazma) |
| `46` | `101110` | **`TOPLA3`** | 2 | `TOPLA3 R1, R2, R0` | `R1 = R2 + R0` (**3 cep tek 2 baytta — kaynaklar bozulmaz!**) |
| `47` | `101111` | **`CIKAR3`** | 2 | `CIKAR3 R1, R2, R0` | `R1 = R2 - R0` (**3 cep tek 2 baytta!**) |

### Grup 6 (`48` – `55`): Donanım Grafik Hızlandırıcı (128×64 GPU)
| # | 6-bit | Komut | Bayt | Assembly Örneği | Ne Yapar? |
|---|---|---|---|---|---|
| `48` | `110000` | **`EKRAN_SIL`** | 1 | `EKRAN_SIL` | Tüm 128×64 VRAM'i anında `0` (simsiyah) yapar |
| `49` | `110001` | **`PIKSEL_YAK`** | 2 | `PIKSEL_YAK R0, R1` | `(x=R0, y=R1)` noktasındaki tek pikseli yakar |
| `50` | `110010` | **`PIKSEL_SONDUR`** | 2 | `PIKSEL_SONDUR R0, R1` | `(x=R0, y=R1)` noktasındaki tek pikseli söndürür |
| `51` | `110011` | **`PIKSEL_OKU`** | 2 | `PIKSEL_OKU R0, R1, R2` | `(x=R1, y=R2)` yanık mı (`1`/`0`) → `R0` (**3 cep, 2 bayt!**) |
| `52` | `110100` | **`CIZGI_CIZ`** | 1 | `CIZGI_CIZ` | Bresenham düz çizgi: `(R0, R1)` → `(R2, R3)` |
| `53` | `110101` | **`KUTU_CIZ`** | 1 | `KUTU_CIZ` | İçi boş dikdörtgen çerçeve: `(x=R0, y=R1, g=R2, y=R3)` |
| `54` | `110110` | **`KUTU_DOLDUR`** | 1 | `KUTU_DOLDUR` | İçi dolu dikdörtgen: `(x=R0, y=R1, g=R2, y=R3)` |
| `55` | `110111` | **`KARE_BEKLE`** | 1 | `KARE_BEKLE` | **VSYNC:** Bir sonraki 60 FPS kareyi (16 ms) bekler |

### Grup 7 (`56` – `63`): Çevre Birimleri, DMA, Çift Tampon ve Trigonometri
| # | 6-bit | Komut | Bayt | Assembly Örneği | Ne Yapar? |
|---|---|---|---|---|---|
| `56` | `111000` | **`RASTGELE`** | 2 | `RASTGELE R0` | Donanım RNG: `R0`'a rastgele 16-bit sayı koyar |
| `57` | `111001` | **`ZAMAN_OKU`** | 2 | `ZAMAN_OKU R0` | Açılıştan beri geçen milisaniye → `R0` |
| `58` | `111010` | **`TUS_DURUMU`** | 3 | `TUS_DURUMU R0, 33` | `33` (SOL ok) şu an basılı mı? (`1`/`0` → `R0` ve `Z`) |
| `59` | `111011` | **`SES_CAL`** | 2 | `SES_CAL R0, R1` | Asenkron retro ses çalar: `R0` Hz, `R1` ms |
| `60` | `111100` | **`BLOK_KOPYALA`** | 1 | `BLOK_KOPYALA` | **DMA:** `R1`'den `R0`'a `R2` bayt kopyalar |
| `61` | `111101` | **`BLOK_DOLDUR`** | 1 | `BLOK_DOLDUR` | **DMA:** `R0`'dan başlayıp `R2` baytı `R1` (8-bit) ile doldurur |
| `62` | `111110` | **`EKRAN_GUNCELLE`** | 1 | `EKRAN_GUNCELLE` | **Çift Tampon Flip:** Arka kareyi titremesiz ekrana yansıtır |
| `63` | `111111` | **`SINUS`** | 2 | `SINUS R0, R1` | `R0 = sin(R1 & 255) * 100` (`-100..+100`; Kosinüs = `R1 + 64`!) |

---

## 5. Assembler (`.sifir`) Direktifleri ve Sayı Biçimleri

| Direktif | Örnek | Ne Yapar? |
|---|---|---|
| `BAYT` | `BAYT 1100_1100b, 0` | 8-bit ham baytlar yazar |
| `KELIME` | `KELIME -30, 30, HARF_A` | 16-bit Big-Endian sayılar veya etiket adresleri yazar |
| `BOSLUK` | `BOSLUK 448` | RAM'de `448` adet `0` baytı (dizi/tampon) ayırır |
| `METIN` | `METIN "SIFIR-OS 1.0"` | SIFIR-KOD karakter dizisi yazar, sonuna otomatik `0` koyar |
| `@adres` | `@32768` | Yazma kafasını o çekmeceye taşır |
| `ETIKET:` | `DONGU:` | O çekmece numarasına isim verir |

Sayı yazımları: Onluk (`16`, `-30`), İkili (`0b1100_1100` veya `1100_1100b`), Hex (`0x8000`).

---

## 6. Genişletilmiş SIFIR-KOD Klavye ve Karakter Tablosu

- `0`: Tuş yok / Metin sonu
- **`1` .. `26`**: `A` .. `Z` (`ı`/`İ` = `9`)
- **`27`**: `BOŞLUK` · **`28`**: `SİL (Backspace)` · **`29`**: `ENTER` · **`30`**: `!`
- **`31`**: `YUKARI OK` · **`32`**: `AŞAĞI OK` · **`33`**: `SOL OK` · **`34`**: `SAĞ OK`
- **`35`**: `-` · **`36`**: `:` · **`37`**: `.` *(Metin çizimi için)*
- **`40` .. `49`**: Rakamlar **`0` .. `9`** (`0=40, 1=41, 2=42, 3=43, 4=44, ..., 9=49`)

> **Unutma:** `SİL` (`28`) ve `ENTER` (`29`) işlemci komutu değildir — yazılımın okuduğu tuş kodlarıdır!

---

## 7. Çalıştırma Komutları

```powershell
# SIFIR-OS v1.0 Vitrini (3D Küp + Yılan + Tuğla Kırma + Yaşam Oyunu — 60 FPS!):
cargo run --release -- --run programs/10_sifir_os_vitrini.sifir

# Mini Yazı Editörü (8 satır + Backspace + Enter):
cargo run -- --run programs/09_mini_editor.sifir

# Saf 0/1 makine kodunu ([KK_CCCCCC] biçiminde!) gör:
cargo run -- --asm programs/07_asm_hi.sifir

# Pencere açmadan N kare çalıştırıp 128x64 ekranı terminalde gör:
cargo run --release -- --tus 41 --kare 14 programs/10_sifir_os_vitrini.sifir

# Tüm birim ve entegrasyon testleri:
cargo test --release
```

Pencere tuşları: **`F5`** Başlat/Duraklat · **`F6`** Tek Adım · **`F9`** Yeniden Derle & Başa Sar · **`ESC`** Kapat.
