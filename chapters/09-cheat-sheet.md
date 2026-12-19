# 9. Cheat sheet & glossary

> One page to keep open while reading upstream. ✅ = sourced from
> `anthropics/rattle` GUIDE/README · 🧪 = our summary of those sources.

## The contract, at a glance 🧪

| Piece | Means | Who proves it |
|---|---|---|
| `requires { … }` | Caller must establish this before the call | Every call site |
| `ensures { … }` | Function guarantees this on return | The function body |
| `#[total]` | Terminates, never panics | The function body |
| `result` | The return value, inside `ensures` | — |
| `x.old` / `x.new` | Value before / after, for mutable state | — |
| `specs.…` | Specification vocabulary written in AnTT | Spec author |
| `≡` | Definitional/propositional equality in specs | — |

## Reading a contract out loud 🧪

```rust
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
```

Say: *"`max` always finishes, never panics, and returns the larger input —
and the build fails until that is proved."* If you can say a contract as one
honest sentence, you understand it. If you can't, the contract is probably
wrong, not you.

## Glossary 🧪

- **AnTT** — Anthropic's dependent type theory; the language specs and proofs
  are written in. Think "the maths layer".
- **Contract** — `requires` + `ensures` + attributes on a function. The
  promise the compiler checks.
- **Ghost field / ghost state** — proof-only data that exists for reasoning
  and is erased before execution (see chapter 6, the `Even` type).
- **Invariant** — a fact a type maintains about itself at all times.
- **Linear type** — a value that must be consumed exactly once (chapter 7).
- **Model** — a mathematical description of a value (`self.now`, lengths,
  contents) that specs talk about instead of raw memory.
- **Obligation** — a proof duty an operation creates, e.g. `a + b` must not
  overflow, `a[i]` must be in bounds (chapter 5).
- **Spec** — a definition in AnTT naming *what* is true, separate from the
  code that makes it true (`specs.larger`, `specs.IsAt`).
- **Total** — terminates on every input and never panics.
- **Trusted frontend** — parts of the toolchain you still have to trust;
  verification is only as strong as this boundary (chapter 8).

## FAQ

**Can I run Rattle on my Mac?** ✅ Not natively — upstream targets x86-64
Linux. Read along here; run it on an x86-64 Linux box or VM.

**Is it production-ready?** ✅ No. Research preview, not maintained, not
security audited, known holes. Learn from it; don't ship on it.

**Do I need to learn AnTT first?** 🧪 No. Read contracts first (chapters
1–2), then specs (3), then proofs (4). Most readers never write a proof
before they can read one.

**Are the examples in this repo compiled?** 🧪 Only the ones labelled ✅
Sourced are quoted from upstream. 🧪 Illustrative examples follow the guide's
rules but were not compiled — the bootstrap is a multi-hour x86-64 Linux
build. Corrections with sources are the best PRs we get.

**Where do I go next?** ✅ The upstream GUIDE, then the demos: verified
compiler, zlib, ray tracer, Mathlib translation.

← [Chapter 8](08-limits.md) · [Exercises →](10-exercises.md)
