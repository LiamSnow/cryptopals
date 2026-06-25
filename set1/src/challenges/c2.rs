#[cfg(test)]
mod test {
    use crate::hex;
    use crate::xor::RollingXor;

    #[test]
    fn test() {
        let a = hex::dec("1c0111001f010100061a024b53535009181c");
        let b = hex::dec("686974207468652062756c6c277320657965");
        assert_eq!(
            (&a).xor(&b),
            hex::dec("746865206b696420646f6e277420706c6179")
        )
    }
}
