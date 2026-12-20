//! `.bir` Dili VM Calistirici ve 3-Asamali Kendi Kendini Derleme (Bootstrap) Koprusu
//!
//! ONEMLI: Rust tarafinda HICBIR `.bir` derleyici mantigi yoktur!
//! Rust burada yalnizca:
//!   1. `bir_derleyici_v1.sifir` (veya bootstrap edilmis `bir_derleyici.bir`) makine kodunu
//!      SIFIR-16 v3 RAM'ine (0x0000) yukler,
//!   2. `.bir` kaynak metnini SIFIR-16 v3 RAM'indeki kaynak tamponuna (0x9100) koyar,
//!   3. SIFIR-16 v3 islemcisini `DUR` komutuna kadar saatler,
//!   4. Derleyicinin RAM'de urettigi makine kodunu (0x5000) ve posta kutusunu (0x8F00) okur!
//!
//! RAM Haritasi (Derleme Sirasinda):
//!   0x0000 .. 0x2FFF (12 KB)  : Calisan derleyicinin kodu (ve derlenen programin hedef kodu)
//!   0x3000 .. 0x4FFF (8 KB)   : Calisan derleyicinin degiskenleri ve sembol tablolari
//!   0x5000 .. 0x7FFF (12 KB)  : CIKTI_BAS  — Derleyicinin urettigi makine kodu tamponu
//!   0x8000 .. 0x83FF (1 KB)   : VRAM (128x64 ekran)
//!   0x8F00 .. 0x8F08          : POSTA KUTUSU (boyut, hata, satir, sembol sayisi)
//!   0x9000                    : Klavye cekmecesi
//!   0x9100 .. 0xEFFF (24 KB)  : KAYNAK_BAS — `.bir` ASCII kaynak metni (sonunda 0)
//!   0xF000 .. 0xFFF0 (4 KB)   : Donanim yigini (SP)

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::assembler;
use crate::bellek::Bellek;
use crate::cpu::Cpu;

pub const KOD_MAKS: usize = 0x3700; // 14.080 bayt (~14 KB)
pub const CIKTI_BAS: u16 = 0x4900; // 18.688 (0x4900..0x7FFF = 14.080 bayt)
pub const POSTA_BOYUT: u16 = 0x8F00; // 36.608 (u16: uretilen bayt sayisi)
pub const POSTA_HATA: u16 = 0x8F02; // 36.610 (u16: 0 = basarili, 1..15 = hata kodu)
pub const POSTA_SATIR: u16 = 0x8F04; // 36.612 (u16: 1-tabanli hata satiri)
pub const POSTA_SEM_SAY: u16 = 0x8F06; // 36.614 (u16: tanimli sembol sayisi)
pub const KAYNAK_BAS: u16 = 0x9100; // 37.120
pub const KAYNAK_MAKS: usize = 0x5EFF; // 24.319 bayt + 1 bitis 0'i

const DERLEME_ADIM_LIMITI: u64 = 100_000_000;

static ONBELLEK_B2: OnceLock<Result<Vec<u8>, String>> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerleyiciMotoru {
    /// 2. Asama: `.bir` ile yazilip kendi kendini derlemis (self-hosted B2) derleyici!
    KendiKendiniDerlemis,
    /// 1. Asama: `.sifir` assembly ile yazilmis kok derleyici (`bir_derleyici_v1.sifir`).
    SifirV1,
}

#[derive(Debug, Clone)]
pub struct BirDerlemeCiktisi {
    pub makine_kodu: Vec<u8>,
    pub adim_sayisi: u64,
    pub sembol_sayisi: u16,
}

#[derive(Debug, Clone)]
pub struct BootstrapRaporu {
    pub b0_bayt: usize,
    pub b1_bayt: usize,
    pub b2_bayt: usize,
    pub b3_bayt: usize,
    pub gen1_adim: u64,
    pub gen2_adim: u64,
    pub gen3_adim: u64,
    pub b1_hash: u64,
    pub b2_hash: u64,
    pub b3_hash: u64,
    pub b1_esit_b2: bool,
    pub b2_esit_b3: bool,
    pub kendi_derleyici_kodu: Vec<u8>,
}

pub fn hata_aciklamasi(kod: u16) -> &'static str {
    match kod {
        0 => "Hata yok",
        1 => "Gecersiz veya beklenmeyen karakter",
        2 => "Beklenmeyen token (sozdizimi hatasi)",
        3 => "Kapatilmamis metin (\") veya karakter (') sabiti",
        4 => "Sembol tablosu veya isim havuzu doldu",
        5 => "Tanimsiz degisken, sabit veya dizi",
        6 => "Tanimsiz fonksiyon cagrildi",
        7 => "`ana` fonksiyonu bulunamadi (`is ana() { ... }` gerekli)",
        8 => "`kir` veya `devam` yalnizca `iken` dongusu icinde kullanilabilir",
        9 => "Uretilen makine kodu (~14 KB / 0x3700) sinirini asti",
        10 => "Ileri cagri / dongu yama tablosu doldu",
        11 => "Atama yalnizca degisken veya dizi elemanina yapilabilir",
        12 => "Sabit deger (sayi veya `sabit` adi) bekleniyordu",
        13 => "Fonksiyon yerel degisken/parametre limiti asildi",
        14 => "Bu isim daha once tanimlanmis",
        15 => "Yerlesik donanim komutuna yanlis sayida arguman verildi",
        _ => "Bilinmeyen derleyici hatasi",
    }
}

/// FNV-1a 64-bit ozet (bootstrap bit-birebir esitlik kaniti icin).
pub fn fnv1a_64(baytlar: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in baytlar {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Verilen derleyici makine kodunu SIFIR-16 v3 sanal CPU uzerinde calistirarak
/// `.bir` kaynak kodunu dogrudan SIFIR-16 v3 makine koduna derler!
pub fn derleyici_calistir(
    derleyici_kodu: &[u8],
    bir_kaynak: &str,
) -> Result<BirDerlemeCiktisi, String> {
    if derleyici_kodu.len() > KOD_MAKS {
        return Err(format!(
            "Derleyici kodu 12 KB sinirini asiyor ({} bayt)!",
            derleyici_kodu.len()
        ));
    }
    let kaynak_bayt = bir_kaynak.as_bytes();
    if kaynak_bayt.len() > KAYNAK_MAKS {
        return Err(format!(
            ".bir kaynak dosyasi 24 KB sinirini asiyor ({} bayt > {} bayt)!",
            kaynak_bayt.len(),
            KAYNAK_MAKS
        ));
    }

    let mut bellek = Bellek::yeni_secenekli(false);
    let mut cpu = Cpu::yeni();

    // 1. Derleyici makine kodunu 0x0000'a yerlestir
    for (i, &b) in derleyici_kodu.iter().enumerate() {
        bellek.yaz_bayt(i as u16, b);
    }

    // 2. `.bir` kaynak kodunu 0x9100'a (sonunda 0 baytiyla) yerlestir
    for (i, &b) in kaynak_bayt.iter().enumerate() {
        bellek.yaz_bayt(KAYNAK_BAS.wrapping_add(i as u16), b);
    }
    bellek.yaz_bayt(KAYNAK_BAS.wrapping_add(kaynak_bayt.len() as u16), 0);

    // 3. Posta kutusunu sifirla
    bellek.yaz_u16(POSTA_BOYUT, 0);
    bellek.yaz_u16(POSTA_HATA, 0);
    bellek.yaz_u16(POSTA_SATIR, 0);
    bellek.yaz_u16(POSTA_SEM_SAY, 0);

    // 4. SIFIR-16 v3 CPU'yu derleyici DUR komutuna gelene kadar calistir!
    let mut adim = 0u64;
    while !cpu.durdu && adim < DERLEME_ADIM_LIMITI {
        cpu.hizli_adim(&mut bellek)
            .map_err(|e| format!("Derleyici calisirken CPU hatasi (PC={}): {}", cpu.pc, e))?;
        adim += 1;
    }

    if !cpu.durdu {
        return Err(format!(
            "Derleyici {} adimda durmadi (PC={}, sonsuz dongu olabilir)!",
            DERLEME_ADIM_LIMITI, cpu.pc
        ));
    }

    // 5. Posta kutusundan sonucu oku
    let hata = bellek.oku_u16(POSTA_HATA);
    let satir = bellek.oku_u16(POSTA_SATIR);
    let boyut = bellek.oku_u16(POSTA_BOYUT) as usize;
    let sembol_sayisi = bellek.oku_u16(POSTA_SEM_SAY);

    if hata != 0 {
        return Err(format!(
            "Satir {}: [Hata #{}] {}",
            satir,
            hata,
            hata_aciklamasi(hata)
        ));
    }

    if boyut > KOD_MAKS {
        return Err(format!(
            "Derleyici gecersiz cikti boyutu bildirdi: {} bayt",
            boyut
        ));
    }

    let mut makine_kodu = Vec::with_capacity(boyut);
    for i in 0..boyut {
        makine_kodu.push(bellek.oku_bayt(CIKTI_BAS.wrapping_add(i as u16)));
    }

    Ok(BirDerlemeCiktisi {
        makine_kodu,
        adim_sayisi: adim,
        sembol_sayisi,
    })
}

/// 1. Asama derleyici (`bir_derleyici_v1.sifir`) dosyasini SIFIR-ASM ile makine koduna (B0) cevirir.
pub fn v1_derleyiciyi_hazirla(v1_sifir_yolu: &Path) -> Result<Vec<u8>, String> {
    let kaynak = fs::read_to_string(v1_sifir_yolu).map_err(|e| {
        format!(
            "Stage 1 derleyici okunamadi ({}): {}",
            v1_sifir_yolu.display(),
            e
        )
    })?;
    let sonuc = assembler::derle(&kaynak)?;
    Ok(sonuc.kod_bolgesini_al(KOD_MAKS as u16))
}

/// Tam 3-Asamali Kendi Kendini Derleme (Self-Hosting Bootstrap) Kaniti:
///   Gen 0 (B0): `bir_derleyici_v1.sifir` -> SIFIR-ASM ile makine kodu
///   Gen 1 (B1): B0, SIFIR-16 v3 CPU'da `bir_derleyici.bir`'i derler
///   Gen 2 (B2): B1, SIFIR-16 v3 CPU'da `bir_derleyici.bir`'i derler
///   Gen 3 (B3): B2, SIFIR-16 v3 CPU'da `bir_derleyici.bir`'i derler
///   Kanit     : B2 == B3 (bit-birebir sabit nokta!)
pub fn bootstrap_dogrula(
    v1_sifir_yolu: &Path,
    bir_derleyici_yolu: &Path,
) -> Result<BootstrapRaporu, String> {
    let b0 = v1_derleyiciyi_hazirla(v1_sifir_yolu)?;
    let bir_kaynak = fs::read_to_string(bir_derleyici_yolu).map_err(|e| {
        format!(
            "Stage 2 derleyici okunamadi ({}): {}",
            bir_derleyici_yolu.display(),
            e
        )
    })?;

    let gen1 = derleyici_calistir(&b0, &bir_kaynak)
        .map_err(|e| format!("[Gen 1: .sifir -> .bir] {}", e))?;
    let gen2 = derleyici_calistir(&gen1.makine_kodu, &bir_kaynak)
        .map_err(|e| format!("[Gen 2: B1 -> .bir] {}", e))?;
    let gen3 = derleyici_calistir(&gen2.makine_kodu, &bir_kaynak)
        .map_err(|e| format!("[Gen 3: B2 -> .bir] {}", e))?;

    let b1_esit_b2 = gen1.makine_kodu == gen2.makine_kodu;
    let b2_esit_b3 = gen2.makine_kodu == gen3.makine_kodu;

    Ok(BootstrapRaporu {
        b0_bayt: b0.len(),
        b1_bayt: gen1.makine_kodu.len(),
        b2_bayt: gen2.makine_kodu.len(),
        b3_bayt: gen3.makine_kodu.len(),
        gen1_adim: gen1.adim_sayisi,
        gen2_adim: gen2.adim_sayisi,
        gen3_adim: gen3.adim_sayisi,
        b1_hash: fnv1a_64(&gen1.makine_kodu),
        b2_hash: fnv1a_64(&gen2.makine_kodu),
        b3_hash: fnv1a_64(&gen3.makine_kodu),
        b1_esit_b2,
        b2_esit_b3,
        kendi_derleyici_kodu: gen2.makine_kodu,
    })
}

/// `programs/bir_derleyici_v1.sifir` ve `programs/bir_derleyici.bir` yollarini bulur.
pub fn derleyici_dosyalarini_bul(hedef_ipucu: Option<&Path>) -> Result<(PathBuf, PathBuf), String> {
    let mut aday_kokler: Vec<PathBuf> = Vec::new();
    if let Some(p) = hedef_ipucu {
        if let Some(ebeveyn) = p.parent() {
            aday_kokler.push(ebeveyn.to_path_buf());
            if let Some(ust) = ebeveyn.parent() {
                aday_kokler.push(ust.join("programs"));
            }
        }
    }
    aday_kokler.push(PathBuf::from("programs"));
    aday_kokler.push(PathBuf::from("sifir-vm/programs"));
    aday_kokler.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("programs"));

    for kok in aday_kokler {
        let v1 = kok.join("bir_derleyici_v1.sifir");
        let v2 = kok.join("bir_derleyici.bir");
        if v1.exists() && v2.exists() {
            return Ok((v1, v2));
        }
    }

    Err(
        "bir_derleyici_v1.sifir ve bir_derleyici.bir dosyalari `programs/` klasorunde bulunamadi!"
            .to_string(),
    )
}

/// Bir `.bir` dosyasini secilen derleyici motoruyla SIFIR-16 v3 CPU icinde derler ve bellege yukler.
pub fn bir_dosyasi_derle_ve_yukle(
    bir_yol: &Path,
    bellek: &mut Bellek,
    motor: DerleyiciMotoru,
) -> Result<BirDerlemeCiktisi, String> {
    let (v1_yol, v2_yol) = derleyici_dosyalarini_bul(Some(bir_yol))?;
    let derleyici_kodu = match motor {
        DerleyiciMotoru::SifirV1 => v1_derleyiciyi_hazirla(&v1_yol)?,
        DerleyiciMotoru::KendiKendiniDerlemis => {
            let cached = ONBELLEK_B2.get_or_init(|| {
                let rapor = bootstrap_dogrula(&v1_yol, &v2_yol)?;
                if !rapor.b2_esit_b3 {
                    return Err(
                        "Bootstrap sabit nokta dogrulamasi basarisiz (B2 != B3)!".to_string()
                    );
                }
                Ok(rapor.kendi_derleyici_kodu)
            });
            cached.clone()?
        }
    };

    let kaynak = fs::read_to_string(bir_yol)
        .map_err(|e| format!(".bir dosyasi okunamadi ({}): {}", bir_yol.display(), e))?;
    let cikti = derleyici_calistir(&derleyici_kodu, &kaynak)?;

    for (i, &b) in cikti.makine_kodu.iter().enumerate() {
        bellek.yaz_bayt(i as u16, b);
    }

    Ok(cikti)
}

/// Ham makine kodu baytlarini okunabilir saf 0/1 `.bits` dokumune cevirir (`--asm` icin).
pub fn makine_kodunu_bits_yap(baytlar: &[u8]) -> String {
    let mut out = String::new();
    out.push_str("; .bir Derleyicisi tarafindan SIFIR-16 v3 CPU uzerinde uretilen makine kodu\n");
    out.push_str(&format!("; Toplam: {} bayt\n\n", baytlar.len()));
    for (satir_idx, parca) in baytlar.chunks(6).enumerate() {
        let adr = satir_idx * 6;
        let ikili: Vec<String> = parca
            .iter()
            .map(|b| format!("{:02b}_{:06b}", b >> 6, b & 0x3F))
            .collect();
        out.push_str(&format!("{:<56} ; [{}]\n", ikili.join(" "), adr));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calistir_bir_v1(kaynak: &str) -> (Cpu, Bellek, BirDerlemeCiktisi) {
        let v1_yol = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("programs")
            .join("bir_derleyici_v1.sifir");
        let b0 = v1_derleyiciyi_hazirla(&v1_yol).expect("bir_derleyici_v1.sifir derlenemedi");
        assert!(
            b0.len() < KOD_MAKS,
            "Stage 1 derleyici 12 KB'i asti: {} bayt",
            b0.len()
        );

        let cikti = derleyici_calistir(&b0, kaynak).expect(".bir programi derlenemedi");
        let mut bellek = Bellek::yeni_secenekli(false);
        for (i, &b) in cikti.makine_kodu.iter().enumerate() {
            bellek.yaz_bayt(i as u16, b);
        }
        let mut cpu = Cpu::yeni();
        let mut adim = 0u64;
        while !cpu.durdu && adim < 2_000_000 {
            cpu.hizli_adim(&mut bellek).expect("Hedef program CPU hatasi");
            adim += 1;
        }
        assert!(cpu.durdu, "Hedef .bir programi 2M adimda durmadi!");
        (cpu, bellek, cikti)
    }

    #[test]
    fn v1_derleyici_derlenir_ve_boyutu_kucuktur() {
        let v1_yol = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("programs")
            .join("bir_derleyici_v1.sifir");
        let b0 = v1_derleyiciyi_hazirla(&v1_yol).expect("bir_derleyici_v1.sifir derlenemedi");
        assert!(b0.len() > 500 && b0.len() < KOD_MAKS, "Beklenmeyen B0 boyutu: {}", b0.len());
    }

    #[test]
    fn v1_aritmetik_dizi_ve_kontrol_akisi() {
        let kaynak = r#"
            sabit SONUC_ADR = 0x8400
            var toplam
            var i
            bayt b_dizi[8]
            kelime k_dizi[4]

            is ana() {
                # 1..10 arasi cift sayilari topla (2+4+6+8+10 = 30), 7'de devam, 11'de kir
                i = 0
                toplam = 0
                iken 1 {
                    i = i + 1
                    eger i > 10 { kir }
                    eger (i % 2) != 0 { devam }
                    toplam = toplam + i
                }

                # Dizi okuma/yazma + bit kaydirma + mantiksal ve/veya
                b_dizi[3] = 'A'           # 65
                k_dizi[2] = (1 << 8) | 0x34   # 0x0134 = 308

                eger toplam == 30 ve b_dizi[3] == 65 {
                    yaz16(SONUC_ADR, toplam)
                    yaz16(SONUC_ADR + 2, b_dizi[3])
                    yaz16(SONUC_ADR + 4, k_dizi[2])
                } degilse {
                    yaz16(SONUC_ADR, 9999)
                }

                # degilse eger zinciri ve tekli operatorler
                eger 0 veya (5 >= 5 ve !(3 > 4)) {
                    yaz16(SONUC_ADR + 6, mutlak(-42))
                }
            }
        "#;

        let (_cpu, bellek, _cikti) = calistir_bir_v1(kaynak);
        assert_eq!(bellek.oku_u16(0x8400), 30);
        assert_eq!(bellek.oku_u16(0x8402), 65);
        assert_eq!(bellek.oku_u16(0x8404), 0x0134);
        assert_eq!(bellek.oku_u16(0x8406), 42);
    }

    #[test]
    fn v1_fonksiyonlar_yerel_ileri_cagri_ve_ozyineleme() {
        let kaynak = r#"
            sabit OUT = 0x8410

            is ana() {
                # Ileri cagri: fib ve topla asagida tanimli!
                yaz16(OUT, fib(10))
                yaz16(OUT + 2, topla(kare_al(3), kare_al(4)))
            }

            is kare_al(n) {
                don n * n
            }

            is topla(a, b) {
                yerel t
                t = a + b
                don t
            }

            is fib(n) {
                yerel a, b
                eger n <= 1 {
                    don n
                }
                a = fib(n - 1)
                b = fib(n - 2)
                don a + b
            }
        "#;

        let (_cpu, bellek, _cikti) = calistir_bir_v1(kaynak);
        assert_eq!(bellek.oku_u16(0x8410), 55); // fib(10) = 55!
        assert_eq!(bellek.oku_u16(0x8412), 25); // 3^2 + 4^2 = 25!
    }

    #[test]
    fn v1_metin_sabiti_ve_donanim_gpu_fp_korumasi() {
        let kaynak = r#"
            sabit OUT = 0x8420

            is str_uzunluk(p) {
                yerel n
                n = 0
                iken oku8(p + n) != 0 {
                    n = n + 1
                }
                don n
            }

            is cizim_testi(x, y) {
                yerel korunan
                korunan = 777
                sil()
                piksel(x, y)
                kutu(10, 10, 8, 8)
                cizgi(0, 0, 5, 5)
                dolu(20, 20, 4, 4)
                # 4 argumanli GPU komutlarindan sonra yerel degisken (R3/FP) bozulmamali!
                yaz16(OUT, korunan)
                yaz16(OUT + 2, piksel_oku(x, y))
                yaz16(OUT + 4, piksel_oku(21, 21))
                yaz16(OUT + 6, str_uzunluk("MERHABA"))
            }

            is ana() {
                cizim_testi(3, 4)
            }
        "#;

        let (_cpu, bellek, _cikti) = calistir_bir_v1(kaynak);
        assert_eq!(bellek.oku_u16(0x8420), 777);
        assert_eq!(bellek.oku_u16(0x8422), 1);
        assert_eq!(bellek.oku_u16(0x8424), 1);
        assert_eq!(bellek.oku_u16(0x8426), 7);
    }

    #[test]
    fn v1_hata_satiri_raporlar() {
        let v1_yol = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("programs")
            .join("bir_derleyici_v1.sifir");
        let b0 = v1_derleyiciyi_hazirla(&v1_yol).unwrap();

        let hatali = "is ana() {\n    var_yok = 5\n}\n";
        let err = derleyici_calistir(&b0, hatali).unwrap_err();
        assert!(err.contains("Satir 2"), "Beklenen satir 2, gelen: {}", err);
        assert!(err.contains("Hata #5"), "Beklenen Hata #5, gelen: {}", err);
    }

    #[test]
    fn bootstrap_uc_asama_bit_birebir_sabit_nokta() {
        let kok = Path::new(env!("CARGO_MANIFEST_DIR")).join("programs");
        let v1_yol = kok.join("bir_derleyici_v1.sifir");
        let v2_yol = kok.join("bir_derleyici.bir");

        let rapor = bootstrap_dogrula(&v1_yol, &v2_yol).expect("3-asamali bootstrap basarisiz!");
        assert!(
            rapor.b1_esit_b2,
            "Stage 1 (.sifir) ve Stage 2 (.bir) farkli kod uretti! ({} vs {})",
            rapor.b1_bayt, rapor.b2_bayt
        );
        assert!(
            rapor.b2_esit_b3,
            "Self-hosting sabit nokta tutmadi (B2 != B3)!"
        );
        assert_eq!(rapor.b1_hash, rapor.b2_hash);
        assert_eq!(rapor.b2_hash, rapor.b3_hash);

        // Kendi kendini derlemis B2 ile gercek bir `.bir` programini derle ve calistir!
        let test_prog = r#"
            sabit OUT = 0x8430
            is fakt(n) {
                eger n <= 1 { don 1 }
                don n * fakt(n - 1)
            }
            is ana() {
                yaz16(OUT, fakt(7))
            }
        "#;
        let cikti = derleyici_calistir(&rapor.kendi_derleyici_kodu, test_prog)
            .expect("Self-hosted B2 test programini derleyemedi");
        let mut bellek = Bellek::yeni_secenekli(false);
        for (i, &b) in cikti.makine_kodu.iter().enumerate() {
            bellek.yaz_bayt(i as u16, b);
        }
        let mut cpu = Cpu::yeni();
        let mut adim = 0u64;
        while !cpu.durdu && adim < 500_000 {
            cpu.hizli_adim(&mut bellek).unwrap();
            adim += 1;
        }
        assert!(cpu.durdu);
        assert_eq!(bellek.oku_u16(0x8430), 5040); // 7! = 5040!
    }

    #[test]
    fn ornek_bir_programlari_v1_ve_v2_ile_birebir_derlenir_ve_cizer() {
        let kok = Path::new(env!("CARGO_MANIFEST_DIR")).join("programs");
        let v1_yol = kok.join("bir_derleyici_v1.sifir");
        let v2_yol = kok.join("bir_derleyici.bir");

        let b0 = v1_derleyiciyi_hazirla(&v1_yol).unwrap();
        let rapor = bootstrap_dogrula(&v1_yol, &v2_yol).unwrap();
        assert!(rapor.b2_esit_b3);

        for dosya in ["11_merhaba_bir.bir", "12_yildiz_oyunu.bir"] {
            let kaynak = fs::read_to_string(kok.join(dosya)).unwrap();
            let c_v1 = derleyici_calistir(&b0, &kaynak).unwrap();
            let c_v2 = derleyici_calistir(&rapor.kendi_derleyici_kodu, &kaynak).unwrap();
            assert_eq!(
                c_v1.makine_kodu, c_v2.makine_kodu,
                "{} icin v1 (.sifir) ve v2 (.bir) derleyicisi farkli cikti uretti!",
                dosya
            );

            let mut bellek = Bellek::yeni_secenekli(false);
            for (i, &b) in c_v2.makine_kodu.iter().enumerate() {
                bellek.yaz_bayt(i as u16, b);
            }
            let mut cpu = Cpu::yeni();
            let mut kare = 0usize;
            let mut adim = 0u64;
            while kare < 10 && !cpu.durdu && adim < 500_000 {
                let s = cpu.hizli_adim(&mut bellek).unwrap();
                adim += 1;
                if s.kare_bekle {
                    kare += 1;
                }
            }
            assert_eq!(kare, 10, "{} 10 kare uretemedi!", dosya);
            assert!(
                bellek.yanik_piksel_sayisi() > 100,
                "{} ekrana yeterli piksel cizmedi!",
                dosya
            );
        }
    }
}
