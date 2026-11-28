//! Les captures de la fenêtre, pour les essais et la documentation. En démonstration seulement :
//! `OSTAL_CAPTURE=fichier.bmp` écrit l'image de la fenêtre après quelques secondes, puis quitte.
//! L'image est celle que dessine egui (rien d'autre de l'écran n'est lu).

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, ColorImage};
use ostal_server_app::controller::Cmd;

use super::App;

/// Le temps laissé à la démonstration pour remplir la page.
const DELAY: Duration = Duration::from_secs(6);

pub(super) struct Capture {
    path: PathBuf,
    since: Instant,
    asked: bool,
}

impl Capture {
    pub(super) fn from_env(demo: bool) -> Option<Self> {
        let path = std::env::var_os("OSTAL_CAPTURE").filter(|_| demo)?;
        Some(Self {
            path: path.into(),
            since: Instant::now(),
            asked: false,
        })
    }
}

/// Une image au format BMP 24 bits, lignes de bas en haut : assez pour `sips`, sans crate.
fn bmp(image: &ColorImage) -> Vec<u8> {
    let [w, h] = image.size;
    let row = (w * 3).div_ceil(4) * 4;
    let size = 54 + row * h;
    let mut out = Vec::with_capacity(size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for y in (0..h).rev() {
        let start = out.len();
        for x in 0..w {
            let c = image.pixels[y * w + x];
            out.extend_from_slice(&[c.b(), c.g(), c.r()]);
        }
        out.resize(start + row, 0);
    }
    out
}

impl App {
    pub(super) fn capture(&mut self, ctx: &egui::Context) {
        let Some(capture) = &mut self.capture else {
            return;
        };
        if !capture.asked && capture.since.elapsed() > DELAY {
            capture.asked = true;
            let (path, quit) = (capture.path.clone(), self.handle.tx.clone());
            let done = egui::ScreenshotCallback::new(move |image| {
                if let Err(e) = std::fs::write(&path, bmp(&image)) {
                    log::warn!("capture non écrite : {e}");
                }
                let _ = quit.send(Cmd::Quit);
            });
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(done));
        }
        ctx.request_repaint_after(Duration::from_millis(200));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bmp_header_matches_its_pixels() {
        let image = ColorImage::filled([3, 2], egui::Color32::RED);
        let data = bmp(&image);
        assert_eq!(&data[..2], b"BM");
        assert_eq!(data.len(), 54 + 12 * 2);
        assert_eq!(&data[54..57], &[0, 0, 255]);
    }
}
