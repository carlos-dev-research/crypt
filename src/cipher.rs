//! Password encryption, in the same format as the older pycrypt tool.
//!
//! Encrypted data is a 16-byte random salt followed by a Fernet token. The Fernet
//! key is PBKDF2-HMAC-SHA256(password, salt, 100000 rounds). Changing any of this
//! makes existing files unreadable.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE;
use fernet::Fernet;

const SALT_LEN: usize = 16;
const ROUNDS: u32 = 100_000;

pub fn encrypt(data: &[u8], password: &str) -> Result<Vec<u8>, String> {
    let mut salt = [0; SALT_LEN];
    getrandom::getrandom(&mut salt).map_err(|e| format!("no random data available: {e}"))?;
    let mut out = salt.to_vec();
    out.extend(fernet(password, &salt).encrypt(data).into_bytes());
    Ok(out)
}

pub fn decrypt(data: &[u8], password: &str) -> Result<Vec<u8>, String> {
    let (salt, token) = data
        .split_at_checked(SALT_LEN)
        .ok_or("the file is too short to be an encrypted file")?;
    // Fernet checks integrity first, so a wrong password and a damaged file look the same.
    std::str::from_utf8(token)
        .ok()
        .and_then(|token| fernet(password, salt).decrypt(token).ok())
        .ok_or_else(|| "wrong password, or the file is damaged".to_string())
}

fn fernet(password: &str, salt: &[u8]) -> Fernet {
    let key = pbkdf2::pbkdf2_hmac_array::<sha2::Sha256, 32>(password.as_bytes(), salt, ROUNDS);
    Fernet::new(&URL_SAFE.encode(key)).expect("a 32-byte key is always valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for data in [&b""[..], b"hello", &[0, 255, 10, 13]] {
            let sealed = encrypt(data, "pässword").unwrap();
            assert_eq!(decrypt(&sealed, "pässword").unwrap(), data);
        }
    }

    #[test]
    fn same_input_encrypts_differently_each_time() {
        assert_ne!(encrypt(b"x", "p").unwrap(), encrypt(b"x", "p").unwrap());
    }

    #[test]
    fn rejects_wrong_password_and_any_damage() {
        let sealed = encrypt(b"hello", "right").unwrap();
        assert!(decrypt(&sealed, "wrong").is_err());
        assert!(decrypt(&sealed[..10], "right").is_err());
        for position in [0, SALT_LEN + 5, sealed.len() / 2] {
            let mut damaged = sealed.clone();
            damaged[position] ^= 1;
            assert!(decrypt(&damaged, "right").is_err());
        }
    }
}
