#[cfg(test)]
mod tests {
    use super::super::dag::{
        engine::DagEngine,
        tx::Transaction,
        state::State,
        validators::{validate_transaction, validate_parents},
    };
    use rsa::{RsaPrivateKey, RsaPublicKey};
    use std::collections::HashSet;
    use rand::rngs::OsRng;

    #[test]
    fn test_transaction_flow_in_dag_engine() {
        // Anahtar çifti üret
        let private_key = RsaPrivateKey::new(&mut OsRng, 2048).unwrap();
        let public_key = RsaPublicKey::from(&private_key);

        // DAG motorunu başlat
        let mut engine = DagEngine::new();

        // İlk (genesis) işlemi oluştur
        let tx1 = Transaction::new(
            "Alice".into(),
            "Bob".into(),
            100,
            HashSet::new(),
            &private_key,
            public_key.clone(),
        );

        // İşlemin geçerli olduğunu kontrol et
        assert!(tx1.is_valid(), "Transaction 1 validation failed");

        // Genesis işlemi DAG'a ekle
        assert!(engine.add_transaction(tx1.clone()).is_ok(), "Failed to add transaction 1");

        // İkinci işlemi oluştur (tx1’i parent olarak alır)
        let mut parents = HashSet::new();
        parents.insert(tx1.hash.clone());

        let tx2 = Transaction::new(
            "Bob".into(),
            "Charlie".into(),
            50,
            parents.clone(),
            &private_key,
            public_key.clone(),
        );

        // Geçerliğini test et
        assert!(validate_transaction(&tx2), "Transaction 2 is invalid");
        assert!(validate_parents(&engine.state, &tx2), "Transaction 2 parents not found");

        // DAG’a ekle
        assert!(engine.add_transaction(tx2.clone()).is_ok(), "Failed to add transaction 2");

        // DAG'tan tx2’yi çek ve karşılaştır
        let retrieved = engine.state.get_transaction(&tx2.hash);
        assert!(retrieved.is_some(), "Transaction 2 not found in DAG");

        println!("✅ Tüm DAG işlemleri başarıyla test edildi!");
    }
}
