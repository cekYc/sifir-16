//! SIFIR-VM — SIFIR-16 v3 (64 Komut + 2-Bit Kosul Oneki + 4 Cep + 64 KB RAM + 128x64 GPU)
//!
//! Kullanim:
//!   cargo run --release -- --run programs/10_sifir_os_vitrini.sifir   (SIFIR-OS 60 FPS!)
//!   cargo run -- --asm programs/07_asm_hi.sifir                       (saf 0/1 cikti)
//!   cargo run -- --dump programs/deneme.sifir                         (terminal dokumu)
//!   cargo run -- --kare 5 programs/10_sifir_os_vitrini.sifir          (5 kare calistir & ekran dok)

mod assembler;
mod bellek;
mod bir_calistirici;
mod bit_yukleyici;
mod cpu;
mod ekran_win32;
mod ses;

use std::env;
use std::path::{Path, PathBuf};
use std::process;

use bellek::{Bellek, EKRAN_GENISLIK, EKRAN_YUKSEKLIK, VRAM_BASLANGIC};
use bir_calistirici::DerleyiciMotoru;
use cpu::Cpu;

fn assembly_dosyasi_mi(yol: &Path) -> bool {
    yol.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("sifir"))
        .unwrap_or(false)
}

fn bir_dosyasi_mi(yol: &Path) -> bool {
    yol.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("bir"))
        .unwrap_or(false)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let mut sadece_dokum = false;
    let mut sadece_asm = false;
    let mut bootstrap_modu = false;
    let mut otomatik_baslat = false;
    let mut yavas_mod = false;
    let mut motor = DerleyiciMotoru::KendiKendiniDerlemis;
    let mut kare_limiti: Option<usize> = None;
    let mut baslangic_tusu: Option<u8> = None;
    let mut dosya_yolu: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dump" | "-d" => sadece_dokum = true,
            "--asm" | "--cevir" | "-a" => sadece_asm = true,
            "--bootstrap" | "--kendini-derle" => bootstrap_modu = true,
            "--run" | "-r" => otomatik_baslat = true,
            "--yavas" | "-y" => {
                yavas_mod = true;
                otomatik_baslat = true;
            }
            "--motor" => {
                if i + 1 < args.len() {
                    motor = match args[i + 1].to_ascii_lowercase().as_str() {
                        "v1" | "sifir" => DerleyiciMotoru::SifirV1,
                        _ => DerleyiciMotoru::KendiKendiniDerlemis,
                    };
                    i += 1;
                }
            }
            "--kare" => {
                if i + 1 < args.len() {
                    kare_limiti = args[i + 1].parse::<usize>().ok();
                    i += 1;
                }
            }
            "--tus" => {
                if i + 1 < args.len() {
                    baslangic_tusu = args[i + 1].parse::<u8>().ok();
                    i += 1;
                }
            }
            "--help" | "-h" => {
                kullanim_yazdir();
                return;
            }
            _ => dosya_yolu = Some(PathBuf::from(&args[i])),
        }
        i += 1;
    }

    if bootstrap_modu {
        bootstrap_calistir();
        return;
    }

    let headless = sadece_dokum || sadece_asm || kare_limiti.is_some();
    let mut bellek = Bellek::yeni_secenekli(!headless);
    let mut cpu = Cpu::yeni();

    println!("================================================================");
    println!("  SIFIR-16 v3  //  64 Komut + 2-Bit Kosul Oneki + 128x64 GPU");
    println!("================================================================");
    println!("  RAM    : 65.536 bayt (Cekmece 0 .. 65535)");
    println!(
        "  VRAM   : {}x{} piksel (Cekmece 32768 .. 33791 | Cift Tamponlu)",
        EKRAN_GENISLIK, EKRAN_YUKSEKLIK
    );
    println!("  KLAVYE : Cekmece 36864 + TUS_DURUMU (A..Z, 0..9, Ok Tuslari, Bosluk, Sil, Enter)");
    println!("  CPU    : 4 Cep (R0..R3) + PC + SP + Bayraklar (Z, C) | 64 Komut x 4 Kosul");

    if let Some(ref yol) = dosya_yolu {
        if bir_dosyasi_mi(yol) {
            let motor_ad = match motor {
                DerleyiciMotoru::KendiKendiniDerlemis => "BIR-v2 (Kendi Kendini Derlemis .bir!)",
                DerleyiciMotoru::SifirV1 => "BIR-v1 (.sifir Assembly Derleyici)",
            };
            match bir_calistirici::bir_dosyasi_derle_ve_yukle(yol, &mut bellek, motor) {
                Ok(cikti) => {
                    println!(
                        "  .BIR   : {} -> {} bayt ({} sembol, {} CPU adimi)",
                        yol.display(),
                        cikti.makine_kodu.len(),
                        cikti.sembol_sayisi,
                        cikti.adim_sayisi
                    );
                    println!("  MOTOR  : {}", motor_ad);
                    if sadece_asm {
                        println!("================================================================\n");
                        println!("{}", bir_calistirici::makine_kodunu_bits_yap(&cikti.makine_kodu));
                        return;
                    }
                }
                Err(hata) => {
                    eprintln!("\n[.BIR DERLEME HATASI] {}", hata);
                    process::exit(1);
                }
            }
        } else if assembly_dosyasi_mi(yol) {
            match assembler::dosyadan_derle_ve_yukle(yol, &mut bellek) {
                Ok(sonuc) => {
                    println!(
                        "  ASM    : {} -> {} bayt ({} etiket)",
                        yol.display(),
                        sonuc.toplam_bayt,
                        sonuc.etiketler.len()
                    );
                    if sadece_asm {
                        println!("================================================================\n");
                        println!("{}", sonuc.bits_metnine_cevir());
                        return;
                    }
                }
                Err(hata) => {
                    eprintln!("\n[DERLEME HATASI] {}", hata);
                    process::exit(1);
                }
            }
        } else {
            if sadece_asm {
                eprintln!("\n[UYARI] --asm secenegi `.sifir` ve `.bir` dosyalari icindir.");
                process::exit(1);
            }
            match bit_yukleyici::dosyadan_yukle(yol, &mut bellek) {
                Ok(ozet) => {
                    println!(
                        "  YUK    : {} ({} bayt yazildi)",
                        yol.display(),
                        ozet.yazilan_bayt_sayisi
                    );
                }
                Err(hata) => {
                    eprintln!("\n[HATA] {}", hata);
                    process::exit(1);
                }
            }
        }
    } else {
        println!("  YUK    : (Dosya verilmedi)");
        println!("  IPUCU  : cargo run --release -- --run programs/11_merhaba.bir");
        println!("  BOOT   : cargo run --release -- --bootstrap");
    }

    if let Some(hedef_kare) = kare_limiti {
        let mut kare = 0usize;
        let mut adim = 0u64;
        while kare < hedef_kare && !cpu.durdu && adim < 5_000_000 {
            match cpu.hizli_adim(&mut bellek) {
                Ok(s) => {
                    adim += 1;
                    if s.kare_bekle {
                        kare += 1;
                        if kare == 1 {
                            if let Some(tk) = baslangic_tusu {
                                bellek.yaz_bayt(bellek::KLAVYE_ADRES, tk);
                            }
                        }
                    }
                }
                Err(e) => {
                    eprintln!("[CPU HATASI] {}", e);
                    process::exit(1);
                }
            }
        }
        println!(
            "  SONUC  : {} kare, {} saat adimi | {}",
            kare,
            adim,
            cpu.ozet_satiri()
        );
        tam_ekran_ascii(&bellek);
        return;
    }

    if sadece_dokum {
        println!("----------------------------------------------------------------");
        println!("  CPU CALISTIRILIYOR (PC = 0'dan basliyor)...");
        match cpu.durana_kadar_calistir(&mut bellek, 10_000) {
            Ok(gecmis) => {
                for rapor in &gecmis {
                    println!(
                        "  [Saat #{:02}] PC={:<4} | {}",
                        rapor.adim_no, rapor.komut_pc, rapor.aciklama
                    );
                }
            }
            Err(hata) => {
                eprintln!("  [CPU HATASI] {}", hata);
                process::exit(1);
            }
        }
        println!("  SON DURUM: {}", cpu.ozet_satiri());
        durum_raporla(&bellek);
        vram_terminal_dokumu(&bellek);
        return;
    }

    durum_raporla(&bellek);
    println!("\nGercek 60 FPS siyah ekran penceresi aciliyor...");
    println!("  [F5]    -> 60 FPS saati baslat / duraklat");
    println!("  [F6]    -> Tek 1 saat darbesi (terminalde tam dokum)");
    println!("  [F9]    -> Dosyayi yeniden derle/yukle & basa sar");
    println!("  [ESC]   -> Makineyi kapat\n");

    if let Err(hata) = ekran_win32::pencere_ac(
        &mut bellek,
        &mut cpu,
        dosya_yolu.as_deref(),
        otomatik_baslat,
        yavas_mod,
    ) {
        eprintln!("[PENCERE HATASI] {}", hata);
        process::exit(1);
    }

    println!("SIFIR-16 temiz sekilde kapatildi.");
}

fn durum_raporla(bellek: &Bellek) {
    let yanik = bellek.yanik_piksel_sayisi();
    let aktif_baytlar = bellek.aktif_vram_baytlari();
    println!("----------------------------------------------------------------");
    println!(
        "  EKRAN DURUMU: {} / {} piksel yanik ({} aktif VRAM bayti)",
        yanik,
        EKRAN_GENISLIK * EKRAN_YUKSEKLIK,
        aktif_baytlar.len()
    );
    for (adres, deger) in aktif_baytlar.iter().take(8) {
        let ofset = (*adres - VRAM_BASLANGIC) as usize;
        let y = ofset / 16;
        let x_bas = (ofset % 16) * 8;
        println!(
            "    VRAM[{}] = {:08b}  (y={:02}, x={}..{})",
            adres,
            deger,
            y,
            x_bas,
            x_bas + 7
        );
    }
    if aktif_baytlar.len() > 8 {
        println!("    ... (+{} bayt daha)", aktif_baytlar.len() - 8);
    }
    println!("================================================================");
}

fn tam_ekran_ascii(bellek: &Bellek) {
    println!("\n[128x64 EKRAN GORUNTUSU (2x dikey sikistirmali)]:");
    for y in (0..EKRAN_YUKSEKLIK).step_by(2) {
        let mut satir = String::with_capacity(EKRAN_GENISLIK + 4);
        satir.push('|');
        for x in 0..EKRAN_GENISLIK {
            let ust = bellek.gorunen_piksel_oku(x, y);
            let alt = bellek.gorunen_piksel_oku(x, y + 1);
            let ch = match (ust, alt) {
                (true, true) => '#',
                (true, false) => '^',
                (false, true) => '.',
                (false, false) => ' ',
            };
            satir.push(ch);
        }
        satir.push('|');
        println!("{}", satir);
    }
}

fn vram_terminal_dokumu(bellek: &Bellek) {
    let aktif = bellek.aktif_vram_baytlari();
    if aktif.is_empty() {
        println!("\n[VRAM DOKUMU] Ekran tamamen karanlik (tum bitler 0).");
        return;
    }

    let mut min_y = EKRAN_YUKSEKLIK;
    let mut max_y = 0usize;
    let mut min_x = EKRAN_GENISLIK;
    let mut max_x = 0usize;

    for y in 0..EKRAN_YUKSEKLIK {
        for x in 0..EKRAN_GENISLIK {
            if bellek.gorunen_piksel_oku(x, y) {
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                min_x = min_x.min(x);
                max_x = max_x.max(x);
            }
        }
    }

    let y0 = min_y.saturating_sub(1);
    let y1 = (max_y + 2).min(EKRAN_YUKSEKLIK - 1);
    let x0 = min_x.saturating_sub(2);
    let x1 = (max_x + 3).min(EKRAN_GENISLIK - 1);

    println!("\n[VRAM ONIZLEME] y={}..{}, x={}..{}:", y0, y1, x0, x1);
    for y in y0..=y1 {
        print!("  y={:02} | ", y);
        for x in x0..=x1 {
            print!("{}", if bellek.gorunen_piksel_oku(x, y) { '#' } else { '.' });
        }
        println!();
    }
}

fn bootstrap_calistir() {
    println!("================================================================");
    println!("  .BIR 3-ASAMALI KENDI KENDINI DERLEME (BOOTSTRAP) DOGURLAMASI");
    println!("================================================================");

    let (v1_yol, v2_yol) = match bir_calistirici::derleyici_dosyalarini_bul(None) {
        Ok(yollar) => yollar,
        Err(e) => {
            eprintln!("[HATA] {}", e);
            process::exit(1);
        }
    };

    println!("  Stage 1 (.sifir) : {}", v1_yol.display());
    println!("  Stage 2 (.bir)   : {}", v2_yol.display());
    println!("----------------------------------------------------------------");

    match bir_calistirici::bootstrap_dogrula(&v1_yol, &v2_yol) {
        Ok(r) => {
            println!(
                "  [Gen 0] .sifir -> B0 (SIFIR-ASM)           : {:5} bayt",
                r.b0_bayt
            );
            println!(
                "  [Gen 1] B0 -> bir_derleyici.bir => B1      : {:5} bayt | {:9} adim | hash {:016x}",
                r.b1_bayt, r.gen1_adim, r.b1_hash
            );
            println!(
                "  [Gen 2] B1 -> bir_derleyici.bir => B2      : {:5} bayt | {:9} adim | hash {:016x}",
                r.b2_bayt, r.gen2_adim, r.b2_hash
            );
            println!(
                "  [Gen 3] B2 -> bir_derleyici.bir => B3      : {:5} bayt | {:9} adim | hash {:016x}",
                r.b3_bayt, r.gen3_adim, r.b3_hash
            );
            println!("----------------------------------------------------------------");
            println!(
                "  B1 == B2 (Stage 1 ve Stage 2 birebir mi?)  : {}",
                if r.b1_esit_b2 { "EVET (BIT-BIREBIR!)" } else { "Farkli" }
            );
            println!(
                "  B2 == B3 (SABIT NOKTA SELF-HOSTING KANITI) : {}",
                if r.b2_esit_b3 { "EVET (BIT-BIREBIR!)" } else { "BASARISIZ!" }
            );
            println!("================================================================");
            if !r.b2_esit_b3 {
                process::exit(1);
            }
        }
        Err(hata) => {
            eprintln!("\n[BOOTSTRAP HATASI] {}", hata);
            process::exit(1);
        }
    }
}

fn kullanim_yazdir() {
    println!("SIFIR-16 v3 (64 Komut + 2-Bit Kosul Oneki + 128x64 GPU + .bir Dili)");
    println!("Kullanim:");
    println!("  sifir-vm [SECENEKLER] <dosya.bir | dosya.sifir | dosya.bits>");
    println!("Secenekler:");
    println!("  --run,   -r       Pencereyi ac ve 60 FPS canli calistir");
    println!("  --yavas, -y       Yavas cekimde (90ms/komut) calistir ve her adimi yazdir");
    println!("  --asm,   -a       .sifir veya .bir dosyasinin urettigi saf 0/1 makine kodunu goster");
    println!("  --dump,  -d       Pencere acmadan CPU'yu calistir ve terminalde VRAM dokumu goster");
    println!("  --kare   N        N kare (VSYNC) calistirip 128x64 ekran goruntusunu terminale bas");
    println!("  --bootstrap       .bir 3-asamali kendi kendini derleme (B2 == B3) kanitini calistir");
    println!("  --motor  v1|v2    .bir derleyicisini sec (v1=.sifir, v2=kendi kendini derlemis .bir)");
    println!("  --help,  -h       Bu yardim mesajini goster");
}
