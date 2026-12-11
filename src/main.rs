fn main() {
    debug_assert_eq!(add(2, 2), 4);
    println!("Hello, World!");
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(non_snake_case)]
    fn BasicAddition() {
        assert_eq!(add(2, 2), 4);
        assert_eq!(add(-3, 5), 2);
    }
}
