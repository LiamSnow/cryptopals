#[cfg(test)]
mod test {
    use crate::{crack, hex};
    use std::{fs, path::PathBuf};

    #[test]
    fn test() {
        let proj_path: PathBuf = env!("CARGO_MANIFEST_DIR").into();
        let file_path = proj_path.join("src/challenges/c4.txt");
        let contents = fs::read_to_string(file_path).unwrap();

        let best = contents
            .lines()
            .filter_map(|line| crack::single_byte_xor(&hex::dec(line)))
            .min()
            .unwrap();

        assert_eq!(best.result, b"Now that the party is jumping\n");
    }
}
