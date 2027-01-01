// Eğitim amaçlı banka hesabı: tutarlar kuruş cinsinden tam sayıdır.
trait Account {
    fn deposit(&mut self, amount: i64) -> Result<(), &'static str>;
    fn withdraw(&mut self, amount: i64) -> Result<(), &'static str>;
    fn balance(&self) -> i64;
}

struct BankAccount {
    account_number: String,
    holder_name: String,
    balance: i64,
}

impl BankAccount {
    fn new(account_number: &str, holder_name: &str) -> Self {
        Self {
            account_number: account_number.to_owned(),
            holder_name: holder_name.to_owned(),
            balance: 0,
        }
    }
}

impl Account for BankAccount {
    fn deposit(&mut self, amount: i64) -> Result<(), &'static str> {
        if amount <= 0 { return Err("Amount must be positive"); }
        self.balance = self.balance.checked_add(amount).ok_or("Balance overflow")?;
        Ok(())
    }

    fn withdraw(&mut self, amount: i64) -> Result<(), &'static str> {
        if amount <= 0 { return Err("Amount must be positive"); }
        if amount > self.balance { return Err("Insufficient funds"); }
        self.balance -= amount;
        Ok(())
    }

    fn balance(&self) -> i64 { self.balance }
}

fn main() {
    let mut first = BankAccount::new("DEMO-01", "John Doe");
    let mut second = BankAccount::new("DEMO-02", "Jane Smith");
    first.deposit(50_000).expect("demo deposit");
    assert!(second.withdraw(10_000).is_err());
    second.deposit(20_000).expect("demo deposit");
    assert!(first.withdraw(100_000).is_err());
    for account in [&first, &second] {
        println!("{} ({}) balance: {}.{:02}", account.holder_name,
                 account.account_number, account.balance() / 100, account.balance() % 100);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deposit_and_withdraw() {
        let mut account = BankAccount::new("TEST", "Example");
        assert_eq!(account.deposit(500), Ok(()));
        assert_eq!(account.withdraw(125), Ok(()));
        assert_eq!(account.balance(), 375);
    }
    #[test]
    fn rejects_invalid_operations_without_mutation() {
        let mut account = BankAccount::new("TEST", "Example");
        account.deposit(100).unwrap();
        assert!(account.deposit(0).is_err());
        assert!(account.deposit(-1).is_err());
        assert!(account.withdraw(-1).is_err());
        assert!(account.withdraw(101).is_err());
        assert_eq!(account.balance(), 100);
    }
    #[test]
    fn overflow_preserves_balance() {
        let mut account = BankAccount::new("TEST", "Example");
        account.deposit(i64::MAX).unwrap();
        assert!(account.deposit(1).is_err());
        assert_eq!(account.balance(), i64::MAX);
    }
}
