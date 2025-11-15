use crate::timecoin::dag::validators::{validate_transaction, ValidationResult};
use crate::timecoin::utils::{hash_transaction, sign_message};
use rsa::{RsaPrivateKey, RsaPublicKey};
use serde::{Serialize, Deserialize};
use std::collections::HashSet;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transaction {
    pub hash: String,
    pub sender: String,
    pub receiver: String,
    pub amount: u64,
    pub parents: HashSet<String>,
    pub signature: Vec<u8>,
    pub public_key: RsaPublicKey,
}

impl Transaction {
    pub fn new(
        sender: String,
        receiver: String,
        amount: u64,
        parents: HashSet<String>,
        private_key: &RsaPrivateKey,
        public_key: RsaPublicKey,
    ) -> Self {
        let parent_vec = parents.iter().cloned().collect::<Vec<String>>();
        let hash = hash_transaction(&sender, &receiver, amount, &parent_vec);
        let signature = sign_message(private_key, hash.as_bytes());

        Self {
            hash,
            sender,
            receiver,
            amount,
            parents,
            signature,
            public_key,
        }
    }

    pub fn is_valid(&self) -> bool {
        matches!(self.check(), ValidationResult::Valid)
    }

    pub fn check(&self) -> ValidationResult {
        validate_transaction(self)
    }
}
