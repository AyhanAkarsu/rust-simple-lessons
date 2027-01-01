# Rust Simple Lessons

Rust öğrenmek için beş bağımsız konsol örneği. Harici kütüphane gerektirmez.

| Örnek | Konu |
|---|---|
| bank-account | Trait, struct, Result, bakiye kontrolü |
| banking-system | Birden çok hesap, hatasız para aktarımı |
| calculator | Enum, match, giriş doğrulama |
| concatenate-strings | String ve &str |
| filter-condition | Vec, koşullu filtreleme |

## Çalıştırma

Rust ve Cargo kurulu olmalıdır. Depo kökünde:

```sh
cargo build --bins
cargo test
cargo run --bin bank-account
cargo run --bin banking-system
cargo run --bin calculator
cargo run --bin concatenate-strings
cargo run --bin filter-condition
```

Hesap örnekleri yalnız eğitim amaçlıdır; gerçek banka bağlantısı veya ödeme işlemi içermez. Tutarlar kuruş cinsinden tam sayılarla saklanır. Hesap makinesi hatalı girişleri ve sıfıra bölmeyi bildirir. GitHub Actions her değişiklikte derleme, birim ve konsol çalışma testlerini gerçekleştirir.
