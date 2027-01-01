// Eğitim amaçlı çok hesaplı banka sistemi; para birimi kuruş olarak saklanır.
trait Account {
    fn deposit(&mut self, amount: i64) -> Result<(), &'static str>;
    fn withdraw(&mut self, amount: i64) -> Result<(), &'static str>;
    fn balance(&self) -> i64;
}

struct BankAccount {
    account_number: u32,
    holder_name: String,
    balance: i64,
}

impl Account for BankAccount {
    fn deposit(&mut self, amount: i64) -> Result<(), &'static str> {
        if amount <= 0 { return Err("Amount must be positive"); }
        self.balance = self.balance.checked_add(amount).ok_or("Balance overflow")?;
        Ok(())
    }

    fn withdraw(&mut self, amount: i64) -> Result<(), &'static str> {
        if amount <= 0 { return Err("Amount must be positive"); }
        if self.balance < amount { return Err("Insufficient funds"); }
        self.balance -= amount;
        Ok(())
    }

    fn balance(&self) -> i64 { self.balance }
}

// Her iki hesabın geçerliliği kontrol edilmeden bakiyeler değiştirilmez.
fn transfer(from: &mut BankAccount, to: &mut BankAccount, amount: i64) -> Result<(), &'static str> {
    if amount <= 0 { return Err("Amount must be positive"); }
    if from.balance() < amount { return Err("Insufficient funds"); }
    let destination = to.balance().checked_add(amount).ok_or("Balance overflow")?;
    from.withdraw(amount)?;
    to.balance = destination;
    Ok(())
}

fn main() {
    let mut first = BankAccount { account_number: 12345, holder_name: "Alice Smith".into(), balance: 100_000 };
    let mut second = BankAccount { account_number: 67890, holder_name: "Bob Johnson".into(), balance: 50_000 };
    first.deposit(20_000).unwrap();
    second.withdraw(15_000).unwrap();
    transfer(&mut first, &mut second, 5_000).unwrap();
    for account in [&first, &second] {
        println!("{} ({}): {}.{:02}", account.holder_name, account.account_number,
                 account.balance() / 100, account.balance() % 100);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn account(number: u32, balance: i64) -> BankAccount {
        BankAccount { account_number: number, holder_name: "Example".into(), balance }
    }
    #[test]
    fn transfer_preserves_total() {
        let (mut a, mut b) = (account(1, 1000), account(2, 500));
        assert_eq!(transfer(&mut a, &mut b, 250), Ok(()));
        assert_eq!((a.balance(), b.balance()), (750, 750));
    }
    #[test]
    fn failed_transfers_are_atomic() {
        let (mut a, mut b) = (account(1, 1000), account(2, i64::MAX));
        assert!(transfer(&mut a, &mut b, 1).is_err());
        assert!(transfer(&mut a, &mut b, 1001).is_err());
        assert!(transfer(&mut a, &mut b, 0).is_err());
        assert_eq!((a.balance(), b.balance()), (1000, i64::MAX));
    }
    #[test]
    fn deposit_and_withdraw_validation() {
        let mut a = account(1, 100);
        assert!(a.deposit(-1).is_err());
        assert!(a.withdraw(101).is_err());
        assert_eq!(a.deposit(50), Ok(()));
        assert_eq!(a.withdraw(25), Ok(()));
        assert_eq!(a.balance(), 125);
    }
}
