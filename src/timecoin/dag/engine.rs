use crate::timecoin::dag::tx::Transaction;
use crate::timecoin::dag::validators::ValidationResult;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct DagEngine {
    transactions: HashMap<String, Transaction>,
    edges: HashMap<String, HashSet<String>>, // parent → children
    heads: HashSet<String>,
    genesis: Option<String>,
}

impl DagEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Genesis transaction tek seferlik eklenmeli
    pub fn insert_genesis(&mut self, tx: Transaction) -> Result<(), String> {
        if self.genesis.is_some() {
            return Err("Genesis already exists".to_string());
        }
        if !matches!(tx.check(), ValidationResult::Valid) {
            return Err("Invalid genesis transaction".to_string());
        }

        let hash = tx.hash.clone();
        self.transactions.insert(hash.clone(), tx);
        self.genesis = Some(hash.clone());
        self.heads.insert(hash);
        Ok(())
    }

    /// Yeni transaction ekler ve DAG bağlantılarını kurar
    pub fn insert_transaction(&mut self, tx: Transaction) -> Result<(), String> {
        // 1. Validasyon
        if !matches!(tx.check(), ValidationResult::Valid) {
            return Err("Transaction failed validation".to_string());
        }

        // 2. Parent’ların sistemde olduğundan emin ol
        for parent in &tx.parents {
            if !self.transactions.contains_key(parent) {
                return Err(format!("Missing parent transaction: {}", parent));
            }
        }

        let hash = tx.hash.clone();

        // 3. DAG'a ekle
        for parent in &tx.parents {
            self.edges
                .entry(parent.clone())
                .or_insert_with(HashSet::new)
                .insert(hash.clone());

            // Parent artık head değil
            self.heads.remove(parent);
        }

        self.transactions.insert(hash.clone(), tx);
        self.heads.insert(hash);

        Ok(())
    }

    /// Transaction getir
    pub fn get(&self, hash: &str) -> Option<&Transaction> {
        self.transactions.get(hash)
    }

    /// Tüm transaction’ları getir
    pub fn all_transactions(&self) -> Vec<&Transaction> {
        self.transactions.values().collect()
    }

    /// En güncel uç transaction’lar
    pub fn heads(&self) -> HashSet<String> {
        self.heads.clone()
    }

    /// DAG uzunluğunu getir
    pub fn len(&self) -> usize {
        self.transactions.len()
    }

    /// DAG boş mu?
    pub fn is_empty(&self) -> bool {
        self.transactions.is_empty()
    }

    /// Bir transaction’ın çocuklarını getir
    pub fn children_of(&self, hash: &str) -> Option<&HashSet<String>> {
        self.edges.get(hash)
    }

    /// Genesis hash’ini al
    pub fn genesis(&self) -> Option<String> {
        self.genesis.clone()
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::timecoin::dag::state::State;
    use crate::timecoin::dag::validators::validate_transaction;
    use rsa::RsaPrivateKey;

    #[test]
    fn test_transaction_flow_in_dag_engine() {
        let mut state = State::new();
        let mut engine = Engine::new(&mut state);

        let private_key = RsaPrivateKey::new(&mut rand::thread_rng(), 2048).unwrap();
        let public_key = private_key.to_public_key();

        let tx = engine.create_transaction(
            "Alice".to_string(),
            "Bob".to_string(),
            100,
            private_key,
            public_key,
        );

        assert!(tx.is_valid());
        assert!(validate_transaction(&tx));
    }
}

