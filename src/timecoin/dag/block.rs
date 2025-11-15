use crate::timecoin::dag::tx::Transaction;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct DAGBlock {
    pub block_id: String,
    pub transactions: Vec<Transaction>,
    pub timestamp: u64,
    pub parent_blocks: Vec<String>, // if we group blocks hierarchically
}

impl DAGBlock {
    pub fn new(transactions: Vec<Transaction>, parent_blocks: Vec<String>) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let block_id = Self::generate_block_id(&transactions, timestamp);

        DAGBlock {
            block_id,
            transactions,
            timestamp,
            parent_blocks,
        }
    }

    fn generate_block_id(transactions: &Vec<Transaction>, timestamp: u64) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();

        for tx in transactions {
            hasher.update(tx.hash.as_bytes());
        }

        hasher.update(&timestamp.to_le_bytes());

        let result = hasher.finalize();
        hex::encode(result)
    }
}
