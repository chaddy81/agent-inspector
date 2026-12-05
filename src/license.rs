use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::path::Path;

type HmacSha256 = Hmac<Sha256>;

const LICENSE_SECRET: &[u8] = b"agent-inspector-license-secret-key-2026";

#[derive(Debug, Clone)]
pub struct License {
    pub key: String,
    pub valid: bool,
    pub message: String,
}

impl License {
    /// Validate a license key
    pub fn validate(key: &str) -> Self {
        // License format: BASE64(payload:signature)
        // Payload: "agent-inspector:v1:<timestamp>"
        let decoded = match base64::Engine::decode(&base64::engine::general_purpose::STANDARD, key) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).to_string(),
            Err(_) => {
                return License {
                    key: key.to_string(),
                    valid: false,
                    message: "Invalid license key format".to_string(),
                };
            }
        };

        // Split into payload and signature
        // Format: "agent-inspector:v1:<timestamp>:<signature>"
        let last_colon = match decoded.rfind(':') {
            Some(pos) => pos,
            None => {
                return License {
                    key: key.to_string(),
                    valid: false,
                    message: "Invalid license key structure".to_string(),
                };
            }
        };

        let payload = &decoded[..last_colon];
        let signature = &decoded[last_colon + 1..];

        // Verify HMAC signature
        let mut mac = HmacSha256::new_from_slice(LICENSE_SECRET)
            .expect("HMAC can take key of any size");
        mac.update(payload.as_bytes());

        let expected_signature = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            mac.finalize().into_bytes(),
        );

        if signature != expected_signature {
            return License {
                key: key.to_string(),
                valid: false,
                message: "Invalid license signature".to_string(),
            };
        }

        License {
            key: key.to_string(),
            valid: true,
            message: "License is valid".to_string(),
        }
    }

    /// Load license from file
    pub fn load(path: &Path) -> Option<Self> {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|key| {
                let key = key.trim().to_string();
                if key.is_empty() {
                    None
                } else {
                    Some(License::validate(&key))
                }
            })
    }

    /// Save license to file
    pub fn save(&self, path: &Path) -> Result<(), std::io::Error> {
        std::fs::write(path, &self.key)
    }
}

/// Generate a license key (for testing/admin use)
pub fn generate_license() -> String {
    let timestamp = chrono::Utc::now().timestamp();
    let payload = format!("agent-inspector:v1:{}", timestamp);

    let mut mac = HmacSha256::new_from_slice(LICENSE_SECRET)
        .expect("HMAC can take key of any size");
    mac.update(payload.as_bytes());

    let signature = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        mac.finalize().into_bytes(),
    );

    let full_payload = format!("{}:{}", payload, signature);
    base64::Engine::encode(&base64::engine::general_purpose::STANDARD, full_payload.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_and_validate_license() {
        let key = generate_license();
        let license = License::validate(&key);
        assert!(license.valid);
    }

    #[test]
    fn test_invalid_license() {
        let license = License::validate("invalid-key");
        assert!(!license.valid);
    }
}