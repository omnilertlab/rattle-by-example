# 3 · Specs: the vocabulary

Contracts cannot call Rattle functions. Their vocabulary lives in `specs/`,
written in AnTT — Anthropic's proof assistant, in the family of Agda/Lean.

## A crate's three folders ✅

| Path | Contents |
|---|---|
| `src/` | Code and contracts, in `.rt` files (`.rs` for contract-free code) |
| `specs/` | Definitions contracts use, in AnTT |
| `proofs/` | The proofs, in AnTT |
| `lemmas/` | Proofs other crates can import |
| `BUILD.bazel` | A `rattle_library` or `rattle_binary` rule |

To learn what a crate promises, read its contracts and `specs/` — AnTT
checks the proofs for you.

## Defining `larger` ✅ (guide, Contracts)

```antt
from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
```

Reading it: `larger` takes two natural numbers and returns one; it is
`if x < y { y } else { x }`. `abbrev` lets proofs see through the name to
the definition. AnTT applies functions without parentheses, so
`specs.larger x y` reads like `specs::larger(x, y)`.

## Notation cheat sheet ✅

| Symbol | Reads as |
|---|---|
| `≡` | equals |
| `×` | and |
| `⊎` | or |
| `→` | implies / function type |
| `ℕ` | natural numbers |
| `ℤ` | signed integers, with their own operators (`x <ℤ pos 100`) |

Clauses work with mathematical values: a `u8` is a natural number, a `Vec`
is a list. That one idea — *contracts talk about math, code talks about
bytes* — unlocks most of the guide.

Next: [Proofs](04-proofs.md) — paying the obligations contracts create.
