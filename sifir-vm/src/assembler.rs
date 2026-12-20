//! SIFIR-ASM v3.0 — 64 Komut + 2-Bit Kosul Oneki + Veri Direktifleri (2-Gecisli Cevirici)
//!
//! Desteklenen ozellikler:
//! - Tum 64 islemci komutu (0..63)
//! - Herhangi bir komutun basina 2-bit kosul oneki:
//!     `?ESIT`  (01: sadece Z==1 ise calistir)
//!     `?DEGIL` (10: sadece Z==0 ise calistir)
//!     `?KUCUK` (11: sadece C==1 ise calistir)
//! - Tasarim B paketli 1/2/3 cepli yazmac bayti (`TOPLA3 R0, R1, R2` -> 2 bayt!)
//! - Veri direktifleri:
//!     `BAYT 1100_1100b, 0`   (8-bit ham baytlar)
//!     `KELIME -40, 40, ETIK` (16-bit Big-Endian kelimeler veya etiket adresleri)
//!     `BOSLUK 128`           (RAM'de N adet sifir bayti ayirir)
//!     `METIN "SIFIR-OS"`     (SIFIR-KOD karakter dizisi + sonunda 0!)

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::bellek::Bellek;
use crate::cpu::*;

#[derive(Debug, Clone)]
pub struct UretilenSatir {
    pub adres: u16,
    pub baytlar: Vec<u8>,
    pub kaynak_satir: String,
}

#[derive(Debug, Clone)]
pub struct DerlemeSonucu {
    pub satirlar: Vec<UretilenSatir>,
    pub etiketler: Vec<(String, u16)>,
    pub toplam_bayt: usize,
}

impl DerlemeSonucu {
    pub fn bits_metnine_cevir(&self) -> String {
        let mut cikti = String::new();
        cikti.push_str("; SIFIR-ASM v3 tarafindan uretilen saf 0/1 makine kodu ([KK][CCCCCC])\n");
        let mut beklenen_adres: Option<u16> = None;

        for s in &self.satirlar {
            if s.baytlar.is_empty() {
                continue;
            }
            if beklenen_adres != Some(s.adres) {
                cikti.push_str(&format!(
                    "\n@{:08b}_{:08b}  ; Cekmece {}\n",
                    s.adres >> 8,
                    s.adres & 0xFF,
                    s.adres
                ));
            }
            if s.baytlar.len() > 8 {
                cikti.push_str(&format!(
                    "; [{}] {} ({} bayt)\n",
                    s.adres,
                    s.kaynak_satir,
                    s.baytlar.len()
                ));
            } else {
                let ikili: Vec<String> = s
                    .baytlar
                    .iter()
                    .map(|b| format!("{:02b}_{:06b}", b >> 6, b & 0x3F))
                    .collect();
                cikti.push_str(&format!(
                    "{:<44} ; [{}] {}\n",
                    ikili.join(" "),
                    s.adres,
                    s.kaynak_satir
                ));
            }
            beklenen_adres = Some(s.adres.wrapping_add(s.baytlar.len() as u16));
        }

        cikti
    }

    /// 0x0000'dan baslayip `max_adres` altindaki tum uretilmis kod/veri baytlarini duz dilim olarak dondurur.
    pub fn kod_bolgesini_al(&self, max_adres: u16) -> Vec<u8> {
        let mut en_buyuk: usize = 0;
        for s in &self.satirlar {
            let bas = s.adres as usize;
            let bit = bas + s.baytlar.len();
            if bas < max_adres as usize && bit <= max_adres as usize && bit > en_buyuk {
                en_buyuk = bit;
            }
        }
        let mut out = vec![0u8; en_buyuk];
        for s in &self.satirlar {
            let bas = s.adres as usize;
            let bit = bas + s.baytlar.len();
            if bas < max_adres as usize && bit <= max_adres as usize {
                out[bas..bit].copy_from_slice(&s.baytlar);
            }
        }
        out
    }
}

enum HamSatir {
    AdresDegistir { yeni_adres: u16 },
    Komut {
        satir_no: usize,
        kaynak: String,
        kosul: u8,
        isim: String,
        argumanlar: Vec<String>,
        ham_metin: Option<String>,
    },
}

pub fn dosyadan_derle_ve_yukle(yol: &Path, bellek: &mut Bellek) -> Result<DerlemeSonucu, String> {
    let icerik = fs::read_to_string(yol)
        .map_err(|e| format!("Assembly dosyasi okunamadi ({}): {}", yol.display(), e))?;
    let sonuc = derle(&icerik)?;
    bellege_yaz(&sonuc, bellek);
    Ok(sonuc)
}

pub fn bellege_yaz(sonuc: &DerlemeSonucu, bellek: &mut Bellek) {
    for satir in &sonuc.satirlar {
        let mut adr = satir.adres;
        for &b in &satir.baytlar {
            bellek.yaz_bayt(adr, b);
            adr = adr.wrapping_add(1);
        }
    }
}

/// Tirnak disindaki `;` yorum kismini temizler (hem "..." hem '...' icini korur).
fn yorumu_at(satir: &str) -> &str {
    let mut cift_tirnak = false;
    let mut tek_tirnak = false;
    let mut kacis = false;
    for (i, ch) in satir.char_indices() {
        if kacis {
            kacis = false;
            continue;
        }
        if (cift_tirnak || tek_tirnak) && ch == '\\' {
            kacis = true;
            continue;
        }
        match ch {
            '"' if !tek_tirnak => cift_tirnak = !cift_tirnak,
            '\'' if !cift_tirnak => tek_tirnak = !tek_tirnak,
            ';' if !cift_tirnak && !tek_tirnak => return &satir[..i],
            _ => {}
        }
    }
    satir
}

/// ASCII metin icindeki kacis dizilerini (\n, \r, \t, \", \\) cozer.
fn ascii_metin_coz(metin: &str, satir_no: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(metin.len() + 1);
    let mut chars = metin.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            let sonraki = chars.next().ok_or_else(|| {
                format!("Satir {}: ASCII metni yarim kacis karakteriyle bitiyor.", satir_no)
            })?;
            let b = match sonraki {
                'n' => b'\n',
                'r' => b'\r',
                't' => b'\t',
                '0' => 0,
                '"' => b'"',
                '\'' => b'\'',
                '\\' => b'\\',
                diger => {
                    return Err(format!(
                        "Satir {}: Bilinmeyen ASCII kacis dizisi '\\{}'.",
                        satir_no, diger
                    ))
                }
            };
            out.push(b);
        } else if ch.is_ascii() {
            out.push(ch as u8);
        } else {
            return Err(format!(
                "Satir {}: ASCII direktifinde ASCII disi karakter: '{}'",
                satir_no, ch
            ));
        }
    }
    out.push(0);
    Ok(out)
}

/// SIFIR-KOD karakter kodlamasi (`METIN "..."` direktifi icin).
pub fn metin_karakter_kodu(ch: char) -> Result<u8, String> {
    match ch {
        'a'..='z' => Ok((ch as u8) - b'a' + 1),
        'A'..='Z' => Ok((ch as u8) - b'A' + 1),
        'ı' | 'İ' => Ok(9),
        ' ' => Ok(27),
        '!' => Ok(30),
        '-' => Ok(35),
        ':' => Ok(36),
        '.' => Ok(37),
        '0'..='9' => Ok(40 + ((ch as u8) - b'0')),
        diger => Err(format!("METIN icinde desteklenmeyen karakter: '{}'", diger)),
    }
}

pub fn derle(kaynak: &str) -> Result<DerlemeSonucu, String> {
    let mut etiket_haritasi: HashMap<String, u16> = HashMap::new();
    let mut etiket_sirasi: Vec<(String, u16)> = Vec::new();
    let mut ayristirilmis: Vec<HamSatir> = Vec::new();

    // =================================================================
    // 1. GECIS: Etiketlerin tam cekmece numaralarini hesapla
    // =================================================================
    let mut adres: u16 = 0;

    for (idx, ham) in kaynak.lines().enumerate() {
        let satir_no = idx + 1;
        let temiz = yorumu_at(ham).trim();
        if temiz.is_empty() {
            continue;
        }

        if let Some(adr_str) = temiz.strip_prefix('@') {
            let yeni = deger_veya_etiket_16(adr_str.trim(), &etiket_haritasi, satir_no)?;
            adres = yeni;
            ayristirilmis.push(HamSatir::AdresDegistir { yeni_adres: yeni });
            continue;
        }

        // Derleme zamani sabiti: TANIM AD = DEGER
        if let Some(tanim_kismi) = temiz
            .strip_prefix("TANIM ")
            .or_else(|| temiz.strip_prefix("tanim "))
            .or_else(|| temiz.strip_prefix("TANIM\t"))
            .or_else(|| temiz.strip_prefix("tanim\t"))
        {
            let (ad_ham, deg_ham) = tanim_kismi.split_once('=').ok_or_else(|| {
                format!(
                    "Satir {}: TANIM direktifi 'TANIM AD = DEGER' seklinde yazilmalidir.",
                    satir_no
                )
            })?;
            let ad = etiket_dogrula(ad_ham.trim(), satir_no)?;
            if etiket_haritasi.contains_key(&ad) {
                return Err(format!(
                    "Satir {}: '{}' sabiti/etiketi daha once tanimlanmis!",
                    satir_no, ad
                ));
            }
            let deger = deger_veya_etiket_16(deg_ham.trim(), &etiket_haritasi, satir_no)?;
            etiket_haritasi.insert(ad, deger);
            continue;
        }

        // Satir basindaki etiketleri oku (orn. "DONGU:" veya "DONGU: OKU R2, R1")
        let mut kalan = temiz;
        while let Some((sol, sag)) = kalan.split_once(':') {
            let aday = sol.trim();
            if aday.contains(' ') || aday.contains('"') || aday.contains('\'') || aday.is_empty() {
                break;
            }
            let etiket = etiket_dogrula(aday, satir_no)?;
            if etiket_haritasi.contains_key(&etiket) {
                return Err(format!(
                    "Satir {}: '{}' etiketi daha once tanimlanmis!",
                    satir_no, etiket
                ));
            }
            etiket_haritasi.insert(etiket.clone(), adres);
            etiket_sirasi.push((etiket, adres));
            kalan = sag.trim();
        }

        if kalan.is_empty() {
            continue;
        }

        // Opsiyonel 2-bit kosul oneki (?ESIT / ?DEGIL / ?KUCUK)
        let (kosul, komut_kismi) = kosul_oneki_ayir(kalan, satir_no)?;
        let (isim, argumanlar, ham_metin) = komut_parcala(komut_kismi, satir_no)?;

        if kosul != KOSUL_HER_ZAMAN
            && matches!(isim.as_str(), "BAYT" | "KELIME" | "BOSLUK" | "METIN" | "ASCII")
        {
            return Err(format!(
                "Satir {}: Veri direktifi '{}' onune kosul oneki konulamaz.",
                satir_no, isim
            ));
        }

        let boyut = komut_boyutu(
            &isim,
            &argumanlar,
            ham_metin.as_deref(),
            &etiket_haritasi,
            satir_no,
        )?;
        adres = adres.wrapping_add(boyut as u16);

        ayristirilmis.push(HamSatir::Komut {
            satir_no,
            kaynak: kalan.to_string(),
            kosul,
            isim,
            argumanlar,
            ham_metin,
        });
    }

    // =================================================================
    // 2. GECIS: Tum komutlari ve verileri gercek 0/1 baytlarina cevir
    // =================================================================
    let mut adres: u16 = 0;
    let mut satirlar = Vec::new();
    let mut toplam_bayt = 0usize;

    for oge in ayristirilmis {
        match oge {
            HamSatir::AdresDegistir { yeni_adres } => {
                adres = yeni_adres;
            }
            HamSatir::Komut {
                satir_no,
                kaynak,
                kosul,
                isim,
                argumanlar,
                ham_metin,
            } => {
                let baytlar = komut_kodla(
                    kosul,
                    &isim,
                    &argumanlar,
                    ham_metin.as_deref(),
                    &etiket_haritasi,
                    satir_no,
                )?;
                toplam_bayt += baytlar.len();
                let sonraki = adres.wrapping_add(baytlar.len() as u16);
                satirlar.push(UretilenSatir {
                    adres,
                    baytlar,
                    kaynak_satir: kaynak,
                });
                adres = sonraki;
            }
        }
    }

    Ok(DerlemeSonucu {
        satirlar,
        etiketler: etiket_sirasi,
        toplam_bayt,
    })
}

fn kosul_oneki_ayir(satir: &str, satir_no: usize) -> Result<(u8, &str), String> {
    if !satir.starts_with('?') {
        return Ok((KOSUL_HER_ZAMAN, satir));
    }
    let mut parcalar = satir.splitn(2, |c: char| c.is_whitespace());
    let onek = parcalar.next().unwrap_or("").to_ascii_uppercase();
    let kalan = parcalar.next().unwrap_or("").trim();
    if kalan.is_empty() {
        return Err(format!(
            "Satir {}: '{}' kosul onekinden sonra bir komut gelmelidir.",
            satir_no, onek
        ));
    }
    let kod = match onek.as_str() {
        "?ESIT" | "?E" | "?S" => KOSUL_ESIT,
        "?DEGIL" | "?D" | "?SD" => KOSUL_DEGIL,
        "?KUCUK" | "?K" => KOSUL_KUCUK,
        _ => {
            return Err(format!(
                "Satir {}: Bilinmeyen kosul oneki '{}'. Gecerli onekler: ?ESIT, ?DEGIL, ?KUCUK.",
                satir_no, onek
            ))
        }
    };
    Ok((kod, kalan))
}

fn etiket_dogrula(ad: &str, satir_no: usize) -> Result<String, String> {
    if !ad.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(format!(
            "Satir {}: Gecersiz etiket adi '{}'. Sadece harf, rakam ve '_' kullan.",
            satir_no, ad
        ));
    }
    Ok(ad.to_ascii_uppercase())
}

fn komut_parcala(satir: &str, satir_no: usize) -> Result<(String, Vec<String>, Option<String>), String> {
    let mut parcalar = satir.splitn(2, |c: char| c.is_whitespace());
    let isim = parcalar.next().unwrap_or("").to_ascii_uppercase();
    let kalan = parcalar.next().unwrap_or("").trim();

    if isim == "METIN" || isim == "ASCII" {
        if !(kalan.starts_with('"') && kalan.ends_with('"') && kalan.len() >= 2) {
            return Err(format!(
                "Satir {}: {} direktifi tirnak icinde yazilmalidir (ornek: {} \"SIFIR-OS\").",
                satir_no, isim, isim
            ));
        }
        let icerik = kalan[1..kalan.len() - 1].to_string();
        return Ok((isim, Vec::new(), Some(icerik)));
    }

    if kalan.is_empty() {
        return Ok((isim, Vec::new(), None));
    }

    // Tek tirnak icindeki virgulleri (orn. ',') bozmadan argumanlari bol
    let mut argumanlar = Vec::new();
    let mut parca = String::new();
    let mut tek_tirnak = false;
    let mut kacis = false;
    for ch in kalan.chars() {
        if kacis {
            parca.push(ch);
            kacis = false;
            continue;
        }
        if tek_tirnak && ch == '\\' {
            parca.push(ch);
            kacis = true;
            continue;
        }
        if ch == '\'' {
            tek_tirnak = !tek_tirnak;
            parca.push(ch);
            continue;
        }
        if ch == ',' && !tek_tirnak {
            let t = parca.trim().to_string();
            if !t.is_empty() {
                argumanlar.push(t);
            }
            parca.clear();
        } else {
            parca.push(ch);
        }
    }
    let son = parca.trim().to_string();
    if !son.is_empty() {
        argumanlar.push(son);
    }
    Ok((isim, argumanlar, None))
}

fn isimden_opcode(isim: &str) -> Option<u8> {
    match isim {
        "DUR" => Some(OP_DUR),
        "YUKLE" => Some(OP_YUKLE),
        "YAZ" => Some(OP_YAZ),
        "TOPLA" => Some(OP_TOPLA),
        "OKU" => Some(OP_OKU),
        "ARTIR" => Some(OP_ARTIR),
        "AZALT" => Some(OP_AZALT),
        "ATLA_SD" => Some(OP_ATLA_SD),
        "CAGIR" => Some(OP_CAGIR),
        "DON" => Some(OP_DON),
        "ATLA_S" => Some(OP_ATLA_S),
        "ESITSE_ATLA" => Some(OP_ESITSE_ATLA),
        "ATLA" => Some(OP_ATLA),
        "BOS" => Some(OP_BOS),
        "ATLA_REG" => Some(OP_ATLA_REG),
        "CAGIR_REG" => Some(OP_CAGIR_REG),
        "KOPYALA" => Some(OP_KOPYALA),
        "TAKAS" => Some(OP_TAKAS),
        "OKU16" => Some(OP_OKU16),
        "YAZ16" => Some(OP_YAZ16),
        "YIGINA_AT" => Some(OP_YIGINA_AT),
        "YIGINDAN_AL" => Some(OP_YIGINDAN_AL),
        "SP_OKU" => Some(OP_SP_OKU),
        "SP_YAZ" => Some(OP_SP_YAZ),
        "CIKAR" => Some(OP_CIKAR),
        "CARP" => Some(OP_CARP),
        "BOL" => Some(OP_BOL),
        "MOD" => Some(OP_MOD),
        "KARSILASTIR" => Some(OP_KARSILASTIR),
        "KARSILASTIR_S" => Some(OP_KARSILASTIR_S),
        "NEGATIF" => Some(OP_NEGATIF),
        "MUTLAK" => Some(OP_MUTLAK),
        "VE" => Some(OP_VE),
        "VEYA" => Some(OP_VEYA),
        "OZEL_VEYA" => Some(OP_OZEL_VEYA),
        "DEGIL" => Some(OP_DEGIL),
        "SOLA_KAYDIR" => Some(OP_SOLA_KAYDIR),
        "SAGA_KAYDIR" => Some(OP_SAGA_KAYDIR),
        "BIT_AC" => Some(OP_BIT_AC),
        "BIT_TEST" => Some(OP_BIT_TEST),
        "ATLA_ESIT" => Some(OP_ATLA_ESIT),
        "ATLA_DEGIL" => Some(OP_ATLA_DEGIL),
        "ATLA_KUCUK" => Some(OP_ATLA_KUCUK),
        "ATLA_BUYUK" => Some(OP_ATLA_BUYUK),
        "OKU_OFSET" => Some(OP_OKU_OFSET),
        "YAZ_OFSET" => Some(OP_YAZ_OFSET),
        "TOPLA3" => Some(OP_TOPLA3),
        "CIKAR3" => Some(OP_CIKAR3),
        "EKRAN_SIL" => Some(OP_EKRAN_SIL),
        "PIKSEL_YAK" => Some(OP_PIKSEL_YAK),
        "PIKSEL_SONDUR" => Some(OP_PIKSEL_SONDUR),
        "PIKSEL_OKU" => Some(OP_PIKSEL_OKU),
        "CIZGI_CIZ" => Some(OP_CIZGI_CIZ),
        "KUTU_CIZ" => Some(OP_KUTU_CIZ),
        "KUTU_DOLDUR" => Some(OP_KUTU_DOLDUR),
        "KARE_BEKLE" => Some(OP_KARE_BEKLE),
        "RASTGELE" => Some(OP_RASTGELE),
        "ZAMAN_OKU" => Some(OP_ZAMAN_OKU),
        "TUS_DURUMU" => Some(OP_TUS_DURUMU),
        "SES_CAL" => Some(OP_SES_CAL),
        "BLOK_KOPYALA" => Some(OP_BLOK_KOPYALA),
        "BLOK_DOLDUR" => Some(OP_BLOK_DOLDUR),
        "EKRAN_GUNCELLE" => Some(OP_EKRAN_GUNCELLE),
        "SINUS" => Some(OP_SINUS),
        _ => None,
    }
}

fn komut_boyutu(
    isim: &str,
    args: &[String],
    ham_metin: Option<&str>,
    etiketler: &HashMap<String, u16>,
    satir_no: usize,
) -> Result<usize, String> {
    match isim {
        "BAYT" => {
            if args.is_empty() {
                return Err(format!("Satir {}: BAYT en az 1 deger ister.", satir_no));
            }
            Ok(args.len())
        }
        "KELIME" => {
            if args.is_empty() {
                return Err(format!("Satir {}: KELIME en az 1 deger ister.", satir_no));
            }
            Ok(args.len() * 2)
        }
        "BOSLUK" => {
            arg_sayisi_kontrol(isim, args, 1, satir_no)?;
            let adet = deger_veya_etiket_16(&args[0], etiketler, satir_no)? as usize;
            Ok(adet)
        }
        "METIN" => {
            let m = ham_metin.unwrap_or("");
            Ok(m.chars().count() + 1) // Sonuna 0 bayti eklenir
        }
        "ASCII" => {
            let m = ham_metin.unwrap_or("");
            Ok(ascii_metin_coz(m, satir_no)?.len())
        }
        _ => {
            let op = isimden_opcode(isim).ok_or_else(|| {
                format!("Satir {}: Bilinmeyen komut '{}'. SOZLUK.md'ye bak!", satir_no, isim)
            })?;
            Ok(1 + ek_bayt_sayisi(op))
        }
    }
}

fn arg_sayisi_kontrol(
    isim: &str,
    args: &[String],
    beklenen: usize,
    satir_no: usize,
) -> Result<(), String> {
    if args.len() != beklenen {
        return Err(format!(
            "Satir {}: {} komutu {} parametre ister, ama {} tane verildi.",
            satir_no,
            isim,
            beklenen,
            args.len()
        ));
    }
    Ok(())
}

fn komut_kodla(
    kosul: u8,
    isim: &str,
    args: &[String],
    ham_metin: Option<&str>,
    etiketler: &HashMap<String, u16>,
    satir_no: usize,
) -> Result<Vec<u8>, String> {
    // Veri direktifleri
    match isim {
        "BAYT" => {
            let mut out = Vec::with_capacity(args.len());
            for a in args {
                out.push(deger_veya_etiket_8(a, etiketler, satir_no)?);
            }
            return Ok(out);
        }
        "KELIME" => {
            let mut out = Vec::with_capacity(args.len() * 2);
            for a in args {
                let v = deger_veya_etiket_16(a, etiketler, satir_no)?;
                out.push((v >> 8) as u8);
                out.push((v & 0xFF) as u8);
            }
            return Ok(out);
        }
        "BOSLUK" => {
            let adet = deger_veya_etiket_16(&args[0], etiketler, satir_no)? as usize;
            return Ok(vec![0u8; adet]);
        }
        "METIN" => {
            let m = ham_metin.unwrap_or("");
            let mut out = Vec::with_capacity(m.chars().count() + 1);
            for ch in m.chars() {
                let kod = metin_karakter_kodu(ch)
                    .map_err(|e| format!("Satir {}: {}", satir_no, e))?;
                out.push(kod);
            }
            out.push(0); // Metin sonu isareti
            return Ok(out);
        }
        "ASCII" => {
            let m = ham_metin.unwrap_or("");
            return ascii_metin_coz(m, satir_no);
        }
        _ => {}
    }

    let op = isimden_opcode(isim).unwrap();
    let b0 = komut_bayti_paketle(kosul, op);

    match op {
        // --- 0 parametreli (1 bayt) ---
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
        | OP_EKRAN_GUNCELLE => {
            arg_sayisi_kontrol(isim, args, 0, satir_no)?;
            Ok(vec![b0])
        }

        // --- 1 cepli (2 bayt) ---
        OP_ATLA_REG
        | OP_CAGIR_REG
        | OP_YIGINA_AT
        | OP_YIGINDAN_AL
        | OP_SP_OKU
        | OP_SP_YAZ
        | OP_NEGATIF
        | OP_MUTLAK
        | OP_DEGIL
        | OP_RASTGELE
        | OP_ZAMAN_OKU => {
            arg_sayisi_kontrol(isim, args, 1, satir_no)?;
            let r1 = cep_coz(&args[0], satir_no)?;
            Ok(vec![b0, cep_bayti_paketle(r1, 0)])
        }

        // --- 2 cepli (2 bayt — Tasarim B!) ---
        OP_YAZ
        | OP_TOPLA
        | OP_OKU
        | OP_KOPYALA
        | OP_TAKAS
        | OP_OKU16
        | OP_YAZ16
        | OP_CIKAR
        | OP_CARP
        | OP_BOL
        | OP_MOD
        | OP_KARSILASTIR
        | OP_VE
        | OP_VEYA
        | OP_OZEL_VEYA
        | OP_BIT_AC
        | OP_BIT_TEST
        | OP_PIKSEL_YAK
        | OP_PIKSEL_SONDUR
        | OP_SES_CAL
        | OP_SINUS => {
            arg_sayisi_kontrol(isim, args, 2, satir_no)?;
            let r1 = cep_coz(&args[0], satir_no)?;
            let r2 = cep_coz(&args[1], satir_no)?;
            Ok(vec![b0, cep_bayti_paketle(r1, r2)])
        }

        // --- 3 cepli (2 bayt — Tasarim B 3. koltuk!) ---
        OP_TOPLA3 | OP_CIKAR3 | OP_PIKSEL_OKU => {
            arg_sayisi_kontrol(isim, args, 3, satir_no)?;
            let r1 = cep_coz(&args[0], satir_no)?;
            let r2 = cep_coz(&args[1], satir_no)?;
            let r3 = cep_coz(&args[2], satir_no)?;
            Ok(vec![b0, cep_bayti_paketle3(r1, r2, r3)])
        }

        // --- 1 cep + 8-bit sabit (3 bayt) ---
        OP_ARTIR
        | OP_AZALT
        | OP_KARSILASTIR_S
        | OP_SOLA_KAYDIR
        | OP_SAGA_KAYDIR
        | OP_TUS_DURUMU => {
            arg_sayisi_kontrol(isim, args, 2, satir_no)?;
            let r1 = cep_coz(&args[0], satir_no)?;
            let imm8 = deger_veya_etiket_8(&args[1], etiketler, satir_no)?;
            Ok(vec![b0, cep_bayti_paketle(r1, 0), imm8])
        }

        // --- 2 cep + 8-bit ofset (3 bayt) ---
        OP_OKU_OFSET | OP_YAZ_OFSET => {
            arg_sayisi_kontrol(isim, args, 3, satir_no)?;
            let r1 = cep_coz(&args[0], satir_no)?;
            let r2 = cep_coz(&args[1], satir_no)?;
            let ofset = deger_veya_etiket_8(&args[2], etiketler, satir_no)?;
            Ok(vec![b0, cep_bayti_paketle(r1, r2), ofset])
        }

        // --- 16-bit adres / etiket (3 bayt) ---
        OP_CAGIR | OP_ATLA | OP_ATLA_ESIT | OP_ATLA_DEGIL | OP_ATLA_KUCUK | OP_ATLA_BUYUK => {
            arg_sayisi_kontrol(isim, args, 1, satir_no)?;
            let adr = deger_veya_etiket_16(&args[0], etiketler, satir_no)?;
            Ok(vec![b0, (adr >> 8) as u8, (adr & 0xFF) as u8])
        }

        // --- 1 cep + 16-bit deger/etiket (4 bayt) ---
        OP_YUKLE | OP_ATLA_SD | OP_ATLA_S => {
            arg_sayisi_kontrol(isim, args, 2, satir_no)?;
            let r1 = cep_coz(&args[0], satir_no)?;
            let val = deger_veya_etiket_16(&args[1], etiketler, satir_no)?;
            Ok(vec![
                b0,
                cep_bayti_paketle(r1, 0),
                (val >> 8) as u8,
                (val & 0xFF) as u8,
            ])
        }

        // --- 1 cep + 8-bit sabit + 16-bit adres (5 bayt) ---
        OP_ESITSE_ATLA => {
            arg_sayisi_kontrol(isim, args, 3, satir_no)?;
            let r1 = cep_coz(&args[0], satir_no)?;
            let imm8 = deger_veya_etiket_8(&args[1], etiketler, satir_no)?;
            let adr = deger_veya_etiket_16(&args[2], etiketler, satir_no)?;
            Ok(vec![
                b0,
                cep_bayti_paketle(r1, 0),
                imm8,
                (adr >> 8) as u8,
                (adr & 0xFF) as u8,
            ])
        }

        _ => unreachable!(),
    }
}

fn cep_coz(metin: &str, satir_no: usize) -> Result<u8, String> {
    match metin.trim().to_ascii_uppercase().as_str() {
        "R0" => Ok(0),
        "R1" => Ok(1),
        "R2" => Ok(2),
        "R3" => Ok(3),
        diger => Err(format!(
            "Satir {}: Gecersiz cep '{}'. Sadece R0, R1, R2 veya R3 var.",
            satir_no, diger
        )),
    }
}

fn deger_veya_etiket_16(
    metin: &str,
    etiketler: &HashMap<String, u16>,
    satir_no: usize,
) -> Result<u16, String> {
    let temiz = metin.trim();
    if !(temiz.starts_with('\'') && temiz.ends_with('\'')) {
        let buyuk = temiz.to_ascii_uppercase();
        if let Some(&adres) = etiketler.get(&buyuk) {
            return Ok(adres);
        }
    }
    sayi_coz_16(temiz, satir_no).map_err(|_| {
        format!(
            "Satir {}: '{}' ne gecerli bir sayi ne de tanimli bir etiket!",
            satir_no, temiz
        )
    })
}

fn deger_veya_etiket_8(
    metin: &str,
    etiketler: &HashMap<String, u16>,
    satir_no: usize,
) -> Result<u8, String> {
    let v = deger_veya_etiket_16(metin, etiketler, satir_no)?;
    if v > 255 {
        return Err(format!(
            "Satir {}: '{}' ({}) degeri 1 bayta (0..255) sigmiyor!",
            satir_no, metin, v
        ));
    }
    Ok(v as u8)
}

fn sayi_coz_16(metin: &str, satir_no: usize) -> Result<u16, String> {
    let ham = metin.trim();
    if ham.is_empty() {
        return Err(format!("Satir {}: Bos sayi degeri.", satir_no));
    }

    // ASCII karakter sabiti: 'A', ' ', ',', '\n', '\r', '\t', '\'', '\\'
    if ham.starts_with('\'') && ham.ends_with('\'') && ham.len() >= 3 {
        let ic = &ham[1..ham.len() - 1];
        let mut chars = ic.chars();
        let ilk = chars.next().unwrap();
        if ilk == '\\' {
            let kacis = chars.next().ok_or_else(|| {
                format!("Satir {}: Gecersiz karakter sabiti '{}'.", satir_no, metin)
            })?;
            if chars.next().is_some() {
                return Err(format!(
                    "Satir {}: Karakter sabiti tek karakter olmalidir '{}'.",
                    satir_no, metin
                ));
            }
            let b = match kacis {
                'n' => b'\n',
                'r' => b'\r',
                't' => b'\t',
                '0' => 0,
                '\'' => b'\'',
                '"' => b'"',
                '\\' => b'\\',
                _ => {
                    return Err(format!(
                        "Satir {}: Bilinmeyen karakter kacisi '{}'.",
                        satir_no, metin
                    ))
                }
            };
            return Ok(b as u16);
        } else if chars.next().is_none() && ilk.is_ascii() {
            return Ok(ilk as u8 as u16);
        } else {
            return Err(format!(
                "Satir {}: Gecersiz ASCII karakter sabiti '{}'.",
                satir_no, metin
            ));
        }
    }

    let temiz = ham.replace('_', "");

    // Negatif isaretli 16-bit sayi (ornek: -40 -> Two's Complement u16)
    if temiz.starts_with('-') {
        let v = temiz
            .parse::<i16>()
            .map_err(|_| format!("Satir {}: Gecersiz negatif 16-bit sayi '{}'.", satir_no, metin))?;
        return Ok(v as u16);
    }

    if let Some(hex) = temiz
        .strip_prefix("0x")
        .or_else(|| temiz.strip_prefix("0X"))
    {
        return u16::from_str_radix(hex, 16)
            .map_err(|_| format!("Satir {}: Gecersiz hex sayi '{}'.", satir_no, metin));
    }

    if let Some(ikili) = temiz
        .strip_prefix("0b")
        .or_else(|| temiz.strip_prefix("0B"))
        .or_else(|| temiz.strip_suffix('b'))
        .or_else(|| temiz.strip_suffix('B'))
    {
        return u16::from_str_radix(ikili, 2)
            .map_err(|_| format!("Satir {}: Gecersiz ikili sayi '{}'.", satir_no, metin));
    }

    temiz
        .parse::<u16>()
        .map_err(|_| format!("Satir {}: Gecersiz 16-bit sayi '{}' (0..65535).", satir_no, metin))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tum_64_komut_derlenir_ve_calisir() {
        // 64 komutun tamamini iceren kapsamli duman + dogruluk testi!
        let kaynak = r#"
            ; Grup 0 & 2 & 3 & 4 & 5 & 6 & 7 karmasi
            YUKLE R0, 10
            YUKLE R1, 5
            TOPLA R0, R1            ; R0 = 15
            CIKAR R0, R1            ; R0 = 10
            CARP  R0, R1            ; R0 = 50
            BOL   R0, R1            ; R0 = 10
            YUKLE R2, 3
            MOD   R0, R2            ; R0 = 1
            ARTIR R0, 9             ; R0 = 10
            AZALT R0, 2             ; R0 = 8
            KOPYALA R2, R0          ; R2 = 8
            TAKAS R1, R2            ; R1 = 8, R2 = 5
            TOPLA3 R3, R1, R2       ; R3 = 13
            CIKAR3 R3, R1, R2       ; R3 = 3
            NEGATIF R3              ; R3 = -3
            MUTLAK  R3              ; R3 = 3

            ; Bit islemleri
            YUKLE R0, 0b1010
            YUKLE R1, 0b1100
            VE R0, R1               ; 0b1000 (8)
            VEYA R0, R1             ; 0b1100 (12)
            OZEL_VEYA R0, R1        ; 0
            DEGIL R0                ; 0xFFFF
            YUKLE R0, 1
            SOLA_KAYDIR R0, 3       ; 8
            SAGA_KAYDIR R0, 1       ; 4
            YUKLE R1, 0
            BIT_AC R0, R1           ; 5 (0b101)
            BIT_TEST R0, R1         ; bit 0 = 1 -> Z=0

            ; 2-bit Kosul Onekleri (ARM Predication!)
            YUKLE R0, 42
            KARSILASTIR_S R0, 42    ; Z=1, C=0
            ?ESIT  YUKLE R1, 111    ; Calismali!
            ?DEGIL YUKLE R1, 222    ; Atlanmali!
            KARSILASTIR R1, R0      ; 111 vs 42 -> Z=0, C=0
            ATLA_BUYUK BUYUK_OK
            DUR
        BUYUK_OK:
            KARSILASTIR R0, R1      ; 42 vs 111 -> Z=0, C=1
            ?KUCUK YUKLE R2, 333    ; Calismali!
            ATLA_KUCUK KUCUK_OK
            DUR
        KUCUK_OK:
            KARSILASTIR R0, R0
            ATLA_ESIT ESIT_OK
            DUR
        ESIT_OK:
            KARSILASTIR R0, R1
            ATLA_DEGIL DEGIL_OK
            DUR
        DEGIL_OK:

            ; Yigin & 16-bit Bellek & Ofsetli Bellek
            YIGINA_AT R2            ; 333 yigina
            YUKLE R2, 0
            YIGINDAN_AL R2          ; R2 = 333 geri geldi!
            YUKLE R3, DEPO
            YAZ16 R2, R3
            YUKLE R2, 0
            OKU16 R2, R3            ; R2 = 333
            YUKLE R0, 77
            YAZ_OFSET R0, R3, 2
            YUKLE R0, 0
            OKU_OFSET R0, R3, 2     ; R0 = 77
            SP_OKU R3
            SP_YAZ R3

            ; Dolayli CAGIR_REG ve ATLA_REG
            YUKLE R3, ALT_FONK
            CAGIR_REG R3            ; R0'i +1 yapar (78)
            YUKLE R3, DEVAM_YER
            ATLA_REG R3
            DUR
        DEVAM_YER:
            BOS

            ; GPU + Donanim + DMA + SINUS
            EKRAN_SIL
            YUKLE R0, 10
            YUKLE R1, 20
            PIKSEL_YAK R0, R1
            PIKSEL_OKU R2, R0, R1   ; R2 = 1
            PIKSEL_SONDUR R0, R1
            YUKLE R0, 0
            YUKLE R1, 0
            YUKLE R2, 10
            YUKLE R3, 10
            CIZGI_CIZ
            KUTU_CIZ
            KUTU_DOLDUR
            EKRAN_GUNCELLE
            KARE_BEKLE
            RASTGELE R0
            ZAMAN_OKU R1
            TUS_DURUMU R2, 1
            YUKLE R0, 440
            YUKLE R1, 10
            SES_CAL R0, R1
            YUKLE R0, BLOK_B
            YUKLE R1, 99
            YUKLE R2, 4
            BLOK_DOLDUR
            YUKLE R0, BLOK_A
            YUKLE R1, BLOK_B
            YUKLE R2, 4
            BLOK_KOPYALA
            YUKLE R1, 64            ; 90 derece
            SINUS R0, R1            ; R0 = 100!
            DUR

        ALT_FONK:
            ARTIR R0, 1
            DON

        DEPO:
            KELIME 0
            BAYT 0
        BLOK_A:
            BOSLUK 4
        BLOK_B:
            BOSLUK 4
        YAZI:
            METIN "HI!"
        "#;

        let sonuc = derle(kaynak).unwrap();
        let mut bellek = Bellek::yeni();
        bellege_yaz(&sonuc, &mut bellek);

        let mut cpu = Cpu::yeni();
        cpu.durana_kadar_calistir(&mut bellek, 500).unwrap();

        assert!(cpu.durdu);
        assert_eq!(cpu.regs[0], 100); // sin(64) = 100!
        assert!(bellek.cift_tampon_aktif);
        assert!(bellek.yanik_piksel_sayisi() >= 100); // 10x10 kutu dolu!

        // DMA BLOK_KOPYALA dogrulamasi: BLOK_A icinde 99 olmali
        let blok_a = sonuc
            .etiketler
            .iter()
            .find(|(ad, _)| ad == "BLOK_A")
            .unwrap()
            .1;
        assert_eq!(bellek.oku_bayt(blok_a), 99);
        assert_eq!(bellek.oku_bayt(blok_a + 3), 99);

        // METIN "HI!" dogrulamasi: [8, 9, 30, 0]
        let yazi = sonuc
            .etiketler
            .iter()
            .find(|(ad, _)| ad == "YAZI")
            .unwrap()
            .1;
        assert_eq!(bellek.oku_bayt(yazi), 8);
        assert_eq!(bellek.oku_bayt(yazi + 1), 9);
        assert_eq!(bellek.oku_bayt(yazi + 2), 30);
        assert_eq!(bellek.oku_bayt(yazi + 3), 0);
    }

    #[test]
    fn iki_gecisli_assembler_etiketli_hi_programini_derler_ve_calistirir() {
        let kaynak = r#"
            YUKLE R0, 32768
            YUKLE R1, HARF_H
            CAGIR HARF_CIZ
            YUKLE R0, 32769
            YUKLE R1, HARF_I
            CAGIR HARF_CIZ
            DUR
        HARF_CIZ:
            YUKLE R3, 6
        DONGU:
            OKU R2, R1
            YAZ R2, R0
            ARTIR R0, 16
            ARTIR R1, 1
            AZALT R3, 1
            ATLA_SD R3, DONGU
            DON
        HARF_H:
            BAYT 1100_1100b, 1100_1100b, 1111_1100b, 1100_1100b, 1100_1100b, 1100_1100b
        HARF_I:
            BAYT 0011_0000b, 0000_0000b, 0011_0000b, 0011_0000b, 0011_0000b, 0011_0000b
        "#;
        let sonuc = derle(kaynak).unwrap();
        let mut bellek = Bellek::yeni();
        bellege_yaz(&sonuc, &mut bellek);
        let mut cpu = Cpu::yeni();
        cpu.durana_kadar_calistir(&mut bellek, 500).unwrap();
        assert!(cpu.durdu);
        assert_eq!(bellek.yanik_piksel_sayisi(), 36);
    }

    #[test]
    fn klavye_ve_mini_editor_programlari_v3_ile_uyumlu() {
        use crate::bellek::KLAVYE_ADRES;
        let yol = Path::new("programs/09_mini_editor.sifir");
        let mut bellek = Bellek::yeni();
        dosyadan_derle_ve_yukle(yol, &mut bellek).unwrap();
        let mut cpu = Cpu::yeni();

        fn tus_gonder(cpu: &mut Cpu, bellek: &mut Bellek, kod: u8) {
            bellek.yaz_bayt(KLAVYE_ADRES, kod);
            for _ in 0..140 {
                cpu.hizli_adim(bellek).unwrap();
            }
            assert_eq!(bellek.oku_bayt(KLAVYE_ADRES), 0);
        }

        tus_gonder(&mut cpu, &mut bellek, 8); // H
        tus_gonder(&mut cpu, &mut bellek, 9); // I
        tus_gonder(&mut cpu, &mut bellek, 28); // SIL
        assert_eq!(bellek.oku_bayt(32769), 0);
        tus_gonder(&mut cpu, &mut bellek, 1); // A
        tus_gonder(&mut cpu, &mut bellek, 29); // ENTER
        tus_gonder(&mut cpu, &mut bellek, 19); // S
        assert_eq!(bellek.oku_bayt(32896), 0b0111_1000);
    }

    #[test]
    fn tanimsiz_etiket_hata_verir() {
        assert!(derle("CAGIR OLMAYAN_FONKSIYON").is_err());
    }

    #[test]
    fn sifir_os_vitrini_tum_4_uygulama_uc_uca_calisir() {
        use crate::bellek::KLAVYE_ADRES;
        let yol = Path::new("programs/10_sifir_os_vitrini.sifir");
        let mut bellek = Bellek::yeni();
        let sonuc = dosyadan_derle_ve_yukle(yol, &mut bellek).unwrap();
        assert!(sonuc.toplam_bayt < 32_768);

        let mut cpu = Cpu::yeni();

        fn kare_ilerlet(cpu: &mut Cpu, bellek: &mut Bellek, kare_sayisi: usize) {
            let mut kare = 0usize;
            let mut adim = 0u64;
            while kare < kare_sayisi && adim < 3_000_000 {
                let s = cpu.hizli_adim(bellek).unwrap();
                assert!(!s.durdu, "SIFIR-OS beklenmedik sekilde DURDU!");
                adim += 1;
                if s.kare_bekle {
                    kare += 1;
                }
            }
            assert_eq!(kare, kare_sayisi, "KARE_BEKLE (VSYNC) zaman asimi!");
        }

        fn ekran_ozeti(bellek: &Bellek) -> Vec<u8> {
            let mut v = Vec::with_capacity(1024);
            for y in 0..64 {
                for b in 0..16 {
                    let mut byte = 0u8;
                    for bit in 0..8 {
                        if bellek.gorunen_piksel_oku(b * 8 + bit, y) {
                            byte |= 1 << (7 - bit);
                        }
                    }
                    v.push(byte);
                }
            }
            v
        }

        // 1) Ana Menu acilisi ve animasyon testi
        kare_ilerlet(&mut cpu, &mut bellek, 2);
        let menu_k1 = ekran_ozeti(&bellek);
        assert!(bellek.yanik_piksel_sayisi() > 400);
        kare_ilerlet(&mut cpu, &mut bellek, 4);
        let menu_k2 = ekran_ozeti(&bellek);
        assert_ne!(menu_k1, menu_k2, "Ana menu sinus dalgasi hareket etmeli!");

        // 2) [1] 3D Donen Kup testi
        bellek.yaz_bayt(KLAVYE_ADRES, 41); // '1'
        kare_ilerlet(&mut cpu, &mut bellek, 3);
        let kup_k1 = ekran_ozeti(&bellek);
        assert!(bellek.yanik_piksel_sayisi() > 150, "3D kup cizilmeli!");
        kare_ilerlet(&mut cpu, &mut bellek, 10);
        let kup_k2 = ekran_ozeti(&bellek);
        assert_ne!(kup_k1, kup_k2, "3D kup donmeli!");

        // Menuye don ('M' = 13) -> [2] Yilan testi
        bellek.yaz_bayt(KLAVYE_ADRES, 13);
        kare_ilerlet(&mut cpu, &mut bellek, 2);
        bellek.yaz_bayt(KLAVYE_ADRES, 42); // '2'
        kare_ilerlet(&mut cpu, &mut bellek, 2);
        let yil_k1 = ekran_ozeti(&bellek);
        assert!(bellek.yanik_piksel_sayisi() > 300, "Yilan arenasi cizilmeli!");
        bellek.yaz_bayt(KLAVYE_ADRES, 32); // Asagi ok
        kare_ilerlet(&mut cpu, &mut bellek, 14);
        let yil_k2 = ekran_ozeti(&bellek);
        assert_ne!(yil_k1, yil_k2, "Yilan hareket etmeli!");

        // Menuye don -> [3] Tugla Kirma (Breakout) testi
        bellek.yaz_bayt(KLAVYE_ADRES, 13);
        kare_ilerlet(&mut cpu, &mut bellek, 2);
        bellek.yaz_bayt(KLAVYE_ADRES, 43); // '3'
        kare_ilerlet(&mut cpu, &mut bellek, 2);
        let tug_k1 = ekran_ozeti(&bellek);
        assert!(bellek.yanik_piksel_sayisi() > 1000, "24 tugla + raket cizilmeli!");
        bellek.tus_durumu_ayarla(34, true); // SAG ok basili tut (TUS_DURUMU testi!)
        kare_ilerlet(&mut cpu, &mut bellek, 25); // Top yukari cikip tuglaya carpmali!
        bellek.tus_durumu_ayarla(34, false);
        let tug_k2 = ekran_ozeti(&bellek);
        assert_ne!(tug_k1, tug_k2, "Tugla kirma top ve raketi hareket etmeli!");

        // Menuye don -> [4] Conway'in Yasam Oyunu testi
        bellek.yaz_bayt(KLAVYE_ADRES, 13);
        kare_ilerlet(&mut cpu, &mut bellek, 2);
        bellek.yaz_bayt(KLAVYE_ADRES, 44); // '4'
        kare_ilerlet(&mut cpu, &mut bellek, 2);
        let yas_k1 = ekran_ozeti(&bellek);
        assert!(bellek.yanik_piksel_sayisi() > 200, "Yasam oyunu hucreleri cizilmeli!");
        kare_ilerlet(&mut cpu, &mut bellek, 12); // 2+ Conway nesli!
        let yas_k2 = ekran_ozeti(&bellek);
        assert_ne!(yas_k1, yas_k2, "Conway nesilleri evrilmeli!");

        // Son olarak tekrar Ana Menuye temiz donus ve Yigin sizintisi kontrolu!
        bellek.yaz_bayt(KLAVYE_ADRES, 13);
        kare_ilerlet(&mut cpu, &mut bellek, 2);
        assert_eq!(cpu.yigin_derinligi(), 0, "Yigin (Stack) sizintisi olmamali!");
    }
}
