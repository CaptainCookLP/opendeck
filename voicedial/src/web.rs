//! Abrufe bei Discord im Internet: Anmeldung (OAuth2) und Profilbilder.

use base64::Engine;
use image::{imageops::FilterType, ImageFormat, ImageReader};
use serde_json::Value;
use std::io::{Cursor, Read};
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig};
use ureq::Agent;

/// Diese Adresse muss in der Discord-App als Weiterleitung eingetragen sein. Aufgerufen wird
/// sie nie, Discord vergleicht nur den Text.
pub const REDIRECT: &str = "http://localhost";
/// Doppelte Anzeigegroesse, damit das Bild auch auf hochaufloesenden Tasten scharf bleibt.
const SIZE: u32 = 136;
const MAX_IMAGE: u64 = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Tokens {
    pub access: String,
    pub refresh: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LoginError {
    /// Keine Verbindung oder Stoerung bei Discord, spaeter noch einmal versuchen
    Unreachable,
    BadSecret,
    BadRedirect,
    /// Text von Discord
    Rejected(String),
}

fn agent() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .http_status_as_error(false)
        // Zertifikatsspeicher des Systems, damit auch eine eigene CA funktioniert
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent()
}

/// Adresse von Discord; die Tests setzen einen eigenen Server ein.
fn base(variable: &str, default: &str) -> String {
    std::env::var(variable).unwrap_or_else(|_| default.into())
}

fn read_tokens(status: u16, body: &Value) -> Result<Tokens, LoginError> {
    let text = |k: &str| body[k].as_str().unwrap_or("").to_string();
    if (200..300).contains(&status) {
        let tokens = Tokens {
            access: text("access_token"),
            refresh: text("refresh_token"),
        };
        return if tokens.access.is_empty() {
            Err(LoginError::Unreachable)
        } else {
            Ok(tokens)
        };
    }
    if status == 429 || status >= 500 {
        return Err(LoginError::Unreachable);
    }
    let (error, description) = (text("error"), text("error_description"));
    Err(if error == "invalid_client" {
        LoginError::BadSecret
    } else if description.contains("redirect_uri") {
        LoginError::BadRedirect
    } else if !description.is_empty() {
        LoginError::Rejected(description)
    } else if !error.is_empty() {
        LoginError::Rejected(error)
    } else {
        LoginError::Rejected(format!("HTTP {status}"))
    })
}

fn token(id: &str, secret: &str, more: &[(&str, &str)]) -> Result<Tokens, LoginError> {
    let url = base("VOICEDIAL_API", "https://discord.com") + "/api/oauth2/token";
    let form = [("client_id", id), ("client_secret", secret)];
    let form = form.iter().chain(more).copied();
    let mut r = agent()
        .post(&url)
        .send_form(form)
        .map_err(|_| LoginError::Unreachable)?;
    let status = r.status().as_u16();
    let body = r.body_mut().read_to_string().unwrap_or_default();
    read_tokens(status, &serde_json::from_str(&body).unwrap_or(Value::Null))
}

/// Tauscht den Code, den Discord nach der Zustimmung liefert, gegen Zugangstokens.
pub fn exchange(id: &str, secret: &str, code: &str) -> Result<Tokens, LoginError> {
    let grant = ("grant_type", "authorization_code");
    token(
        id,
        secret,
        &[grant, ("code", code), ("redirect_uri", REDIRECT)],
    )
}

pub fn refresh(id: &str, secret: &str, refresh: &str) -> Result<Tokens, LoginError> {
    let grant = ("grant_type", "refresh_token");
    token(id, secret, &[grant, ("refresh_token", refresh)])
}

/// Pfad des Profilbilds beim CDN, ohne eigenes Bild eines der Standardbilder.
pub fn avatar_path(user: &Value) -> Option<String> {
    let id: u64 = user["id"].as_str()?.parse().ok()?;
    let hash = user["avatar"]
        .as_str()
        .filter(|h| !h.is_empty() && h.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
    Some(match hash {
        Some(hash) => format!("avatars/{id}/{hash}.png?size=128"),
        None => format!("embed/avatars/{}.png", (id >> 22) % 6),
    })
}

/// Rund ausgeschnittenes PNG als Data-URI.
fn round(bytes: &[u8]) -> Option<String> {
    let mut reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(2048);
    reader.limits(limits);
    let img = reader.decode().ok()?;
    let mut img = img
        .resize_to_fill(SIZE, SIZE, FilterType::CatmullRom)
        .to_rgba8();
    let half = SIZE as f32 / 2.0;
    for (x, y, p) in img.enumerate_pixels_mut() {
        let distance = (x as f32 + 0.5 - half).hypot(y as f32 + 0.5 - half);
        let cover = (half - distance + 0.5).clamp(0.0, 1.0);
        p.0[3] = (f32::from(p.0[3]) * cover) as u8;
    }
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).ok()?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(out.into_inner());
    Some(format!("data:image/png;base64,{b64}"))
}

pub fn avatar(path: &str) -> Option<String> {
    let url = base("VOICEDIAL_CDN", "https://cdn.discordapp.com") + "/" + path;
    let mut r = agent().get(&url).call().ok()?;
    let mut body = Vec::new();
    r.body_mut()
        .as_reader()
        .take(MAX_IMAGE)
        .read_to_end(&mut body)
        .ok()?;
    r.status().is_success().then(|| round(&body)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn explains_failed_logins() {
        let error = |status, body: Value| read_tokens(status, &body).unwrap_err();
        assert_eq!(
            error(401, json!({"error": "invalid_client"})),
            LoginError::BadSecret
        );
        let body = json!({"error": "invalid_request", "error_description": "Invalid \"redirect_uri\" in request."});
        assert_eq!(error(400, body), LoginError::BadRedirect);
        assert_eq!(
            error(400, json!({"error": "invalid_grant"})),
            LoginError::Rejected("invalid_grant".into())
        );
        for status in [200, 429, 503] {
            assert_eq!(error(status, Value::Null), LoginError::Unreachable);
        }
        let ok = json!({"access_token": "a", "refresh_token": "r"});
        assert_eq!(read_tokens(200, &ok).unwrap().refresh, "r");
    }

    #[test]
    fn avatar_paths() {
        let user = json!({"id": "123456789012345678", "avatar": "a_12ef"});
        assert_eq!(
            avatar_path(&user).unwrap(),
            "avatars/123456789012345678/a_12ef.png?size=128"
        );
        // Ohne Bild oder mit etwas Unerwartetem: Standardbild
        for avatar in [Value::Null, json!("../x")] {
            let user = json!({"id": "123456789012345678", "avatar": avatar});
            assert!(avatar_path(&user).unwrap().starts_with("embed/avatars/"));
        }
        assert_eq!(avatar_path(&json!({"id": "x"})), None);
    }

    #[test]
    fn avatars_become_round() {
        let red = image::RgbImage::from_pixel(40, 60, image::Rgb([200, 0, 0]));
        let mut png = Cursor::new(Vec::new());
        red.write_to(&mut png, ImageFormat::Png).unwrap();
        let uri = round(png.get_ref()).unwrap();
        let b64 = uri.strip_prefix("data:image/png;base64,").unwrap();
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64);
        let img = image::load_from_memory(&bytes.unwrap()).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (SIZE, SIZE));
        assert_eq!(img.get_pixel(0, 0).0[3], 0);
        assert_eq!(img.get_pixel(SIZE / 2, SIZE / 2).0, [200, 0, 0, 255]);
        assert_eq!(round(b"kein Bild"), None);
    }
}
