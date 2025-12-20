// Demo Rust file for testing LynxEye analysis

/// A simple function with no branching
fn simple_add(a: i32, b: i32) -> i32 {
    a + b
}

/// A function with if-else branching
fn check_positive(n: i32) -> &'static str {
    if n > 0 {
        "positive"
    } else if n < 0 {
        "negative"
    } else {
        "zero"
    }
}

/// A function with loops
fn sum_to_n(n: u32) -> u32 {
    let mut sum = 0;
    for i in 1..=n {
        sum += i;
    }
    sum
}

/// A function with match expression
fn describe_number(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1..=9 => "single digit",
        10..=99 => "double digit",
        _ => "large number",
    }
}

/// A complex function with multiple control flows
fn complex_logic(a: i32, b: i32, c: bool) -> i32 {
    let mut result = 0;

    if a > 0 && b > 0 {
        result = a + b;
    } else if a < 0 || b < 0 {
        result = a - b;
    }

    while result < 100 {
        result *= 2;
        if result > 50 {
            break;
        }
    }

    if c { result } else { -result }
}

/// A function with closures
fn with_closure(items: Vec<i32>) -> Vec<i32> {
    let doubled = items.iter().map(|x| x * 2).collect();
    doubled
}

/// A function with error handling
fn safe_divide(a: i32, b: i32) -> Result<i32, &'static str> {
    if b == 0 {
        Err("division by zero")
    } else {
        Ok(a / b)
    }
}

/// A function using the ? operator
fn chain_operations(input: Option<i32>) -> Option<i32> {
    let value = input?;
    let doubled = value.checked_mul(2)?;
    Some(doubled)
}

fn main() {
    println!("Simple add: {}", simple_add(1, 2));
    println!("Check positive: {}", check_positive(5));
    println!("Sum to 10: {}", sum_to_n(10));
    println!("Describe 42: {}", describe_number(42));
    println!("Complex logic: {}", complex_logic(5, 3, true));

    let items = vec![1, 2, 3];
    println!("With closure: {:?}", with_closure(items));

    match safe_divide(10, 2) {
        Ok(result) => println!("Division result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
}
