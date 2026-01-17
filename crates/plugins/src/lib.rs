use std::borrow::Cow;
use textpipe_core::Transform;

pub fn plugins_hello() -> &'static str {
    "hello from plugins"
}

pub struct Grep {
    pattern: String,
}

impl Transform for Grep {
    fn transform<'a>(&mut self, line: &'a str) -> Vec<Cow<'a, str>> {
        if line.contains(&self.pattern) {
            return vec![Cow::Borrowed(line)];
        }
        vec![]
    }
}

impl Grep {
    pub fn new(s: &str) -> Self {
        let pattern = String::from(s);
        Grep { pattern }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn it_works() {
    //     let result = add(2, 2);
    //     assert_eq!(result, 4);
    // }
}
