# 1 · Hello, proof

Most languages say hello by printing. Rattle says hello by *proving*.

## The one-sentence version ✅

Rattle is a Rust-like, dependently-typed language from Anthropic
(published 17 Dec 2026, Apache-2.0, research preview) where functions carry
contracts and the build fails until those contracts are proved — with the
goal of verifying programs down to the executable's bytes.

Three upstream goals: **correctness** (end-to-end verification),
**fast compilation** (aiming at 10× Rust debug builds, <100 ms incremental),
and **fast binaries** (a verified, self-hosted O3 backend).

## If you know Rust, you already know the shape ✅

Single ownership, `&` / `&mut` borrows, structs, enums, pattern matching,
generics, traits, closures, `async`. The difference, in the guide's words:
"Rattle asks for a proof wherever the type system can't show that code is
safe."

## The gentle on-ramp: the Rust dialect ✅

Not ready for proofs? Start with `#![dialect(Rust)]` (or a `.rs` file).
Overflows and bad indices panic like Rust, and Rattle proves the code
memory-safe — often with no handwritten proof. The guide's example:

```rust
fn normalize(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphabetic())
        .collect::<String>()
        .to_lowercase()
}
```

Honest caveat from upstream: this only shows safety. The program may still
panic, loop forever, or print the wrong answer. Correctness is the next rung.

## Hello, world 🧪 Illustrative — not compiled

A `main` that prints must be `#[unconfined]`, because printing is I/O and
total code does no I/O (guide, Contracts). Following that rule:

```rust
#[unconfined]
fn main() {
    println!("Hello, proof!");
}
```

⚠️ We have not compiled this; the exact `main` signature is inferred from
the guide's `#[unconfined]` / `println!` rule. If you bootstrap Rattle and
can confirm or fix it, please open a PR — that is the most valuable kind.

## Your first real contract ✅

```rust
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    if x < y { y } else { x }
}
```

Next: [Contracts](02-contracts.md) — what each clause actually promises.

---
*Sources: [anthropics/rattle README](https://github.com/anthropics/rattle) ·
[GUIDE.md](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md)*
