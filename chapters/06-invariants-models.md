# 6 · Invariants & models

Types can have contracts too. An **invariant** is a fact verified code keeps
true for every value of a type; a **model** is the mathematical value that
stands for it in contracts. ✅ (guide, Invariants and models)

```rust
use std::marker::Model;

#[derive(Drop)]
pub struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },
}

impl Model for Even {
    ghost Value = { ℕ };
    ghost Even = { λ n. n };
}

impl Even {
    #[total]
    pub fn new() -> Even
        ensures { result ≡ 0 }
    {
        Even { n: 0 }
    }
}
```

- `even` is a **ghost field**: it exists only in proofs. Whoever creates or
  modifies an `Even` must prove it; whoever holds an `Even` may assume it.
- The **model** says contracts see an `Even` as a natural number, computed
  by `λ n. n` (like `|n| n`) — which is why `new` can simply promise
  `result ≡ 0`.
- The example leaves two goals, which the default tactic proves.

Think of it as a type that carries its own receipt. `Even` can never hold
an odd number — not "shouldn't", not "tests say it doesn't": *cannot
compile otherwise*.

Traits can have ghost members too (see the upstream reference).
