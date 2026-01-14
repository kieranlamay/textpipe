pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn core_hello() -> &'static str {
    "hello from core"
}

/* 
    A transformation takes in a textfile input I assume. It saves it in a string which I assume must be owned. You interpret it line by line 
 */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
