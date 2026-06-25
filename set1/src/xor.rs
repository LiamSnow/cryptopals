//! Rolling eXlusive-OR impl

pub trait RollingXor {
    fn xor(self, b: Self) -> Vec<u8>;
}

impl RollingXor for &[u8] {
    fn xor(self, b: Self) -> Vec<u8> {
        let (inp, key) = if self.len() >= b.len() {
            (self, b)
        } else {
            (b, self)
        };

        let mut out = Vec::with_capacity(inp.len());
        let mut key_index = 0;
        for char in inp {
            out.push(char ^ key[key_index]);
            key_index += 1;
            if key_index >= key.len() {
                key_index = 0;
            }
        }
        out
    }
}
