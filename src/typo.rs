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
