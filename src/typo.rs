//! Generate only one-edit variants of the service / product name. No short aliases.
fn adjacent(a: u8, b: u8) -> bool {
    fn point(c: u8) -> Option<(i8, i8)> {
        [("qwertyuiop", 0), ("asdfghjkl", 1), ("zxcvbnm", 3)]
            .iter()
            .enumerate()
            .find_map(|(row, (keys, stagger))| {
                keys.find(c as char)
                    .map(|col| (row as i8, col as i8 * 4 + stagger))
            })
    }
    match (point(a), point(b)) {
        (Some((y, x)), Some((v, u))) => {
            if y == v {
                (x - u).abs() == 4
            } else {
                (y - v).abs() == 1 && (x - u).abs() <= 3
            }
        }
        _ => false,
    }
}

pub(crate) fn variants(name: &str, mut add: impl FnMut(&str)) {
    let letters = name.as_bytes();
    if name.len() < 6
        || !letters
            .iter()
            .all(|b| b.is_ascii_alphabetic() || *b == b' ')
    {
        return;
    }
    for (i, &c) in letters.iter().enumerate() {
        if c == b' ' {
            continue;
        }
        let mut key = name.to_owned();
        key.remove(i);
        add(&key);
        key.insert(i, c as char);
        key.insert(i, c as char);
        add(&key);
        if i + 1 < letters.len() && c != letters[i + 1] && letters[i + 1] != b' ' {
            let mut key = letters.to_vec();
            key.swap(i, i + 1);
            add(std::str::from_utf8(&key).unwrap());
        }
        let mut key = letters.to_vec();
        for replacement in b'a'..=b'z' {
            if adjacent(c, replacement) {
                key[i] = replacement;
                add(std::str::from_utf8(&key).unwrap());
            }
        }
    }
}

/// Keep a one-edit alternative when a different segmentation won, or when
/// the edit is too uncertain to apply automatically. Arguments are ASCII.
pub(crate) fn weak_match(word: &str, product: &str) -> bool {
    let (word, product) = if word.len() < product.len() {
        (product, word)
    } else {
        (word, product)
    };
    if word.len() > product.len() + 1 {
        return false;
    }
    let different = word.bytes().zip(product.bytes()).position(|(a, b)| a != b);
    match different {
        None => word.len() > product.len(),
        Some(i) if word.len() == product.len() => word[i + 1..] == product[i + 1..],
        Some(i) => word[i + 1..] == product[i..],
    }
}
