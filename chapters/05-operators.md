# 5 · Operators that ask questions

Rattle does not check overflow or bounds at run time. Instead, each
operator creates a proof obligation. ✅ (guide, The language)

| You write | You prove |
|---|---|
| `a + b`, `a - b`, `a * b`, `-a` | It doesn't overflow |
| `a / b`, `a % b` | `b` isn't zero and the quotient doesn't overflow |
| `a << n`, `a >> n` | `n` isn't negative and is less than the bit width of `a` |
| `a[i]` | `i` is in bounds |
| `&a[i..j]` | The range is in bounds (and on char boundaries for strings) |
| `n as u8` | The number fits |
| `f32`/`f64` arithmetic | The result isn't NaN |

Want wrapping? Say so: `wrapping_add`. Want NaNs allowed?
`std::num::MaybeNan<f64>`. The defaults are strict because the language
would rather ask than assume.

**Why this matters:** in Rust, `a + b` on `u8` panics in debug and wraps in
release. In Rattle, the question "can this overflow?" is answered at build
time, for *every* input, or the build fails. That is the whole pitch in one
operator.

🧪 Paper exercise: `fn avg(a: u8, b: u8) -> u8 { (a + b) / 2 }` — where is
the obligation, and what rewrite (hint: chapter 4's `prove!`) discharges it?
