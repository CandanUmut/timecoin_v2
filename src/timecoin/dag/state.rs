use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct WalletState {
    pub balance: u64,
    pub nonce: u64,
}

impl WalletState {
    pub fn new(initial_balance: u64) -> Self {
        Self {
            balance: initial_balance,
            nonce: 0,
        }
    }

    pub fn increment_nonce(&mut self) {
        self.nonce += 1;
    }

    pub fn can_afford(&self, amount: u64) -> bool {
        self.balance >= amount
    }

    pub fn debit(&mut self, amount: u64) -> Result<(), String> {
        if self.can_afford(amount) {
            self.balance -= amount;
            self.increment_nonce();
            Ok(())
        } else {
            Err("Insufficient funds".to_string())
        }
    }

    pub fn credit(&mut self, amount: u64) {
        self.balance += amount;
    }
}

#[derive(Default)]
pub struct DAGState {
    pub wallets: HashMap<String, WalletState>, // Key: wallet_address
}

impl DAGState {
    pub fn new() -> Self {
        Self {
            wallets: HashMap::new(),
        }
    }

    pub fn register_wallet(&mut self, address: String, initial_balance: u64) {
        self.wallets
            .entry(address.clone())
            .or_insert_with(|| WalletState::new(initial_balance));
    }

    pub fn get_balance(&self, address: &str) -> Option<u64> {
        self.wallets.get(address).map(|w| w.balance)
    }

    pub fn debit(&mut self, address: &str, amount: u64) -> Result<(), String> {
        match self.wallets.get_mut(address) {
            Some(wallet) => wallet.debit(amount),
            None => Err(format!("Wallet not found: {}", address)),
        }
    }

    pub fn credit(&mut self, address: &str, amount: u64) -> Result<(), String> {
        match self.wallets.get_mut(address) {
            Some(wallet) => {
                wallet.credit(amount);
                Ok(())
            }
            None => Err(format!("Wallet not found: {}", address)),
        }
    }

    pub fn get_wallets_snapshot(&self) -> HashMap<String, WalletState> {
        self.wallets.clone()
    }
}
