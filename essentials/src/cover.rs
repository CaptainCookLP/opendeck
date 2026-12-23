//! Bilder fuer die Tasten: Cover zuschneiden, beides als Data-URI.

use base64::Engine;
use image::{codecs::jpeg::JpegEncoder, imageops::FilterType, DynamicImage, ImageFormat};
use std::io::Cursor;

/// Doppelte Tastengroesse, damit das Cover auch auf hochaufloesenden Tasten scharf bleibt.
const SIZE: u32 = 288;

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

#[cfg_attr(not(windows), allow(dead_code))]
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
}
