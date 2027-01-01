use std::io::{self, Write};

enum Operation {
    Add(f64, f64),
    Subtract(f64, f64),
    Multiply(f64, f64),
    Divide(f64, f64),
}

// Sıfıra bölme ve sonlu olmayan sonuçlar hata olarak döndürülür.
fn calculate(op: Operation) -> Result<f64, &'static str> {
    let result = match op {
        Operation::Add(a, b) => a + b,
        Operation::Subtract(a, b) => a - b,
        Operation::Multiply(a, b) => a * b,
        Operation::Divide(_, b) if b == 0.0 => return Err("Division by zero"),
        Operation::Divide(a, b) => a / b,
    };
    if result.is_finite() { Ok(result) } else { Err("Non-finite result") }
}

fn ask(prompt: &str) -> Result<String, String> {
    print!("{prompt}");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut input = String::new();
    if io::stdin().read_line(&mut input).map_err(|e| e.to_string())? == 0 {
        return Err("End of input".into());
    }
    Ok(input.trim().to_owned())
}

fn number(input: &str) -> Result<f64, String> {
    let value: f64 = input.parse().map_err(|_| "Invalid number".to_string())?;
    if value.is_finite() { Ok(value) } else { Err("Number must be finite".into()) }
}

fn run() -> Result<f64, String> {
    let a = number(&ask("First number: ")? )?;
    let operator = ask("Operation (+, -, *, /): ")?;
    let b = number(&ask("Second number: ")? )?;
    let operation = match operator.as_str() {
        "+" => Operation::Add(a, b),
        "-" => Operation::Subtract(a, b),
        "*" => Operation::Multiply(a, b),
        "/" => Operation::Divide(a, b),
        _ => return Err("Invalid operation".into()),
    };
    calculate(operation).map_err(str::to_owned)
}

fn main() {
    match run() {
        Ok(result) => println!("The result is: {result}"),
        Err(error) => {
            eprintln!("Error: {error}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_operations() {
        assert_eq!(calculate(Operation::Add(2.0, 3.0)), Ok(5.0));
        assert_eq!(calculate(Operation::Subtract(5.0, 3.0)), Ok(2.0));
        assert_eq!(calculate(Operation::Multiply(2.0, 3.0)), Ok(6.0));
        assert_eq!(calculate(Operation::Divide(6.0, 3.0)), Ok(2.0));
    }
    #[test]
    fn invalid_values() {
        assert!(calculate(Operation::Divide(1.0, 0.0)).is_err());
        assert!(calculate(Operation::Divide(1.0, -0.0)).is_err());
        assert!(calculate(Operation::Multiply(f64::MAX, 2.0)).is_err());
        assert!(number("invalid").is_err());
        assert!(number("NaN").is_err());
    }
}
