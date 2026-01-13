pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn core_hello() -> &'static str {
    "hello from core"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
