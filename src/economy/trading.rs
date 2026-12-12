use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transaction {
    pub t: f64,
    pub text: String,
    pub amount: i64,
}

pub fn record(hist: &mut Vec<Transaction>, t: f64, text: String, amount: i64) {
    hist.insert(0, Transaction { t, text, amount });
    hist.truncate(30);
}
