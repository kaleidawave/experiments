use myprocmacro::make_answer;

pub fn add(left: u64, right: u64) -> u64 {
    left + make_answer!()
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
