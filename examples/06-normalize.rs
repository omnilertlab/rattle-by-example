// Label: Sourced — Rust-dialect example from GUIDE.md.
// Rattle proves this safe with no contracts or handwritten proofs.
// (Safety only: it may still panic, loop, or print the wrong answer.)
fn normalize(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphabetic())
        .collect::<String>()
        .to_lowercase()
}
