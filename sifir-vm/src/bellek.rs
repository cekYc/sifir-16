//! SIFIR-16 v3 Bellek ve Donanim Modulu
//!
//! Bellek Haritasi (64 KB = Cekmece 0 .. 65.535):
//! - 0     .. 32767 (32 KB) : Program + Veri RAM
//! - 32768 .. 33791 (1 KB)  : Ekran Bellegi (VRAM) — 128 x 64 piksel (1 bit = 1 piksel)
//! - 36864          (1 B)   : Klavye Cekmecesi (son basilan tusun SIFIR-KOD'u)
//! - 61440 .. 65520 (~4 KB) : Yigin (Stack / Not Defteri)
//!
//! v3 Donanim Yetenekleri:
//! - Cift Tamponlu Ekran (Double Buffering): `EKRAN_GUNCELLE` cagrildiginda titremesiz 60 FPS!
//! - Donanim Grafik Yardimcilari: piksel yak/sondur/oku, Bresenham cizgi, kutu, dolu kutu
//! - Gercek Zamanli Basili Tus Tablosu (`TUS_DURUMU` icin)
//! - Donanim Rastgele Sayi Ureteci (xorshift16) + Milisaniye Saati + Ses Cipi

use std::time::Instant;

use crate::ses::SesCipi;

pub const RAM_BOYUTU: usize = 65_536;

pub const EKRAN_GENISLIK: usize = 128;
pub const EKRAN_YUKSEKLIK: usize = 64;
pub const EKRAN_SATIR_BAYT: usize = EKRAN_GENISLIK / 8; // 16 bayt

pub const VRAM_BASLANGIC: u16 = 0x8000; // 32768
pub const VRAM_BOYUT: usize = EKRAN_SATIR_BAYT * EKRAN_YUKSEKLIK; // 1024 bayt
pub const VRAM_BITIS: u16 = VRAM_BASLANGIC + (VRAM_BOYUT as u16) - 1; // 33791

/// Klavye Donanim Cekmecesi (Memory-Mapped I/O): 0x9000 = 36864
pub const KLAVYE_ADRES: u16 = 36_864;

pub const TUS_TABLO_BOYUT: usize = 64;

pub struct Bellek {
    ram: Box<[u8; RAM_BOYUTU]>,
    /// Cift tampon modu aciksa Win32 penceresi bu tamamlanmis kareyi gosterir.
    ekran_on_tampon: Box<[u8; VRAM_BOYUT]>,
    pub cift_tampon_aktif: bool,
    /// Gercek zamanli basili tus durumu (`TUS_DURUMU` komutu buradan okur).
    tus_basili: [bool; TUS_TABLO_BOYUT],
    /// Donanim RNG tohumu (xorshift16).
    rng_durum: u16,
    /// Makinenin acilis zamani (`ZAMAN_OKU` komutu icin).
    baslangic_zamani: Instant,
    /// Asenkron donanim ses cipi (`SES_CAL` komutu icin).
    ses: SesCipi,
}

impl Bellek {
    /// Tamamen 0'larla dolu yeni bir 64 KB bellek (sessiz / test varsayilani) olusturur.
    #[allow(dead_code)]
    pub fn yeni() -> Self {
        Self::yeni_secenekli(false)
    }

    /// Gercek pencere modu icin (ses acik) veya headless/test icin bellek olusturur.
    pub fn yeni_secenekli(ses_aktif: bool) -> Self {
        Self {
            ram: Box::new([0u8; RAM_BOYUTU]),
            ekran_on_tampon: Box::new([0u8; VRAM_BOYUT]),
            cift_tampon_aktif: false,
            tus_basili: [false; TUS_TABLO_BOYUT],
            rng_durum: 0xACE1,
            baslangic_zamani: Instant::now(),
            ses: if ses_aktif {
                SesCipi::aktif()
            } else {
                SesCipi::sessiz()
            },
        }
    }

    /// Tum bellegi, on tamponu ve klavye durumunu sifirlar.
    pub fn sifirla(&mut self) {
        self.ram.fill(0);
        self.ekran_on_tampon.fill(0);
        self.cift_tampon_aktif = false;
        self.tus_basili = [false; TUS_TABLO_BOYUT];
        self.rng_durum = 0xACE1;
        self.baslangic_zamani = Instant::now();
    }

    #[inline]
    pub fn oku_bayt(&self, adres: u16) -> u8 {
        self.ram[adres as usize]
    }

    #[inline]
    pub fn yaz_bayt(&mut self, adres: u16, deger: u8) {
        self.ram[adres as usize] = deger;
    }

    /// 16-bit Big-Endian okuma (once ust bayt, sonra alt bayt).
    #[inline]
    pub fn oku_u16(&self, adres: u16) -> u16 {
        let ust = self.oku_bayt(adres) as u16;
        let alt = self.oku_bayt(adres.wrapping_add(1)) as u16;
        (ust << 8) | alt
    }

    /// 16-bit Big-Endian yazma (once ust bayt, sonra alt bayt).
    #[inline]
    pub fn yaz_u16(&mut self, adres: u16, deger: u16) {
        self.yaz_bayt(adres, (deger >> 8) as u8);
        self.yaz_bayt(adres.wrapping_add(1), (deger & 0xFF) as u8);
    }

    /// Cift tamponu gunceller: VRAM'deki arka kareyi ekranda gorunen on tampona kopyalar.
    pub fn ekran_tampon_cevir(&mut self) {
        let bas = VRAM_BASLANGIC as usize;
        self.ekran_on_tampon
            .copy_from_slice(&self.ram[bas..bas + VRAM_BOYUT]);
        self.cift_tampon_aktif = true;
    }

    /// Tum VRAM'i (1024 bayt) tek hamlede 0 yapar.
    pub fn ekran_sil(&mut self) {
        let bas = VRAM_BASLANGIC as usize;
        self.ram[bas..bas + VRAM_BOYUT].fill(0);
    }

    /// VRAM'deki (x, y) pikselini okur (CPU `PIKSEL_OKU` ve testler icin).
    pub fn piksel_oku(&self, x: usize, y: usize) -> bool {
        if x >= EKRAN_GENISLIK || y >= EKRAN_YUKSEKLIK {
            return false;
        }
        let ofset = y * EKRAN_SATIR_BAYT + (x / 8);
        let bit_sirasi = 7 - (x % 8);
        let bayt = self.ram[(VRAM_BASLANGIC as usize) + ofset];
        ((bayt >> bit_sirasi) & 1) == 1
    }

    /// Ekranda gosterilecek (cift tampon aktifse on tampon, degilse canli VRAM) pikseli okur.
    pub fn gorunen_piksel_oku(&self, x: usize, y: usize) -> bool {
        if x >= EKRAN_GENISLIK || y >= EKRAN_YUKSEKLIK {
            return false;
        }
        let ofset = y * EKRAN_SATIR_BAYT + (x / 8);
        let bit_sirasi = 7 - (x % 8);
        let bayt = if self.cift_tampon_aktif {
            self.ekran_on_tampon[ofset]
        } else {
            self.ram[(VRAM_BASLANGIC as usize) + ofset]
        };
        ((bayt >> bit_sirasi) & 1) == 1
    }

    /// VRAM'de (x, y) pikselini yakar (`true`) veya sondurur (`false`).
    pub fn piksel_yaz(&mut self, x: i32, y: i32, yanik: bool) {
        if x < 0 || y < 0 || x >= (EKRAN_GENISLIK as i32) || y >= (EKRAN_YUKSEKLIK as i32) {
            return;
        }
        let ux = x as usize;
        let uy = y as usize;
        let adres = (VRAM_BASLANGIC as usize) + uy * EKRAN_SATIR_BAYT + (ux / 8);
        let maske = 1u8 << (7 - (ux % 8));
        if yanik {
            self.ram[adres] |= maske;
        } else {
            self.ram[adres] &= !maske;
        }
    }

    /// Bresenham algoritmasi ile (x0, y0) -> (x1, y1) arasina kusursuz cizgi cizer.
    pub fn cizgi_ciz(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut hata = dx + dy;

        for _ in 0..256 {
            self.piksel_yaz(x0, y0, true);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * hata;
            if e2 >= dy {
                hata += dy;
                x0 += sx;
            }
            if e2 <= dx {
                hata += dx;
                y0 += sy;
            }
        }
    }

    /// (x, y) kosesinden (g, y_boy) boyutunda ici bos dikdortgen cerceve cizer.
    pub fn kutu_ciz(&mut self, x: i32, y: i32, genislik: i32, yukseklik: i32) {
        if genislik <= 0 || yukseklik <= 0 {
            return;
        }
        let x2 = x + genislik - 1;
        let y2 = y + yukseklik - 1;
        for px in x..=x2 {
            self.piksel_yaz(px, y, true);
            self.piksel_yaz(px, y2, true);
        }
        for py in y..=y2 {
            self.piksel_yaz(x, py, true);
            self.piksel_yaz(x2, py, true);
        }
    }

    /// (x, y) kosesinden (g, y_boy) boyutunda ici dolu dikdortgen cizer.
    pub fn kutu_doldur(&mut self, x: i32, y: i32, genislik: i32, yukseklik: i32) {
        if genislik <= 0 || yukseklik <= 0 {
            return;
        }
        for py in y..(y + yukseklik) {
            for px in x..(x + genislik) {
                self.piksel_yaz(px, py, true);
            }
        }
    }

    /// Gercek zamanli tus basili durumunu gunceller.
    pub fn tus_durumu_ayarla(&mut self, kod: u8, basili: bool) {
        if (kod as usize) < TUS_TABLO_BOYUT {
            self.tus_basili[kod as usize] = basili;
        }
    }

    pub fn tum_tuslari_birak(&mut self) {
        self.tus_basili = [false; TUS_TABLO_BOYUT];
    }

    pub fn tus_basili_mi(&self, kod: u8) -> bool {
        if (kod as usize) < TUS_TABLO_BOYUT {
            self.tus_basili[kod as usize]
        } else {
            false
        }
    }

    /// Donanim rastgele 16-bit sayi uretir (xorshift16 + zaman karistirmasi).
    pub fn rastgele_u16(&mut self) -> u16 {
        let mut x = self.rng_durum;
        if x == 0 {
            x = 0xACE1;
        }
        x ^= x << 7;
        x ^= x >> 9;
        x ^= x << 8;
        self.rng_durum = x;
        x
    }

    /// Makine acilisindan beri gecen sureyi milisaniye cinsinden (mod 65536) verir.
    pub fn gecen_ms(&self) -> u16 {
        (self.baslangic_zamani.elapsed().as_millis() & 0xFFFF) as u16
    }

    /// Asenkron donanim sesi calar.
    pub fn ses_cal(&self, frekans_hz: u16, sure_ms: u16) {
        self.ses.cal(frekans_hz, sure_ms);
    }

    /// Ekranda su an kac adet pikselin 1 (yanik) oldugunu sayar.
    pub fn yanik_piksel_sayisi(&self) -> usize {
        if self.cift_tampon_aktif {
            self.ekran_on_tampon
                .iter()
                .map(|b| b.count_ones() as usize)
                .sum()
        } else {
            let bas = VRAM_BASLANGIC as usize;
            let son = bas + VRAM_BOYUT;
            self.ram[bas..son]
                .iter()
                .map(|b| b.count_ones() as usize)
                .sum()
        }
    }

    /// VRAM'de 0 olmayan (en az 1 yanik piksel iceren) adresleri ve bayt degerlerini listeler.
    pub fn aktif_vram_baytlari(&self) -> Vec<(u16, u8)> {
        let mut liste = Vec::new();
        for ofset in 0..VRAM_BOYUT {
            let adres = VRAM_BASLANGIC + (ofset as u16);
            let deger = if self.cift_tampon_aktif {
                self.ekran_on_tampon[ofset]
            } else {
                self.oku_bayt(adres)
            };
            if deger != 0 {
                liste.push((adres, deger));
            }
        }
        liste
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yeni_bellek_tamamen_sifir() {
        let b = Bellek::yeni();
        assert_eq!(b.yanik_piksel_sayisi(), 0);
        assert!(!b.piksel_oku(0, 0));
        assert!(!b.piksel_oku(64, 32));
    }

    #[test]
    fn vram_merkez_pikseli_dogru_eslesir() {
        let mut b = Bellek::yeni();
        b.yaz_bayt(0x8208, 0b1000_0000);
        assert!(b.piksel_oku(64, 32));
        assert!(!b.piksel_oku(65, 32));
        assert_eq!(b.yanik_piksel_sayisi(), 1);
    }

    #[test]
    fn vram_bir_bayt_sekiz_piksel_temsil_eder() {
        let mut b = Bellek::yeni();
        b.yaz_bayt(VRAM_BASLANGIC, 0b1010_0100);
        assert!(b.piksel_oku(0, 0));
        assert!(!b.piksel_oku(1, 0));
        assert!(b.piksel_oku(2, 0));
        assert!(b.piksel_oku(5, 0));
        assert_eq!(b.yanik_piksel_sayisi(), 3);
    }

    #[test]
    fn donanim_cizgi_kutu_ve_cift_tampon_calisir() {
        let mut b = Bellek::yeni();
        b.cizgi_ciz(0, 0, 10, 10);
        assert!(b.piksel_oku(0, 0));
        assert!(b.piksel_oku(5, 5));
        assert!(b.piksel_oku(10, 10));

        b.ekran_tampon_cevir();
        assert!(b.cift_tampon_aktif);
        b.ekran_sil();
        // Arka VRAM temizlendi ama on tampon hâlâ cizgiyi koruyor!
        assert!(!b.piksel_oku(5, 5));
        assert!(b.gorunen_piksel_oku(5, 5));
    }
}
