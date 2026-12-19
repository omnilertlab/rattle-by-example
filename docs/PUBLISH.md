# Publish checklist (maintainer)

Repo: `omnilertlab/rattle-by-example` (public). English only.

## Before pushing
- [ ] `grep -rP '[\x{0600}-\x{06FF}]' .` returns nothing (zero Persian)
- [ ] Every example header carries its label (Sourced / Illustrative / Unverified)
- [ ] Links resolve: upstream README, GUIDE.md, CONTRIBUTING
- [ ] README hero renders (badges, centred title, chapter table)

## GitHub settings
- Description: `🐍 Learn Anthropic's Rattle by example — contracts, proofs and verified Rust-like code, one small honest example at a time.`
- Website: `https://github.com/anthropics/rattle`
- Topics: `rattle`, `anthropic`, `formal-verification`, `rust`, `proof-assistant`,
  `antt`, `verified-software`, `programming-languages`, `learn-by-example`, `tutorial`
- Pin on profile next to mcp-doctor.

## Launch (same day, coordinated)
1. Push repo + set About/topics above.
2. Post: Hacker News (Show HN), r/rust, r/ProgrammingLanguages, dev.to.
   Angle: "Rattle has 18k stars and no beginner guide — so we wrote one,
   with every example labelled sourced/illustrative/unverified."
3. Reply to every comment same day; merge sourced corrections fast.

## Honesty guardrails
- Never claim examples compile unless verified on x86-64 Linux with commit noted.
- Keep the research-preview warning in README until upstream lifts it.
