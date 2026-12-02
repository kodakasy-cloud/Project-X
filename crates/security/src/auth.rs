use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use rand::{RngCore, rngs::OsRng};
use sha2::{Digest, Sha256};

pub fn username(value: &str) -> Option<String> {
    (3..=24).contains(&value.len()).then_some(())?;
    value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        .then(|| value.to_ascii_lowercase())
}
pub fn valid_password(value: &str) -> bool {
    value.chars().count() >= 8
        && value.len() <= 256
        && value.chars().any(|c| c.is_ascii_uppercase())
        && value.chars().any(|c| c.is_ascii_lowercase())
        && value.chars().any(|c| c.is_ascii_digit())
        && value.chars().any(|c| c.is_ascii_punctuation())
}
pub fn hash_password(value: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    Ok(Argon2::default()
        .hash_password(value.as_bytes(), &salt)?
        .to_string())
}
pub fn verify_password(value: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(value.as_bytes(), &parsed)
            .is_ok()
    })
}
pub fn new_token() -> Result<String, rand::Error> {
    let mut bytes = [0u8; 32];
    OsRng.try_fill_bytes(&mut bytes)?;
    Ok(hex::encode(bytes))
}
pub fn token_hash(token: &str) -> Option<[u8; 32]> {
    if token.len() != 64 {
        return None;
    }
    let bytes = hex::decode(token).ok()?;
    Some(Sha256::digest(bytes).into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_input() {
        assert_eq!(username("Player_1").as_deref(), Some("player_1"));
        assert!(username("a b").is_none());
        assert!(!valid_password("short"));
        assert!(valid_password("Abcd123!"));
        assert!(!valid_password("abcd123!"));
        assert!(!valid_password("Abcd1234"));
        assert!(!valid_password("Abcd!!!!"));
        assert!(!valid_password("ABC1234!"));
        assert!(!valid_password("Abc12!"));
    }
    #[test]
    fn passwords_and_tokens() {
        let hash = hash_password("a long password here").unwrap();
        assert!(verify_password("a long password here", &hash));
        assert!(!verify_password("wrong", &hash));
        let a = new_token().unwrap();
        let b = new_token().unwrap();
        assert_ne!(token_hash(&a), token_hash(&b));
        assert!(token_hash("invalid").is_none());
    }
}
