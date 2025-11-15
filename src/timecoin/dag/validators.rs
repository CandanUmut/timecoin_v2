use crate::timecoin::dag::tx::Transaction;
use rsa::{RsaPublicKey, pkcs8::DecodePublicKey};
use sha2::{Digest, Sha256};

/// Doğrulama sonuçları için enum (ileride hata tipi farklılaştırmak istersek kolay olsun)
pub enum ValidationResult {
    Valid,
    InvalidHash,
    InvalidSignature,
}

/// İşlem doğruluğunu kontrol eder (hash + imza)
pub fn validate_transaction(tx: &Transaction) -> ValidationResult {
    // Hash kontrolü
    let recomputed_hash = recompute_transaction_hash(tx);
    if tx.hash != recomputed_hash {
        return ValidationResult::InvalidHash;
    }

    // İmza doğrulama
    if !verify_signature(&tx.public_key, tx.hash.as_bytes(), &tx.signature) {
        return ValidationResult::InvalidSignature;
    }

    ValidationResult::Valid
}

/// İşlemin hash'ini tekrar hesaplar (güvenlik için)
fn recompute_transaction_hash(tx: &Transaction) -> String {
    let mut hasher = Sha256::new();
    hasher.update(tx.sender.as_bytes());
    hasher.update(tx.receiver.as_bytes());
    hasher.update(&tx.amount.to_le_bytes());

    // Parents hash'lerini sırala (aynı sıralama için)
    let mut parent_vec: Vec<String> = tx.parents.iter().cloned().collect();
    parent_vec.sort();
    for parent in parent_vec {
        hasher.update(parent.as_bytes());
    }

    let result = hasher.finalize();
    hex::encode(result)
}

/// İmza doğrulama
pub fn verify_signature(
    public_key: &RsaPublicKey,
    message: &[u8],
    signature: &[u8],
) -> bool {
    use rsa::pkcs1v15::VerifyingKey;
    use rsa::signature::Verifier;

    let verifying_key = VerifyingKey::<Sha256>::new(public_key.clone());
    verifying_key.verify(message, signature).is_ok()
}
