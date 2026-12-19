# 4 · Proofs

For most safe code, the compiler handles the memory reasoning and leaves you
a list of **goals**: facts it needs you to prove. The build prints each open
goal with what is known at that point.

## Proving `max` ✅ (guide, Proofs)

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where
use Rattle.a.crate.needs as needs
from std.Logic use inl, inr

pub max {𝓁} : needs.max-needs {𝓁}
max = record { returns = λ known. elim known.if-x-y.branch [ inl way ↦ grind_qf | inr way ↦ grind_qf ] }
```

Unpacked, in the guide's own explanation:

- The compiler generates a record type `needs.max-needs`, one field per
  goal. **A proof is a value of that type** — proving is like filling in a
  struct.
- `λ known. ..` receives the facts you may use; `known.if-x-y.branch` says
  which way the `if` went.
- `elim` is like `match`, one arm per branch. Each arm calls `grind_qf`, a
  tactic that searches for a proof from equalities and arithmetic.
- The first two lines are boilerplate; `{𝓁}` is passed along; `a` in
  `Rattle.a.crate.needs` is the crate's name.

## The two escape hatches you will actually use ✅

**`?` for unfinished parts** — write `?` anywhere in a proof and the build
prints what it needs there. Interactive proving, one hole at a time.

**A default tactic** in `proofs/Lib.antt`, tried on every goal you have not
proved yourself:

```antt
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

## `prove!`: state it once ✅

```rust
let (left, right) = (a / 2, b / 2);
prove! { left + right < 256 };
left + right
```

This adds a goal named `prove`; later goals can use it as `known.prove`.
It never runs and is not part of the contract.

## Loops, recursion, raw pointers ✅

Loop proofs need an **invariant** (true every iteration); termination needs
a **measure** (a number that always decreases). Both live in
`proofs/Invariants.antt`. Raw-pointer code needs a handwritten proof in
separation logic — "much more work," says the guide, honestly.

## Axioms: trust, declared ✅

Proofs use no axioms by default. Classical math (excluded middle, choice)
can be allowed per-crate in Bazel, every dependent must list the same ones,
and verification prints each axiom used. Trust is never silent here.

Next: [Operators](05-operators.md).
