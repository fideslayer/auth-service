---
---

Build the staging image only after the `checks` workflow passes: `staging-image` now calls `checks` first. `checks` cancels only pull request runs and pins `cargo-nextest` and `cargo-deny`. CI only; no behaviour change.
