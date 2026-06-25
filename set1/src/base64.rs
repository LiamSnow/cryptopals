const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn char_to_value(c: u8) -> u8 {
    match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        b'=' => 0,
        _ => panic!("Invalid base64 character"),
    }
}

pub fn enc(inp: &[u8]) -> String {
    let mut out = String::with_capacity(inp.len().div_ceil(3) * 4);

    for chunk in inp.chunks(3) {
        let len = chunk.len();
        let mut buf = [0u8; 3];
        buf[..len].copy_from_slice(chunk);
        let bits = u32::from_be_bytes([0, buf[0], buf[1], buf[2]]);

        for k in 0..4 {
            let c = if k <= len {
                ALPHABET[((bits >> (18 - k * 6)) & 0x3F) as usize]
            } else {
                b'='
            };
            out.push(c as char);
        }
    }
    out
}

pub fn dec(inp: &[u8]) -> Vec<u8> {
    assert!(inp.len().is_multiple_of(4));
    let mut out = Vec::with_capacity((inp.len() / 4) * 3);

    for chars in inp.chunks_exact(4) {
        // 4x6b -> 24b -> 3x8b
        let bytes: [u8; 4] = {
            let values: Vec<u32> = chars.iter().map(|c| char_to_value(*c) as u32).collect();
            let comb = (values[0] << 18) | (values[1] << 12) | (values[2] << 6) | values[3];
            comb.to_be_bytes()
        };

        out.push(bytes[1]);

        if chars[2] != b'=' {
            out.push(bytes[2]);
        }
        if chars[3] != b'=' {
            out.push(bytes[3]);
        }
    }

    out
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn dec_std() {
        assert_eq!(&dec(b"SGVsbG8sIFdvcmxkIQ=="), b"Hello, World!");
    }

    #[test]
    fn dec_pad() {
        assert_eq!(&dec(b"Zg=="), b"f");
        assert_eq!(&dec(b"Zm8="), b"fo");
        assert_eq!(&dec(b"Zm9v"), b"foo");
    }
}
