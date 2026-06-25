#[cfg(test)]
mod test {
    use crate::{base64, hex};

    #[test]
    fn test() {
        let bytes = hex::dec(
            "49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d",
        );
        let res = base64::enc(&bytes);

        assert_eq!(
            res,
            "SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t"
        )
    }
}
