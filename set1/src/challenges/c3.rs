#[cfg(test)]
mod test {
    use crate::{crack, hex};

    #[test]
    fn test() {
        let input =
            hex::dec("1b37373331363f78151b7f2b783431333d78397828372d363c78373e783a393b3736");

        let crack = crack::single_byte_xor(&input).unwrap();
        assert_eq!(crack.result, b"Cooking MC's like a pound of bacon");
    }
}
