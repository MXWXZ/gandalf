// use base64::{Engine as _, prelude::BASE64_STANDARD};
use anyhow::Result;
use base64::{Engine as _, prelude::BASE64_STANDARD};
use infer::Type;
use rsa::{RsaPrivateKey, pkcs1::EncodeRsaPrivateKey as _};

pub trait StringUtil {
    // /// Check whether given `s` is a hex string.
    // fn is_hex(&self) -> bool;
    /// Escape `like` SQL in `s`.
    /// Replace `\` to `\\`, `%` to `\%` and `_` to `\_`.
    fn like_escape(&self) -> String;
}

impl<S> StringUtil for S
where
    S: AsRef<str>,
{
    // /// Check whether given string is a hex string.
    // fn is_hex(&self) -> bool {
    //     self.as_ref().chars().all(|c| c.is_ascii_hexdigit())
    // }

    /// Escape `like` SQL in string.
    fn like_escape(&self) -> String {
        let mut s = self.as_ref().replace('\\', "\\\\"); // first replace \
        s = s.replace('%', "\\%");
        s.replace('_', "\\_")
    }
}

pub struct DataUrl {
    pub data: Vec<u8>,
    pub mime: Type,
}

impl DataUrl {
    // pub fn encode(&self) -> String {
    //     let data = BASE64_STANDARD.encode(&self.data);
    //     format!("data:{};base64,{data}", self.mime)
    // }

    pub fn decode<S: AsRef<str>>(data: S) -> Option<Self> {
        let data: Vec<_> = data.as_ref().split(',').collect();
        if data.len() == 2 {
            BASE64_STANDARD.decode(data[1]).map_or(None, Self::new)
        } else {
            None
        }
    }

    pub fn new(data: Vec<u8>) -> Option<Self> {
        let mime = infer::get(&data);
        mime.map(|mime| Self { data, mime })
    }
}

/// Generate RS256 key pair. Return PKCS1 DER.
pub fn get_rs256_key() -> Result<Vec<u8>> {
    let bits = 2048;
    let mut rng = rand::thread_rng();
    let r = RsaPrivateKey::new(&mut rng, bits)?;
    Ok(r.to_pkcs1_der()?.as_bytes().to_owned())
}
