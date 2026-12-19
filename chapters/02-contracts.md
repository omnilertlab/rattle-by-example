# 2 · Contracts

A contract states what a function assumes and what it guarantees. It never
runs — it is a proposition the compiler turns into proof obligations.

## The vocabulary ✅ (guide, Contracts)

| Syntax | Meaning |
|---|---|
| *(no contract)* | No undefined behaviour, no I/O except through arguments or a static — but it may panic or never return |
| `requires { P }` | Every verified caller must prove `P`. Nothing checks it at run time |
| `ensures { Q }` | `Q` holds if the function returns |
| `#[never_panics]` | The function doesn't panic |
| `#[total]` | Doesn't panic and terminates if no thread is starved; a syscall may block, so total code does no I/O |
| `#[unconfined]` | May exit and do any I/O, such as `println!` |

Crate-wide defaults: `#![total]` or `#![never_panics]`; `#[partial]` opts a
function out of `#![total]`. Rust-dialect crates generally default to
`#[unconfined]`.

## `requires`: shifting the check to the caller ✅

```rust
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

The bounds check is gone because the *proof* replaced it. Callers who
cannot prove `index` is in bounds simply do not compile.

## Talking about change: `.now`, `.old`, `.new` ✅

- For `&x`, `x.now` is the value it points to.
- For `&mut x`, `x.old` is the value before the call, `x.new` when the
  borrow ends.

```rust
pub fn push(&mut self, value: T)
    ensures { self.new ≡ self.old ++ [ value ] }
```

"The new vector is the old one with `value` appended." That is a whole
specification in one line — the kind of sentence tests approximate and
proofs settle.

## Names in scope inside a clause ✅

Parameters under their own names, `result` for the return value in
`ensures`, `specs` for your crate's AnTT definitions, `types` for generated
definitions (e.g. `types.LIMIT`), plus a prelude for numbers, lists, logic.

## Try it (on paper) 🧪

Write the contract — not the body — for a `clamp(x, lo, hi)` that always
returns a value between `lo` and `hi`. What must `requires` say about
`lo` and `hi` before `ensures` can even be true?

Next: [Specs](03-specs.md) — where `specs.larger` comes from.
