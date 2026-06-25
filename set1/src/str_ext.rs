pub trait IsReadableAscii {
    fn is_readable_ascii(self) -> bool;
}

impl IsReadableAscii for char {
    fn is_readable_ascii(self) -> bool {
        self.is_ascii_alphanumeric() || self.is_ascii_punctuation() || self.is_ascii_whitespace()
    }
}

impl IsReadableAscii for u8 {
    fn is_readable_ascii(self) -> bool {
        (self as char).is_readable_ascii()
    }
}

pub trait HammingDistance {
    /// Compute the edit distance/Hamming distance between two strings.
    /// (The number of differing bits)
    fn hamming_dist(self, b: Self) -> u32;
}

impl HammingDistance for &[u8] {
    fn hamming_dist(self, other: Self) -> u32 {
        assert_eq!(self.len(), other.len());
        self.iter()
            .zip(other.iter())
            .map(|(&c1, &c2)| (c1 ^ c2).count_ones())
            .sum()
    }
}

pub trait LetterFrequencies {
    /// Normalizes english letters (a-zA-Z) to lowercase,
    /// & finds the frequency of them in the given input.
    ///
    /// Returns array mapping letter -> frequency (0.01 = 1%)
    ///  > where [0] -> 'a', [25] -> 'z'
    fn letter_frequencies(self) -> [f64; 26];
}

impl LetterFrequencies for &[u8] {
    fn letter_frequencies(self) -> [f64; 26] {
        let mut counts = [0usize; 26];
        let mut total = 0;
        for char in self.iter() {
            if char.is_ascii_alphabetic() {
                counts[char.to_ascii_lowercase() as usize - 'a' as usize] += 1;
                total += 1;
            }
        }

        let mut freq = [0f64; _];
        for (i, count) in counts.into_iter().enumerate() {
            freq[i] = count as f64 / total as f64;
        }
        freq
    }
}

pub trait EnglishDistance {
    /// Analyzes the given input's letter frequency
    /// and returns how similar it is to english text
    fn english_dist(self) -> f64;
}

impl EnglishDistance for &[u8] {
    fn english_dist(self) -> f64 {
        /// Source: https://en.wikipedia.org/wiki/Letter_frequency
        const ENGLISH_LETTER_FREQUENCIES: [f64; 26] = [
            0.082,   // a
            0.015,   // b
            0.028,   // c
            0.043,   // d
            0.127,   // e
            0.022,   // f
            0.020,   // g
            0.061,   // h
            0.070,   // i
            0.0016,  // j
            0.0077,  // k
            0.040,   // l
            0.024,   // m
            0.067,   // n
            0.075,   // o
            0.019,   // p
            0.0012,  // q
            0.060,   // r
            0.063,   // s
            0.091,   // t
            0.028,   // u
            0.0098,  // v
            0.024,   // w
            0.0015,  // x
            0.020,   // y
            0.00074, // z
        ];

        self.letter_frequencies()
            .into_iter()
            .zip(ENGLISH_LETTER_FREQUENCIES)
            .map(|(act_freq, exp_freq)| (act_freq - exp_freq).abs())
            .sum()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_hamming_dist() {
        assert_eq!(b"this is a test".hamming_dist(b"wokka wokka!!!"), 37)
    }
}
