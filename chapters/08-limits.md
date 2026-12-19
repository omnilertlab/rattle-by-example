# 8 · The honest limits

A guide that only sells you the dream would betray the language it teaches.
Here is what upstream itself says. ✅

## Do not use it in production

> "Research preview. Not maintained and not accepting contributions."
> "Rattle is not security audited… AnTT and Rattle both have known holes,
> and there may be more. Please do not use either for production use cases."
> — anthropics/rattle README

## Where the proof stops

- The surface language has **no defined semantics yet**, so compiling source
  to MIR is **trusted**, not proved. Semantics live on MIR.
- The `rattle` executable is **not itself verified**: it statically links
  AnTT and musl and is built without checking proofs.
- Proofs end at a **model** of x86 and Linux whose match with real hardware
  is tested, not proved. It assumes no CPU/kernel bugs, no debugger, nobody
  writing memory through `/proc`.
- A check does not defend against hostile build files or forged caches.
- Builds **without proofs** (`proved = False`, `--unproved`) carry no
  guarantees at all, even for safe code.

## What is missing ✅ (guide, What is missing)

No `static mut`, `union`, `repr(packed)`, `asm!`, `core::arch`,
`include_bytes!`, procedural macros, build scripts, or package manager.
The library has most usual types but lacks rarer methods, cannot start a
process, and `os::linux` has only some syscalls (no `mmap`, no `io_uring`).
Most of the library is proved safe but lacks functional contracts — you
cannot yet prove things that depend on what some iterators yield. FFI calls
take their contract as an axiom. One target only: **x86-64 Linux, no glibc**,
in a Bazel monorepo setup.

## So why learn it?

Because the direction is right and the demos are real: a verified compiler,
a verified zlib beating libdeflate, 230,000 Mathlib theorems checked, Linux
booting on a formal processor model. When LLMs write most code, "prove it"
stops being academic. Learning Rattle now is learning to read the future's
receipts — with eyes open about the holes.

## Where to go next ✅

- [Official repo](https://github.com/anthropics/rattle) — README, demos
- [The guide](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md)
- The AnTT primer (linked from the README's Getting Started)
- The two Agent Skills in the repo, if you work with an AI model

Found an error in this chapter? A sourced correction is the best PR there is.
