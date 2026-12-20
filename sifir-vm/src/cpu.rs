//! SIFIR-CPU v3.0 — 64 Komut + 2-Bit Kosul Oneki (ARM-Tarzi) + Tasarim B 3-Cep Paketleme
//!
//! 1. Baytin Anatomisi (8 bit):
//!   [KK] [CCCCCC]
//!    │    └── Son 6 bit (0..63): TAM 64 KOMUT! (00_0000 .. 11_1111)
//!    └─────── Ilk 2 bit (Kosullu Calistirma Oneki — ARM Predication!):
//!               00 = Her zaman calistir (varsayilan)
//!               01 = ?ESIT  (Sadece Z == 1 ise calistir!)
//!               10 = ?DEGIL (Sadece Z == 0 ise calistir!)
//!               11 = ?KUCUK (Sadece C == 1 ise calistir!)
//!
//! 2. Bayt (Tasarim B Paketli Yazmac Bayti):
//!   [R1: 2 bit] [R2: 2 bit] [R3: 2 bit] [00]
//!   Tek 1 bayta 3 cebe kadar sigar! (`TOPLA3`, `CIKAR3`, `PIKSEL_OKU` sadece 2 bayt!)

use crate::bellek::{Bellek, KLAVYE_ADRES, VRAM_BASLANGIC, VRAM_BITIS};

// ---- Grup 0 (0..7): Temel Sistem, Veri ve Bellek ----
pub const OP_DUR: u8 = 0;
pub const OP_YUKLE: u8 = 1;
pub const OP_YAZ: u8 = 2;
pub const OP_TOPLA: u8 = 3;
pub const OP_OKU: u8 = 4;
pub const OP_ARTIR: u8 = 5;
pub const OP_AZALT: u8 = 6;
pub const OP_ATLA_SD: u8 = 7;

// ---- Grup 1 (8..15): Akis Kontrolu, Fonksiyon, Karar ----
pub const OP_CAGIR: u8 = 8;
pub const OP_DON: u8 = 9;
pub const OP_ATLA_S: u8 = 10;
pub const OP_ESITSE_ATLA: u8 = 11;
pub const OP_ATLA: u8 = 12;
pub const OP_BOS: u8 = 13;
pub const OP_ATLA_REG: u8 = 14;
pub const OP_CAGIR_REG: u8 = 15;

// ---- Grup 2 (16..23): Yazmac, 16-Bit Bellek ve Yigin ----
pub const OP_KOPYALA: u8 = 16;
pub const OP_TAKAS: u8 = 17;
pub const OP_OKU16: u8 = 18;
pub const OP_YAZ16: u8 = 19;
pub const OP_YIGINA_AT: u8 = 20;
pub const OP_YIGINDAN_AL: u8 = 21;
pub const OP_SP_OKU: u8 = 22;
pub const OP_SP_YAZ: u8 = 23;

// ---- Grup 3 (24..31): Tam Aritmetik (ALU) ve Karsilastirma ----
pub const OP_CIKAR: u8 = 24;
pub const OP_CARP: u8 = 25;
pub const OP_BOL: u8 = 26;
pub const OP_MOD: u8 = 27;
pub const OP_KARSILASTIR: u8 = 28;
pub const OP_KARSILASTIR_S: u8 = 29;
pub const OP_NEGATIF: u8 = 30;
pub const OP_MUTLAK: u8 = 31;

// ---- Grup 4 (32..39): Bit Mantigi ve Kaydirma ----
pub const OP_VE: u8 = 32;
pub const OP_VEYA: u8 = 33;
pub const OP_OZEL_VEYA: u8 = 34;
pub const OP_DEGIL: u8 = 35;
pub const OP_SOLA_KAYDIR: u8 = 36;
pub const OP_SAGA_KAYDIR: u8 = 37;
pub const OP_BIT_AC: u8 = 38;
pub const OP_BIT_TEST: u8 = 39;

// ---- Grup 5 (40..47): Gelismis Dallanma, Ofsetli Bellek, 3-Cepli ALU ----
pub const OP_ATLA_ESIT: u8 = 40;
pub const OP_ATLA_DEGIL: u8 = 41;
pub const OP_ATLA_KUCUK: u8 = 42;
pub const OP_ATLA_BUYUK: u8 = 43;
pub const OP_OKU_OFSET: u8 = 44;
pub const OP_YAZ_OFSET: u8 = 45;
pub const OP_TOPLA3: u8 = 46;
pub const OP_CIKAR3: u8 = 47;

// ---- Grup 6 (48..55): Donanim Grafik Hizlandirici (GPU) ----
pub const OP_EKRAN_SIL: u8 = 48;
pub const OP_PIKSEL_YAK: u8 = 49;
pub const OP_PIKSEL_SONDUR: u8 = 50;
pub const OP_PIKSEL_OKU: u8 = 51;
pub const OP_CIZGI_CIZ: u8 = 52;
pub const OP_KUTU_CIZ: u8 = 53;
pub const OP_KUTU_DOLDUR: u8 = 54;
pub const OP_KARE_BEKLE: u8 = 55;

// ---- Grup 7 (56..63): Rastgele, Zaman, Klavye, Ses, DMA, Cift Tampon, Trigonometri ----
pub const OP_RASTGELE: u8 = 56;
pub const OP_ZAMAN_OKU: u8 = 57;
pub const OP_TUS_DURUMU: u8 = 58;
pub const OP_SES_CAL: u8 = 59;
pub const OP_BLOK_KOPYALA: u8 = 60;
pub const OP_BLOK_DOLDUR: u8 = 61;
pub const OP_EKRAN_GUNCELLE: u8 = 62;
pub const OP_SINUS: u8 = 63;

// ---- 2-Bit Kosul Onekleri (Opcode baytinin ust 2 biti: bit 7..6) ----
pub const KOSUL_HER_ZAMAN: u8 = 0b00;
pub const KOSUL_ESIT: u8 = 0b01; // Z == 1
pub const KOSUL_DEGIL: u8 = 0b10; // Z == 0
pub const KOSUL_KUCUK: u8 = 0b11; // C == 1

pub const YIGIN_BASLANGIC: u16 = 0xFFF0;
pub const YIGIN_ALT_SINIR: u16 = 0xF000;

/// 2-bit kosul onekini (0..3) ve 6-bit komut kodunu (0..63) tek 1 bayta paketler: [KK][CCCCCC]
#[inline]
pub fn komut_bayti_paketle(kosul: u8, komut: u8) -> u8 {
    ((kosul & 0b11) << 6) | (komut & 0b0011_1111)
}

/// 1. bayti [KK:2][CCCCCC:6] olarak ayirir.
#[inline]
pub fn komut_bayti_coz(bayt: u8) -> (u8, u8) {
    ((bayt >> 6) & 0b11, bayt & 0b0011_1111)
}

/// Tasarim B yazmac baytini 3 koltuga ayirir: [R1:2][R2:2][R3:2][00]
#[inline]
pub fn cep_bayti_coz3(bayt: u8) -> (usize, usize, usize) {
    let r1 = ((bayt >> 6) & 0b11) as usize;
    let r2 = ((bayt >> 4) & 0b11) as usize;
    let r3 = ((bayt >> 2) & 0b11) as usize;
    (r1, r2, r3)
}

/// 1, 2 veya 3 cebi (0..3) tek 8-bit Tasarim B yazmac baytina paketler.
#[inline]
pub fn cep_bayti_paketle3(r1: u8, r2: u8, r3: u8) -> u8 {
    ((r1 & 0b11) << 6) | ((r2 & 0b11) << 4) | ((r3 & 0b11) << 2)
}

/// 2 cebi paketleyen kisa yardimci (3. koltuk = 0).
#[inline]
pub fn cep_bayti_paketle(r1: u8, r2: u8) -> u8 {
    cep_bayti_paketle3(r1, r2, 0)
}

/// Her bir 6-bit komutun (0..63) ilk bayt haric kac ek parametre bayti okudugunu dondurur.
/// (Hem CPU'nun yanlis kosulda komutu atlamasi hem de Assembler'in boyut hesabi icin tek kaynak!)
#[inline]
pub fn ek_bayt_sayisi(komut: u8) -> usize {
    match komut {
        // 0 ek bayt (Toplam 1 bayt)
        OP_DUR
        | OP_DON
        | OP_BOS
        | OP_EKRAN_SIL
        | OP_CIZGI_CIZ
        | OP_KUTU_CIZ
        | OP_KUTU_DOLDUR
        | OP_KARE_BEKLE
        | OP_BLOK_KOPYALA
        | OP_BLOK_DOLDUR
        | OP_EKRAN_GUNCELLE => 0,

        // 1 ek bayt (Toplam 2 bayt — paketli yazmac bayti)
        OP_YAZ
        | OP_TOPLA
        | OP_OKU
        | OP_ATLA_REG
        | OP_CAGIR_REG
        | OP_KOPYALA
        | OP_TAKAS
        | OP_OKU16
        | OP_YAZ16
        | OP_YIGINA_AT
        | OP_YIGINDAN_AL
        | OP_SP_OKU
        | OP_SP_YAZ
        | OP_CIKAR
        | OP_CARP
        | OP_BOL
        | OP_MOD
        | OP_KARSILASTIR
        | OP_NEGATIF
        | OP_MUTLAK
        | OP_VE
        | OP_VEYA
        | OP_OZEL_VEYA
        | OP_DEGIL
        | OP_BIT_AC
        | OP_BIT_TEST
        | OP_TOPLA3
        | OP_CIKAR3
        | OP_PIKSEL_YAK
        | OP_PIKSEL_SONDUR
        | OP_PIKSEL_OKU
        | OP_RASTGELE
        | OP_ZAMAN_OKU
        | OP_SES_CAL
        | OP_SINUS => 1,

        // 2 ek bayt (Toplam 3 bayt — [reg][imm8] veya [adr16])
        OP_ARTIR
        | OP_AZALT
        | OP_CAGIR
        | OP_ATLA
        | OP_KARSILASTIR_S
        | OP_SOLA_KAYDIR
        | OP_SAGA_KAYDIR
        | OP_ATLA_ESIT
        | OP_ATLA_DEGIL
        | OP_ATLA_KUCUK
        | OP_ATLA_BUYUK
        | OP_OKU_OFSET
        | OP_YAZ_OFSET
        | OP_TUS_DURUMU => 2,

        // 3 ek bayt (Toplam 4 bayt — [reg][u16])
        OP_YUKLE | OP_ATLA_SD | OP_ATLA_S => 3,

        // 4 ek bayt (Toplam 5 bayt — [reg][imm8][adr16])
        OP_ESITSE_ATLA => 4,

        _ => 0,
    }
}

/// 0..255 acisi icin sabit noktali sinus (-100 .. +100). Kosinus = sinus(aci + 64)!
#[inline]
pub fn sinus_degeri(aci: u8) -> i16 {
    let radyan = (aci as f64) * std::f64::consts::TAU / 256.0;
    (radyan.sin() * 100.0).round() as i16
}

fn kosul_etiketi(kosul: u8) -> &'static str {
    match kosul {
        KOSUL_HER_ZAMAN => "",
        KOSUL_ESIT => "?ESIT ",
        KOSUL_DEGIL => "?DEGIL ",
        KOSUL_KUCUK => "?KUCUK ",
        _ => "",
    }
}

#[derive(Debug, Clone)]
pub struct AdimRaporu {
    pub adim_no: u64,
    pub komut_pc: u16,
    pub aciklama: String,
    pub durdu: bool,
    pub vram_degisti: bool,
    pub kare_bekle: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct HizliSonuc {
    pub durdu: bool,
    pub vram_degisti: bool,
    pub kare_bekle: bool,
}

#[derive(Debug, Clone)]
pub struct Cpu {
    pub regs: [u16; 4],
    pub pc: u16,
    pub sp: u16,
    /// Sifir / Esitlik bayragi (Z): son islem sonucu 0 veya karsilastirma esit ise true.
    pub bayrak_z: bool,
    /// Tasma / Borc / Kucukluk bayragi (C): cikarma/karsilastirmada R1 < R2 veya toplamada tasma.
    pub bayrak_c: bool,
    pub durdu: bool,
    pub adim_sayisi: u64,
}

impl Cpu {
    pub fn yeni() -> Self {
        Self {
            regs: [0; 4],
            pc: 0x0000,
            sp: YIGIN_BASLANGIC,
            bayrak_z: false,
            bayrak_c: false,
            durdu: false,
            adim_sayisi: 0,
        }
    }

    pub fn sifirla(&mut self) {
        self.regs = [0; 4];
        self.pc = 0x0000;
        self.sp = YIGIN_BASLANGIC;
        self.bayrak_z = false;
        self.bayrak_c = false;
        self.durdu = false;
        self.adim_sayisi = 0;
    }

    pub fn yigin_derinligi(&self) -> u16 {
        (YIGIN_BASLANGIC.saturating_sub(self.sp)) / 2
    }

    #[inline]
    fn bayt_getir(&mut self, bellek: &Bellek) -> u8 {
        let deger = bellek.oku_bayt(self.pc);
        self.pc = self.pc.wrapping_add(1);
        deger
    }

    #[inline]
    fn u16_getir(&mut self, bellek: &Bellek) -> u16 {
        let ust = self.bayt_getir(bellek) as u16;
        let alt = self.bayt_getir(bellek) as u16;
        (ust << 8) | alt
    }

    #[inline]
    fn kosul_saglandi(&self, kosul: u8) -> bool {
        match kosul {
            KOSUL_HER_ZAMAN => true,
            KOSUL_ESIT => self.bayrak_z,
            KOSUL_DEGIL => !self.bayrak_z,
            KOSUL_KUCUK => self.bayrak_c,
            _ => true,
        }
    }

    fn yigina_koy(&mut self, bellek: &mut Bellek, deger: u16) -> Result<(), String> {
        if self.sp < YIGIN_ALT_SINIR + 2 {
            self.durdu = true;
            return Err("Yigin (not defteri) doldu! Sonsuz ic ice CAGIR/YIGINA_AT olabilir.".to_string());
        }
        self.sp -= 2;
        bellek.yaz_u16(self.sp, deger);
        Ok(())
    }

    fn yigindan_al(&mut self, bellek: &Bellek) -> Result<u16, String> {
        if self.sp >= YIGIN_BASLANGIC {
            self.durdu = true;
            return Err("Yigin (not defteri) bos! CAGIR/YIGINA_AT yapmadan okunamaz.".to_string());
        }
        let deger = bellek.oku_u16(self.sp);
        self.sp += 2;
        Ok(deger)
    }

    /// 60 FPS oyun ve 3D grafik dongusu icin sifir String tahsisli ultra hizli adim!
    #[inline]
    pub fn hizli_adim(&mut self, bellek: &mut Bellek) -> Result<HizliSonuc, String> {
        let r = self.adim_ic(bellek, false)?;
        Ok(HizliSonuc {
            durdu: r.durdu,
            vram_degisti: r.vram_degisti,
            kare_bekle: r.kare_bekle,
        })
    }

    /// Tek 1 saat darbesi calistirir ve insan okunur Turkce aciklama raporu dondurur.
    pub fn tek_adim(&mut self, bellek: &mut Bellek) -> Result<AdimRaporu, String> {
        self.adim_ic(bellek, true)
    }

    fn adim_ic(&mut self, bellek: &mut Bellek, izle: bool) -> Result<AdimRaporu, String> {
        if self.durdu {
            return Ok(AdimRaporu {
                adim_no: self.adim_sayisi,
                komut_pc: self.pc,
                aciklama: if izle {
                    "Makine zaten DURDU (HALT).".to_string()
                } else {
                    String::new()
                },
                durdu: true,
                vram_degisti: false,
                kare_bekle: false,
            });
        }

        let komut_pc = self.pc;
        let ilk_bayt = self.bayt_getir(bellek);
        let (kosul, komut) = komut_bayti_coz(ilk_bayt);
        self.adim_sayisi += 1;

        // 2-Bit Kosul Oneki Kontrolu (ARM Predication!):
        // Kosul saglanmiyorsa parametre baytlarini temizce atla ve komutu calistirma!
        if !self.kosul_saglandi(kosul) {
            let atlanacak = ek_bayt_sayisi(komut) as u16;
            self.pc = self.pc.wrapping_add(atlanacak);
            return Ok(AdimRaporu {
                adim_no: self.adim_sayisi,
                komut_pc,
                aciklama: if izle {
                    format!(
                        "{:02b}_{:06b} -> {}(ATLANDI: Z={} C={})",
                        kosul,
                        komut,
                        kosul_etiketi(kosul),
                        self.bayrak_z as u8,
                        self.bayrak_c as u8
                    )
                } else {
                    String::new()
                },
                durdu: false,
                vram_degisti: false,
                kare_bekle: false,
            });
        }

        let mut vram_degisti = false;
        let mut kare_bekle = false;
        let mut aciklama = String::new();

        match komut {
            // ================= GRUP 0 (0..7) =================
            OP_DUR => {
                self.durdu = true;
                if izle {
                    aciklama = "DUR".to_string();
                }
            }
            OP_YUKLE => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let deger = self.u16_getir(bellek);
                self.regs[r] = deger;
                if izle {
                    aciklama = format!("YUKLE R{} <- {}", r, deger);
                }
            }
            OP_YAZ => {
                let (vr, ar, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let bayt = (self.regs[vr] & 0xFF) as u8;
                let adres = self.regs[ar];
                bellek.yaz_bayt(adres, bayt);
                if (VRAM_BASLANGIC..=VRAM_BITIS).contains(&adres) {
                    vram_degisti = true;
                }
                if izle {
                    let bolge = if adres == KLAVYE_ADRES {
                        "KLAVYE"
                    } else if (VRAM_BASLANGIC..=VRAM_BITIS).contains(&adres) {
                        "VRAM"
                    } else {
                        "RAM"
                    };
                    aciklama = format!("YAZ {}[{}] <- R{} ({:08b})", bolge, adres, vr, bayt);
                }
            }
            OP_TOPLA => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let (sonuc, tasti) = self.regs[r1].overflowing_add(self.regs[r2]);
                self.regs[r1] = sonuc;
                self.bayrak_z = sonuc == 0;
                self.bayrak_c = tasti;
                if izle {
                    aciklama = format!("TOPLA R{} <- {} (Z={} C={})", r1, sonuc, self.bayrak_z as u8, self.bayrak_c as u8);
                }
            }
            OP_OKU => {
                let (hr, ar, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let adres = self.regs[ar];
                let bayt = bellek.oku_bayt(adres);
                self.regs[hr] = bayt as u16;
                self.bayrak_z = bayt == 0;
                if izle {
                    aciklama = format!("OKU R{} <- RAM[{}] ({})", hr, adres, bayt);
                }
            }
            OP_ARTIR => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let miktar = self.bayt_getir(bellek) as u16;
                let (sonuc, tasti) = self.regs[r].overflowing_add(miktar);
                self.regs[r] = sonuc;
                self.bayrak_z = sonuc == 0;
                self.bayrak_c = tasti;
                if izle {
                    aciklama = format!("ARTIR R{}, {} -> {}", r, miktar, sonuc);
                }
            }
            OP_AZALT => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let miktar = self.bayt_getir(bellek) as u16;
                let (sonuc, borc) = self.regs[r].overflowing_sub(miktar);
                self.regs[r] = sonuc;
                self.bayrak_z = sonuc == 0;
                self.bayrak_c = borc;
                if izle {
                    aciklama = format!("AZALT R{}, {} -> {}", r, miktar, sonuc);
                }
            }
            OP_ATLA_SD => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let hedef = self.u16_getir(bellek);
                if self.regs[r] != 0 {
                    self.pc = hedef;
                }
                if izle {
                    aciklama = format!("ATLA_SD R{}={}, hedef={}", r, self.regs[r], hedef);
                }
            }

            // ================= GRUP 1 (8..15) =================
            OP_CAGIR => {
                let hedef = self.u16_getir(bellek);
                let donus = self.pc;
                self.yigina_koy(bellek, donus)?;
                self.pc = hedef;
                if izle {
                    aciklama = format!("CAGIR {} (donus={})", hedef, donus);
                }
            }
            OP_DON => {
                let donus = self.yigindan_al(bellek)?;
                self.pc = donus;
                if izle {
                    aciklama = format!("DON -> {}", donus);
                }
            }
            OP_ATLA_S => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let hedef = self.u16_getir(bellek);
                if self.regs[r] == 0 {
                    self.pc = hedef;
                }
                if izle {
                    aciklama = format!("ATLA_S R{}={}, hedef={}", r, self.regs[r], hedef);
                }
            }
            OP_ESITSE_ATLA => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let beklenen = self.bayt_getir(bellek) as u16;
                let hedef = self.u16_getir(bellek);
                if self.regs[r] == beklenen {
                    self.pc = hedef;
                }
                if izle {
                    aciklama = format!("ESITSE_ATLA R{}=={}, hedef={}", r, beklenen, hedef);
                }
            }
            OP_ATLA => {
                let hedef = self.u16_getir(bellek);
                self.pc = hedef;
                if izle {
                    aciklama = format!("ATLA {}", hedef);
                }
            }
            OP_BOS => {
                if izle {
                    aciklama = "BOS (NOP)".to_string();
                }
            }
            OP_ATLA_REG => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                self.pc = self.regs[r];
                if izle {
                    aciklama = format!("ATLA_REG R{} ({})", r, self.pc);
                }
            }
            OP_CAGIR_REG => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let hedef = self.regs[r];
                let donus = self.pc;
                self.yigina_koy(bellek, donus)?;
                self.pc = hedef;
                if izle {
                    aciklama = format!("CAGIR_REG R{} ({}, donus={})", r, hedef, donus);
                }
            }

            // ================= GRUP 2 (16..23) =================
            OP_KOPYALA => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                self.regs[r1] = self.regs[r2];
                self.bayrak_z = self.regs[r1] == 0;
                if izle {
                    aciklama = format!("KOPYALA R{} <- R{} ({})", r1, r2, self.regs[r1]);
                }
            }
            OP_TAKAS => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                self.regs.swap(r1, r2);
                if izle {
                    aciklama = format!("TAKAS R{} <-> R{}", r1, r2);
                }
            }
            OP_OKU16 => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let adr = self.regs[r2];
                let val = bellek.oku_u16(adr);
                self.regs[r1] = val;
                self.bayrak_z = val == 0;
                if izle {
                    aciklama = format!("OKU16 R{} <- RAM16[{}] ({})", r1, adr, val);
                }
            }
            OP_YAZ16 => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let val = self.regs[r1];
                let adr = self.regs[r2];
                bellek.yaz_u16(adr, val);
                if (VRAM_BASLANGIC..=VRAM_BITIS).contains(&adr) {
                    vram_degisti = true;
                }
                if izle {
                    aciklama = format!("YAZ16 RAM16[{}] <- R{} ({})", adr, r1, val);
                }
            }
            OP_YIGINA_AT => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let val = self.regs[r];
                self.yigina_koy(bellek, val)?;
                if izle {
                    aciklama = format!("YIGINA_AT R{} ({})", r, val);
                }
            }
            OP_YIGINDAN_AL => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let val = self.yigindan_al(bellek)?;
                self.regs[r] = val;
                self.bayrak_z = val == 0;
                if izle {
                    aciklama = format!("YIGINDAN_AL R{} <- {}", r, val);
                }
            }
            OP_SP_OKU => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                self.regs[r] = self.sp;
                if izle {
                    aciklama = format!("SP_OKU R{} <- {}", r, self.sp);
                }
            }
            OP_SP_YAZ => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                self.sp = self.regs[r];
                if izle {
                    aciklama = format!("SP_YAZ SP <- {}", self.sp);
                }
            }

            // ================= GRUP 3 (24..31) =================
            OP_CIKAR => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let (sonuc, borc) = self.regs[r1].overflowing_sub(self.regs[r2]);
                self.regs[r1] = sonuc;
                self.bayrak_z = sonuc == 0;
                self.bayrak_c = borc;
                if izle {
                    aciklama = format!("CIKAR R{} <- {} (C={})", r1, sonuc, borc as u8);
                }
            }
            OP_CARP => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let sonuc = (self.regs[r1] as i16).wrapping_mul(self.regs[r2] as i16) as u16;
                self.regs[r1] = sonuc;
                self.bayrak_z = sonuc == 0;
                if izle {
                    aciklama = format!("CARP R{} <- {}", r1, sonuc as i16);
                }
            }
            OP_BOL => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let bolen = self.regs[r2] as i16;
                let sonuc = if bolen == 0 {
                    0u16
                } else {
                    (self.regs[r1] as i16).wrapping_div(bolen) as u16
                };
                self.regs[r1] = sonuc;
                self.bayrak_z = sonuc == 0;
                if izle {
                    aciklama = format!("BOL R{} <- {}", r1, sonuc as i16);
                }
            }
            OP_MOD => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let bolen = self.regs[r2];
                let sonuc = if bolen == 0 { 0 } else { self.regs[r1] % bolen };
                self.regs[r1] = sonuc;
                self.bayrak_z = sonuc == 0;
                if izle {
                    aciklama = format!("MOD R{} <- {}", r1, sonuc);
                }
            }
            OP_KARSILASTIR => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let a = self.regs[r1];
                let b = self.regs[r2];
                self.bayrak_z = a == b;
                self.bayrak_c = a < b;
                if izle {
                    aciklama = format!(
                        "KARSILASTIR R{}({}) vs R{}({}) -> Z={} C={}",
                        r1, a, r2, b, self.bayrak_z as u8, self.bayrak_c as u8
                    );
                }
            }
            OP_KARSILASTIR_S => {
                let (r1, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let b = self.bayt_getir(bellek) as u16;
                let a = self.regs[r1];
                self.bayrak_z = a == b;
                self.bayrak_c = a < b;
                if izle {
                    aciklama = format!(
                        "KARSILASTIR_S R{}({}) vs {} -> Z={} C={}",
                        r1, a, b, self.bayrak_z as u8, self.bayrak_c as u8
                    );
                }
            }
            OP_NEGATIF => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let sonuc = (self.regs[r] as i16).wrapping_neg() as u16;
                self.regs[r] = sonuc;
                self.bayrak_z = sonuc == 0;
                if izle {
                    aciklama = format!("NEGATIF R{} <- {}", r, sonuc as i16);
                }
            }
            OP_MUTLAK => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let sonuc = (self.regs[r] as i16).wrapping_abs() as u16;
                self.regs[r] = sonuc;
                self.bayrak_z = sonuc == 0;
                if izle {
                    aciklama = format!("MUTLAK R{} <- {}", r, sonuc);
                }
            }

            // ================= GRUP 4 (32..39) =================
            OP_VE => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                self.regs[r1] &= self.regs[r2];
                self.bayrak_z = self.regs[r1] == 0;
                if izle {
                    aciklama = format!("VE R{} <- {:016b}", r1, self.regs[r1]);
                }
            }
            OP_VEYA => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                self.regs[r1] |= self.regs[r2];
                self.bayrak_z = self.regs[r1] == 0;
                if izle {
                    aciklama = format!("VEYA R{} <- {:016b}", r1, self.regs[r1]);
                }
            }
            OP_OZEL_VEYA => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                self.regs[r1] ^= self.regs[r2];
                self.bayrak_z = self.regs[r1] == 0;
                if izle {
                    aciklama = format!("OZEL_VEYA R{} <- {:016b}", r1, self.regs[r1]);
                }
            }
            OP_DEGIL => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                self.regs[r] = !self.regs[r];
                self.bayrak_z = self.regs[r] == 0;
                if izle {
                    aciklama = format!("DEGIL R{} <- {:016b}", r, self.regs[r]);
                }
            }
            OP_SOLA_KAYDIR => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let n = (self.bayt_getir(bellek) & 15) as u32;
                self.regs[r] = self.regs[r].wrapping_shl(n);
                self.bayrak_z = self.regs[r] == 0;
                if izle {
                    aciklama = format!("SOLA_KAYDIR R{}, {} -> {}", r, n, self.regs[r]);
                }
            }
            OP_SAGA_KAYDIR => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let n = (self.bayt_getir(bellek) & 15) as u32;
                self.regs[r] = self.regs[r].wrapping_shr(n);
                self.bayrak_z = self.regs[r] == 0;
                if izle {
                    aciklama = format!("SAGA_KAYDIR R{}, {} -> {}", r, n, self.regs[r]);
                }
            }
            OP_BIT_AC => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let bit = self.regs[r2] & 15;
                self.regs[r1] |= 1u16 << bit;
                self.bayrak_z = self.regs[r1] == 0;
                if izle {
                    aciklama = format!("BIT_AC R{}, bit {}", r1, bit);
                }
            }
            OP_BIT_TEST => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let bit = self.regs[r2] & 15;
                let acik = ((self.regs[r1] >> bit) & 1) == 1;
                self.bayrak_z = !acik; // Z=1 ise bit 0, Z=0 ise bit 1
                if izle {
                    aciklama = format!("BIT_TEST R{}, bit {} -> {}", r1, bit, acik as u8);
                }
            }

            // ================= GRUP 5 (40..47) =================
            OP_ATLA_ESIT => {
                let hedef = self.u16_getir(bellek);
                if self.bayrak_z {
                    self.pc = hedef;
                }
                if izle {
                    aciklama = format!("ATLA_ESIT {} (Z={})", hedef, self.bayrak_z as u8);
                }
            }
            OP_ATLA_DEGIL => {
                let hedef = self.u16_getir(bellek);
                if !self.bayrak_z {
                    self.pc = hedef;
                }
                if izle {
                    aciklama = format!("ATLA_DEGIL {} (Z={})", hedef, self.bayrak_z as u8);
                }
            }
            OP_ATLA_KUCUK => {
                let hedef = self.u16_getir(bellek);
                if self.bayrak_c {
                    self.pc = hedef;
                }
                if izle {
                    aciklama = format!("ATLA_KUCUK {} (C={})", hedef, self.bayrak_c as u8);
                }
            }
            OP_ATLA_BUYUK => {
                let hedef = self.u16_getir(bellek);
                if !self.bayrak_c && !self.bayrak_z {
                    self.pc = hedef;
                }
                if izle {
                    aciklama = format!(
                        "ATLA_BUYUK {} (Z={} C={})",
                        hedef, self.bayrak_z as u8, self.bayrak_c as u8
                    );
                }
            }
            OP_OKU_OFSET => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let ofset = self.bayt_getir(bellek) as u16;
                let adr = self.regs[r2].wrapping_add(ofset);
                let val = bellek.oku_bayt(adr);
                self.regs[r1] = val as u16;
                self.bayrak_z = val == 0;
                if izle {
                    aciklama = format!("OKU_OFSET R{} <- RAM[{} + {}] ({})", r1, self.regs[r2], ofset, val);
                }
            }
            OP_YAZ_OFSET => {
                let (r1, r2, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let ofset = self.bayt_getir(bellek) as u16;
                let adr = self.regs[r2].wrapping_add(ofset);
                let val = (self.regs[r1] & 0xFF) as u8;
                bellek.yaz_bayt(adr, val);
                if (VRAM_BASLANGIC..=VRAM_BITIS).contains(&adr) {
                    vram_degisti = true;
                }
                if izle {
                    aciklama = format!("YAZ_OFSET RAM[{} + {}] <- {}", self.regs[r2], ofset, val);
                }
            }
            OP_TOPLA3 => {
                let (r1, r2, r3) = cep_bayti_coz3(self.bayt_getir(bellek));
                let (sonuc, tasti) = self.regs[r2].overflowing_add(self.regs[r3]);
                self.regs[r1] = sonuc;
                self.bayrak_z = sonuc == 0;
                self.bayrak_c = tasti;
                if izle {
                    aciklama = format!("TOPLA3 R{} <- R{} + R{} = {}", r1, r2, r3, sonuc);
                }
            }
            OP_CIKAR3 => {
                let (r1, r2, r3) = cep_bayti_coz3(self.bayt_getir(bellek));
                let (sonuc, borc) = self.regs[r2].overflowing_sub(self.regs[r3]);
                self.regs[r1] = sonuc;
                self.bayrak_z = sonuc == 0;
                self.bayrak_c = borc;
                if izle {
                    aciklama = format!("CIKAR3 R{} <- R{} - R{} = {}", r1, r2, r3, sonuc);
                }
            }

            // ================= GRUP 6 (48..55): GPU =================
            OP_EKRAN_SIL => {
                bellek.ekran_sil();
                vram_degisti = true;
                if izle {
                    aciklama = "EKRAN_SIL".to_string();
                }
            }
            OP_PIKSEL_YAK => {
                let (rx, ry, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                bellek.piksel_yaz(self.regs[rx] as i16 as i32, self.regs[ry] as i16 as i32, true);
                vram_degisti = true;
                if izle {
                    aciklama = format!("PIKSEL_YAK ({}, {})", self.regs[rx] as i16, self.regs[ry] as i16);
                }
            }
            OP_PIKSEL_SONDUR => {
                let (rx, ry, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                bellek.piksel_yaz(self.regs[rx] as i16 as i32, self.regs[ry] as i16 as i32, false);
                vram_degisti = true;
                if izle {
                    aciklama = format!("PIKSEL_SONDUR ({}, {})", self.regs[rx] as i16, self.regs[ry] as i16);
                }
            }
            OP_PIKSEL_OKU => {
                let (r_hedef, rx, ry) = cep_bayti_coz3(self.bayt_getir(bellek));
                let x = self.regs[rx] as usize;
                let y = self.regs[ry] as usize;
                let yanik = bellek.piksel_oku(x, y);
                self.regs[r_hedef] = if yanik { 1 } else { 0 };
                self.bayrak_z = !yanik;
                if izle {
                    aciklama = format!("PIKSEL_OKU R{} <- ({},{}) = {}", r_hedef, x, y, yanik as u8);
                }
            }
            OP_CIZGI_CIZ => {
                bellek.cizgi_ciz(
                    self.regs[0] as i16 as i32,
                    self.regs[1] as i16 as i32,
                    self.regs[2] as i16 as i32,
                    self.regs[3] as i16 as i32,
                );
                vram_degisti = true;
                if izle {
                    aciklama = format!(
                        "CIZGI_CIZ ({},{})->({},{})",
                        self.regs[0] as i16, self.regs[1] as i16, self.regs[2] as i16, self.regs[3] as i16
                    );
                }
            }
            OP_KUTU_CIZ => {
                bellek.kutu_ciz(
                    self.regs[0] as i16 as i32,
                    self.regs[1] as i16 as i32,
                    self.regs[2] as i16 as i32,
                    self.regs[3] as i16 as i32,
                );
                vram_degisti = true;
                if izle {
                    aciklama = format!(
                        "KUTU_CIZ ({},{}) {}x{}",
                        self.regs[0] as i16, self.regs[1] as i16, self.regs[2], self.regs[3]
                    );
                }
            }
            OP_KUTU_DOLDUR => {
                bellek.kutu_doldur(
                    self.regs[0] as i16 as i32,
                    self.regs[1] as i16 as i32,
                    self.regs[2] as i16 as i32,
                    self.regs[3] as i16 as i32,
                );
                vram_degisti = true;
                if izle {
                    aciklama = format!(
                        "KUTU_DOLDUR ({},{}) {}x{}",
                        self.regs[0] as i16, self.regs[1] as i16, self.regs[2], self.regs[3]
                    );
                }
            }
            OP_KARE_BEKLE => {
                kare_bekle = true;
                if izle {
                    aciklama = "KARE_BEKLE (VSYNC 60 FPS)".to_string();
                }
            }

            // ================= GRUP 7 (56..63): CEVRE BIRIMLERI =================
            OP_RASTGELE => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let val = bellek.rastgele_u16();
                self.regs[r] = val;
                self.bayrak_z = val == 0;
                if izle {
                    aciklama = format!("RASTGELE R{} <- {}", r, val);
                }
            }
            OP_ZAMAN_OKU => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let ms = bellek.gecen_ms();
                self.regs[r] = ms;
                if izle {
                    aciklama = format!("ZAMAN_OKU R{} <- {} ms", r, ms);
                }
            }
            OP_TUS_DURUMU => {
                let (r, _, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let kod = self.bayt_getir(bellek);
                let basili = bellek.tus_basili_mi(kod);
                self.regs[r] = if basili { 1 } else { 0 };
                self.bayrak_z = !basili;
                if izle {
                    aciklama = format!("TUS_DURUMU R{} <- tus[{}] = {}", r, kod, basili as u8);
                }
            }
            OP_SES_CAL => {
                let (rf, rs, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                bellek.ses_cal(self.regs[rf], self.regs[rs]);
                if izle {
                    aciklama = format!("SES_CAL {} Hz, {} ms", self.regs[rf], self.regs[rs]);
                }
            }
            OP_BLOK_KOPYALA => {
                let hedef = self.regs[0];
                let kaynak = self.regs[1];
                let adet = self.regs[2] as usize;
                let mut gecici = Vec::with_capacity(adet);
                for i in 0..adet {
                    gecici.push(bellek.oku_bayt(kaynak.wrapping_add(i as u16)));
                }
                for (i, b) in gecici.into_iter().enumerate() {
                    let dst = hedef.wrapping_add(i as u16);
                    bellek.yaz_bayt(dst, b);
                    if (VRAM_BASLANGIC..=VRAM_BITIS).contains(&dst) {
                        vram_degisti = true;
                    }
                }
                if izle {
                    aciklama = format!("BLOK_KOPYALA {} -> {} ({} bayt)", kaynak, hedef, adet);
                }
            }
            OP_BLOK_DOLDUR => {
                let hedef = self.regs[0];
                let deger = (self.regs[1] & 0xFF) as u8;
                let adet = self.regs[2] as usize;
                for i in 0..adet {
                    let dst = hedef.wrapping_add(i as u16);
                    bellek.yaz_bayt(dst, deger);
                    if (VRAM_BASLANGIC..=VRAM_BITIS).contains(&dst) {
                        vram_degisti = true;
                    }
                }
                if izle {
                    aciklama = format!("BLOK_DOLDUR {} <- {:08b} ({} bayt)", hedef, deger, adet);
                }
            }
            OP_EKRAN_GUNCELLE => {
                bellek.ekran_tampon_cevir();
                vram_degisti = true;
                if izle {
                    aciklama = "EKRAN_GUNCELLE (Cift Tampon Flip)".to_string();
                }
            }
            OP_SINUS => {
                let (r_hedef, r_aci, _) = cep_bayti_coz3(self.bayt_getir(bellek));
                let aci = (self.regs[r_aci] & 0xFF) as u8;
                let s = sinus_degeri(aci);
                self.regs[r_hedef] = s as u16;
                self.bayrak_z = s == 0;
                if izle {
                    aciklama = format!("SINUS R{} <- sin({}) = {}", r_hedef, aci, s);
                }
            }
            _ => unreachable!("6-bit maske sadece 0..=63 uretir"),
        }

        if izle && kosul != KOSUL_HER_ZAMAN {
            aciklama = format!("{}{}", kosul_etiketi(kosul), aciklama);
        }

        Ok(AdimRaporu {
            adim_no: self.adim_sayisi,
            komut_pc,
            aciklama,
            durdu: self.durdu,
            vram_degisti,
            kare_bekle,
        })
    }

    pub fn durana_kadar_calistir(
        &mut self,
        bellek: &mut Bellek,
        maks_adim: u64,
    ) -> Result<Vec<AdimRaporu>, String> {
        let mut gecmis = Vec::new();
        while !self.durdu && (gecmis.len() as u64) < maks_adim {
            let rapor = self.tek_adim(bellek)?;
            gecmis.push(rapor);
        }
        Ok(gecmis)
    }

    pub fn ozet_satiri(&self) -> String {
        format!(
            "PC:{} | R0:{} R1:{} R2:{} R3:{} | Z:{} C:{} | Yigin:{} | {}",
            self.pc,
            self.regs[0],
            self.regs[1],
            self.regs[2],
            self.regs[3],
            self.bayrak_z as u8,
            self.bayrak_c as u8,
            self.yigin_derinligi(),
            if self.durdu { "DURDU" } else { "HAZIR" }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bit_yukleyici;

    #[test]
    fn iki_bit_kosul_oneki_ve_6_bit_komut_paketleme() {
        // ?ESIT (01) + ARTIR (5 = 000101) -> 01_000101
        let b = komut_bayti_paketle(KOSUL_ESIT, OP_ARTIR);
        assert_eq!(b, 0b01_000101);
        assert_eq!(komut_bayti_coz(b), (KOSUL_ESIT, OP_ARTIR));

        // ?KUCUK (11) + SINUS (63 = 111111) -> 11_111111
        let b2 = komut_bayti_paketle(KOSUL_KUCUK, OP_SINUS);
        assert_eq!(b2, 0b11_111111);
        assert_eq!(komut_bayti_coz(b2), (KOSUL_KUCUK, OP_SINUS));
    }

    #[test]
    fn uc_koltuklu_cep_bayti_paketleme() {
        let p = cep_bayti_paketle3(3, 1, 2);
        assert_eq!(p, 0b11_01_10_00);
        assert_eq!(cep_bayti_coz3(p), (3, 1, 2));
    }

    #[test]
    fn kosullu_calistirma_esit_degil_kucuk_dogru_atlar_ve_calisir() {
        let mut bellek = Bellek::yeni();
        let mut cpu = Cpu::yeni();

        // Program:
        //   YUKLE R0, 10
        //   KARSILASTIR_S R0, 10  (Z=1, C=0)
        //   ?ESIT  YUKLE R1, 77   (calismali!)
        //   ?DEGIL YUKLE R2, 88   (atlanmali — 3 ek bayti temizce gecmeli!)
        //   ?KUCUK YUKLE R3, 99   (atlanmali!)
        //   KARSILASTIR_S R0, 20  (Z=0, C=1)
        //   ?KUCUK YUKLE R3, 55   (calismali!)
        //   DUR
        let bytes: Vec<u8> = vec![
            komut_bayti_paketle(KOSUL_HER_ZAMAN, OP_YUKLE), cep_bayti_paketle(0, 0), 0, 10,
            komut_bayti_paketle(KOSUL_HER_ZAMAN, OP_KARSILASTIR_S), cep_bayti_paketle(0, 0), 10,
            komut_bayti_paketle(KOSUL_ESIT, OP_YUKLE), cep_bayti_paketle(1, 0), 0, 77,
            komut_bayti_paketle(KOSUL_DEGIL, OP_YUKLE), cep_bayti_paketle(2, 0), 0, 88,
            komut_bayti_paketle(KOSUL_KUCUK, OP_YUKLE), cep_bayti_paketle(3, 0), 0, 99,
            komut_bayti_paketle(KOSUL_HER_ZAMAN, OP_KARSILASTIR_S), cep_bayti_paketle(0, 0), 20,
            komut_bayti_paketle(KOSUL_KUCUK, OP_YUKLE), cep_bayti_paketle(3, 0), 0, 55,
            komut_bayti_paketle(KOSUL_HER_ZAMAN, OP_DUR),
        ];
        for (i, b) in bytes.into_iter().enumerate() {
            bellek.yaz_bayt(i as u16, b);
        }

        cpu.durana_kadar_calistir(&mut bellek, 100).unwrap();
        assert!(cpu.durdu);
        assert_eq!(cpu.regs[1], 77);
        assert_eq!(cpu.regs[2], 0);
        assert_eq!(cpu.regs[3], 55);
    }

    #[test]
    fn tasarim_b_iki_baytlik_yaz_ve_topla_calistirir() {
        let mut bellek = Bellek::yeni();
        let program = r#"
            @00000000_00000000
            0000_0001  00_00_0000  10000000 00000000
            0000_0001  01_00_0000  00000000 00010000
            0000_0001  10_00_0000  00000000 11110000
            0000_0010  10_00_0000
            0000_0011  00_01_0000
            0000_0010  10_00_0000
            0000_0000
        "#;
        bit_yukleyici::metinden_yukle(program, &mut bellek).unwrap();
        let mut cpu = Cpu::yeni();
        cpu.durana_kadar_calistir(&mut bellek, 100).unwrap();

        assert!(cpu.durdu);
        assert_eq!(cpu.pc, 19);
        assert_eq!(bellek.yanik_piksel_sayisi(), 8);
    }

    #[test]
    fn sinus_ve_isaretli_aritmetik_ve_3_cepli_komutlar_calisir() {
        assert_eq!(sinus_degeri(0), 0);
        assert_eq!(sinus_degeri(64), 100);
        assert_eq!(sinus_degeri(128), 0);
        assert_eq!(sinus_degeri(192), -100);

        let mut bellek = Bellek::yeni();
        let mut cpu = Cpu::yeni();
        // R1 = -40, R2 = 100 -> CARP R1, R2 (-4000) -> BOL R1, R2 (-40) -> MUTLAK R1 (40)
        // TOPLA3 R3, R1, R2 -> R3 = 140
        let neg40 = (-40i16) as u16;
        let prog = vec![
            OP_YUKLE, cep_bayti_paketle(1, 0), (neg40 >> 8) as u8, (neg40 & 0xFF) as u8,
            OP_YUKLE, cep_bayti_paketle(2, 0), 0, 100,
            OP_CARP, cep_bayti_paketle(1, 2),
            OP_BOL, cep_bayti_paketle(1, 2),
            OP_MUTLAK, cep_bayti_paketle(1, 0),
            OP_TOPLA3, cep_bayti_paketle3(3, 1, 2),
            OP_DUR,
        ];
        for (i, b) in prog.into_iter().enumerate() {
            bellek.yaz_bayt(i as u16, b);
        }
        cpu.durana_kadar_calistir(&mut bellek, 50).unwrap();
        assert_eq!(cpu.regs[1], 40);
        assert_eq!(cpu.regs[3], 140);
    }

    #[test]
    fn bos_yiginda_don_hata_verir() {
        let mut bellek = Bellek::yeni();
        bellek.yaz_bayt(0, OP_DON);
        let mut cpu = Cpu::yeni();
        assert!(cpu.tek_adim(&mut bellek).is_err());
        assert!(cpu.durdu);
    }
}
