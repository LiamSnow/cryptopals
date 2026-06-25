use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::scored::Scored;
use crate::str_ext::{EnglishDistance, HammingDistance, IsReadableAscii};
use crate::xor::RollingXor;

pub struct Crack<T> {
    pub key: T,
    pub result: Vec<u8>,
    pub score: f64,
}

pub fn single_byte_xor(buf: &[u8]) -> Option<Crack<u8>> {
    (u8::MIN..=u8::MAX)
        .filter_map(|key| {
            let decoded = buf.xor(&[key]);

            // Skip unreadable decodes
            if decoded.iter().any(|c| !c.is_readable_ascii()) {
                return None;
            }

            let score = decoded.as_slice().english_dist();
            Some(Scored { value: key, score })
        })
        .min()
        .map(|a| Crack {
            key: a.value,
            result: buf.xor(&[a.value]),
            score: a.score,
        })
}

pub fn multi_byte_xor(buf: &[u8]) -> Option<Crack<Vec<u8>>> {
    let keysizes = {
        const MAX_BLOCKS: usize = 16;
        let mut heap = BinaryHeap::with_capacity(4);
        for keysize in 2..=40 {
            let blocks: Vec<&[u8]> = buf.chunks_exact(keysize).take(MAX_BLOCKS).collect();

            if blocks.len() < 2 {
                continue;
            }

            let pairs = (blocks.len() - 1) as f64;
            let norm = blocks
                .windows(2)
                .map(|w| w[0].hamming_dist(w[1]) as f64 / keysize as f64)
                .sum::<f64>()
                / pairs;

            heap.push(Scored {
                value: keysize,
                score: norm,
            });

            // drop worst
            if heap.len() > 3 {
                heap.pop();
            }
        }

        heap.into_sorted_vec().into_iter().map(|s| s.value)
    };

    keysizes
        .filter_map(|keysize| {
            // [0] is first char of every block, [1] is second char, ...
            let transposed = {
                let mut out: Vec<Vec<u8>> = vec![Vec::default(); keysize];
                for block in buf.chunks(keysize) {
                    for (i, char) in block.iter().enumerate() {
                        out[i].push(*char);
                    }
                }
                out
            };

            let mut key = Vec::new();
            let mut score = 0f64;

            for col in transposed {
                let crack = single_byte_xor(&col)?;
                key.push(crack.key);
                score += crack.score;
            }

            Some(Scored { value: key, score })
        })
        .min()
        .map(|a| Crack {
            result: buf.xor(&a.value),
            key: a.value,
            score: a.score,
        })
}

impl<T> PartialEq for Crack<T> {
    fn eq(&self, other: &Self) -> bool {
        self.score.total_cmp(&other.score) == Ordering::Equal
    }
}
impl<T> Eq for Crack<T> {}
impl<T> PartialOrd for Crack<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<T> Ord for Crack<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.score.total_cmp(&other.score)
    }
}
