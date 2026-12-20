//! Saf 0 ve 1 Bit Yukleyici
//!
//! Henuz bir derleyicimiz veya programlama dilimiz yok.
//! Bu modul, icinde sadece '0' ve '1' karakterleri bulunan `.bits` dosyalarini
//! okuyup 8'erli gruplar (bayt) halinde dogrudan makinenin bellegine (RAM) yazar.
//!
//! Soz dizimi kurallari:
//! - `;` ile baslayan kisimlar insan notudur (satir sonuna kadar yok sayilir).
//! - `@10000000_00000000` : 16 bitlik ikili adres — yazma kafasini o adrese tasir.
//! - `0` ve `1` karakterleri 8'erli paketlenip sirayla bellege yazilir.
//! - Bosluklar ve `_` karakterleri sadece gozle rahat okumak icindir, yok sayilir.

use std::fs;
use std::path::Path;

use crate::bellek::Bellek;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YuklemeOzeti {
    pub yazilan_bayt_sayisi: usize,
    pub ilk_adres: Option<u16>,
    pub son_adres: Option<u16>,
}

/// Bir `.bits` dosyasini diskten okuyup bellege yukler.
pub fn dosyadan_yukle(yol: &Path, bellek: &mut Bellek) -> Result<YuklemeOzeti, String> {
    let icerik = fs::read_to_string(yol)
        .map_err(|e| format!("Dosya okunamadi ({}): {}", yol.display(), e))?;
    metinden_yukle(&icerik, bellek)
}

/// Saf 0/1 metnini ayristirip bellege yazar.
pub fn metinden_yukle(metin: &str, bellek: &mut Bellek) -> Result<YuklemeOzeti, String> {
    let mut adres: u16 = 0x0000;
    let mut tampon_bayt: u8 = 0;
    let mut tampon_bit_sayisi: u8 = 0;

    let mut yazilan_bayt_sayisi: usize = 0;
    let mut ilk_adres: Option<u16> = None;
    let mut son_adres: Option<u16> = None;

    for (satir_idx, ham_satir) in metin.lines().enumerate() {
        let satir_no = satir_idx + 1;
        // ';' sonrasini yorum olarak at
        let satir = match ham_satir.split_once(';') {
            Some((kod, _yorum)) => kod,
            None => ham_satir,
        }
        .trim();

        if satir.is_empty() {
            continue;
        }

        // Adres degistirme komutu: @10000010_00001000
        if let Some(adres_metni) = satir.strip_prefix('@') {
            if tampon_bit_sayisi != 0 {
                return Err(format!(
                    "Satir {}: Yeni adrese gecmeden once yarim kalmis {} bit var (8 bitlik bayt tamamlanmali).",
                    satir_no, tampon_bit_sayisi
                ));
            }
            adres = ikili_adres_coz(adres_metni, satir_no)?;
            continue;
        }

        // Satirdaki saf 0 ve 1 bitlerini oku
        for ch in satir.chars() {
            match ch {
                '0' | '1' => {
                    tampon_bayt = (tampon_bayt << 1) | if ch == '1' { 1 } else { 0 };
                    tampon_bit_sayisi += 1;

                    if tampon_bit_sayisi == 8 {
                        bellek.yaz_bayt(adres, tampon_bayt);
                        if ilk_adres.is_none() {
                            ilk_adres = Some(adres);
                        }
                        son_adres = Some(adres);
                        yazilan_bayt_sayisi += 1;

                        adres = adres.wrapping_add(1);
                        tampon_bayt = 0;
                        tampon_bit_sayisi = 0;
                    }
                }
                ' ' | '\t' | '_' => {}
                diger => {
                    return Err(format!(
                        "Satir {}: Bilinmeyen karakter '{}'. Bu evrende sadece '0' ve '1' (ve adres icin '@') gecerlidir!",
                        satir_no, diger
                    ));
                }
            }
        }
    }

    if tampon_bit_sayisi != 0 {
        return Err(format!(
            "Dosya sonunda yarim kalmis {} bit var! Bellek 8 bitlik baytlarla calisir ({} bit daha gerekli).",
            tampon_bit_sayisi,
            8 - tampon_bit_sayisi
        ));
    }

    Ok(YuklemeOzeti {
        yazilan_bayt_sayisi,
        ilk_adres,
        son_adres,
    })
}

fn ikili_adres_coz(ham: &str, satir_no: usize) -> Result<u16, String> {
    let temiz: String = ham
        .chars()
        .filter(|c| !matches!(c, ' ' | '\t' | '_'))
        .collect();

    if temiz.is_empty() || temiz.len() > 16 {
        return Err(format!(
            "Satir {}: Adres 1 ile 16 bit arasinda saf 0/1 olmalidir (ornek: @10000000_00000000).",
            satir_no
        ));
    }

    let mut deger: u16 = 0;
    for ch in temiz.chars() {
        match ch {
            '0' => deger <<= 1,
            '1' => deger = (deger << 1) | 1,
            diger => {
                return Err(format!(
                    "Satir {}: Adres icinde gecersiz karakter '{}'. Sadece 0 ve 1 kullan.",
                    satir_no, diger
                ));
            }
        }
    }
    Ok(deger)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ikili_adres_ve_bit_akisi_yuklenir() {
        let mut bellek = Bellek::yeni();
        let kaynak = r#"
            ; Ekran ortasina tek piksel yak
            @10000010_00001000
            1000_0000
        "#;
        let ozet = metinden_yukle(kaynak, &mut bellek).unwrap();
        assert_eq!(ozet.yazilan_bayt_sayisi, 1);
        assert_eq!(ozet.ilk_adres, Some(0x8208));
        assert_eq!(bellek.oku_bayt(0x8208), 0b1000_0000);
        assert!(bellek.piksel_oku(64, 32));
    }

    #[test]
    fn eksik_bit_hata_verir() {
        let mut bellek = Bellek::yeni();
        let sonuc = metinden_yukle("10101", &mut bellek);
        assert!(sonuc.is_err());
    }

    #[test]
    fn gecersiz_karakter_hata_verir() {
        let mut bellek = Bellek::yeni();
        let sonuc = metinden_yukle("0101A010", &mut bellek);
        assert!(sonuc.is_err());
    }
}
