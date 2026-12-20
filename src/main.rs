fn main() {
    let value = std::env::args().nth(1).unwrap_or_else(|| "0".to_string());
    if let Ok(number) = i64::from_str_radix(&value, 10) {
        println!("decimal={number}");
        println!("binary={:b}", number);
        println!("hex={:X}", number);
        println!("octal={:o}", number);
    }
}
