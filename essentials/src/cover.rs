//! Bilder fuer die Tasten als Data-URI: Cover zuschneiden, Logos verkleinern.

use base64::Engine;
use image::{codecs::jpeg::JpegEncoder, imageops::FilterType, DynamicImage, ImageFormat};
use std::io::Cursor;
use std::path::Path;

/// Doppelte Tastengroesse, damit das Cover auch auf hochaufloesenden Tasten scharf bleibt.
const SIZE: u32 = 288;
/// Doppelte Groesse des Platzes fuer ein Logo
const LOGO: (u32, u32) = (240, 108);
/// Groessere Dateien sind kein Logo und wuerden die Taste nur ausbremsen.
const LOGO_BYTES: u64 = 20 << 20;
const SVG_BYTES: usize = 1 << 20;

fn data_uri(mime: &str, bytes: &[u8]) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!("data:{mime};base64,{b64}")
}

/// Quadratisch zugeschnittenes JPEG; `None`, wenn das Format unbekannt oder die Datei defekt ist.
pub fn jpeg(bytes: &[u8]) -> Option<String> {
    let img = image::load_from_memory(bytes).ok()?;
    let img = img.resize_to_fill(SIZE, SIZE, FilterType::Triangle);
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, 85)
        .encode_image(&img.to_rgb8())
        .ok()?;
    Some(data_uri("image/jpeg", &out))
}

/// Eigenes Logo aus einer Bilddatei, vollstaendig und mit Transparenz; SVG bleibt, wie es ist.
pub fn logo(path: &Path) -> Option<String> {
    if std::fs::metadata(path).ok()?.len() > LOGO_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"))
    {
        let svg = std::str::from_utf8(&bytes).ok()?;
        let valid = svg.contains("<svg") && bytes.len() <= SVG_BYTES;
        return valid.then(|| data_uri("image/svg+xml", &bytes));
    }
    let mut img = image::load_from_memory(&bytes).ok()?;
    if img.width() > LOGO.0 || img.height() > LOGO.1 {
        img = img.resize(LOGO.0, LOGO.1, FilterType::Lanczos3);
    }
    png(img.to_rgba8())
}

pub fn png(img: image::RgbaImage) -> Option<String> {
    let mut out = Cursor::new(Vec::new());
    DynamicImage::from(img)
        .write_to(&mut out, ImageFormat::Png)
        .ok()?;
    Some(data_uri("image/png", out.get_ref()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_and_rejects() {
        let mut bytes = Cursor::new(Vec::new());
        image::RgbImage::from_pixel(40, 20, image::Rgb([200, 0, 0]))
            .write_to(&mut bytes, ImageFormat::Png)
            .unwrap();
        let uri = jpeg(bytes.get_ref()).unwrap();
        let b64 = uri.strip_prefix("data:image/jpeg;base64,").unwrap();
        let raw = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .unwrap();
        let img = image::load_from_memory(&raw).unwrap();
        assert_eq!((img.width(), img.height()), (SIZE, SIZE));
        assert_eq!(jpeg(b"kein Bild"), None);
    }

    #[test]
    fn logo_keeps_shape_and_transparency() {
        let dir = std::env::temp_dir().join(format!("essentials_logo_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("logo.png");
        image::RgbaImage::from_pixel(600, 300, image::Rgba([9, 9, 9, 100]))
            .save(&file)
            .unwrap();
        let uri = logo(&file).unwrap();
        let b64 = uri.strip_prefix("data:image/png;base64,").unwrap();
        let raw = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .unwrap();
        let img = image::load_from_memory(&raw).unwrap().to_rgba8();
        assert_eq!((img.dimensions(), img[(5, 5)][3]), ((216, 108), 100));
        let svg = dir.join("Logo.SVG");
        std::fs::write(&svg, "<svg/>").unwrap();
        assert!(logo(&svg).unwrap().starts_with("data:image/svg+xml"));
        std::fs::write(&file, "kein Bild").unwrap();
        assert_eq!(logo(&file), None);
        assert_eq!(logo(&dir.join("fehlt.png")), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
