# 10. Exercises

> 🧪 All exercises are illustrative — designed for reading and reasoning,
> not compiled. Work them on paper; that is where contracts are learned.

## Warm-ups (contracts)

1. **Say it out loud.** Write the one-sentence reading of the `Vec::at`
   contract from the README. Which side — caller or callee — owes what?
2. **Spot the lie.** A function claims `ensures { result ≡ specs.larger x y }`
   but returns `x` unconditionally. For which inputs is the contract false?
   What is the smallest counterexample?
3. **Weaken honestly.** Rewrite `max`'s contract so it only promises
   `result ≥ x` and `result ≥ y`. What did you lose? When would the weaker
   contract still be enough for a caller?

## Obligations (chapter 5)

4. `a + b` on `u8` creates an overflow obligation. Write the `requires`
   clause that discharges it for a function `add(a: u8, b: u8) -> u8`.
5. Indexing `v[i]` needs `i < length`. A loop increments `i` while
   `i < length v`. State the loop invariant that keeps the obligation
   discharged on every iteration.

## Invariants & models (chapter 6)

6. The `Even` type carries a ghost proof that its value is even. Sketch
   (in words) what `double(n)` must produce besides the number `2 * n`.
7. A stack's model is its contents as a list. Write `requires`/`ensures`
   for `pop` in terms of that model. What must `pop` promise about the
   elements it does *not* return?

## Design (the real skill)

8. **Pick a function you wrote this week.** Write its contract before
   looking at its body. Then check: does the body actually keep the promise?
   Every mismatch is either a bug or a contract that was lying.
9. **The trust budget.** List everything you still trust when a Rattle
   program is "verified" (compiler frontend, hardware model, spec itself).
   Which item would you audit first, and why? (Chapter 8 helps.)
10. **Teach it.** Explain `requires` vs `ensures` to a Rust programmer in
    three sentences, without using the word "proof". If they nod, you
    understand it.

## Answers, briefly 🧪

2. Any `y > x`; smallest: `x = 0, y = 1`.
4. `requires { a as u16 + b as u16 ≤ 255 }` — or bound each input; the
   point is the caller, not the adder, owns the overflow question.
5. `i ≤ length v` at loop head, plus `i < length v` inside the body from
   the loop condition.
7. `requires` non-empty model; `ensures` result is the old head and the
   new model is the old tail — the untouched elements are promised by the
   model equation, not by hope.

← [Chapter 9](09-cheat-sheet.md) · [Back to README](../README.md)
