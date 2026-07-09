use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

pub fn hash_payload(payload: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(payload.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn sign_workload(id: &str, payload_hash: &str, secret: &str) -> String {
    let message = format!("{id}:{payload_hash}");
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(message.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

pub fn verify_workload_signature(id: &str, payload_hash: &str, signature: &str, secret: &str) -> bool {
    let expected = sign_workload(id, payload_hash, secret);
    constant_time_eq(signature.as_bytes(), expected.as_bytes())
}

pub fn encrypt_local(data: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, String> {
    use sha2::Sha256;
    let mut derived = Sha256::new();
    derived.update(key);
    derived.update(b"dividend-local-v1");
    let key_bytes = derived.finalize();
    xor_bytes(data, &key_bytes)
}

pub fn decrypt_local(data: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, String> {
    encrypt_local(data, key)
}

fn xor_bytes(data: &[u8], key: &[u8]) -> Result<Vec<u8>, String> {
    Ok(data
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ key[i % key.len()])
        .collect())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .zip(b.iter())
        .fold(0u8, |acc, (x, y)| acc | (x ^ y))
        == 0
}

pub fn generate_device_key() -> [u8; 32] {
    use rand::RngCore;
    let mut key = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut key);
    key
}
