# Contributing to Rattle by Example

Welcome — genuinely. This guide gets better exactly one sourced, human
example at a time, and that example might be yours.

## The golden rule: label your claims

Every example and factual claim carries one label:

- ✅ **Sourced** — quoted/paraphrased from `anthropics/rattle`, with a link
  to the file (README, `rattle/docs/GUIDE.md`, reference, or source).
- 🧪 **Illustrative** — your own code following the guide's rules. Say
  plainly that it is not compiled/proved.
- ⚠️ **Unverified** — you could not confirm it. Frame it as a question.

Never invent syntax and present it as real. If you bootstrapped Rattle and
actually compiled/proved something, say so — with your platform and the
upstream commit. That upgrades a label and makes maintainers very happy.

## Good first contributions

- Fix an error (with a source link — the best PR there is)
- Confirm or correct `examples/01-hello.rt` on a real toolchain
- A new chapter-sized example: one idea, explained like a person
- Clarity edits: shorter sentences, kinder explanations, better analogies
- Translations of chapter *summaries* (keep code and labels identical)

## Style

- Write like a patient friend, not a spec. Short paragraphs. One idea each.
- English only in this repo, so the widest audience can learn and review.
- Code fences: `rust` for `.rt`/dialect code, `antt` for AnTT, `bash` for shell.
- Link upstream claims; do not copy large upstream passages — paraphrase and
  point to the source. Short quoted examples with attribution are fine
  (Apache-2.0).

## Process

1. Fork, branch (`example/…`, `fix/…`, `docs/…`), make your change.
2. Check links and labels. Read your chapter out loud once.
3. Open a PR describing what you added and how you verified it.

No contribution is too small. A one-line correction with a source beats a
ten-page chapter without one.
