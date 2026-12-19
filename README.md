<p align="center"><img src="assets/banner.svg" alt="Rattle by Example — learn Anthropic Rattle through contracts and proofs" width="100%"></p>

<div align="center">

# Rattle by Example

### Learn Anthropic's verified language the way humans actually learn: one small, honest example at a time.

[![Rattle](https://img.shields.io/badge/Rattle-research%20preview-orange)](https://github.com/anthropics/rattle)
[![Upstream stars](https://img.shields.io/github/stars/anthropics/rattle?style=social)](https://github.com/anthropics/rattle)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
[![PRs welcome](https://img.shields.io/badge/PRs-welcome-brightgreen)](CONTRIBUTING.md)
[![Verified examples](https://img.shields.io/badge/examples-sourced%20%26%20labelled-purple)](#how-to-read-the-labels)

**Rust, but the compiler asks you to prove it.**

[Website](https://rattle.omnilert.tech) · [Start here](#the-60-second-tour) · [Chapters](#chapters) · [Examples](examples/) · [Contribute](CONTRIBUTING.md) · [Official Rattle](https://github.com/anthropics/rattle)

</div>

---

> **A note before we shake anything.** Rattle was published by Anthropic on
> 17 December 2026 as a *research preview*: not maintained, not security
> audited, with known holes, and only targeting x86-64 Linux. This project is
> a friendly field guide for learning it — not a recommendation to ship it.
> If that ever changes upstream, this page will say so.

## Why this exists

AI now writes a lot of our code. Reading every line no longer scales as a
safety check. Rattle's bet is different: code should carry a machine-checked
proof that it does what it claims — in Anthropic's words, verified "all the
way down to their executable's bytes running on the target processor."

That is a beautiful idea wrapped in a dense research repository. This guide
unwraps it slowly, with examples you can hold in your head.

## The 60-second tour

Rattle looks like Rust. The new part is the contract:

```rust
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    if x < y { y } else { x }
}
```

Read it out loud: *"`max` never panics, always terminates, and its result
equals the larger of `x` and `y` — and the build fails until that is proved."*

That example is the first contract in Anthropic's own guide. Everything in
this repo grows out of sentences like that.

And here is the example that made the internet sit up — a `Vec` accessor
with **no bounds check**, because every caller must prove the index is in
bounds instead:

```rust
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

No runtime check. No panic path. The proof *is* the check.

## How to read the labels

Trust is the whole point of Rattle, so this guide labels its own claims:

| Label | Meaning |
|---|---|
| ✅ **Sourced** | Quoted or paraphrased from `anthropics/rattle` (README / GUIDE) at commit `3237c14`, with a link |
| 🧪 **Illustrative** | Written by us following the guide's rules — plausible, but **not compiled or proved** |
| ⚠️ **Unverified** | We could not confirm it upstream; treat it as a question, not a fact |

We could not bootstrap the Rattle compiler for this guide (upstream targets
x86-64 Linux; the bootstrap is a multi-hour build), so **nothing here is
claimed as compiled** unless it is quoted from upstream. Found a mistake?
That is a great first PR.

## Chapters

| # | Chapter | You will learn |
|---|---|---|
| 1 | [Hello, proof](chapters/01-hello-proof.md) | What Rattle is, the Rust dialect on-ramp, your first contract |
| 2 | [Contracts](chapters/02-contracts.md) | `requires`, `ensures`, `#[total]`, `#[never_panics]`, `#[unconfined]` |
| 3 | [Specs: the vocabulary](chapters/03-specs.md) | Writing `specs.larger` in AnTT, `≡`, `×`, `⊎`, `→` |
| 4 | [Proofs](chapters/04-proofs.md) | Goals, `known`, `grind_qf`, `prove!`, default tactics |
| 5 | [Operators that ask questions](chapters/05-operators.md) | Why `a + b` and `a[i]` create proof obligations |
| 6 | [Invariants & models](chapters/06-invariants-models.md) | Ghost fields, the `Even` type, `x.old` / `x.new` |
| 7 | [Linear types & panics](chapters/07-linear-types.md) | Consume exactly once, `Drop`, `Copy`, aborting panics |
| 8 | [The honest limits](chapters/08-limits.md) | Known holes, trusted frontend, what is missing |
| 9 | [Cheat sheet & glossary](chapters/09-cheat-sheet.md) | Every term on one page, plus FAQ |
| 10 | [Exercises](chapters/10-exercises.md) | Ten paper exercises, warm-ups to design |

🌐 **Read it as a site:** [rattle.omnilert.tech](https://rattle.omnilert.tech) ·
[mirror](https://omnilertlab.github.io/rattle-by-example/)

## Examples

Runnable-shaped code lives in [`examples/`](examples/), one idea per file,
each with its label in the header comment.

## What Rattle has already proved (upstream demos) ✅

- **A verified compiler** — a small expression language to x86; the theorem
  says the emitted bytes print what the interpreter returns.
- **A verified zlib** — whole-file decompression about 1.5× libdeflate in
  Anthropic's preliminary benchmark, inline AVX-512 assembly included.
- **A verified ray tracer** — from physics over the reals down to SIMD.
- **Mathlib in AnTT** — over 230,000 theorems translated and checked.
- **Linux on a formal x86 model** — boots to a shell on four processors;
  GCC, Python, nginx and Doom run on it.

## Getting the real thing ✅

```bash
git clone https://github.com/anthropics/rattle
cd rattle/rattle
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
./bootstrap.sh
echo hello | bazel run //tests/programs/cat
```

You will need x86-64 Linux. On a Mac or Windows, read along with us instead —
that is exactly who this guide is for.

## Contributing

New example? A clearer explanation? A correction with a source link?
Start with [CONTRIBUTING.md](CONTRIBUTING.md). Small, sourced, human
contributions are the whole game here.

## License

Apache-2.0, same as upstream. Code quoted from `anthropics/rattle` remains
© 2026 Anthropic PBC under its Apache-2.0 license; see [LICENSE](LICENSE).

<div align="center">

*If this guide saved you an hour in the research repo, a ⭐ helps the next
person find it.*

</div>
