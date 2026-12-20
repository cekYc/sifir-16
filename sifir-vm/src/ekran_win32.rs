//! Gercek Native Windows 60 FPS Simsiyah Ekran + Oyun Klavyesi (Saf Win32 API)
//!
//! - Ekran  : 128x64 piksel (768x384 keskin olcek), Cift Tamponlu (titremesiz 60 FPS!)
//! - Hiz    : Her 16ms karede 100.000 komuta kadar (~6 MHz sanal islemci!) + KARE_BEKLE (VSYNC)
//! - Klavye :
//!     * Cekmece 36864 (olay tabanli): A..Z=1..26, Bosluk=27, Sil=28, Enter=29, !=30,
//!       Ok Tuslari=31..34 (Yukari/Asagi/Sol/Sag), Rakamlar 0..9=40..49
//!     * TUS_DURUMU (anlik basili tus tablosu): Oyunlarda akici hareket icin WM_KEYDOWN/WM_KEYUP!
//! - Donanim Kontrol Tuslari:
//!     [F5] Baslat/Duraklat | [F6] Tek Adim | [F9] Yenile | [ESC] Kapat

use std::ffi::c_void;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use crate::assembler;
use crate::bellek::{Bellek, EKRAN_GENISLIK, EKRAN_YUKSEKLIK, KLAVYE_ADRES};
use crate::bir_calistirici::{self, DerleyiciMotoru};
use crate::bit_yukleyici;
use crate::cpu::Cpu;

const OLCEK: i32 = 6; // 128x64 -> 768x384 gercek ekran pikseli
const RENK_SIYAH: u32 = 0x0000_0000;
const RENK_ISIK: u32 = 0x00FF_CC66;

const SAAT_TIMER_ID: usize = 1;
const HIZLI_PERIYOT_MS: u32 = 16; // ~60 FPS
const KARE_BASINA_MAKS_KOMUT: usize = 100_000; // ~6 MHz sanal islemci!
const YAVAS_PERIYOT_MS: u32 = 90;

const CS_OWNDC: u32 = 0x0020;
const WS_OVERLAPPED: u32 = 0x0000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const PENCERE_STILI: u32 = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;

const WM_DESTROY: u32 = 0x0002;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_CHAR: u32 = 0x0102;
const WM_TIMER: u32 = 0x0113;

const VK_BACK: usize = 0x08;
const VK_RETURN: usize = 0x0D;
const VK_ESCAPE: usize = 0x1B;
const VK_SPACE: usize = 0x20;
const VK_LEFT: usize = 0x25;
const VK_UP: usize = 0x26;
const VK_RIGHT: usize = 0x27;
const VK_DOWN: usize = 0x28;
const VK_F5: usize = 0x74;
const VK_F6: usize = 0x75;
const VK_F9: usize = 0x78;

const GWLP_USERDATA: i32 = -21;
const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const SW_SHOW: i32 = 5;

const BI_RGB: u32 = 0;
const DIB_RGB_COLORS: u32 = 0;
const SRCCOPY: u32 = 0x00CC_0020;
const IDC_ARROW: *const u16 = 32512 as *const u16;

type WndProc = unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> isize;

#[repr(C)]
struct WndClassW {
    style: u32,
    lpfn_wnd_proc: WndProc,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: *mut c_void,
    h_icon: *mut c_void,
    h_cursor: *mut c_void,
    hbr_background: *mut c_void,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[repr(C)]
#[derive(Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Default)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Default)]
struct Msg {
    hwnd: *mut c_void,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt: Point,
}

#[repr(C)]
struct PaintStruct {
    hdc: *mut c_void,
    f_erase: i32,
    rc_paint: Rect,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
struct BitmapInfo {
    bmi_header: BitmapInfoHeader,
    bmi_colors: [u32; 1],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> *mut c_void;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(lp_wnd_class: *const WndClassW) -> u16;
    fn CreateWindowExW(
        dw_ex_style: u32,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: u32,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: *mut c_void,
        h_menu: *mut c_void,
        h_instance: *mut c_void,
        lp_param: *mut c_void,
    ) -> *mut c_void;
    fn AdjustWindowRect(lp_rect: *mut Rect, dw_style: u32, b_menu: i32) -> i32;
    fn GetSystemMetrics(n_index: i32) -> i32;
    fn ShowWindow(h_wnd: *mut c_void, n_cmd_show: i32) -> i32;
    fn UpdateWindow(h_wnd: *mut c_void) -> i32;
    fn InvalidateRect(h_wnd: *mut c_void, lp_rect: *const Rect, b_erase: i32) -> i32;
    fn GetClientRect(h_wnd: *mut c_void, lp_rect: *mut Rect) -> i32;
    fn BeginPaint(h_wnd: *mut c_void, lp_paint: *mut PaintStruct) -> *mut c_void;
    fn EndPaint(h_wnd: *mut c_void, lp_paint: *const PaintStruct) -> i32;
    fn GetMessageW(
        lp_msg: *mut Msg,
        h_wnd: *mut c_void,
        w_msg_filter_min: u32,
        w_msg_filter_max: u32,
    ) -> i32;
    fn TranslateMessage(lp_msg: *const Msg) -> i32;
    fn DispatchMessageW(lp_msg: *const Msg) -> isize;
    fn DefWindowProcW(h_wnd: *mut c_void, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn PostQuitMessage(n_exit_code: i32);
    fn DestroyWindow(h_wnd: *mut c_void) -> i32;
    fn LoadCursorW(h_instance: *mut c_void, lp_cursor_name: *const u16) -> *mut c_void;
    fn SetWindowLongPtrW(h_wnd: *mut c_void, n_index: i32, dw_new_long: isize) -> isize;
    fn GetWindowLongPtrW(h_wnd: *mut c_void, n_index: i32) -> isize;
    fn SetWindowTextW(h_wnd: *mut c_void, lp_string: *const u16) -> i32;
    fn SetTimer(
        h_wnd: *mut c_void,
        n_id_event: usize,
        u_elapse: u32,
        lp_timer_func: *const c_void,
    ) -> usize;
    fn KillTimer(h_wnd: *mut c_void, u_id_event: usize) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn StretchDIBits(
        hdc: *mut c_void,
        x_dest: i32,
        y_dest: i32,
        dest_width: i32,
        dest_height: i32,
        x_src: i32,
        y_src: i32,
        src_width: i32,
        src_height: i32,
        lp_bits: *const c_void,
        lpbmi: *const BitmapInfo,
        i_usage: u32,
        rop: u32,
    ) -> i32;
}

/// WM_CHAR karakterini SIFIR-KOD'a cevirir.
pub fn karakterden_sifir_kod(ch: char) -> Option<u8> {
    match ch {
        'a'..='z' => Some((ch as u8) - b'a' + 1),
        'A'..='Z' => Some((ch as u8) - b'A' + 1),
        'ı' | 'İ' => Some(9),
        ' ' => Some(27),
        '\x08' => Some(28),
        '\r' => Some(29),
        '!' => Some(30),
        '0'..='9' => Some(40 + ((ch as u8) - b'0')),
        _ => None,
    }
}

/// WM_KEYDOWN / WM_KEYUP sanal tusunu SIFIR-KOD'a cevirir (TUS_DURUMU ve ok tuslari icin).
fn vk_dan_sifir_kod(vk: usize) -> Option<u8> {
    match vk {
        0x41..=0x5A => Some((vk as u8) - 0x41 + 1), // A..Z = 1..26
        VK_SPACE => Some(27),
        VK_BACK => Some(28),
        VK_RETURN => Some(29),
        VK_UP => Some(31),
        VK_DOWN => Some(32),
        VK_LEFT => Some(33),
        VK_RIGHT => Some(34),
        0x30..=0x39 => Some(40 + ((vk as u8) - 0x30)), // 0..9 = 40..49
        0x60..=0x69 => Some(40 + ((vk as u8) - 0x60)), // Numpad 0..9
        _ => None,
    }
}

struct PencereDurumu {
    bellek: *mut Bellek,
    cpu: *mut Cpu,
    kaynak_dosya: Option<PathBuf>,
    tampon: Vec<u32>,
    otomatik_calisiyor: bool,
    yavas_mod: bool,
    kare_sayaci: u64,
}

impl PencereDurumu {
    fn vram_tampona_ciz(&mut self) {
        let bellek = unsafe { &*self.bellek };
        for y in 0..EKRAN_YUKSEKLIK {
            for x in 0..EKRAN_GENISLIK {
                let renk = if bellek.gorunen_piksel_oku(x, y) {
                    RENK_ISIK
                } else {
                    RENK_SIYAH
                };
                self.tampon[y * EKRAN_GENISLIK + x] = renk;
            }
        }
    }

    fn baslik_guncelle(&self, hwnd: *mut c_void) {
        let bellek = unsafe { &*self.bellek };
        let cpu = unsafe { &*self.cpu };
        let durum_etiketi = if cpu.durdu {
            "DURDU"
        } else if self.otomatik_calisiyor {
            "60 FPS"
        } else {
            "BEKLIYOR"
        };
        let metin = format!(
            "SIFIR-16 v3 (64 Komut) | {} | PC:{} | Piksel:{} | [F5:Calistir  F6:Adim  F9:Yenile  ESC:Kapat]",
            durum_etiketi,
            cpu.pc,
            bellek.yanik_piksel_sayisi()
        );
        let genis = utf16_null(&metin);
        unsafe { SetWindowTextW(hwnd, genis.as_ptr()) };
    }

    fn saati_baslat(&mut self, hwnd: *mut c_void) {
        if !self.otomatik_calisiyor {
            self.otomatik_calisiyor = true;
            let periyot = if self.yavas_mod {
                YAVAS_PERIYOT_MS
            } else {
                HIZLI_PERIYOT_MS
            };
            unsafe { SetTimer(hwnd, SAAT_TIMER_ID, periyot, null()) };
        }
    }

    fn saati_durdur(&mut self, hwnd: *mut c_void) {
        if self.otomatik_calisiyor {
            unsafe { KillTimer(hwnd, SAAT_TIMER_ID) };
            self.otomatik_calisiyor = false;
        }
    }

    fn tek_saat_darbesi(&mut self, hwnd: *mut c_void, logla: bool) {
        let bellek = unsafe { &mut *self.bellek };
        let cpu = unsafe { &mut *self.cpu };

        match cpu.tek_adim(bellek) {
            Ok(rapor) => {
                if logla {
                    println!(
                        "[Saat #{:02}] PC={:<4} | {}",
                        rapor.adim_no, rapor.komut_pc, rapor.aciklama
                    );
                }
                if rapor.durdu {
                    self.saati_durdur(hwnd);
                    println!("[CPU] DURDU -> {}", cpu.ozet_satiri());
                }
            }
            Err(hata) => {
                eprintln!("[CPU HATASI] {}", hata);
                self.saati_durdur(hwnd);
            }
        }

        self.baslik_guncelle(hwnd);
        unsafe { InvalidateRect(hwnd, null(), 0) };
    }

    fn hizli_tik(&mut self, hwnd: *mut c_void) {
        let bellek = unsafe { &mut *self.bellek };
        let cpu = unsafe { &mut *self.cpu };
        let mut ekran_degisti = false;

        for _ in 0..KARE_BASINA_MAKS_KOMUT {
            if cpu.durdu {
                self.saati_durdur(hwnd);
                break;
            }
            match cpu.hizli_adim(bellek) {
                Ok(sonuc) => {
                    if sonuc.vram_degisti {
                        ekran_degisti = true;
                    }
                    if sonuc.kare_bekle {
                        // VSYNC: Bir sonraki 16ms kareye kadar bekle!
                        ekran_degisti = true;
                        break;
                    }
                    if sonuc.durdu {
                        self.saati_durdur(hwnd);
                        println!("[CPU] DURDU -> {}", cpu.ozet_satiri());
                        ekran_degisti = true;
                        break;
                    }
                }
                Err(hata) => {
                    eprintln!("[CPU HATASI] {}", hata);
                    self.saati_durdur(hwnd);
                    ekran_degisti = true;
                    break;
                }
            }
        }

        self.kare_sayaci += 1;
        if ekran_degisti {
            if self.kare_sayaci % 15 == 0 || cpu.durdu {
                self.baslik_guncelle(hwnd);
            }
            unsafe { InvalidateRect(hwnd, null(), 0) };
        }
    }
}

fn utf16_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn pencere_isleyici(
    hwnd: *mut c_void,
    msg: u32,
    w_param: usize,
    l_param: isize,
) -> isize {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut PencereDurumu;
            let mut ps = PaintStruct {
                hdc: null_mut(),
                f_erase: 0,
                rc_paint: Rect::default(),
                f_restore: 0,
                f_inc_update: 0,
                rgb_reserved: [0; 32],
            };
            let hdc = unsafe { BeginPaint(hwnd, &mut ps) };

            if !ptr.is_null() {
                let durum = unsafe { &mut *ptr };
                durum.vram_tampona_ciz();

                let mut rc = Rect::default();
                unsafe { GetClientRect(hwnd, &mut rc) };
                let hedef_g = rc.right - rc.left;
                let hedef_y = rc.bottom - rc.top;

                let bmi = BitmapInfo {
                    bmi_header: BitmapInfoHeader {
                        bi_size: size_of::<BitmapInfoHeader>() as u32,
                        bi_width: EKRAN_GENISLIK as i32,
                        bi_height: -(EKRAN_YUKSEKLIK as i32),
                        bi_planes: 1,
                        bi_bit_count: 32,
                        bi_compression: BI_RGB,
                        bi_size_image: 0,
                        bi_x_pels_per_meter: 0,
                        bi_y_pels_per_meter: 0,
                        bi_clr_used: 0,
                        bi_clr_important: 0,
                    },
                    bmi_colors: [0],
                };

                unsafe {
                    StretchDIBits(
                        hdc,
                        0,
                        0,
                        hedef_g,
                        hedef_y,
                        0,
                        0,
                        EKRAN_GENISLIK as i32,
                        EKRAN_YUKSEKLIK as i32,
                        durum.tampon.as_ptr() as *const c_void,
                        &bmi,
                        DIB_RGB_COLORS,
                        SRCCOPY,
                    );
                }
            }

            unsafe { EndPaint(hwnd, &ps) };
            0
        }
        WM_TIMER => {
            if w_param == SAAT_TIMER_ID {
                let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut PencereDurumu;
                if !ptr.is_null() {
                    let durum = unsafe { &mut *ptr };
                    if durum.yavas_mod {
                        durum.tek_saat_darbesi(hwnd, true);
                    } else {
                        durum.hizli_tik(hwnd);
                    }
                }
            }
            0
        }
        WM_KILLFOCUS => {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut PencereDurumu;
            if !ptr.is_null() {
                let durum = unsafe { &mut *ptr };
                let bellek = unsafe { &mut *durum.bellek };
                bellek.tum_tuslari_birak();
            }
            0
        }
        WM_CHAR => {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut PencereDurumu;
            if !ptr.is_null() {
                if let Some(ch) = char::from_u32(w_param as u32) {
                    if let Some(kod) = karakterden_sifir_kod(ch) {
                        let durum = unsafe { &mut *ptr };
                        let bellek = unsafe { &mut *durum.bellek };
                        bellek.yaz_bayt(KLAVYE_ADRES, kod);
                    }
                }
            }
            0
        }
        WM_KEYUP => {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut PencereDurumu;
            if !ptr.is_null() {
                if let Some(kod) = vk_dan_sifir_kod(w_param) {
                    let durum = unsafe { &mut *ptr };
                    let bellek = unsafe { &mut *durum.bellek };
                    bellek.tus_durumu_ayarla(kod, false);
                }
            }
            0
        }
        WM_KEYDOWN => {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut PencereDurumu;
            if w_param == VK_ESCAPE {
                if !ptr.is_null() {
                    unsafe { (*ptr).saati_durdur(hwnd) };
                }
                unsafe { DestroyWindow(hwnd) };
                return 0;
            }
            if ptr.is_null() {
                return unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) };
            }

            let durum = unsafe { &mut *ptr };

            // Gercek zamanli basili tus tablosunu guncelle (oyunlar icin!)
            if let Some(kod) = vk_dan_sifir_kod(w_param) {
                let bellek = unsafe { &mut *durum.bellek };
                bellek.tus_durumu_ayarla(kod, true);
                // Ok tuslari WM_CHAR uretmedigi icin olay cekmecesine (36864) burada yaz!
                if (31..=34).contains(&kod) {
                    bellek.yaz_bayt(KLAVYE_ADRES, kod);
                }
            }

            match w_param {
                VK_F6 => {
                    durum.saati_durdur(hwnd);
                    durum.tek_saat_darbesi(hwnd, true);
                    0
                }
                VK_F5 => {
                    let cpu = unsafe { &*durum.cpu };
                    if durum.otomatik_calisiyor {
                        durum.saati_durdur(hwnd);
                        println!("[F5] Saat duraklatildi.");
                        durum.baslik_guncelle(hwnd);
                    } else if !cpu.durdu {
                        durum.saati_baslat(hwnd);
                        println!("[F5] 60 FPS saat calisiyor...");
                        durum.baslik_guncelle(hwnd);
                    } else {
                        println!("[F5] Makine DURDU — yeniden baslatmak icin [F9] bas.");
                    }
                    0
                }
                VK_F9 => {
                    durum.saati_durdur(hwnd);
                    let bellek = unsafe { &mut *durum.bellek };
                    let cpu = unsafe { &mut *durum.cpu };
                    bellek.sifirla();
                    cpu.sifirla();
                    if let Some(ref yol) = durum.kaynak_dosya {
                        let uzanti = yol
                            .extension()
                            .and_then(|e| e.to_str())
                            .map(|e| e.to_ascii_lowercase())
                            .unwrap_or_default();

                        let (etiket, sonuc) = if uzanti == "bir" {
                            (
                                " (.BIR)",
                                bir_calistirici::bir_dosyasi_derle_ve_yukle(
                                    yol,
                                    bellek,
                                    DerleyiciMotoru::KendiKendiniDerlemis,
                                )
                                .map(|c| c.makine_kodu.len()),
                            )
                        } else if uzanti == "sifir" {
                            (
                                " (SIFIR-ASM)",
                                assembler::dosyadan_derle_ve_yukle(yol, bellek)
                                    .map(|s| s.toplam_bayt),
                            )
                        } else {
                            (
                                "",
                                bit_yukleyici::dosyadan_yukle(yol, bellek)
                                    .map(|o| o.yazilan_bayt_sayisi),
                            )
                        };

                        match sonuc {
                            Ok(bayt_sayisi) => {
                                println!(
                                    "\n[F9] Yeniden yuklendi{}: {} ({} bayt) | PC=0",
                                    etiket,
                                    yol.display(),
                                    bayt_sayisi
                                );
                            }
                            Err(hata) => {
                                eprintln!("[F9] Yukleme/Derleme hatasi: {}", hata);
                            }
                        }
                    }
                    durum.baslik_guncelle(hwnd);
                    unsafe { InvalidateRect(hwnd, null(), 0) };
                    0
                }
                _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
            }
        }
        WM_CLOSE => {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut PencereDurumu;
            if !ptr.is_null() {
                unsafe { (*ptr).saati_durdur(hwnd) };
            }
            unsafe { DestroyWindow(hwnd) };
            0
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
    }
}

pub fn pencere_ac(
    bellek: &mut Bellek,
    cpu: &mut Cpu,
    kaynak_dosya: Option<&Path>,
    otomatik_baslat: bool,
    yavas_mod: bool,
) -> Result<(), String> {
    let sinif_adi = utf16_null("SifirVmEkranSinifi");
    let baslik = utf16_null("SIFIR-16 v3");

    let mut durum = Box::new(PencereDurumu {
        bellek: bellek as *mut Bellek,
        cpu: cpu as *mut Cpu,
        kaynak_dosya: kaynak_dosya.map(|p| p.to_path_buf()),
        tampon: vec![RENK_SIYAH; EKRAN_GENISLIK * EKRAN_YUKSEKLIK],
        otomatik_calisiyor: false,
        yavas_mod,
        kare_sayaci: 0,
    });

    unsafe {
        let h_instance = GetModuleHandleW(null());
        let wc = WndClassW {
            style: CS_OWNDC,
            lpfn_wnd_proc: pencere_isleyici,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: null_mut(),
            h_cursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbr_background: null_mut(),
            lpsz_menu_name: null(),
            lpsz_class_name: sinif_adi.as_ptr(),
        };

        RegisterClassW(&wc);

        let mut rect = Rect {
            left: 0,
            top: 0,
            right: (EKRAN_GENISLIK as i32) * OLCEK,
            bottom: (EKRAN_YUKSEKLIK as i32) * OLCEK,
        };
        AdjustWindowRect(&mut rect, PENCERE_STILI, 0);

        let pencere_g = rect.right - rect.left;
        let pencere_y = rect.bottom - rect.top;
        let ekran_g = GetSystemMetrics(SM_CXSCREEN);
        let ekran_y = GetSystemMetrics(SM_CYSCREEN);
        let x = ((ekran_g - pencere_g) / 2).max(40);
        let y = ((ekran_y - pencere_y) / 2).max(40);

        let hwnd = CreateWindowExW(
            0,
            sinif_adi.as_ptr(),
            baslik.as_ptr(),
            PENCERE_STILI,
            x,
            y,
            pencere_g,
            pencere_y,
            null_mut(),
            null_mut(),
            h_instance,
            null_mut(),
        );

        if hwnd.is_null() {
            return Err("Win32 penceresi olusturulamadi!".to_string());
        }

        let durum_ptr = &mut *durum as *mut PencereDurumu as isize;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, durum_ptr);

        if otomatik_baslat {
            durum.saati_baslat(hwnd);
        }

        durum.baslik_guncelle(hwnd);
        ShowWindow(hwnd, SW_SHOW);
        InvalidateRect(hwnd, null(), 0);
        UpdateWindow(hwnd);

        let mut msg = Msg::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        durum.saati_durdur(hwnd);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
    }

    Ok(())
}
