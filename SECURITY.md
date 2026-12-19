# Security Policy

`rattle-by-example` is a documentation and examples project: it ships no
runtime, service, or executable tooling of its own, and it never asks for
credentials, tokens, or personal data.

## Reporting a problem

- **Sensitive issue** (for example, an example that would be unsafe to copy
  into production, or a leaked secret in this repository): please use
  GitHub's private vulnerability reporting for this repository
  (**Security → Report a vulnerability**) so it can be fixed before it is
  publicised.
- **Everything else** (inaccurate examples, broken links, unclear wording):
  open a regular issue — see [CONTRIBUTING.md](CONTRIBUTING.md).

Please do not include real secrets, private keys, or personal data in any
report. Redact them and describe the shape of the problem instead.

## Scope

Examples here are labelled by trust level (Sourced / Illustrative /
Unverified) in the README. Treat Illustrative and Unverified examples as
teaching material, not as production-ready code, and verify them against
the upstream [anthropics/rattle](https://github.com/anthropics/rattle)
documentation before relying on them.
