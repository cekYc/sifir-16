//! SIFIR-16 Donanim Ses Cipi (Asenkron Retro Beeper)
//!
//! Oyun dongusunu dondurmadan arka planda tek bir is parcacigi uzerinden
//! Windows `kernel32::Beep` ile retro 8-bit ses efektleri calar.
//! Test ve `--dump` (penceresiz) modunda tamamen sessizdir.

use std::sync::mpsc::{self, SyncSender};
use std::thread;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn Beep(dw_freq: u32, dw_duration: u32) -> i32;
}

pub struct SesCipi {
    gonderici: Option<SyncSender<(u32, u32)>>,
}

impl SesCipi {
    /// Sessiz (test / headless) ses cipi olusturur.
    pub fn sessiz() -> Self {
        Self { gonderici: None }
    }

    /// Gercek pencere modunda asenkron ses cipi baslatir.
    pub fn aktif() -> Self {
        let (tx, rx) = mpsc::sync_channel::<(u32, u32)>(3);
        let _ = thread::Builder::new()
            .name("sifir-ses".to_string())
            .spawn(move || {
                while let Ok((frekans, sure_ms)) = rx.recv() {
                    let f = frekans.clamp(37, 12_000);
                    let s = sure_ms.clamp(10, 400);
                    unsafe {
                        Beep(f, s);
                    }
                }
            });
        Self {
            gonderici: Some(tx),
        }
    }

    /// Verilen frekans (Hz) ve surede (ms) ses istegi yollar (asla bloklamaz!).
    pub fn cal(&self, frekans_hz: u16, sure_ms: u16) {
        if frekans_hz < 37 || sure_ms == 0 {
            return;
        }
        if let Some(ref tx) = self.gonderici {
            let _ = tx.try_send((frekans_hz as u32, sure_ms as u32));
        }
    }
}
