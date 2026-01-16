use std::borrow::Cow;
/*
 * General ideas/specs:
 * Read line by line, not including trailing new-line
 * Transform can output 0 to n output lines
 * Output lines have the option to borrow input line
 * 
 */

 pub fn run(input: &str, mut t: impl Transform) -> Result<(), String> {
    for line in input.lines() {
        for new_line in t.transform(line) {
            println!("{}", new_line);
        }
    }
    Ok(())

 }


 pub trait Transform {
     fn transform<'a>(&mut self, line: &'a str) -> Vec<Cow<'a, str>>;
 }

pub fn core_hello() -> &'static str {
    "hello from core"
}


// #[cfg(test)]
// mod tests {
//     use super::*;

// }
