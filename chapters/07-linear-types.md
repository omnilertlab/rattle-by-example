# 7 · Linear types & panics

## Three kinds of types ✅ (guide, The language)

- **Linear (the default):** a value must be consumed exactly once. Letting
  it fall out of scope is an error.
- **`Drop`:** affine, like most Rust types — may go out of scope, then the
  compiler drops it, optionally running your destructor.
- **`Copy`:** may go out of scope and can be duplicated freely with a
  `memcpy`; no destructor.

Type parameters are linear by default too, so generic code that drops a `T`
needs a `T: Drop` bound. For your own types, deriving `Drop` restores
Rust's usual behaviour:

```rust
#[derive(Drop)]
struct Pause {
    is_over: bool,
}
```

Linearity does not rule out leaks — safe code can still park a value in a
static or an `Rc` cycle. Honest limits, again.

## Panics abort ✅

No unwinding: a panic kills the process with `SIGILL`, running no
destructors. Stack overflow silently kills with `SIGTRAP`. This is why
`#[total]` and `#[never_panics]` exist — in Rattle, "doesn't panic" is a
theorem, not a hope.

## A few more guide facts worth knowing ✅

- **Monomorphization is optional** — generics may be compiled once (like
  Swift) or specialized (like Rust); verified once per valid type either way.
- **Every type has a size** — `str`, `[T]`, `dyn Trait` are not types;
  `&[T]` and `Box<dyn Trait>` are two-word library structs.
- **Threads:** plain `Mutex` needs no proofs but may deadlock;
  `Mutex<T, Leveled>` plus a `#[total]` main proves deadlock-freedom.
  `lock()` and `join()` need no `unwrap()`.
- **SIMD:** `Simd<T, N>` operators need no proofs — lanes wrap, floats may
  NaN. Contracts see a vector as the list of its lanes.
