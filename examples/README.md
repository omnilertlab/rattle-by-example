# Examples

One idea per file. Every file carries its label in the header:
**Sourced** = quoted from anthropics/rattle · **Illustrative** = follows the
guide's rules but not compiled/proved · **Unverified** = could not confirm.

| File | Idea | Label |
|---|---|---|
| `01-hello.rt` | `#[unconfined]` main that prints | 🧪 Illustrative |
| `02-max.rt` | First contract: `ensures` + `#[total]` | ✅ Sourced (guide) |
| `03-vec-at.rt` | No bounds check; caller proves it | ✅ Sourced (README) |
| `04-push-contract.rt` | `self.old` / `self.new` | ✅ Sourced (guide) |
| `05-even.rt` | Ghost invariant + model | ✅ Sourced (guide) |
| `06-normalize.rs` | Rust dialect, proved safe | ✅ Sourced (guide) |
| `specs-larger.antt` | The `larger` specification | ✅ Sourced (guide) |
| `proofs-max.antt` | Proving `max` with `grind_qf` | ✅ Sourced (guide) |
